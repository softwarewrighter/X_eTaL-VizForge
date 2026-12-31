#!/usr/bin/env bash
# The full gate (CLAUDE.md, "Checks"). Every check runs, so one run
# shows everything that is wrong; the last line is "gate: ok" or
# "gate: FAILED" with the checks that failed.
#   scripts/gate.sh
# Not checked here, because only a person or an agent can: that the
# docs were updated when behavior changed, and that the commit has its
# CHANGES.md entry and its .agentrail/ files.
set -uo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root" || exit 1
failed=()
step() { # name, command...
    local name="$1"; shift
    echo "== $name"
    "$@" || failed+=("$name")
}
checklist() {
    local out
    out="$(sw-checklist 2>&1)"; local status=$?
    tail -4 <<<"$out"
    [ "$status" = 0 ] || { echo "$out" >&2; return 1; }
}

scripts/tools.sh || { echo "gate: FAILED (tools missing)"; exit 1; }
step "pinned xetal" scripts/xetal.sh
step "pinned siblings" scripts/siblings.sh libraries extensions
step "format" bash -c 'cd host && cargo fmt --all -- --check'
step "warnings" scripts/warnings.sh
step "build" scripts/build.sh
step "tests" scripts/test.sh
step "goldens" env GATE_BUILT=1 scripts/reg.sh run
step "sw-checklist" checklist
step "markdown" scripts/docs.sh

if [ "${#failed[@]}" -eq 0 ]; then
    echo "gate: ok"
else
    echo "gate: FAILED: ${failed[*]}"
    exit 1
fi
