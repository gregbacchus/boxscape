# Tasks: Icons and SVG (010)

## Phase 1: bundled icons as elements (stories 1 to 3)
- [x] T001 `cargo xtask icons`: deterministic packs and notices
- [x] T002 Failing tests, then pack reading and name lookup with suggestions
- [x] T003 `type: icon` element: reader, canonical form, layout, geometry
- [x] T004 Rendering with resvg
- [x] T005 Examples, snapshots, docs, skill

## Phase 2: icons on other elements and search
- [x] T006 `icon:` on boxes, container titles and table headers
- [x] T007 `icons search` in the CLI and `find_icon` in MCP
- [x] T008 Original `ai:` component set
- [x] T009 Docs and skills

## Phase 3: brand pack
- [x] T010 `icons install brands` (CLI and MCP), license allowlist notice per icon
- [x] T011 `icon.pack_not_installed`, docs and skills

## Phase 4: custom SVG (story 4)
- [x] T012 Validation and limits
- [x] T013 Element, anchors, scaling, docs and skills

## Deferred

Not built in 010, and to be specified before they are: other installable sets (FR-007), recording a
set's version in a diagram (FR-008; versions are fixed per boxscape release), anchor ranges and the
ellipse anchor family on art (001 FR-025, FR-025a), and SVG used as an `icon:`.
