# Research: Diagram File Format

Phase 0 output. Every decision resolves a question the spec deferred to planning. Facts marked **verified** were checked against crates.io / GitHub on 2026-12-17; **unverified** items become explicit spike or task items.

## R1. YAML parsing and emission

- **Decision**: Hand-written parser and emitter in `boxscape-core` for the restricted YAML subset (FR-001a). Use `saphyr-parser` only as a **dev-dependency conformance oracle**: every canonical document the emitter produces must also parse under a full YAML 1.2 parser to the same structure, and a corpus of rejected constructs must be rejected by ours.
- **Rationale**: The subset is small (block mappings, block sequences, plain/quoted scalars, `#` comments, no anchors/aliases/tags/merge keys/flow style/multi-doc). Hand-writing gives exact control over three hard requirements that off-the-shelf crates handle poorly: comment preservation attached to nodes (FR-001b), source spans for every node (located errors, FR-038), and rejection of excluded constructs with specific error codes. It also removes implicit-typing surprises (FR-001a): ours never coerces scalars; types come from the schema.
- **Facts (verified)**: `serde_yaml` 0.9.34 is marked `+deprecated` (last release 2024-03-25). `serde_yml` 0.0.13 is a deprecation shim. `serde_yaml_ng` 0.10.0 last released 2024-05-26. `saphyr` / `saphyr-parser` 0.4.1 (2026-11-25, MIT OR Apache-2.0) are actively maintained and YAML 1.2 compliant; whether they preserve comments is **unverified** and not needed under this decision. `marked-yaml` 0.8.0 (2025-05-26, MIT) gives spans but is a simplified YAML; not chosen to avoid coupling the contract to its simplifications.
- **Alternatives considered**: (a) `serde_yaml_ng`: no comments, no spans, accepts anchors/tags, so it would need pre-scanning. (b) `saphyr-parser` as the production parser: provides events with markers but no guaranteed comment support; we would still need our own emitter and comment model. (c) JSON/own grammar: rejected earlier by the user (Clarification 1).
- **Risk**: A custom parser is security-relevant (INV-S2). Mitigation: fuzz-style `proptest` on arbitrary bytes, depth/size limits enforced in the lexer, cross-check against the oracle.

## R2. Model ↔ file mapping (single source of truth for the schema)

- **Decision**: The typed model (`serde` + `schemars` derives) is the source of truth. The hand-written parser yields a generic `Node` tree (value + span + attached comments). The model is built by deserialising from `Node` through serde (with `serde_path_to_error`-style path tracking), and paths map back to spans for diagnostics. The canonical writer serialises model → ordered `Node` → YAML text, re-attaching comments by path.
- **Rationale**: Principle V requires schemas generated from code, not hand-maintained. Deriving the schema from the same types that deserialise the file keeps them from drifting (INV-C1). Canonical key order is declared once per type (field declaration order).
- **Alternatives**: hand-written model builder per element type (more code, drift risk); schema-first codegen (violates "schemas generated from code").
- **Amendment (implementation, feature 001)**: serde's `Deserializer` cannot satisfy FR-038 (all problems in one pass, located): serde stops at the first error in a struct and loses the node span. The model is therefore read by a **hand-written, error-accumulating reader** (`model/from_node.rs`) and written by a **hand-written canonical writer** (`canon.rs`); the model types still derive `Serialize` and `JsonSchema`, so the schema stays generated from code. Drift between the reader and the schema is closed by tests: the reader's accepted-property tables (`FIELDS` constants) must equal the generated schema's property names, and every fixture's model, serialised through serde, must equal the JSON form of its canonical `Node` tree.

## R3. Numeric determinism (applies from feature 002)

> **Superseded by feature 002 research R1**: the resolver uses integer arithmetic only, with exact integer square roots; `libm` and `f64` are not used.

- **Decision**: All authored and computed lengths are **decimal fixed-point**: `i64` thousandths of a diagram unit (`Len(i64)`, scale 1000). Files allow up to 3 decimal places (canonical form drops trailing zeros). Arithmetic is integer; multiplications/divisions round half away from zero at specified points. Trigonometry and square roots (ellipse anchors by angle, FR-025a; curved route sampling) use `libm` (pure Rust) in `f64`, with results rounded to thousandths immediately; no `f64` value ever escapes into stored or compared geometry.
- **Facts (verified)**: `libm` 0.2.16 (2026-03-17), pure Rust port. `fixed` 1.31.0 exists but is binary fixed-point, which cannot represent decimal authoring values exactly (0.1), so it is not used.
- **Rationale**: Same input → byte-identical output across platforms (INV-D1). Decimal scale makes authored values exact; `libm` removes platform libm variance.
- **Unverified / to check in tasks**: bit-identical `libm` results across Linux/macOS/Windows and x86/ARM via a CI matrix test of golden values.
- **Alternatives**: `f64` everywhere with rounding at output (drifts across platforms); CORDIC (no benefit over `libm`).

