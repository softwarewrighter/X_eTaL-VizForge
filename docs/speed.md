# Speed

What VizForge's kernels cost, measured, and the budgets that follow.
Step 5 of the plan writes this document. Every figure names its
machine; a figure from another machine is not carried over but
measured again (`docs/plan.md`, "Moving to another machine").

## State of this document

- **The evaluator: measured, provisional.** Taken on 2026-12-31 on a
  shared cloud host that was not quiet: the load average was between 5
  and 7 on 4 cores for the whole run, with other builds going on beside
  it. Each kernel ran 5 times; the tables give the median, the least
  and the most. Read the medians as upper bounds for this machine.
  They are to be taken again on a quiet machine, and on the machine
  the films are made on, with `just speed`.
- **The GPU: not measured.** This machine has no GPU. What remains,
  and the commands, are under "What remains for a machine with a GPU".
  Until then the budgets for traced pictures below are the
  evaluator's side only, and O2 and O3 of the plan are not decided.

## How it was measured

| | |
| - | - |
| Machine | a cloud container: Linux x86_64 (Ubuntu 24.04), Intel Xeon at 2.3 GHz, 4 cores, 15 GB, no GPU |
| X_eTaL | `23c71ea3` (`XETAL_COMMIT` then; it is `e1570044` since, and only the bridge's tables were taken again), one thread: the evaluator uses one core |
| VizForge | `44e380b` and the programs in `bench/` as committed with this document |
| Command | `just speed` (`scripts/speed.sh 5`): every program in `bench/`, 5 runs a kernel |
| Clock | `[]TS`, the local time to the millisecond, read before and after each run of a kernel (`bench/Timing.xtl`); times of a few milliseconds are therefore coarse |
| Host | `bin/vizforge`, a development build whose dependencies, X_eTaL's evaluator among them, are optimized (`docs/design.md`, D3); the release `bin/xetal` gave the same times on the one kernel tried on both (two operations on a million Floats: 0.16 s each) |

`just speed 3 rays png` runs fewer runs or only the programs named.
Every time measured is kept in `out/speed/results.txt`.

The inputs are the same every run: Floats made from a sine, no random
numbers. A kernel is a function of no argument that builds its result
as whole arrays; the time is of the evaluation alone, not of making
the inputs or of starting the program.

## The evaluator

### Arithmetic on rays

N rays as N by 3 rows of Floats (`bench/rays.xtl`). `scale-add` is `o +
d * 2.5`, two operations on 3N numbers; `points-on-rays` multiplies
each row by its own distance; `ray-sphere`, `ray-box` (the slab test)
and `ray-triangle` (after Moller and Trumbore) give each ray's
distance or a miss.

| Kernel | Size | Median (s) | Least | Most | Microseconds a ray |
| ------ | ---- | ---------- | ----- | ---- | ----- |
| `scale-add` | 10000 | 0.003 | 0.003 | 0.004 | 0.30 |
| `points-on-rays` | 10000 | 0.004 | 0.003 | 0.004 | 0.40 |
| `dot` | 10000 | 0.004 | 0.004 | 0.004 | 0.40 |
| `normalize` | 10000 | 0.007 | 0.006 | 0.010 | 0.70 |
| `cross` | 10000 | 0.009 | 0.009 | 0.010 | 0.90 |
| `ray-sphere` | 10000 | 0.015 | 0.015 | 0.016 | 1.50 |
| `ray-box` | 10000 | 0.020 | 0.019 | 0.021 | 2.00 |
| `ray-triangle` | 10000 | 0.046 | 0.046 | 0.050 | 4.60 |
| `scale-add` | 100000 | 0.036 | 0.035 | 0.040 | 0.36 |
| `points-on-rays` | 100000 | 0.046 | 0.043 | 0.047 | 0.46 |
| `dot` | 100000 | 0.040 | 0.039 | 0.045 | 0.40 |
| `normalize` | 100000 | 0.075 | 0.070 | 0.077 | 0.75 |
| `cross` | 100000 | 0.110 | 0.109 | 0.125 | 1.10 |
| `ray-sphere` | 100000 | 0.177 | 0.172 | 0.187 | 1.77 |
| `ray-box` | 100000 | 0.214 | 0.212 | 0.230 | 2.14 |
| `ray-triangle` | 100000 | 0.547 | 0.535 | 0.554 | 5.47 |
| `scale-add` | 1000000 | 0.380 | 0.378 | 0.388 | 0.38 |
| `points-on-rays` | 1000000 | 0.514 | 0.498 | 0.536 | 0.51 |
| `dot` | 1000000 | 0.499 | 0.489 | 0.512 | 0.50 |
| `normalize` | 1000000 | 0.902 | 0.883 | 0.908 | 0.90 |
| `cross` | 1000000 | 1.597 | 1.570 | 1.600 | 1.60 |
| `ray-sphere` | 1000000 | 2.065 | 2.036 | 2.111 | 2.07 |
| `ray-box` | 1000000 | 2.424 | 2.400 | 2.658 | 2.42 |
| `ray-triangle` | 1000000 | 6.916 | 6.770 | 7.195 | 6.92 |

- An operation on an item costs about 60 ns here (`scale-add`: 6
  million item operations in 0.38 s), and the cost grows in step with
  N: nothing is gained or lost by batching a million rather than ten
  thousand.
- One ray against one box costs about 2.4 microseconds and against one
  triangle about 7: the tests are some 40 and 110 item operations.
- Division by zero is an error in X_eTaL, not an infinity, so a tracer
  guards its divisors (`bench/rays.xtl` adds a tiny number where a
  determinant is zero). The slab test as usually written leans on
  infinities; here it needs a guard for a ray along an axis.

### Every ray against every box or triangle

R rays against T boxes or triangles, all R times T pairs as rows, and
the nearest of each ray's T distances: what a tracer with no hierarchy
does.

| Kernel | Size | Median (s) | Least | Most | Microseconds a pair |
| ------ | ---- | ---------- | ----- | ---- | ----- |
| `rays-x-boxes` | 1000 x 100 | 0.246 | 0.244 | 0.262 | 2.46 |
| `rays-x-triangles` | 1000 x 100 | 0.595 | 0.577 | 0.620 | 5.95 |
| `rays-x-boxes` | 10000 x 100 | 3.332 | 3.218 | 3.467 | 3.33 |
| `rays-x-triangles` | 10000 x 100 | 8.149 | 7.501 | 8.678 | 8.15 |
| `rays-x-boxes` | 1000 x 1000 | 3.374 | 2.939 | 3.476 | 3.37 |
| `rays-x-triangles` | 1000 x 1000 | 7.264 | 7.223 | 7.353 | 7.26 |

- A pair costs what a single test costs, a little more at a million
  pairs (memory: every temporary of the test is 8 to 24 MB).
- So without a hierarchy a ray costs 7 microseconds times the
  triangles: 7 ms a ray in a scene of a thousand triangles, 0.7 s in
  one of a hundred thousand.

### Sorting and grouping

What building a grid or a hierarchy over N points is made of
(`bench/sorting.xtl`): `s_ort` and `g_rade` of Floats, the cell of each
point in a grid of 32 a side, `g_rade` of those Int keys, the rows
taken in the new order, and the groups of equal keys (the keys in
order, where each run starts, how many it holds).

| Kernel | Size | Median (s) | Least | Most | Microseconds a item |
| ------ | ---- | ---------- | ----- | ---- | ----- |
| `sort-floats` | 10000 | 0.001 | 0.001 | 0.003 | 0.10 |
| `grade-floats` | 10000 | 0.001 | 0.001 | 0.001 | 0.10 |
| `cell-keys` | 10000 | 0.007 | 0.007 | 0.008 | 0.70 |
| `grade-int-keys` | 10000 | 0.001 | 0.001 | 0.001 | 0.10 |
| `rows-in-order` | 10000 | 0.000 | 0.000 | 0.001 | 0.00 |
| `group-by-key` | 10000 | 0.002 | 0.002 | 0.003 | 0.20 |
| `sort-floats` | 100000 | 0.020 | 0.017 | 0.021 | 0.20 |
| `grade-floats` | 100000 | 0.015 | 0.015 | 0.019 | 0.15 |
| `cell-keys` | 100000 | 0.081 | 0.077 | 0.082 | 0.81 |
| `grade-int-keys` | 100000 | 0.018 | 0.015 | 0.020 | 0.18 |
| `rows-in-order` | 100000 | 0.003 | 0.002 | 0.006 | 0.03 |
| `group-by-key` | 100000 | 0.040 | 0.026 | 0.054 | 0.40 |
| `sort-floats` | 1000000 | 0.427 | 0.399 | 0.562 | 0.43 |
| `grade-floats` | 1000000 | 0.329 | 0.315 | 0.365 | 0.33 |
| `cell-keys` | 1000000 | 1.023 | 0.958 | 1.204 | 1.02 |
| `grade-int-keys` | 1000000 | 0.330 | 0.282 | 0.397 | 0.33 |
| `rows-in-order` | 1000000 | 0.071 | 0.065 | 0.085 | 0.07 |
| `group-by-key` | 1000000 | 0.480 | 0.420 | 0.524 | 0.48 |

- Sorting and ordering a million items takes a third to half a
  second, and grouping them as much again: the whole-array pieces of
  building a hierarchy are cheap beside tracing one picture.
- Taking a million rows in a new order takes 0.07 s.

Running sums are the exception:

| Kernel | Size | Median (s) | Least | Most | Microseconds a item |
| ------ | ---- | ---------- | ----- | ---- | ----- |
| `running-sum-floats` | 2000 | 0.572 | 0.523 | 0.707 | 286 |
| `running-sum-ints` | 2000 | 0.001 | 0.000 | 0.001 | 0.50 |
| `running-sum-floats` | 4000 | 2.380 | 2.281 | 2.502 | 595 |
| `running-sum-ints` | 4000 | 0.002 | 0.001 | 0.006 | 0.50 |
| `running-sum-floats` | 8000 | 9.670 | 9.399 | 9.812 | 1209 |
| `running-sum-ints` | 8000 | 0.004 | 0.003 | 0.008 | 0.50 |

- A running sum of Floats (`'+ s_\`) is quadratic in the length of
  its axis: 8000 Floats take 10 s, where 8000 Ints take 4 ms. X_eTaL
  knows (its ask D15: a scan is defined as every running reduce, and a
  one-pass Float scan is not identical to that). Until it changes, a
  VizForge library does not scan Floats along a long axis: prefix sums
  for a blur, a cumulative distribution for sampling a light or an
  environment, and arc length along a curve are built another way
  (windows with `n_wise`, a scan of Ints, or blocks).

### Pictures: over, blur, 8 bits

A picture is h by w by 4 Floats, color already multiplied by alpha
(`bench/composite.xtl`). `over-rgba` puts one layer over another;
`blur-9x9-windows` is the mean of each 9 by 9 block, as sums of nine
neighbors down and then across (`n_wise`); `floats-to-8-bits` rounds
and clamps to 0 to 255.

| Kernel | Size | Median (s) | Least | Most | Microseconds a pixel |
| ------ | ---- | ---------- | ----- | ---- | ----- |
| `over-rgba` | 480 x 270 | 0.116 | 0.114 | 0.123 | 0.90 |
| `blur-9x9-windows` | 480 x 270 | 0.544 | 0.514 | 0.685 | 4.20 |
| `floats-to-8-bits` | 480 x 270 | 0.168 | 0.163 | 0.180 | 1.30 |
| `over-rgba` | 960 x 540 | 0.586 | 0.561 | 0.687 | 1.13 |
| `blur-9x9-windows` | 960 x 540 | 2.218 | 2.131 | 2.250 | 4.28 |
| `floats-to-8-bits` | 960 x 540 | 0.698 | 0.679 | 0.844 | 1.35 |
| `over-rgba` | 1920 x 1080 | 2.451 | 2.378 | 2.682 | 1.18 |
| `blur-9x9-windows` | 1920 x 1080 | 9.218 | 8.911 | 9.421 | 4.45 |
| `floats-to-8-bits` | 1920 x 1080 | 3.067 | 2.912 | 3.361 | 1.48 |

- At 1080p one over costs 2.5 s, one 9 by 9 blur 9 s, and the
  conversion to 8 bits 3 s. The cost follows the pixels: a quarter of
  the size, a quarter of the time.
- The blur's cost also follows its width (18 sums a pixel here), so a
  wide blur is done on a smaller picture or left to the GPU.

### Writing a PNG

`xtl/Png.xtl` writes 8 bits a channel as a stored (uncompressed) PNG,
in X_eTaL: each row is one stored block and one chunk, and the CRC-32
of all rows is one table lookup a byte and one reduce a row
(`bench/png.xtl`). `png-whole` is Floats to a file; the rows above it
are its parts. `ext-png-write` and `ext-png-read` are the image
extension of X_eTaL-extensions (`4eeba00`) under its own host `xetal-x`
(`bench/image-ext.xtl`): the same RGB Floats crossing the extension
bridge as text and encoded natively, compressed. The extension writes
no alpha.

| Kernel | Size | Median (s) | Least | Most | Microseconds a pixel |
| ------ | ---- | ---------- | ----- | ---- | ----- |
| `png-floats-to-8-bits` | 480 x 270 x 3 | 0.123 | 0.120 | 0.123 | 0.95 |
| `png-encode` | 480 x 270 x 3 | 0.705 | 0.641 | 0.889 | 5.44 |
| `png-crc-of-rows` | 480 x 270 x 3 | 0.197 | 0.193 | 0.200 | 1.52 |
| `png-adler` | 480 x 270 x 3 | 0.124 | 0.122 | 0.126 | 0.96 |
| `png-ints-to-bytes` | 480 x 270 x 3 | 0.027 | 0.026 | 0.033 | 0.21 |
| `png-write-file` | 480 x 270 x 3 | 0.004 | 0.002 | 0.008 | 0.03 |
| `png-whole` | 480 x 270 x 3 | 0.772 | 0.729 | 0.796 | 5.96 |
| `png-floats-to-8-bits` | 480 x 270 x 4 | 0.152 | 0.151 | 0.175 | 1.17 |
| `png-encode` | 480 x 270 x 4 | 0.852 | 0.780 | 0.928 | 6.57 |
| `png-crc-of-rows` | 480 x 270 x 4 | 0.264 | 0.246 | 0.308 | 2.04 |
| `png-adler` | 480 x 270 x 4 | 0.167 | 0.150 | 0.173 | 1.29 |
| `png-ints-to-bytes` | 480 x 270 x 4 | 0.034 | 0.033 | 0.034 | 0.26 |
| `png-write-file` | 480 x 270 x 4 | 0.002 | 0.001 | 0.003 | 0.02 |
| `png-whole` | 480 x 270 x 4 | 0.906 | 0.899 | 0.952 | 6.99 |
| `png-floats-to-8-bits` | 1920 x 1080 x 3 | 1.942 | 1.836 | 1.998 | 0.94 |
| `png-encode` | 1920 x 1080 x 3 | 11.334 | 10.979 | 12.699 | 5.47 |
| `png-crc-of-rows` | 1920 x 1080 x 3 | 2.272 | 2.230 | 2.300 | 1.10 |
| `png-adler` | 1920 x 1080 x 3 | 2.450 | 2.435 | 2.457 | 1.18 |
| `png-ints-to-bytes` | 1920 x 1080 x 3 | 0.487 | 0.486 | 0.490 | 0.23 |
| `png-write-file` | 1920 x 1080 x 3 | 0.035 | 0.033 | 0.038 | 0.02 |
| `png-whole` | 1920 x 1080 x 3 | 13.013 | 12.096 | 15.156 | 6.28 |
| `png-floats-to-8-bits` | 1920 x 1080 x 4 | 2.462 | 2.424 | 2.555 | 1.19 |
| `png-encode` | 1920 x 1080 x 4 | 13.640 | 13.307 | 13.873 | 6.58 |
| `png-crc-of-rows` | 1920 x 1080 x 4 | 2.777 | 2.753 | 2.843 | 1.34 |
| `png-adler` | 1920 x 1080 x 4 | 3.000 | 2.869 | 3.015 | 1.45 |
| `png-ints-to-bytes` | 1920 x 1080 x 4 | 0.623 | 0.620 | 0.630 | 0.30 |
| `png-write-file` | 1920 x 1080 x 4 | 0.041 | 0.036 | 0.044 | 0.02 |
| `png-whole` | 1920 x 1080 x 4 | 16.115 | 15.406 | 16.247 | 7.77 |
| `ext-png-write` | 480 x 270 x 3 | 0.531 | 0.526 | 0.543 | 4.10 |
| `ext-png-read` | 480 x 270 x 3 | 0.302 | 0.299 | 0.325 | 2.33 |
| `ext-png-write` | 1920 x 1080 x 3 | 8.939 | 8.531 | 9.291 | 4.31 |
| `ext-png-read` | 1920 x 1080 x 3 | 4.815 | 4.790 | 5.060 | 2.32 |

- A 1080p RGBA picture takes 16 s to write from X_eTaL, an RGB one 13
  s; the image extension takes 9 s for the RGB one and 5 s to read it
  back. Both are far from what a codec costs (tens of milliseconds):
  the evaluator pays about 6 microseconds a pixel, the extension pays
  for 6 million numbers written out and read as text.
- Of the 13.6 s of encoding RGBA, the two checksums are 5.8 s and the
  change to bytes 0.6 s; the rest is joining and reshaping arrays of 8
  million Ints and checking their range. It can be written tighter,
  but not by the factor of a hundred that is missing.
- Writing the file itself is 0.04 s. So raw frames for FFmpeg (no
  checksums, no chunks) cost the conversion to 8 bits and to bytes,
  about 3.7 s a 1080p frame, and a film never writes PNGs.
- The files were read back by FFmpeg (`tests/png.xtl`, exact) and the
  1080p ones by Node's zlib, which checks every CRC and the Adler-32.

### The native bridge

Calls from X_eTaL to the host's native functions (`bench/bridge.xtl`):
a call that carries a name and gives a number, the same through the
typed face of `xtl/Host.xtl`, and a program started and waited for
(`/bin/sh -c "exit 0"`).

| Kernel | Size | Median (s) | Least | Most | Microseconds a call |
| ------ | ---- | ---------- | ----- | ---- | ----- |
| `native-call` | 10000 | 0.149 | 0.148 | 0.152 | 14.90 |
| `typed-call` | 10000 | 0.151 | 0.151 | 0.152 | 15.10 |
| `run-a-program` | 200 | 0.354 | 0.313 | 0.371 | 1770 |

A megabyte of text to the host (written to a file) and back from a
program (`/bin/cat` of that file):

| Kernel | Size | Median (s) | Least | Most |
| ------ | ---- | ---------- | ----- | ---- |
| `text-to-host-1MiB` | 1 | 0.007 | 0.007 | 0.009 |
| `text-from-program-1MiB` | 1 | 0.022 | 0.022 | 0.023 |

These two tables alone were taken again after the pins moved (X_eTaL
`e1570044`, X_eTaL-extensions `1796fb9c`, the load average 0.6),
because the calls now go through the Process extension and carry
their error codes (`ffi:c_oded<`). Before, at the pins above: 13.5 and
14.3 microseconds a call, 1.35 ms a program.

- A call costs about 15 microseconds, whether bound directly or
  through the typed face. Seventy thousand calls a second
  is ample for control (start FFmpeg, ask for a variable) and wrong
  for data: a call a pixel would cost 31 s a 1080p frame.
- Text crosses fast: a megabyte in 6 ms. Numbers cross as text (the
  extension's own figure is 2.6 million Floats a second; the PNG rows
  above agree), so pictures leave X_eTaL as files of bytes (`[]B_PUT`).
  Bytes can cross the bridge now (ask VE2, landed: `pr:i_nputBytes`,
  `pr:r_unBytes`); that path is not measured yet.
- Starting a program costs 1.3 to 1.8 ms.

### A path tracer in the evaluator

The Glass library's example of X_eTaL-libraries (`8c04068`): a glass
ball over a floor under a panel light, one sample a pixel, the whole
program from start to end under `bin/xetal`, at three sizes.

| Kernel | Size | Median (s) | Least | Most |
| ------ | ---- | ---------- | ----- | ---- |
| `glass-example-whole-program` | 8 x 6 | 1.609 | 1.388 | 1.910 |
| `glass-example-whole-program` | 32 x 24 | 4.843 | 4.742 | 5.163 |
| `glass-example-whole-program` | 64 x 48 | 15.964 | 15.470 | 16.342 |

- From 48 paths to 3072 the time grows by 14.4 s: 4.7 ms a path on
  this machine (step 2 measured 2.8 ms on an Apple M1 Max). About 210
  paths a second.

## Budgets

From the figures above, for this machine and one core. They are
provisional with the figures.

### Traced pictures on the CPU backend

At 4.7 ms a path (a scene of a few spheres and a floor; a scene of
triangles needs the hierarchy of step 16 to stay near this):

| Picture | Paths | Time |
| ------- | ----- | ---- |
| 64 by 36, 4 samples | 9,216 | 43 s |
| 160 by 90, 1 sample | 14,400 | 68 s |
| 160 by 90, 16 samples | 230,400 | 18 min |
| 320 by 180, 16 samples | 921,600 | 72 min |
| 1920 by 1080, 64 samples | 132,710,400 | 7.2 days |

- The CPU backend serves tests up to about 64 by 36 at a few samples
  (under a minute each; a test suite wants seconds, so most tests trace
  a few hundred rays with known answers), and reference pictures up to
  160 by 90 at 16 samples, made once and stored (minutes each). Above
  that it serves nothing.
- Every film frame and every still meant to be looked at needs the GPU
  backend. This is the plan's own conclusion ("The number that shapes
  the plan"), now with this machine's figures.

### 2D frames in the evaluator

A 1080p frame of five layers with one 9 by 9 blur, made into raw bytes
for FFmpeg: 5 overs (12 s), a blur (9 s), 8 bits and bytes (3.7 s):
about 25 s a frame on one core. Frames are independent, so 4 cores
give one in about 6 s: a 2.5 s piece at 60 frames a second (150
frames) in about 16 minutes, and previews at 960 by 540 in a quarter
of that. That is slow but workable, so phase 4 does not wait for the
GPU; wide blurs and many layers at 1080p do.

### What one 1080p frame may cost

A two-second film at 60 frames a second is 120 frames. For it to
render overnight (8 hours) on one machine a frame may cost 4 minutes,
all told; for an edit-and-look loop a preview frame (960 by 540, few
samples) may cost 10 s. Of a final frame's 4 minutes the evaluator's
own share fits: 8 bits, bytes and the file are 3.7 s at 1080p, and
tone mapping, not written yet, is a few operations a value, so a few
seconds more. The tracing must then fit in the rest on the GPU, and
whether it does is the GPU half's to measure.

### Which kernels must leave the interpreter (towards O2)

A position from the evaluator's side; O2 is decided when the GPU half
is in, and recorded in `docs/design.md` then.

| Kernel | Evaluator | Position |
| ------ | --------- | -------- |
| Ray generation, intersection, traversal, shading of a path | 2 to 7 microseconds a ray and primitive; 4.7 ms a path | must leave, for anything above a test picture: to the GPU as the same X_eTaL, translated (O3), not to Rust |
| Building a grid or hierarchy (sort, group, gather) | under a second a million items | stays |
| Layers: over, blends, small blurs at 1080p | 2.5 s an over, 9 s a blur | stays for now (frames in parallel); a candidate for the GPU with the tracer, not for Rust |
| Floats to 8 bits and bytes | 3.7 s a 1080p frame | stays; cheap beside a traced frame |
| PNG (and later EXR, compressed) | 16 s a 1080p RGBA picture, stored | stays for stills as the tested reference (`xtl/Png.xtl`); a codec is one of the mechanisms Rust may provide (rule 1), and a native writer is possible now that bytes cross the bridge (ask VE2, landed); it is to be measured before it is chosen. Films pass raw frames to FFmpeg |
| Anything a call a pixel or a call a ray | 14 microseconds a call | never: data crosses as files of bytes |
| Running sums of Floats | quadratic | written another way until X_eTaL's D15 |

## What remains for a machine with a GPU

Step 5 stays in progress until these are done; they need a GPU and so
were not attempted here. On the Arch Linux machine:

1. Set up and confirm, as anywhere: `just tools && just xetal && just
   gate`. `vizforge doctor` must show the GPU: its Linux rows
   (`nvidia-smi`, then `lspci`) have so far been tested only on stored
   output (`docs/design.md`, D5 and D6). Record what it prints in the
   decisions register.
2. Measure the evaluator again on that machine, quiet: `just speed`,
   and replace the tables above with its output (the script prints the
   machine line and the table; the prose figures follow from it).
3. Get and build X_eTaL-gpu at its pin (`GPU_COMMIT`, `362f0b6`, where
   asks VG1 to VG3 landed) with its own scripts. It builds against its
   own X_eTaL pin (`d1360677`, nine commits before this repository's
   `e1570044`: the lowering reads X_eTaL's Core, so it is built with
   the X_eTaL it names):

   ```sh
   just siblings gpu
   (cd work/gpu && scripts/xetal.sh && cd components && cargo build --release -p xetal-gpu-cli)
   work/gpu/target/release/xetal-gpu devices
   ```

   Done once on the machine without a GPU (2026-12-31, Linux x86_64):
   it builds, `devices` finds no OpenCL device, a demo of its Accel
   library runs on its CPU interpreter, and a range of a million
   lowers to 11 KB of IR, not a million constants (VG2). X_eTaL-gpu's
   `main` has moved past the pin; move the pin at the step's start if
   a later commit is wanted, in its own commit.
4. The central question of the step prompt: a bounding volume
   hierarchy stored in arrays (for each node its box, its two children
   or its range of triangles), built in the evaluator with the pieces
   measured above, and walked for each ray by a bounded loop written
   in X_eTaL (a fixed number of rounds of `p_ower` over a state of
   node, stack and nearest hit, as whole arrays over the rays). Run it
   with `xetal-gpu run FILE.xtl --device opencl:0 --regions` for scenes
   of 1e2, 1e4 and 1e5 triangles, and record for each: whether it
   lowers, the size of the IR (`xetal-gpu lower FILE.xtl | wc -l`) and
   of the OpenCL C (`xetal-gpu kernel`), the time to compile, the time
   of the first and of later calls, and the answers against the
   evaluator's on a small picture. The test of success is code size
   that does not grow with the scene.
5. If it is refused or the code grows with the scene: reduce it to
   the smallest program that shows it and file it in
   `docs/asks/X_eTaL-gpu.md` (the candidates already named there: a
   loop over primitives is unrolled, a data-dependent gather, tuples
   as state, `w_here`, `g_rade`, a reshape whose shape comes from
   data). Then try, in this order, a flat grid (cells found by
   arithmetic, a fixed number of steps along the ray), a walk of fixed
   depth without a stack, and one kernel a step with the loop kept in
   the evaluator.
6. Write the GPU tables and the frame budget here, decide O2 and take
   the position on O3 in `docs/design.md`, and if no X_eTaL route to
   the GPU is workable, stop and ask the user, with the choices and
   their cost, as the step prompt says. Only then `agentrail complete`.
