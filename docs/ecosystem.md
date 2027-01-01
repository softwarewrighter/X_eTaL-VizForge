# What the sibling repositories give VizForge

Tried, not only read: every "tried" below is a small program run on
2026-12-31 on an Apple M1 Max (10 cores, 64 GB) from a scratch
directory, with nothing changed in any sibling. Times are one run each,
enough to size things; `docs/speed.md` (step 5) measures properly.

Verdicts: **use** as it is, **extend** (use, and add what is missing
here or by an ask), **learn from** (read it; write our own), **no**.

## The commits, and one set that works together

| Repository | Read at | X_eTaL it pins | Other pins |
| ---------- | ------- | -------------- | ---------- |
| X_eTaL (local clone) | `dd50b87c` (2026-12-27) | - | three commits behind the newest pin below |
| X_eTaL-libraries | `8c04068` (2026-12-28) | `23c71ea3` (2026-12-28) | - |
| X_eTaL-extensions | `4eeba00` (2026-12-28) | `23c71ea3` | libraries `9132a1c4`, gpu `3910b5e2` |
| X_eTaL-gpu | `2b2ab94` (2026-12-17) | `6ce09a6b` (2026-12-17) | libraries `dc65b9e`, extensions `ee08231` (2026-10-12) |
| X_eTaL-shaders | `06c14f4` (2026-12-22), with uncommitted work | `c8b09e7a` (2026-12-11) | gpu `9766314`, graphics `e6f6702`, libraries `71a1b81` |
| X_eTaL-graphics | `6611d8d` (2026-12-05) | `bcdd3530` (2026-11-29) | extensions `ecf574e` |
| try-3D-modelling-engines | `9c08710` (2026-12-23) | uses `../X_eTaL` as it stands | libraries `4d06302`, extensions `98e174e`, Bob 1.1.1 |

The pins differ by a month. Files of bytes (`[]B_PUT`) arrived in
X_eTaL on 2026-12-14, after the pins of X_eTaL-shaders and
X_eTaL-graphics. All use Rust 1.100.1.

**Proposed for step 3:**

| File | Commit | Checked |
| ---- | ------ | ------- |
| `XETAL_COMMIT` | `23c71ea33ce6330271b4ddeead6ba4d62f28bdc0` | the libraries' and extensions' own pin |
| `LIBRARIES_COMMIT` | `8c04068bb43b3103469300eb96d962761e3c2d9e` | every library trial below ran at this pair |
| `EXTENSIONS_COMMIT` | `4eeba0065ab89764f584e90fd506a15db4de6251` | same X_eTaL pin; the extension trials ran with an older build (below) |
| `GPU_COMMIT` | `2b2ab94257bb5e30756a8ad5d68e18af832f7cca` | built against X_eTaL `23c71ea3` in a scratch clone: builds, and the GPU trial gives the same answers. Its own gate was not run (ask VG1) |

Kinematics' 41 doc examples and its rig tests pass at `23c71ea3` too.
X_eTaL-shaders and X_eTaL-graphics are not pinned yet: nothing in
phases 0 and 1 needs them, and both would have to move a long way.
Step 18 pins whichever it uses.

## X_eTaL itself

**Use.** Beyond the language: `[]B_PUT`, `[]B_GET`, `[]B_GETR`,
`[]B_SIZE` and a Byte type, bit operations, tuples, `.xtln` typed data,
`[]ARGS`, error trapping, and the built-in libraries Geometry3D, Svg,
Stats and Combinators.

Tried: a 256 by 128 picture written as a binary PPM from X_eTaL
(98,319 bytes, the header's characters and the pixels as one Byte
vector), then opened and looked at. So PNG, GLB, STL and WAV writers
can be X_eTaL, with no extension.

Missing: environment variables, running a process, a monotonic clock,
native calls from plain `xetal` (`docs/asks/X_eTaL.md`).

## X_eTaL-libraries

| Library | Verdict | What was tried and found |
| ------- | ------- | ------------------------ |
| Vector3 | use | Dot, cross, length, normalize and a rotation on rows of points: right answers. Points are N by 3 |
| Matrix | use | Inverse of a 2 by 2. Has solve, determinant, eigenvalues, SVD, all in X_eTaL |
| Trig | use | Radians, with `a_tan2`, `a_cos`, hyperbolics |
| Random | use | Counter-based Philox: a sample is a function of a seed and (pixel, sample, interaction, dimension), which is exactly rule 5. About 10 microseconds a draw (its README; `b_itXor` is a built-in now). My first call with the wrong shape got a located error naming the shape wanted |
| Args, Format, Check, Csv, Strings, Parsing | use | Not tried here; used by the libraries above and by their tests |
| Scene | extend | Its text notation and constructors make triangles, spheres, materials, lights, a lens and emitters as plain arrays. No meshes with shared vertices, no hierarchy beyond rigid groups, no textures. VizForge's scene model (step 6) is its own; Scene stays the format of the reference renderer's tests |
| RayTrace | extend | Rays, triangle and sphere hits, nearest hit, shading, sRGB, pictures as SVG. Every ray is tested against every primitive: no acceleration structure |
| Glass | extend | Fresnel, refraction, absorption, area lights, path tracing with a bounce cap. Tried: its example at 8 by 6, 32 by 24 and 64 by 48, one sample: 0.95 s, 2.7 s and 8.6 s, about 2.8 ms a path; the picture (a glass ball over a floor under a panel) was looked at. Its tolerances stop it on Apple GPUs (ask VL1) |
| Extrusion | learn from | One simple contour without holes, ear clipping, a closed extruded solid; block letters only for the characters of "X_eTaL". Contours are 2 by N. Tried: a rectangle triangulated; my first two calls had the wrong shape and argument order and each got a located error |
| Geometry, Lens | not needed yet | 2D polygons with a hull; functional lenses over arrays |

