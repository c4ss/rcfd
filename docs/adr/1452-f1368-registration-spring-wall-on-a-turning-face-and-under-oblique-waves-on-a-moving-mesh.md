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

## Addendum 1 (2026-12-24): results

Machine: Windows, release build, two build jobs and two test threads. The rows of the two new test files ran once at cd3dbc5f2; every row of them was met at the first run and there is no amendment. Row X is missed.

| Check | Limit | Measured | Met |
| --- | --- | --- | --- |
| A1 | `<= 1e-3` | `2.75e-8` | yes |
| A1n | `>= 2e-2` | `7.92e-2` | yes |
| A2 | `<= 1e-3` | `9.79e-6` | yes |
| A3 | 2 within 0.5 | 2.014 | yes |
| S | `<= 1e-3` | `3.73e-4` (7640 steps) | yes |
| Sp | `<= 1e-3` | `1.30e-4` | yes |
| Sn | `>= 2e-2` | 0.249 | yes |
| G2 Euler, RK2, RK3 | `<= 1e-12` | `1.1e-13`, `1.8e-13`, `1.3e-13` | yes |
| O magnitude; phase | `<= 1e-3`; `<= 1e-3` rad | `6.6e-7`; `3.7e-7` | yes |
| O2 at rest; moving | `<= 5e-2`; `<= 5e-2` rad | `8.42e-3`, `5.18e-3`; `8.42e-3`, `5.18e-3` | yes |
| On | `>= 0.1` rad | 0.132 | yes |
| C | `<= 1e-12` | 0 | yes |
| V | as stated | as stated, three warnings and five silent cases | yes |
| X | 0 failed | 1 failed: `rcfd-fv` 260 passed, 71 ignored (21 binaries); `rcfd-api` 659 passed, 80 ignored, **1 failed** (75); `rcfd-cli` 6 passed (3). The failure is `s1_every_shipped_case_is_silent` of `steep_faces_f1316.rs` and is that of the base, see below | **no** |
| Z | clean | rustfmt, clippy (one finding in the new test file corrected, then clean), 562 patches with `git apply --check` clean; `process_report.py --check` names only `docs/adr/index.md`; the proposal check is described below | yes |

S took 268 s and O 169 s, so both are ignored heavy records. The registration foresaw this for O only; for S it follows the rule of two minutes.

After the run the text of SV312 was changed: it had said that a turned matched layer can reflect more or become unstable. ADR 0344 measured no matched layer on a rotating mesh, so the text now says that this was not measured. The id, key and fix of the rule are those of the run, and row V ran again with it.

S has twice the estimated error; the estimate took the pressure of the cell centre at the face as its only source, and the rest was not looked into.

**Mutations.** All four are caught. MU1 (no `W^2 xi`): A1 by `7.9e-2`, A2 by `3.5e-2`, S by 0.34. MU2 (the normal after the step, the code of ADR 1432): A1 by `1.7e-3`, A2 by `1.8e-3` and A3 with an observed order of 1.002, as DR2 derives; S passes with it (`6.4e-4`). MU3 (sign of the term): A1, A2, S. MU4 (SV312 without the test for an empty angle): V, where a translation then warns. MU1 and MU4 are committed as patches. G2 sees none of them, because its mesh does not turn.

**The change to ADR 1432.** A case with `wall_frame = "mesh"` on a mesh that turns gives other results than before. On a mesh that translates only rounding changes; the tests of ADR 1432 pass unedited. Every other case keeps its path.

**The miss of row X.** The test wants at least 7 of the 20 shipped `simplec` cases to have steep faces and finds 6. Commit b1bbf6018 (F-1267), which is in the base, gave `cases/axial_fan_cgrid/axial_fan_cgrid.toml` the line `c_grid_construction = "smoothed"`, and that mesh has no steep faces. With the line taken out for one run on this branch the test passes; the file was put back. The base itself was not run. The rule SV306 is silent on all 20 cases, which is what the test is for; only the count beside it is old. The test is not edited here. Old text: `assert!(seen >= 20 && steep >= 7,`; proposed: `assert!(seen >= 20 && steep >= 6,`.

**The proposal check** stops at `unknown-item`, because the roadmap has no F-1368 yet. It passes in a scratch clone whose base has the entry.

**Verdict by the rule**: partial, because of row X alone. Every clause of the acceptance is met. The item is done when that test passes again.

### Open questions for the maintainer

1. May the count in `s1_every_shipped_case_is_silent` go from 7 to 6, as above? Recommendation: yes.

### For the lead: roadmap entries

Proposed status: partial.

> ADR 1452, 2026-12-24, partial by its registered rule: every row on the wall and the warning met at its first run, and one existing test fails on the base (steep_faces_f1316 s1, since F-1267). A mass-spring-damper wall with wall_frame = mesh on a face that turns takes the centrifugal force m W^2 xi and slides along the normal it has at the jump of the face velocity (ADR 1432 took the normal after the step, first order in the step). Against closed forms: a heavy plate on a turning rod 2.8e-8, on an oscillating face 9.8e-6 with observed order 2.01, a turning vessel at its equilibrium 3.7e-4 (limits 1e-3). An oblique wave at 30 degrees from a case file: reflection on a mesh moving with the gas equal to that at rest within 6.6e-7 and 3.7e-7 rad (limits 1e-3). New set-up rule SV312, a warning with a fix, for a matched sponge layer that turns with the mesh. No new key. Sound at a turning wall has no reference yet. Four mutations caught.
