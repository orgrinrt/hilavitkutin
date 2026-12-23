# source changelist

Round topic `202612230819-gcrg_topic.one-seal-per-concept-and-no-marker-without-a-finding.md`, doc changelist `202612230819-gcrg_changelist.doc.lock.md`.

## Changes

### 1. The seal of the symbol marker is named for what it seals

`crates/hilavitkutin-linking/src/symbol.rs`: `pub(crate) trait Sealed` in the private module `sealed` becomes `pub trait SymbolSealed`, the bound on `LibrarySymbol` and the macro's impls name it, and the `#[allow(private_bounds)]` on `LibrarySymbol` goes. The set of types that implement `LibrarySymbol` does not change.

`LibrarySymbol` gains a doctest pair: a function that takes a `LibrarySymbol` accepts an `extern "C"` function pointer, and a `compile_fail,E0277` block implements the trait for a type of its own.

Verification: `git grep -n "private_bounds" -- mock/crates` returns nothing; `cargo mock` reports no `single-source` finding; with the `SymbolSealed` supertrait taken off, the `compile_fail` doctest fails.

### 2. The markers of the build crate that suppress nothing go

`crates/hilavitkutin-build/src/bootstrap.rs`, `generated.rs`, `pragma.rs`, `set.rs` and `wiring.rs`: the ten `lint:allow(no-bare-static-str)` markers go, each with its comment. `script_tools.rs`: the same name goes from the one marker that holds two more, which stay.

Verification: `git grep -n "lint:allow(no-bare-static-str)" -- mock/crates/hilavitkutin-build` returns nothing, and `cargo mock --lint-only --strict` exits 0 with no `no-bare-static-str` finding.

### 3. The interner's domain value carries its marker

`crates/hilavitkutin-str/src/interner.rs`: `type Value = str` of `StrDomain` takes a `lint:allow(no-bare-string)` with the reason that it is the definition site of the string domain.

Verification: `cargo mock --lint-only --strict` reports no `no-bare-string` finding, where it reported this line before.

### 4. The convergence test names the ticket of its gap

`mock/catalogue.md` and `crates/hilavitkutin/tests/gate2_convergence.rs`: the row and the `#[ignore]` of `a_single_trunk_phase_is_walked_from_head_and_tail` take the id of the ticket that tracks the gap. The test asserts what it asserted and stays ignored.

Verification: `cargo mock` reports no `catalogue-ignore` finding.

## Tests

The suites of `hilavitkutin-linking`, `hilavitkutin-build`, `hilavitkutin-str` and `hilavitkutin`, then the whole of `cargo mock test`.

## Out of scope

Comments in `crates/hilavitkutin` that cite a number of the old tracker and sit on no ignored test.
