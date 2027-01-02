# X_eTaL-VizForge -- Implementation Plan

VizForge is a headless, code-first visual computing engine written
mainly in X_eTaL. It models, renders, animates, simulates and edits
from program text, as a CLI (`vizforge`) and as X_eTaL libraries. It is
an independent alternative to Bloodshot, and covers what the user's
projects use Bob, Sculta, Remotion and Blender scripts for.

It has a second purpose, equal to the first: to show that a person or
a coding agent can learn X_eTaL from its documentation and build a
substantial application in it. So the algorithms are written here, not
borrowed by wrapping another engine.

Source: `docs/research.pdf` (the design conversation, archival). This
plan governs where they differ. The work is one agentrail saga,
`vizforge-parity`; its steps are listed under "Phases and steps" and
their full prompts are in `.agentrail/`.

## Scope

In scope: solid and surface modeling, model import and export, path
traced stills, keyframes, rigs and inverse kinematics, physical
simulation, 2D motion graphics and text, compositing and grading,
timelines and editing, video encoding, geometry and picture checks for
agents, rendering on several machines.

Out of scope:

- An interactive UI. X_eTaL-VizStudio is a separate repository, started
  when this saga is done. VizForge owes it a stable interface (step 48)
  and never depends on it.
- Sound synthesis, effects and mastering, which belong to the user's
  separate audio projects. VizForge places finished audio files on the
  timeline, reads cue times from them and muxes them. Bloodshot's sound
  rows are therefore marked "external" in the parity list, not missing.
- Blender compatibility, a CAD kernel, a browser build. Kept possible,
  not planned here.

## What "parity with Bloodshot" means

`docs/parity.md` (step 1) lists Bloodshot's capabilities at one pinned
commit, a row each, plus the modeling and agent-check rows of Bob and
Sculta that Bloodshot lacks. Each row has a status (none, partial,
done, external, declined), the step that delivers it, and the test or
example that proves it. Rows the user set aside are declined with
`future` as their step, and `docs/future.md` gives the reason for each
and what would bring it back. Parity is reached when:

1. every Bloodshot row is done, external, or declined by the user with
   the reason written down;
2. equivalents of its two flagship films, Celadon (a path traced
   ceramic cup, 2 s at 1080p60) and Copper Relay (a 2.5 s 2D piece with
   sound), are made with VizForge and look comparable side by side;
3. it runs on macOS arm64 and Linux x86_64.

Equal speed is not part of parity. Render times are measured and
published beside Bloodshot's.

## What exists already

Read for this plan (the pins have moved since: `docs/ecosystem.md`,
"Since the audit"): X_eTaL, X_eTaL-libraries (8c04068),
X_eTaL-extensions (4eeba00), X_eTaL-gpu (2b2ab94), X_eTaL-graphics
(6611d8d), X_eTaL-shaders (06c14f4), try-3D-modelling-engines, and the
Bob (1.1.1) and Sculta (0.4.8-dev) clones: their documents and exports,
not all their code. Bloodshot was read from its clone at the commit in
`BLOODSHOT_COMMIT` (branch `dev`; its changelog reaches 0.1.2, its README
still says 0.1.0): README, ARCHITECTURE, the skill and its references,
`docs/`, the changelogs and the command help, not its source. Step 2
tried the siblings out: `docs/ecosystem.md` has what was run, the
verdict on each part and the commits; `docs/asks/` what is missing;
`docs/xetal-notes.md` what a contributor must know. X_eTaL-video (YouTube videos made with Remotion) is not
needed for this work; it may become a user of VizForge later.

- **X_eTaL-libraries**: Vector3 (batched vectors), Extrusion (contours,
  triangulation, block letters), Scene (triangles, spheres, materials,
  lights, rigid groups, lens and emitter data), RayTrace (rays, hits,
  shading), Glass (Fresnel and Snell transport, area lights), Random
  (counter-based Philox samples), Matrix (inverse, solve, SVD), Trig,
  Args, Csv, Format, Check. No mesh with shared vertices, no
  acceleration structure and no GLB, PNG or JSON writer among them.
  Points are N by 3 here and 3 by N in Geometry3D and Kinematics; step
  6 picked rows, N by 3 (`docs/design.md`, D15).
