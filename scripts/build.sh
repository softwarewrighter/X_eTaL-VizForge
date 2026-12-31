#!/usr/bin/env bash
# Build the host (host/, a debug build) and link bin/vizforge to it.
#   scripts/build.sh
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
(cd "$root/host" && cargo build --quiet)
mkdir -p "$root/bin"
ln -sfn "../host/target/debug/vizforge" "$root/bin/vizforge"
