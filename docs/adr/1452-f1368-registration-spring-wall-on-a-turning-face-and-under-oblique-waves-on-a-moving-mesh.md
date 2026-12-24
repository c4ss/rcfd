# ADR 1452: F-1368 registration: the mass-spring-damper wall on a turning face and under oblique waves on a moving mesh

Status: **REGISTERED 2026-12-24, written before any code of F-1368 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Brief: `docs/adr/briefs/f1368-spring-wall-turning-face.md`. Rules: `docs/process/agent-rules.md`, version 7. Deps: F-1354 (ADR 1432). Written by Claude Opus 5.6 (`claude-opus-5-6`). Branch `f1368-spring-wall-turning-face` from de68088c0, scratch folder `E:/projects/cfd/w49i-work/f1368-scratch`.

Size (agent): done; 0; 1; 0; 152455

Acceptance (the follow-up of ADR 1432): "a mass-spring-damper wall with wall_frame = "mesh" on a mesh that turns is checked against a closed form or a stated reference, with the term m W^2 xi either built or its size bounded in the ADR; the reflection of an oblique plane wave from the wall on a mesh that moves with the gas is compared with the run at rest; a case without the keys keeps hash, text and results; every limit is registered in the ADR before the run."

## Derivation

- **DR1, the plate on a turning face.** The plate slides along the outward normal `n(t)` of its face; its guide carries the sideways force. Its position is `x_f + xi n`, with `x_f` the face centre. Since `n . n' = 0` and `n . n'' = -|n'|^2`, the lab acceleration along `n` is `n . a_f + xi'' - W^2 xi` with `W = |n'|`, the rate at which the face turns. So `m (dv/dt + n . a_f - W^2 xi) + r v + k xi = p_face - p`. ADR 1432 DR1 lacks the term `m W^2 xi`. The normal velocity of the plate in the lab is still `w_n + v`, because `xi n'` is tangential, so ADR 1432 DR2 stays.
- **DR2, the normal of the jump.** The face velocity jumps between two steps, at the time `t_n`. The plate slides along the normal it has then, `n(t_n)`, that of the mesh before the step. The code of ADR 1432 projects on the normal after the step. For a face that turns this leaves out `dt W (t . a_f)` of the acceleration, with `t` the tangent: an error of first order in the step, nonzero for a face centre beside the foot of the axis. With `n(t_n)` the jumps are the trapezoidal sum of `n . a_f`, of second order. On a mesh that translates the two normals are the same.
- **DR3, the rate.** `W^2 = |n_new - n_old|^2 / dt^2` per face, one value per step, of second order. A mesh that translates has `W` of the size of rounding, about `(1e-15/dt)^2`. A wall with `m = 0` has no such term.
- **DR4, the start.** In the first moving step the plate has the velocity of its face over that step (ADR 1432 DR3). Relative to the continuous motion it starts with `v_0 = n(0) . ((x_1 - x_0)/dt - x_f'(0))`. The references below start with this `v_0`.
- **DR5, stability.** The term lowers the stiffness to `k - m W^2`, so the step limit of ADR 0243 DR5 stays on the safe side. A wall with `W^2 > k/m` runs away from its face; that is the physics of the model, not an error.

## Design

- **D1.** Build the term (DR1) and take the normal before the step (DR2), both in the ALE step with an attached wall. No new key. Results of a case with `wall_frame = "mesh"` on a mesh that turns change; on a mesh that translates they change by rounding only; every other case keeps its bits.
- **D2, the warning.** Yes. A matched layer has one fixed `normal` (ADR 0265 L3), so on a rotating mesh it is not matched, nothing in the run says so, and the plain form is there and was checked on a rotating mesh (ADR 0344 RR). A new set-up rule **SV312**, a warning at `boundaries.<patch>.sponge_form` with the fix `plain`, from the case alone: compressible, `[dynamic_mesh]` enabled, `sponge_form = "matched"`, a `rotation_angle_expression` that is not empty and not a number, and the layer turns: `deformation = "rigid"`, or `smoothing` with the patch among `moving_patches`. It is not an error, because a small angle can be acceptable. SV310 and SV311 are taken. Taken on the maintainer's standing instruction of 2026-11-11 (take the recommendation).

## Set-ups

Common: gamma 1.4, density 1, pressure `p0 = 1/1.4`, so `c = rho c = 1`; solver defaults (RK3).

- **A**, the plate in the guide (library). 6 x 6 cells on the square of side 0.1 about the origin; the mesh turns about the origin by `theta(t)`; the gas starts in the solid rotation of `theta'(0)`; walls at `xmin` and `xmax`, slip at `ymin` and `ymax`. The mass 1e12 makes the gas pressure nothing.
  - A1: `theta = t`, no spring or damper, 500 steps of 2e-3. A bead on a turning rod: `xi = a (cosh t - 1) + v_0 sinh t`, `a = 0.05`, `v_0 = a (cos dt - 1)/dt`, the same on all faces.
  - A2: `theta = 0.4 (1 - cos 2t)`, `k/m = 25`, `r/m = 1`, 1500 steps of 2e-3. Reference: `xi'' = theta'^2 (xi + a) + s theta'' y - (r xi' + k xi)/m`, with `s` = 1 at `xmax` and -1 at `xmin` and `y` the ordinate of the face centre at the start, integrated by the classical Runge-Kutta method with the same step in the test.
  - Measure of both: the largest difference over all faces and steps over the largest `|xi|` of the reference.