- **X_eTaL-extensions**: `xetal-x`, a host that runs X_eTaL programs
  with native Rust extensions through a versioned interface (numbers,
  text, arrays up to rank 9; no handles, no bytes). A call from X_eTaL
  crosses as text (a 270 by 480 color picture took 160 ms to write), so
  pixels do not go that way; a host that holds the evaluator's values
  passes them typed, 80 times faster. Its `clock`, `digest` and
  `linalg` extensions are useful as they are; `image` writes 8 bits a
  channel without alpha. Its `blender` extension runs only `python3`:
  the pattern for FFmpeg, not the means. Its Blender render farm
  (`docs/farm.md`) is the precedent for step 46.
- **X_eTaL-gpu**: translates X_eTaL source to its own IR and runs it
  through OpenCL (NVIDIA and Apple) or Mojo, callable from `xetal-x`.
  It already ray traces the Scene and RayTrace libraries. It has no
  access to ray tracing hardware, Float is f32 on Apple GPUs, and the
  Glass library refuses to run there (its tolerances need f64). Tried:
  a million rays against a sphere, 0.76 s in the evaluator and 5 ms on
  the GPU after 0.27 s of setup. It builds against the X_eTaL the
  libraries pin.
- **X_eTaL-shaders**: compiles X_eTaL functions without loops to WGSL
  (tried: a layer effect as a function of place and time); branches
  and loops are planned.
- **X_eTaL-graphics**: a wgpu rasterizer with glTF loading and posing,
  fit for fast previews. wgpu reports `ray-query` on the M1 Max, so
  ray tracing hardware is reachable that way (decision O3).
- **X_eTaL** itself reads and writes bytes (`[]B_PUT`, `[]B_GETR`) and
  has bit operations, tuples, typed data files (`.xtln`), program
  arguments (`[]ARGS`) and error trapping: enough to write PNG, GLB,
  OBJ and STL in X_eTaL.
- **try-3D-modelling-engines**: working models, a kinematics library
  (forward, two-bone inverse, look-at, a walk cycle), and written
  findings on where X_eTaL helped and hurt.

Missing today, so supplied by the host (step 4) or asked for:

- Reading environment variables and running any process: neither has an
  entry in X_eTaL's reference.
- Native calls from plain `xetal` (`[]S_VO`): planned in X_eTaL (Saga
  23), not started; until then programs need an extension host.
- Records and sum types: scenes are tuples and parallel arrays.

### The number that shapes the plan

X_eTaL-gpu measured one 640 by 256 picture of a 322-triangle logo on an
M1 Max (`docs/m1max-ray-results.md`): 476 s in the evaluator on 8
workers; on the GPU 3.2 s for the first call and 0.2 s after that.
A two-second 1080p60 film is 120 frames of about 13 times as many
pixels, with many samples each. Step 2 measured the Glass library's
path tracer in the evaluator at about 2.8 ms a path: a 1080p frame at
64 samples would take four days. So the CPU backend is a reference for
small pictures, and every film needs the GPU. The same repository
records that a loop over primitives is unrolled when translated, so
code size grows with the scene, and that a data-dependent query was
refused. Whether a hierarchy can be walked on the device is therefore
the first technical question of the project: step 5 answers it.

## Architecture

```
models, scenes, films (.xtl)          CLI users, agents, later VizStudio
            |                                      |
            v                                      v
   VizForge libraries (X_eTaL)  <-----  vizforge (commands in X_eTaL)
   mesh curves sdf solid check          model check render film encode ...
   trace material camera film                      |
   motion rig sim layer edit                       v
            |                           host (Rust, on xetal-x): processes, env,
            v                           files, codecs, fonts, GPU device
   scene value: arrays and tuples  -->  backends: cpu (X_eTaL, reference)
   (geometry, ids, transforms,                    gpu (X_eTaL kernels,
    materials, lights, camera)                         translated)
```

