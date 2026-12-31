# Asks of X_eTaL-gpu

Found at X_eTaL-gpu `2b2ab94` (2026-12-17) on an Apple M1 Max (OpenCL
1.2, no fp64). Its own asks of X_eTaL are in its `docs/xetal-asks.md`.
Step 5 measures the translation properly; these are what the audit
already shows.

| Id | State | Ask |
| -- | ----- | --- |
| VG1 | open | Move `XETAL_COMMIT` to the X_eTaL the libraries pin |
| VG2 | open | A range should not be written out as a constant |
| VG3 | open | Bring `components/lower/README.md` up to date |

Candidates that step 5 confirms or drops, not asks yet: a loop over
primitives is unrolled, so program size grows with the scene
(`docs/ray-performance.md`: 258,581 IR lines for one ray against 322
triangles before regions); tuples as inputs and outputs, `w_here`,
`s_\`, `g_rade` and a reshape whose shape comes from data are refused;
Apple's OpenCL compiles a program again in every process (3 to 12 s).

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

## VG2: a range written out as a constant

`r_ange n` is built as data when the program is lowered, so
`i := (r_ange 1000000) - 1` puts a million numbers into the IR text
(`xetal-gpu lower` prints them all). A pixel index for a 1080p frame is
two million. Ask: an IR operation for a range (an iota), computed on
the device.

Meanwhile: pixel numbers are bound as an input, or built from a smaller
range by `t_able`.

## VG3: the lowering's README

`components/lower/README.md` says `^` is refused; `(x) ^ 0.5` lowers to
`map pow` and runs on the device (tried). A contributor reads this list
to learn what may be written, so it should match the translator.
