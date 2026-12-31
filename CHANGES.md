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

- 14:56 `chore` Step 1 (parity-inventory) recorded as complete in the saga.
- 14:55 `plan` Step 1: `docs/parity.md`, 226 capability rows read from Bloodshot at the commit now in `BLOODSHOT_COMMIT` (its documents and command help, not its source) and from Bob and Sculta, each with a status and a step. Licenses rechecked from the LICENSE files (Bloodshot MIT, Bob MIT, Sculta GPL-3.0-or-later). Nineteen rows had no step and the user decided them: caustics become the new step 23 (`agentrail insert`, so steps 23 to 48 are now 24 to 49, with the prompts and `docs/plan.md` that name them corrected), movie trim and join go into step 29, live Blender plates are declined, and 16 rows are set aside with their reasons in the new `docs/future.md`.
- 14:39 `plan` The repository's conventions from X_eTaL (CLAUDE.md with AGENTS.md a symlink to it, COPYRIGHT, LICENSE, this file, .gitignore), `docs/plan.md` written from `docs/research.pdf` and a reading of the engines and libraries it builds on or compares with, and the agentrail saga `vizforge-parity` with its 48 steps.
