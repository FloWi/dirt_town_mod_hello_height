#!/bin/bash
# Prints the download's name without .zip, for example hello_height-0.1.0-dt-8bc760ee0dcf-macos-arm64.
# Usage: scripts/name.sh macos-arm64|windows-x64
set -euo pipefail
cd "$(dirname "$0")/.."
version=$(scripts/version.sh)
builds=$(scripts/game-builds.sh "${1:-}")
echo "hello_height-$version-dt-${builds%%$'\n'*}-$1"
