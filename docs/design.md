# Design

How VizForge is put together, and the register of decisions. The plan
(`docs/plan.md`) says what is built and in which order; this document
says how what exists works and why it is so. Step 6 adds the scene
model and the conventions.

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
| `vizforge xetal ...` | any X_eTaL subcommand (`type`, `lint`, `doc --test`, `eval`), in this host |

A command is an X_eTaL program in `cli/`; its pure parts are a library
beside it (`cli/Checks.xtl` for `doctor`), tested without running any
tool.

X_eTaL finds libraries in the directories of `XETAL_PATH`, the
user's own, and then in those its host gives it. `vizforge` gives its
own before it runs X_eTaL (`xetal_command::set_library_path`): `xtl/`,
`cli/`, the binding macro of X_eTaL-extensions and the `Strings`
library of X_eTaL-libraries. The environment is left as it was found,
so a program that `vizforge` starts sees the user's `XETAL_PATH` or
none. Its home, the directory that holds `xtl/` and `cli/`, is
`VIZFORGE_HOME`, or else the repository it was built in. Messages show
the home relative to the current directory when it is inside it.

### Exit status

| Status | Meaning |
| ------ | ------- |
| 0 | done |
| 1 | the program or the command failed and said why; `doctor`: something needed is missing |
| 2 | the command line was not understood |
| n | the status a program gave to `[]E_XIT` |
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