- `xtl/` holds the libraries, one concern each, importable without the
  CLI: solving a robot arm's joints must not require a renderer.
- `cli/` holds the commands, in X_eTaL. `host/` is one Rust workspace
  that runs them and supplies only what X_eTaL cannot do.
- `examples/` holds the gallery, `tests/` the X_eTaL tests, `reg/` the
  CLI goldens.
- The scene value is separate from every renderer, so the CPU and GPU
  backends, the exporters and the checks all read the same thing.

### The film model

```
assets = prepare(params)         once, cached by content
scene  = scene_at(assets, t)     pure: any t, any order
frame  = render(scene, config)   pure: config holds backend, seed, size
```

A model is a scene without time, a still is one `t`, a film is a range
of them, an edit is a function from film time to clips. This is what
makes frames independent, so rendering can be resumed, split over
processes and hosts, and checked by rendering a frame twice. A
simulation depends on its past, so it is baked in order to a cache
first and read by time after that.

The same backend, machine and seed give the same bytes. The CPU and GPU
backends agree within a stated tolerance, not bit for bit.

### Conventions

Taken from the existing libraries: right-handed, y up, radians inside
the libraries, meters, points as N by 3 rows, triangles as M by 3
one-based indices, linear RGB until the final transform. Commands may
take degrees where they say so.

### The CLI

```
vizforge check FILE                geometry and scene checks
vizforge inspect FILE --json       parts, sizes, topology, parameters
vizforge export FILE --out m.glb   also obj, stl, ply, 3mf, svg, xtln
vizforge render FILE --at 1.5 --out s.png --backend cpu|gpu --set k=v
vizforge film FILE --out f.mp4 --jobs 8 --resume
vizforge sheet FILE                several views or times on one picture
vizforge verify FILE               determinism, backends, flashes, size
vizforge catalog "round an edge"   search functions, recipes, examples
vizforge doctor                    host, GPU, FFmpeg, fonts
```

Settings come from the command line, then the environment, then the
project file, then defaults. Diagnostics go to stderr, results to
stdout; exit statuses are documented. Step 6 settled the contract
(options, settings, exit statuses, the JSON and its schema version):
`docs/design.md`, "The commands". Each command is an X_eTaL program
from step 6 on, and says so until its step builds it.

## Decisions

Settled, from the user's request and the research conversation:

| # | Decision |
| - | -------- |
| V1 | Native implementation in X_eTaL with Rust for mechanisms; no wrapping of other engines |
| V2 | Headless; the UI is X_eTaL-VizStudio, after parity |
| V3 | Audio is made elsewhere; VizForge places and muxes it |
| V4 | Binary `vizforge`, MIT license |
| V5 | FFmpeg, run as a process, encodes video |
| V6 | Requirements are taken from Bloodshot, not its source or structure |

Open, with the plan's recommendation and the step that decides it with
measurements or with the user:

| # | Question | Recommendation | Step |
| - | -------- | -------------- | ---- |
| O1 | How native code is reached | decided in step 4 as recommended (`docs/design.md`, D1): `vizforge` is a host built on the crates `xetal-x` is built on, with VizForge's own extension linked in; move to `[]S_VO` when it lands | 4 |
| O2 | Which kernels leave the interpreter | decided in step 5 as recommended (`docs/design.md`, D12): only tracing leaves, to the GPU as translated X_eTaL, never to Rust; everything else measured fits the evaluator | 5 |
| O3 | GPU route | decided in step 5 as recommended (`docs/design.md`, D13): X_eTaL-gpu's translation of the same X_eTaL source, shown correct with code size flat in the scene; execution granularity is its ask VG4, and step 18 re-measures when it lands. Hand-written kernels only if the user agrees after that | 5, 18 |
| O4 | Exact mesh booleans | attempt in X_eTaL; a permissively licensed Rust kernel only if robustness fails the test set | 13 |
| O5 | Where general libraries end up | grow them here, offer them to X_eTaL-libraries once stable | 15 |
| O6 | Bloodshot rows to decline | 19 rows asked in step 1: two kept, one declined, 16 set aside in `docs/future.md`; the rest proposed from the parity list | 1, 45 |

