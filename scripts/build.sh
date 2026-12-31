#!/bin/bash
# Builds the mod. A Mac can build both platforms (Windows through MinGW), Windows only its own. Result: dist/<platform>/hello_height/, the folder to copy into the loader's mods/.
# Usage: scripts/build.sh [macos] [windows]     (default: both)
set -euo pipefail
cd "$(dirname "$0")/.."
id=hello_height

package() { # platform, built library, file name
    local out=dist/$1/$id
    rm -rf "$out"
    mkdir -p "$out"
    cp "$2" "$out/$3"
    cp mod.toml "$out/"
    echo "built $out/$3"
}

[[ $# -gt 0 ]] || set -- macos windows
for platform in "$@"; do
    case $platform in
        macos)
            MACOSX_DEPLOYMENT_TARGET=14.0 cargo build --release --target aarch64-apple-darwin
            package macos-arm64 target/aarch64-apple-darwin/release/lib$id.dylib $id.dylib ;;
        windows)
            target=x86_64-pc-windows-gnu
            [[ ${OS:-} != Windows_NT ]] || target=x86_64-pc-windows-msvc
            cargo build --release --target "$target"
            package windows-x64 "target/$target/release/$id.dll" $id.dll ;;
        *) echo "unknown platform: $platform" >&2; exit 2 ;;
    esac
done
