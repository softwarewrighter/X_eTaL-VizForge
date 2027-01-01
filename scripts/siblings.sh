#!/usr/bin/env bash
# Get the pinned sibling repositories' sources: each cloned into work/
# (gitignored) and checked out at the commit in its *_COMMIT file.
# Nothing is built here; a step that needs a sibling's binary builds it.
# Safe to run again.
#   scripts/siblings.sh                 # all of them
#   scripts/siblings.sh libraries       # one: libraries, extensions, gpu
#   SIBLINGS_SOURCE=.. scripts/siblings.sh   # clone from local checkouts
#                                            # (../X_eTaL-libraries, ...)
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
base="${SIBLINGS_SOURCE:-https://github.com/softwarewrighter}"

# name, pin file, repository
table="libraries LIBRARIES_COMMIT X_eTaL-libraries
extensions EXTENSIONS_COMMIT X_eTaL-extensions
gpu GPU_COMMIT X_eTaL-gpu"

fetch_one() { # name pinfile repository
    local name="$1" pin="$2" repo="$3" commit source clone
    commit="$(tr -d '[:space:]' < "$root/$pin")"
    case "$base" in
        http*|git@*) source="$base/$repo.git" ;;
        *) source="$base/$repo" ;;
    esac
    clone="$root/work/$name"
    if [ ! -d "$clone/.git" ]; then
        mkdir -p "$root/work"
        echo "siblings: cloning $source into work/$name" >&2
        git clone --quiet "$source" "$clone"
    fi
    if ! git -C "$clone" cat-file -e "$commit^{commit}" 2>/dev/null; then
        git -C "$clone" fetch --quiet origin
    fi
    git -C "$clone" cat-file -e "$commit^{commit}" 2>/dev/null ||
        { echo "siblings: commit $commit ($pin) is not in $source" >&2; exit 1; }
    if [ "$(git -C "$clone" rev-parse HEAD)" != "$commit" ]; then
        git -C "$clone" checkout --quiet --detach "$commit"
    fi
    if [ "$name" = extensions ]; then
        # The extensions clone names X_eTaL's crates through its own
        # work/xetal, which its own script makes a link to ours after
        # checking that both repositories pin one X_eTaL commit
        # (its docs/hosts.md). Nothing of the sibling is edited.
        [ -d "$root/work/xetal/.git" ] ||
            { echo "siblings: work/xetal is missing: run scripts/xetal.sh (just xetal) first" >&2; exit 1; }
        "$clone/scripts/link-xetal.sh" "$root/work/xetal" >&2
    fi
    echo "siblings: work/$name at ${commit:0:8} ($pin)"
}

want="${*:-libraries extensions gpu}"
for name in $want; do
    line="$(grep "^$name " <<<"$table" || true)"
    [ -n "$line" ] || { echo "siblings: unknown name $name (libraries, extensions, gpu)" >&2; exit 2; }
    # shellcheck disable=SC2086
    fetch_one $line
done
