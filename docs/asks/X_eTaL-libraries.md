# Asks of X_eTaL-libraries

Found at X_eTaL-libraries `8c04068` (2026-12-28), X_eTaL `23c71ea3`.

| Id | State | Ask |
| -- | ----- | --- |
| VL1 | landed at X_eTaL-libraries `44702df` | Glass: tolerances that single precision can meet (X_eTaL-gpu's RL11) |
| VL2 | landed at X_eTaL-libraries `44702df` | One convention for points, or converters between the two |
| VL3 | new (step 6, at `44702df`) | Args: every value of an option given more than once |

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

Landed at X_eTaL-libraries `44702df` (its steps 052 and 054) as a
second set of exports that take the tolerance first, a scalar in
(0, 0.001]: nine in Glass, and `sc:c_losedWithin`, `sc:e_mittersWithin`,
`sc:e_mitterAreasWithin`, `sc:e_mitterNormalsWithin`,
`sc:e_mitterPointsWithin`, `sc:t_ransformEmittersWithin`,
`rt:r_eflectWithin`, `rt:s_phereNormalsWithin` and `rt:l_ensRaysWithin`.
What differs from the ask: the checks of a rigid matrix
(`v:t_ransform`, Scene's transforms) stay at 1e-10, so a scene whose
transforms are made in single precision still stops there. VizForge
makes its transforms in the evaluator, in double precision, and hands
the GPU points already transformed, so nothing more is asked now; if
step 5's GPU half or step 17 finds a transform that must be built on
the GPU, that is a new ask then. Nothing here used Glass's old
tolerances, so nothing is removed.

## VL2: two conventions for points

Vector3, Scene and RayTrace hold points as N by 3, one row a point.
Geometry3D (in X_eTaL itself), try-3D-modelling-engines' Kinematics
and Extrusion's contours hold them as 3 by N or 2 by N, one column a
point, and Kinematics takes degrees where Trig takes radians. A program
that poses a rig and renders it converts at every call. VizForge will
pick one in `docs/design.md` (step 6). Ask: say in each library's
README which it uses, and give Vector3 a converter both ways.

Landed at X_eTaL-libraries `44702df` (its step 052): `v:r_ows` and
`v:c_olumns` convert between the two layouts, and each library's
README states which it takes. Step 6 still chooses VizForge's own
layout; it now has the converters to meet the libraries with.

## VL3: Args, every value of a repeated option

Found in step 6 at `44702df`. Kind: a missing function. Needed by
every command that takes `--set NAME=VALUE` more than once
(`vizforge render cup.xtl --set height=0.12 --set glaze=iron`).
`f ar:v_alue w` and `(f, d) ar:o_r w` give the first value only.
Ask: `f ar:v_alues w`, the values of every occurrence of the option
before `--`, in order, as a list of texts (empty when it is not
given), in both spellings Args reads (`--set a=1`, `--set=a=1`).

```
      "--set" ar:v_alues "a.xtl" "--set" "h=2" "--set=g=iron"
h=2  g=iron     (a list of two texts)
```

Meanwhile: `h:s_ets` in `cli/Cli.xtl` does it for `--set` with a
mask over the words; it is removed when this lands.
