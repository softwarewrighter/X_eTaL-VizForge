#!/usr/bin/env bash
# The tests: the host's Rust tests, then for X_eTaL the types of every
# file, the doc examples of every library (xtl/, and the commands'
# libraries in cli/, whose names start with a capital), the programs in tests/ (each
# prints "ok" lines and fails with a non-zero status), and the lints on
# every X_eTaL file. The programs in bench/ are type-checked and linted,
# not run: scripts/speed.sh runs them. X_eTaL runs in bin/vizforge, which is the pinned
# X_eTaL with the host services (scripts/build.sh).
#   scripts/test.sh
set -uo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root" || exit 1
scripts/build.sh || { echo "FAIL: the host does not build" >&2; exit 1; }
# bench/image-ext.xtl imports the image extension's library, which is
# in the pinned X_eTaL-extensions clone.
xetal() {
    case "${*: -1}" in
        bench/image-ext.xtl) XETAL_PATH=work/extensions/extensions/image/lib bin/vizforge xetal "$@" ;;
        *) bin/vizforge xetal "$@" ;;
    esac
}
failed=0
fail() { echo "FAIL: $1" >&2; failed=1; }

if out="$(cd host && cargo test --quiet 2>&1)"; then
    echo "ok: cargo test ($(grep -c '^test result: ok' <<<"$out") groups)"
else
    echo "$out" >&2; fail "cargo test"
fi

shopt -s nullglob
for file in xtl/*.xtl cli/*.xtl examples/*.xtl tests/*.xtl bench/*.xtl reg/src/*.xtl; do
    if out="$(xetal type "$file" 2>&1)"; then :; else echo "$out" >&2; fail "$file does not type-check"; fi
done
[ "$failed" = 1 ] || echo "ok: xetal type"

for lib in xtl/*.xtl cli/[[:upper:]]*.xtl; do
    if out="$(xetal doc --test "$lib" 2>&1)"; then
        echo "ok: $lib: $(tail -1 <<<"$out")"
    else
        echo "$out" >&2; fail "$lib: doc examples"
    fi
done

for prog in tests/*.xtl; do
    out="$(xetal run --ascii "$prog" 2>&1)"; status=$?
    bad="$(grep -vc '^ok ' <<<"$out")"
    if [ "$status" = 0 ] && [ "$bad" = 0 ]; then
        echo "ok: $prog: $(grep -c '^ok ' <<<"$out") checks"
    else
        echo "$out" >&2; fail "$prog (exit status $status)"
    fi
done

for file in xtl/*.xtl tests/*.xtl examples/*.xtl cli/*.xtl bench/*.xtl; do
    out="$(xetal lint "$file" 2>&1)" || true
    if [ -n "$out" ]; then echo "$out" >&2; fail "xetal lint $file"; fi
done
[ "$failed" = 1 ] || echo "ok: xetal lint"
exit "$failed"
