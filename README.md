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
- Three libraries: `xtl/Host.xtl` (running other programs, environment
  variables, temporary directories, replacing a file in one step),
  `xtl/Approx.xtl` (comparing arrays of numbers within a tolerance) and
  `xtl/Png.xtl` (a picture of 8 bits a channel written as a PNG file,
  stored without compression).
- The build and the checks below.

There is no modeling or rendering yet.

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
| n | the status a program gave to `[]E_XIT` |
| 130 | interrupted; the programs it started were ended first |

`vizforge` finds its libraries and commands in the directory
`VIZFORGE_HOME` names, or else in the repository it was built in.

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
| `cli/` | the commands, in X_eTaL (`doctor.xtl`), and their libraries |
| `host/` | the Rust workspace that runs them: the `vizforge` binary and the `host` extension |
| `examples/` | example programs |
| `tests/` | X_eTaL tests: programs that print `ok` lines or fail |
| `reg/` | goldens of what the commands print (`reg-rs`, through `scripts/reg.sh`) |
| `scripts/` | what the `justfile` recipes call |
| `docs/` | the plan, the parity list, the design, the asks of sibling repositories |

## License

MIT; see [LICENSE](LICENSE) and [COPYRIGHT](COPYRIGHT).