## R4. Reference text metrics (FR-016b; feature 002)

- **Decision**: Three reference families — `sans`, `serif`, `mono` — each with embedded **advance-width tables** (regular and bold) in 1/1000 em, generated once by an `xtask` from open-licensed fonts and checked into the repo as Rust data. Measurement = sum of advances × font size; no kerning, shaping, or hinting. Fallbacks: CJK, Hangul, full-width forms and emoji = 1.0 em; combining marks = 0; other unlisted code points = 0.6 em; right-to-left text measured identically (visual order is a renderer concern; width is order-independent). Theme font family names map to a reference family by generic keyword (`serif`, `monospace`, `sans-serif`) or by a built-in alias table; unknown names → `sans`.
- **Line breaking**: break opportunities only at ASCII space, after hyphen-minus, and at explicit newlines; no UAX #14. Words longer than the available width are placed on their own line and may overflow (reported as a warning). Ellipsis/truncation is not performed by the format.
- **Candidate fonts (licences unverified except Inter)**: sans: Inter (OFL-1.1, **verified** via GitHub); serif and mono: choose among Noto Serif / Source Serif and JetBrains Mono / DejaVu Sans Mono, all believed OFL or equivalent; **verify before bundling** (task). Only numeric metrics are embedded, not glyph outlines, which keeps redistribution simple, but the OFL attribution must still be retained.
- **Rationale**: Determinism without a text shaper dependency (INV-D2, INV-D1). Renderers using other fonts may look slightly different from the reference geometry; that is accepted and documented (spec Assumption).
- **Alternatives**: `rustybuzz`/`cosmic-text` (heavy, platform font discovery, non-deterministic); monospace-only (rejected, poor look).

## R5. Icons (FR-035, FR-035a; feature 005)

- **Decision**: Icons are namespaced `library:name`. Bundled libraries in a separate data crate `boxscape-icons` behind Cargo features: `lucide` (default), `simple-icons`, `devicon`. Cloud-provider architecture sets (AWS/Azure/GCP) are **not bundled in v1**; authors supply them as custom SVG. Library versions are pinned and recorded (`lucide@<ver>`) and an unknown-version reference is an error.
- **Facts (verified)**: Lucide: ISC licence (LICENSE file) with active development (pushed 2026-12-16). Simple Icons: CC0-1.0 for the artwork, but ships a **disclaimer that brand logos remain trademarks of their owners**; single-colour glyphs. Devicon: MIT, multi-colour technology logos, same trademark caveat. Cloud-provider icon terms: **unverified**, hence excluded.
- **Rationale**: Gives a UI set plus two product/technology sets with clear redistribution licences; keeps core small (INV-D2: core receives icon data through a trait; the icons crate is one provider).
- **Docs obligation**: licence notices and trademark disclaimer ship with the crate and appear on the website.

## R6. Core purity and I/O (INV-D2)

- **Decision**: `boxscape-core` performs no I/O. External content (theme files, SVG files, icon libraries, `extends` targets) is supplied through a `Resolver` trait implemented at the edges (CLI/MCP file loaders, test in-memory resolver, `boxscape-icons` provider). A document is parsed into a model with unresolved references; a separate `resolve_references(&Resolver)` step loads them and the validator reports missing ones (INV-D2, INV-S4).
- **Rationale**: Keeps the core pure and testable, and confines path validation to the edge.

## R7. Document structure and ordering (FR-003, FR-005)

- **Decision**: Elements live in **maps keyed by id**, not sequences. Canonical key order within a map is ascending id (bytewise). **Paint order and flow order are explicit properties** (`z` and `order`, integers, default 0, ties broken by id), not document order. Per-type property order is the field declaration order in the model.
- **Rationale**: FR-003 demands canonical ordering independent of authoring order; sequences would make document order semantically significant and make inserts shift lines. Maps keyed by id give one contiguous block per element and stable merges.
- **Trade-off (flagged for review)**: For auto-layout stacks, authors must give `order` when it differs from id order. Mitigation: a **suggested id scheme** and tooling that re-spaces `order` values (increments of 10) later. This is the largest ergonomic cost in the design and is called out in the plan's closing questions.
- **Alternatives**: sequence order significant (simpler for agents, but violates FR-003 and increases merge conflicts); fractional-index strings (more diff-stable but opaque to agents).