None of them has a mesh with shared vertices, a bounding hierarchy, a
GLB, PNG or JSON writer, noise, curves or keyframes: that is VizForge.

## X_eTaL-extensions

| Part | Verdict | What was tried and found |
| ---- | ------- | ------------------------ |
| ABI V1 and the crates (`xetal-ext-abi`, `-sdk`, `-loader`, `-bridge`, `-values`) | use | Scalars, text and dense arrays to rank 9 of Bool, Int, Float, Char; errors and panics contained. No handles and no bytes (ask VE2) |
| `xetal-x` | learn from | The model for `vizforge` as a host: X_eTaL's CLI with a store that sends `ext:` paths to native code. The build found here is from 2026-11-17, and `--ext extensions` fails on the `cell` package, which has no built library; naming each extension works |
| The text bridge | use with care | Every argument and reply crosses as text: about 220,000 calls and 2.6 million Floats a second (its `docs/bridge.md`). Fine for a file name, wrong for a frame |
| `xetal-ext-values` | use | A host holding the evaluator's values hands them to native code typed: 1.4 to 1.8 ms for a 65536 by 3 array against 117 to 148 ms as text. This is how `vizforge` should take pixels from a program |
| image | extend | PNG and JPEG to and from Float arrays, resize. Tried: a 270 by 480 color picture written in 160 ms and read in 144 ms, equal to the original within 8-bit rounding, and looked at. Alpha is dropped and there are 8 bits a channel (ask VE3) |
| clock | use | Wall and monotonic time; used to time the trial |
| digest | use | SHA-256 and CRC-32 of text and files; tried on the picture |
| linalg | use where X_eTaL's Matrix is too slow | nalgebra behind a facade; tried a determinant |
| blender | learn from | How a program runs an outside one: it writes a script, runs `python3` on it with a timeout, and reads a log. Only `python3`, arguments split at spaces (ask VE1). VizForge never runs Blender as an engine (rule 2) |
| The Blender render farm (`docs/farm.md`, `farm/`) | learn from | Machines with a measured `speed` and `vram`, every machine computing the same division from two tracked tables. Its lesson for step 46: two machines with different tables rendered the same frames. No machine is in charge there; VizForge's farm has a coordinator |
| canvas, scene, three, audio, web, http, sqlite, cell | no | Windows, players and services belong to VizStudio or to nothing here |

## X_eTaL-gpu

**Extend.** It lowers X_eTaL source to its own IR and runs it on a CPU
interpreter, OpenCL 1.2, or Mojo (Metal here). Prepared sessions keep
kernels and buffers between runs; inputs can be bound from binary
array files (`.xta`); `--regions` keeps bounded loops and scalar
branches on the device.

Tried: a million rays against a sphere as thirteen lines of whole-array
X_eTaL, the count of hits and their mean distance.

| Where | Time | Answer |
| ----- | ---- | ------ |
| `xetal run` (the evaluator, f64) | 0.76 s | 62784 and 2.2604367441695166 |
| `xetal-gpu run --device cpu` (IR interpreter, f64) | 0.08 s | the same |
| `--device opencl:0` (f32) | 5 ms of launches after 0.27 s of setup | 62784 and 2.260436773 |
| `--device mojo` (Metal) | 0.07 s after a 5.4 s build | 62784 and 2.260436058 |

`xetal-gpu explain` shows the whole program fused into one kernel with
a tree reduction, nothing left to the evaluator.

What its own documents measure, and VizForge must plan around:

- A 640 by 256 picture of a 322-triangle logo: 476 s in the evaluator
  on 8 workers; 3.2 s for the first GPU call and 0.2 s after
  (`docs/m1max-ray-results.md`).
- Without `--regions` a loop over primitives is unrolled: program size
  and kernel launches grow with the scene.
- Float is f32 on Apple GPUs. Two GPUs differ in a few edge pixels (53
  of 655,360), and the f32 GPU from the f64 evaluator likewise.