## Phases and steps

Each phase ends with something usable, and phases 1 to 4 each replace
one tool for the user's own work. Phase 5 needs only phase 2 and the
film model (step 26), so it may be moved ahead of phase 4.

### Phase 0 -- foundations

1. `parity-inventory` -- clone and pin Bloodshot; write `docs/parity.md`
2. `ecosystem-audit` -- what each sibling offers; `docs/ecosystem.md`,
   first asks; this plan corrected
3. `scaffold` -- pins, `bin/xetal`, justfile, gate, goldens, `vizforge
   --version`, README
4. `host-services` -- processes, environment, temporary files; O1
5. `speed-and-gpu-trial` -- kernels measured, a hierarchy walked on the
   GPU or shown impossible, frame budgets; O2, O3
   (done: the evaluator measured on the Arch Linux machine, quiet; the
   hierarchy walked on its RTX 5060 Ti with code size flat in the
   scene and the evaluator's answers, but serially -- the
   execution-granularity ask VG4 gates step 18. `docs/speed.md`)
6. `scene-model` -- the scene value, conventions, parameters, the
   CLI contract; `docs/design.md`
   (built: `xtl/Stage.xtl`, `xtl/Params.xtl`, three samples in
   `examples/`, the eight commands in `cli/` with `inspect` and
   `export` to `.xtln` working; decisions D14 to D22. The samples and
   the contract are shown to the user before the step is completed.)

### Phase 1 -- models (what Sculta and Bob are used for)

7. `mesh-core` -- meshes as arrays, primitives, transforms, normals
8. `mesh-check` -- topology and size checks, `check` and `inspect`
9. `mesh-export` -- GLB, OBJ and STL written in X_eTaL
10. `curves-and-surfaces` -- splines, extrude, revolve, sweep, loft
11. `mesh-modifiers` -- bevel, shell, mirror, array, bend, subdivision
12. `sdf` -- distance fields, smooth blends, meshing
13. `mesh-booleans` -- union, cut and intersection of solids; O4
14. `mesh-import` -- GLB, OBJ, STL and PLY in; PLY, 3MF and UVs out
15. `models-release` -- a gallery compared with Bob and Sculta

### Phase 2 -- stills

16. `rays-and-bvh` -- batched rays, an array-built hierarchy
17. `path-tracer` -- wavefront path tracing, seeded sampling, lights
18. `gpu-backend` -- the same tracer on the GPU; O3
19. `materials` -- a principled surface, glass, metals, recipes
20. `camera-and-image` -- lens, exposure, tone mapping, PNG and EXR
21. `textures-and-sky` -- procedural and image textures, environments
22. `noise-control` -- adaptive sampling, fireflies, a denoiser
23. `caustics` -- light focused by glass and water, traced from the lights
24. `picture-feedback` -- contact sheets, picking, comparison metrics
25. `stills-release` -- a Celadon equivalent, still

### Phase 3 -- film

26. `film-model` -- time, parameters, any frame on its own
27. `keys-and-easing` -- keyframes, easings, paths, camera moves
28. `frame-runner` -- parallel, resumable, checked frames
29. `encode-and-mux` -- FFmpeg presets, audio placement
30. `motion-blur` -- shutter sampling
31. `rigs-and-ik` -- skeletons, inverse kinematics, skinning, clips
32. `film-release` -- Celadon in motion and a rigged short

### Phase 4 -- motion graphics (what Remotion is used for)

33. `text-and-shapes` -- font outlines, vector shapes, SVG
34. `layers` -- 2D and 3D layers, masks, blends, effects
35. `timeline` -- sequences, transitions, cuts, speed ramps, captions
36. `array-animations` -- arrays, reductions and axes, animated
37. `motion-release` -- a Copper Relay equivalent and a lesson clip

