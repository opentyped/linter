#!/bin/sh
# Install stopslop and mcp in ~/.local/bin. No sudo or shell configuration changes.
set -eu

fail() {
  echo "$*" >&2
  exit 1
}

bin=${STOPSLOP_BIN:-"$HOME/.local/bin"}
if [ -e "$bin/mcp" ] && [ ! -x "$bin/stopslop" ]; then
  fail "$bin/mcp already exists without Stopslop. Choose another STOPSLOP_BIN."
fi
version=${STOPSLOP_VERSION:-}
releases=https://github.com/opentyped/stopslop/releases
url=$releases/latest/download
if [ -n "$version" ]; then
  url=$releases/download/$version
fi

case "$(uname -sm)" in
  "Darwin arm64")   target=aarch64-apple-darwin ;;
  "Darwin x86_64")  target=x86_64-apple-darwin ;;
  "Linux aarch64"|"Linux arm64") target=aarch64-unknown-linux-gnu ;;
  "Linux x86_64"|"Linux amd64")  target=x86_64-unknown-linux-gnu ;;
  *) fail "Unsupported platform: $(uname -sm)" ;;
esac
archive=stopslop-$target.tar.gz

# Download into a temporary directory beside the destination.
mkdir -p "$bin"
bin=$(cd "$bin" && pwd)
work=$(mktemp -d "$bin/.stopslop.XXXXXXXX")
trap 'rm -rf "$work"' EXIT
cd "$work"
echo "Downloading $url/$archive"
curl -fsSL --retry 3 --max-time 120 -O "$url/SHA256SUMS"
curl -fsSL --retry 3 --max-time 120 -O "$url/$archive"

# Verify the archive before unpacking or running anything from it.
awk -v file="$archive" '$2 == file { print $1 "  " file }' SHA256SUMS > expected
[ -s expected ] || fail "Missing checksum for $archive"
if command -v sha256sum >/dev/null; then
  sha256sum -c expected
else
  shasum -a 256 -c expected
fi

# Check both versions before replacing either program.
tar -xzf "$archive" stopslop mcp
chmod 755 stopslop mcp
cli=$(./stopslop --version)
server=$(./mcp --version)
actual=${cli#stopslop }
[ "$server" = "mcp $actual" ] || fail "CLI and server versions differ"
if [ -n "$version" ] && [ "$version" != "v$actual" ]; then
  fail "Expected $version, got v$actual"
fi

for path in "$bin/stopslop" "$bin/mcp"; do
  [ ! -L "$path" ] || fail "$path is a symbolic link"
  [ ! -e "$path" ] || [ -f "$path" ] || fail "$path is not a regular file"
done
mv -f stopslop mcp "$bin/"
echo "Installed stopslop and mcp v$actual in $bin"
case ":$PATH:" in
  *":$bin:"*) ;;
  *) printf 'Add to PATH: export PATH="%s:$PATH"\n' "$bin" ;;
esac
