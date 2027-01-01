#!/usr/bin/env bash
# The GPU half of step 5 (docs/speed.md): bench/bvh.xtl, the hierarchy
# walk, at scenes of 1e2, 1e4 and 1e5 triangles. For each size it
# writes a sized copy under out/bvh/, prints the size of the XIR and
# of the OpenCL C (the code must not grow with the scene), the
# launches, the evaluator's answers and the device's, and the device
# times of the first and of later calls (--time --repeat).
#   scripts/bvh-gpu.sh                  # opencl:0, a 6 by 6 picture
#   scripts/bvh-gpu.sh opencl:0 6 1e2   # device, picture side, sizes
# The picture stays small: the current X_eTaL-gpu runs a retained loop
# on one work-item, and past about 50 rays the OpenCL build fails or
# hangs (docs/asks/X_eTaL-gpu.md, VG4).
# Needs X_eTaL-gpu built at its pin in work/gpu:
#   just siblings gpu
#   (cd work/gpu && scripts/xetal.sh && cd components && cargo build --release -p xetal-gpu-cli)
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"
gpu=work/gpu/target/release/xetal-gpu
[ -x "$gpu" ] || { echo "bvh-gpu: no $gpu: see the note at the top of scripts/bvh-gpu.sh" >&2; exit 2; }
device="${1:-opencl:0}"
side="${2:-6}"
shift $(( $# > 2 ? 2 : $# ))
want="${*:-1e2 1e4 1e5}"
out=out/bvh
mkdir -p "$out"

# name nu nv p levels rounds: the complete binary tree over
# ceil(2*nu*nv / 4) leaves, and the round cap that finishes every ray.
sizes() {
    cat <<'TABLE'
1e2 10 5 32 5 256
1e4 100 50 4096 12 1024
1e5 250 200 32768 15 3072
TABLE
}

run_size() { # name nu nv p levels rounds
    local name="$1" file="$out/bvh-$1.xtl"
    sed -e "s/^nu := 10\$/nu := $2/" -e "s/^nv := 5\$/nv := $3/" \
        -e "s/^p := 32\$/p := $4/" -e "s/^levels := 5\$/levels := $5/" \
        -e "s/^rounds := 256\$/rounds := $6/" -e "s/^w := 32\$/w := $side/" \
        bench/bvh.xtl > "$file"
    echo "== $name: $2x$3 quads, p $4, $6 rounds, $side by $side rays"
    printf 'xir:    %s lines, %s bytes\n' $("$gpu" lower "$file" --regions | wc -l) $("$gpu" lower "$file" --regions | wc -c)
    printf 'opencl: %s lines, %s bytes, ' $("$gpu" kernel "$file" --regions | wc -l) $("$gpu" kernel "$file" --regions | wc -c)
    "$gpu" memory "$file" --regions | sed -n 's/^launches /launches /p'
    echo "evaluator:"
    bin/xetal run "$file"
    echo "$device (--time on stderr: setup is the first call's compile):"
    "$gpu" run "$file" --device "$device" --regions --time --repeat 5
}

sizes | while read -r name nu nv p levels rounds; do
    case " $want " in *" $name "*) run_size "$name" "$nu" "$nv" "$p" "$levels" "$rounds" ;; esac
done
