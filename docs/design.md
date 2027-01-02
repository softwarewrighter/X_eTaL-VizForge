# Design

How VizForge is put together, and the register of decisions. The plan
(`docs/plan.md`) says what is built and in which order; this document
says how what exists works and why it is so: the host, its services,
the scene value and its conventions, what a user's file is, and the
contract of the commands.

## The host

`vizforge` is one binary, built from the Rust workspace `host/`. It
does three things: it reads the command line, it prints help, version
and usage errors, and it runs X_eTaL. Running X_eTaL means X_eTaL's own
command line (the `xetal-command` crate, from the clone at
`XETAL_COMMIT`) in the same process, with a store that sends paths
starting `ext:` to the `host` extension and everything else where
`xetal` sends it. Nothing of the language is repeated or changed.

| Command | What runs |
| ------- | --------- |
| `vizforge run FILE [ARGS]` | X_eTaL's `run`, with the VizForge libraries on its path |
| `vizforge doctor` | `cli/doctor.xtl`, an X_eTaL program |
| `vizforge check`, `inspect`, `export`, `render`, `film`, `sheet`, `verify`, `catalog` | `cli/NAME.xtl`, X_eTaL programs that read their own words ("The commands", below) |
| `vizforge xetal ...` | any X_eTaL subcommand (`type`, `lint`, `doc --test`, `eval`), in this host |

A command is an X_eTaL program in `cli/`; its pure parts are a library
beside it (`cli/Checks.xtl` for `doctor`), tested without running any
tool.

X_eTaL finds libraries in the directories of `XETAL_PATH`, the
user's own, and then in those its host gives it. `vizforge` gives its
own before it runs X_eTaL (`xetal_command::set_library_path`): `xtl/`,
`cli/`, the binding macro of X_eTaL-extensions and every library of
X_eTaL-libraries at its pin. The environment is left as it was found,
so a program that `vizforge` starts sees the user's `XETAL_PATH` or
none. Its home, the directory that holds `xtl/` and `cli/`, is
`VIZFORGE_HOME`, or else the repository it was built in. Messages show
the home relative to the current directory when it is inside it.

### Exit status

| Status | Meaning |
| ------ | ------- |
| 0 | done |
| 1 | the program or the command failed and said why; `doctor`: something needed is missing |
| 2 | the command line was not understood (an option, a parameter or a setting) |
| 3 | `check`, `verify`: the file ran, and something is wrong with what it made |
| 4 | the command, or the part of it asked for, is not built yet |
| n | `run`: the status a program gave to `[]E_XIT` |
| 130 | interrupted (SIGINT, SIGTERM, SIGHUP); the programs it started were ended first |

## Host services

What X_eTaL lacks and a visual tool needs from the operating system.
The Rust is mechanism only (rule 1): what to run and why is X_eTaL.

| Crate | What it is |
| ----- | ---------- |
| `xetal-ext-process` (X_eTaL-extensions, at its pin) | the Process extension: the process engine and the functions that run programs, read the environment and make temporary directories. It began here and was offered (ask VE1) |
| `vizforge-host-sys` | the `host` extension's functions: the platform, this process's use of the system, replacing a file in one step |
| `vizforge-ext-host` | the `host` extension: the list of those functions for the loader |
| `vizforge` | the binary, with both extensions linked in |

`xtl/HostNative.xtl` binds each native function of `host` in one line
and the Process extension's `ProcessNative.xtl` binds its own;
`xtl/Host.xtl` is the typed face programs import, over both, and its
header and doc examples are the reference for its use. The Process
library itself (`"pr:" u_se< "Process"`) is on the library path too:
it has what `Host.xtl` has not yet, standard input and both outputs as
bytes.

### Running a program

- A program is an executable and a list of argument texts. There is no
  shell: nothing is split, expanded or quoted, and an argument may be
  empty or hold any Unicode text except NUL.
- An extension function takes at most two arguments, so a program to
  run is a spec filled in steps: `spec` gives a handle, the setters
  fill it, `start` uses it up and gives the handle of the run. The
  arguments cross as one joined text and the length of each, which
  needs no escaping.
- Both output streams are read on threads of their own while the
  program runs, so neither can fill and stall it. Each is kept up to a
  bound (16 MiB unless set) and counted beyond it; `ho:w_ait` fails
  with `error[cut]` rather than give a part.
- A program runs in a process group of its own. A timeout, a stop and
  an interrupt of `vizforge` signal the group (SIGTERM, then SIGKILL
  after half a second), so what the program started ends with it. When
  the program has ended, what is left of its group is killed.
- One watcher thread a program waits for it, enforces the timeout
  whether or not anyone waits, and reaps it. No other code signals the
  group, so a process id is never signaled after it was reaped.
