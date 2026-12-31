#!/bin/bash
# Builds the mod. A Mac can build both platforms (Windows through MinGW), Windows only its own. Result: dist/<platform>/hello_height/, the folder to copy into the loader's mods/.
# Usage: scripts/build.sh [macos] [windows]     (default: both)
set -euo pipefail
cd "$(dirname "$0")/.."
id=hello_height
version=$(scripts/version.sh)

commit() {
    git rev-parse HEAD 2>/dev/null || { echo unknown; return; }
    [[ -z $(git status --porcelain) ]] || echo "            plus uncommitted changes"
}

package() { # platform, built library, file name, Rust target
    local out=dist/$1/$id
    rm -rf "$out"
    mkdir -p "$out"
    cp "$2" "$out/$3"
    cp mod.toml "$out/"
    cat > "$out/BUILD.txt" <<END
Version:    $version
Commit:     $(commit)
Target:     $4
Rust:       $(rustc --version)
Game build: $(sed -n 's/^ *game_id: "\([0-9a-f]*\)".*/\1/p' src/ground.rs | sort -u | paste -sd ' ' -)
Loader API: MLApi $(sed -n 's/^pub const API_VERSION: c_int = \([0-9]*\);$/\1/p' src/api.rs) or newer
END
    echo "built $out/$3"
}

[[ $# -gt 0 ]] || set -- macos windows
for platform in "$@"; do
    case $platform in
        macos)
            MACOSX_DEPLOYMENT_TARGET=14.0 cargo build --release --target aarch64-apple-darwin
            package macos-arm64 target/aarch64-apple-darwin/release/lib$id.dylib $id.dylib aarch64-apple-darwin ;;
        windows)
            target=x86_64-pc-windows-gnu
            [[ ${OS:-} != Windows_NT ]] || target=x86_64-pc-windows-msvc
            cargo build --release --target "$target"
            package windows-x64 "target/$target/release/$id.dll" $id.dll "$target" ;;
        *) echo "unknown platform: $platform" >&2; exit 2 ;;
    esac
done
