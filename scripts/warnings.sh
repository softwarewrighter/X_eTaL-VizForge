#!/usr/bin/env bash
# The two checks never deferred before a commit or push (CLAUDE.md): in
# every Cargo workspace of this repository, `cargo build --all-targets`
# with no warning and `cargo clippy --all-targets --all-features -- -D
# warnings`. Workspaces are the Cargo.toml files with a [workspace]
# table, outside work/ and target/. Prints each warning with its
# workspace and fails if there is one.
#   scripts/warnings.sh
set -uo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root" || exit 1
found=0
while read -r manifest; do
    dir="$(dirname "$manifest")"
    out="$(cd "$dir" && cargo build --all-targets 2>&1)"
    if grep -qE '^(warning|error)' <<<"$out"; then
        echo "FAIL: $dir: cargo build --all-targets" >&2
        grep -E -A12 '^(warning|error)' <<<"$out" >&2
        found=1
    fi
    if ! out="$(cd "$dir" && cargo clippy --all-targets --all-features -- -D warnings 2>&1)"; then
        echo "FAIL: $dir: cargo clippy" >&2
        echo "$out" >&2
        found=1
    fi
    [ "$found" = 1 ] || echo "ok: $dir: no compiler or clippy warnings"
done < <(grep -l '^\[workspace\]' $(find . -name Cargo.toml -not -path './work/*' -not -path '*/target/*') | sort)
exit "$found"
