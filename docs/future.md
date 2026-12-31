# Possible future work

Capabilities that are not part of the `vizforge-parity` saga. The user
set them aside on 2026-12-31 (step 1); in `docs/parity.md` they are
`declined` with `future` as their step. They are not refused: each
entry says what it is, why it does not come sooner, and what would bring
it back. Step 45 reads this file and proposes again only the entries
whose reason no longer holds.

Not listed here: frames of a live Blender session as clips (row E17),
which the user declined outright.

## Rendering

| Row | What | Why not sooner | What would bring it back |
| --- | ---- | -------------- | ------------------------ |
| L15 | Bounce light from a probe grid, approximate and fast | The path tracer already computes the bounce correctly; this only makes it cheaper, and until steps 18 and 22 are measured nobody knows whether it needs to be | Interiors that miss their frame budget after denoising |
| R18 | Orbital scenes: a planet's surface, a star and its corona | A scene type of its own (terrain shading, plasma, lens ghosts) that neither flagship film nor the user's present work needs | A film set in space |

## Characters

| Row | What | Why not sooner | What would bring it back |
| --- | ---- | -------------- | ------------------------ |
| T14 | A body's motion fitted from video observations, with identity review and benchmarks | The observations come from a pose detector, a trained model outside this repository; the fitting is a large optimization that needs step 31's rig first. Motion capture files (BVH), retargeting and foot planting are in step 31 and cover motion recorded elsewhere | A chosen detector whose license allows it, and a film that needs a filmed performance |
| T15 | A captured box lift redirected by mass, grip, fatigue and timing | One task built on T14 | T14 |
| T16 | Exported characters checked by playing them in Godot | Step 31 already proves exported clips in an independent viewer; a second engine is extra | Characters meant for a Godot game |

## Footage

| Row | What | Why not sooner | What would bring it back |
| --- | ---- | -------------- | ------------------------ |
| E13 | Artwork on tracked moving cloth or a cylinder, with ink, embroidery, vinyl and foil finishes | Deforming-surface tracking is much harder than the planar tracking of step 44 and builds on it; the user's footage needs are not known yet | Planar tracking done, and a shot with a logo on fabric |

## Simulation

All five are effects on top of a solver, not solvers. They wait because
the solver must exist and be trusted first, and because no planned film
needs them.

| Row | What | Why not sooner | What would bring it back |
| --- | ---- | -------------- | ------------------------ |
| P9 | Metal that crumples on impact, with strain and scrape masks | Needs step 39's rigid contacts and a plastic deformation model; only crash scenes use it | A crash or dented-prop film |
| P10 | Tire marks, ruts and gouges left in ground | Needs step 39's vehicle and contact record; a look detail | The same |
| P11 | Crazing maps for laminated and tempered glass | Step 39 breaks glass into real shards; crack patterns that stay in the pane are a texture on top | A windshield or screen that cracks without falling apart |
| P24 | Rivers, floods and rapids carved into terrain | A solver family of its own (watershed, shallow water, transport, river optics), about as large as step 41's liquids | A landscape film; step 41's liquid and ocean in use |
| P28 | Window frost and cracked ice | Growth patterns with one use each | A winter scene |

## Platforms and distribution

| Row | What | Why not sooner | What would bring it back |
| --- | ---- | -------------- | ------------------------ |
| D8 | Windows x64 | Parity is defined on macOS arm64 and Linux x86_64, the machines the user has; Bloodshot calls its own Windows support experimental. Every platform multiplies the GPU and codec testing | A Windows user, or a Windows machine to test on |
| D9 | Signed installers, Homebrew, AUR, self-update | Publishing is the user's decision and comes after the interface is stable (step 48); until then the README builds from source | A release meant for people outside the project |

## Formats and embedding (from Sculta)

| Row | What | Why not sooner | What would bring it back |
| --- | ---- | -------------- | ------------------------ |
| B25 | FBX in; OFF, DAE, AMF, X3D, VRML, VOX and Blender files | GLB, OBJ, STL, PLY, 3MF and SVG are planned and STEP, USD and DXF are weighed in step 14; each further format is a parser to write and keep safe against hostile files, for little use | An asset that exists only in one of them |
| B32 | Servers and embedding: MCP, HTTP, a JavaScript and WebAssembly package | Step 48 gives a session over standard input and reports which libraries run in a browser; servers are a second interface to keep stable, wanted only once VizStudio or an agent needs one | VizStudio, or an agent setup without a shell |
| B33 | Quad retopology, and game-engine export (collision shapes, detail levels, lightmap UVs) | Quad retopology is a research-grade problem; game export has no user here. Step 11 has even remeshing and decimation, step 31 detail levels for characters | Models made for a game engine |
