# Speed

What VizForge's kernels cost, measured, and the budgets that follow.
Step 5 of the plan writes this document. Every figure names its
machine; a figure from another machine is not carried over but
measured again (`docs/plan.md`, "Moving to another machine").

## State of this document

- **The evaluator: measured.** Taken on 2026-12-31 on the Arch Linux
  machine, quiet (the load average was 0.8 before the run). Each
  kernel ran 5 times; the tables give the median, the least and the
  most. The same kernels were first measured on a loaded cloud host
  (4 Xeon cores, load 5 to 7); those provisional figures were within
  about 30 percent of these and are replaced by them.
- **The GPU: measured.** The same machine's RTX 5060 Ti, through
  X_eTaL-gpu at `GPU_COMMIT` (`362f0b6`). The central question -- a
  hierarchy walked per ray by a bounded loop, with code that does not
  grow with the scene -- is answered yes, with one backend ask (VG4)
  filed; see "The GPU" below. O2 and O3 are decided
  (`docs/design.md`, D12 and D13).

## How it was measured

| | |
| - | - |
| Machine | Arch Linux x86_64, Intel Xeon W-2135 at 3.7 GHz, 12 cores, an NVIDIA RTX 5060 Ti (16 GB, OpenCL 3.0, driver 620.70.06, fp64) |
| X_eTaL | `e1570044` (`XETAL_COMMIT`), one thread: the evaluator uses one core |
| VizForge | `bff858a` and the programs in `bench/` as committed with this document |
| X_eTaL-gpu | `362f0b6` (`GPU_COMMIT`), built in `work/gpu` with its own scripts against its own X_eTaL pin `d1360677` |
| Command | `just speed` (`scripts/speed.sh 5`): every program in `bench/`, 5 runs a kernel; `just bvh-gpu` (`scripts/bvh-gpu.sh`) for the GPU tables |
| Clock | `[]TS`, the local time to the millisecond, read before and after each run of a kernel (`bench/Timing.xtl`); times of a few milliseconds are therefore coarse. The GPU's own times are `--time`'s, from OpenCL events |
| Load | 0.76 before the evaluator run, about 1 after (the run itself) |
| Host | `bin/vizforge`, a development build whose dependencies, X_eTaL's evaluator among them, are optimized (`docs/design.md`, D3) |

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
| `scale-add` | 10000 | 0.003 | 0.003 | 0.003 | 0.30 |
| `points-on-rays` | 10000 | 0.004 | 0.003 | 0.006 | 0.40 |
| `dot` | 10000 | 0.004 | 0.003 | 0.005 | 0.40 |
| `normalize` | 10000 | 0.007 | 0.006 | 0.009 | 0.70 |
| `cross` | 10000 | 0.013 | 0.012 | 0.015 | 1.30 |
| `ray-sphere` | 10000 | 0.016 | 0.014 | 0.017 | 1.60 |
| `ray-box` | 10000 | 0.019 | 0.017 | 0.020 | 1.90 |
| `ray-triangle` | 10000 | 0.052 | 0.051 | 0.055 | 5.20 |
| `scale-add` | 100000 | 0.033 | 0.029 | 0.035 | 0.33 |
| `points-on-rays` | 100000 | 0.038 | 0.038 | 0.039 | 0.38 |
| `dot` | 100000 | 0.036 | 0.036 | 0.038 | 0.36 |
| `normalize` | 100000 | 0.068 | 0.066 | 0.070 | 0.68 |
| `cross` | 100000 | 0.128 | 0.124 | 0.137 | 1.28 |
| `ray-sphere` | 100000 | 0.154 | 0.154 | 0.156 | 1.54 |
| `ray-box` | 100000 | 0.188 | 0.187 | 0.189 | 1.88 |
| `ray-triangle` | 100000 | 0.520 | 0.519 | 0.521 | 5.20 |
| `scale-add` | 1000000 | 0.281 | 0.280 | 0.281 | 0.28 |
| `points-on-rays` | 1000000 | 0.372 | 0.370 | 0.377 | 0.37 |
| `dot` | 1000000 | 0.396 | 0.395 | 0.397 | 0.40 |
| `normalize` | 1000000 | 0.677 | 0.675 | 0.677 | 0.68 |
| `cross` | 1000000 | 1.232 | 1.223 | 1.253 | 1.23 |
| `ray-sphere` | 1000000 | 1.620 | 1.619 | 1.636 | 1.62 |
| `ray-box` | 1000000 | 1.917 | 1.910 | 1.922 | 1.92 |
| `ray-triangle` | 1000000 | 5.257 | 5.244 | 5.263 | 5.26 |

