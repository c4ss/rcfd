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