### Phase 5 -- simulation

38. `sim-core-particles` -- the bake and cache, particles, forces
39. `rigid-bodies` -- collisions, stacking, joints, fracture
40. `cloth-and-soft` -- cloth, soft bodies, hair strands
41. `fluids-and-grains` -- liquids, sand and snow, ocean surface
42. `volumes` -- fog, smoke and fire, and tracing them
43. `simulation-release` -- one film for each solver

### Phase 6 -- production and parity

44. `grade-and-track` -- grading, LUTs, film looks, planar tracking
45. `parity-gaps` -- the rows still open, planned or declined with the
    user
46. `render-farm` -- a farm of GPU nodes: work shared by measured speed and free
    video memory, beside other jobs on the same cards
47. `catalog-and-skill` -- the searchable catalog, the agent skill, a
    fresh-agent trial
48. `stable-interface` -- what VizStudio will build on
49. `parity-release` -- every row proven, both platforms, the report

## Working in parallel

Agreed with the user on 2026-12-31: once the shared base exists, lanes
are worked by sub-agents at the same time, each in its own git worktree
and branch. Steps 4 to 7 stay in order on `main`: host services, the
measurements, the scene model and the mesh core are what every lane
builds on. One early split is safe: in step 5 the evaluator
measurements and the GPU hierarchy trial do not depend on each other.

### The lanes

| Lane (prefix) | Steps | Needs first | Notes |
| ------------- | ----- | ----------- | ----- |
| `models` | 8 to 14 | 7 | 9, 10 and 12 can run side by side inside it; 11 and 13 need 10 and 12 |
| `trace` | 16 to 24 | 6, and step 5's answer on the GPU | 19 to 21 can run side by side after 17 |
| `motion` | 27, 31 | 6 | both are libraries that work without a renderer |
| `draw` | 33, then 34 | 6 | text, shapes and layers, on the CPU until 18 lands |
| `sim` | 38 to 42 | 26 | starts when the film model has landed; 39, 40 and 41 can run side by side after 38 |

On `main`, in order, between merges: the film steps 26, 28, 29, 30
(they join `trace` and `motion`), 35 and 36, the releases 15, 25, 32,
37 and 43 (each is a merge point: its lanes are merged first), and
phase 6.

### Rules for a lane

1. A branch `feat/<lane>` in its own worktree, from the `main` commit
   that holds what it needs. Its first commit sets up the saga there:
   `agentrail rename prefix <lane>`, then `agentrail reserve N --for
   <owner>` on every pending step that is not the lane's, so the cursor
   visits only its own.
2. `just xetal` once in the worktree (`work/` and `bin/` are not
   tracked, so each worktree builds its own), then the usual protocol:
   `next`, `begin`, work, commit, `complete`.
3. A lane writes only its own libraries, tests, examples and goldens,
   and its rows of `docs/parity.md`. A change to the scene model, the
   host, the scripts or another lane's library is not made in a lane:
   it is reported, and made on `main`.
4. Decisions that `docs/plan.md` lists as open, and every ask of a
   sibling repository, come back to the user through the coordinator.
5. Every lane's pictures are looked at twice: by the lane, and by the
   coordinator before the merge (rule 8).
6. Merging is the coordinator's work, one lane at a time: the gate on
   the lane, `agentrail complete --done` and `agentrail archive` there,
   merge into `main`, `agentrail close N --commit REF` for each of its
   steps on `main`, the gate again. `CHANGES.md`, `docs/parity.md` and
   `docs/design.md` will conflict line against line; both sides are
   kept.
7. At most four lanes at once, and fewer when a machine cannot build
   and test that many side by side without the timings in
   `docs/speed.md` becoming noise. Measurements are taken on a quiet
   machine, not while lanes run.

The saga commands in rules 1 and 6 follow `CLAUDE.md` and agentrail's
help; they have not been rehearsed here. The first split is made with
one lane, checked with `agentrail audit`, before the others start.

