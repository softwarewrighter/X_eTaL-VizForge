#!/usr/bin/env bash
# ASCII-only markdown for the documents we write (sw-markdown-checker).
# CLAUDE.md is left out: its agentrail briefing is generated and is not
# ours to change. docs/research.pdf is not markdown.
#   scripts/docs.sh
set -uo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root" || exit 1
failed=0
shopt -s nullglob
for f in README.md CHANGES.md cli/README.md docs/*.md docs/asks/*.md; do
    if ! out="$(sw-markdown-checker -f "$f" 2>&1)"; then
        echo "$out" >&2; failed=1
    fi
done
[ "$failed" = 1 ] || echo "ok: markdown"
exit "$failed"
