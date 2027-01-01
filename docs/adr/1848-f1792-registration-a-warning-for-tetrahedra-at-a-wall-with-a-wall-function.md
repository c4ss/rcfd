# ADR 1848: F-1792 registration: a warning for tetrahedra at a wall with a wall function

- Status: REGISTERED 2027-01-01 11:06 UTC, before any code of F-1792 and before any run of its checks
- Item: F-1792
- Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, under `docs/process/agent-rules.md`, version 10

Size (agent): done; further registrations expected 0; heavy runs on the shared machine 0; questions for the maintainer 0; bytes to read 120 kB

Brief: [docs/adr/briefs/f1792-tetrahedra-wall-function.md](briefs/f1792-tetrahedra-wall-function.md)

## Why

On tetrahedra at a wall with a wall function the flow itself comes out wrong, and nothing says so. SV320 (ADR 1670) says that a run with the default gradient can run away, and names `solver.linear_upwind_gradient = "point_neighbours"`. A user who sets it hears nothing more, and the mean speed is then 10 to 28 percent too high.

Measured in a straight test channel against bricks with the same first cell, k-omega SST, `simplec`, `linear_upwind`, half-height Reynolds number 1000 (ADR 1839, on its branch; layers from y+ 1: row W3 of ADR 1816, on its branch):

| Cells at the wall | y+ | `point_neighbours` | default gradient |
|---|---|---|---|
| tetrahedra, 8 cells across | 60 to 74 | +9.8 %, +20.4 % | -21 %, +14 %, not sound |
| tetrahedra, 16 cells across | 34 to 37 | +25.7 %, +28.0 % | -45 %, +32 %, not sound |
| one layer of prisms, then tetrahedra | 61, 31 | +10.5 %, +16.5 % | not run |
| 22 layers of prisms from y+ 1, then tetrahedra | 1 | +0.1 %, +1.0 % | |

The 16-cell rows with tetrahedra were still moving by 6e-3 at the end.

## Design

Rule **SV330**, severity warning, category `solver`, path `turbulence.model`, no fix. It needs the mesh and the start state, and is shown where SV315 is: `rcfd check`, the start of a run, `validate_case`. It speaks when all of these hold:

1. **The model uses a wall function:** `k_omega_sst` with `wall_omega = "automatic"`; `k_epsilon` with `wall_function` other than `enhanced`; `spalart_allmaras` with `sa.wall_mode` other than `resolved`.
2. **`solver.convection = "linear_upwind"`**, and the solver is one that takes `point_neighbours` (constant density, no VOF, no overset, no solids). Nothing else was measured.
3. **The cells at a wall, over at least a quarter of its area,** are tetrahedra, or are others with a tetrahedron behind them. Behind means: across the face of the cell that lies most opposite to the wall.
4. **The wall function acts there.** y+ is not known before the run. It is estimated as `U y / (20 nu)`, `U` the largest speed of the start state and its boundary values, `y` the mean distance of those cell centres from the wall. The friction speed is taken as `U / 20`: in the logarithmic layer the speed is 15 to 25 friction speeds. The rule speaks from **11.5**, where the viscous and the logarithmic law meet. Without any speed in the start state it is silent.

Text for tetrahedra at the wall (the second sentence depends on the key):

> the cells at the wall {walls} are tetrahedra and the wall function acts there (y+ about {n}), so the speed of the flow itself can be wrong. In a straight test channel the mean speed came out 10 to 28 percent too high with solver.linear_upwind_gradient = "point_neighbours" [key off: , and without that key no run was sound]. Put layers of prisms on the wall from y+ 1: there it was within 1 percent. A single layer at y+ 30 to 60 is not enough (10 to 17 percent)

For a single layer:

> one layer of cells lies between the wall {walls} and tetrahedra, and the wall function acts there (y+ about {n}), so the speed of the flow itself can be wrong. In a straight test channel the mean speed came out 10 to 17 percent too high with solver.linear_upwind_gradient = "point_neighbours" [key off: ; without that key it was not tried]. Put more layers on the wall, from y+ 1: there it was within 1 percent

**Beside SV320.** Both can speak of one case, and each keeps its own subject: SV320 that the run may not settle, and the key for it; SV330 that the key does not make the speed right. SV330 does not explain the key again. The text of SV320 is held by existing tests and is not touched.

`turbulence.omega_face_value` (F-1760) is not named, since it is not on main. When it is, a sentence can follow.

## When it is right, and when it is silent although it should speak

**It can speak where nothing is wrong:** where the largest speed is far above that along the named wall (a jet, a fan), so that y+ is overestimated; and in flows that hang little on wall friction. 10 to 28 percent is from one channel and no estimate for another shape.

**It is silent although the error may be there:**

- the start state has no speed, as in a flow driven by a pressure difference or by a force from rest;
- two or more coarse layers of prisms with tetrahedra behind them: not measured;
- triangles in a plane case: those cells are prisms, not tetrahedra. Not measured;
- polyhedra cut from tetrahedra, and pyramids at the wall: not measured;
- other schemes for the velocity, density that varies, VOF;
- less than a quarter of a wall covered; y+ between 5 and 11.5, where the wall function acts in part;
- `plugin` models.

## Checks

`crates/rcfd-api/tests/tetrahedra_wall_f1792.rs`. The meshes are made by the test: a box cut into prisms, whose upper part is cut into tetrahedra, with a chosen number of layers of prisms and chosen heights.

| Row | Check | Limit | Source of the limit | Margin | Kind |
|---|---|---|---|---|---|
| T1 | tetrahedra at the wall, k-omega SST, y+ about 60: one warning, names the wall and both keys' values, says "10 to 28 percent" and "straight test channel"; with `point_neighbours` set it stays and the part about the missing key goes | exact | the design | | code verification (behaviour) |
| T2 | one layer of prisms, tetrahedra behind: the second text | exact | the design | | code verification (behaviour) |
| T3 | silent: laminar; `wall_omega = "low_re"`; `k_epsilon` with `enhanced`; `spalart_allmaras` with `resolved`; y+ about 1 by the viscosity; two and more layers; bricks; `convection = "upwind"`; no speed at the start | exact | the coordinator's conditions and the design | | code verification (behaviour) |
| T4 | speaks for `k_epsilon` with the standard function and for `spalart_allmaras` at their defaults | exact | the design | | code verification (behaviour) |
| T5 | SV320 keeps its text and is found beside SV330 when the key is off, and SV330 alone when it is on | exact | the design | | code verification (behaviour) |
| T6 | existing tests and goldens | none changes | rule 3 | | unchanged default output |

**Planted fault:** the level 11.5 of y+ is set to 0. T3 must fail, on the row y+ about 1.

**Outcome:** done when all rows hold. If an existing test or golden changes, it is named and not edited, and the item waits.
