#!/bin/sh
# Installs the programs of a release, as GitHub built them: into STOPSLOP_BIN, or ~/.local/bin.
#   curl -fsSL https://github.com/opentyped/stopslop/releases/latest/download/install.sh | sh
# STOPSLOP_VERSION=v<version> takes that release, and not the latest.
set -eu

releases=https://github.com/opentyped/stopslop/releases
version=${STOPSLOP_VERSION:-}
bin=${STOPSLOP_BIN:-$HOME/.local/bin}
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

file=stopslop-$machine-$system.tar.gz
if [ -n "$version" ]; then from=$releases/download/$version; else from=$releases/latest/download; fi
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cd "$work"
curl -fsSL --max-time 60 -o "$file" "$from/$file"
curl -fsSL --max-time 60 -o SHA256SUMS "$from/SHA256SUMS"
grep " $file\$" SHA256SUMS > expected
if command -v sha256sum > /dev/null; then sha256sum -c expected > /dev/null; else shasum -a 256 -c expected > /dev/null; fi
mkdir programs && tar -xzf "$file" -C programs
# One that does not start here is not installed, and neither are the others.
for program in programs/*; do is=$("$program" --version); done
for program in programs/*; do install -m 755 "$program" "$bin/"; done
echo "$(cd programs && echo *) ${is#* } are in $bin"
case ":$PATH:" in *":$bin:"*) ;; *) echo "add it to PATH: export PATH=\"$bin:\$PATH\"" ;; esac
