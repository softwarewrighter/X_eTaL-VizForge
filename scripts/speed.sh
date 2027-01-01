#!/usr/bin/env bash
# The evaluator's measurements for docs/speed.md: runs the programs in
# bench/ and prints, as markdown, the machine and one row a kernel with
# the median, least and most of its runs. Every time measured is kept
# in out/speed/results.txt. Measure on a quiet machine: the load
# average is printed before and after so a reader can tell.
#   scripts/speed.sh            # every program, 5 runs a kernel
#   scripts/speed.sh 3 rays     # 3 runs; only the programs named
#                               # (rays sorting composite png bridge image-ext glass)
# image-ext builds xetal-x and the image extension in the pinned
# X_eTaL-extensions clone (work/extensions/target, minutes the first
# time); glass runs the Glass library's example of X_eTaL-libraries
# from a copy with its size changed, in out/speed/.
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"
runs="${1:-5}"
[ "$#" -gt 0 ] && shift
want="${*:-rays sorting composite png bridge image-ext glass}"
scripts/build.sh
out=out/speed
mkdir -p "$out"
results="$out/results.txt"
: > "$results"

load() { cut -d' ' -f1-3 /proc/loadavg 2>/dev/null || sysctl -n vm.loadavg; }
cpu() {
    if [ -r /proc/cpuinfo ]; then
        sed -n 's/^model name[[:space:]]*: //p' /proc/cpuinfo | head -1
    else
        sysctl -n machdep.cpu.brand_string
    fi
}
cores() { getconf _NPROCESSORS_ONLN; }
now() { date +%s.%N; }

echo "Machine: $(uname -sm), $(cpu), $(cores) cores."
echo "X_eTaL $(cut -c1-8 XETAL_COMMIT), VizForge $(git rev-parse --short HEAD), $runs runs a kernel."
echo "Load average before: $(load)."

vizforge() { # program, arguments
    bin/vizforge run "bench/$1.xtl" "${@:2}" | grep '^bench ' >> "$results"
}
image_ext() {
    local ext=work/extensions
    [ -d "$ext/extensions/image" ] || scripts/siblings.sh extensions >&2
    (cd "$ext" && cargo build --quiet -p xetal-x -p xetal-ext-image) >&2
    "$ext/target/debug/xetal-x" --ext "$ext/extensions/image" run bench/image-ext.xtl "$out" "$runs" |
        grep '^bench ' >> "$results"
}
glass() { # the whole program, start to end, at three sizes
    local libs=work/libraries/libs path size file times began
    [ -d "$libs/Glass" ] || scripts/siblings.sh libraries >&2
    path="$(printf '%s:' "$libs"/*/src)"
    for size in "8 6" "32 24" "64 48"; do
        file="$out/glass-${size/ /x}.xtl"
        sed "s/^size := 8 6\$/size := $size/" "$libs/Glass/demos/example.xtl" > "$file"
        grep -q "^size := $size\$" "$file" || { echo "speed: the Glass example has no size line" >&2; exit 1; }
        times=""
        for _ in $(seq "$runs"); do
            began="$(now)"
            XETAL_PATH="$path" XETAL_DRAW="$out" bin/xetal run "$file" > /dev/null 2> "$out/glass.err" ||
                { cat "$out/glass.err" >&2; echo "speed: the Glass example failed" >&2; exit 1; }
            times="$times $(awk -v a="$began" -v b="$(now)" 'BEGIN { printf "%.3f", b - a }')"
        done
        echo "bench glass-example-whole-program ${size/ /x}$times" >> "$results"
    done
}

for name in $want; do
    echo "speed: $name" >&2
    case "$name" in
        rays|sorting|composite) vizforge "$name" "$runs" ;;
        png|bridge) vizforge "$name" "$out" "$runs" ;;
        image-ext) image_ext ;;
        glass) glass ;;
        *) echo "speed: unknown program $name" >&2; exit 2 ;;
    esac
done

echo "Load average after: $(load)."
echo
echo "| Kernel | Size | Median (s) | Least | Most |"
echo "| ------ | ---- | ---------- | ----- | ---- |"
awk '{
    n = NF - 3
    for (i = 1; i <= n; i++) t[i] = $(i + 3)
    for (i = 1; i <= n; i++) for (j = i + 1; j <= n; j++) if (t[j] < t[i]) { x = t[i]; t[i] = t[j]; t[j] = x }
    median = (n % 2) ? t[(n + 1) / 2] : (t[n / 2] + t[n / 2 + 1]) / 2
    printf "| %s | %s | %.3f | %.3f | %.3f |\n", $2, $3, median, t[1], t[n]
}' "$results"
