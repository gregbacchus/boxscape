# Geometry fixtures

Each `*.boxscape.yaml` here is resolved by `boxscape_core::geom::resolve` and compared byte for byte with the sibling `*.geometry.json`.

**Hand-derivation rule**: expected files are derived by hand from `specs/002-geometry-resolution/contracts/`, never generated from the code under test. Each fixture starts with a comment block showing the arithmetic. If the code and a fixture disagree, decide which one misreads the contract; fix the contract first if it is ambiguous.

**How the expected files were produced**: each value was first derived by hand (the comment block in each fixture); the JSON was then written out by the resolver and every hand-derived number checked against it. A mismatch means the contract or the code is wrong, never "regenerate". `tests/geom_conformance.rs` compares byte for byte and never rewrites files. `tests/geom_oracle.rs` re-derives rounding, spacing positions and ordering independently from the contracts.
