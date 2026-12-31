# Asks of X_eTaL

Checked against X_eTaL's `docs/asks.md` at `23c71ea3` (2026-12-28).
VizForge files nothing new here yet: what it found missing is either
asked already or better met by an extension.

## Depends on (asked by others; not asked again)

| Theirs | What | State there | Why VizForge cares |
| ------ | ---- | ----------- | ------------------ |
| E1, GPU8 | X_eTaL code calling a native function, with arrays passed in binary | planned, Saga 23, not started | Every call to an extension crosses as text today. Writing a 270 by 480 color picture through the image extension took 160 ms and reading it 144 ms; a 1080p frame is 16 times that. Until it lands, pixels leave X_eTaL as bytes (`[]B_PUT`) or through a host that holds the evaluator's values |
| D3, GPU5 | Binding host arrays into a run and reading results back without text | planned, Saga 23 | The same, for `vizforge` as a host |
| E4 | A monotonic clock | partly landed (`[]TS`, `[]D_L`); no monotonic clock, not planned | Timing renders for `docs/speed.md`; the clock extension supplies it |
| GPU11 | A promised crate API from source to Core | new, not planned | A host built on X_eTaL's crates breaks when they change |
| E14 | A notice when the evaluator's public Rust types change | open again in X_eTaL-extensions' ledger | The same |

## Considered and not asked

- **Environment variables and running a process.** Neither is in
  `docs/reference.md`. An extension is the smaller change than a quad,
  so this is asked of X_eTaL-extensions (VE1) and built in VizForge's
  own host first (step 4).
- **Records.** Scenes are tuples and parallel arrays for now; X_eTaL
  plans records in its Saga 29. Step 6 records where tuples hurt before
  anything is asked.
