#!/bin/sh
# Install both programs in ~/.local/bin. Set STOPSLOP_BIN or STOPSLOP_VERSION=vX.Y.Z to override.
set -eu

fail() { printf 'Stopslop: %s\n' "$*" >&2; exit 1; }

case "$(uname -s)" in
  Darwin) system=apple-darwin ;;
  Linux) system=unknown-linux-gnu ;;
  *) fail "No build for $(uname -s). Choose macOS or Linux with glibc." ;;
esac
case "$(uname -m)" in
  arm64 | aarch64) machine=aarch64 ;;
  x86_64 | amd64) machine=x86_64 ;;
  *) fail "No build for $(uname -m). Choose arm64 or x86_64." ;;
esac

for tool in curl tar gzip awk; do
  command -v "$tool" >/dev/null || fail "Install $tool and try again."
done
if command -v sha256sum >/dev/null; then
  verify() { sha256sum -c expected; }
elif command -v shasum >/dev/null; then
  verify() { shasum -a 256 -c expected; }
else
  fail "Install sha256sum or shasum to verify the download."
fi

releases=https://github.com/opentyped/stopslop/releases
version=${STOPSLOP_VERSION:-}
from=$releases/latest/download
if [ -n "$version" ]; then from=$releases/download/$version; fi
file=stopslop-$machine-$system.tar.gz
bin=${STOPSLOP_BIN:-$HOME/.local/bin}
mkdir -p "$bin"
bin=$(cd "$bin" && pwd)
work=$(mktemp -d "$bin/.stopslop.XXXXXXXX")
trap 'rm -rf "$work"' EXIT
cd "$work"

fetch() {
  curl -fsSL --retry 3 --connect-timeout 15 --max-time 120 -o "$1" "$from/$1" ||
    fail "Could not download $from/$1"
}
printf 'Downloading Stopslop %s for %s…\n' "${version:-latest}" "$machine-$system"
fetch SHA256SUMS
awk -v file="$file" '$2 == file { print $1 "  " file }' SHA256SUMS > expected
[ -s expected ] || fail "No checksum for $file in $from/SHA256SUMS"
fetch "$file"
verify >/dev/null || fail "Checksum verification failed for $file. Nothing installed."
tar -xzf "$file" stopslop mcp

# Verify both executables before replacing either installed program.
cli=$(./stopslop --version) || fail "Cannot run stopslop on this system. Linux builds require glibc."
server=$(./mcp --version) || fail "Cannot run the MCP server on this system."
actual=${cli#stopslop }
[ "$server" = "mcp $actual" ] || fail "The CLI and MCP server versions differ."
[ -z "$version" ] || [ "$version" = "v$actual" ] || fail "Expected $version, got v$actual."
chmod 755 stopslop mcp
for program in stopslop mcp; do
  [ ! -d "$bin/$program" ] || fail "$bin/$program is a directory."
done
mv -f stopslop mcp "$bin/"
printf 'Installed stopslop and mcp %s in %s\n' "$actual" "$bin"
case ":$PATH:" in
  *":$bin:"*) ;;
  *) printf 'Add to your PATH with\n  export PATH="%s:$PATH"\n' "$bin" ;;
esac
