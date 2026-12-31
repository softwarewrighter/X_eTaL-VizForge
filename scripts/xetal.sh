#!/usr/bin/env bash
# Get xetal: clone X_eTaL into work/xetal (gitignored), check out the
# known-good commit in XETAL_COMMIT, build the release binary and link
# bin/xetal to it (../X_eTaL/docs/vendoring.md). Safe to run again: with
# nothing to do it only confirms the build.
#   scripts/xetal.sh
#   XETAL_SOURCE=../X_eTaL scripts/xetal.sh   # clone from a local checkout
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
commit="$(tr -d '[:space:]' < "$root/XETAL_COMMIT")"
source="${XETAL_SOURCE:-https://github.com/softwarewrighter/X_eTaL.git}"
clone="$root/work/xetal"

if [ ! -d "$clone/.git" ]; then
    mkdir -p "$root/work"
    echo "xetal: cloning $source into work/xetal" >&2
    git clone --quiet "$source" "$clone"
fi
if ! git -C "$clone" cat-file -e "$commit^{commit}" 2>/dev/null; then
    git -C "$clone" fetch --quiet origin
fi
git -C "$clone" cat-file -e "$commit^{commit}" 2>/dev/null ||
    { echo "xetal: commit $commit (XETAL_COMMIT) is not in $source" >&2; exit 1; }
if [ "$(git -C "$clone" rev-parse HEAD)" != "$commit" ]; then
    git -C "$clone" checkout --quiet --detach "$commit"
fi

(cd "$clone/components/cli" &&
    CARGO_TARGET_DIR="$clone/target" cargo build --quiet --release -p xetal-cli >&2)

mkdir -p "$root/bin"
ln -sfn "../work/xetal/target/release/xetal" "$root/bin/xetal"
built="$("$root/bin/xetal" --version | sed -n 's/^ *Commit: *//p')"
case "$commit" in
    "$built"*) echo "xetal: $built (XETAL_COMMIT)" ;;
    *) echo "xetal: bin/xetal reports commit $built, XETAL_COMMIT is $commit" >&2; exit 1 ;;
esac
