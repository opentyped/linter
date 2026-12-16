#!/bin/sh
# Installs the programs that GitHub built, `linter`, `search`, `architect` and `mcp`: into LINTER_BIN, or
# ~/.local/bin.
#   curl -fsSL https://github.com/opentyped/linter/releases/latest/download/install.sh | sh
# LINTER_VERSION=v<version> takes that release, and not the latest.
set -eu

releases=https://github.com/opentyped/linter/releases
version=${LINTER_VERSION:-}
bin=${LINTER_BIN:-$HOME/.local/bin}
mkdir -p "$bin"
bin=$(cd "$bin" && pwd)

case "$(uname -s)" in
  Darwin) system=apple-darwin ;;
  Linux) system=unknown-linux-gnu ;;
  *) echo "there is no build for $(uname -s)" >&2; exit 1 ;;
esac
case "$(uname -m)" in
  arm64 | aarch64) machine=aarch64 ;;
  x86_64 | amd64) machine=x86_64 ;;
  *) echo "there is no build for $(uname -m)" >&2; exit 1 ;;
esac

file=linter-$machine-$system.tar.gz
if [ -n "$version" ]; then from=$releases/download/$version; else from=$releases/latest/download; fi
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"
curl -fsSL --max-time 60 -o "$file" "$from/$file"
curl -fsSL --max-time 60 -o SHA256SUMS "$from/SHA256SUMS"
grep " $file\$" SHA256SUMS > expected
if command -v sha256sum > /dev/null; then sha256sum -c expected > /dev/null; else shasum -a 256 -c expected > /dev/null; fi
tar -xzf "$file"
# One that does not start here is not installed.
for name in linter search architect mcp; do is=$("./$name" --version); done
for name in linter search architect mcp; do install -m 755 "$name" "$bin/$name"; done
echo "linter, search, architect and mcp ${is#* } are in $bin"
case ":$PATH:" in *":$bin:"*) ;; *) echo "add it to PATH: export PATH=\"$bin:\$PATH\"" ;; esac
