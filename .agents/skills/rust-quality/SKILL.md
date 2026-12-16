---
name: rust-quality
description: Write and review Rust for boxscape and run the quality gates (fmt, clippy -D warnings, test, doc, deny). Use when writing, changing, or reviewing Rust code, adding dependencies, or before declaring work done.
---

# rust-quality

## Gates (run all, report real output)
```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --no-deps
cargo deny check   # when deps change
```

## Checklist
- Lints come from `[workspace.lints]`; new crates must set `[lints] workspace = true`.
- No `unwrap`/`expect`/`panic!`/unchecked indexing outside tests. Use `?` and typed errors (`thiserror` in libs).
- `boxscape-core` stays pure: no `std::fs`, `std::env`, `std::time`, network, or RNG (INV-D2). Put effects in cli/mcp.
- Deterministic collections (`BTreeMap`, `IndexMap`) wherever order can reach output (INV-D3).
- Newtypes for IDs, enums over strings, `#[non_exhaustive]` on growing public types, docs on every public item.
- New dependency: justify in the plan, check maintenance/license, prefer fewer features enabled.
- Never `println!` in MCP code paths; use `tracing` to stderr.
- Don't guess crate APIs: read docs.rs or the source in `~/.cargo/registry`.
