# ADR 1290: F-1043 registration: a sliding rotor zone whose walls deform

Status: **REGISTERED 2026-12-22, written before any code of F-1043 and before any run of its checks.** Results go in addenda at
the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief
`docs/adr/briefs/f1043-sliding-rotor-deforming-walls.md` ([the brief](briefs/f1043-sliding-rotor-deforming-walls.md)) under
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1043-sliding-rotor-deforming-walls` at
92c4e0300. Scratch folder `E:/projects/cfd/w49i-work/f1043-sliding-rotor-deforming-walls-scratch`.

Size (agent): done; 0; 0; 0; 700000

## Why

The sliding step turns the rotor zone rigidly; the deforming mesh moves walls but knows no rotor. A turning blade that bends
needs both in one step (ADR 0931, gap 2).

## What was read

The brief, AGENTS.md and the rules, whole; ADR 1286, whole; of ADR 0931 D5 to D7; of ADR 0216 M1 to M8, the set-ups, the checks
and the results of SF; of ADR 0638 the diagnosis and D1 to D4; of ADR 0203 W1 to W3; ADR 0033, 0183 (P-B), 0629, 1122 and 1123
only at the lines a search for the terms used here gave. The sources `motion_mesh.rs`, `sliding.rs`, `smoothing.rs`, `ale.rs`,
`pimple/moving.rs`, `pimple/sliding_bdf2.rs`, `pimple/closure.rs`, `motion_coupling.rs` of rcfd-fv and `sliding.rs`, `motion.rs` and the
join of `non_conformal.rs` of rcfd-mesh; `docs/process/tolerances.md`. Nothing was run, neither old code nor new.

## Design

Notation: `X` a point of the rotor in its reference position, `d0(X)` and `d1(X)` its displacement in the rotor frame at the start
and the end of a step, `R0` and `R1` the rotation to the angles `theta0` and `theta1`, `O` a point of the axis.

- **D1, positions** (ADR 0931 D5): `x(t) = O + R(theta(t)) (X - O + d(X, t))`. On the points of the deforming wall patches `d` is the
  caller's function of `X` and `t`. The other rotor points follow by `smooth_displacement` (F-063, F-290) on the rotor block alone,
  always from the reference mesh, so `d` does not depend on the path. The interface patch is `Fixed`, patches the caller names
  slide in their plane, the others are `Fixed`. The interface does not move in the rotor frame, so the join meets the points
  it meets today.
- **D2, swept volumes.** Two joins are made at `theta1`: `new` with `d1` and `before` with `d0`. The join's numbering depends on the
  blocks' topology and the interface points only, so both have the same faces (checked, refused otherwise). The points of
  `before`, turned back by `theta1 - theta0`, are where the points of `new` were at the start of the step. `W_f` between the two is
  the swept volume of `motion.rs`, whose cell sums are the exact volume change (derived there). `sliding_step` closes the
  interface faces against `V1 - V0` as today; the sum over the interface cells is zero because the joined region between the two
  blocks' outlines does not depend on the angle, whatever the rotor's inner points do (ADR 0216 M5). With `d1 = d0` the points of `before`
  are those of `new` and every operation is that of `sliding_step`.
- **D3, zero displacement.** While `d0` and `d1` are zero at every wall point the step is handed to `SlidingJoin`, unchanged.
- **D4, a step without turning.** When `theta1 = theta0` and the walls are displaced, both meshes have the same faces, also on the
  interface. The step is then the deforming-mesh step of F-063 (`move_mesh`, `step_ale_with_walls`) on the joined mesh. Reason: the
  sliding step replaces the old flux of the interface faces by an interpolation and drops their Rhie-Chow defect because the
  faces are new; here they are not, and the flux they have is better. So the acceptance's "equals the deforming-mesh step" holds
  by the choice of the step, not as a limit of the sliding path; T2 checks the data of the sliding path at zero turn as well, and T3
  records how far its flow is off.
- **D5, walls.** The normal part of the wall velocity carries the swept volume, `u_b . S = m`. The tangential part is that of
  `omega x (x_f - O) + w`, `w` the difference of the face centres of `new` and `before` over `dt` (the displacement's velocity,
  mean over the step as in `ale::follow_velocity`), on a wall that turns with the rotor, and zero on walls at rest. `w` counts on the
  deforming patches only: points that slide in a plane are no material motion.
  The pressure gradient is `-n . (u_b1 - u_b0)/dt`. On a wall that turns with the rotor `u_b0` is the value of the same material
  face. On a wall at rest the fluid does not go round with the face, so `u_b0`, a normal velocity, is first turned by
  `R1 R0^-1`; unturned it adds `v_n (1 - cos(dtheta))/dt = v_n omega^2 dt/2` to the gradient, an error of first order that a run without
  rotation does not have. For the breathing cylinder the turned form gives `(v_n1 - v_n0)/dt` exactly.
- **D6, code.** rcfd-mesh: `sliding/deforming.rs`, a child module of `sliding` (`SlidingInterface::with_rotor_points`, which refuses
  moved interface points, and `SlidingMesh::swept_volumes_from`). rcfd-fv: `sliding_deforming.rs` (the smoothed rotor, the step data, the
  wall conditions) and `motion_mesh/deforming.rs` (`DeformingRotorJoin`, a `MeshTechnique` made from a `SlidingJoin`). In the shared files
  the bodies of `rotor_swept_volumes`, `sliding_step_with`, `rotor_wall_conditions` and the turned mesh of `SlidingJoin` move into
  functions that both paths call, with the same operations.

A step is built from the state accepted last: the displaced rotor becomes current on `accept` only.

### Combinations, by name

| With deforming rotor walls | Decision |
| --- | --- |
| sector pair, planar pair | refused, naming the smoothing's cyclic limit (`smoothing.rs:12`): `smooth_displacement` refuses rotational periodic patches |
| BDF2 (F-1047) | refused, in the set-up and at the step |
| k-omega SST, any turbulence closure or face viscosity | refused: the wall distance would be that of the undeformed walls |
| fractional-step advance | refused, unchecked |
| solved rotation, explicit | refused where the technique is asked for the fluid load |
| solved rotation, sub-iterated (F-1067) | `step_implicit` takes a `SlidingJoin`, which this technique is not; the load is refused as well |
| turning walls at rest, shaft walls, radial inlet | refused in the set-up |
| a step that inverts a cell | refused, naming the cell; the solver and the technique as before the step |
| a displacement that is not finite, that moves an interface point, or that leaves the plane of a 2-D mesh | refused, naming the point |
| a deforming patch that the rotor does not have, or that is not among the join's walls | refused, naming it |

## Set-ups

P and P3 are the pairs of ADR 0216 (P: 144 x 8 against 120 x 8, r 1 to 1.5 to 2; P3: 48 x 4 x 2 against 40 x 4 x 3). Solver settings:
its PS, with six non-orthogonal correctors in the B runs (its SF6). Laplacian smoothing, `tol_abs = 1e-16`, `tol_rel = 1e-14`.

- **Wavy wall, P**: with `s = sin(4 t)`, `d = 0.1 s (1 + 0.5 cos 3 phi) r^ + 0.05 s sin(2 phi) phi^` on the inner wall, `phi` the angle of `X`.
  P3: the same plus `0.03 s sin(pi z/0.4) cos(phi) z^`, the ends sliding in their planes.
- **U**: `U = (1, 0.5, 0)` on P, `(1, 0.5, 0.3)` on P3, fixed on every patch, `nu = 0.1`, 60 steps, `dt = 0.01 (1, 0.5, 1.5)` in turn, rotor speeds
  `1, 2, -0.5, 1.5` in turn. No wall conditions of D5: the walls let the uniform flow through.
- **B**, the breathing cylinder of ADR 0931 D7: P, `a(t) = 1 + 0.1 (1 - cos(2 pi t))`, wall at rest, `p = 0` and zero-gradient velocity on
  the outer boundary, `nu = 0.1`, start `u = 0` (exact, `a'(0) = 0`), `dt = 1/800`, 480 steps (0.6 periods, so `a'` changes sign), rotor speeds 0
  and 2 (1.2 rad, 22 stator pitches). `U_ref = 0.2 pi`, the largest `a'`.

