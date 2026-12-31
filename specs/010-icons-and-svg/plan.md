# Implementation Plan: Icons and SVG (010)

Spec: [spec.md](spec.md). Research: [research.md](research.md). Contract: [contracts/icons.md](contracts/icons.md).

- **Packs**: `cargo xtask icons` turns the pinned upstream tarballs (`@thesvg/icons`, `lucide-static`)
  into deterministic compressed files under `crates/boxscape-core/icons/`, committed, with license
  notices. Upstream SVG bytes are stored unmodified (AWS is no-derivatives).
- **Rendering**: `resvg`/`usvg` (tiny-skia 0.11, already used), default features off: no text,
  no fonts, no external resources. New dependencies, checked with `cargo deny`.
- **Model**: `type: icon` element; `icon:` on box, container and table header.
- **Brands**: `boxscape icons install brands` downloads the pinned tarball, checks its hash and
  writes a pack to the icon directory (`--from FILE` when offline). The core only reads packs through
  a resolver; it never touches the network.
- **New dependencies**: `resvg` (drawing), `miniz_oxide` (packs); `ureq`, `flate2`, `tar` and `sha2`,
  in the `boxscape-brands` crate only, so the core stays offline.
- **Custom SVG**: validated against an allowlist before parsing; declared anchors in viewBox units.
- **AI components**: an original set drawn on Lucide's 24-unit grid.