- Output is waited for two seconds after the program ended: something
  that left the group and kept the stream open cannot hang the caller.
- A run gives `(why, status, out, err, seconds)`. `why` is `exit`,
  `signal`, `timeout` or `stopped`; `status` is the exit status, or the
  signal's number negated. A program that ran and failed is a result;
  one that could not be started is an error (`no-program`,
  `no-directory`).
- Output is text: bytes that are not UTF-8 are replaced. Standard input
  is text. Bytes cross too, through the Process library
  (`pr:i_nputBytes`, `pr:r_unBytes`; ask VE2, landed).
- Unix only (macOS and Linux), as the plan's platforms are.

### Errors

Each native failure carries a short code of its own (`no-program`,
`bad-timeout`), which the bridge makes the X_eTaL error's code: a
program traps `error[no-program]`. The message starts with the native
function's name (`process/start: cannot run ...`), and the located
message shows the program's own line as "called from the program
here". The facade binds each function with `ffi:c_oded<`; it reads no
message.

### Files and the environment

- `ho:w_rite` writes beside the target, syncs, and renames over it: a
  reader or a crash finds the old file or the new one. `ho:r_eplace`
  is the rename alone, for files made by other means.
- `ho:t_emp` makes a new directory under the system's temporary
  directory; `ho:c_lear` removes only a directory this run made that
  way, and anything else is `error[not-temp]`.
- `ho:u_sage` gives memory, open files and running programs, for the
  long-run checks the plan asks of every repeated job.

### Files of bytes

`[]B_PUT`, `[]B_GET`, `[]B_GETR` and `[]B_SIZE` read and write the
disk's files as they are, as under plain `xetal`: the bridge's store
passes bytes on to the disk. A test of the host holds that
(`bytes_reach_the_disk_as_bytes_and_come_back`).

### What `doctor` reports

The platform, `ffmpeg` and `ffprobe` (found on `PATH`, and their
version), the number of font files in the system's and the user's font
directories, and the GPU devices: on macOS from `system_profiler`, on
Linux from `nvidia-smi` and, when it gives none, `lspci`. FFmpeg and
fonts are needed, and their absence is exit status 1; no GPU is not a
failure.

## The scene value

Everything shares one value: a model is a scene without a camera, a
still is a scene at one time, a film is a scene at each of its times.
The library is `xtl/Stage.xtl` (`"st:" u_se< "Stage"`). It extends
the `Scene` library of X_eTaL-libraries and does not replace it: it
adds what Scene's arrays do not hold (shared vertices, names, parts,
instances, attributes, a text form) and lowers to exactly the arrays
Scene checks and RayTrace and Glass take.

### Conventions

Right-handed, y up, meters, radians, seconds, linear RGB until the
final transform. Points are rows: N by 3. Triangles are M by 3
one-based indices, counterclockwise seen from outside. A transform is
4 by 4 and multiplies a column vector (`v:t_ranslation`,
`v:r_otationY` of Vector3); its last row is 0 0 0 1 and its
determinant is not 0. Where a library that keeps points as 3 by N
columns is called (Geometry3D, Kinematics), `v:r_ows` and
`v:c_olumns` convert at the call, and nothing of VizForge stores
columns.

### What it holds

A scene is a tuple of eight named sections. Programs never take it
apart: they use the functions below, so a later version can add a
section (curves, volumes, layers, rigs) without breaking them.

| Section | Holds |
| ------- | ----- |
| `version` | 1 |
| `geometry` | every part's points pooled (N by 3), triangles (M by 3, into the pool), the part of each triangle, and normals (N by 3), UVs (N by 2) and colors (N by 3), zeros for a part that has none |
| `parts` | names, the material of each by name, counts (points, triangles), and which attributes each has |
| `instances` | names, the part of each by name, transforms (I by 4 by 4) |
| `materials` | names, kinds (0 opaque, 1 glass), surfaces (K by 4: RGB, reflection), optics (K by 5: transmission, index, RGB absorption), emission (K by 3) |
| `lights` | names, rows (L by 6: position, RGB intensity) |
| `camera` | whether there is one, the view (eye, target, up, vertical field in radians) and the lens (aperture, focus distance) |
| `environment` | the radiance of what no ray hits, RGB |

A scene is written from the bottom up, each line adding to the scene
on its right, and reads from the top down:

```
(0.0 0.25 0.45, 0.0 0.04 0.0, 0 1 0, 0.6) st:c_amera
("lamp", 0.3 0.6 0.4, 40 40 40) st:l_ight
("table", (points, triangles), "oak") st:p_art
("oak", 0.35 0.22 0.12, 0.0) st:o_paque
st:n_ew @
```

