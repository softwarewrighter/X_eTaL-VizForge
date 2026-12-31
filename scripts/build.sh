#!/usr/bin/env bash
# Build the host (host/) and link bin/vizforge to it. The host is built
# on X_eTaL's crates and on the extension bridge of X_eTaL-extensions,
# from their clones in work/ at the pinned commits; they and
# X_eTaL-libraries are fetched first when missing.
#   scripts/build.sh
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
[ -x "$root/bin/xetal" ] || "$root/scripts/xetal.sh" >&2
if [ ! -d "$root/work/extensions/work/xetal/components" ] || [ ! -d "$root/work/libraries/libs" ]; then
    "$root/scripts/siblings.sh" libraries extensions >&2
fi
(cd "$root/host" && cargo build --quiet)
mkdir -p "$root/bin"
ln -sfn "../host/target/debug/vizforge" "$root/bin/vizforge"
