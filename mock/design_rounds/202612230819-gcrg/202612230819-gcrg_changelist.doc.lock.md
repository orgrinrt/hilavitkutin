# doc changelist

Round topic `202612230819-gcrg_topic.one-seal-per-concept-and-no-marker-without-a-finding.md`, the only flat topic in `design_rounds/`.

## Changes proposed

### 1. `mock/crates/hilavitkutin-linking/DESIGN.md.tmpl`, the `LibrarySymbol` item of `## Public items`

The item says the marker is sealed and does not say by what. It gains one sentence: the seal is the crate's own, `SymbolSealed`, public in a private module, because the crate depends on no other hilavitkutin crate and a seal is only a seal where no other crate can name it. The count of public items stays eight, since no path outside the crate reaches the seal.

### 2. `mock/crates/hilavitkutin-build/DESIGN.md.tmpl`, the paragraph on `RUSTFLAGS_VAR`

The paragraph says the crate carries a `lint:allow` until `no-bare-static-str` knows a build-dependency-only crate. The lint knows it, so the paragraph says that the lint leaves the crate alone and why. The clause on the five option names goes with it: it said why they needed no marker, and nothing in the crate needs one.

### 3. No other document

`hilavitkutin-str/DESIGN.md.tmpl` and the engine's documents hold as they are: the interner's line gains a marker and the engine's test a ticket id, and neither changes what a design says.

## Not changed

No severity, no `exempt_crates` entry and no `SHAME.md.tmpl` entry.
