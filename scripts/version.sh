#!/bin/bash
# Prints the mod's version. Fails if Cargo.toml and mod.toml, or a tag given as argument (v1.2.3), disagree.
set -euo pipefail
cd "$(dirname "$0")/.."
read_version() { sed -n 's/^version = "\(.*\)"$/\1/p' "$1" | head -n 1; }
cargo=$(read_version Cargo.toml)
mod=$(read_version mod.toml)
if [[ ! $cargo =~ ^[0-9]+\.[0-9]+\.[0-9]+$ ]]; then echo "Cargo.toml: '$cargo' is not a version like 1.2.3" >&2; exit 1; fi
if [[ $mod != "$cargo" ]]; then echo "mod.toml has version '$mod', Cargo.toml has '$cargo'" >&2; exit 1; fi
if [[ $# -gt 0 && $1 != "v$cargo" ]]; then echo "The tag is '$1', but the version is '$cargo'" >&2; exit 1; fi
echo "$cargo"
