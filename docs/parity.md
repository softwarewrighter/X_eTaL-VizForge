# Parity list

What VizForge must do before it can claim parity with Bloodshot, one
capability a row. `docs/plan.md` says what parity means; this file says
where each part stands.

## The commits compared

| Engine | Commit | Version | License (its LICENSE file) |
| ------ | ------ | ------- | -------------------------- |
| Bloodshot | `7a3ff70e380fd9d62ac6f72aba1c99cf128e4891` (dev, 2026-12-31), also in `BLOODSHOT_COMMIT` | changelog to 0.1.2; README says 0.1.0 | MIT, Copyright (c) 2026 Anomaly |
| Bob | `fa751c580499ac53bb37fe0824a94208cdcaca1f` | 1.1.1 | MIT, Copyright (c) 2026 Andrew |
| Sculta | `88c2e18c267c6f3cee32e5689e715879576022b3` | 0.4.8-dev | GPL-3.0-or-later (LICENSE, Cargo.toml, README); rows from its documentation only |

Rows come from documentation and command help, not from source code. A
row is something a user can do. How Bloodshot does it (its samplers,
caches, shader tiers, solver names) is not a row, and neither is a limit
such as a triangle budget.

## Reading a row

- **Where**: Bloodshot's document. A bare name is a file of
  `skills/bloodshot/references/`; `ARCH` is `ARCHITECTURE.md`; `README`,
  `SKILL`, `docs/...`, `changelog/...`, `farm` and `performance` (the
  READMEs under `scripts/`) and `help` (`scripts/bloodshot help`) are
  what they say.
