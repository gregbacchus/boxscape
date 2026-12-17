# Geometry fixtures

Each `*.boxscape.yaml` here is resolved by `boxscape_core::geom::resolve` and compared byte for byte with the sibling `*.geometry.json`.

**Hand-derivation rule**: expected files are derived by hand from `specs/002-geometry-resolution/contracts/`, never generated from the code under test. Each fixture starts with a comment block showing the arithmetic. If the code and a fixture disagree, decide which one misreads the contract; fix the contract first if it is ambiguous.
