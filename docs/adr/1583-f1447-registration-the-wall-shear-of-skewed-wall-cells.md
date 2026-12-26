# ADR 1583: F-1447 registration: the wall shear of skewed wall cells

Status: **REGISTERED 2026-12-26, written before any code of F-1447 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers `docs/adr/briefs/f1447-wall-shear-offset.md` and follows `docs/process/agent-rules.md`, version 8. Branch `f1447-wall-shear-offset` from 1c5e03138.

Size (agent): done; 0; 0; 0; 600000

## What was read

ADR 1575 (where the error was found), 1313 and 1305 (the option `wall_velocity`), 1574 (F-1410); `sixdof.rs` (the loads), `diffusion.rs`, `integrals.rs`, `derived.rs`, `wall_opts.rs`, the momentum assembly of `simple.rs`, `pimple.rs`, `fractional.rs`, `coupled.rs`, `overset.rs`, the wall functions of `rcfd-turb`. No other source: the equation is derived below.

**F-1410.** Its agent has no cause yet for the low friction velocity of the channel LES, and changes no library file. All its meshes are boxes graded in y, so the offset below is 0 there. This item does not touch that miss and does not explain it.

## Derivation

`x_c` is the centre of the wall cell, `x_f` that of the wall face, `n` the unit normal, `d = x_f - x_c`, `dn = d . n`, `e = d - dn n` the **offset**: the part of `d` along the wall. To first order

    u_f - u_c = dn du/dn + (e . grad) u,   so   du/dn = (u_f - u_c - (e . grad) u) / dn .

The code takes `(u_f - u_c)/dn`. What it adds by that is `(e . grad) u / dn`.

## Who is affected today

- **A wall that moves along itself in the frame of the run** (a turning shaft or blade on a turning mesh, a casing seen from the rotating frame): the velocity changes along the wall by `W x e`, so the error is `nu W |e|/dn` per area. It does not become smaller with the mesh, as `e/dn` does not.
- **A wall at rest, or in translation:** the velocity does not change along the wall. What is left is that the slope is that of the foot of the cell centre and not of the face centre, an error of first order in the cell size.
- **The flow:** the diffusion operator has the term already on every face with a fixed velocity, as the non-orthogonal part `k . grad u_c = -(e . grad u_c) |S|/dn`, whenever it is given a gradient: with `non_orthogonal_correctors >= 1`, or with a convection scheme that needs a gradient. **It is missing with no corrector and `upwind` or `central`** (`simple`, `simplec`, `piso`, `pimple`, the fractional step), in the `coupled` solver always except its segregated variant with a gradient scheme, and on overset meshes without the geometric corrections.
- **The reported force, the load of a solved motion or body, `[cosim]`, `wall_shear` and `wall_y_plus`:** missing always. With a corrector the force reported is therefore not the one that the momentum equation applies.
- **Wall functions:** they take the tangential speed of the cell centre relative to the face centre, so on a wall that moves along itself the same `(e . grad) u` is in it. It is a different question and left out by name: the law needs the speed at a point on the normal of the face, enters `k`, `epsilon`, `omega` and `nu_t` too, and its calibration was done with the present speed. With the option the force of a turbulent wall takes the wall's face viscosity as before, times the corrected slope: the flux of the momentum equation with a corrector.

## Design

