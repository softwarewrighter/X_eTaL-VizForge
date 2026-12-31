#!/usr/bin/env bash
# Say which tools the build and the gate need and which are missing.
# Fails, naming each missing tool and where it comes from, if any is.
#   scripts/tools.sh
set -uo pipefail
missing=0
need() { # tool, where it comes from
    if command -v "$1" >/dev/null 2>&1; then
        echo "ok: $1"
    else
        echo "MISSING: $1 ($2)" >&2
        missing=1
    fi
}
need git "https://git-scm.com"
need cargo "https://rustup.rs; the version is in rust-toolchain.toml"
need just "https://github.com/casey/just"
need reg-rs "https://github.com/softwarewrighter/reg-rs"
need sw-checklist "Software Wrighter's checklist tool"
need sw-markdown-checker "Software Wrighter's markdown checker"
if [ "$missing" = 1 ]; then
    echo "tools: the gate cannot pass until every tool above is installed" >&2
    exit 1
fi
