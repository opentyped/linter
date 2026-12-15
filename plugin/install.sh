#!/bin/sh
# Installs the linter that GitHub built: into LINTER_BIN, or ~/.local/bin.
#   curl -fsSL https://github.com/opentyped/linter/releases/latest/download/install.sh | sh
# LINTER_VERSION=v0.1.0 takes that release, and not the latest.
set -eu

releases=https://github.com/opentyped/linter/releases
version=${LINTER_VERSION:-}
bin=${LINTER_BIN:-$HOME/.local/bin}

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
curl -fsSL -o "$file" "$from/$file"
curl -fsSL -o SHA256SUMS "$from/SHA256SUMS"
grep " $file\$" SHA256SUMS > expected
if command -v sha256sum > /dev/null; then sha256sum -c expected > /dev/null; else shasum -a 256 -c expected > /dev/null; fi
tar -xzf "$file"
mkdir -p "$bin"
install -m 755 linter "$bin/linter"
echo "$("$bin/linter" --version) is in $bin"
case ":$PATH:" in *":$bin:"*) ;; *) echo "add it to PATH: export PATH=\"$bin:\$PATH\"" ;; esac
