# X_eTaL-VizForge

A headless, code-first visual computing engine written mainly in
[X_eTaL](https://github.com/softwarewrighter/X_eTaL), the eXperimental
Extensible Typed Array Language: models, pictures and films made from
program text, as a command (`vizforge`) and as X_eTaL libraries. The
algorithms are X_eTaL; Rust supplies only what X_eTaL cannot do
(processes, files, codecs, fonts, GPU devices).

## What works today

- `vizforge run FILE` runs an X_eTaL program with the VizForge
  libraries and the host services.
- `vizforge doctor` reports the platform, FFmpeg, fonts and GPU
  devices of this machine.
- `vizforge xetal ...` is X_eTaL's own command line in the same host
  (`type`, `lint`, `doc --test`, `eval`).
- A model, a scene or a film is an X_eTaL file ("A model file",
  below). `vizforge inspect FILE` says what a file is, with its
  parameters and the settings in force; `vizforge export FILE --out
  NAME.xtln` writes the scene it gives. `check`, `render`, `film`,
  `sheet`, `verify` and `catalog` read their command line and say
  they are not built yet.
- `xtl/Stage.xtl`, the scene every part of VizForge shares (geometry,
  parts, instances, materials, lights, camera, environment), and
  `xtl/Params.xtl`, the parameters a file declares.
- Three more libraries: `xtl/Host.xtl` (running other programs, environment
  variables, temporary directories, replacing a file in one step),
  `xtl/Approx.xtl` (comparing arrays of numbers within a tolerance) and
  `xtl/Png.xtl` (a picture of 8 bits a channel written as a PNG file,
  stored without compression).
- The build and the checks below.

There are no modeling functions and no rendering yet: a model's
points and triangles are written as arrays.

## Build

Needed: git, bash, [Rust](https://rustup.rs/) (the version in
`rust-toolchain.toml`, which rustup installs by itself),
[`just`](https://github.com/casey/just), and for the gate
[`reg-rs`](https://github.com/softwarewrighter/reg-rs), `sw-checklist`
and `sw-markdown-checker`. `just tools` says which are missing. macOS
and Linux.

```sh
git clone https://github.com/softwarewrighter/X_eTaL-VizForge
cd X_eTaL-VizForge
just xetal      # X_eTaL at the commit in XETAL_COMMIT: work/xetal, bin/xetal (some minutes the first time)
just build      # the host: bin/vizforge (fetches the pinned sources it is built on)
just test       # Rust tests, X_eTaL types, doc examples, tests and lints
just gate       # everything: format, warnings, tests, goldens, checklist, markdown
just speed      # the measurements of docs/speed.md, on this machine (a quarter of an hour)
just bvh-gpu    # the hierarchy walk of docs/speed.md on a GPU (needs X_eTaL-gpu built in work/gpu)
```

`just` alone lists every recipe. X_eTaL and the sibling repositories
are not copied into this one: each is cloned into `work/` at the commit
a tracked file names (`XETAL_COMMIT`, `LIBRARIES_COMMIT`,
`EXTENSIONS_COMMIT`, `GPU_COMMIT`). `vizforge` is built on X_eTaL's own
crates at that commit, so it is that X_eTaL, and no recipe uses an
`xetal` found on `PATH`.

## The command

On an Apple M1 Max, for example:

```
$ bin/vizforge doctor
vizforge doctor
  platform  ok       macos aarch64
  ffmpeg    ok       8.1.2 (/opt/homebrew/bin/ffmpeg)
  ffprobe   ok       8.1.2 (/opt/homebrew/bin/ffprobe)
  fonts     ok       372 font files
  gpu       ok       Apple M1 Max (Metal 4)
```

A thing that is not there has `missing` and what needs it; a machine
without a GPU has one `gpu none` row, which is not a failure.
`vizforge --help` lists the commands and `vizforge --version` the
build.

| Exit status | Meaning |
| ----------- | ------- |
| 0 | done |
| 1 | the program or the command failed and said why; `doctor`: FFmpeg or fonts are missing |
| 2 | the command line was not understood; the message says what |
| 3 | `check`, `verify`: the file ran, and something is wrong with what it made |
| 4 | the command is not built yet |
| n | `run`: the status a program gave to `[]E_XIT` |
| 130 | interrupted; the programs it started were ended first |

`vizforge` finds its libraries and commands in the directory
`VIZFORGE_HOME` names, or else in the repository it was built in.

## A model file

A model is an X_eTaL file that exports `l:m_odel`; a scene exports
`l:s_cene`, which also takes the time in seconds; a film exports
`l:f_ilm` as well, its length, frames a second and size.
`examples/cup.xtl` (a model), `examples/two-cups.xtl` (a scene) and
`examples/turning-cup.xtl` (a film) are the samples. The smallest
model:

```
"st:" u_se< "Stage"

l:m_odel := { @ -> (
  ("leaf", (3 3 r_eshape 0 0 0 1 0 0 0 1 0, 1 3 r_eshape 1 2 3), "green") st:p_art
  ("green", 0.1 0.8 0.2, 0.1) st:o_paque
  st:n_ew @
) }
```

A scene is written from the bottom up: `st:n_ew @` is the empty
scene, and each line above adds to it. Units are meters, y is up,
colors are linear RGB, points are rows and triangles are one-based
rows of three point numbers. A file declares what may be changed from
the command line with `l:p_arameters`:

```
$ bin/vizforge inspect examples/cup.xtl --set sides=6 --set glaze=iron
examples/cup.xtl: a model
parameters:
  height      number  0.09        how tall the cup is, in meters
  radius      number  0.04        the radius of its rim, in meters
  sides       whole   6           how many flat sides go around
  glaze       choice  iron        the color of the glaze
settings:
  backend     cpu         the default
  ...
$ bin/vizforge export examples/cup.xtl --set sides=6 --out cup.xtln
wrote cup.xtln
```

`--json` gives the same as one JSON object, and `vizforge COMMAND
--help` lists a command's options. A setting (`backend`, `jobs`,
`seed`, `size`, `samples`) comes from the command line, else the
environment (`VIZFORGE_JOBS`, ...), else `vizforge.xtln` in the
current directory, else its default. `docs/design.md` has the whole
of it: the scene, the file, the options, the JSON and the exit
statuses.

## Libraries

Libraries are in `xtl/`, and a program imports one with an alias of its
choice. `examples/run-a-program.xtl` runs `sort` on three lines:

```
"ho:" u_se< "Host"

lines := "pear" c_at ([]U_CHAR 10) c_at "apple" c_at ([]U_CHAR 10) c_at "fig" c_at []U_CHAR 10
(why, status, out, err, seconds) := ho:r_un lines ho:i_nput ho:c_ommand ("sort", 0 t_ake e_nclose "")
"sort ended by " c_at why c_at " with status " c_at f_ormat status
out
```

```sh
bin/vizforge run examples/run-a-program.xtl
just run examples/tolerance.xtl
```

A program to run is an executable and a list of argument texts, handed
over as they are: there is no shell, so nothing is split or expanded.
Setters add a working directory, environment changes, standard input,
a timeout and a bound on the output, and several programs can run at
once. A program that cannot be started is a located error
(`error[no-program]`); one that ran and failed is a result. The
header of `xtl/Host.xtl` is the reference, and `docs/design.md` says
how it works. The Process library of X_eTaL-extensions, which runs the
programs underneath, can be imported too (`"pr:" u_se< "Process"`): it
also passes bytes to a program and takes bytes back.

Every `## >>` example in a library is run by `just test`, and each
example program by a golden in `reg/`.

## Layout

| Directory | What it holds |
| --------- | ------------- |
| `xtl/` | the X_eTaL libraries |
| `cli/` | the commands, in X_eTaL (`doctor.xtl`, `inspect.xtl`, ...), and their libraries |
| `host/` | the Rust workspace that runs them: the `vizforge` binary and the `host` extension |
| `examples/` | example programs, and sample model, scene and film files |
| `tests/` | X_eTaL tests: programs that print `ok` lines or fail |
| `reg/` | goldens of what the commands print (`reg-rs`, through `scripts/reg.sh`) |
| `scripts/` | what the `justfile` recipes call |
| `docs/` | the plan, the parity list, the design, the asks of sibling repositories |

## License

MIT; see [LICENSE](LICENSE) and [COPYRIGHT](COPYRIGHT).
