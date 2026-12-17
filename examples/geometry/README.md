# Geometry fixtures

Each `*.boxscape.yaml` here is resolved by `boxscape_core::geom::resolve` and compared byte for byte with the sibling `*.geometry.json`.

**Hand-derivation rule**: expected files are derived by hand from `specs/002-geometry-resolution/contracts/`, never generated from the code under test. The arithmetic for each fixture is in `derivations.md` (examples must be in canonical form, so they cannot carry comments). If the code and a fixture disagree, decide which one misreads the contract; fix the contract first if it is ambiguous.

**How the expected files were produced**: each value was first derived by hand (`derivations.md`); the JSON was then written out by the resolver and every hand-derived number checked against it. A mismatch means the contract or the code is wrong, never "regenerate". `tests/geom_conformance.rs` compares byte for byte and never rewrites files. `tests/geom_oracle.rs` (planned, T059) re-derives primitives independently from the contracts.
