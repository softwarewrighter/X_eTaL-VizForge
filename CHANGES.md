# Changes

Every commit, newest first, grouped by day. Times are Pacific
(UTC-08:00 in winter), as committed.

Categories: `feat` new capability, `fix` a bug or wrong behavior,
`refactor` structure without behavior change, `test` tests only,
`build` build and tooling, `demo` example models and films, `docs`
documentation, `design` a decision recorded, `plan` saga planning
and reordering, `release` milestone release, `chore` agentrail
bookkeeping (step complete, saga archive).

## 2026-12-31

- 15:14 `plan` Parallel lanes, agreed with the user: `docs/plan.md`, "Working in parallel", names five lanes (`models`, `trace`, `motion`, `draw`, `sim`) for sub-agents in git worktrees once step 7 closes, what stays on `main`, and the rules for a lane and its merge; "Moving to another machine" says what a move needs, since the user may move the work to a larger system. Steps 5 and 7 point to it. Made between steps 3 and 4.
- 15:13 `chore` Step 3 (scaffold) recorded as complete in the saga.
- 15:12 `build` Step 3 (scaffold): the repository builds, tests and runs an empty `vizforge`. Pins (`XETAL_COMMIT`, `LIBRARIES_COMMIT`, `EXTENSIONS_COMMIT`, `GPU_COMMIT`, the set step 2 proposed) with `scripts/xetal.sh` and `scripts/siblings.sh` cloning into `work/`; `rust-toolchain.toml` at X_eTaL's 1.100.1; `host/`, a Rust workspace whose `vizforge` prints help and the version block and answers anything else with a located usage error and exit status 2; `xtl/Approx.xtl` (numbers compared within a tolerance) with doc examples, `tests/approx.xtl` and `examples/tolerance.xtl`; nine goldens in `reg/`; a `justfile` whose recipes call `scripts/`, and `just gate`, which names a missing tool and was seen to fail on a broken X_eTaL test, doc example, golden and compiler warning. README says how to build and what works.
- 15:07 `chore` Step 2 (ecosystem-audit) recorded as complete in the saga.
- 15:06 `plan` Step 2 (ecosystem-audit): `docs/ecosystem.md`, each sibling tried with a small program (libraries, the extension host and its image, clock, digest and linalg extensions, the GPU translation on OpenCL and Metal, the shader compiler, the wgpu renderer, Kinematics), with a verdict and the commit; the pins differ, and one set is proposed for step 3 (X_eTaL `23c71ea3`, against which X_eTaL-gpu was built and run in a scratch clone). `docs/xetal-notes.md` for contributors; `docs/asks/` started with eight asks, checked against X_eTaL's ledger. `docs/plan.md`, "What exists already", corrected: calls to extensions cross as text, the evaluator traces about 350 glass paths a second, Glass does not run on Apple GPUs. At the user's request step 46 (render-farm) now balances work by measured speed and free video memory and shares GPUs with other jobs; row V4 and the plan say so.
- 14:56 `chore` Step 1 (parity-inventory) recorded as complete in the saga.
- 14:55 `plan` Step 1: `docs/parity.md`, 226 capability rows read from Bloodshot at the commit now in `BLOODSHOT_COMMIT` (its documents and command help, not its source) and from Bob and Sculta, each with a status and a step. Licenses rechecked from the LICENSE files (Bloodshot MIT, Bob MIT, Sculta GPL-3.0-or-later). Nineteen rows had no step and the user decided them: caustics become the new step 23 (`agentrail insert`, so steps 23 to 48 are now 24 to 49, with the prompts and `docs/plan.md` that name them corrected), movie trim and join go into step 29, live Blender plates are declined, and 16 rows are set aside with their reasons in the new `docs/future.md`.
- 14:39 `plan` The repository's conventions from X_eTaL (CLAUDE.md with AGENTS.md a symlink to it, COPYRIGHT, LICENSE, this file, .gitignore), `docs/plan.md` written from `docs/research.pdf` and a reading of the engines and libraries it builds on or compares with, and the agentrail saga `vizforge-parity` with its 48 steps.