| To add | Function |
| ------ | -------- |
| a part, with one instance of its name | `(name, (points, triangles), material) st:p_art` |
| another instance; a new transform for one | `(name, part, transform) st:i_nstance`; `(name, transform) st:m_ove` |
| a whole model under a name | `(name, model, transform) st:p_lace` (its names become `name/...`) |
| attributes of a part | `(part, rows) st:n_ormals`, `st:u_vs`, `st:c_olors` |
| materials | `(name, color, reflection) st:o_paque`, `(name, index, absorption) st:g_lass`, `(name, radiance) st:e_mitter` |
| a light, the camera, its lens, the environment | `st:l_ight`, `st:c_amera`, `st:l_ens`, `st:e_nvironment` |

A part names its material and an instance its part, so the order of
the lines is free; `st:c_heck` resolves the names. The accessors
(`st:p_oints`, `st:i_ndices`, `st:p_artNames`, `st:t_ransforms`, ...,
listed by `vizforge xetal doc xtl/Stage.xtl`) give each table, and
`st:t_riangles` with `st:t_riangleMaterials` give the world-space
T by 3 by 3 triangles and material numbers that Scene, RayTrace and
Glass take.

### Validation

Every function checks what it is given, and `st:c_heck` checks the
whole: names across tables, shapes, finite numbers, indices inside
their part, a transform that can be inverted. An error is
`error[bad-scene]` and names the thing and says what is wrong with
it. X_eTaL locates it at the line of the program that was run (for a
file run by a command, see "How a command runs a file"):

```
error[bad-scene]: part `leaf`: names `gold`, which the scene does not define; it has `green`, `glass`
error[bad-scene]: instance `two`: names `cup`, which the scene does not define; it has `floor`, `leaf`
```

### Text form

`path st:w_rite! scene` writes a checked scene as `.xtln`, one entry
named `scene`, and `st:r_ead path` reads it back exactly: the same
value, every Float to its last bit. It is what tests compare, what
caches hold and what VizStudio will read. The text is X_eTaL's own
data notation, so `vizforge xetal data FILE --json` gives it as JSON.
A file whose `version` is not this library's is refused, naming both.

```
scene := (
  ("version", 1),
  ("geometry", (
    ("points", 3 3 r_eshape 0.0 0.0 0.0 1.0 0.0 0.0 0.0 1.0 0.0),
    ("triangles", 1 3 r_eshape 1 2 3),
    ("partids", 1 r_eshape 1),
    ("normals", 3 3 r_eshape 0.0 0.0 0.0 0.0 0.0 0.0 0.0 0.0 0.0),
    ("uvs", 3 2 r_eshape 0.0 0.0 0.0 0.0 0.0 0.0),
    ("colors", 3 3 r_eshape 0.0 0.0 0.0 0.0 0.0 0.0 0.0 0.0 0.0)
  )),
  ("parts", (
    ("names", 1 r_eshape e_nclose "leaf"),
    ("materials", 1 r_eshape e_nclose "green"),
    ("counts", 1 2 r_eshape 3 1),
    ("attributes", 1 3 r_eshape 0 0 0)
  )),
  ("instances", (
    ("names", 1 r_eshape e_nclose "leaf"),
    ("parts", 1 r_eshape e_nclose "leaf"),
    (
      "transforms",
      1 4 4 r_eshape 1.0 0.0 0.0 0.0 0.0 1.0 0.0 0.0 0.0 0.0 1.0 0.0 0.0 0.0 0.0 1.0
    )
  )),
  ("materials", (
    ("names", 1 r_eshape e_nclose "green"),
    ("kinds", 1 r_eshape 0),
    ("surfaces", 1 4 r_eshape 0.1 0.8 0.2 0.1),
    ("optics", 1 5 r_eshape 0.0 1.0 0.0 0.0 0.0),
    ("emission", 1 3 r_eshape 0.0 0.0 0.0)
  )),
  ("lights", (("names", 0 r_eshape e_nclose ""), ("rows", 0 6 r_eshape 0.0))),
  ("camera", (
    ("given", 0),
    ("view", 0.0 0.0 0.0 0.0 0.0 0.0 0.0 0.0 0.0 0.0),
    ("lens", 0.0 1.0)
  )),
  ("environment", 0.0 0.0 0.0)
)
```

## A user's file

A model, a scene or a film is an X_eTaL library: a file whose exports
say what it is. `examples/cup.xtl`, `two-cups.xtl` and
`turning-cup.xtl` are one of each.

