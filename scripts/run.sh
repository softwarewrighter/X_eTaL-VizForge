#!/usr/bin/env bash
# Run an X_eTaL program with vizforge: the pinned X_eTaL, the libraries
# in xtl/ and the host services.
#   scripts/run.sh examples/tolerance.xtl [ARGS]
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
[ "$#" -ge 1 ] || { echo "usage: scripts/run.sh FILE [ARGS]" >&2; exit 2; }
[ -x "$root/bin/vizforge" ] || "$root/scripts/build.sh" >&2
exec "$root/bin/vizforge" xetal run --ascii "$@"