- **D1.** One function gives `e/dn` of a boundary face (`rcfd_fv::wall_offset`). The gradient is that of the wall cell, by least squares with the wall values: the one the diffusion operator takes. Two reasons: the force is then the flux of the momentum equation; and least squares is exact for a linear field, so a rigid rotation added to the flow changes no traction, on any mesh. The wall's own gradient gives neither on a general mesh.
- **D2. Force.** With the option the slope is `(u_f - u_c - (e . grad) u_c)/dn` on faces with a fixed velocity: body loads (`sixdof`), force, moment and coefficient reports, `total_second_order` (there both cells of the quadratic are moved along the wall onto the face's normal), `wall_shear`, `wall_y_plus`, the wall of `[cosim]`. It combines with both values of `wall_loads.stress`.
- **D3. Momentum.** Where the operator is given no gradient, its missing term at the fixed-velocity boundary faces alone is added to the right-hand side: `simple`, `simplec`, `piso`, `pimple`, the fractional step and `coupled`. The internal faces stay without a corrector, as the case asks. Where the operator has a gradient nothing is added.
- **D4. Key.** `solver.wall_loads.cell_offset` = `ignored` (default) or `corrected`. The default stays out of the hash and the written text. Refused by name with the compressible, multiphase and variable-density solvers (as `stress`), on overset meshes (`[mesh.overset]`), and with `gradient_boundary = "dropped"` for the momentum equation, which asks for the opposite.
- **D5.** No existing public struct or enum gets a member that a test builds as a literal or matches whole: `WallStress` and `WallLoad` stay; the choice is a setting of its own.

Tests that pin the schema or the inventory were read first: `sliding_deforming_case_f1044.rs` d1 no longer holds a digest of the schema; the inventory gets one additive row, its counts are written by `scripts/studio_counts.py`.

## Set-ups

- **W, a wedge.** One row of 8 cells between the walls `y = -h(x)` and `y = h(x)`, `h = 0.1 + 0.1 x`, `0 <= x <= 1`, one cell deep. The cell centres lie on `y = 0` and the internal faces are orthogonal, so the walls alone have an offset, `e/dn` about 0.1.
- **X, a warped box.** `box_mesh` 6 x 5 x 4 with displaced points: every wall cell is skewed in both directions, no two alike.
- **F, the fan passage.** `cases/axial_fan_sector` as shipped (13 332 cells, laminar, 20 rad/s, steady in the rotating frame), with the option off and on, each with 0 and 1 non-orthogonal corrector, to the tolerances of the case. Torque of blade and hub about the axis and axial force of both. The same solved flow is also evaluated as the velocity of the laboratory, `u + W x r`: what a run with a turning mesh would report.

## Checks

`crates/rcfd-post/tests/wall_offset_f1447.rs` (T, O, V), `crates/rcfd-api/tests/wall_offset_case_f1447.rs` (S, R2, K, B, F).

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| T1 | a general velocity linear in the position, X and W: the viscous traction of every wall face against `-rho nu (G + G^T) . S`, through the loads of `sixdof`, the reports, the second-order reports, and `wall_shear` against its own definition; over the largest | `<= 1e-10` | acceptance | 1e-13 | 1000 | code verification |
| T2 | the same with `wall_velocity`, for a rigid rotation plus a shear normal to a plane wall (what `wall_tilt` is exact for), W; also with point velocities | `<= 1e-10` | acceptance | 1e-13 | 1000 | code verification |
| N1 | T1 without the option | `>= 1e-2` | negative control of T1 | 0.1 | 10 | code verification (negative control) |
| O1 | the diffusion operator without a gradient plus the term of D3, applied to the linear velocity on W: the residual of every cell over the largest wall flux | `<= 1e-10` | acceptance; exact for this mesh | 1e-14 | 1e4 | code verification |
| O2 | on X at the wall faces the term of D3 equals the one the operator adds itself when it has the gradient, relative | `<= 1e-12` | [tolerances.md](../process/tolerances.md), rounding | 1e-15 | 1000 | code verification |
| V1 | X, a random velocity and the same plus a rigid rotation of 100 times its size: the tractions with the option, relative to those without rotation | `<= 1e-10` | D1; rounding times 100 times `1/dn` | 1e-12 | 100 | code verification |
| S1 | W turning as a rigid body, `nu` so large that inertia is `1e-3` of the viscous stress, no corrector, `central`: the largest error of the velocity with the option over that without, for `simplec`, `pimple`, the fractional step and `coupled` | `<= 1e-2` | acceptance (the option reaches the momentum equation); what is left is inertia | 1e-3 | 10 | code verification |
| S2 | the same with 1 corrector where the solver has one: the option changes no bit of the flow, and it changes the force | equal bits | D3 | equal | exact | code verification |
| R2 | R2 of ADR 1575, its set-up with 1 non-orthogonal corrector and the option: `2 F(0.01) - F(0.02)`, frame against laboratory, 64 x 16, smoothed mesh, force and torque | `<= 1e-2` | acceptance | 4e-3 | 2.5 | solution verification |
| R2n | the force difference of R2 without the option over that with it | `>= 2` | negative control of R2; the viscous parts alone differ by 0.48 of a force of 9.7 with one corrector (ADR 1575, section 10, amendment 5) | 6 | 3 | solution verification (negative control) |
| K1 | the key sets reports, wall files, `[cosim]` and the solver; the setter does the same, bit for bit; every refusal of D4 names the key | exact | D4 | met | exact | code verification |
| B1 | the key at its default and no key: equal hash, text and bits of flow and reports; hash and text differ with `corrected` | exact | acceptance | equal | exact | unchanged default output |
| B2 | the existing tests of the loads, reports and wall files, and `baseline_hashes`, unedited | pass | acceptance; rule 3 | pass | exact | unchanged default output |
| F1 | the fan with the option: the loads from the laboratory's velocity against those from the frame's | `<= 1e-8` | tolerances.md, same discrete problem by two routes | 1e-11 | 1000 | code verification |

**Record without a limit** (for the documentation): on the fan, the change of torque and axial force by the option with 0 and with 1 corrector, and the torque that the old formula gives from the velocity of the laboratory. My guess is 1 %.

**Mutation**, committed, to be caught on Windows and on Linux: the sign of the offset reversed in the one function of D1. Expected to catch: T1 (also T2, O1, O2, S1).

**Decision rule.** Done when every row with a limit holds. A miss of T1, T2, O1, B1 or B2 leaves the item todo; any other miss makes it partial.

**Not covered.** The wall functions' speed; heat and scalars at skewed walls (their operators have the same term with a corrector, the reported heat flow was not looked at); the wall pressure; overset meshes; validation. The fan case is laminar and predicts no fan.

## Amendment 1 (2026-12-26, after the first run, before the second)

First run 51915971050. Every row with a limit was met on Windows and Linux, except two:

- **T2, body load and report, 0.20 on Windows and Linux.** The test did not run what is registered. It turned W about an oblique axis; the row says "what `wall_tilt` is exact for". W is one cell deep, and `wall_tilt` has no component in a direction without neighbours (its documentation, ADR 1313), so on W it is exact for a rotation about `z` only. The load with point velocities, which has no such limit, was exact (1e-15). The test now turns about `z` for the two that use `wall_tilt` and keeps the oblique axis for the points. Limit unchanged.
- **S1, `coupled`.** The solver goes to 1e78 m/s on W **without** the option too, so this set-up says nothing about it. `simplec`, `pimple` and the fractional step met the row with 2e-4 to 4e-4. Before the row is run again: a diagnosis without limits on a scratch branch, of the coupled solver without the option on W, on W with two rows and on a flat box, with relaxation 0.9 and 1 and the linear tolerance 1e-3 and 1e-10. S1 for `coupled` is then run where the solver converges without the option, with the same limit; if it converges nowhere, the row is a miss.

The fan with 1 corrector did not end within the two hours of the job (356 iterations are enough with 0). The record now stops at 1500 iterations, takes `simplec_non_orthogonal_compensation = true` with the corrector, and prints the loads at 1000 and at 1500, so that it shows whether they stand still.

## Amendment 2 (2026-12-26, after the diagnosis run, before the next)

Diagnosis run 51929024593 (Linux). Largest error of the velocity in m/s after 200 iterations of `coupled`, relaxation 0.9, `nu` 1000:

| Mesh | linear tolerance | without the option | with it |
|---|---|---|---|
| W, one row | 1e-3 (the solver's default) | 1e78 | 1e78 |
| flat box, one row, no offset | 1e-3 | 1e28 | 1e28 |
| W | 1e-10 | 1.31e-2 | 2.21e-6 |
| wedge of 2 rows | 1e-3 and 1e-10 | 1.21e-3 | 1.17e-3 |
| wedge of 4 rows | 1e-3 and 1e-10 | 1.26e-3 | 1.90e-3 |

- The divergence belongs to the default linear tolerance on a mesh of one row of cells, also where nothing is skewed, and is older than this item. **S1 for `coupled` now sets the linear tolerance 1e-10**; limit unchanged.
- **The option does not replace a non-orthogonal corrector.** With 2 and 4 rows the internal faces of the wedge are skewed as well; without a corrector their error stays, and it partly cancelled that of the walls: with 4 rows the flow is further from the exact one with the option than without. That was not foreseen in D3. D3 stays, as the acceptance asks for the term in the momentum equation; the documentation says to use a corrector on a skewed mesh, where the option then acts on the loads alone.

## Addendum 1: results (2026-12-26)

Hosted runs: 51915971050 (first, two rows missed by their set-up, amendment 1), 51929024593 (diagnosis and the fan, Linux), 51929718271 (all rows, Windows and Linux). The two systems printed the same digits. B2 for `baseline_hashes` and the other existing tests is the pull request's own check.

| Id | Result | Limit | |
|---|---|---|---|
| T1 | 6.9e-15 | 1e-10 | met |
| T2 | 1.2e-15 (first run 0.20 by its set-up) | 1e-10 | met after amendment 1 |
| N1 | 0.16 to 0.64 | at least 1e-2 | met |
| O1 | 1.1e-14; 5e-2 without the term | 1e-10 | met |
| O2 | 2.4e-16 | 1e-12 | met |
| V1 | 2.7e-14; 2.3 without the option | 1e-10 | met |
| S1 | 1.7e-4 (`simplec`, `pimple`, `coupled`), 4.2e-4 (fractional step) | 1e-2 | met; `coupled` after amendment 2 |
| S2 | equal bits of the flow, another force | exact | met |
| R2 | force 3.6e-3, torque 7.4e-4 | 1e-2 | met |
| R2n | 1.32e-2 without the option, 3.6 times R2 | at least 2 | met |
| K1, B1 | exact | exact | met |
| F1 | 2.8e-15 | 1e-8 | met |

**Planted fault**, the sign of the offset reversed: caught on both systems by T1, T2, O1, O2, V1 and S1.

**The fan** (record, 13 332 cells, laminar). Torque and axial force of blade and hub:

| Flow | loads | torque | axial force |
|---|---|---|---|
| no corrector, as shipped | old | -4.9803e-2 | 3.3326e-2 |
| no corrector, option in the momentum equation | corrected | -4.9852e-2 (+0.10 %) | 3.3390e-2 (+0.19 %) |
| 1 corrector | old | -5.1386e-2 | 3.4635e-2 |
| 1 corrector | corrected | -5.1558e-2 (+0.33 %) | 3.4764e-2 (+0.37 %) |
| 1 corrector, velocities of the laboratory | old | -5.1354e-2 | 3.4839e-2 |
| 1 corrector, velocities of the laboratory | corrected | -5.1558e-2 (+0.40 %) | 3.4764e-2 (-0.21 %) |

The corrector changes the torque by 3.2 %, ten times what the option does. My guess of 1 % was three times too large. The blade is at rest in this frame, so its change is the first-order part; the shroud, which moves along itself, changes by -0.32 % in torque.

**What is not proven.** That a turbulent fan, or a finer or more skewed mesh, changes by a like amount. That the flow gets better by the term in the momentum equation without a corrector: amendment 2 has a case where it gets worse. The wall functions' speed keeps the offset (follow-up in `docs/roadmap/proposals/1583-F-1447.json`). F-1410 is not explained by this: its meshes have no offset.

**Found on the way, not changed:** `coupled` with its default linear tolerance of 1e-3 diverges on a closed box of one row of cells, also without skewness.
