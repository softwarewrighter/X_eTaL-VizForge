# Asks of X_eTaL-extensions

Found at X_eTaL-extensions `4eeba00` (2026-12-28) with the `xetal-x`
built there on 2026-11-17 (`a74c58a`), on an Apple M1 Max. Its own
ledger is `docs/xetal-asks.md`; none of these is in it.

| Id | State | Ask |
| -- | ----- | --- |
| VE1 | open | A general process extension |
| VE2 | open | Bytes across ABI V1 |
| VE3 | open | The image extension: alpha, 16 bits a channel, and a float format |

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

Meanwhile: step 4 builds this as VizForge's own extension in `host/`.
When that is tested it is offered here, since any program that calls
an outside tool needs the same.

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
