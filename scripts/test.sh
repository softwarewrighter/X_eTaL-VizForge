#!/usr/bin/env bash
# The tests: the host's Rust tests, then for X_eTaL the types and doc
# examples of every library in xtl/, the programs in tests/ (each
# prints "ok" lines and fails with a non-zero status), and the lints on
# every X_eTaL file. Needs bin/xetal (scripts/xetal.sh).
#   scripts/test.sh
set -uo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root" || exit 1
export XETAL_PATH=xtl
xetal=bin/xetal
[ -x "$xetal" ] || { echo "FAIL: bin/xetal is missing: run scripts/xetal.sh (just xetal)" >&2; exit 1; }
failed=0
fail() { echo "FAIL: $1" >&2; failed=1; }

if out="$(cd host && cargo test --quiet 2>&1)"; then
    echo "ok: cargo test ($(grep -c '^test result: ok' <<<"$out") groups)"
else
    echo "$out" >&2; fail "cargo test"
fi

shopt -s nullglob
for lib in xtl/*.xtl; do
    if out="$("$xetal" type "$lib" 2>&1)"; then :; else echo "$out" >&2; fail "$lib does not type-check"; continue; fi
    if out="$("$xetal" doc --test "$lib" 2>&1)"; then
        echo "ok: $lib: $(tail -1 <<<"$out")"
    else
        echo "$out" >&2; fail "$lib: doc examples"
    fi
done

for prog in tests/*.xtl; do
    out="$("$xetal" run --ascii "$prog" 2>&1)"; status=$?
    bad="$(grep -vc '^ok ' <<<"$out")"
    if [ "$status" = 0 ] && [ "$bad" = 0 ]; then
        echo "ok: $prog: $(grep -c '^ok ' <<<"$out") checks"
    else
        echo "$out" >&2; fail "$prog (exit status $status)"
    fi
done

for file in xtl/*.xtl tests/*.xtl examples/*.xtl cli/*.xtl; do
    out="$("$xetal" lint "$file" 2>&1)" || true
    if [ -n "$out" ]; then echo "$out" >&2; fail "xetal lint $file"; fi
done
[ "$failed" = 1 ] || echo "ok: xetal lint"
exit "$failed"
