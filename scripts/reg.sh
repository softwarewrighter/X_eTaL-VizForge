#!/usr/bin/env bash
# Wrap reg-rs so that the goldens live in the repository under reg/.
#   scripts/reg.sh run            # build, then run every golden
#   scripts/reg.sh <reg-rs args>  # any other reg-rs command
# A golden's command runs from the repository root against
# bin/vizforge and bin/xetal, with xtl/ on XETAL_PATH. Create one only
# after its output was reviewed; rebase only when a change is intended,
# and say so in the commit message (CLAUDE.md).
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"
export REG_RS_DATA_DIR="$root/reg"
export XETAL_PATH=xtl
command -v reg-rs >/dev/null || { echo "reg-rs not found on PATH" >&2; exit 127; }
[ "${GATE_BUILT:-}" = 1 ] || scripts/build.sh
if [ "${1:-}" = "run" ] && [ "$#" -eq 1 ]; then
    # In parallel: every golden writes only under its own path.
    ulimit -n 4096 2>/dev/null || true
    exec reg-rs run -p .rgt --parallel
fi
exec reg-rs "$@"
