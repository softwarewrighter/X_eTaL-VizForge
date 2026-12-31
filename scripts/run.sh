#!/usr/bin/env bash
# Run an X_eTaL program with the pinned xetal and the libraries in xtl/.
#   scripts/run.sh examples/tolerance.xtl [ARGS]
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
[ "$#" -ge 1 ] || { echo "usage: scripts/run.sh FILE [ARGS]" >&2; exit 2; }
[ -x "$root/bin/xetal" ] || "$root/scripts/xetal.sh" >&2
XETAL_PATH="$root/xtl${XETAL_PATH:+:$XETAL_PATH}" exec "$root/bin/xetal" run --ascii "$@"
