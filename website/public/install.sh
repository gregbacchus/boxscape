#!/bin/sh
# Install the boxscape CLI from GitHub Releases (Linux and macOS).
#   curl -fsSL https://gregbacchus.github.io/boxscape/install.sh | sh
# Environment:
#   BOXSCAPE_VERSION      release tag to install (default: latest), e.g. v0.1.0
#   BOXSCAPE_INSTALL_DIR  target directory (default: $HOME/.local/bin)
set -eu

repo="gregbacchus/boxscape"
dir="${BOXSCAPE_INSTALL_DIR:-$HOME/.local/bin}"

err() { echo "error: $*" >&2; exit 1; }

case "$(uname -s)" in
  Linux) os="unknown-linux-gnu" ;;
  Darwin) os="apple-darwin" ;;
  *) err "unsupported OS $(uname -s); on Windows use install.ps1" ;;
esac
case "$(uname -m)" in
  x86_64 | amd64) arch="x86_64" ;;
  aarch64 | arm64) arch="aarch64" ;;
  *) err "unsupported architecture $(uname -m)" ;;
esac
target="$arch-$os"
asset="boxscape-$target.tar.gz"

if [ -n "${BOXSCAPE_VERSION:-}" ]; then
  base="https://github.com/$repo/releases/download/$BOXSCAPE_VERSION"
else
  base="https://github.com/$repo/releases/latest/download"
fi

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

echo "Downloading $asset" >&2
curl -fsSL "$base/$asset" -o "$tmp/$asset" || err "download failed: $base/$asset"
curl -fsSL "$base/$asset.sha256" -o "$tmp/$asset.sha256" || err "checksum download failed"

expected="$(cut -d ' ' -f 1 "$tmp/$asset.sha256")"
if command -v sha256sum >/dev/null 2>&1; then
  actual="$(sha256sum "$tmp/$asset" | cut -d ' ' -f 1)"
else
  actual="$(shasum -a 256 "$tmp/$asset" | cut -d ' ' -f 1)"
fi
[ "$expected" = "$actual" ] || err "checksum mismatch for $asset"

tar -xzf "$tmp/$asset" -C "$tmp"
mkdir -p "$dir"
install -m 755 "$tmp/boxscape" "$dir/boxscape"

echo "Installed boxscape to $dir/boxscape" >&2
case ":$PATH:" in
  *":$dir:"*) ;;
  *) echo "Add $dir to your PATH to run it." >&2 ;;
esac
