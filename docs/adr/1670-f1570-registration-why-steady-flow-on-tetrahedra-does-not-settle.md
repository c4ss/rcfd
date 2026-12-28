# ADR 1670: F-1570 registration: why steady flow on tetrahedra does not settle

Status: **REGISTERED 2026-12-27, written before any code of F-1570 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1570-tetrahedra-settling.md` ([the brief](briefs/f1570-tetrahedra-settling.md), with the acceptance). Rules: `docs/process/agent-rules.md`, version 10.

Size (agent): partial; 0; 2; 1; 400000

## What was seen

One run, read and not repeated: a free shape at Re 100 (nu 0.01, speed and length 1), 72 289 tetrahedra from Gmsh, steepest face 65.3 degrees, `simplec` with `linear_upwind`, all else at its default, 400 iterations.

- The velocity residual falls to 0.024 to 0.03 and bursts to 0.42, at iterations 100, 200, 230 and 380. The pressure residual and the continuity error rise with it. The drag stays within about 1 percent between bursts and leaves by up to 6 percent in them.
- In the growth before a burst (iterations 185 to 200) and at 340 to 380 the velocity residual moves up and down with a period of two iterations (correlation of its steps -0.59 at lag 1, +0.55 at lag 2). In the quiet phases it does not. So the period of two of ADR 0084 is present at times, and does not explain the quiet phase, which stands at 0.03 and not at zero.
- The notice of ADR 1421 (a pressure that swings) did not speak.

## What was read

- `iterate` in `crates/rcfd-fv/src/simple.rs`, `least_squares_partner` and `node_green_gauss` in `gradient.rs`. The face value of `linear_upwind` is the upwind cell value plus the cell gradient times the way to the face; the gradient is a least-squares fit to the cells across the faces, four on a tetrahedron. The part beyond upwind is on the right-hand side, from the last iterate. With `non_orthogonal_correctors = 0`, the default, the pressure equation has no non-orthogonal part.
- [ADR 0084](0084-wave37a-sheared-mesh-simplec-linearisation.md): on sheared meshes `simplec` has a pressure mode of period two, because cell velocity and face flux are corrected differently; `velocity_correction = "face_flux"` removes it and keeps the converged solution. [ADR 0198](0198-f285-registration-default-steady-kernel-on-the-warped-mesh-w.md): the deferred non-orthogonal part of the pressure can grow; solving it implicitly cures that. [ADR 1403](1403-f1331-registration-the-velocity-residual-that-stands-still-beside-a-symmetry-plane.md): the residual that stood still beside a symmetry plane; its cure is the default since. ADR 1580: open boundaries with `simplec`.
- F. Haider, J.-P. Croisille, B. Courbet, "Stability analysis of the cell centered finite-volume MUSCL method on unstructured grids", Numerische Mathematik 113 (2009), author's copy of 27 March 2009, Section 4.5, items 3 and 7, and Table 4.3: for linear advection with a gradient fitted to the cells across the faces, three of four meshes of tetrahedra give growing modes (spectral abscissa 1.65, 5.77, 7.53). Upwind is stable on every mesh (abstract). On deformed cartesian meshes the same fit is stable, and with the second neighbourhood (cells one step further) the modes are gone on tetrahedra. It treats pure advection; whether the viscosity here is enough to hold these modes is not known.

By hand: with cells of 0.13 to 0.5 behind the body, speed 1 and nu 0.01 the cell Reynolds number is 13 to 50, so convection rules there.

## The cases

| Name | Shape | Cells (made here with Gmsh 4.15.2) | Steepest face |
|---|---|---|---|
| S1, S2, S3 | sphere of diameter 1, box 20 x 10 x 10 (blocked: 0.79 %), edge length on the sphere 0.10, 0.07, 0.042 | 17 266, 49 439, 227 112 | 62.5, 67.0, 65.9 degrees |
| X | two crossed ellipsoids with inner edges, box and cell sizes of the run above | 63 174 | 65.3 degrees |

Inlet speed 1, nu 0.01, symmetry on the sides, fixed pressure at the outlet, start from the inlet velocity. The scripts are in `crates/rcfd-api/tests/tetrahedra_f1570/`; the runner makes the meshes. The wake of a sphere is steady at Re 100 (arXiv:2008.03074, of which only the abstract was seen, the paper itself not read: "the steady wake regime (Reynolds number 25 to 285)"); reading 2 below takes a second run in time, `time_upwind`, as its control. Drag: 24/Re (1 + 0.15 Re^0.687) = 1.092, the law in [reference-data.md](../reference-data.md).

`base` = the settings of the run above. **An arm changes one thing.** Arms marked * use a hook of the library that no case file reaches; they are controls, not advice.

## The hypotheses, each with the run that refutes it

A run **removes the fault** if both residuals reach 1e-6 (*settled*), or if the largest residual of the last 100 iterations is at most a tenth of the largest of iterations 301 to 400 (*falling*). Everything else, a stop by the divergence guard included, is *not settling*. Cap 1000 iterations, for `base` 3000.

| | Cause | Refuted if | Arms |
|---|---|---|---|
| H1 | the gradient of `linear_upwind`: four neighbours are too few, and the scheme itself has growing modes | `vertex` does not remove the fault | `vertex`*: the gradient fitted to all cells that share a point with the cell; `node`*: Green-Gauss from point values; `upwind`; `limited` (Barth-Jespersen); `van_leer` |
| H2 | the scheme is sound, but its explicit part lags one iteration | `lag_half` does not remove it | `lag_half`*: that part relaxed by 0.5, same solution |
| H3 | the pressure mode of period two (ADR 0084) | `face_flux` does not remove it | `face_flux` |
| H4 | the non-orthogonal part of the pressure | `implicit` does not remove it | `implicit`*: one corrector, solved implicitly (ADR 0198); `corrector`: one corrector with its compensation |
| H5 | too little relaxation | neither `alpha_u_07` nor `alpha_p_07` removes it | those two: 0.7 for 0.9, 0.7 for 1.0 |
| H6 | the pressure-weighted face flux as `simplec` forms it (Rhie-Chow) | `simple` does not remove it | `simple` (alpha_u 0.7, alpha_p 0.3; `alpha_u_07` is its control); `coupled` |
| H7 | a boundary condition | neither `sides` nor `outlet` removes it | `sides`: the inlet velocity there; `outlet`: `simplec_boundary_compensation` |
| H8 | a few bad cells | `worst_cells` does not remove it | `worst_cells`*: the gradient of the convection is zero in the 1 % of cells with the steepest faces |
| H9 | too few iterations | `base` is not settling at 3000 | `base` |
| H10 | the linear solves are too loose | `tight` does not remove it | `tight`: both relative tolerances 1e-6 for 1e-3 |
| H11 | the flow itself moves | `time` comes to rest | `time`: `piso`, step 0.02, to t = 30; `time_upwind`: the same with `upwind`, on S2 |

`time` rests if the drag moves by less than 0.5 percent, largest less smallest over the mean, over the last 5 time units.

Two more controls: `re10` (nu 0.1) and pairs `face_flux` + `limited`, `face_flux` + `vertex`*, `face_flux` + `upwind`, for a fault with two causes.

Each run prints every 50 iterations the residuals, the drag, the cell that changes most with its place and its steepest face, the share of the change that the 1 percent of cells with the largest change holds, and whether the change turned its sign against the iteration before.

## How each result is read

Read on S2 and on X, each for itself; the cause needs both.

1. `base` settles on S2: the sphere does not show the fault, and the cause is read on X alone and called so. On neither: the set-up is at fault, and an amendment follows.
2. `time` on S2 moves with `linear_upwind` and `time_upwind` rests: the scheme in space is at fault (H1), whatever the arms of the iteration do. Both move: no statement from this row. `time` rests: the scheme in space can hold a steady flow, and the fault lies in the iteration (H2 to H7). `time` on X moves while S2 rests: the free shape has a flow that moves, and then no setting will settle it.
3. The cause is each hypothesis whose arm removes the fault alone. If several do, those that change the iteration only (H2, H3, H5) weigh less than H1 if `time` moves, and more if it rests.
4. **H1 needs all of**: `vertex` and `upwind` remove it, and none of `face_flux`, `implicit`, `simple`, `tight` does. `re10` removing it as well speaks for convection, against H3 and H4, which need none.
5. No arm alone removes it, but a pair does: two causes, both named.
6. None does: the item stays open, with the table and the places printed.

An arm that is not run for lack of time is reported as not run; no conclusion rests on it.

## The second run

After the first is read, an amendment names one set of case keys for the check of the acceptance: the smallest set that removes the fault on S2 and X, taken in this order: keys that keep the converged solution; another scheme of second order; `upwind`. If only arms marked * qualify, the correction becomes an option of its own (a key, off by default), and the amendment registers it.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| A1 | that set on S1, S2, S3: both residuals | `<= 1e-6` within 2000 iterations | acceptance | 300 to 1500 iterations | 1.3 | solution verification |
| A2 | drag coefficient on S3 | within 5 % of 1.092 | acceptance | 2 to 4 % | 1.3 | validation |
| A3 | the same set on X (it had a part in the choice, so it is no hold-out) | `<= 1e-6` within 2000 iterations | acceptance, on another shape | as A1 | 1.3 | solution verification |
| A4 | one message names the setting to change, on `base`; none on the chosen set | yes | acceptance | - | none | code verification |
| A5 | no default, golden or hash changes | `baseline_hashes` passes unedited | rule 3 | - | none | unchanged default output |

## Decision rule

done if the cause is named by the rules above and A1 to A5 are met; partial if the cause is named and one of them is missed; else todo with the findings. Planned mutation: committed with the message or the option of A4, where the code is.

## Not covered

Turbulence, wall layers of prisms, runs in time beyond the control, variable density, other codes. A changed default is only proposed.

## Open questions for the maintainer

None yet. If the cause is a default (scheme, limiter or gradient), a changed default will be asked here.

## Amendment 1 (2026-12-27): the study as built, and the order of its arms

Written before any run. No limit is changed. The study is the ignored test `crates/rcfd-api/tests/tetrahedra_settling_f1570.rs`. `vertex` keeps the weights of the kernel's own fit (one over the distance squared), so the number of neighbours is all it changes; a plain test checks that fit on a linear field.

Run 1 is one hosted job, 90 minutes, four arms at a time on one thread each, in this order until 78 minutes have passed: `time`, `base` on S2 and X; `vertex`, `upwind`, `face_flux` on both; `implicit`, `lag_half` on S2; `limited` on both; `alpha_u_07`, `alpha_p_07`, `simple`, `sides`, `outlet`, `tight`, `worst_cells`, `re10` on S2; `face_flux+vertex` on both; `time_upwind`, `face_flux+limited`, `face_flux+upwind`, `corrector`, `van_leer`, `node` on S2; `lag_half`, `implicit`, `alpha_u_07`, `simple` on X; `coupled` on S2; `base`, `vertex` on S1. An arm that the clock cuts off below 500 iterations is "not readable" and counts as not run.

An arm of the iteration that removes the fault on S2 and was not run on X is run on X in run 2, before a cause is named.

## Addendum 1 (2026-12-27): run 1, and the cause

Run 52144927329 (`ubuntu-24.04`, 27 minutes): all 37 arms ran. The runner's meshes have 17 145 (S1), 49 121 (S2) and 63 173 (X) cells, slightly other counts than made here.

**The cause is H1.** `linear_upwind` fits its gradient to the cells across the faces, four on a tetrahedron, and that is too few: the convection makes waves grow. Take the gradient from all cells that share a point, change nothing else, and the runs settle in about 155 iterations. No setting of the iteration helps.

| Arm | S2 | X |
|---|---|---|
| `base` | **runs away** at 310 (S1: at 533) | **does not settle** in 3000 iterations, 0.090 at the end |
| `vertex`* | settled, 156 (S1: 152) | settled, 157 |
| `node`* | settled, 157 | not run |
| `upwind` | settled, 145 | settled, 144 |
| `limited` | not settling, stands at 7.3e-4 | not settling, 8.3e-5 at the end |
| `van_leer` | not settling, stands at 1.2e-5 | not run |
| `lag_half`* (H2) | runs away, 397 | runs away, 960 |
| `face_flux` (H3) | runs away, 502 | not settling |
| `implicit`* (H4) | runs away, 28 | runs away, 25 |
| `corrector` (H4) | runs away, 208 | not run |
| `alpha_u_07`; `alpha_p_07` (H5) | run away, 395; 331 | not settling; not run |
| `simple`; `coupled` (H6) | run away, 356; 132 | not settling; not run |
| `sides`; `outlet` (H7) | run away, 262; 370 | not run |
| `worst_cells`* (H8) | runs away, 393 | not run |
| `tight` (H10) | runs away, 398 | not run |
| `re10` | settled, 238 | not run |
| `face_flux` + `vertex`*; + `upwind`; + `limited` | settled, 159; settled, 147; not settling | settled, 160; not run; not run |
| `time` (H11) | **not finite at t = 15.3** | **moves**, 18.4 % |
| `time_upwind` | rests, 0.0001 % | not run |

By the reading rules:

- Rule 4 is met in all parts, on S2 and on X: `vertex` and `upwind` remove the fault; `face_flux`, `implicit`, `simple` and `tight` do not (`tight` ran on S2 only). `re10` settles, which speaks for convection.
- H2 to H8 and H10 are refuted by their arms on S2; H9 by `base` on both.
- Rule 2, by the letter, is not decided: `time` on S2 did not end, so it is "not readable" and not "moves". What it did is stronger: the scheme runs away in time as well, with another algorithm, while `upwind` rests.
- **H11 is not refuted on X by its own arm.** `time` moves there, with the scheme that is at fault, so it says nothing about the flow. Whether the flow around X rests needs a run in time with the better gradient, which `piso` cannot take today. The steady runs settle on one flow; that alone does not prove it stable.
- The pair with `face_flux` brings nothing over `vertex` alone. The period of two seen in the first run was not a second cause here.
- The place fits: the cell that changes most lies in the coarse cells beside and before the body and in the wake, not at the body, and its steepest face is ordinary (21 to 58 degrees).

**What an author can set today**: `upwind`, which settles and is wrong by much (below). `limited` stops the runaway and does not reach 1e-6; its drag is that of `vertex` within 1.1 % (S2) and 0.4 % (X).

| Drag coefficient | S1 | S2 | X (same reference area) |
|---|---|---|---|
| `vertex`* | 1.265 | 1.228 | 0.668 |
| `node`* | not run | 1.219 | not run |
| `limited` (not settled) | not run | 1.214 | 0.665 |
| `upwind` | not run | 1.503 | 0.790 |

**A2 is in danger.** On S2 `vertex` is 12.4 % above 1.092 and `upwind` 37.6 %. The step from S1 to S2 points to 1.19 to 1.20 on S3, 9 to 10 % above, where 5 % is the limit.

## Amendment 2 (2026-12-27): run 2

Written after run 1 and before run 2. No limit is changed.

**The set for A1 to A3.** By the registered order the only case key that removes the fault is `upwind`. It is run as the rule says, and A2 is expected to be missed by far. So the correction is needed as an option: a key, off by default, that gives `linear_upwind` the gradient of `vertex`. Its name, its code and a test that the key gives the bits of the hook come in the pull request. Run 2 judges A1 to A3 for `vertex` through the hook; with the reservation that the acceptance asks for a case file, so they count only when that test passes.

**Why the drag is high.** Three candidates, each with its arm, beside `vertex`; printed, no limits, since none is the acceptance:

| | Cause | Arm | Reading |
|---|---|---|---|
| D1 | the cells are too coarse | S4: edge length 0.03, about 600 000 cells | the drag goes on falling towards 1.092; the three finest meshes give the order |
| D2 | the centre of a wall tetrahedron is not on the normal of its wall face, so the reported friction is off ([ADR 1583](1583-f1447-registration-the-wall-shear-of-skewed-wall-cells.md)) | `wall_offset`: `wall_loads.cell_offset = "corrected"` | the flow keeps its iterations, the drag falls |
| D3 | the pressure equation lacks its non-orthogonal part (no corrector, the default) | `corrector` | the drag moves; it may also run away, as `corrector` did with the old gradient |

**A2 is judged on `vertex` alone on S3**, not on the best of these arms. If it misses and D2 or D3 brings the drag within 5 % on S3, that is reported as a diagnosis with its cause.

Arms of run 2, cap 2000, one job, 90 minutes: `vertex`, `upwind`, `vertex+wall_offset`, `vertex+corrector`, `vertex+wall_offset+corrector` on S3; `upwind` on S1; the three `vertex+` arms on S2; `node` on X; `vertex` and `vertex+wall_offset` on S4. S2 and X with `vertex` and `upwind` stand from run 1. This is the last of the two runs of the study.

## Amendment 3 (2026-12-27): the key, first part, steady `simple` and `simplec`

Written before any code of the key and before run 2 was read. No limit is changed.

**The key**: `solver.linear_upwind_gradient`, `face_neighbours` (default, today's fit) or `point_neighbours`. It stands beside `solver.linear_upwind_limiter`. No existing key fits: `periodic_gradient` chooses the point of a periodic face, `gradient_face_correction` and its companions act on the diffusion only.

**What it does.** Wherever an equation takes `linear_upwind`, the gradient of the extrapolation is fitted to all cells that share a point with the cell, and to the cell's own boundary faces, with the weights of today's fit (one over the distance squared). Two rules the study's hook did not have:

- A cell counts at a point only if it is reached from the fitted cell through faces that hold the point. So the fit does not look through a thin wall between two cells.
- With `periodic_gradient = "partner_cell"` a periodic face gives the partner cell, as in today's fit.

**What it leaves**: the gradient in the diffusion terms, of the pressure, of the strain and of the sources of the turbulence model. The limiter takes the new gradient; the smallest and largest neighbour values that bound it stay those across the faces.

**Order.** First the plain path: `simple` and `simplec`, constant density, momentum and the quantities of the turbulence model, with and without the limiter, any number of threads. Every other algorithm refuses the key until it is served. The other algorithms, the moving mesh, the full list of refusals, the warning before the run and the arms of run 3 are registered in the next amendment.

**Checks** (`crates/rcfd-fv/tests/linear_upwind_gradient_f1570.rs`, tetrahedra from a box):

| | Check | Limit |
|---|---|---|
| K1 | a linear field is met in every cell, the ones at walls included | 1e-10 of its slope |
| K2 | one thread and four give the same bits, on a mesh above the size where work is shared | equal |
| K3 | the key's gradient is the study's `vertex` on a mesh without thin walls | 1e-10 relative; the sums are formed in another order, so not bits |
| K4 | without the key every recorded hash stays | equal, by the existing tests |
| K5 | cells on the two sides of a thin wall do not see each other through it | none in the fit |

**Planned mutation**: the fit takes the cells across the faces only; K3 must fail.

**A trial outside this ADR.** The coordinator builds the first commit of the key and runs copies of a user's port cases with it (`simplec`, k-omega SST, limited `linear_upwind`, tetrahedra). That is a diagnosis for the user and no check of this ADR. No limit and no choice registered here is changed because of it.

## Amendment 4 (2026-12-27): the key, second part; the warning; run 3

Written before the code of this part, with run 2 going on and unread. No limit is changed. The trial of amendment 3 has not reported either.

**Served**: `simple`, `simplec`, `coupled`, `piso` and `pimple` (the fractional step included) with constant density: momentum, the quantities of the turbulence model, temperature, scalars and species, each where its own scheme is `linear_upwind`. A moving mesh (`dynamic_mesh`, layers, sliding, co-simulation) hands the choice on: the matrix of the fit is formed anew from the moved cells, the list of neighbours too where the connection of the cells changes. A step onto a geometry that lost the choice is an error, not a silent return to the narrow fit.

**Refused at the key**:

| With | Why |
|---|---|
| `compressible`, variable density, VOF, `mesh.overset`, mesh adaptation | their equations form their own gradients and are not connected |
| `solids` | the fit would reach across the surface of a solid |
| `periodic_scheme = "internal"`, `mesh.sliding.sector_as_annulus` | there one gradient serves the convection and the diffusion of the seam, by [ADR 1544](1544-f1411-registration-a-key-for-the-scheme-at-periodic-faces.md) |
| no quantity with `linear_upwind` | it would change nothing |

A periodic face otherwise gives the fit its face value, as today; a cell at the seam does not see the cells that only share a point across it. A symmetry face gives its boundary value, as today.

**The warning SV320**, before the run: at least half of the cells are tetrahedra, `solver.convection = "linear_upwind"`, the key is off and would be accepted. It names the key and gives it as the fix. Half is a judgement: the study has meshes of tetrahedra only.

**The limiter.** Its bounds are the values across the faces. On a tetrahedron the field at a face centre can lie outside those four or five values even when it is linear, so the limiter acts in smooth flow too. I expect `point_neighbours` with the limiter to stand below today's level and above 1e-6.

**More checks**:

| | Check | Limit |
|---|---|---|
| K6 | after a move of the mesh the fit meets a linear field on the moved cells, and equals one formed from scratch | 1e-10; bits |
| K7 | the key changes the momentum of `simplec`, `coupled`, `piso` and the fractional step on tetrahedra, and the temperature | differs from the run without it |
| K8 | each refusal of the table that a small case can state; SV320 comes on tetrahedra, not on bricks, and not with the key | exact |

**Run 3**, for the key and not for the study: one job, 90 minutes. New shape `bend.geo`: half of a round duct of diameter 1 with a bend of 90 degrees, symmetry plane, walls, pressure outlet, Reynolds number 50 000, k-omega SST with wall functions, `alpha_u` 0.8; mesh B.

| Arms | Expected | Limit |
|---|---|---|
| `point` on S2 and X | as `vertex` in run 1 | settled; drag within 0.01 % of `vertex` |
| `point` on B | settled | settled within 2000 iterations |
| `base`, `limited` on B | runs away or stands; stands near 1e-3 | printed |
| `point+limited` on S2, X and B | stands between 1e-6 and 1e-4 | printed |
| `point_bounds`* on S2 and B: the limiter with its bounds from the point neighbours too | stands lower than `point+limited`; it may settle | printed |
| `turb_lu` (k and omega with `linear_upwind`) with `limited`, `point`, `point+limited` on B | as without it | printed |
| `coupled+point` on S2 | settled | printed |
| `time+point` on S2 and X | rests; decides H11 on X | reading rule for `time` |
| cost: `base` and `point`, 100 iterations on S2, alone on the machine, one thread and four; bytes of the fit per cell | 10 to 20 % more time; about 350 bytes | printed |

If `point+limited` stands on B, the answer to the user is `point` without the limiter, and wide bounds for the limiter are proposed as an item of their own when `point_bounds` settles.

## Amendment 5 (2026-12-27): the text of SV320, and what the bend also prints

Written before run 3. No limit is changed.

- **The text of SV320 is not final.** Its last sentence must say what run 3 shows. If `point+limited` stands and only `point` settles, it tells the user to leave the limiter out as well, together with what that costs by the next point.
- **Overshoot.** Without the limiter `linear_upwind` can go past the values around a cell. Every arm prints at its end the least and the greatest speed and the place of the greatest, and the least k and omega. On B they are read for `point`, `point+limited` and `point_bounds` against `upwind`, which cannot overshoot by itself and is added there for that. Printed, no limits: how much overshoot a user accepts is not a matter of this record.
- **Order**: the arms on B first, then S2 and X, then the cost.
- Run 2 goes on: its arms (S3, S4, the drag) are not in run 3.

## Addendum 2 (2026-12-27): run 2, the acceptance through the hook, and the drag

Run 52158262474 (`ubuntu-24.04`, 42 minutes): all 12 arms ran, and all settled. S3 has 226 283 cells, S4 619 220.

| Drag coefficient (against 1.092); iterations | S1 | S2 | S3 | S4 |
|---|---|---|---|---|
| `vertex`* | 1.265 (+15.9 %); 152 | 1.228 (+12.4 %); 156 | **1.192 (+9.2 %)**; 245 | 1.179 (+8.0 %); 388 |
| `vertex`* + `wall_offset` | not run | 1.176 (+7.7 %); 156 | 1.154 (+5.6 %); 245 | 1.146 (+4.9 %); 388 |
| `vertex`* + `corrector` | not run | 1.233 (+12.9 %); 166 | 1.197 (+9.6 %); 247 | not run |
| `vertex`* + both | not run | 1.180 (+8.0 %); 166 | 1.157 (+5.9 %); 247 | not run |
| `upwind` | 1.587 (+45.4 %); 144 | 1.503 (+37.6 %); 145 | 1.387 (+27.0 %); 207 | not run |

S1 and S2 of `vertex` and S2 of `upwind` are from run 1. `node` on X settled in 157 iterations, drag 0.667 (`vertex`: 0.668).

| Id | Limit | Measured, `vertex`* | Met |
|---|---|---|---|
| A1 | both residuals `<= 1e-6` within 2000 iterations on S1, S2, S3 | 152, 156, 245 iterations | yes, through the hook |
| A2 | drag on S3 within 5 % of 1.092 | +9.2 % | **missed** |
| A3 | as A1 on X | 157 iterations | yes, through the hook |
| A4, A5 | the message; the hashes | not in this run | open |

A1 and A3 count only when the key is shown to do the same as the hook (amendment 2): K3 and run 3. `upwind`, the only choice among the old keys, meets A1 and A3 and misses A2 by far (+27.0 %).

**Why the drag is high**, by the readings of amendment 2:

- **D1, the cells: a part.** The drag falls on every step. S2, S3 and S4 give an order of 1.33 and a limit of 1.155, which is still 5.8 % above 1.092. So finer cells alone would not bring A2 within its limit; the limit is an extrapolation from three meshes.
- **D2, the friction at skewed wall cells: a part.** The iterations and the residual stay the same to the last digit, since only the reported force changes, and the drag falls by 4.2 % (S2), 3.2 % (S3) and 2.8 % (S4). S3 stays 5.6 % above, so this does not bring it within 5 % either. S4 is at 4.9 %; it is not the mesh of A2, and that is no pass. The same three meshes give an order of 1.34 and a limit of 1.131, 3.6 % above.
- **D3, the missing non-orthogonal part: no.** It raises the drag by 0.4 %. With the better gradient the corrector does not run away, as it did with the old one.
- About 3.6 % is left without a cause. The box (inlet 6 and sides 5 diameters from the centre) and the accuracy of the drag law itself were not tested.

This was the last run of the study. With A2 missed the decision rule gives **partial**.

## Addendum 3 (2026-12-27): the trial on curved ducts, reported

**Not evidence of this record.** These numbers were measured by the coordinator with a program built from the first commit of the key, on another machine, outside the hosted checks, and are reported here as given. They meet or miss no limit, and no limit or choice above was changed for them. The cases are the ducts of amendment 3: turbulent (k-omega SST, wall functions), 57 000 to 59 000 tetrahedra, `simplec`, `alpha_u` 0.8, 800 iterations; `turbulence.convection` at its default, `upwind`.

| Duct | Settings | Velocity residual at the end | Swing of the inlet pressure, last 100 iterations |
|---|---|---|---|
| P | old gradient, limiter, 350 iterations | 1.0e-3 | 0.627 % |
| P | `point_neighbours`, limiter | 2.9e-4 | 0.047 % |
| P | `point_neighbours`, no limiter (called W below) | 8.0e-5 | 0.016 % |
| P | W, `relax_nut` 0.1 | 8.1e-5 | 0.030 % |
| P | W, `wall_omega_production = "bounded"` | 8.0e-5; the monitors are the same file as without it, so the setting never acted and tests nothing | 0.016 % |
| P | W, `velocity_correction = "face_flux"` | 3.6e-5 | 0.107 % |
| P | W, `face_flux`, `pressure_rel_tol` 1e-5 | 4.8e-5 | 0.033 % |
| P | `upwind` | 2.2e-5 | 0.001 % |
| P | `upwind`, `face_flux` | 3.1e-5 | 0.005 % |
| Q | old gradient, limiter | diverged at 166 | |
| Q | W | diverged; the guard names the pressure mode of steep faces (ADR 0084) | |
| Q | W, `alpha_u` 0.6 | ran away by 77 | |
| Q | W, `face_flux` | 8.3e-5 | 0.009 % |

What they suggest:

- The key lowers the level by about a factor of ten without the limiter, and by three to four with it. It does not bring these runs to 1e-5.
- On Q there is a second fault, the pressure mode of ADR 0084, which `face_flux` removes and less relaxation does not.
- **What holds the residual at 2e-5 to 8e-5 is open.** Neither the scheme of the convection, nor the correction of the velocity, nor the tolerance of the pressure solve, nor the relaxation of the eddy viscosity takes it away. I had named the switch of omega at y+ 5 in wall cells as the likeliest cause, since the eddy viscosity of some cell there goes back and forth from one iteration to the next. `relax_nut` 0.1 made that change about six times smaller and left the velocity residual where it was, which speaks against it. No trial removed the switch itself.
- The flow through P is the same within 0.02 % in all runs with W; with `upwind` it is 1.8 % lower.

**Follow-up, F-1612** (number given by the lead; the text goes into the proposal file of this item):

> Title: Find what keeps the residuals of steady turbulent flow on tetrahedra from reaching their tolerance.
>
> Depends on: F-1570.
>
> Acceptance: A round duct with a bend of 90 degrees and a symmetry plane, k-omega SST with wall functions, Reynolds number 50 000, on two meshes of tetrahedra read from Gmsh files, the finer with at least 150 000 cells, with `linear_upwind_gradient = "point_neighbours"`. If the runs reach 1e-6 there, the case is first changed, in a registered step, until one stands above 1e-5 for 500 iterations. The cause is named by runs that change one thing each: the turbulence held fixed, the switch of omega at y+ 5 removed, the limiting functions of the model frozen, the pressure correction on steep faces, the tolerance of the linear solves, single against double precision where it is used, and a run in time that shows whether the flow itself moves. Each run prints the cell with the largest residual and what changes in it. With the settings or the option that follow, reachable from a case file, both residuals fall below 1e-6 within 3000 iterations on both meshes; if the flow itself moves, the run says so in one message in place of a level without a reason. Existing cases keep every bit; a new default is a question to the maintainer.

## Addendum 4 (2026-12-27): run 3, the key itself, and the state of the item

Run 52160687689 (`ubuntu-24.04`, 33 minutes, code of c2e745614): all 17 arms and the cost ran. Mesh B has 41 946 cells, steepest face 65.8 degrees. The number of B in the column of the drag is the force coefficient the arm prints.

| Arm | Limit | End | Residual | Drag | Met |
|---|---|---|---|---|---|
| `point` on S2 | settled; drag within 0.01 % of `vertex` | settled, 156 | 9.992e-7 | 1.22763 (`vertex` 1.22763) | yes |
| `point` on X | the same | settled, 157 | 9.152e-7 | 0.66775 (`vertex` 0.66775) | yes |
| `point` on B | settled within 2000 | settled, 318 | 2.2e-10 | 1.14136 | yes |
| `base` on B | printed | does not settle; speed up to 10.1 at an inlet speed of 1 | 3.9e-2 | 1.13925 | |
| `limited` on B | printed | stands | 1.9e-3 | 1.12260 | |
| `point+limited` on B | printed | stands; one cell changes sign every iteration | 7.5e-5 | 1.13890 | |
| `point+limited` on S2 | printed | stands | 3.0e-4 | 1.24160 | |
| `point+limited` on X | printed | stands | 1.5e-4 | 0.67294 | |
| `point_bounds`* on B | printed | settled, 318 | 1.4e-9 | 1.14100 | |
| `point_bounds`* on S2 | printed | stands | 6.0e-6 | 1.22789 | |
| `upwind` on B | printed | settled, 305 | 2.6e-10 | 1.16225 | |
| `limited`, `point`, `point+limited`, each with `turb_lu`, on B | printed | **diverged at iteration 3, 4, 4** | | | |
| `coupled+point` on S2 | printed | settled, 101 | 9.9e-7 | 1.26655 | |
| `time+point` on S2 | reading rule for `time` | rests, 0.0012 % | | 1.22428 | |
| `time+point` on X | reading rule for `time` | rests, 0.0000 % | | 0.66617 | |

**Range of the values on B at the end**, no limits:

| | `point` | `point+limited` | `point_bounds`* | `upwind` |
|---|---|---|---|---|
| Greatest speed | 1.369 | 1.356 | 1.371 | 1.340 |
| Least speed | 0.508 | 0.525 | 0.508 | 0.662 |
| Least k | 1.48e-3 | 1.23e-3 | 1.46e-3 | 9.4e-4 |
| Least omega | 1.4545 | 1.4544 | 1.4545 | 1.4545 |

Leaving the limiter out raises the greatest speed by 1.0 % on B (0.4 % on S2, 0.1 % on X). This bend is smooth, without a corner or a strong separation, so it does not show what the limiter saves there.

**Cost**, 100 iterations on S2, whole seconds: one thread 13 s and 16 s, four threads 11 s and 12 s (`base`, `point`), so about 23 % and 9 %. The fit takes 340 (S2), 346 (X) and 313 (B) bytes per cell.

**Where I expected something else:**

- `turb_lu` "as without it": all three diverged, omega at its floor. The arm with the old gradient does it too, so the key is not the cause, but the key does not help either. `turbulence.convection = "linear_upwind"` is not usable on B; why is open.
- `point+limited` between 1e-6 and 1e-4: right on B, too low for S2 and X.
- `point_bounds` settles on B and stands at 6.0e-6 on S2. Amendment 4 proposes wide bounds as an item when it settles; it does on one mesh of two, so the item is proposed with that said.
- `coupled+point` gives a drag 3.2 % above `simplec` with the same gradient. Not explained and not looked into.

**H11 on X**: the run in time rests, so the flow itself does not move there and H11 is refuted on X as well.

**SV320.** The condition of amendment 5 holds: `point+limited` stands on S2, X and B, and `point` settles on all three. The text has to say that the limiter is left out as well, and what that can cost. It does not yet; what it says is not false. The change is proposed to the lead and comes before the merge.

**State of the acceptance:**

| Id | Result |
|---|---|
| A1 | met: through the hook on S1, S2 and S3 (addendum 2); the key itself repeats S2 with the same iterations and drag |
| A2 | **missed**: +9.2 % against 5 % |
| A3 | met with the key: 157 iterations |
| A4 | the message is in the code; its test (K8) has not been seen to run |
| A5 | no golden or hash was edited; `baseline_hashes` has not been seen to run on this branch |
| K1 to K8, the planted fault | not seen to run; they are integration tests, which the job of unit tests leaves out |

**Final status: partial.** The cause is named and A2 is missed. A4, A5 and the K rows still have to pass; a failure there is a fault of the code and is recorded here in a further addendum.

## Addendum 5 (2026-12-27): the sentence of SV320, and the follow-ups

**The sentence of amendment 5 lands one pull request after the key.** Pull request 1537 carries the key and the warning. Run 3 ended when that pull request was already waiting for its checks. Nothing in its text of SV320 was false, only the advice on the limiter was missing, and a new push would have started the checks again. So the lead decided that the sentence, addendum 4 and the proposal file come in the next pull request. Addendum 4 says that the change comes before the merge; that did not happen, for this reason. Between the two merges SV320 names the key and does not say that the limiter still holds the residuals up.

The sentence, now the last of SV320 and in `docs/case-schema.md` too, with a test of its own (`sv320_says_what_the_limiter_costs`):

> With solver.linear_upwind_limiter = "barth_jespersen" the residuals can still stop near 1e-4; "none" lets them fall further, but the speed can overshoot at corners, so check its largest value.

The overshoot at corners is a caution from how the scheme works. No run here has a corner; the bend shows 1.0 %.

**Follow-ups**, in `docs/roadmap/proposals/1670-F-1570.json`:

- **F-1612**, the text of addendum 3 with one question more: why `coupled` gives a drag 3.2 % above `simplec` on S2 with the same gradient. It needs no item of its own yet: both ask what the settled state of a steady run on tetrahedra depends on, and two meshes tell whether the gap closes with the cells.
- **F-1617**, new: k and omega with `linear_upwind` diverge on tetrahedra, with the old gradient too (`turb_lu` in addendum 4).
- Bounds of the limiter from the point neighbours (`point_bounds`), proposed by amendment 4 and addendum 4. It has no number yet.

## Addendum 6 (2026-12-27): finer cells, where the runs no longer settle

**Not evidence of this record**, as in addendum 3: a trial on a user's ducts with a program built from pull request 1537, outside the hosted checks. No limit is met or missed by it and none is changed. The ducts end in an annular opening with a sharp edge, followed by a wide cylinder; turbulent (k-omega SST, wall functions), `simplec`, `alpha_u` 0.8, `linear_upwind` with `point_neighbours` and no limiter, tolerance 1e-5, 600 iterations (700 at 0.75 mm). Two shapes, three cell sizes. The number is the velocity residual at the end:

| | 1.5 mm | 1.0 mm | 0.75 mm |
|---|---|---|---|
| Shape 1 | 3.5e-5, at rest | about 8e-5 and falling, at rest | **3e-3, moves** (442 000 cells) |
| Shape 2 | 3e-4, single wall cells jump, the rest at rest | **1.4e-3, repeats every 83 iterations** (193 000 cells) | **2e-3, moves** (449 000 cells) |

**So "settles" holds for shape 1 up to 1.0 mm and not at 0.75 mm. Shape 2 already moves at 1.0 mm.** No run in the table reached its tolerance of 1e-5. The key removes the runaway; it does not promise a steady state on finer cells.

**At 0.75 mm it is smooth motion, not noise of single cells.** From the states stored every 25 iterations between 400 and 700:

| | Shape 1 | Shape 2 |
|---|---|---|
| Fluctuation of the velocity, rms over the volume | 1.28 m/s of 28.6 | 0.84 m/s of 30.2 |
| Greatest rms in one cell | 12.8 m/s | 11.9 m/s |
| Correlation of the change between neighbours | 0.963 | 0.966 |
| Share of the energy in wall cells, and their share of the volume | 7.7 %, 9.3 % | 6.7 %, 9.3 % |
| Repeats | no clear return | no clear return |
| Inlet pressure, swing in the last 100 iterations | 2.2 % | 0.39 % |

It is strongest behind the sharp edge (in shape 1 also at the cylinder wall below it) and fills the cylinder; the duct before the edge holds about 1 % of the energy. It is tied neither to wall cells nor to steep faces. Averaged from iteration 300 on, the flow rate holds within 0.1 % and the rotation in the cylinder within 4 %.

**Shape 2 at 1.0 mm, looked into further:**

- With `alpha_u` 0.6 the cycle stays, and its period grows from 83 to about 210 iterations; 213 was predicted for a flow that follows the local time step of the relaxation.
- A run in time from the steady state (`pimple`, `bdf2`, time step 5e-5 s, 14 ms, the first 4 ms left out) keeps moving. Inlet pressure swings 0.47 % between 4 and 9 ms and 0.59 % between 9 and 14 ms, the velocity 1.56 m/s rms in the second window, with a return every 0.80 ms. By the reading written before the run (more than 0.1 % and 0.3 m/s, with a return), the flow moves by itself.

There the steady iteration is not the cause: the equations as discretised on that mesh have a moving solution. This does not show that the gas moves so. The time step was not halved, so the period is not confirmed either.

**Open.** Whether the motion at 0.75 mm goes on in time was not tried. That it appears on finer cells because the scheme damps less there is a guess. To tell motion from scheme: a run in time at 0.75 mm, compared with the one at 1.0 mm in period and strength, and one with half the time step.

**Status stays partial**, for A2 as before.

## Addendum 7 (2026-12-28): the ducts in time, and the first checks of pull request 1537

**Shape 2 in time. Not evidence of this record**, as in addendum 6. The readings were written before each run.

| | 1.0 mm, step 5e-5 s | 1.0 mm, step 2.5e-5 s | 0.75 mm, step 3.75e-5 s |
|---|---|---|---|
| Window | 4.4 to 14 ms | 15 to 19 ms | 4.1 to 14.1 ms |
| Velocity, rms of its fluctuation | 1.46 m/s | 1.48 m/s | 1.79 m/s |
| Swing of the inlet pressure | 0.59 % | 0.39 % | 1.6 % |
| Main period of the inlet pressure | 0.80 ms | 0.72 ms | irregular, 1.6 to 2.2 ms and slower; 0.70 ms weaker |

- **The motion goes on in time on both meshes**, so the steady iteration does not make it.
- **Its period is not settled.** Halving the step shortens it by 10 %, on the edge of the limit set (10 %), read as open. On the finer mesh another, irregular motion leads; the limit (15 %) is missed, so by the reading set the motion hangs on the mesh. Its strength stays within the limit (a factor 1.5). Whether the real flow moves is still open.

**Means over iterations against means in time.** The limits set were 0.5 % for the flow coefficient, taken from the inlet pressure at fixed flow, and 4 % for the rotation in the cylinder:

| Steady run | Against | Flow coefficient | Rotation |
|---|---|---|---|
| 1.0 mm, iterations 435 to 600 | step 5e-5 s | -0.09 % | -0.10 % |
| 1.0 mm, iterations 435 to 600 | step 2.5e-5 s | -0.07 % | +0.85 % |
| 0.75 mm, iterations 300 to 700 | step 3.75e-5 s | -0.05 % | +0.52 % |

So for this shape a mean over the iterations gives both numbers as well as a run in time does. One state alone was up to 2.4 % off in the rotation. One shape, two meshes: no general proof.

**The mesh matters more.** From 1.0 to 0.75 mm the flow coefficient of shape 2 falls by 2.5 %, in time and in the steady means alike. It fell by about as much from 1.5 to 1.0 mm, so it has not converged.

**Pull request 1537, checks seen so far**, at df543f191. `baseline_hashes`, K2, K3, K6 and the refusals of K8 pass. **`k8_the_warning_names_the_key` failed**: its control on bricks used a setting `n` that the cavity mesh does not have, so that case did not load. The assertions before that line had passed, on the severity, the fix, the text and two of the three cases without a warning. The fault is in the new test, not in the key; the case is corrected on the follow-up branch and has not run there yet. The other rows and the planted fault are still open.

**Status stays partial.**

## Addendum 8 (2026-12-28): the checks of pull request 1537, and K7

Run 52198688538 at f6c92e81c, on `windows-latest`: every job that checks a planted fault is green, the fault of this item (K3) among them. Three tests failed. Two are not of this record: `p1` and `p3` of `small_fan_start_up_f1454`. The third is **K7**: its seven runs of the momentum passed (the key moves the velocity by 10 to 14 %), and then the case with k-omega SST did not load, since its inlet had no `turbulence_length`. The fault is in the new test.

**With a length given, that case would have compared nothing**: omega runs away at the second step with `turbulence.convection = "linear_upwind"`, with the old gradient too (F-1617). So K7 now reads the turbulence in two places: k after five steps with `k_epsilon`, and omega after one step with `k_omega_sst`. It also stops if a run fails. No limit is changed; the row of K7 names no turbulence model, this is more than it asks.

Before the next hosted run all 28 case texts of the file were loaded and run for one iteration with a program built from commit df543f191: 24 load and run, and the four of K8 are refused as they should be. The same program gives for K7: velocity 10 to 14 %, k 37 %, omega 52 %, temperature 9.7 %, and in the even flow a velocity that stays within 2e-15. That is a check of the set-up and no evidence.

| Id | State |
|---|---|
| A4 | **met**: K8 passes, SV320 comes on tetrahedra and not on the chosen set |
| A5, K4 | **met**: `baseline_hashes` passes unedited |
| K1, K2, K3, K5, K6, K8, the planted fault | **met** |
| K7 | open: corrected here, has not run |

**Status stays partial**: A2 is missed, and K7 has to pass.