## Checks

One registered run, after the code compiles and clippy is clean.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| G1 every step of U and B: `V1 - V0 - dt sum m` over the cell's volume, computed in the test | `<= 1e-12` | acceptance | 3e-14 (ADR 1286 U3) | 30 | code verification |
| G2 every step of U: `dt m` of every rotor face that is not on the interface and whose cells do not touch it, against the swept volume between the composed positions of D1 formed in the test on the rotor block alone, over the largest | `<= 1e-12` | tolerances row 2 (rounding) | 1e-14 | 100 | code verification |
| U1 uniform flow, velocity | `<= 1e-10` | acceptance | 1e-13 | 1000 | code verification |
| U2 uniform flow, pressure less its mean | `<= 1e-10` | acceptance ("uniform") | 1e-12 | 100 | code verification |
| Z1 zero displacement, 20 steps, walls turning and at rest: velocity, pressure, flux against `SlidingJoin` | equal bits | acceptance | equal | exact | code verification |
| Z2 the data of D2 and D5 with `before = new`, not handed over as in D3, against `sliding_step` and `rotor_wall_conditions` | equal bits | acceptance; D2 | equal | exact | code verification |
| T1 the rotor held at 0.0123 rad, wavy wall, 40 steps of 0.005, walls that follow and walls at rest: velocity and pressure against `step_ale_with_walls` on points composed in the test, over the largest value | `<= 1e-12` | acceptance | 0 to 1e-14 | 100 | code verification |
| T2 the data of the sliding path at zero turn (D4) against `move_mesh`, `set_follow_conditions`, `set_rest_conditions`: mesh flux (interface faces too), wall velocity, wall gradient, over the largest of each | `<= 1e-12` | acceptance | 1e-14 | 100 | code verification |
| T3 the flow of one step of the sliding path at zero turn against T1's | recorded | D4 | none | none | code verification |
| B1 the largest `abs(u - a a'/r r^)` at the end of a step over the cells and steps, over `U_ref`, at both rotor speeds | `<= 2e-2` | acceptance (the limit is handed to this registration); 2 % is F-250's figure for its closed form (A3); the estimate | 6.2e-3 in space (SF of ADR 0216, same pair and viscosity) + 4.7e-3 in time (implicit Euler: `dt/2 (a a')'`) | 1.8 | code verification |
| B2 the same against `(a1^2 - a0^2)/(2 dt r)`, the mean of `a a'/r` over the step, which is the rate the mesh sweeps | `<= 1e-2` | ADR 1123 W1, from SF's 6.19e-3 | 6.2e-3 | 1.6 | code verification |
| B3 the run at speed 2 against the run at rest: the largest velocity difference of a cell, rotor cells in the rotor frame, over `U_ref` | `<= 1e-2` | acceptance (handed to this registration); ADR 1123 W1: each run's interface error is below SF's 6.19e-3 | 5e-3 | 2 | code verification |
| B4 at speed 2 the largest swirl over `U_ref` | `<= 1e-2` | ADR 1123 W1 | 5e-3 | 2 | code verification |
| B5 every step of B: the flux through the interface against that through the rotor's wall, over the run's largest wall flux (the flux passes zero) | `<= 1e-10` | F-250's limit (A1) | 1e-14 | 1e4 | code verification |
| W1 walls that turn, wavy wall, P: `u_b . S` against `m`; the tangential part against `omega x x_f + R1 (c1 - c0)/dt`, `c` the face centres of the rotor block in its frame | `<= 1e-12` over the largest | tolerances row 2 (rounding) | 1e-14 | 100 | code verification |
| W2 breathing cylinder at rest, speed 2, second step: the wall gradient against `(v1 - v0)/dt`, `v = cos(pi/144) (a1^2 - a0^2)/(2 a1 dt)`, outward from the fluid | `<= 1e-9` relative | tolerances row 3 (exact for the discrete problem) | 1e-12 | 1000 | code verification |
| S1 the sector pair | refused, the message naming `smoothing.rs:12` and the cyclic limit | acceptance | refused | exact | code verification |
| R1 every other row of the table of combinations | refused, with the name | rule 1; the brief | refused | exact | code verification |
| R2 a step that inverts a cell: the message names a cell; the solver's bits; the steps after it against a run without it | equal bits | the brief | equal | exact | code verification |
| R3 step data built twice before the step against once | equal bits | tolerances row 1 | equal | exact | code verification |
| X0 unedited: `baseline_hashes`; `--lib` of rcfd-mesh, rcfd-fv, rcfd-api; `sliding_interface_f250`, `sliding_interface_f250_records`, `sliding_periodic_f304`, `sliding_coincidence_f710`, `sliding_bdf2_f1047`, `sliding_known_misses_f250`, `ale_flows`, `mesh_smoothing`; `motion_mesh_bits_f1065`, `sliding_case_f303`, `turning_wall_shaft_f1224`, `solved_rotation_implicit_f1067`; `docs_site` | pass | rules 3 and 7 | pass | exact | unchanged default output |

