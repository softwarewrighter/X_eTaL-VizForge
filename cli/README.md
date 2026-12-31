# cli

The `vizforge` commands, written in X_eTaL. The host in `host/` runs
them: `vizforge NAME` runs `NAME.xtl`.

| File | What it is |
| ---- | ---------- |
| `doctor.xtl` | `vizforge doctor`: runs the system's tools and prints the report |
| `Checks.xtl` | a library: reads what those tools print; tested on stored output in `tests/checks.xtl` |

A command's file name is lower case and a library's starts with a
capital, as the test script tells them apart.
