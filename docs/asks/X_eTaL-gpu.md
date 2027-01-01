# Asks of X_eTaL-gpu

Found at X_eTaL-gpu `2b2ab94` (2026-12-17) on an Apple M1 Max (OpenCL
1.2, no fp64). Its own asks of X_eTaL are in its `docs/xetal-asks.md`.
Step 5 measures the translation properly; these are what the audit
already shows.

| Id | State | Ask |
| -- | ----- | --- |
| VG1 | landed at X_eTaL-gpu `362f0b6`; pin moved here | Move `XETAL_COMMIT` to the X_eTaL the libraries pin |
| VG2 | landed at X_eTaL-gpu `362f0b6` | A range should not be written out as a constant |
| VG3 | landed at X_eTaL-gpu `362f0b6` | Bring `components/lower/README.md` up to date |
| VG4 | open; found at `362f0b6` (step 5's GPU half) | A retained loop should run its rays in parallel |

The candidates step 5 was to confirm or drop are settled by its GPU
half (2026-12-31, X_eTaL-gpu `362f0b6`, an RTX 5060 Ti on Arch Linux;
`docs/speed.md`, "The GPU"): a data-dependent gather now lowers and
runs (`s_elect` of a table by device-computed indices, inside and
outside a loop body), so that candidate is dropped. A `p_ower` whose
state is one array is retained as a device loop under `--regions`, so
code no longer grows with the scene or the round count -- but it runs
on one work-item, which is ask VG4. A `p_ower` whose state is a tuple
still expands per round, folded into VG4. `w_here`, `s_\`, `g_rade`
and a data-shaped reshape remain refused as documented; the one
`g_rade` of bench/bvh.xtl falls back to the evaluator by design, and
costs nothing that matters.

## VG1: move the X_eTaL pin

X_eTaL-gpu pins X_eTaL `6ce09a6b` (2026-12-17); X_eTaL-libraries and
X_eTaL-extensions pin `23c71ea3` (2026-12-28), 56 commits later.
VizForge needs one X_eTaL for all three. Tried in a scratch clone: with
`XETAL_COMMIT` set to `23c71ea3`, `scripts/xetal.sh` and `cargo build
--release -p xetal-gpu-cli` succeed, and a program of a million rays
against a sphere gives the same answers on `opencl:0` as before. The
repository's own gate was not run.

Meanwhile: VizForge pins X_eTaL-gpu at `2b2ab94` and builds it against
`23c71ea3` itself (step 3).

Landed at X_eTaL-gpu `362f0b6`: its pin is X_eTaL `d1360677`.
`GPU_COMMIT` is `362f0b6` here. VizForge's X_eTaL has moved on since
(`e1570044`, nine commits later, for ask VX1), so X_eTaL-gpu is built
with its own scripts against its own pin, in its clone, and no longer
against VizForge's X_eTaL: the lowering reads X_eTaL's Core and must
be built with the X_eTaL it names. Built so on Linux x86_64 without a
GPU (`docs/speed.md`). The two pins will drift apart again whenever
either moves; no ask, since the programs cross as source text.

## VG2: a range written out as a constant

`r_ange n` is built as data when the program is lowered, so
`i := (r_ange 1000000) - 1` puts a million numbers into the IR text
(`xetal-gpu lower` prints them all). A pixel index for a 1080p frame is
two million. Ask: an IR operation for a range (an iota), computed on
the device.

Meanwhile: pixel numbers are bound as an input, or built from a smaller
range by `t_able`.

Landed at X_eTaL-gpu `362f0b6`, differently from the ask: there is no
iota operation in the IR. A static range of 4096 or more consecutive
Ints lowers to a small table and an add, when it is written
`r_ange n`. Tried here: `(r_ange 1000000) - 1` summed lowers to 11 KB
of IR and gives the right answer on the CPU interpreter. Shorter
ranges and ranges written another way are still constants; VizForge
writes pixel numbers as `r_ange n`, and asks no more unless step 5's
GPU half measures a cost.

## VG3: the lowering's README

`components/lower/README.md` says `^` is refused; `(x) ^ 0.5` lowers to
`map pow` and runs on the device (tried). A contributor reads this list
to learn what may be written, so it should match the translator.

Landed at X_eTaL-gpu `362f0b6`.

## VG4: a retained loop should run its rays in parallel

Found measuring step 5's hierarchy walk (`bench/bvh.xtl`: a bounding
volume hierarchy in arrays, walked per ray by a bounded `p_ower` whose
state is one rays-by-3 matrix; `docs/speed.md`, "The GPU"). With
`--regions` the loop lowers exactly as hoped: the XIR is 273 to 338
lines and the OpenCL C 65 to 77 KB from 1e2 to 1e5 triangles (code
flat, data growing), against 63,755 XIR lines without `--regions` at
256 rounds, and the device's answers equal the evaluator's (f64
bit-equal to 15 digits, f32 within 1e-6 relative).

But the generated `region_region` kernel begins `if (i>=1) return;`:
one work-item walks every round for every ray, serially, holding some
ninety private `float` arrays each sized rays-by-3. The consequences,
on an RTX 5060 Ti (OpenCL 3.0, driver 620.70.06):

- 36 rays run (20 ms warm at 256 rounds, 242 ms at 3,072 -- about 80
  microseconds a round however many rays);
- 64 rays hang NVIDIA's OpenCL build (killed after 6 minutes);
- 256 and 1,024 rays fail it: `CL_OUT_OF_HOST_MEMORY` and
  `CL_OUT_OF_RESOURCES`.

Ask: execute a retained region one work-item per item along the
state's first axis (the rays), each item's state in its registers, so
a picture of rays is one launch. That is the execution-granularity fix
X_eTaL-gpu's own `docs/ray-performance.md` names as primary. Two
related costs, folded in rather than asked separately: a `p_ower`
whose state is a tuple expands per round and its lowering crawls
(killed at 11.5 minutes for 256 rounds of the same walk body that
lowers in 0.17 s as a matrix), and the unrolled fallback emits a
fresh kernel per round rather than reusing one.

Repro: `scripts/bvh-gpu.sh opencl:0 8 1e2` (64 rays: the build hangs);
`xetal-gpu kernel out/bvh/bvh-1e2.xtl --regions | grep -n -A3
region_region` shows the single work-item.

Meanwhile: the walk is measured at a 6 by 6 picture, which settles
equivalence and code size but not picture-rate timing; VizForge's
traced pictures stay on the CPU reference until this lands (decision
O3, `docs/design.md`).