No row compares with a measurement; the acceptance claims none.

### Mutations

Each in a copy with a build folder of its own.

- MV1 `before` replaced by `new` (the wall's motion left out of the swept volumes): G1, G2, U1. Committed as
  `sliding_deforming_f1043.mutation.patch`.
- MV2 the points of `before` not turned back: G2.
- MV3 the interior displacement added in the space frame, not the rotor frame: G2.
- MV4 the old value on walls at rest not turned: W2.
- MV5 the displacement's velocity left out of the turning walls: W1.
- MV6 the displacement taken at the start of the step: B1.
- MV7 the displaced rotor current at the trial, not on `accept`: R3 or R2.
- MV8 D4 left out (the sliding path at zero turn): T1.

## Decision rule

Every row with a limit met in the one registered run, and each mutation caught: **done**. A row that misses is recorded as a miss
with its limit, becomes an ignored `*_known_miss` test, and the item is **partial**. A defect of the code found by the registered
run makes it partial until a clean re-run of the registered checks.

## What is not covered

A case key (F-1044); the load of the fluid on the deforming wall and any structure (F-1045); the order in time; the viscous drag
of a deforming turning wall against a reference (its velocity is checked, not its flow); a deformation large enough to need
remeshing; interface points that move; thin walls whose interior is badly resolved by the smoothing; the run time of the second
join per step.

## Amendment 1 (2026-12-22, after the registered run, before the run it asks for)

The registered run was made once, on fd8d96dc4. Every row with a limit was met except one:

**T1 missed**: velocity `1.07e-13`, pressure `2.8e-12` against `1e-12`, for both kinds of wall. Diagnosis: a defect of the set-up. The
test composes the reference points at the time `n dt`; the step takes them at the solver's clock, which adds `dt` 40 times. The two
differ in 29 of 40 steps, by up to `8e-17` s. That moves a wall point by one rounding unit, and the wall's acceleration, which sets the
pressure, divides it by `dt^2 = 2.5e-5`. Computed apart from the solver, for the wavy wall alone: the largest difference of the
second difference in time between the two clocks is `1.8e-11`, `1.1e-11` of the largest acceleration. So the test compares two
slightly different wall motions, and the pressure miss is of that size.

Correction: the reference points are composed at the reference solver's own clock, `time + dt`. Nothing else changes: mesh, motion,
steps, both kinds of wall, both quantities and the limit `1e-12`. The test as registered stays as an ignored record,
`t1_without_turning_known_miss`. The corrected test is `t1c_without_turning_it_is_the_deforming_mesh_step`. Run: the whole test file
once more, all limits as registered.

**T1 stays a miss of the registered run.**

## Addendum 1: results (2026-12-22)

"Registered" is the one run on fd8d96dc4. The run after amendment 1 repeated the whole file; every other row gave the same digits.
Two values are P and P3, or rotor speeds 0 and 2, or walls that turn and walls at rest.

| Check | Limit | Registered run | Met |
| --- | --- | --- | --- |
| G1 volume balance, U runs; B runs | `1e-12` of the cell | `1.75e-14`, `7.6e-15`; `6.0e-16`, `2.2e-14` | yes |
| G2 swept volumes of the rotor faces | `1e-12` | `1.5e-13`, `2.3e-13` | yes |
| U1 uniform flow, velocity | `1e-10` | `1.0e-14`, `8.6e-15` | yes |
| U2 pressure | `1e-10` | `6.3e-14`, `6.1e-14` | yes |
| Z1, Z2 zero displacement | equal bits | equal | yes |
| T1 zero turning | `1e-12` | velocity `1.07e-13`; **pressure `2.78e-12`, `2.80e-12`** | **no**; 0 for both after amendment 1 |
| T2 its data on the sliding path | `1e-12` | mesh flux `2.8e-14`, wall velocity `4.0e-16`, gradient `1.0e-13` | yes |
| T3 one step of the sliding path at zero turn | recorded | velocity `1.9e-4`, pressure `6.9e-3`, `8.2e-3` | - |
| B1 against `a a'/r` | `2e-2` | `8.559e-3`, `8.558e-3` | yes |
| B2 against its mean over the step | `1e-2` | `8.310e-3`, `8.308e-3` | yes |
| B3 the two runs | `1e-2` | `1.661e-3` | yes |
| B4 swirl at speed 2 | `1e-2` | `1.655e-3` (at speed 0 `1.4e-4`) | yes |
| B5 flux through the interface | `1e-10` | `4.0e-15`, `3.1e-15` | yes |
| W1 turning wall: normal flux, tangential velocity | `1e-12` | `4.7e-16`, `4.8e-14` | yes |
| W2 wall gradient at rest | `1e-9` | `8.1e-11` | yes |
| S1 sector and planar pair | refused by name | refused | yes |
| R1, R2, R3 | refused; equal bits | refused; equal | yes |
| X0 every suite listed, `baseline_hashes` among them | pass | 0 failed, no existing test edited | yes |

What the numbers do not say:

- **Zero turning is met by the choice of the step (D4)**, so T1 compares two calls of one step on points composed twice. T3 is the
  distance of the sliding path from it, `1.9e-4` in velocity in one step: a rotor that comes to rest changes from one path to the
  other, and the runs at a very small speed are not the runs at zero speed to rounding.
- B2 is 83 % of its limit, larger than the estimate `6.2e-3`; it is the error in space, the same at both speeds. B1 is
  below its estimate because its two parts do not add in the same cell.
- **B1 to B5 do not see a wall that lags by one step** (MV6: `1.17e-2` against `2e-2`). T1, T2 and W2 do.

Mutations, in a copy with its own build folder: MV1 by G1, G2, U1 and others; MV2 by G2, Z2, B1 to B4, **not by U1 or G1**, as
expected of a rigid turn; MV3 by G2 and others; MV4 by W2 alone; MV5 by W1 and T2; **MV6 not by B1 as registered**, but by T1, T2
and W2; MV7 by R3; MV8 by T1. Eight of eight caught, seven by the row named for them. MV1 is committed as a patch.

Deviations: amendment 1. D5 turns the old value on walls at rest only in a step whose walls move in the rotor frame, not in every
step; otherwise Z2 could not hold. D6 said the turned mesh of `SlidingJoin` would move into a shared function; it did not,
because the committed patch of `sliding_swirl_report_f1203` needs those lines as they are, so ten lines are repeated in
`motion_mesh/deforming.rs`. G2 numbers the block's points as the joined mesh does, since the numbering decides the diagonal of a
warped side quad; this was written before the registered run.

Size (actual): partial; 1; 0; 0; 700000

Decision: **partial**. The registered rule asks for every row in the one registered run, and T1 missed there. The cause is the test's
clock, not the code: the code did not change after the registered run, and the corrected test gives equal values. A clean re-run of
the checks under a follow-up registration (rule 13), as ADR 1060 and 1064 did for F-1042, would close the item.

### For the lead: roadmap entries

> status: partial

> ADR 1290, 2026-12-22, partial: a sliding annulus rotor whose walls also move by a prescribed displacement in the rotor frame, in the library (motion_mesh::DeformingRotorJoin, no case key). Swept volumes match every cell's volume change to 2.2e-14 (limit 1e-12), a uniform flow stays uniform to 1.0e-14 (1e-10), zero displacement gives step_sliding bit for bit, the breathing cylinder gives a a'/r within 8.6e-3 of the largest wall speed with and without rotation (2e-2), the two runs 1.7e-3 apart (1e-2). At zero turning the step is the deforming-mesh step by choice; that row missed in the registered run (pressure 2.8e-12 against 1e-12) because the test composed its points at n dt and not at the solver's clock, and is met with equal values after amendment 1, the code unchanged. Refused by name: sector and planar pairs, BDF2, turbulence, the fractional step, a solved rotation, turning walls at rest, shaft walls, radial inlet. Eight of eight mutations caught.

> gap: The zero-turning row (T1) missed in the registered run by a defect of the test's clock and holds only after amendment 1; a clean re-run under a follow-up registration closes it. Refused with deforming rotor walls: sector and planar pairs, BDF2, turbulence models, solved rotation, fractional step, turning and shaft walls, radial inlet.

The same entries are in `docs/roadmap/proposals/1290-F-1043.json`.
