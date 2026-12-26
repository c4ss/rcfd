# ADR 1568: F-1045 registration: a structure moves the walls of a turning rotor zone

Status: **REGISTERED 2026-12-26, written before any code of F-1045 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief `docs/adr/briefs/f1045-flexible-turning-rotor.md` ([the brief](briefs/f1045-flexible-turning-rotor.md)) and under `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 8. Branch `f1045-flexible-turning-rotor` from a35193dc3. Tests run hosted only, at most 8 job hours.

Size (agent): done; 0; 0; 1; 187669

## Acceptance, by clause (numbered here)

- **A1** The fluid side of `coupled_step` runs on the step of a sliding rotor with deforming walls, in the frames of ADR 0931 D6.
- **A2** The breathing cylinder of ADR 0931 D7 on a mock spring `k` and mass `m` oscillates at `sqrt(k/(m + m_a))`, `m_a = 2 pi rho L a^2 ln(b/a)`, at rest and turning, within a registered limit.
- **A3** The two within a registered limit of each other.
- **A4** The work of the fluid on the wall equals the change of the structure's energy within F-401's limit (1e-4 of its amplitude).
- **A5** Force and moment resultant of the mapped traction equal the fluid's within 1e-12.
- **A6** A mesh that the deformation folds stops the coupled step naming the cell, both participants restored.
- **A7** The existing co-simulation tests pass unedited.

## What was read, and what is known

[ADR 0931](0931-three-solver-gaps-of-a-rotating-turbine-on-an-imported-mesh-scoping-record.md) D5 to D7, [ADR 1290](1290-f1043-registration-sliding-rotor-with-deforming-walls.md) whole, [ADR 0434](0434-f401-registration-piston-on-an-elastic-bar.md) (the energy row, the failure rows, the results), the roadmap entries of F-400, F-401, F-404, F-1043, F-1044 and F-1048, `cosim.rs`, `sliding_deforming.rs`, `motion_mesh.rs`, `motion_mesh/deforming.rs`, `motion_coupling.rs`. No flow was run. A scalar model of the coupled step (one radial degree of freedom, the exact pressure of ADR 0931 D7, the time scheme below) was solved for the estimates.

**Do the gaps of F-400 and F-401 touch this item?**

- F-400: the frequency moves by up to 6.3e-3 between a matching and a 3:2 map. That is a compliance of an elastic face under mapped weights. Here the frequency rows use a matching wall and one radial degree of freedom, so it does not enter. The resultant and the work are conserved by any map that reproduces the coordinates; A5 is checked on a 3:2 wall too. An elastic blade with a non-matching wall will have the gap.
- F-401: the averaged component diagonal beside `Symmetry` planes, an error proportional to `nu`. The frequency rows run on the 2-D pair, whose end planes are empty, so it does not enter. A 3-D rotor between symmetry planes needs `PimpleSettings::component_diagonal`, as in the channel. No code of this item depends on it.

## Design

- **D1.** `cosim::RotorWall`, in a file of its own, implements `Fluid` on a `PimpleSolver`, a `motion_mesh::DeformingRotorJoin` and the rotor's angle as a function of time. Wall points are the points of the deforming patches on the rotor block at angle 0; faces are those of the patches on the block, which the joined mesh keeps in the same order.
- **D2, frames.** `X` is a wall point, `d` its displacement in rotor components: `x = O + R(theta) (X - O + d)`. `advance` hands `d` to the join as it is; the join turns it with the mesh. The load of a face, from `patch_face_forces` in space components, is multiplied by `R(-theta)`, `theta` the angle of the end of the step, before it is returned. So the map and the structure see rotor components only. The structure's own terms of a turning frame (Coriolis, centrifugal) are the structure's.
- **D3, state.** A checkpoint holds the solver with its boundary conditions, the wall gradient, and the join: its joined mesh, its displaced pair and its record. `advance` accepts the join's mesh at once; `restore` puts all back.
- **D4, refused by name:** what `DeformingRotorJoin` refuses; a solver not on the join's mesh; an angle function that is not at the join's angle at the start; `corrector_control` and `outer_scale_window`, whose schedules span steps.
- **D5.** No case key, no change of a default. The wall stress is the owner cell's (`WallStress::OwnerCell`).

## Set-ups

P and P3 are the pairs of ADR 1290 (P: 144 x 8 against 120 x 8 cells, radii 1, 1.5, 2, thickness 0.1; P3: 48 x 4 x 2 against 40 x 4 x 3, thickness 0.4). Its solver settings, six non-orthogonal correctors, `rho = 1`. Outer boundary: `p = 0`, velocity gradient zero. Walls at rest (ADR 0931 D7).

- **Mock:** modes with a shape on the nodes, a mass and a spring each; trapezoidal rule with the force held over the step, for which work and energy balance exactly.
- **O, the oscillation:** P, one mode, the radial unit vector; `a = 1`, `L = 0.1`, `m_a = 0.43552`, `m = m_a`, `k = (m + m_a) (2 pi)^2`, so the period is 1; `nu = 0.01`; released at rest from 0.01; `dt = 1/100`, 1005 steps; rotor speeds 0 and 2 rad/s (20 rad). Least-squares update from 0.5, tolerance 1e-6, at most 20 iterations. The frequency is that of the upward zero crossings, first to last, linear between steps.
- **W, the wavy wall:** `d = 0.1 s (1 + 0.5 cos 3 phi) r^ + 0.05 s sin(2 phi) phi^`, `s = sin(4 t)`, `nu = 0.1`, 40 steps of 0.005, prescribed on the nodes of the structure; speeds 0 (angle 0) and 2. On P with a matching wall and with 96 nodes round, on P3 (ends `Symmetry`) with 32 nodes round; maps by `InterfaceMap::build`, projection with its offset correction.
- **S, the straight path:** P, the wall moves along x in space by `0.05 (1 - cos 2 pi t)`, whatever the rotor does: the rotor components are turned back by the angle. `nu = 0.1`, 100 steps of 0.005, speeds 0 and 2 (1 rad).
- **H, the held rotor:** P, two lateral modes of mass 0.4 and spring 23, released from (0.02, 0.01), 60 steps of 0.01, the rotor held at 0 and at 75 degrees, a common period of 144 and 120 points: the same mesh, turned.

## Checks

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| O1 | A2 | O: frequency against `sqrt(k/(m + m_a))/(2 pi)`, speeds 0 and 2 | `<= 1e-2` relative | F-400's limit at 100 steps per period | 2.6e-4 (scalar model) + 1e-3 (mesh) | 8 | code verification |
| O2 | A3 | O: the two frequencies | `<= 2e-3` relative | F-401's limit for one frequency under two interfaces | 5e-4 | 4 | code verification |
| O3 | A4 | O: largest over the steps of work less change of energy, over the energy at release; the work from the space loads and the wall points of the joined mesh, both read by the test and not through the participant | `<= 1e-4` | A4 | 5e-6 (F-401) | 20 | code verification |
| O4 | A1 | O: every step converges to 1e-6 | all | F-401 | 3 to 6 iterations | exact | code verification |
| M1 | A5 | W, every step, each wall, speeds 0 and 2: sum of the nodal forces, turned to space in the test, against the sum of `patch_face_forces`; over the largest of the run | `<= 1e-12` | A5 | 1e-14 | 1e2 | code verification |
| M2 | A5 | the same for the moment about the origin, nodes at their displaced positions, faces at their centres in space | `<= 1e-12` | A5 | 1e-13 | 10 | code verification |
| M3 | A1 | W, matching: the wall points of the joined mesh against `R(theta) (X + d)` formed in the test | `<= 1e-12` | rounding | 1e-15 | 1e3 | code verification |
| S1 | A1 | S: the resultant of `RotorWall` turned to space, speed 2 against speed 0, over the largest | `<= 5e-2` | the pressure jump between the two paths of ADR 1291, 8.5e-3, times 5 | 1e-2 | 5 | code verification |
| H1 | A1 | H: nodal displacements in rotor components, 75 degrees against 0, over 0.02 | `<= 1e-8` | tolerances row 2 | 1e-10 | 1e2 | code verification |
| F1 | A6 | O at speed 2; in step 4 the structure answers with a radius beyond the interface, once in iteration 1 and once in iteration 2: the error names `fluid`, the iteration and a cell; the bits of both participants, the joined mesh included, are those before the step; the steps after it have the bits of a run without it | all hold | A6 | holds | exact | code verification |
| F2 | A1 | a checkpoint, two steps, `restore`: the bits of the checkpoint; the two steps again: their bits | equal | the protocol | equal | exact | code verification |
| R1 | A1 | D4 and a wrong number of displacements | refused by name | rule 1 | refused | exact | code verification |
| K1 | A7 | `cosim_f139`, `cosim_f361`, `cosim_f362`, `cosim_f504`, `sliding_deforming_f1043`, `sliding_deforming_rest_f1043` and `baseline_hashes`, unedited, in the checks of the pull request | pass | A7 | pass | exact | unchanged default output |
| Q | - | clippy, format, every tracked mutation patch still applies, `studio_counts.py`, `process_report.py --check`, the proposal check | pass | rules 7, 9, 16 | pass | exact | code verification |

O1's control: without the fluid the frequency is 1.414.

## Mutations

Each committed as a patch and run on Windows and on Linux. The tests of W, S and H at speed 0 and angle 0 are separate from those that turn.

| Id | Change | Must be caught by | Must not be seen by |
| --- | --- | --- | --- |
| 1 | the load is not turned into the rotor frame | M1 turning | M1 to M3 at rest, O |
| 2 | the displacement is taken in space components (turned back before it is handed to the join) | M3 turning | M1 to M3 at rest |
| 3 | `restore` leaves the join as it is | F1 | - |

O cannot see 1: a breathing load is the same in every frame up to its uneven part. That is why M, S and H are there.

## Decision

**Done** when every row is met in its registered run and the mutations are caught on both systems; otherwise partial, with each miss as an ignored `*_known_miss` and its number.

## Not covered

An elastic solid (the blade is F-1052 and later); a case key; turbulence; sector pairs; the structure's Coriolis terms; the wall stress from the wall's own velocity (ADR 1305); large deformations that need a new mesh; 3-D oscillation.

## Open questions for the maintainer

None before the work.

## Addendum 1 (2026-12-26): results

One registered run, 51870330783, on Windows and Linux, the code as first written, no amendment. All rows met on both systems.

| Id | Limit | Speed 0 | Speed 2 | |
| --- | --- | --- | --- | --- |
| O1 frequency against 1 | `1e-2` | 1.000162 | 1.000083 | met |
| O2 the two | `2e-3` | | 7.99e-5 | met |
| O3 work less energy | `1e-4` | 1.94e-8 | 1.04e-7 | met |
| O4 iterations of a step | converged | 3 to 4 | 3 to 4 | met |
| M1 force: P; P 3:2; P3 3:2 (the larger of the two systems) | `1e-12` | 2.6e-13; 2.3e-13; 2.3e-13 | 2.5e-13; **8.1e-13**; 2.8e-13 | met |
| M2 moment | `1e-12` | 2.3e-13; 5.0e-13; 2.1e-13 | 1.2e-14; 2.8e-14; 3.0e-14 | met |
| M3 wall points | `1e-12` | 0 | 0 | met |
| S1 one path in space | `5e-2` | | 1.39e-2 | met |
| H1 75 degrees against 0 | `1e-8` | 2.1e-13 (Linux), 3.8e-14 (Windows) | | met |
| F1 a fold in iteration 1 and in 2 | bits | | "co-simulation: 'fluid' at t = 0.03, iteration 1: deforming rotor at t = 0.04 s: mesh error: cell 0 has non-positive volume -0.00022..."; bits equal, also of the steps after it | met |
| F2 restore; R1 refusals | bits; named | equal; refused | | met |
| Q | pass | pass | | met |

K1 is with the checks of the pull request.

**What the numbers do not say.**

- M1 on the 3:2 wall is at 81 % of its limit on Linux; the estimate 1e-14 was too small. The resultant is what is left of 144 face loads that nearly cancel, so rounding counts against a small number.
- M3 is zero because the test forms the turn with the same `rotation_matrix` as the mesh. It proves the order of the turn and the displacement, not the matrix.
- The oscillation is damped: 31 % (speed 0) and 30 % (speed 2) of the energy is left after ten periods. The scalar model of the estimate has 31 %; it is the lag of one step between load and structure (ADR 0434 has the same) and a little viscosity. O3 says that the fluid takes that energy, not that the loss is physical.
- The displacements of the two runs are up to 1.5 % of the release apart, more than the frequencies show.

**Mutations**, on Windows and Linux, the same rows on both. The numbers are the largest.

| Id | Caught by | Not seen by |
| --- | --- | --- |
| 1 load not turned | M1 turning 2.1e-1, M2 turning, S1 0.97, H1 0.72 | M1 to M3 at rest, F1, F2 |
| 2 displacement in space components | M3 turning 4.5e-2, M2 turning, S1 0.96, H1 0.88 | M1 to M3 at rest, F1, F2 |
| 3 join not restored | F1, F2 | the others |

**The registration was wrong in one point: O does see mutation 1.** Run 51871591833 (Linux) stops in O with it. The load of a face is radial at the place of the face, so its space components turn with the rotor, also when the cylinder only breathes; what does not change is the pressure. The sentence "O cannot see 1" is withdrawn. The mutation is still caught only where the zone has turned, as asked.

**By clause.** A1: O4, M3, S1, H1, F2, R1. A2: O1. A3: O2. A4: O3. A5: M1, M2. A6: F1. A7: K1.

**Decision: done**, when the checks of the pull request pass.

Size, actual: done; 0 further registrations, 0 amendments; 2 hosted runs, 0.3 job hours; 0 questions; bytes read not measured
