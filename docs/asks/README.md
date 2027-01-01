# Asks

What VizForge needs from the sibling repositories, one file a
repository. Each repository's own agent does the work; nothing is
changed from here (rule 9 of `CLAUDE.md`). The order of preference for
a fix: better diagnostics, documentation, an idiom, a library function,
a macro, an extension, and last a language change.

An ask has an id that is never reused, a state (`open`, `filed` once the
other repository has it in its own ledger, `landed` with the commit,
`withdrawn`), the evidence (a program and what it printed, with the
commits and the machine), what VizForge does meanwhile, and what it
would drop when the ask lands.

Before adding one, read X_eTaL's `docs/asks.md` and the repository's own
`docs/xetal-asks.md`: an ask already there is cited here under
"Depends on", not asked twice.

| File | Repository | Open asks |
| ---- | ---------- | --------- |
| `X_eTaL.md` | the language | none new; five existing ones depended on |
| `X_eTaL-extensions.md` | native extensions and `xetal-x` | VE1 to VE6 |
| `X_eTaL-gpu.md` | the GPU translation | VG1 to VG3 |
| `X_eTaL-libraries.md` | libraries | VL1, VL2 |
