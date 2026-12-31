# Asks of X_eTaL-extensions

Found at X_eTaL-extensions `4eeba00` (2026-12-28) with the `xetal-x`
built there on 2026-11-17 (`a74c58a`), on an Apple M1 Max. Its own
ledger is `docs/xetal-asks.md`; none of these is in it.

| Id | State | Ask |
| -- | ----- | --- |
| VE1 | open; built here in step 4, offered | A general process extension |
| VE2 | open | Bytes across ABI V1 |
| VE3 | open | The image extension: alpha, 16 bits a channel, and a float format |
| VE4 | open | An error code an extension chooses |
| VE5 | open | A documented way for a host to share X_eTaL's crates with the bridge |

## VE1: a general process extension

The `blender` extension shows the pattern, but `bl:r_un!` runs only
`python3` with a script, splits its arguments at spaces, and waits. To
run FFmpeg and `ffprobe` VizForge needs: an executable and an array of
argument texts (never a shell string), a working directory, environment
changes, standard input, a timeout; back the exit status or signal,
both output streams and the elapsed time; several children at once. It
also needs to read an environment variable and to make a temporary
directory. ABI V1 has no handles, so a running child would be an Int
id, as X_eTaL-graphics names its resources.

Step 4 built this as VizForge's own extension: the engine is
`host/crates/vizforge-proc` (plain Rust, 12 tests), the functions are
`vizforge-host-proc` and `vizforge-host-sys`, the X_eTaL face is
`xtl/Host.xtl` (45 doc examples) and `docs/design.md` says how it
works. It is MIT and offered here as it stands, since any program that
calls an outside tool needs the same. Two limits come from ABI V1: a
function takes two arguments at most, so a program is described in
several calls on a handle, and output crosses as text (VE2).

## VE2: bytes across ABI V1

ABI V1's array dtypes are Bool, Int, Float and Char; tag 5 (bytes) is
reserved and rejected, and X_eTaL has had a Byte type since its step
280 (2026-12-14). So an extension cannot be handed a file's bytes or an
encoded frame except as Ints written out as text. Ask: a Byte dtype for
arrays, so that X_eTaL-made bytes (a picture, a video frame for
FFmpeg's standard input) cross without eight bytes and a formatted
number for each one.

This is separate from the native hook (X_eTaL's E1): it is needed on
the typed host path (`xetal-ext-values`) that works today.

## VE3: the image extension

`im:r_ead` and `im:w_rite!` drop alpha, and write 8 bits a channel
(tried: a picture written and read back differs from the original by at
most the rounding to 8 bits). VizForge's rows R17 and A18 need 16-bit
PNG with alpha and a scene-linear float format. Ask: alpha kept (h by w
by 4), a 16-bit PNG path, and one float format (EXR or float TIFF).

Meanwhile: VizForge writes PNG from X_eTaL with `[]B_PUT` (step 5
measures it against this extension) and decides in step 21 where
decoding compressed pictures lives.

## VE4: an error code an extension chooses

Found in step 4. A failed extension call reaches X_eTaL as `error[io]`
with the message `[]N_GET: ext:host/start: ...`, whatever went wrong,
so a program cannot trap "no such program" apart from "bad argument"
without reading the text. `xtl/Host.xtl` does read it: each native
message starts with a code and a colon, and the facade raises the
error again under that code. Ask: let `OwnedError` carry a code that
becomes the X_eTaL error's code, with the function named in the
message as now.

Meanwhile: the convention above, in two private functions of
`xtl/Host.xtl`.

## VE5: a documented way for a host to share X_eTaL's crates with the bridge

Found in step 4. `xetal-ext-bridge` names X_eTaL's crates by the path
`work/xetal/` inside the extensions repository. A host in another
repository that depends on the bridge and on `xetal-command` must name
X_eTaL through that same path, or cargo builds two copies of
`xetal-store` and the store cannot be installed. VizForge links
`work/extensions/work/xetal` to its own X_eTaL clone
(`scripts/siblings.sh`; `docs/design.md`, D4). Ask: say in
`docs/vendoring.md` how a dependent host is meant to do this, or name
the crates in a way that a dependent can override (a `[patch]` table
is one).

Meanwhile: the link, made in VizForge's own clone under `work/`.
