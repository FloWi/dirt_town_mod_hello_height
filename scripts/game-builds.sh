#!/bin/bash
# Prints the game builds the mod has a ground() address for, newest first, one per line.
# Usage: scripts/game-builds.sh macos-arm64|windows-x64
set -euo pipefail
cd "$(dirname "$0")/.."
case ${1:-} in
    macos-arm64) table='^#\[cfg\(.*target_os = "macos"' ;;
    windows-x64) table='^#\[cfg\(.*windows' ;;
    *) echo "unknown platform: ${1:-}" >&2; exit 2 ;;
esac
# From the platform's cfg line to the end of its table.
ids=$(sed -nE "/$table/,/\];$/s/.*game_id: \"([^\"]*)\".*/\1/p" src/ground.rs)
[[ -n $ids ]] || { echo "no game build for $1 in src/ground.rs" >&2; exit 1; }
while read -r id; do
    [[ $id =~ ^[0-9a-f]{12}$ ]] || { echo "src/ground.rs: '$id' is not a build ID" >&2; exit 1; }
done <<< "$ids"
echo "$ids"