- Glass does not run on Apple GPUs (ask VL1) and took 424 s to compile
  uncached on the RTX 5060 Ti.
- Apple's OpenCL keeps no compiled kernels between processes.
- It reaches no ray tracing hardware.
- Refused today: tuples as inputs and outputs, `w_here`, `s_\`,
  `g_rade`, reshapes whose shape comes from data. A range becomes a
  written-out constant (ask VG2).

## X_eTaL-shaders

**Extend, later** (steps 18 and 34). It compiles an X_eTaL function
inside a checked subset to WGSL, and so to Metal, Vulkan and Direct3D.

Tried: a layer effect as a function of a pixel's place and the time
(rings from the center) passed `xetal-shader check` and compiled to
five lines of WGSL; the same function evaluated in `xetal` gives the
color the shader must give. This is the route for row A11 (custom
effects as a function of pixel and time).

Limits: no loops with a count from the caller, no tuples as results,
arrays up to 2047 items, f32 and i32. It is early (its plan lists
branches, loops and compute shaders as to come), its working tree had
uncommitted changes when read, and it pins an X_eTaL before byte files.

## X_eTaL-graphics

**Learn from, perhaps use for previews.** A wgpu rasterizer (Metal,
Vulkan, Direct3D 12, WebGPU) with an offscreen target, lit meshes,
instancing and glTF loading, reached through an extension facade.

Tried: `xetal-gfx render cube --angle 60` wrote a 512 by 512 PNG in
0.43 s, looked at. `xetal-gfx info` reports that wgpu on this Mac
offers `ray-query`: hardware ray tracing is reachable through wgpu,
which bears on decision O3 (step 5 and step 18).

It pins an X_eTaL from 2026-11-29. A rasterized preview is not the
path tracer's picture, so it can serve fast model previews (step 24)
but never a result.

## try-3D-modelling-engines

| Part | Verdict | What was tried and found |
| ---- | ------- | ------------------------ |
| `xtl/Kinematics.xtl` | extend | Rotations, transforms, forward kinematics, two-bone inverse kinematics, look-at, a walk cycle. Tried at X_eTaL `23c71ea3`: 41 doc examples pass and its tests on the two rigs pass (50 limbs reach their targets). Points are 3 by N and angles degrees (ask VL2). MIT, the user's own: step 31 starts from it |
| `xtl/Rig.xtl` | learn from | Joints as arrays (parents, axes, pivots, rest angles) written to `.xtln`: the shape of a rig for step 31 |
| `xtl/Castle.xtl` | learn from | Parts placed by rule, terrain from noise; written to produce Sculta text, which VizForge does not |
| `xtl/Sculta.xtl` and the models | no | They drive Sculta (GPL): rule 2 and rule 3 |
| `CLAUDE.md`, the X_eTaL notes | use | Folded into `docs/xetal-notes.md` |

## What this changes in the plan

- The evaluator renders about 350 paths a second in Glass. A 1080p
  frame at 64 samples is 133 million paths: more than four days. The
  CPU backend is a reference for pictures of a few thousand pixels.
- Pixels must not cross the text bridge. Pictures leave as bytes written
  by X_eTaL, or through a host that reads the evaluator's values.
- The GPU translation is real and fast for whole-array code, and its
  open questions are the ones step 5 already asks: bounded loops over a
  hierarchy, f32, compile time, and glass.
- Two conventions for points exist among the things we use; step 6
  picks one.

## Since the audit: the asks landed

The tables above are the audit as it was made and are kept as its
record. Every ask it led to has landed, and the pins moved on
2026-12-31 (`docs/asks/`, `docs/design.md` D10):

| File | Commit | What it brought |
| ---- | ------ | --------------- |
| `XETAL_COMMIT` | `e1570044` | a host gives the library path (VX1); `[lints]` in every crate (VX2) |
| `EXTENSIONS_COMMIT` | `1796fb9c` | the Process extension (VE1), Byte arrays across ABI V1 (VE2), alpha, 16 bits and EXR in image (VE3), error codes (VE4), `docs/hosts.md` (VE5), bytes through the bridge's store (VE6). Its own X_eTaL pin is `b5587e34`, three commits before ours (ask VE7) |
| `LIBRARIES_COMMIT` | `44702df` | `Within` exports in Glass, Scene and RayTrace (VL1); `v:r_ows` and `v:c_olumns` (VL2) |
| `GPU_COMMIT` | `362f0b6` | its X_eTaL pin at `d1360677` (VG1), a long range as a table and an add (VG2), the lowering's README (VG3) |

What this changes in the rows above: ABI V1 carries bytes; the image
extension keeps alpha and writes 16 bits; a general process extension
exists and `vizforge` links it; Glass can be asked for tolerances that
single precision meets (its rigid-matrix checks stay at 1e-10).
Checked on Linux x86_64 without a GPU: the gate passes at these four
pins, and X_eTaL-gpu builds with its own scripts.
