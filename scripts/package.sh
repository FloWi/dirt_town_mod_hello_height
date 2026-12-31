#!/bin/bash
# Packs dist/<platform>/hello_height for a release: one zip per platform and SHA256SUMS in dist/release/.
set -euo pipefail
cd "$(dirname "$0")/.."
version=$(scripts/version.sh)
out=$PWD/dist/release
rm -rf "$out"
mkdir -p "$out"
for platform in macos-arm64 windows-x64; do
    mod=dist/$platform/hello_height
    [[ -f $mod/mod.toml && -f $mod/BUILD.txt && -f $mod/LICENSE ]] || { echo "missing build: $mod" >&2; exit 1; }
    grep -qx "Version:    $version" "$mod/BUILD.txt" || { echo "$mod is not version $version" >&2; exit 1; }
    name=$(scripts/name.sh "$platform")
    (cd "dist/$platform" && zip -qrX "$out/$name.zip" hello_height)
done
cd "$out"
shasum -a 256 -- *.zip > SHA256SUMS
cat SHA256SUMS
