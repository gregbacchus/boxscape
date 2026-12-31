# Feature Specification: Icons and Custom SVG Objects

**Feature Branch**: `010-icons-and-svg`

**Created**: 2026-12-30

**Status**: Draft

**Input**: "Add support for sequence diagrams, icons and SVGs - mindmaps can wait." Icon sets: "Lucide, brand logos, and most importantly cloud infra, e.g. AWS, Google Cloud, Azure, Entra, and others; include new things to do with AI and agentic flows, e.g. all the components related to them. There should be libraries for much of this." SVG means SVG objects placed in a diagram; SVG output is out of scope.

Seeded from `specs/001-diagram-file-format/spec.md`: User Story 8, FR-025 to FR-025b, FR-035 to FR-036, and the icon slot of FR-015a.

## User Scenarios & Testing *(mandatory)*

### User Story 1 - Name an icon (Priority: P1)

An agent writes `library:name` and gets the icon, on its own or on a box, container or table header.

**Acceptance Scenarios**:

1. **Given** a known name, **When** rendered, **Then** the icon appears and connectors can attach to it.
2. **Given** an unknown name, **When** validated, **Then** the error suggests close matches.
3. **Given** a concept in words ("vector store"), **When** the agent searches, **Then** matching icon names are listed.

### User Story 2 - Cloud architecture (Priority: P1)

An agent draws AWS, Azure, Entra or Google Cloud architecture with each vendor's official service icons.

**Acceptance Scenarios**:

1. **Given** the vendor's set is available, **When** a diagram names a service, **Then** the official icon is drawn unmodified.
2. **Given** a brand logo and no brand set installed, **When** validated or rendered, **Then** the error says exactly how to install it.

### User Story 3 - AI and agentic components (Priority: P1)

An agent draws agentic systems: model providers, and components such as agent, sub-agent, orchestrator, tool, MCP server, memory, vector store, retriever, prompt, guardrail, evaluator, human approval and queue.

**Acceptance Scenarios**:

1. **Given** a component name from the `ai` library, **When** rendered, **Then** a distinct icon appears.

### User Story 4 - Custom SVG (Priority: P2)

An agent supplies its own SVG as an object or an icon, with named anchors for connectors.

**Acceptance Scenarios**:

1. **Given** an SVG with declared anchors, **When** resized, **Then** anchors keep their place on the art.
2. **Given** an SVG with scripts, event handlers or external references, **When** validated, **Then** it is rejected.
3. **Given** an SVG with no usable bounds or past the size limits, **When** validated, **Then** the error says which.

## Requirements *(mandatory)*

- **FR-001**: Icons MUST be referenced by namespaced, versioned name (001 FR-035).
- **FR-002**: An icon MUST be usable alone and on a box, a container's `icon` slot and a table or entity header.
- **FR-003**: These MUST work with no setup: AWS, Azure (which carries the Entra icons), Google Cloud, Kubernetes, file types, Lucide for general UI icons, and an original set of AI/agentic components.
- **FR-004**: Single-color icons MUST take their color from the theme; full-color vendor icons MUST keep their colors and shape.
- **FR-005**: Agents MUST be able to search icons by name and keyword, from the CLI and MCP.
- **FR-006**: Brand logos (including AI provider logos) MUST be installed explicitly. Using one that is not installed MUST fail with an error that says how to install it. The general-purpose UI icons of the upstream brand source are not used.
- **FR-007**: Other sets MUST be addable the same way, without a new boxscape release.
- **FR-008**: Rendering MUST stay deterministic: a diagram records which version of each added set it needs, and a mismatch is reported.
- **FR-009**: The core library MUST NOT access the network (constitution).
- **FR-010**: Custom SVG MUST be validated and bounded (001 FR-036, INV-S3) and MUST support declared anchors and aspect-preserving scaling (001 FR-025, FR-025b).
- **FR-011**: Every bundled set MUST carry its license and attribution.
- **FR-012**: Additive within format version 0.1. Documentation, examples and shipped skills updated in the same change.

## Success Criteria *(mandatory)*

- **SC-001**: An agent finds and places an icon for each AI component in story 3 without reading the icon files.
- **SC-002**: Identical input and installed sets produce identical image bytes.
- **SC-003**: No hostile SVG in the test corpus renders or reads anything outside itself.

## Assumptions

- SVG output is a separate, later feature.
- Bundling the Azure and Entra icons is the maintainer's decision, made knowing Microsoft's terms limit copying and distribution (research.md).
- Trademarks remain their owners'; bundling a logo grants no right to it.