- An operation on an item costs about 47 ns here (`scale-add`: 6
  million item operations in 0.28 s), and the cost grows in step with
  N: nothing is gained or lost by batching a million rather than ten
  thousand.
- One ray against one box costs about 1.9 microseconds and against one
  triangle about 5.3: the tests are some 40 and 110 item operations.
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
| `rays-x-boxes` | 1000 x 100 | 0.221 | 0.220 | 0.221 | 2.21 |
| `rays-x-triangles` | 1000 x 100 | 0.540 | 0.538 | 0.547 | 5.40 |
| `rays-x-boxes` | 10000 x 100 | 2.341 | 2.336 | 2.361 | 2.34 |
| `rays-x-triangles` | 10000 x 100 | 5.739 | 5.709 | 5.896 | 5.74 |
| `rays-x-boxes` | 1000 x 1000 | 2.420 | 2.297 | 2.474 | 2.42 |
| `rays-x-triangles` | 1000 x 1000 | 5.723 | 5.703 | 5.737 | 5.72 |

- A pair costs what a single test costs (memory: every temporary of
  the test is 8 to 24 MB).
- So without a hierarchy a ray costs 5.7 microseconds times the
  triangles: 5.7 ms a ray in a scene of a thousand triangles, 0.57 s
  in one of a hundred thousand. The hierarchy below brings that to
  tens of node events a ray.

### Sorting and grouping

What building a grid or a hierarchy over N points is made of
(`bench/sorting.xtl`): `s_ort` and `g_rade` of Floats, the cell of each
point in a grid of 32 a side, `g_rade` of those Int keys, the rows
taken in the new order, and the groups of equal keys (the keys in
order, where each run starts, how many it holds).

| Kernel | Size | Median (s) | Least | Most | Microseconds a item |
| ------ | ---- | ---------- | ----- | ---- | ----- |
| `sort-floats` | 10000 | 0.002 | 0.001 | 0.002 | 0.20 |
| `grade-floats` | 10000 | 0.001 | 0.001 | 0.002 | 0.10 |
| `cell-keys` | 10000 | 0.007 | 0.007 | 0.007 | 0.70 |
| `grade-int-keys` | 10000 | 0.001 | 0.001 | 0.002 | 0.10 |
| `rows-in-order` | 10000 | 0.000 | 0.000 | 0.001 | 0.00 |
| `group-by-key` | 10000 | 0.003 | 0.002 | 0.003 | 0.30 |
| `sort-floats` | 100000 | 0.025 | 0.023 | 0.025 | 0.25 |
| `grade-floats` | 100000 | 0.021 | 0.020 | 0.022 | 0.21 |
| `cell-keys` | 100000 | 0.071 | 0.070 | 0.071 | 0.71 |
| `grade-int-keys` | 100000 | 0.019 | 0.019 | 0.021 | 0.19 |
| `rows-in-order` | 100000 | 0.006 | 0.005 | 0.007 | 0.06 |
| `group-by-key` | 100000 | 0.032 | 0.032 | 0.032 | 0.32 |
| `sort-floats` | 1000000 | 0.632 | 0.630 | 0.645 | 0.63 |
| `grade-floats` | 1000000 | 0.606 | 0.592 | 0.613 | 0.61 |
| `cell-keys` | 1000000 | 0.730 | 0.728 | 0.734 | 0.73 |
| `grade-int-keys` | 1000000 | 0.486 | 0.484 | 0.489 | 0.49 |
| `rows-in-order` | 1000000 | 0.069 | 0.069 | 0.069 | 0.07 |
| `group-by-key` | 1000000 | 0.621 | 0.612 | 0.629 | 0.62 |