## R8. Value-form spelling (FR-011a to FR-011d)

- **Decision**: Compact scalar strings, unambiguously parsed:
  - fixed: `120`, `-8.5`
  - percent: `"40%"`
  - relative: `"web.right + 16"`, `"db.top - 8"`, `"web.title.bottom"` (reference = `id[.slot|anchor]`, optional signed offset written with spaces around the sign because ids may contain `-`; offset may be a token `+ $space-2`)
  - end-relative (connectors only): `"start + 20"`, `"end - 20"`
  - Percent, relative, and end-relative values are always quoted strings in canonical form; plain numbers are bare.
- **Rationale**: One line per property (diff size), easy for agents to write, and one small grammar to specify and test. Nested maps would triple line counts.
- **Alternatives**: nested `{ref: web.right, offset: 16}` maps (verbose); expression strings (violates FR-011b).

## R9. Resource limits (FR-039, INV-S1)

- **Decision** (defaults, enforced in parser/validator, overridable only downward by callers): a **deterministic work budget** of 50 000 000 counted operations (lexer tokens, parser nodes, validator visits) as the core's stand-in for a time limit, since the pure core has no clock (INV-D2); wall-clock timeouts are enforced by the CLI/MCP frontends; document ≤ 4 MiB; element nesting depth ≤ 32; elements ≤ 20 000; connectors ≤ 20 000; any scalar string ≤ 64 KiB; per-connector waypoints ≤ 64; stylesheet rules ≤ 5 000 per layer; theme `extends` depth ≤ 8; custom SVG ≤ 256 KiB each and ≤ 4 MiB in total; relative-reference chain depth ≤ 64. Exceeding any → `limit.*` error (exit code 5 at the CLI later).
- **Rationale**: Comfortably above realistic diagrams (SC-010 uses 5 000 elements), small enough to bound memory/time for untrusted input (Principle VI). Numbers are provisional and recorded in one `Limits` struct so they can be tuned without format changes.

## R10. Cascade implementation

- **Decision**: Resolve styles in a fixed pipeline: collect layers (built-in/extended themes in order → diagram stylesheet → container-scoped stylesheets from root to leaf → inline), sort rules by (layer rank, scope depth, specificity, source order), apply per property. Specificity = (id selectors, class selectors, type selectors, slot selectors, combinator depth) compared lexicographically. Implicit classes assigned by the format: `depth-N`, `side-left`/`side-right` (mind maps), `first-child`-style classes are not provided (no pseudo-classes, FR-018a).
- **Rationale**: Deterministic and cheap; cleanly testable with table-driven fixtures.

## R11. Test tooling

- **Decision**: `insta` (snapshots of diagnostics, canonical output, resolved geometry), `proptest` (round-trip, fuzz-clean parser, resolution invariants), `saphyr-parser` (oracle, dev-only), `diffy` (three-way text merge via `diffy::merge` for merge-cleanliness tests, dev-only; avoids depending on a `git` binary). **Verified** 2026-12-17: version 0.5.2 (2026-08-31), licence `MIT OR Apache-2.0`, MSRV 1.85 (equal to the workspace MSRV), not yanked, one required dependency (`hashbrown`) plus optional `anstyle`/`zlib-rs`; `cargo deny check` in T001 still confirms the transitive tree, `schemars` + `serde_json` (schema generation, tests). All **verified** current on crates.io: schemars 1.2.3, insta 1.49.0, proptest 1.12.0.
- **Rationale**: Matches `AGENTS.md` testing policy.

## R12. Diagnostics

- **Decision**: Core defines a `Diagnostic { code, severity, message, hint, location }` type (serde-serialisable, stable codes catalogued in `contracts/errors.md`). Human-friendly rendering (e.g. `annotate-snippets`, **verified** 0.12.18) is an edge concern for the CLI feature and not a dependency of core.
- **Rationale**: Principle I, INV-C2, INV-I4.

## R13. Open items carried to tasks (spikes, not blockers)

1. Verify licences of the chosen serif and mono reference fonts; record in `NOTICE`.
2. Cross-platform `libm` golden-value CI test.
3. Decide the algorithms' numeric constants (auto-place step, candidate order, mind-map spacing defaults) during contracts review; defaults proposed in `contracts/algorithms.md`.
4. Confirm that `serde_path_to_error` (or an in-house equivalent) gives paths precise enough to map to spans.