| The file exports | It is | The function |
| ---------------- | ----- | ------------ |
| `l:m_odel` | a model | `{ parameters -> scene }`, a scene with no camera |
| `l:s_cene` | a scene | `{ parameters t -> scene }`: the scene at `t` seconds |
| `l:s_cene` and `l:f_ilm` | a film | as a scene; `l:f_ilm := { @ -> st:f_ilm (seconds, rate, size) }` |

`l:s_cene` is a pure function of its parameters and the time: it
knows nothing of frames before it, so any frame can be made alone
(the film model of `docs/plan.md`). A file with no parameters takes
`@` in their place (`{ @ -> ... }`, `{ _u t -> ... }`).

### Parameters

`l:p_arameters` declares what `--set` may change, with `xtl/Params.xtl`
(`"pa:" u_se< "Params"`), in the order the function takes them:

```
l:p_arameters := { @ -> (
  ("height", 0.09, 0.04 0.30, "how tall the cup is, in meters") pa:n_umber
  ("sides", 48, 3 512, "how many flat sides go around") pa:w_hole
  ("glaze", "celadon", "celadon" "white" "iron", "the color of the glaze") pa:c_hoice
  ("lid", 0, "with a lid") pa:f_lag
  pa:n_one @
) }

l:m_odel := { (height, sides, glaze, lid) -> ... }
```

| Kind | Declared with | Arrives as | `--set` takes |
| ---- | ------------- | ---------- | ------------- |
| number | `(name, default, low high, help) pa:n_umber` | Float | a number in the range |
| whole | `(name, default, low high, help) pa:w_hole` | Int | a whole number in the range |
| choice | `(name, default, choices, help) pa:c_hoice` | text | one of the choices |
| flag | `(name, default, help) pa:f_lag` | Int, 1 or 0 | 1, 0, true, false, yes, no |

The function takes the values as one tuple (one value when there is
one parameter), typed, so a misspelled or mistyped parameter is a
compile error in the file and not a surprise in a picture. A command
checks that the function's type begins with what is declared, and a
`--set` that names no parameter, or gives a value of the wrong kind
or outside its range, is `error[bad-parameter]` naming the parameter
(exit status 2). `vizforge inspect FILE` lists them, `--json` for a
program.

### How a command runs a file

X_eTaL imports a library by a name fixed where the program is
compiled, so a command cannot import a file it only learns of when it
runs. It writes a short program that imports the file and calls its
function with the parameters written out as a literal tuple, and runs
that with the same `vizforge` as a process of its own (`ho:s_elf`),
the file's directory first on `XETAL_PATH` so the file may import
libraries beside it. The program and what it writes live in a
temporary directory that is removed whatever happens. A file that
does not compile is reported with X_eTaL's own located message. An
error raised while it runs names the file and the part, material or
parameter that is wrong; X_eTaL does not yet show the line of the
file that made the call (ask VX3, `docs/asks/X_eTaL.md`).

## The commands

`cli/Cli.xtl` states the contract as values and pure functions (the
commands, their options, a command line read, the settings resolved);
`cli/Command.xtl` does the work; `cli/Json.xtl` writes JSON;
`cli/NAME.xtl` is one line for each command. The command line is read
in X_eTaL with the `Args` library of X_eTaL-libraries.

```
vizforge check FILE      geometry and scene checks                    step 8
vizforge inspect FILE    kind, parameters, settings; parts and sizes  built; parts: step 8
vizforge export FILE     --out m.xtln; glb, obj, stl, ply, 3mf        xtln built; step 9, 14
vizforge render FILE     one picture: --at 1.5 --out s.png            step 17
vizforge film FILE       every frame and the video: --out f.mp4       step 28
vizforge sheet FILE      several views or times on one picture        step 24
vizforge verify FILE     determinism, backends, flashes, size         step 28
vizforge catalog WORDS   search functions, recipes, examples          step 47
vizforge doctor          host, GPU, FFmpeg, fonts                     built
```

A command that is not built yet reads its command line all the same
(so a wrong option is still exit status 2), then says which step
builds it and ends with status 4.

### Options

| Option | Commands | Meaning |
| ------ | -------- | ------- |
| `--set NAME=VALUE` | all that take a FILE | a parameter the file declares; may be repeated, a later one wins |
| `--at SECONDS` | `check`, `inspect`, `export`, `render`, `sheet` | the time of the scene; 0 when not given |
| `--out PATH` | `export`, `render`, `film`, `sheet` | the file to write; its ending says the format |
| `--json` | all | one JSON object on standard output instead of text |
| `--resume` | `film` | keep the frames already made |
| `--backend`, `--jobs`, `--seed`, `--size`, `--samples` | those that render, and `inspect` | a setting, below |
| `-h`, `--help` | all | what the command takes |

