# X_eTaL-VizForge

A headless, code-first visual computing engine written mainly in
[X_eTaL](https://github.com/softwarewrighter/X_eTaL), the eXperimental
Extensible Typed Array Language: models, pictures and films made from
program text, as a command (`vizforge`) and as X_eTaL libraries. The
algorithms are X_eTaL; Rust supplies only what X_eTaL cannot do
(processes, files, codecs, fonts, GPU devices).

## What works today

- `vizforge --help` and `vizforge --version`. There are no commands
  yet.
- One library, `xtl/Approx.xtl`: comparing arrays of numbers within a
  tolerance.
- The build and the checks below.

## Build

Needed: git, bash, [Rust](https://rustup.rs/) (the version in
`rust-toolchain.toml`, which rustup installs by itself),
[`just`](https://github.com/casey/just), and for the gate
[`reg-rs`](https://github.com/softwarewrighter/reg-rs), `sw-checklist`
and `sw-markdown-checker`. `just tools` says which are missing.

```sh
git clone https://github.com/softwarewrighter/X_eTaL-VizForge
cd X_eTaL-VizForge
just xetal      # X_eTaL at the commit in XETAL_COMMIT: work/xetal, bin/xetal (some minutes the first time)
just build      # the host: bin/vizforge
just test       # Rust tests, X_eTaL types, doc examples, tests and lints
just gate       # everything: format, warnings, tests, goldens, checklist, markdown
```

`just` alone lists every recipe. X_eTaL and the sibling repositories
are not copied into this one: each is cloned into `work/` at the commit
a tracked file names (`XETAL_COMMIT`, `LIBRARIES_COMMIT`,
`EXTENSIONS_COMMIT`, `GPU_COMMIT`), and every recipe uses `bin/xetal`,
never an `xetal` found on `PATH`. `just siblings` gets the other three.

## The command

```
$ bin/vizforge --version
vizforge 0.1.0
Copyright (c) 2026 Michael A Wright
License: MIT
Repository: https://github.com/softwarewrighter/X_eTaL-VizForge

Build Information:
  Host: ...
  Commit: ...
  Timestamp: ...
```

| Exit status | Meaning |
| ----------- | ------- |
| 0 | done |
| 2 | the command line was not understood; the message names the word |

## A library

Libraries are in `xtl/`, and a program imports one with an alias of its
choice. `just run FILE` runs a program with `xtl/` on its path:

```
"ap:" u_se< "Approx"
ap:e_rror (1.0 2.0 3.0, 1.0 2.5 2.9)        # 0.5
0.001 ap:w_ithin (1.0 2.0, 1.0004 2.0)      # 1
```

```sh
just run examples/tolerance.xtl
```

Every `## >>` example in a library is run by `just test`, and
`examples/tolerance.xtl` by a golden in `reg/`.

## Layout

| Directory | What it holds |
| --------- | ------------- |
| `xtl/` | the X_eTaL libraries, importable without the command |
| `cli/` | the commands, in X_eTaL |
| `host/` | the Rust workspace that runs them: the `vizforge` binary |
| `examples/` | example programs |
| `tests/` | X_eTaL tests: programs that print `ok` lines or fail |
| `reg/` | goldens of what the commands print (`reg-rs`, through `scripts/reg.sh`) |
| `scripts/` | what the `justfile` recipes call |
| `docs/` | the plan, the parity list, the design notes |

## License

MIT; see [LICENSE](LICENSE) and [COPYRIGHT](COPYRIGHT).