### Moving to another machine

The user may move this work to a machine with more resources. Nothing
needed to resume may live outside the pushed repository:

- A fresh clone, `just tools`, `just xetal` and `just gate` are the
  whole setup; the siblings are cloned from GitHub at their pins, and
  local sibling checkouts are optional (`XETAL_SOURCE`,
  `SIBLINGS_SOURCE`).
- No absolute path, host name or user name is tracked. `work/`, `bin/`
  and `out/` are rebuilt.
- Push before leaving a machine: `main`, every lane branch, and the
  saga record with them. Session logs stay on the machine that made
  them (`~/.agentrail/sessions/`); carrying them is the user's choice.
- Every measurement names its machine, and `docs/speed.md` is measured
  again on the new one (`just speed`). A stored picture is compared within its
  tolerance; the promise of equal bytes holds for one backend on one
  machine, so byte-exact picture goldens are made again there, and the
  commit says so.
- The comparison engines (Bloodshot at `BLOODSHOT_COMMIT`, Bob, Sculta)
  are cloned by hand into `work/` when a step compares with them.
- More cores and a larger GPU change the budgets of step 5, not the
  design: the CPU backend stays the tested reference.

Where the work has run (2026-12-31): macOS arm64 (an Apple M1 Max,
steps 1 to 4); Linux aarch64 in a container on it (step 4: build,
warnings, tests); Linux x86_64 in a cloud container without a GPU (the
whole gate, and the evaluator half of step 5: `docs/design.md`, D6).
Next is an Arch Linux machine with a GPU, which finishes step 5.

The asks of steps 2 to 5 landed in the siblings on 2026-12-31 and were
taken up in step 50 (asks-landed, worked out of order beside step 5):
the four pins moved, each in its own commit with the gate passing, and
the workarounds went (`docs/design.md`, D10; `docs/asks/`). The one
ask that followed, VE7, landed too and was taken up in step 51
(extensions-repin): no ask is open.

## Testing

- Geometry: properties on whole arrays (closed, outward, volume against
  the formula), not only stored outputs.
- Rendering: scenes with known answers (a furnace test, a lit plane,
  Snell's angle), the CPU backend as the reference for the GPU, stored
  pictures compared by tolerance.
- Simulation: conserved quantities, known solutions, the same bake
  twice.
- CLI: `reg-rs` goldens, including every error message.
- Resources: long runs watch memory, open files and child processes.
  try-3D-modelling-engines found that local functions can leak memory a
  call, and frames are exactly that kind of repeated work.
- Formats: files are read back by an independent tool (the glTF
  validator, ffprobe).

## Risks

| Risk | Answer |
| ---- | ------ |
| The interpreter is far too slow for films | known (see above); the CPU backend is the reference for small pictures, and the GPU backend comes straight after the tracer, before materials |
| The GPU translation cannot walk a hierarchy | tried in step 5, with the asks to X_eTaL-gpu filed then; phases 1 and 4 do not depend on it, so they can go first |
| Large 2D frames are slow in the evaluator too | measured in step 5 (`docs/speed.md`): about 25 s for a 1080p frame of five layers and a blur on one core of a cloud host, so workable with frames in parallel; wide blurs and many layers want the GPU |
| Booleans are not robust | distance fields come first and cover many models |
| The scope is Bloodshot's, by a small team | phases useful on their own; 16 rows are set aside in `docs/future.md`; step 45 lets the user decline more |
| Bloodshot changes monthly | parity is against the pinned commit |
| License | Rechecked in step 1 from each LICENSE file at the commits in `docs/parity.md`: Bloodshot MIT, Bob MIT, Sculta GPL-3.0-or-later (also in its Cargo.toml and README). Nothing is copied or ported from Sculta; its rows come from its documentation |

## What the saga records about the language

Each step's summary names what X_eTaL made easy, what it made hard and
what was asked for, and `docs/findings.md` collects it. Step 47 runs
the test that matters most: a fresh agent, given only the documentation
and the skill, builds a model and a film.