- **Status**: `none`, `partial`, `done`, `external` (delivered by another
  project), `declined` (by the user; the reason is under "Rows decided
  with the user").
- **Step**: the step of `docs/plan.md` that delivers it. `future` on a
  declined row means it is set aside, not refused: `docs/future.md`
  says why and what would bring it back.
- **Proof**: the test or example that shows it. A row is not `done`
  without one.

Row ids are permanent: a new row takes the next number in its group, and
an id is never used twice.

## 1. Geometry

| Id | Capability | Where | Status | Step | Proof |
| -- | ---------- | ----- | ------ | ---- | ----- |
| G1 | Primitives: box, rounded box, cylinder, cone, disc, panel, ring, torus, UV sphere, icosphere, octahedron | geometry | none | 7 | |
| G2 | Meshes built by hand: vertices, triangles, quads, tubes, struts, sagging cables | geometry | none | 7, 10 | |
| G3 | Join, append, transform, flip, bounds, weld, recompute normals, crease-angle normals | geometry | none | 7 | |
| G4 | Lathe with crease splitting and even UVs, fluted and scalloped lathes | geometry | none | 10 | |
| G5 | Sweep along a path, loft between sections, ribbons that curl and peel | geometry | none | 10 | |
| G6 | Splines: centripetal, closed, tangent, length, even sampling, smoothed paths | geometry | none | 10 | |
| G7 | Extrude a polygon with holes, chamfered or rounded edges | geometry | none | 10, 11 | |
| G8 | Bevel and fillet edges by angle | geometry | none | 11 | |
| G9 | Give a surface thickness | geometry | none | 11 | |
| G10 | Subdivision: Loop, and Catmull-Clark with semi-sharp creases | geometry | none | 11 | |
| G11 | Decimation to a count or error, keeping borders, seams and parts | geometry | none | 11 | |
| G12 | Displacement that changes the outline | geometry | none | 21 | |
| G13 | Hardware parts: hex nut, arc shell, perforated plate | geometry | none | 10, 15 | |
| G14 | Distance-field solids: primitives, sharp and smooth booleans, round, shell | geometry | none | 12 | |
| G15 | Own distance functions meshed sparsely up to 1024 cells a side | geometry | none | 12 | |
| G16 | Cleaving by planes, chipped and broken edges | geometry | none | 13, 39 | |
| G17 | Nearest-point queries | geometry | none | 16 | |
| G18 | Instances, mirrored twins, scatter, named parts and assemblies | geometry, ARCH | none | 7, 11 | |
| G19 | Color, wear and rest position per vertex | geometry, materials | none | 9, 19 | |
| G20 | Meshes that change shape or topology from frame to frame | geometry | none | 26, 30 | |
| G21 | A point pinned to a moving surface | geometry | none | 31 | |
| G22 | Spheres and droplets by the million, stretched, turned and tinted | geometry | none | 16, 38 | |
| G23 | Trees, branches, leaves and foliage grown by rule, with wind sway | geometry, changelog/0.1.2 | none | 15 | |
| G24 | Import OBJ | geometry | none | 14 | |
| G25 | Import glTF and GLB: hierarchy, PBR materials and extensions, textures, alpha modes | geometry, ARCH | none | 14 | |
| G26 | Export GLB with materials, textures and vertex color | geometry | none | 9, 21 | |
| G27 | SVG paths read as 2D shapes and as flat or extruded solids | type-effects, changelog/0.1.2 | none | 33 | |
| G28 | Mesh for 3D printing with an audit | changelog/0.1.2 | none | 8, 14 | |
| G29 | Seeded noise: gradient, fractal, ridged, cellular, curl, warped, tileable | materials | none | 12, 21 | |

## 2. Materials and textures

| Id | Capability | Where | Status | Step | Proof |
| -- | ---------- | ----- | ------ | ---- | ----- |
| M1 | OpenPBR-style surface: base, metal, specular, coat, sheen, emission, alpha | materials | none | 19 | |
| M2 | 20 named recipes (metals, coatings, fabrics, woods, stone, glass, snow, rubber) | materials | none | 19 | |
| M3 | Brushed metal (anisotropy) | materials | none | 19 | |
| M4 | Glass: solid, thin wall, rough, absorbing, nested media | materials | none | 19 | |
| M5 | Dispersion, by Abbe number | materials | none | 19 | |
| M6 | Thin-film interference | ARCH | none | 19 | |
| M7 | Subsurface scattering and light through thin leaves | materials | none | 19 | |
| M8 | Woven cloth with separate warp and weft highlights, knits, sheer cloth | materials | none | 19 | |
| M9 | Hair and fur fibers with dye along the strand | geometry | none | 40 | |
| M10 | Water film and puddles on a surface | materials, liquid | none | 19, 41 | |
| M11 | Weathering: crevice dirt, mottle, grime, streaks, edge wear | materials | none | 19 | |
| M12 | Box (triplanar) mapping, tiling modes | materials | none | 21 | |
| M13 | Image maps for every input, normal maps, 16-bit and HDR maps | materials | none | 21 | |
| M14 | Parallax or true displacement from a height map | materials | none | 21 | |
| M15 | Textures painted in code: noise, weaves, mineral tiles, sand ripples, lines, discs | materials | none | 21 | |
| M16 | Text drawn into a texture (signs, labels) | materials | none | 21, 33 | |
| M17 | Fine relief kept from sparkling at a distance | materials | none | 21, 22 | |
| M18 | Procedural maps baked, cached and exported | materials | none | 21 | |

## 3. Light and air

| Id | Capability | Where | Status | Step | Proof |
| -- | ---------- | ----- | ------ | ---- | ----- |
| L1 | Panel, spot, point and sun lights; soft shadows | lighting | none | 17 | |
| L2 | Lights by flux, radiance or irradiance at the aim | lighting | none | 17, 21 | |
| L3 | Soft-edged panels, barn doors, gobos, projected pictures | lighting | none | 21 | |
| L4 | Measured fixtures (IES files) | lighting | none | 21 | |
| L5 | Per-light control: hidden from camera, reflections scaled, no shadow, objects ignored, reflection cards | lighting | none | 21 | |
| L6 | A light placed so that its highlight falls on a chosen point | lighting | none | 21 | |
| L7 | HDR panorama as light and backdrop | lighting | none | 21 | |
| L8 | Sun split out of a panorama and metered | lighting, help | none | 21 | |
| L9 | Physical sky: sun position, haze, ozone, clouds | lighting | none | 21 | |
| L10 | Many lights without extra noise | rendering | none | 22 | |
| L11 | Height and distance fog | lighting | none | 42 | |
| L12 | Light shafts in air | lighting | none | 42 | |
| L13 | Density volumes: smoke, cloud, dust, with chosen scattering | materials | none | 42 | |
| L14 | Focused caustics by photon mapping, from spots and sun | ARCH, lighting | none | 23 | |
| L15 | Fast approximate bounce light from a probe grid | ARCH, lighting | declined | future | |

## 4. Rendering, camera and image

| Id | Capability | Where | Status | Step | Proof |
| -- | ---------- | ----- | ------ | ---- | ----- |
| R1 | Path tracing on the GPU | README, ARCH | none | 18 | |
| R2 | Path tracing without a GPU | docs/setup.md | none | 17 | |
| R3 | Same input, same picture; any frame alone, in any order | README | none | 17, 26 | |
| R4 | Sample, bounce, clamp and roughness-filter settings; adaptive sampling | rendering | none | 22 | |
| R5 | Denoising guided by albedo, normal and depth | rendering | none | 22 | |
| R6 | Neighboring frames merged to cut noise in motion | rendering | none | 22 | |
| R7 | Finer trace grid for strands and wires | rendering | none | 22 | |
| R8 | Extra passes: albedo, normal, depth, ids, light groups, matte | rendering | none | 20 | |
| R9 | Camera by sensor, focal length, f-stop and focus; roll, up vector | camera | none | 20 | |
| R10 | Lens character: shift, tilt, squeeze, cat's-eye blur, ghosts, star spikes | qa, grade, ARCH | none | 20 | |
| R11 | Framing help: fit a box or points, pin a subject to a screen place, crane | camera | none | 20, 27 | |
| R12 | Camera solved from known points in a picture | camera | none | 44 | |
| R13 | Motion blur of camera, objects and bending meshes; fast spins | camera | none | 30 | |
| R14 | Shutter angle, kernel and samples; adaptive for 2D | camera | none | 30 | |
| R15 | Tone mapping: AgX, and none for diagnosis | grade | none | 20 | |
| R16 | Bloom, halation, vignette, grain, film stocks | grade | none | 20, 44 | |
| R17 | 16-bit PNG with alpha, scene-linear EXR | grade, ARCH | none | 20 | |
| R18 | Orbital scenes: planet surface, star and corona | ARCH | declined | future | |

## 5. Film, motion and characters

| Id | Capability | Where | Status | Step | Proof |
| -- | ---------- | ----- | ------ | ---- | ----- |
| T1 | A film as a pure function of time | README, ARCH | none | 26 | |
| T2 | Typed parameters changed from the command line without a rebuild | iteration | none | 26 | |
| T3 | Assets and simulations cached by content | iteration, simulation | none | 26, 38 | |
| T4 | Easings, Bezier curves, springs that keep their speed when redirected | direction, ARCH | none | 27 | |
| T5 | Keyframes for numbers and paths, even speed along a path, loops, stepped time | direction | none | 27 | |
| T6 | Beat grid shared by picture and sound | direction | none | 27, 29 | |
| T7 | Camera impulses, handheld drift, moves measured on the subject | ARCH | none | 27 | |
| T8 | Forward and two-bone inverse kinematics, 2D and 3D | acting | none | 31 | |
| T9 | Retargeting, foot planting | acting | none | 31 | |
| T10 | Skinned characters, exported as GLB | performance | none | 31 | |
| T11 | Motion capture files (BVH) read | acting | none | 31 | |
| T12 | A drawing bent by a mesh or bones (puppet) | acting | none | 31 | |
| T13 | Lip sync from timed words, blinks | acting | none | 31 | |
| T14 | A body's motion fitted from video observations, with review and benchmarks | performance | declined | future | |
| T15 | A captured box lift redirected: timing, mass, fatigue | performance | declined | future | |
| T16 | Playback check of exported characters in Godot | performance | declined | future | |

## 6. Motion graphics and compositing

| Id | Capability | Where | Status | Step | Proof |
| -- | ---------- | ----- | ------ | ---- | ----- |
| A1 | Text from font files, including collections; tracking, measuring, fitting | graphics | none | 33 | |
| A2 | Text reveals and per-letter effects: rise, landing, scatter, typewriter, scramble | graphics, type-effects | none | 33 | |
| A3 | Rolling counters and odometers | type-effects | none | 33 | |
| A4 | Text along a path, by letter, word or line | graphics | none | 33 | |
| A5 | Vector shapes: rectangle, ellipse, star, merge, offset, round, trim | graphics | none | 33 | |
| A6 | Sketch strokes, arrows, diagrams | graphics | none | 33 | |
| A7 | SVG drawn as a layer | type-effects | none | 33 | |
| A8 | Layers with transform, opacity, blend, groups, nesting | graphics, footage | none | 34 | |
| A9 | Masks, mattes, luma and chroma keys, matte cleanup, light wrap | footage | none | 34 | |
| A10 | Layer effects: shadow, glow, blur, directional blur, displacement, grade, LUT, grain, corner pin | graphics, camera, grade | none | 34 | |
| A11 | Custom effects as a function of pixel and time | engine, README | none | 34 | |
| A12 | Ink in water, light beams, hatching | graphics, ARCH | none | 34 | |
| A13 | Panels of glass, brushed and sculpted material | graphics | none | 34 | |
| A14 | 2D camera, and a tilted sheet with a soft near edge | camera | none | 34 | |
| A15 | 2D over 3D in one frame, depth cards, points projected from 3D | graphics, acting | none | 34 | |
| A16 | Screen kit: cursor, menus, terminal, typed tokens, window frame, annotations | graphics | none | 37 | |
| A17 | Bar charts and sparklines | graphics | none | 37 | |
| A18 | Light and dark 8-bit or 16-bit linear canvas, transparent output | grade, SKILL | none | 34 | |

## 7. Editing, footage and delivery

| Id | Capability | Where | Status | Step | Proof |
| -- | ---------- | ----- | ------ | ---- | ----- |
| E1 | Tracks of clips: insert, overwrite, split, trim, slip, slide, ripple | footage | none | 35 | |
| E2 | Speed ramps, holds, reverse | footage | none | 35 | |
| E3 | Transitions | ARCH | none | 35 | |
| E4 | Nested timelines | footage | none | 35 | |
| E5 | Movies and numbered pictures as clips, exact frames | docs/editing.md | none | 35 | |
| E6 | Word-timed captions, SRT and VTT written | type-effects | none | 35 | |
| E7 | A project as a data file, edited by commands with revision checks and undo | docs/editing.md, footage | none | 35, 48 | |
| E8 | A project packed with its media and verified | docs/editing.md, footage | none | 46 | |
| E9 | Cuts and beats found in a movie | docs/editing.md | none | 35 | |
| E10 | Point, planar and homography tracking, with masks and loss handling | footage, help | none | 44 | |
| E11 | Artwork pinned to a tracked plane; stabilizing; occlusion | footage | none | 44 | |
| E12 | Clone cleanup, object replacement | footage | none | 44 | |
| E13 | Artwork on tracked moving cloth or a cylinder, with print finishes | docs/cloth.md | declined | future | |
| E14 | Matching shots, qualifiers, scopes | footage | none | 44 | |
| E15 | LUT files read and applied | grade | none | 44 | |
| E16 | HLG and PQ phone clips converted to SDR | docs/tonemap.md | none | 44 | |
| E17 | Frames of a live Blender session as clips | docs/editing.md | declined | - | |
| V1 | H.264, HEVC 8 and 10 bit, ProRes 4444, AV1, VP9 with alpha, lossless RGB | qa, SKILL | none | 29 | |
| V2 | Finished audio placed, trimmed, faded and muxed, or copied as it is | qa, sound | none | 29 | |
| V3 | Resume, chunks, atomic output, frame hashes | qa, iteration | none | 28 | |
| V4 | Frames over SSH on several machines, weighted or queued, content-addressed; VizForge adds balancing by measured speed and free video memory on GPUs shared with other work | farm | none | 46 | |
| V5 | Stills, contact sheets and audio peaks from an encoded movie | docs/editing.md | none | 29 | |
| V6 | Movies trimmed and joined without re-encoding; audio track extracted | docs/editing.md | none | 29 | |

## 8. Simulation

| Id | Capability | Where | Status | Step | Proof |
| -- | ---------- | ----- | ------ | ---- | ----- |
| P1 | Recorded, cached, resumable simulations read at any time, retimed or reversed | simulation | none | 38 | |
| P2 | Shared events (impact, tear, splash) that drive other effects | simulation | none | 38 | |
| P3 | Fields of force, wind and noise; colliders shared by all solvers | simulation | none | 38 | |
| P4 | Particles and emitters, sparks, embers, streaks | simulation | none | 38 | |
| P5 | Debris by the thousand that bounces and settles | simulation | none | 38, 39 | |
| P6 | Rigid bodies: compounds, meshes, friction, joints that break or yield | simulation | none | 39 | |
| P7 | Wheeled vehicles with suspension | simulation | none | 39 | |
| P8 | Fracture: cells, glass panels, splinters, shells, rough stone breaks | simulation | none | 39 | |
| P9 | Crumpling metal, with strain and scrape masks | simulation | declined | future | |
| P10 | Tire marks, ruts and gouges in ground | simulation | declined | future | |
| P11 | Glass crazing maps, laminated and tempered | simulation | declined | future | |
| P12 | Cloth: woven stiffness, pins, wind, self-contact, tearing, fabric presets | simulation | none | 40 | |
| P13 | Seams, stitches and inflatables | simulation, ARCH | none | 40 | |
| P14 | Soft bodies, ropes | simulation | none | 40 | |
| P15 | Hair: grooming, fuzz, dynamics | geometry, simulation | none | 40 | |
| P16 | Sand, snow, mud and jelly | ARCH, simulation | none | 41 | |
| P17 | Sand that slides and piles; wind ripples | simulation | none | 41 | |
| P18 | Liquids with viscosity, surface tension and wetting; presets | liquid | none | 41 | |
| P19 | Smooth surface from liquid particles, spray | liquid | none | 41 | |
| P20 | Splash crowns, wet films, drops on surfaces | liquid | none | 41 | |
| P21 | Condensation and running drops on glass | liquid | none | 41 | |
| P22 | Ocean from a wave spectrum, foam, spray, coast; seamless loops | liquid | none | 41 | |
| P23 | Interactive ripples around obstacles | liquid | none | 41 | |
| P24 | Rivers, floods and rapids carved into terrain | simulation, ARCH | declined | future | |
| P25 | Smoke and fire, burning timber and leaves | simulation | none | 42 | |
| P26 | Demolition dust, billows, cold jets, steam, mist | simulation | none | 42 | |
| P27 | Electric arcs | simulation | none | 42 | |
| P28 | Window frost and cracked ice | changelog/0.1.2 | declined | future | |
| P29 | Checks on a simulation: stretch, speed, crossings, clearance | sim-limits | none | 38, 40 | |

## 9. Checks and review

| Id | Capability | Where | Status | Step | Proof |
| -- | ---------- | ----- | ------ | ---- | ----- |
| Q1 | Every frame checked without rendering: pops, jumps, overlaps, text overflow, contrast | ARCH, qa | none | 34, 35 | |
| Q2 | Layout of a frame as JSON, and the difference of two | iteration | none | 24 | |
| Q3 | Subject framing, speed and obstruction found without rendering | iteration | none | 24, 27 | |
| Q4 | What a pixel hits and which lights reach it | iteration | none | 24 | |
| Q5 | Contact sheets by time, beat, camera angle | iteration | none | 24 | |
| Q6 | Picture comparison: error, SSIM, color difference, heat map | rendering | none | 24 | |
| Q7 | Measuring a picture: percentiles, clipping, highlight shift, contour fit | rendering, qa | none | 24 | |
| Q8 | Which scene color gives a wanted display color | grade | none | 24 | |
| Q9 | Flash safety, and a fix that compresses only the peaks | qa | none | 29 | |
| Q10 | Flicker, frozen frames, loop seams, joins | qa | none | 29 | |
| Q11 | Picture and sound cues in step | qa | none | 29 | |
| Q12 | Mesh clearance and containment | geometry, qa | none | 8 | |
| Q13 | Stored fingerprints of approved frames | help | none | 3, 28 | |

## 10. Working with it

| Id | Capability | Where | Status | Step | Proof |
| -- | ---------- | ----- | ------ | ---- | ----- |
| D1 | Search over functions, recipes, commands and examples | iteration, help | none | 47 | |
| D2 | Limits, materials and environment reported | engine | none | 3, 47 | |
| D3 | An agent skill with lessons | SKILL, first-film | none | 47 | |
| D4 | A resident session: set, undo, render a region, over standard input | rendering | none | 48 | |
| D5 | Crops, draft and preview quality | iteration | none | 22, 24 | |
| D6 | A window that plays and scrubs, model viewer | README, docs/films.md | external | VizStudio | |
| D7 | macOS arm64 and Linux x86_64 | README | none | 49 | |
| D8 | Windows x64 (experimental) | docs/setup.md | declined | future | |
| D9 | Signed installers, Homebrew, AUR, self-update | README | declined | future | |

## 11. Sound

Made in the user's audio projects (decision V3). VizForge places, reads
cue times from and muxes finished files: rows T6, V2 and Q11.

| Id | Capability | Where | Status | Step | Proof |
| -- | ---------- | ----- | ------ | ---- | ----- |
| U1 | Synthesized effects and foley, sample kits | sound | external | - | |
| U2 | Scores, instruments, seamless loops | sound | external | - | |
| U3 | Mixing: buses, ducking, reverb | sound | external | - | |
| U4 | Mastering to a loudness target | sound | external | - | |
| U5 | Loudness, spectrum, stem and speech analysis | sound, qa | external | - | |

## 12. What Bob and Sculta add

Rows Bloodshot does not document. Bob's come from `bob spec all`,
Sculta's from `docs/reference/` and `contribute/`. They are not needed
for parity with Bloodshot, but they are what the user's projects use
these tools for.

| Id | Capability | Where | Status | Step | Proof |
| -- | ---------- | ----- | ------ | ---- | ----- |
| B1 | Exact booleans of closed meshes: add, cut, intersect | both | none | 13 | |
| B2 | Edges and faces chosen by meaning: vertical, top rim, convex, between two faces | both | none | 11 | |
| B3 | Inset, extrude faces, bisect, offset | both | none | 11 | |
| B4 | Bend, twist, taper, lattice, follow a curve | both | none | 11 | |
| B5 | Even remeshing; mesh repair | both | none | 11, 14 | |
| B6 | Gears and screw threads | both | none | 10 | |
| B7 | 3D text | both | none | 10, 33 | |
| B8 | 2D sketches: slots, fillets, offsets, booleans | Sculta | none | 10, 33 | |
| B9 | Weighted (NURBS) curves; solids from explicit facets | Sculta | none | 7, 10 | |
| B10 | Terrain from noise | Bob | none | 10, 12 | |
| B11 | Rest on, align, linear and radial patterns, mirror | both | none | 7, 11 | |
| B12 | Report per part: closed, pieces, genus, volume, size | both | none | 8 | |
| B13 | Craft lint: thin walls, floating pieces, near gaps, overlaps, with profiles | Sculta | none | 8 | |
| B14 | Promises in the program: clearance, grounded, connected, swings or slides free | Sculta | none | 8 | |
| B15 | Sections: area, loops, cut-away, wire and ruler views | both | none | 8, 24 | |
| B16 | Which parts are visible, in pixels | Bob | none | 24 | |
| B17 | Printing checks: overhangs, bridges, bed size | Sculta | none | 8 | |
| B18 | Units and unit conversion | both | none | 6, 9 | |
| B19 | Pivots, groups and hinges as GLB nodes | both | none | 9 | |
| B20 | STL and OBJ out | both | none | 9 | |
| B21 | 3MF and PLY out; STL and PLY in | both | none | 14 | |
| B22 | Orthographic drawing as SVG | Sculta | none | 14 | |
| B23 | UV unwrapping | Sculta | none | 14 | |
| B24 | STEP out and in; USD (usda, usdz) out and in; DXF | Sculta | none | 14 | |
| B25 | FBX in; OFF, DAE, AMF, X3D, VRML, VOX and Blender files | Sculta | declined | future | |
| B26 | Skeletons, walk and run cycles, automatic weights, named clips for games, detail levels | Bob | none | 31 | |
| B27 | Springy bones (jiggle) | Bob | none | 31 | |
| B28 | Batch runs and variants of a model in one call | Bob | none | 6, 24 | |
| B29 | Errors that carry a corrected line | Sculta | none | 8, 47 | |
| B30 | Checkpoints and undo in a session | Sculta | none | 48 | |
| B31 | GIF and raw video out | Bob | none | 29 | |
| B32 | Servers and embedding: MCP, HTTP, JavaScript and WebAssembly package | Sculta | declined | future | |
| B33 | Quad retopology, game-engine export (collision, LOD, lightmap UVs) | Sculta | declined | future | |

## Rows decided with the user

Nineteen rows had no step when this list was written. The user decided
them together on 2026-12-31:

- **Kept, with a step**: L14 (caustics, the new step 23) and V6 (movies
  trimmed and joined without re-encoding, added to step 29).
- **Declined**: E17, frames of a live Blender session as clips. It
  would make Blender part of the pipeline; frames Blender has rendered
  come in as a numbered picture sequence (row E5).
- **Set aside** (`declined`, step `future`): L15, R18, T14, T15, T16,
  E13, P9, P10, P11, P24, P28, D8, D9, B25, B32, B33. Each has its
  reason in `docs/future.md`.

Still to be weighed, inside a step: STEP, USD and DXF (row B24, in step
14). Every other row has a step. Step 45 runs the proofs, compares with
Bloodshot's release of that day, and brings what is still open back to
the user.