An option and its value are two words or one (`--at 1.5`,
`--at=1.5`); words after `--` are not options. A command takes one
FILE (`catalog`: its words).

### Settings

A setting is taken from the first place that gives it: the command
line, then the environment, then the project file, then the default.
The project file is `vizforge.xtln` in the directory the command is
started in, an `.xtln` file with an entry for each setting it gives
(`jobs := 4`, `backend := "gpu"`). `vizforge inspect FILE` shows each
setting in force and the place it came from. A value that does not
suit its setting is `error[bad-setting]`, naming the setting and the
place (exit status 2).

| Setting | Option | Environment | Default | Values |
| ------- | ------ | ----------- | ------- | ------ |
| `backend` | `--backend` | `VIZFORGE_BACKEND` | `cpu` | `cpu`, `gpu` |
| `jobs` | `--jobs` | `VIZFORGE_JOBS` | 1 | a whole number, 1 or more |
| `seed` | `--seed` | `VIZFORGE_SEED` | 1 | a whole number, 0 or more |
| `size` | `--size` | `VIZFORGE_SIZE` | a film's own size, else 640x360 | WxH in pixels, each 16 or more |
| `samples` | `--samples` | `VIZFORGE_SAMPLES` | 16 | a whole number, 1 or more |

### Output

Results go to standard output, diagnostics to standard error as
`vizforge COMMAND: error[code]: message`. With `--json`, standard
output is exactly one JSON object on one line, whatever happened
after the command line was understood:

```
{"vizforge": 1,
 "command": "inspect",
 "status": "ok",
 "file": "examples/turning-cup.xtl",
 "result": { ... },
 "errors": []}
```

| Member | Value |
| ------ | ----- |
| `vizforge` | the schema version, 1; it changes when a member is removed or changes meaning, not when one is added |
| `command` | the command's name |
| `status` | `ok` (exit 0), `failed` (1), `findings` (3), `unbuilt` (4) |
| `file` | the FILE as given |
| `result` | the command's own object, or `null` when it did not finish |
| `errors` | a list of `{"code", "message"}`, empty when `status` is `ok` |

A command line that is not understood (exit status 2) prints no
JSON: there is no command to answer for. `inspect`'s result:

```
{"kind": "film",
 "parameters": [{"name": "turns", "kind": "number", "default": 1.0, "value": 2.0,
                 "low": 0.0, "high": 10.0, "choices": [], "help": "..."}],
 "film": {"seconds": 4.0, "rate": 30, "size": [1280, 720], "frames": 120},
 "settings": [{"name": "size", "value": "320x200", "from": "the command line"}, ...],
 "unbuilt": ["parts", "sizes", "topology"]}
```

`film` is `null` for a model or a scene; `unbuilt` names what the
command will add, and is dropped when it has. `export`'s result is
`{"out", "format", "at"}`.

### Exit statuses

The table under "The host" holds for every command: 0 done, 1 failed,
2 the command line was not understood, 3 findings, 4 not built yet,
130 interrupted. Status 3 is for a command that judges (`check`,
`verify`): the file ran and the judgment is that something is wrong,
which a script must tell apart from the file not running at all.

## Decisions register

Newest last. A decision is changed by a new entry, never by editing an
old one.

### D1 (step 4, 2026-12-31): O1, how native code is reached

Decided as the plan recommended, after trying it: `vizforge` is a host
built on the crates `xetal-x` is built on (`xetal-command` of X_eTaL;
`xetal-ext-loader`, `xetal-ext-bridge` and `xetal-ext-sdk` of
X_eTaL-extensions), with VizForge's own extension linked into the
binary. Measured here: a clean build of the host with X_eTaL's crates
takes 42 seconds on an Apple M1 Max, and the 37 checks of
`tests/host.xtl`, 1100 program launches among them, take 12 seconds.

Rejected:

- Running `xetal-x` with VizForge's extension as a package beside it.
  It makes the user build and place two binaries and a shared library,
  and `vizforge` could not link an extension whose windows or devices
  need the main thread.
- A host that copies or changes X_eTaL's command line. Nothing needed
  it: `xetal-command` is a library and its store is replaceable.