- **S**, a turning vessel (library). 160 x 80 cells on 1 x 0.5 about the origin, turning at `W = 0.5`. The gas starts in solid rotation, `c^2 = 1 + 0.2 W^2 r^2`, isentropic, which stays. Walls at `xmin` and `xmax`: `p = p0`, `m = 20`, `k = 25`, `r = 1`, started at the equilibrium `xi = (p_gas - p0 + m W^2 0.5)/(k - m W^2)` with `p_gas` at the face centre; to t = 8. Measure: largest relative difference from it at the end; and the mean `|p - p_gas|/p0` over the cells.
- **G2** (library). 60 x 40 cells on 1.2 x 0.8, a round pulse of width 0.1 and amplitude `1e-3 p0` at (0.8, 0.3); `xmin` fixed ambient, `xmax` a wall (`r` 0.5, `m` 0.1, `k` 5), slip sides; at rest with `step`, and with mesh and gas moving at (0.2, 0.1, 0) with `step_ale`; the same steps, to t = 1. Euler, RK2, RK3. Compared as G of ADR 1432.
- **O**, the oblique wave, from a case. Set-up O30 of ADR 1429 (wall M of ADR 0243 at 30 degrees, by the first transverse mode of a duct of height 0.625, length 8, `k = 2 pi/0.625`) on 512 x 40 cells. Run 1 at rest. Run 2 with mesh and gas moving at (0.1, 0.05), `xmin` fixed at the moving ambient state, `wall_frame = "mesh"`, `time_step = "mesh_speed"`. The fit is that of O30, at cells that move with the mesh.
- **C**, a case against the library by hand: 40 x 20 cells on 1 x 0.5, `deformation = "rigid"`, `rotation_angle_expression = "0.4 * sin(t / 1 [s])"` about the origin, gas at rest with a round pulse, `xmin` fixed ambient, `xmax` wall M with `wall_frame = "mesh"`, 100 steps.

## Checks

`crates/rcfd-fv/tests/msd_wall_turning_f1368.rs` (rows A, S, G2) and `crates/rcfd-api/tests/spring_wall_turning_f1368.rs` (rows O, C, V). Each is run once.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| A1 bead on a turning rod | `<= 1e-3` | [tolerances.md](../process/tolerances.md), closed form of the continuum | 1e-6 | 1000 | code verification |
| A1n A1 against the form without `W^2 xi`, `a t^2/2 + v_0 t` | `>= 2e-2` | negative control of A1 | 0.08 | 4 | code verification (negative control) |
| A2 rate that changes, faces beside the axis, spring and damper | `<= 1e-3` | the same row; reference of fourth order | 1e-5 | 100 | code verification |
| A3 observed order of A2 from steps of 4e-3 and 2e-3 | within 0.5 of 2 | tolerances.md, observed order | 2.0 | | solution verification |
| S displacement at the end | `<= 1e-3` | closed form of the continuum | 2e-4 (pressure of the cell centre taken at the face) | 5 | code verification |
| Sp mean pressure at the end | `<= 1e-3` | the same | 2e-4 | 5 | code verification |
| Sn S against the equilibrium without the term, denominator `k` | `>= 2e-2` | negative control of S | 0.25 | 12 | code verification (negative control) |
| G2 three schemes | `<= 1e-12` | tolerances.md, two routes, only rounding | 3e-13 | 3 | code verification |
| O run 2 against run 1: magnitude; phase | `<= 1e-3`; `<= 1e-3` rad | acceptance; tolerances.md, continuum (as Q2 of ADR 1432) | 1e-6 | 1000 | code verification |
| O2 each run against the closed form of ADR 0243 at 30 degrees (0.783381, -1.092212 rad): magnitude; phase | `<= 5e-2`; `<= 5e-2` rad | O30 of ADR 1429 | 1e-2; 4e-3 | 5; 12 | code verification |
| On run 2 against normal incidence: phase | `>= 0.1` rad | O30n of ADR 1429 | 0.2 | 2 | code verification (negative control) |
| C largest difference of a conserved variable over its ambient scale | `<= 1e-12` | two routes, only rounding | 1e-14 | 100 | code verification |
| V SV312: matched with `mesh` and with `mesh_lab_memory` on a rigid rotation, and with `smoothing` where the patch moves: one warning at the key with the fix; plain, a translation, an angle that is empty or a number, `smoothing` with another moving patch, no motion: none | as stated | D2 | as stated | exact | code verification |
| X existing tests, unedited, as row X of ADR 1432 and the files that read set-up rules | 0 failed | rules 3, 7 | 0 | exact | unchanged default output |
| Z as row Z of ADR 1432 | clean | rules 7, 9 | clean | exact | code verification |

O is a heavy record (ignored, run once) if it takes more than two minutes.

### Mutations

- MU1 the term `W^2 xi` left out: A1, A2, S. Committed as `msd_wall_turning_f1368.mutation.patch`.
- MU2 the jump on the normal after the step: A3, perhaps A2.
- MU3 the sign of the term: A1, S.
- MU4 SV312 without its test of the rotation: V. Committed as `spring_wall_turning_f1368.mutation.patch`.

## Decision rule

**done** when every row is met in its one run and every mutation is caught; otherwise partial, the missed row an ignored `*_known_miss` record with its limit.

## Not covered

The sideways force of the guide and the friction it could cause; a plate that is large against its cell or carries its own rotary inertia; sound from or onto a turning wall against a reference (S is steady, A has no gas load); oblique waves on a wall that moves relative to the gas; three dimensions; a matched layer built for rotation; measured cases.

## Sources

DR1 to DR5 from Newton's law; the bead on a turning rod and the gas in solid rotation are textbook closed forms. ADR 0243, 0344, 1429 and 1432 read in the repository. No vendor code or documentation was used.

## Open questions for the maintainer

None before the runs.
