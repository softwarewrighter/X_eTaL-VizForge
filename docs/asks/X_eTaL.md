# Asks of X_eTaL

Checked against X_eTaL's `docs/asks.md` at `23c71ea3` (2026-12-28).
Most of what VizForge found missing is asked already or better met by
an extension; three asks are its own.

| Id | State | Ask |
| -- | ----- | --- |
| VX1 | landed at X_eTaL `e1570044`; taken up | The library path as a value a host gives, not only `XETAL_PATH` |
| VX2 | landed at X_eTaL `e1570044`; taken up | An empty `[lints]` table in each crate's manifest |
| VX3 | new (step 6, at `e1570044`) | An error raised below a library shows the library lines between the signal and the program |

## VX1: the library path as a value a host gives

Found in step 4 at `23c71ea3`. `xetal-command` finds libraries only
through the `XETAL_PATH` environment variable. A host that brings its
own libraries (`vizforge`: `xtl/`, `cli/`, the binding macro) must
therefore set the variable before X_eTaL runs, and since a process may
not change its environment once threads exist (edition 2024),
`vizforge` runs itself again with the path set, as `xetal-x` does. Ask:
a field of `xetal_command::Host` (or of the parsed command line) that
lists directories searched after `XETAL_PATH`.

Meanwhile: the second run costs a few milliseconds and is invisible to
the user; `host/crates/vizforge/src/xetal.rs` holds it.

Landed at X_eTaL `e1570044` (its D268), as
`xetal_command::set_library_path(dirs)`, called once before
`xetal_command::run`: a setting of the process, not the field of
`Host` that was asked, because libraries are found in crates below the
command line. It serves VizForge as well; nothing more is asked.
`vizforge` calls it and no longer runs itself again
(`docs/design.md`, D10).

## VX2: an empty `[lints]` table in each crate's manifest

Found in step 4 with cargo 1.100.1. A workspace that has a
`[workspace.lints]` table and names an X_eTaL crate by path gets one
warning for each such crate: "missing `[lints]` to inherit
`[workspace.lints]`" (`cargo::missing_lints_inheritance`). Seven
warnings for `vizforge`, and its rule is a build with none. Cargo's own
remedy is an empty `[lints]` table in the dependency's manifest, which
says that not inheriting is meant. Ask: that table in X_eTaL's crates,
or at least in those a host names (`xetal-command`, `xetal-base`,
`xetal-store`, `xetal-grid`, `xetal-line`, `xetal-tty`,
`xetal-system`).

Meanwhile: `host/Cargo.toml` has no `[workspace.lints]` and each crate
states its lints (`docs/design.md`, D2).

Landed at X_eTaL `e1570044` as asked. `host/Cargo.toml` has its
`[workspace.lints]` table again and no warning (`docs/design.md`,
D10).

## VX3: the library lines between a signal and the program

Found in step 6 at `e1570044`. Kind: diagnostics. Needed by every
model, scene and film: a user's file is a library (it exports
`l:m_odel` or `l:s_cene`), run by a short program a command writes.
When a library function the file calls refuses its argument, the
report shows two places: where the error was signaled (inside
`xtl/Stage.xtl`) and the line of the program that was run (the
command's generated program). The line of the user's own file that
made the bad call, the one place the user can act on, is not shown.

Minimal repro, three files in one directory:

```
# Inner.xtl
l:c_heck := { x -> x < 0 ? "bad" []S_IGNAL "negative"; x }

# Middle.xtl
"in:" u_se< "Inner"
l:m_ake := { x ->
  a := in:c_heck x
  b := in:c_heck x - 5
  a + b
}

# top.xtl
"mi:" u_se< "Middle"
mi:m_ake 3
```

`xetal run top.xtl` reports `Inner.xtl:1:28` and `top.xtl:2:1`
("called from the program here"), and nothing of `Middle.xtl:4`.
Ask: the frames between, innermost first (at least the innermost
frame outside the file that signaled), as `:::` notes like the
program's.

Meanwhile: every message of Stage and Params names the thing that is
wrong (``part `leaf`: triangle 1 names vertex 1 2 4, and the part has
3 points``), so the user searches the file for the name; the commands
name the file (`docs/design.md`, "How a command runs a file").

## Depends on (asked by others; not asked again)

| Theirs | What | State there | Why VizForge cares |
| ------ | ---- | ----------- | ------------------ |
| E1, GPU8 | X_eTaL code calling a native function, with arrays passed in binary | planned, Saga 23, not started | Every call to an extension crosses as text today. Writing a 270 by 480 color picture through the image extension took 160 ms and reading it 144 ms; a 1080p frame is 16 times that. Until it lands, pixels leave X_eTaL as bytes (`[]B_PUT`) or through a host that holds the evaluator's values |
| D3, GPU5 | Binding host arrays into a run and reading results back without text | planned, Saga 23 | The same, for `vizforge` as a host |
| E4 | A monotonic clock | partly landed (`[]TS`, `[]D_L`); no monotonic clock, not planned | Timing renders for `docs/speed.md`. Step 5 times with `[]TS` (a millisecond, local time: `bench/Timing.xtl`), which is enough for kernels of tens of milliseconds |
| D15 | A scan with a built-in operand is linear in the axis length | partly landed: Ints are linear, a Float `+` or `*` scan is still quadratic; a vector kernel for it is in Saga 22 | Measured in step 5 (`docs/speed.md`): `'+ s_\` of 8000 Floats takes 10 s on a cloud Xeon, of 8000 Ints 4 ms. Prefix sums for a blur of any width, cumulative distributions for sampling lights and environments, and arc length along a curve are Float scans over long axes. Until it lands they are built from `n_wise` windows, a scan of Ints, or blocks |
| GPU11 | A promised crate API from source to Core | new, not planned | A host built on X_eTaL's crates breaks when they change |
| E14 | A notice when the evaluator's public Rust types change | open again in X_eTaL-extensions' ledger | The same |

## Considered and not asked

- **Environment variables and running a process.** Neither is in
  `docs/reference.md`. An extension is the smaller change than a quad,
  so this is asked of X_eTaL-extensions (VE1) and built in VizForge's
  own host first (step 4).
- **Records.** Scenes are tuples and parallel arrays for now; X_eTaL
  plans records in its Saga 29. Step 6 built the scene as a tuple of
  named sections behind functions (`docs/design.md`, D17); it hurt in
  one place, patterns that must name every field to reach one
  (`((_, names), _, _, _)`), which stays inside `xtl/Stage.xtl`.
  Nothing is asked.
- **Importing a file by a name known only when the program runs.**
  A command runs a user's file by writing a program that imports it
  (`docs/design.md`, D20). A dynamic import would be a language
  change for what a child process does well, and the child is the
  unit the frame runner needs anyway.
