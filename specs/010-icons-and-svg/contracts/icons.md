# Contract: icons (feature 010)

## Names

`library:name`. Libraries: `ai`, `aws`, `azure`, `file`, `gcp`, `k8s`, `lucide` (bundled) and `brand`
(installed). `name` is the upstream slug without its library prefix (`azure-entra-connect` is
`azure:entra-connect`).

## Use

```yaml
elements:
  fn:
    type: icon
    icon: aws:aws-lambda
    text: Resize        # optional caption below
  api:
    type: box
    icon: lucide:globe  # left of the text
    text: API
```

An icon element is 48 x 48 by default; connectors attach to its square. Single-color `lucide` and
`ai` icons take `text.color`; all others keep their own colors and shapes.

## Diagnostics

- `ref.unknown_icon`: no such name; the hint lists close matches.
- `icon.pack_not_installed`: a `brand:` icon with no brand pack; the hint gives
  `boxscape icons install brands`.

## Search

`boxscape icons search <words>` and MCP `find_icon` list matching names by slug, title, alias and
category, ordered by match quality then name.
