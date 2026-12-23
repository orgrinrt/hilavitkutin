//! `ArenaInterner` + `StringInterner<A>`: runtime interning with
//! const-table short-circuit.

use arvo_bits::{Bits, Hot};
use arvo_refit::Narrow;
use hilavitkutin_sym::{Domain, Interner, InterningDomain, Standard, Sym, SymKind};
use notko::Maybe;

use crate::handle::Str;
use crate::hash::const_fnv1a;
use crate::section::static_entries;

/// The string domain marker for the sym-core interning traits.
///
/// Strings are an interning domain: `intern` deduplicates a `&str` into a
/// stable handle, `resolve` recovers the string. `StringInterner` is the
/// implementer; the const linker section plus the host arena is the backing.
pub struct StrDomain;

impl Domain for StrDomain {
    type Shape = Standard;

    const KIND: SymKind = Str::STR_DOMAIN;
}

impl InterningDomain for StrDomain {
    type Value = str; // lint:allow(no-bare-string) reason: the definition site of the string domain, its value is the str a handle is interned from
}

impl<A: ArenaInterner> Interner<StrDomain> for StringInterner<A> {
    #[rustfmt::skip]
    fn intern(&self, value: &str) -> Maybe<Sym<Standard>> { // lint:allow(no-bare-string) reason: the string-domain Value is str; this is the interning boundary; tracked: #72
        // Inherent `intern` (returns Maybe<Str>) shadows this trait method,
        // so this is not a recursive call.
        match self.intern(value) {
            Maybe::Is(h) => Maybe::Is(h.as_sym()),
            Maybe::Isnt => Maybe::Isnt,
        }
    }

    #[rustfmt::skip]
    fn resolve(&self, sym: Sym<Standard>) -> Maybe<&str> { // lint:allow(no-bare-string) reason: the string-domain Value is str; this is the resolve boundary; tracked: #72
        // A handle from another domain is not ours to resolve.
        if sym.kind() != Str::STR_DOMAIN {
            return Maybe::Isnt;
        }
        self.resolve(Str::from_sym(sym))
    }
}

/// Host-implemented arena contract. Only handles runtime strings;
/// const strings are short-circuited by `StringInterner`.
///
/// The arena keeps the interning law for runtime strings: equal
/// strings get one id, so they give equal handles through
/// `StringInterner`. An id of 2^28 or more is the arena's refusal: it
/// has no room for a string it does not hold, and `StringInterner`
/// answers it with `Maybe::Isnt`. Resolving an id at or past the arena's
/// live count reads nothing outside the arena's storage. What it returns for such an id is not
/// part of the contract and may equal a held string, the empty one.
/// A `Str` names no interner, so a handle carried to another interner
/// resolves to whatever that interner holds at its id.
pub trait ArenaInterner {
    /// Return the 28-bit ID of `s`: the ID already given to an equal
    /// string, or a new one with `s` stored, or an ID of 2^28 or more
    /// when there is no room for `s`.
    fn arena_intern(&self, s: &str) -> u32; // lint:allow(no-bare-numeric) lint:allow(arvo-types-only) lint:allow(no-bare-string) reason: interner boundary: &str is the input string the arena wraps; u32 is the 28-bit id width; tracked: #72
    /// Resolve a previously-returned arena ID back to the stored string.
    /// An ID at or past the live count reads nothing outside the arena.
    fn arena_resolve(&self, id: u32) -> &str; // lint:allow(no-bare-numeric) lint:allow(arvo-types-only) lint:allow(no-bare-string) reason: interner boundary: resolved &str; u32 is the 28-bit id width; tracked: #72
}

/// Wraps an [`ArenaInterner`] with const-table handling. The const
/// table (linker section) is always consulted first.
#[rustfmt::skip]
pub struct StringInterner<A: ArenaInterner> { // lint:allow(no-alloc) reason: interner wrapper name, not std `String`; tracked: #72
    arena: A,
}

#[rustfmt::skip]
impl<A: ArenaInterner> StringInterner<A> { // lint:allow(no-alloc) reason: interner wrapper name, not std `String`; tracked: #72
    /// Construct a new interner wrapping `arena`.
    pub const fn new(arena: A) -> Self {
        Self { arena }
    }