- Sorting and ordering a million items takes about six tenths of a
  second, and grouping them as much again: the whole-array pieces of
  building a hierarchy are cheap beside tracing one picture.
  `bench/bvh.xtl` builds its whole tree over 1e5 triangles this way in
  well under a second.
- Taking a million rows in a new order takes 0.07 s.

Running sums are the exception:

| Kernel | Size | Median (s) | Least | Most | Microseconds a item |
| ------ | ---- | ---------- | ----- | ---- | ----- |
| `running-sum-floats` | 2000 | 0.582 | 0.581 | 0.584 | 291 |
| `running-sum-ints` | 2000 | 0.001 | 0.001 | 0.001 | 0.50 |
| `running-sum-floats` | 4000 | 2.334 | 2.327 | 2.345 | 584 |
| `running-sum-ints` | 4000 | 0.002 | 0.001 | 0.002 | 0.50 |
| `running-sum-floats` | 8000 | 9.326 | 9.318 | 9.365 | 1166 |
| `running-sum-ints` | 8000 | 0.004 | 0.003 | 0.004 | 0.50 |

- A running sum of Floats (`'+ s_\`) is quadratic in the length of
  its axis: 8000 Floats take 9 s, where 8000 Ints take 4 ms. X_eTaL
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
| `over-rgba` | 480 x 270 | 0.103 | 0.102 | 0.106 | 0.79 |
| `blur-9x9-windows` | 480 x 270 | 0.409 | 0.408 | 0.417 | 3.16 |
| `floats-to-8-bits` | 480 x 270 | 0.121 | 0.121 | 0.122 | 0.93 |
| `over-rgba` | 960 x 540 | 0.430 | 0.430 | 0.431 | 0.83 |
| `blur-9x9-windows` | 960 x 540 | 1.816 | 1.773 | 1.975 | 3.50 |
| `floats-to-8-bits` | 960 x 540 | 0.513 | 0.511 | 0.518 | 0.99 |
| `over-rgba` | 1920 x 1080 | 1.683 | 1.681 | 1.690 | 0.81 |
| `blur-9x9-windows` | 1920 x 1080 | 7.371 | 7.148 | 7.468 | 3.55 |
| `floats-to-8-bits` | 1920 x 1080 | 1.927 | 1.926 | 1.933 | 0.93 |

- At 1080p one over costs 1.7 s, one 9 by 9 blur 7.4 s, and the
  conversion to 8 bits 1.9 s. The cost follows the pixels: a quarter of
  the size, a quarter of the time.
- The blur's cost also follows its width (18 sums a pixel here), so a
  wide blur is done on a smaller picture or left to the GPU.

### Writing a PNG

`xtl/Png.xtl` writes 8 bits a channel as a stored (uncompressed) PNG,
in X_eTaL: each row is one stored block and one chunk, and the CRC-32
of all rows is one table lookup a byte and one reduce a row
(`bench/png.xtl`). `png-whole` is Floats to a file; the rows above it
are its parts. `ext-png-write` and `ext-png-read` are the image
extension of X_eTaL-extensions (`1796fb9c`) under its own host `xetal-x`
(`bench/image-ext.xtl`): the same RGB Floats crossing the extension
bridge as text and encoded natively, compressed. The extension writes
no alpha.

| Kernel | Size | Median (s) | Least | Most | Microseconds a pixel |
| ------ | ---- | ---------- | ----- | ---- | ----- |
| `png-floats-to-8-bits` | 480 x 270 x 3 | 0.093 | 0.092 | 0.094 | 0.72 |
| `png-encode` | 480 x 270 x 3 | 0.593 | 0.584 | 0.597 | 4.58 |
| `png-crc-of-rows` | 480 x 270 x 3 | 0.168 | 0.166 | 0.168 | 1.30 |
| `png-adler` | 480 x 270 x 3 | 0.121 | 0.120 | 0.123 | 0.93 |
| `png-ints-to-bytes` | 480 x 270 x 3 | 0.021 | 0.021 | 0.022 | 0.16 |
| `png-write-file` | 480 x 270 x 3 | 0.002 | 0.001 | 0.002 | 0.02 |
| `png-whole` | 480 x 270 x 3 | 0.687 | 0.685 | 0.688 | 5.30 |
| `png-floats-to-8-bits` | 480 x 270 x 4 | 0.121 | 0.120 | 0.124 | 0.93 |
| `png-encode` | 480 x 270 x 4 | 0.760 | 0.757 | 0.763 | 5.86 |
| `png-crc-of-rows` | 480 x 270 x 4 | 0.226 | 0.225 | 0.227 | 1.74 |
| `png-adler` | 480 x 270 x 4 | 0.161 | 0.161 | 0.164 | 1.24 |
| `png-ints-to-bytes` | 480 x 270 x 4 | 0.028 | 0.028 | 0.028 | 0.22 |
| `png-write-file` | 480 x 270 x 4 | 0.003 | 0.002 | 0.011 | 0.02 |
| `png-whole` | 480 x 270 x 4 | 0.909 | 0.906 | 0.919 | 7.01 |
| `png-floats-to-8-bits` | 1920 x 1080 x 3 | 1.478 | 1.477 | 1.508 | 0.71 |
| `png-encode` | 1920 x 1080 x 3 | 9.317 | 9.299 | 9.718 | 4.49 |
| `png-crc-of-rows` | 1920 x 1080 x 3 | 1.882 | 1.828 | 1.888 | 0.91 |
| `png-adler` | 1920 x 1080 x 3 | 2.026 | 2.024 | 2.068 | 0.98 |
| `png-ints-to-bytes` | 1920 x 1080 x 3 | 0.348 | 0.348 | 0.348 | 0.17 |
| `png-write-file` | 1920 x 1080 x 3 | 0.053 | 0.029 | 0.077 | 0.03 |
| `png-whole` | 1920 x 1080 x 3 | 10.943 | 10.923 | 10.995 | 5.28 |
| `png-floats-to-8-bits` | 1920 x 1080 x 4 | 1.956 | 1.954 | 1.957 | 0.94 |
| `png-encode` | 1920 x 1080 x 4 | 12.629 | 12.571 | 12.741 | 6.09 |
| `png-crc-of-rows` | 1920 x 1080 x 4 | 2.670 | 2.636 | 2.707 | 1.29 |
| `png-adler` | 1920 x 1080 x 4 | 2.736 | 2.711 | 2.741 | 1.32 |
| `png-ints-to-bytes` | 1920 x 1080 x 4 | 0.463 | 0.462 | 0.464 | 0.22 |
| `png-write-file` | 1920 x 1080 x 4 | 0.040 | 0.040 | 0.041 | 0.02 |
| `png-whole` | 1920 x 1080 x 4 | 14.700 | 14.693 | 14.735 | 7.09 |
| `ext-png-write` | 480 x 270 x 3 | 0.595 | 0.594 | 0.607 | 4.59 |
| `ext-png-read` | 480 x 270 x 3 | 0.332 | 0.328 | 0.333 | 2.56 |
| `ext-png-write` | 1920 x 1080 x 3 | 9.626 | 9.612 | 9.876 | 4.64 |
| `ext-png-read` | 1920 x 1080 x 3 | 5.270 | 5.258 | 5.299 | 2.54 |

- A 1080p RGBA picture takes 14.7 s to write from X_eTaL, an RGB one
  10.9 s; the image extension takes 9.6 s for the RGB one and 5.3 s to
  read it back. Both are far from what a codec costs (tens of
  milliseconds): the evaluator pays 5 to 7 microseconds a pixel, the
  extension pays for 6 million numbers written out and read as text.
- Of the 12.6 s of encoding RGBA, the two checksums are 5.4 s and the
  change to bytes 0.5 s; the rest is joining and reshaping arrays of 8
  million Ints and checking their range. It can be written tighter,
  but not by the factor of a hundred that is missing.
- Writing the file itself is 0.04 s. So raw frames for FFmpeg (no
  checksums, no chunks) cost the conversion to 8 bits and to bytes,
  about 2.4 s a 1080p frame, and a film never writes PNGs.
- The files were read back by FFmpeg (`tests/png.xtl`, exact) and the
  1080p ones by Node's zlib, which checks every CRC and the Adler-32.

### The native bridge

Calls from X_eTaL to the host's native functions (`bench/bridge.xtl`):
a call that carries a name and gives a number, the same through the
typed face of `xtl/Host.xtl`, and a program started and waited for
(`/bin/sh -c "exit 0"`).

| Kernel | Size | Median (s) | Least | Most | Microseconds a call |
| ------ | ---- | ---------- | ----- | ---- | ----- |
| `native-call` | 10000 | 0.174 | 0.173 | 0.179 | 17.4 |
| `typed-call` | 10000 | 0.176 | 0.175 | 0.177 | 17.6 |
| `run-a-program` | 200 | 1.051 | 1.012 | 1.054 | 5260 |

A megabyte of text to the host (written to a file) and back from a
program (`/bin/cat` of that file):

| Kernel | Size | Median (s) | Least | Most |
| ------ | ---- | ---------- | ----- | ---- |
| `text-to-host-1MiB` | 1 | 0.037 | 0.032 | 0.042 |
| `text-from-program-1MiB` | 1 | 0.019 | 0.018 | 0.039 |

- A call costs about 18 microseconds, whether bound directly or
  through the typed face. Fifty thousand calls a second
  is ample for control (start FFmpeg, ask for a variable) and wrong
  for data: a call a pixel would cost 36 s a 1080p frame.
- Text crosses fast: a megabyte in tens of milliseconds. Numbers cross
  as text (the extension's own figure is 2.6 million Floats a second;
  the PNG rows above agree), so pictures leave X_eTaL as files of
  bytes (`[]B_PUT`). Bytes can cross the bridge now (ask VE2, landed:
  `pr:i_nputBytes`, `pr:r_unBytes`); that path is not measured yet.
- Starting a program costs about 5 ms on this machine, against 1.3 to
  1.8 ms on the cloud host: this desktop runs more through a process's
  birth, and 200 starts a second is still far more than a film needs.

### A path tracer in the evaluator

The Glass library's example of X_eTaL-libraries (`44702df`): a glass
ball over a floor under a panel light, one sample a pixel, the whole
program from start to end under `bin/xetal`, at three sizes.

| Kernel | Size | Median (s) | Least | Most |
| ------ | ---- | ---------- | ----- | ---- |
| `glass-example-whole-program` | 8 x 6 | 2.459 | 2.443 | 2.482 |
| `glass-example-whole-program` | 32 x 24 | 5.535 | 5.528 | 5.619 |
| `glass-example-whole-program` | 64 x 48 | 15.611 | 15.594 | 15.842 |

- From 48 paths to 3072 the time grows by 13.2 s: 4.3 ms a path on
  this machine (step 2 measured 2.8 ms on an Apple M1 Max, and the
  loaded cloud host 4.7 ms). About 230 paths a second.

## The GPU

The central question of step 5: can a bounding volume hierarchy stored
in arrays be walked per ray by a bounded loop written in X_eTaL,
through X_eTaL-gpu, with code size that does not grow with the scene?

**Yes -- the translation; execution has one ask.** The walk lowers to
a fixed set of kernels with one retained device loop, its code the
same from 1e2 to 1e5 triangles, and the device's answers are the
evaluator's. But the current backend runs the retained loop on a
single work-item, so it is serial over the rays and NVIDIA's OpenCL
build fails past about 50 of them: filed as ask VG4
(`docs/asks/X_eTaL-gpu.md`) with the repro. Until it lands, the GPU
route is correct but not yet fast, and traced pictures stay on the CPU
reference (decision O3, `docs/design.md` D13).

### The program

`bench/bvh.xtl`; `just bvh-gpu` (`scripts/bvh-gpu.sh`) sizes and runs
it. The scene is a sphere band of t triangles in the unit cube, so the
walk costs what a real surface costs, not a worst case of overlapping
boxes (scattered random triangles were tried first: their boxes
overlap so much that the round cap grew past ten thousand). The tree
is complete and binary in Morton order, built by the evaluator pieces
measured above (cell keys, one `g_rade`, gathers, level-by-level box
unions); the walk is stackless over the heap numbering, one node event
a round, and its state is one rays-by-3 matrix -- node, arrived-from,
nearest hit -- because a `p_ower` over one array is kept as a device
loop, where a tuple state is expanded once per round. `tests/bvh.xtl`
holds the walk's answers equal to brute force, exactly, in the gate.

### Code size against scene size (`--regions`)

| Scene | Tree | Rounds | XIR | OpenCL C | Launches |
| ----- | ---- | ------ | --- | -------- | -------- |
| 1e2 triangles | 63 nodes | 256 | 273 lines, 31 KB | 1,937 lines, 65 KB | 89 |
| 1e4 triangles | 8,191 nodes | 1,024 | 320 lines, 357 KB | 2,082 lines, 74 KB | 119 |
| 1e5 triangles | 65,535 nodes | 3,072 | 338 lines, 1.6 MB | 2,136 lines, 77 KB | 131 |

- The OpenCL C -- the code -- is flat: what little grows is the tree
  build's unrolled levels (5, 12, 15), not the walk. The XIR bytes
  grow because the scene's data is written in it as constants; its
  lines do not.
- For scale: before regions, X_eTaL-gpu's own notes measured 258,581
  IR lines for one ray against 322 triangles. The same walk here
  without `--regions` is 63,755 XIR lines at 256 rounds (249 a round,
  where `--regions` is flat), and a tuple-state walk was killed still
  lowering after 11.5 minutes. One array as the loop state, under
  `--regions`, is the idiom.
- The rounds column is the cap that finishes every ray of a 6 by 6
  picture, found by running the same program in the evaluator; the
  program reports rays whose walk did not end, and had none.

### Running it (6 by 6 rays; VG4 bounds the picture)

`xetal-gpu run --device opencl:0 --regions --time --repeat 5`, f32,
against `bin/xetal` on the same file:

| Scene | Compile (first call) | A later call (device) | Device answers |
| ----- | -------------------- | --------------------- | -------------- |
| 1e2 | 15.8 s | 20 ms | the evaluator's: 12 hits of 36, every block sum within 1e-7 relative |
| 1e4 | 15.7 s | 85 ms | the evaluator's, within 1e-7 |
| 1e5 | 15.5 s | 241 ms | the evaluator's, within 1e-7 |

- The compile is NVIDIA's OpenCL build of the one program; the driver
  caches it, so a repeated first call can cost a second instead.
- In f64 (the device has fp64) the 1e4 nearest distance equals the
  evaluator's to every printed digit, and the sum of 36 distances to
  one unit in its last place (the reduction's order). X_eTaL-gpu's
  reference interpreter (`--device cpu`) equals the evaluator exactly
  at every size.
- A later call costs about 80 microseconds a round however many of
  the 36 rays are still walking: the retained loop is one work-item,
  serial. At 36 rays that is still about 25 times the evaluator's
  speed per ray and round, one GPU lane against a 3.7 GHz core --
  which says the arithmetic is fine and the granularity is everything.
- Past about 50 rays the OpenCL build hangs or fails
  (`CL_OUT_OF_RESOURCES`, `CL_OUT_OF_HOST_MEMORY`): the kernel holds
  some ninety private arrays each sized rays by 3. The fix asked of
  X_eTaL-gpu (VG4) is one work-item per ray with the state in
  registers; its own ray-performance notes name that execution
  granularity as the primary fix.

## Budgets

From the figures above, for this machine. The evaluator runs on one
core; frames can use all twelve.

### Traced pictures on the CPU backend

At 4.3 ms a path (a scene of a few spheres and a floor; a scene of
triangles needs the hierarchy of step 16 to stay near this -- the walk
above costs tens of node events a ray, each about two microseconds in
the evaluator):

| Picture | Paths | Time |
| ------- | ----- | ---- |
| 64 by 36, 4 samples | 9,216 | 40 s |
| 160 by 90, 1 sample | 14,400 | 62 s |
| 160 by 90, 16 samples | 230,400 | 17 min |
| 320 by 180, 16 samples | 921,600 | 66 min |
| 1920 by 1080, 64 samples | 132,710,400 | 6.6 days |

- The CPU backend serves tests up to about 64 by 36 at a few samples
  (under a minute each; a test suite wants seconds, so most tests trace
  a few hundred rays with known answers), and reference pictures up to
  160 by 90 at 16 samples, made once and stored (minutes each). Above
  that it serves nothing.
- Every film frame and every still meant to be looked at needs the GPU
  backend. This is the plan's own conclusion ("The number that shapes
  the plan"), now with this machine's figures, and it now waits on one
  named backend ask (VG4), not on an open question.

### 2D frames in the evaluator

A 1080p frame of five layers with one 9 by 9 blur, made into raw bytes
for FFmpeg: 5 overs (8.4 s), a blur (7.4 s), 8 bits and bytes (2.4 s):
about 18 s a frame on one core. Frames are independent, so 12 cores
give one in about 1.5 s: a 2.5 s piece at 60 frames a second (150
frames) in under 4 minutes, and previews at 960 by 540 in a quarter
of that. Phase 4 does not wait for the GPU; wide blurs and many deep
layer stacks at 1080p do.

### What one 1080p frame may cost

A two-second film at 60 frames a second is 120 frames. For it to
render overnight (8 hours) on one machine a frame may cost 4 minutes,
all told; for an edit-and-look loop a preview frame (960 by 540, few
samples) may cost 10 s. Of a final frame's 4 minutes the evaluator's
own share fits easily: 8 bits, bytes and the file are 2.4 s at 1080p,
and tone mapping, not written yet, is a few operations a value, so a
few seconds more. The tracing must fit in the rest on the GPU. What
the GPU half measured says the translated walk's arithmetic is not the
obstacle -- one serial work-item already walks a node event in 80
microseconds -- but no frame budget can be written for the device
until a picture of rays runs in parallel (ask VG4). Step 18 writes
that budget when it re-measures; until then the rule stands: final
pictures wait for the GPU backend, everything else proceeds.

### Which kernels must leave the interpreter (O2, decided)

Decided with the GPU half in; recorded as D12 in `docs/design.md`.

| Kernel | Evaluator | Decision |
| ------ | --------- | -------- |
| Ray generation, intersection, traversal, shading of a path | 2 to 5 microseconds a ray and primitive; 4.3 ms a path | leaves, for anything above a test picture: to the GPU as the same X_eTaL, translated (O3, D13), not to Rust |
| Building a grid or hierarchy (sort, group, gather) | under a second a million items | stays |
| Layers: over, blends, small blurs at 1080p | 1.7 s an over, 7.4 s a blur | stays (frames in parallel); a candidate for the GPU with the tracer, not for Rust |
| Floats to 8 bits and bytes | 2.4 s a 1080p frame | stays; cheap beside a traced frame |
| PNG (and later EXR, compressed) | 14.7 s a 1080p RGBA picture, stored | stays for stills as the tested reference (`xtl/Png.xtl`); a codec is one of the mechanisms Rust may provide (rule 1), and a native writer is possible now that bytes cross the bridge (ask VE2, landed); it is to be measured before it is chosen. Films pass raw frames to FFmpeg |
| Anything a call a pixel or a call a ray | 18 microseconds a call | never: data crosses as files of bytes |
| Running sums of Floats | quadratic | written another way until X_eTaL's D15 |

## Measuring again

On any machine: `just speed` replaces the evaluator tables (the script
prints the machine line and the tables; the per-item columns and the
prose figures follow from them), and `just bvh-gpu` the GPU ones,
after X_eTaL-gpu is built at its pin:

```sh
just siblings gpu
(cd work/gpu && scripts/xetal.sh && cd components && cargo build --release -p xetal-gpu-cli)
work/gpu/target/release/xetal-gpu devices
just bvh-gpu
```

When ask VG4 lands, move `GPU_COMMIT`, run `just bvh-gpu` with a
picture worth timing (`scripts/bvh-gpu.sh opencl:0 64` and up), and
write the frame budget above.
