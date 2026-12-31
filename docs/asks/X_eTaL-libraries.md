# Asks of X_eTaL-libraries

Found at X_eTaL-libraries `8c04068` (2026-12-28), X_eTaL `23c71ea3`.

| Id | State | Ask |
| -- | ----- | --- |
| VL1 | open | Glass: tolerances that single precision can meet (X_eTaL-gpu's RL11) |
| VL2 | open | One convention for points, or converters between the two |

## VL1: Glass in single precision

Glass checks its unit vectors, cosines and Fresnel terms to relative
1e-10 and 1e-12. X_eTaL-gpu found (`docs/m1max-ray-results.md`, its ask
RL11) that no f32 vector can pass, so the glass scene stops at its
first guard on Apple GPUs, which have no f64. VizForge's flagship still
is glass and glazed ceramic on a Mac. This repeats RL11 with a second
user behind it: the tolerance taken from the data's precision, or as a
parameter.

Meanwhile: VizForge's own transport (step 17 on) takes its tolerances
as parameters.

## VL2: two conventions for points

Vector3, Scene and RayTrace hold points as N by 3, one row a point.
Geometry3D (in X_eTaL itself), try-3D-modelling-engines' Kinematics
and Extrusion's contours hold them as 3 by N or 2 by N, one column a
point, and Kinematics takes degrees where Trig takes radians. A program
that poses a rig and renders it converts at every call. VizForge will
pick one in `docs/design.md` (step 6). Ask: say in each library's
README which it uses, and give Vector3 a converter both ways.