- Waiting for `[]S_VO` (X_eTaL's own native hook). It has not landed.
  When it does, only `xtl/HostNative.xtl` and the store wrapper change;
  `xtl/Host.xtl` and every program stay as they are.
- A shell string for the program to run. It splits and expands text
  that came from a file name or a parameter.

### D2 (step 4): lints are stated in each crate

`host/Cargo.toml` has no `[workspace.lints]`. With one, cargo 1.100
warns for every X_eTaL crate named by path that it does not inherit
the table (`missing_lints_inheritance`), and those manifests are not
ours to change. Each crate of the workspace states the same two lints
itself (`unsafe_code` denied, `clippy::all` denied). Ask VX2 in
`docs/asks/X_eTaL.md` would let the table come back.

### D3 (step 4): dependencies are optimized in development builds

`[profile.dev.package."*"] opt-level = 3`: X_eTaL's evaluator runs
every VizForge program, so one build serves the tests and
`bin/vizforge`. The crates of the workspace stay unoptimized.

### D4 (step 4): X_eTaL is named through the extensions clone

The extension bridge names X_eTaL's crates by the path
`work/xetal/` inside its own repository. `scripts/siblings.sh` links
that path, in our clone under `work/`, to our clone of X_eTaL, and the
host names X_eTaL's crates through the same path, so cargo sees one
copy of each crate. Both pins must name the same X_eTaL commit, which
`XETAL_COMMIT` here and in X_eTaL-extensions do.

### D5 (step 4): what was run on Linux

The host was built from a fresh clone in a Debian 13 container
(aarch64, Rust 1.100.1) on the Apple M1 Max: no compiler or clippy
warnings, every test of `just test` passed, and `vizforge doctor`
reported `linux aarch64`, FFmpeg missing (status 1) and, once FFmpeg
was installed, its version (status 0). The container has no GPU, so
the Linux GPU rows (`nvidia-smi`, `lspci`) are tested only on stored
output (`tests/checks.xtl`); they are to be looked at on the first
Linux machine with a GPU.

### D6 (before step 5, 2026-12-31): what was run on Linux x86_64

The whole gate (`just tools`, `just xetal`, `just gate`) was run from a
fresh clone in a cloud container: Ubuntu 24.04, x86_64, 4 cores of an
Intel Xeon at 2.3 GHz, 15 GB, no GPU, Rust 1.100.1. Format, no compiler
or clippy warnings, the Rust tests, the types, doc examples, tests and
lints of every X_eTaL file, the 17 goldens (their first run on Linux,
unchanged), sw-checklist (its first run on Linux, 0 failed) and the
markdown check all pass. `vizforge doctor` reports `linux x86_64`,
FFmpeg 6.1.1, 108 font files and no GPU (status 0).

One thing failed first, in the tests and not in the host: "a timeout
ends the program and what it started" asked whether the started
process still had an entry in the process table (`kill -0`, `ps -o
pid=`). Here process 1 is the container's own supervisor, which reaps
an orphan a second or two after it ends, so the killed process was
still listed, in state Z. A process in state Z has ended; when it is
reaped is the init process's business. The tests (`limits.rs`,
`interrupt.rs`, `tests/host.xtl`) now ask `ps` for the state and take
none or Z as ended, on every platform. The host was not changed.

Still not run on Linux: anything with a GPU. The rows of `doctor` for
`nvidia-smi` and `lspci` remain tested on stored output only.

### D7 (step 5, 2026-12-31): how speed is measured

`bench/` holds the programs that measure, `bench/Timing.xtl` the
timing, `scripts/speed.sh` (`just speed`) runs them and prints the
tables of `docs/speed.md`. The clock is X_eTaL's `[]TS` (local time to
the millisecond), read around each run of a kernel, so nothing was
added to the host for it; a kernel is sized to take tens of
milliseconds. A monotonic clock in the host would be finer and is not
needed yet. The programs are type-checked and linted by `just test`
and run only by `just speed`: timings are not tests.

### D8 (step 5): a PNG is written in X_eTaL, stored

`xtl/Png.xtl` writes 8 bits a channel without compression, one stored
block and one chunk a row, so that both checksums are whole-array
expressions (CRC-32 by its linearity: one lookup a byte in a table of
places, one exclusive-or reduce a row). Measured: 16 s for a 1080p
RGBA picture in the evaluator, against 9 s for the image extension
across the text bridge (`docs/speed.md`). It is the tested reference
for stills and needs no extension. Compression, 16 bits a channel and
a native codec are step 20's to decide, with ask VE2 (bytes across the
bridge); films pass raw frames to FFmpeg and never write PNGs.

### D9 (step 5): step 5 is worked in two halves

The evaluator half was measured on a cloud host without a GPU and is
marked provisional in `docs/speed.md`; the GPU half (a hierarchy
walked through X_eTaL-gpu, the Linux GPU rows of `doctor`) waits for a
machine with a GPU. O2 and O3 are not decided by the first half. The
step stays in progress in the saga until both are done.

### D10 (step 50, 2026-12-31): the landed asks taken up in the host

With X_eTaL at `e1570044` and X_eTaL-extensions at `1796fb9c`:

- VX1: `vizforge` no longer runs itself again to set `XETAL_PATH`; it
  calls `xetal_command::set_library_path` with its directories. What
  landed is a setting of the process, not a field of `Host`, which
  serves as well: it is set once, before anything runs.
- VX2: `host/Cargo.toml` has its `[workspace.lints]` table again and
  each crate says `[lints] workspace = true`. This replaces D2.
- VE6: the bridge's store passes files of bytes on, so the host's
  wrapper (`store.rs`) is gone; its test stays.
- VE4: the native functions give their failures a code
  (`OwnedError::coded`) and `xtl/HostNative.xtl` binds them with
  `ffi:c_oded<`; the two private functions of `xtl/Host.xtl` that read
  the code out of the message are gone. A message now starts with the
  native function's name.
- VE1: the process engine and the functions that run programs, read
  the environment and make temporary directories are no longer kept
  here: `vizforge` links the Process extension of X_eTaL-extensions
  (the same code, taken there from here) beside its own `host`
  extension, which keeps what Process leaves out: the platform, this
  process's use of the system, and writing or replacing a file in one
  step. `xtl/Host.xtl` keeps its face and binds Process's native
  functions. The crates `vizforge-proc` and `vizforge-host-proc` are
  removed; their tests live with the Process extension, and
  `tests/host.xtl` and the host's own tests run here as before.
