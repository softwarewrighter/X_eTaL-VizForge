# X_eTaL notes for contributors

What someone writing VizForge must know about X_eTaL, briefly. The
sources are X_eTaL's `docs/learn-xetal.md`, `docs/idioms.md`,
`docs/tuples.md`, `docs/speed.md` and `docs/asks.md` (its notices), and
the X_eTaL notes in `try-3D-modelling-engines/CLAUDE.md`. Read
`learn-xetal.md` first: it takes five minutes. Every line marked "tried"
was run for `docs/ecosystem.md`.

## Reading and writing it

- Right to left, no precedence: `2 * 3 + 1` is 8. Parenthesize the left
  side to go first.
- Arithmetic and comparisons act on whole arrays; a scalar extends.
- `r_ange n` is 1 to n, and positions count from 1.
- A name with one underlined letter is a function (`r_ev`: r, an
  underscore, ev); the underline goes on the first letter. A later `_` starts
  an axis subscript: `o_\_23` swaps axes 2 and 3 (tried).
- `x f y` is `(f x) y`: at most one argument on the left and one on the
  right. Three or more go as one tuple: `u:v_olume (l, w, h)`.
- A function of no argument takes `@`.
- A quote passes a function: `'+ r_/ v` sums. `'f e_ach v` needs a
  scalar from each call; `m_ap` collects anything and boxes each result.
- Guards: `cond ? result` as a statement of a lambda, then the other
  case; not inside `x := ...`.
- Values side by side are one array, but a name or a parenthesized
  value does not strand with a literal: write `3 c_at n` and
  `(a - b) c_at 0.3`, not `3 n`.
- `0 0 6 + h` adds h to all three items.
- Strings are one line; join longer text with `c_at`.

## Types

- Int and Float do not mix: `f_loat n`, `f_loor x`. A comparison gives
  Int 0 or 1, so `hit * t` on Floats needs `f_loat hit` (tried: the
  error names both sides).
- `/` always gives a Float; `d_iv` and `m_od` are for Ints.
- Arrays have one element type and no static shape: shapes are checked
  when the program runs. Check them at the door of a library function
  and fail with `[]P_ANIC` or `p_anic<` and a message that names the
  function and the shape wanted, as the sibling libraries do.
- Tuples hold parts of different types: `(positions, triangles)`. They
  are taken apart only by patterns, `(p, t) := mesh`; there is no
  indexing, arithmetic or `=` on a tuple (`m_atch` compares). A tuple
  in an array must be boxed.
- There are no records or sum types. A scene is tuples and parallel
  arrays, with Int kinds where a sum type would be.
- Bytes are a type: `b_yte`, and `[]B_PUT`, `[]B_GET`, `[]B_GETR`,
  `[]B_SIZE` read and write files of them (tried: a binary picture file
  written from X_eTaL).

## Names and state

- A plain name is bound once. A name ending in `!` may be bound again,
  with the same type. A discarded value is `_ := ...`; an unused
  parameter is `_u`.
- A name bound in a function is the function's own. A function changes
  a file's variable only through an `h:` name.
- In a library, exports are `l:n_ame` and helpers `h:n_ame`; in a
  program, functions are `u:n_ame`. A library is imported with an alias
  of the importer's choice: `"v:" u_se< "Vector3"`.
- A library's top-level values run in order when it is imported: define
  helpers first.
- A local function needs an underlined name and a quote to be passed.
- `##` lines document the definition below them; a `>>` line in them is
  an example that `xetal doc --test` runs.
- `xetal run` prints every top-level value that is not a binding. Write
  output on purpose with `[]N_PUT` or `p_rint!`.

## Files and programs

- `[]ARGS` are the program's arguments. Libraries are found beside the
  importing file, in `userlibs/`, on `XETAL_PATH`, or in the
  directories a host gives (`xetal_command::set_library_path`; `vizforge`
  gives its own). Data files are
  found beside the program that names them.
- `.xtln` is the typed data format, read without running anything
  (`d_ata<`, `[]X_GET`, `[]X_READ`).
- `a_ssert<` stops; `c_heck<` reports and goes on. `t_ry<` with
  `r_ecover<` traps an error.
- There is no way to read an environment variable, run a process or
  read a monotonic clock from plain `xetal`: the host supplies these
  (`docs/asks/`).

## Speed

Measured on an Apple M1 Max at X_eTaL `23c71ea3`, for
`docs/ecosystem.md`; X_eTaL's `docs/speed.md` has the general figures.

