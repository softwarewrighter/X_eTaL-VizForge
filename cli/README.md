# cli

The `vizforge` commands, written in X_eTaL. The host in `host/` runs
them: `vizforge NAME` runs `NAME.xtl`.

| File | What it is |
| ---- | ---------- |
| `doctor.xtl` | `vizforge doctor`: runs the system's tools and prints the report |
| `Checks.xtl` | a library: reads what those tools print; tested on stored output in `tests/checks.xtl` |
| `check.xtl`, `inspect.xtl`, `export.xtl`, `render.xtl`, `film.xtl`, `sheet.xtl`, `verify.xtl`, `catalog.xtl` | the commands that take a model, scene or film file: one line each, `cm:m_ain! (NAME, []ARGS)` |
| `Cli.xtl` | a library: the contract of those commands as values and pure functions (commands, options, a command line read, settings resolved); tested in `tests/cli.xtl` |
| `Command.xtl` | a library: what those commands do (`inspect` and `export` to `.xtln` now; the others say which step builds them) |
| `Json.xtl` | a library: JSON text from X_eTaL values, for `--json` |

A command's file name is lower case and a library's starts with a
capital, as the test script tells them apart.
