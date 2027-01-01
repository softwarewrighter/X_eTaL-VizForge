# Asks of X_eTaL-extensions

Found at X_eTaL-extensions `4eeba00` (2026-12-28) with the `xetal-x`
built there on 2026-11-17 (`a74c58a`), on an Apple M1 Max. Its own
ledger is `docs/xetal-asks.md`; none of these is in it.

| Id | State | Ask |
| -- | ----- | --- |
| VE1 | landed at X_eTaL-extensions `1796fb9c`; taken up | A general process extension |
| VE2 | landed at `1796fb9c`; used through Process | Bytes across ABI V1 |
| VE3 | landed at `1796fb9c`; not used yet | The image extension: alpha, 16 bits a channel, and a float format |
| VE4 | landed at `1796fb9c`; taken up | An error code an extension chooses |
| VE5 | landed at `1796fb9c`; taken up with VE7 | A documented way for a host to share X_eTaL's crates with the bridge |
| VE6 | landed at `1796fb9c`; taken up | Files of bytes through the bridge's store |
| VE7 | landed at X_eTaL-extensions `e818ab8a`; taken up | Move `XETAL_COMMIT` to X_eTaL `e1570044` or later |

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

Landed at X_eTaL-extensions `1796fb9c` as the Process extension
(`"pr:" u_se< "Process"`), made from the crates offered, with bytes
for standard input and both outputs and an error code for every
failure. It leaves out three things VizForge's extension had: what the
platform is, this process's use of the system, and writing or
replacing a file in one step. Those stay in VizForge's `host`
extension and are not asked of Process: they serve `doctor` and the
tests, not running programs. Taken up: `vizforge` links Process, the
crates `vizforge-proc` and `vizforge-host-proc` are removed, and
`xtl/Host.xtl` binds Process's functions (`docs/design.md`, D10).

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

Landed at `1796fb9c` as dtype 6 of ABI V1 (`ArrayData::Byte`). Used
here through the Process library (`pr:i_nputBytes`, `pr:r_unBytes`);
a check in `tests/host.xtl` sends bytes through a program and back.

## VE3: the image extension

`im:r_ead` and `im:w_rite!` drop alpha, and write 8 bits a channel
(tried: a picture written and read back differs from the original by at
most the rounding to 8 bits). VizForge's rows R17 and A18 need 16-bit
PNG with alpha and a scene-linear float format. Ask: alpha kept (h by w
by 4), a 16-bit PNG path, and one float format (EXR or float TIFF).

Meanwhile: VizForge writes PNG from X_eTaL with `[]B_PUT` (step 5
measures it against this extension) and decides in step 21 where
decoding compressed pictures lives.

Landed at `1796fb9c`: `im:r_eadAlpha`, `im:w_rite16!`, `.exr`, and
`im:d_epth`. Not used yet: pictures are still written by
`xtl/Png.xtl`, and steps 20 and 21 decide, with measurements, where
encoding and decoding live.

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

Landed at `1796fb9c` (`OwnedError::coded`, `ffi:c_oded<`). Taken up:
the `host` extension's failures are coded and the two private
functions of `xtl/Host.xtl` are gone. A message now starts with the
native function's name (`process/start: cannot run ...`).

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

Landed at `1796fb9c`: `docs/hosts.md` and `scripts/link-xetal.sh`.
The script refuses a host whose X_eTaL is not at X_eTaL-extensions'
own pin, and VizForge's is three commits later (VE7), so
`scripts/siblings.sh` still makes the link itself.

## VE6: files of bytes through the bridge's store

Found in step 5, at X_eTaL-extensions `4eeba00` and X_eTaL `23c71ea3`,
on Linux x86_64. `ExtStore` (`crates/xetal-ext-bridge/src/lib.rs`)
implements `get`, `put`, `line`, `show` and `take_shown` of X_eTaL's
`Store` and passes each on to the store it wraps, but not `get_bytes`
and `put_bytes`. Those fall back on the trait's defaults, which are
for a store that keeps text. So under any host built on the bridge
(`xetal-x`, `vizforge`) a program that is right under plain `xetal`
writes a wrong file and cannot read a right one:

```
(b_yte 0 1 127 128 200 255) []B_PUT "o.bin"
i_nt []B_GET "o.bin"
```

Plain `xetal` writes six bytes and reads them back. Through the bridge
the file holds 21 bytes of text (U+FFFF, `bytes:`, then
`00017f80c8ff`), and `[]B_GET` of a file of bytes that are not UTF-8
fails with `error[io]: ... stream did not contain valid UTF-8`. No
error is raised on writing: the count returned is 6.

Ask: `ExtStore` passes `get_bytes` and `put_bytes` to the store it
wraps for a path that is not `ext:`, as it does the other five.

Meanwhile: `host/crates/vizforge/src/store.rs` wraps the bridge's store
and sends bytes to the disk; a test of the host
(`bytes_reach_the_disk_as_bytes_and_come_back`) holds it. When VE6
lands the wrapper goes and the test stays.

Landed at `1796fb9c`: `ExtStore` passes `get_bytes` and `put_bytes`
on. The host's wrapper is removed; its test stays.

## VE7: move the X_eTaL pin to `e1570044` or later

X_eTaL-extensions `1796fb9c` pins X_eTaL `b5587e34`. VizForge needs
`e1570044`, three commits later, where its ask VX1 landed
(`xetal_command::set_library_path`). `docs/hosts.md` says a host and
X_eTaL-extensions name one X_eTaL commit, and `scripts/link-xetal.sh`
refuses otherwise:

```
$ work/extensions/scripts/link-xetal.sh --check
link-xetal: work/xetal is at e1570044..., XETAL_COMMIT is b5587e34...:
pin the host's X_eTaL and this repository to one commit
```

Tried on Linux x86_64 (2026-12-31): the bridge, the SDK, the loader
and the Process extension at `1796fb9c` build against `e1570044`
without a warning and VizForge's gate passes. Ask: move the pin, so
the two agree and the script can be used.

Meanwhile: `scripts/siblings.sh` makes the link itself, as before
VE5, and the gate is the check that the two build together.

Landed at X_eTaL-extensions `e818ab8a` (its pin moved in `590851c4`):
it pins X_eTaL `e1570044`. `EXTENSIONS_COMMIT` is `e818ab8a` here, and
`scripts/siblings.sh` calls its `scripts/link-xetal.sh` in place of
making the link itself, so a disagreement between the two X_eTaL pins
stops the gate with that script's message (VE5 taken up too). When
either pin moves, both move together.
