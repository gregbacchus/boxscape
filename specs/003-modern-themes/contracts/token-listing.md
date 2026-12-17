# Contract: Token listing

`boxscape_core::theme::token_listing(&Loaded) -> Vec<TokenInfo>`

- **Content**: every token in the merged table of the loaded stack (implicit default, listed themes, diagram `tokens`).
- **Order**: ascending by name (byte order). Deterministic.
- **Fields**: `name`; `kind` from the namespace (`colour`; `space`, `stroke`, `radius`, `marker`, `jump` are `length`; `font` and `slot` are `number` or `text` by value); `value` the final resolved value as written in the document; `source` the `$token` it was written as when it is a reference, else absent; `purpose` the catalogue text, absent for tokens the catalogue does not know; `origin` the reference of the defining theme (`boxscape/vivid@1`, `./acme.theme.yaml`) or `diagram`.
- **Catalogue**: a static table of purposes for every token any built-in defines. A test fails if a built-in defines a token with no entry, or the catalogue names a token no built-in defines.
- **Serialisation**: JSON with `schema_version: "1"`, the shape frontends will return unchanged. A JSON Schema is generated like other results.
- **Docs**: the generated themes reference lists, per built-in, every token with value and purpose, and every palette hue with its fill, ink and contrast ratio.
- **Out of scope**: CLI command and MCP tool (later frontend feature).