    /// Borrow the wrapped arena.
    pub fn arena(&self) -> &A {
        &self.arena
    }

    /// Intern a string. Checks the const linker section first; on miss,
    /// falls back to the arena and tags the result as runtime. A runtime
    /// string is deduplicated by the arena, as `ArenaInterner` requires.
    /// `Maybe::Isnt` when the arena has no room for it, which a const
    /// string never meets.
    #[rustfmt::skip]
    pub fn intern(&self, s: &str) -> Maybe<Str> { // lint:allow(no-bare-string) reason: interner boundary: incoming &str; tracked: #72
        if let Maybe::Is(h) = lookup_const_by_value(s) {
            return Maybe::Is(h);
        }
        runtime_handle(self.arena.arena_intern(s))
    }

    /// Intern a `'static` string. Same semantics as `intern`; the
    /// arena may be able to avoid copying.
    pub fn intern_static(&self, s: &'static str) -> Maybe<Str> {
        if let Maybe::Is(h) = lookup_const_by_value(s) {
            return Maybe::Is(h);
        }
        runtime_handle(self.arena.arena_intern(s))
    }

    /// Resolve a handle back to a string.
    ///
    /// Const handles delegate to the linker-section table; a
    /// const-table miss returns `Maybe::Isnt`. Runtime handles
    /// resolve via the arena and come back as `Maybe::Is`, an id
    /// the arena did not issue included.
    #[rustfmt::skip]
    pub fn resolve(&self, s: Str) -> Maybe<&str> { // lint:allow(no-bare-string) reason: interner boundary: resolved &str; tracked: #72
        if s.is_const().0 {
            lookup_const_by_handle(s)
        } else {
            // FIXME(evict_str_turns_an_unresolvable_runtime_str_into_the_hash_of): an id the arena did not issue comes back as `Maybe::Is`; `Maybe::Isnt` needs a resolve that can say it holds nothing.
            Maybe::Is(self.arena.arena_resolve(s.id().to_raw()))
        }
    }
}

/// The runtime handle for an arena id, or `Maybe::Isnt` for the arena's
/// refusal, an id of 2^28 or more. No handle is built from a refusal, so
/// every runtime handle carries an id the arena issued.
#[rustfmt::skip]
fn runtime_handle(id: u32) -> Maybe<Str> { // lint:allow(no-bare-numeric) lint:allow(arvo-types-only) reason: the arena id width is the ArenaInterner contract (u32); tracked: #72
    if id >> 28 != 0 {
        return Maybe::Isnt;
    }
    // The check above keeps the id inside the 28-bit field, so
    // Bits::from_raw carries it whole.
    Maybe::Is(Str::__runtime(Bits::<28, Hot>::from_raw(id)))
}

/// Linear scan for a const-section entry matching `s` (by hash, then
/// by content to rule out 28-bit truncation collisions).
#[rustfmt::skip]
fn lookup_const_by_value(s: &str) -> Maybe<Str> { // lint:allow(no-bare-string) reason: interner-internal &str math; mirrors boundary width; tracked: #72
    let want = Str::__make(Bits::<64, Hot>::from_raw(const_fnv1a(s)).narrow_to::<28>());
    for entry in static_entries() {
        if entry.hash == want && str_eq(entry.value, s) {
            return Maybe::Is(entry.hash);
        }
    }
    Maybe::Isnt
}

/// Linear scan for a const-section entry matching a handle.
fn lookup_const_by_handle(h: Str) -> Maybe<&'static str> {
    for entry in static_entries() {
        if entry.hash == h {
            return Maybe::Is(entry.value);
        }
    }
    Maybe::Isnt
}

/// `no_std`-safe string equality.
#[rustfmt::skip]
fn str_eq(a: &str, b: &str) -> bool { // lint:allow(no-bare-numeric) lint:allow(arvo-types-only) lint:allow(no-bare-string) reason: interner-internal &str equality helper; returns bare bool because it is below the API boundary; tracked: #72
    let a = a.as_bytes();
    let b = b.as_bytes();
    if a.len() != b.len() {
        return false;
    }
    let mut i = 0;
    while i < a.len() {
        if a[i] != b[i] {
            return false;
        }
        i += 1;
    }
    true
}
