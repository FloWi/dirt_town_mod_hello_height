#!/bin/bash
# Tests the built plugin for this platform against a fake loader. Run scripts/build.sh first.
# With --compile-only on a Mac, checks that the Windows test programs compile (MinGW); they need Windows to run.
set -euo pipefail
cd "$(dirname "$0")/.."
out=target/fake_loader
mkdir -p "$out"
flags=(-Wall -Wextra -O1 tests/fake_loader.c)

if [[ ${1:-} == --compile-only ]]; then
    x86_64-w64-mingw32-gcc "${flags[@]}" -DFAKE_VERSION_DLL -shared -o "$out/version.dll"
    x86_64-w64-mingw32-gcc "${flags[@]}" -o "$out/fake_loader.exe"
    exit
elif [[ ${OS:-} == Windows_NT ]]; then
    flags+=(-D_CRT_SECURE_NO_WARNINGS)
    clang "${flags[@]}" -DFAKE_VERSION_DLL -shared -o "$out/version.dll"
    clang "${flags[@]}" -o "$out/fake_loader.exe"
    program=$out/fake_loader.exe
    plugin=dist/windows-x64/hello_height/hello_height.dll
else
    xcrun clang "${flags[@]}" -o "$out/fake_loader"
    program=$out/fake_loader
    plugin=dist/macos-arm64/hello_height/hello_height.dylib
fi

pids=()
for s in seated on-foot-no-height wrong-bytes unknown-build no-position no-site no-key; do
    "$program" "$plugin" "$s" &
    pids+=($!)
done
failed=0
for p in "${pids[@]}"; do wait "$p" || failed=1; done
[[ $failed == 0 ]] && echo "all scenarios passed" || echo "some scenarios FAILED"
exit $failed