- VE2: bytes cross the bridge, so a program hands bytes to another
  program and takes bytes back with the Process library; a check in
  `tests/host.xtl` holds that. `Host.xtl` gains no bytes functions
  until a step needs them (step 20 decides the pictures' path).
- VE3: nothing changes here. Pictures are still written by
  `xtl/Png.xtl` (D8); whether the image extension, which now keeps
  alpha and writes 16 bits, takes over is step 20's and 21's decision,
  with the timings of `docs/speed.md`.
- VE5 and VE7 (step 51): X_eTaL-extensions pins the X_eTaL this
  repository pins, and `scripts/siblings.sh` has its
  `scripts/link-xetal.sh` make and check the link of D4. The two pins
  move together from now on.

### D11 (step 5, 2026-12-31): the GPU half, on real hardware

Run on the Arch Linux machine (Linux x86_64, 12 cores, an NVIDIA RTX
5060 Ti with 16 GB; OpenCL 3.0, driver 620.70.06, fp64). `just tools`,
`just xetal` and the whole gate pass from a fresh clone. `vizforge
doctor` exits 0 and prints, beside platform, FFmpeg n9.0.2 and 99 font
files:

    gpu       ok       NVIDIA GeForce RTX 5060 Ti, 16311 MiB

That is the `nvidia-smi` row of the Linux GPU checks running on real
output for the first time (D5, D6 tested it on stored output only).
The evaluator's tables of `docs/speed.md` were measured again on this
machine, quiet, and replaced; the GPU tables are new there. X_eTaL-gpu
builds at its pin `362f0b6` with its own scripts against its own
X_eTaL (`d1360677`), and `xetal-gpu devices` finds `opencl:0`.

### D12 (step 5): O2 -- which kernels leave the interpreter

Decided as the evaluator half proposed, now with the GPU half's
figures (`docs/speed.md`, "Which kernels must leave the interpreter"):
only tracing (ray generation, intersection, traversal, shading) must
leave the evaluator, to the GPU as the same X_eTaL source, translated
by X_eTaL-gpu -- never rewritten in Rust. Building the hierarchy,
layers and blends at 1080p, conversion to bytes, and the PNG writer
all stay in the evaluator: each is seconds a frame or less, beside
minutes for tracing. Nothing a call a pixel; running Float sums are
written another way (X_eTaL's D15). A second candidate for the GPU,
not a commitment: wide blurs and deep layer stacks, with the tracer,
when step 18 lands.

### D13 (step 5): O3 -- the GPU route is X_eTaL-gpu's translation

Step 5's trial settles the central question in the affirmative: a
bounding volume hierarchy stored in arrays, built by the evaluator,
is walked per ray by a bounded X_eTaL loop (`bench/bvh.xtl`) that
X_eTaL-gpu lowers to code whose size does not grow with the scene --
65 to 77 KB of OpenCL C from 1e2 to 1e5 triangles, where the old path
was 258,581 IR lines for 322 triangles -- and the device's answers
are the evaluator's (f64 bit-equal to 15 digits). No subset widening
was needed: the walk is arithmetic, comparisons, gathers (`s_elect`),
axis reductions and one retained `p_ower`, and the one `g_rade` falls
back to the evaluator by design.

So O3 stands as planned: the same X_eTaL source, translated; no
hand-written kernels. What is missing is execution, not translation:
the current retained loop runs on one work-item (serial, and NVIDIA's
OpenCL build fails past about 50 rays), filed as ask VG4 with the
measurements (`docs/asks/X_eTaL-gpu.md`). Until VG4 lands, traced
pictures stay on the CPU reference at the sizes D9's budgets allow,
phases 2 to 4 proceed (modeling, stills at reference sizes, motion in
the evaluator), and step 18 (`gpu-backend`) begins by re-running
`just bvh-gpu` against the pin that answers VG4. If VG4 is refused or
stalls, the fallback to discuss with the user at step 18 is wavefront
execution: one whole-array kernel per walk round driven by the
evaluator, which the unrolled path already approximates at 2 launches
a round.

### D14 (step 6, 2027-01-01): the scene value is `Stage`, on top of `Scene`

The shared value is a tuple of named sections made and read only
through `xtl/Stage.xtl`. X_eTaL-libraries has a `Scene` already
(validators of flat arrays for RayTrace and Glass), so the library
here has another name and is built on it: its material, light, camera
and lens rows are Scene's, checked by Scene's own functions, and
`st:t_riangles` lowers a scene to Scene's arrays. Nothing of Scene is
copied or changed.

### D15 (step 6): conventions

Right-handed, y up, meters, radians, seconds, linear color; points
N by 3, triangles M by 3 one-based and counterclockwise from outside;
transforms 4 by 4 on column vectors, affine and invertible. This is
the layout of Scene, RayTrace, Glass and Vector3; Geometry3D and
Kinematics keep 3 by N, and `v:r_ows` and `v:c_olumns` convert at a
call to them. The plan's open point ("step 6 picks one") is settled
for rows.

### D16 (step 6): names, not numbers, tie the tables together

A part names its material and an instance its part. A program may
then write its scene in any order and a message can name what is
wrong; numbers are made when the scene is lowered
(`st:m_aterialIds`, `st:p_laced`). Attribute tables are always
present, zeros with a flag for a part that has none, so every part
shares one pool and one shape. Every part gets an instance of its own
name, so a model with no thought of instances still draws.

### D17 (step 6): programs do not see the tuple's shape

A scene is taken apart only inside Stage, and carries a version.
Adding curves, volumes, layers or rigs adds sections and functions
and raises the version; a program written against the functions
still compiles, and a file of another version is refused by name
until a reader for it is written.

### D18 (step 6): a file is a library, and its exports say what it is

`l:m_odel` makes a model, `l:s_cene` a scene, `l:s_cene` with
`l:f_ilm` a film, as the plan proposed, with the parameters as the
left argument and the time as the right. Three samples were written
first (`examples/`) and read as intended; what they showed: a scene
needs to place a whole model (so `st:p_lace` was added), and a model
with parameters is called by another file with a plain tuple, which
reads well enough that no second form was added.

### D19 (step 6): parameters are declared as data and arrive typed

`l:p_arameters` gives a table (`xtl/Params.xtl`): name, kind,
default, range or choices, help. The function takes the values as a
typed tuple in that order. The alternative, a table of texts looked
up by name inside the function, was rejected: it would move every
misspelling from compile time to run time. The cost is that the
order is written twice (declaration and pattern); a command checks
the two agree by the function's type.

### D20 (step 6): a command runs a file as a child process

There is no dynamic import in X_eTaL, and none is asked for: a
command writes a small program that imports the file by name and
runs it with `ho:s_elf`. That is also the unit the frame runner will
start many of (step 28). Known limit, recorded here: a library reads
a relative data file beside the program that was run, not beside
itself, so a user's file should build paths from a parameter or the
environment until that is needed and asked for.

### D21 (step 6): the command contract

Eight commands on one contract (`cli/Cli.xtl`): options read with the
Args library, settings from the command line, the environment
(`VIZFORGE_*`), the project file (`vizforge.xtln`) and the defaults
in that order, `--json` as one object with schema version 1, and exit
statuses 0, 1, 2, 3 (findings), 4 (not built yet), 130. `inspect`
(kind, parameters, settings) and `export` to `.xtln` are built, since
they are what shows a file's contract working; the rest say which
step builds them. Rust gained only the dispatch of a name to
`cli/NAME.xtl` and the host function `own` behind `ho:s_elf`.

### D22 (step 6): the text form is `.xtln`, exact

A scene is one `.xtln` entry, `scene`, written by `[]X_PUT` and read
by `[]X_GET` against an example of the same version; Floats are
written so that they read back to the bit (tested with 1/3, 1e-300,
-0.0, 1e22 and 0.30000000000000004). No format of VizForge's own was
made: `.xtln` is already what X_eTaL's tools read, diff and turn into
JSON.