- Whole-array arithmetic costs about 30 to 60 ns an item an operation.
  A lambda operand costs microseconds a call. So one expression over a
  million rays is cheap and a call per ray is not: a million rays
  against a sphere took 0.76 s as whole arrays.
- Counter-based random numbers (Random's `r:s_amples`) cost about 10
  microseconds a draw.
- The Glass path tracer costs about 2.8 ms a path at one sample (64 by
  48 pixels in 8.6 s). The evaluator is the reference for small
  pictures, not the renderer for films.
- `x! := x! a_mend (p, v)` and `x! := x! c_at y` change an array in
  place when nothing else holds it; a copy otherwise. `d_rop` and
  `t_ake` of a stored vector are windows, not copies.
- There are no tail calls: loop in blocks with `p_ower`, not once an
  item by recursion. A function that defines local functions can leak
  memory a call; hoist them to `h:` helpers in code run many times.
- `r_/` folds from the right, which matters for Float sums compared
  with a GPU.

## Tools

- `bin/xetal run FILE`, `eval -e EXPR`, `type FILE` (the type of every
  top-level item), `doc --test FILE`, `lint FILE` (and `--fix`), `fmt`,
  `expand` (after macros), `core`.
- An error in a library function names the library line and then "called
  from the program here" with the program's line.

## Found while writing the host library (step 4)

- `u:`, `l:` and `h:` cannot be import aliases; `Host` is imported as
  `ho:`.
- A file with an `l:` definition is a library and may hold no
  top-level expression; a program's own functions are `u:` names.
- A guard (`cond ? value`) is a statement of a lambda only, and ends
  the lambda with that value. At the top level, put the choice in a
  function. Statements of a lambda may also be separated by `;`.
- A tuple pattern holds names and `_`, not `_u`.
- Strings side by side are a list of boxed texts (`"-l" "-a"`), but a
  name does not join a strand: `(e_nclose "-c") c_at e_nclose script`.
  `e_nclose x` is one box, not a list of one: `r_avel e_nclose x`
  where a vector is compared. An empty list is `0 t_ake e_nclose ""`.
- `[]U_CHAR 10` is one character, not a text: `r_avel []U_CHAR 10`
  where a text is wanted, `f_irst` of a text where one character is.
- `e_nlist` joins a list of texts; `'[t_ally d_isclose] e_ach list`
  gives their lengths.
- `f_ormat` and `=` do not take a tuple; compare tuples with `m_atch`.
- An error is caught with `'{ @ -> ... } []T_RAP '{ e -> ... }`; the
  handler recovers with `[]R_ECOVER value` or raises with
  `code []S_IGNAL message`, and `[]E_CODE e`, `[]E_MESSAGE e` read it.
- A program's value at the top level is printed; `_ := ...` discards
  it, and `p_rint!` prints on purpose.
- Under `vizforge`, `[]E_XIT n` ends the program with status n.

## Found while writing the scene and the commands (step 6)

- An expression ends at the end of its line unless it is inside
  parentheses: a scene's chain of setters, one to a line, is written
  `{ @ -> ( line ... line ) }` and is evaluated from the last line up.
- A named tuple `(("name", value), ...)` writes and reads as `.xtln`
  exactly (`[]X_PUT`, `[]X_GET`, `[]X_SHOW`, `[]X_READ`, and
  `[]X_TEXT` for one entry as text). The type must be fixed where the
  program is compiled: a literal `0` is any number, `0 m_od 1` is an
  Int; an example of the value gives the type to the reader.
- A library is imported by name, never by path, and the name is fixed
  where the program is compiled. A file beside the importing file is
  found, and a lower-case or hyphenated file name can be imported
  (`"cup:" u_se< "cup"`). To run a file whose name is known only at
  run time, write a program that imports it and run that
  (`cli/Command.xtl`).
- A relative path a library gives to a file built-in is found beside
  the program that was run, not beside the library and not in the
  current directory: give the whole path.
- `m_ap` boxes each result, so its lambda does not `e_nclose`;
  `e_nlist` joins boxed texts with nothing between (use Strings'
  `j_oin`); a train needs two functions (`'[f d_isclose] e_ach list`).
- A guard's two arms may not be used as a value inside a longer
  expression (`x := c ? a; b` does not parse): make it a function.
- A top-level function is used at one type: one called with Ints and
  with Floats needs two, or takes texts.
- `c_at_2` and `s_elect_2` want rank 2; two vectors are made columns
  with `o_\ (2 c_at n) r_eshape a c_at b`.
- `vizforge xetal type FILE` prints each export with its type, which
  is how a command learns what a file is.
- An error raised in a library that a library called shows the signal
  and the program's line, not the lines between (ask VX3).
