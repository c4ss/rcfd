# ADR 1398: F-1327 registration: a rotor sector that turns backwards

Status: **REGISTERED 2026-12-23, written before any code of F-1327 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief `docs/adr/briefs/f1327-backwards-sector.md` ([the brief](briefs/f1327-backwards-sector.md)) and follows `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 7. Branch `f1327-backwards-sector`, base d73ce1749, scratch folder `E:/projects/cfd/w49i-work/f1327-backwards-sector-scratch`.

Size (agent): done; 0; 1; 1; 500000

## The acceptance, by clause

(a) A case whose motion turns a periodic rotor sector backwards runs: by any amount from round-off to several pitches, at the start and by a reversal, prescribed and solved, Euler and BDF2. (b) Its result equals that of the mirrored case turned
forwards, the geometry mirrored too, within a round-off limit. (c) Mass and momentum of the seam at round-off. (d) A rotor at rest with an angle of +-5e-162 runs on Windows and Linux. (e) Cases that turn forwards keep every bit. (f) `rcfd check` and the
run agree: what stays impossible is refused by the check at its key. (g) Every other place with the same pattern is named.

## The cause

ADR 1380 addendum 1 found it by a hosted Linux run, and reproduced it on Windows. It is a stated limit of ADR 0634 and not a wrong wrap: `PeriodicSlidingInterface::reduce` (`rcfd-mesh`) refuses every turned offset below zero, and `periodic_sliding_step`
(`rcfd-fv`) refuses an image change of -1. The check refuses a constant negative speed (ADR 0646); ADR 1241 left a motion that turns backwards by an expression or as a solved rotation "to the join, which refuses the step". So a check that says ok is
followed by a run that stops.

**Other places (clause g), read.**

| Place | Finding |
|---|---|
| named sector pairs (ADR 1231) | the same interface and join: same fault, same correction |
| the implicit coupling (`step_implicit`) | a trial angle below zero stops the step: same correction |
| `carry_interface_defect`, BDF2 history, wall conditions, `keep_interface_flux` | use the step's image change and rotation in general form; the faces are laid over each other in the stator's frame; no sign is assumed |
| `periodic_partner = "implicit"`, `sector_as_annulus` | work on the wrap pairs of the joined mesh, whose rotation carries the sign of the seam (`shift`) |
| the planar slider | a constant speed only, refused below zero by the check at its key: check and run agree; not changed |
| the full annulus | takes any angle |
| overset | the angle enters no floor or modulo; the `floor` in its search is of positions in a box |
| the pressure-lag estimate | takes no angle |
| restart | a sliding run writes no restart file |

## Design

**D1, the angle of either sign.** A new `PeriodicSlidingInterface::mesh_turned_either_way(turned)` writes `turned = r + k P` with `k` the whole pitches towards zero and `r` in `(-P, P)` with the sign of `turned`. For `turned >= 0` it is `mesh_turned`, the same
operations. For `turned < 0` the rotor stands behind the stator by `|r|` and the join wraps over the other seam (`shift = -1`), which `join_non_conformal_periodic` already does. With `S` the mirror that turns the sense of the axis, `S` maps the pair at `turned` to
the mirrored pair at `-turned`, with `k` to `-k` and `r` to `-r`: a backward run is the mirror of the forward one, step by step. An angle of round-off on either side of zero keeps the image 0. (Rounding down instead would put -5e-162 at one pitch less
nothing, in image -1.)

**D2, the image change.** On meshes of D1 a step may change the image by -1 as well as by +1. The formulas of ADR 0634 R2 hold for both: the old mesh is read `images` pitches back, and the rotor's vectors turn by `-images` pitches. A change of two or more
is refused as before, and so is -1 on meshes of `mesh_turned`, whose limits stay (tests K4 and E1 of ADR 0634).

**D3, who uses it.** The sector of `SlidingJoin`, so every motion of a case: constant, expression, solved, explicit and implicit.

**D4, the check.** A sector may turn at most over one image per step. For a prescribed motion and for a constant speed the angle is known at every step of `solver.dt`, so the check now refuses, at the key that gives the motion, a case in which a step of the first
100 000 changes the image by more than one. For a solved motion this cannot be known before the run; the run then stops with the step, as before. A constant negative speed stays refused at its key: six existing tests pin it, see the question below. The message at
`motions.<name>.angular_velocity` names `angle_expression` as the way to turn backwards. The message at `mesh.sliding.angular_velocity` is pinned to the byte by `BASE_B2`, so `docs/case-schema.md` says it there.

## Checks

The mirrored pair: a sector of 60 degrees, 24 by 8 cells against 20 by 8, its nodes moved around by `t + 0.05 (1 - cos 2 pi t)` so that it is not its own mirror image. Its mirror has every point at `-y` and every face loop reversed, the cells and faces numbered alike.
The flow starts from a field with waves around, mirrored for the mirror. Differences are relative to the largest speed; the pressure to its largest value.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| M1 | a, b | prescribed, Euler and BDF2: 1e-9 of a radian a step; 3.2 pitches; a reversal through zero that crosses a pitch on both sides; each against its mirror turned the other way: velocity, pressure, angle | 1e-10 | tolerance table, "same discrete problem by two routes" (1e-8), tighter | 1e-12 | 100 | code verification |
| M2 | a, b | solved, explicit and implicit, Euler and BDF2, the fluid torque acting: the rotor starts forwards, turns back through zero and ends past -2 pitches | 1e-10 | as M1 | 1e-11 | 10 | code verification |
| M3 | a, b | the same motion as an expression and as a solved motion of a very heavy rotor under a constant torque, walls at rest, over image changes in both directions | 1e-8 | tolerance table, two routes | 1e-10 | 100 | code verification |
| M4 | a, b | the angle exactly on -2, -1, 1 and 2 pitches, reached from both sides, the run going on and turning back: the images are those of D1, mirror as M1; and against the angle 1e-13 beside it | 1e-10; 1e-8 | as M1; two routes | 1e-12; 1e-11 | 100; 1000 | code verification |
| C1 | c | M1, M2 and M4: the volume balance of every cell, the divergence of the old flux taken over, the continuity after the step, the sum of the fluxes of each wrap pair | 1e-12, 1e-10, 1e-10, 1e-12 | ADR 0634 and ADR 1286 (their limits of the same quantities) | round-off | 10 | code verification |
| C2 | c | an axial uniform flow on a 3-D sector turned backwards over 3 pitches, Euler and BDF2: velocity and pressure | 1e-10 | ADR 1286 U1, U2 | 1e-13 | 1000 | code verification |
| A1 | b, c | a case with `sector_as_annulus = true`, backwards and with a reversal by an expression, against the full annulus with the same motion, 60 steps, Euler and BDF2 as far as the case allows them | 1e-8 | ADR 1357 (its limit forwards) | 1e-10 | 100 | code verification |
| R1 | d | `sliding_keep_flux_f1251` `s_a` unedited; a prescribed angle of +5e-162 and -5e-162 against 0, on the sector | passes; 1e-12 | acceptance; tolerance table, only rounding separates | 0 | 1 | code verification |
| N1 | a, g | the named pair turned backwards gives the generator's bits; a sector with k-omega SST turned backwards runs its steps | equal; no failure | ADR 1231 S1; acceptance | equal | 1 | code verification |
| K1 | f | a table of cases, each through the check and the run: motions backwards by an expression, solved and at round-off; a constant negative speed; a step over two pitches, forwards and backwards | both accept or the check refuses at the key; the run never stops on an angle | acceptance | all | 1 | code verification |
| B1 | e | meshes of D1 for angles from 0 to 3.5 pitches against `mesh_turned` | every bit | rule 3 | equal | 1 | unchanged default output |
| B2 | e | the existing tests with records of sectors: `sliding_named_interface_f1031`, `sliding_sector_named_interface_f1092`, `motion_mesh_bits_f1065`, `sliding_keep_flux_f1251`, `sliding_reimaging_f704`, `sliding_bdf2_f1047`, `sector_as_annulus_flow_f1293`, `sliding_sector_case_f711` (both), `solved_rotation_implicit_sector_f1067`, `motions_connectors_f1069`, `feature_registry_f1111`, the sliding tests of `rcfd-turb`, `baseline_hashes`; unedited | 0 failed | rule 3 | 0 | 1 | unchanged default output |

Linux: one hosted run of the new tests and of `sliding_keep_flux_f1251`; the rows of bits recorded on Windows are not part of it.

Mutations: MU1 the angle is rounded down instead of towards zero (M1, M4); MU2 the rotor's vectors turn by one pitch forwards whatever the sign (M1); MU3 the old mesh is read one pitch on the wrong side on a change of -1 (M1, C1); MU4 the join of the motion uses `mesh_turned` again
(M1, R1, K1). MU2 is committed as a patch.

Negative control: the mirrored geometry turned the same way, not the other, must differ in velocity by more than 1e-3.

## Decision rule

Done when every row is met on Windows, the new tests pass on Linux and the four mutations are caught. Partial when a clause is missed. Todo when a backward motion still stops a run.

## Not covered

- A constant negative speed written as `angular_velocity` (the question below).
- A solved motion that turns over more than one pitch in a step, and an interface that becomes too skewed on the way: known only in the run.
- The planar slider backwards.

## Open questions for the maintainer

1. **A constant negative speed on a sector.** After this item nothing stands against it but the check. Lifting the refusal changes existing tests; the exact texts follow in addendum 1. (a) Lift it, with those edits. (b) Keep it; the same motion is written as an
   `angle_expression`. Recommendation: (a).

## Amendment 1 (2026-12-23, after the first run at 09af2ce03, before the corrected run)

**First run, kept.** Met: M3 2.37e-13; A1 8.34e-14, 4.91e-14 and 5.96e-14; N1 0 of 2537 values, SST runs; B1 0 of 71; C2 at most 1.43e-14; R1 0; 19 of 20 rows of K1. Missed: M1, M2 and M4 with C1, and one row of K1.

**M1, M2, M4, C1: the tests, not the code.** At the step of 0.04 s that the tests took, the flow diverges whatever the sense of the motion: 1.7 to 1.5e5 in speed within 5 steps, on the uneven and on the uniform nodes. The solver then stops its clock, so the angle fell
back to that of the first steps. A step of 0.01 s stays bounded. Two of C1's limits also asked more than the set-up gives: with 2 non-orthogonal corrections the continuity stands at 5.5e-7, with 14 at 4.3e-14 (measured forwards in formula, over 90 steps, without a mirror); and the flux
taken over in the first step is the start field's, interpolated and not divergence-free (2.6e-3). Changes: `DT` 0.01 with the same angles against time, more steps; 14 corrections; the flux taken over is judged from the second step on; the path of M4 takes 13 steps for each quarter
pitch, so that the wall's speed stays that of the others, its boundaries met exactly as before; every step asserts that the solver has not diverged. No limit changes.

**K1, the planar slider.** The case text gave its two walls no condition, and check and run both refused it there. The text gets the walls. Its row stays.

## Amendment 2 (2026-12-23, after the second run, before the third)

**Second run, kept.** Met: M1 at most 9.69e-15 in velocity and 1.96e-12 in pressure, its control 2.19, C1 on it at most 1.33e-14, 1.12e-13, 1.12e-13 and 9.11e-15; M4 on the boundaries with Euler 4.81e-15 and 8.05e-13; C2, B1, R1, M3, A1, N1 and all of K1. Missed: M2 and M4.

**M4: a second defect, in both senses.** At an angle of rounding below a whole pitch the rotor stands one pitch off the stator, every part of the interface is a wrap pair and no face is direct. The pre-flight of ADR 0112, which reads the direct faces, then stops the run: "no interface faces".
A forward run whose angle rounds to just below a pitch stops in the same way, and so does the planar slider; the check passes such cases. D5: the pre-flight has nothing to read on such a mesh and passes it, its worst angle recorded as 0; the interface is that of the next image at the same place,
which the pre-flight has seen. Every run that did not stop keeps its bits. K1 gets three rows for it: a sector forwards, a sector backwards and the planar slider, each at 1e-13 below a pitch.

**M2: the set-up.** The fluid's moment of inertia is 2.4, the rotor's was 0.05: the fluid carried the rotor to rest at 1.316 pitches, so it never turned back, and the test's own condition on the images failed. The rotor gets the inertia 1 and the torque 1.7. No limit changes.

**Correction.** Amendment 1 says of the numbers for 2 and 14 corrections "measured forwards in formula". They were measured on the pair that is not mirrored, turned backwards at 2 rad/s, over 8 and 90 steps.

## Amendment 3 (2026-12-23, after the third run and its probes, before the fourth)

**Third run, kept.** Met: M1, M2 (at most 1.10e-14 in velocity, 2.84e-12 in pressure, 1.78e-15 in angle; images 1 to -3), C1, C2, B1, R1, M3, A1, N1 and all 23 rows of K1. Missed: M4, in two ways.

**A third defect: BDF2.** `SlidingHistory` turns the wall values of the level before last into the new image by the owners of the present mesh. That older level may have more wrap faces than the present mesh, and the run then stopped with an index out of bounds. D6: the values past the present
mesh's faces, all of them on wrap patches, are left as they are; nobody reads them. Nothing else changes a bit.

**M4 beside the boundary.** The runs 1e-13 above and below the boundary missed 1e-8: 7.55e-5 and 2.29e-6 (Euler), 4.70e-5 and 5.40e-6 (BDF2, with D6). At 7 of the 42 marked angles the interface is direct in one run and a wrap pair in the other, and by default a periodic face is not
discretised as an internal one; that is what `sector_as_annulus` is for (ADR 1357). With its settings and uniform nodes a probe gave at most 1.12e-12. So these runs, and the run they are compared with, take the three settings of ADR 1357 (the implicit partner, the coupled non-orthogonal part and
the seam's transient term) on uniform nodes. The mirror check of M4 keeps the uneven nodes and the defaults. The limit stays.

**Why uniform nodes.** With the implicit partner the path of M4 on the uneven nodes grows without bound after its first reversal (step 232). The sector is not the cause: the full annulus on the same uneven nodes with the same motion gives the same largest speed as the sector, to the five digits
printed, from step 10 to step 234, the growth included. With uniform nodes, or with the lagged partner, it does not grow.

## Amendment 4 (2026-12-23, asked for by the lead, registered before its code)

The two older defects (D5, D6) were found on motions with reversals. These rows ask whether runs that only turn forwards met them, on the old program (d73ce1749, a copy of its tree) and on the new one, with one test file that both compile, `crates/rcfd-api/tests/sliding_forward_f1327.rs`.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| F1 | g | BDF2 forwards over at least three image changes: a constant speed at five step sizes; a solved rotor that speeds up from 1 rad/s | new: every run ends; old: recorded | acceptance (a case that the check accepts runs) | ends | 1 | code verification |
| F2 | g | BDF2, a step of 1.05 pitches, 4 steps | as F1 | as F1 | ends | 1 | code verification |
| F3 | g | Euler, constant speed, steps that divide the pitch evenly (20, 30 and 60 to a pitch) and a speed of a pitch a second written with nine decimals; the planar slider at 1 period a second with steps of 0.1, 0.05 and 0.01 s | as F1 | as F1 | ends | 1 | code verification |
| F4 | g | no flow, the joined meshes alone, both programs' functions being the same there: of the image changes of 200 step sizes over three pitches, the share where the wall history is longer than the present mesh; of 10 to 200 steps to a pitch, the share that lands on a mesh without direct faces | recorded | none, a count | unknown | none | code verification |
| B3 | e | every run of F1 to F3 that ends on the old program: velocity, pressure and face flux on the new one | every bit | rule 3 | equal | 1 | unchanged default output |

A flow that diverges at the large step of F2 is recorded as such on both programs; it is not a miss if both do the same.

## Amendment 5 (2026-12-23, after the first hosted Linux run of the tests, before the corrected code)

**A miss, kept.** On Linux 22 of 23 tests passed. The existing test `sliding_keep_flux_f1251::u_a_rotor_that_stops_and_starts_with_the_opt_in` failed: D4 refused its case. The motion speeds up without end and passes two images in a step at t = 21.55 s, near step 4311; the case says `end_time = 1000.0` and the test runs 120 steps.
`sliding_defect_f1258::u_a_rotor_that_stops_and_starts_with_the_options` has the same case. The refusal is right about a full run, but cases like these ran before, and no existing test is edited here.

**D4, changed (the lead's decision).** A constant speed and the planar slider: an error, looked for in the first 100 000 steps, as before. An `angle_expression`: an error in the first 1000 steps; from step 1001 to step 100 000 a warning at the key, `SV307`, that names the step and the time at which the run would stop, the `end_time` that ends
before it, and, where one was found, a `solver.dt` with which the whole run stays within one image a step. 1000 is a plain bound, chosen so that existing cases keep running, those of the two tests above. The warning is in the list that the check of a case and the start of a run show; it refuses nothing. An angle that is not finite is treated the same.
Check and run then agree in what they say: what the check knows to stop is refused or named, never passed in silence.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| K2 | f | an expression that gets too fast after step 1000: no error; `SV307` at the key; the run stops at the step and time that it names; with its `end_time`, and with its `solver.dt`, no warning is left | exact | acceptance | exact | none | code verification |
| K3 | f | the case of the two tests: no error, one `SV307` at the key, beyond step 1000; and none for the forward and backward expressions of K1 that run | exact | acceptance | exact | none | code verification |
| T1 | f | the time of the errors' and of the warning's look-ahead over 100 000 steps of an expression, each the least of five | 0.1 s | the lead | 0.03 s | 3 | cost |

## Amendment 6 (2026-12-23, after the first run of amendments 4 and 5, before the next)

**The runs.** K1, K2, K3, T1, M3, A1 and N1 met. F1, F2 and F3 end on the new program. The runs named "old program" were void: the two trees shared one target folder, and the old tree's test ran on the libraries of the new one. A probe showed it, a run that went on through a mesh that the old source refuses. The old program gets a target folder of its own; F1 to
F4 and B3 are repeated on it, as registered.

**F3 is too short.** The probe, on the new libraries, shows when a run lands just below a whole pitch: 20 steps to a pitch at the first and third, 60 at the third, the slider with 0.1 s at the first. F4's condition for BDF2 holds at none of its 600 image changes; it did not look at steps that are a simple fraction of the spacing of the nodes, nor at a speed that varies.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| F5 | g | Euler, constant speed, 3 pitches and 2 steps: 12, 20, 24, 30, 60 steps to a pitch; the slider with 0.1, 0.05 and 0.02 s over 3 periods | new: every run ends; old: recorded | as F1 | ends | 1 | code verification |
| F6 | g | the condition of the BDF2 error (the wall history longer than the present mesh, at an image change) at steps of p/q of a pitch, q to 240, from 1/60 to 1/2 of a pitch, and at 200 ramps of the speed, over three pitches: counted; the first three steps and the first three ramps that meet it, run with BDF2 | new: every run ends; old and the counts: recorded | as F1 | few | 1 | code verification |

## Addendum 1: results (2026-12-23)

Windows, release profile, two threads. M1, M2, M4, C1, C2, R1 and B1 are of the fourth run of the library tests, the rest of the case tests at the last commit of the code; the earlier runs and their misses stand in the amendments. One call between the first and the second run repeated the first by mistake (an edit had not been written); it told nothing new.

| Id | Result | Limit | |
|---|---|---|---|
| M1 | velocity 9.69e-15, pressure 1.96e-12; the control, the mirror turned the same way, 2.19 | 1e-10; above 1e-3 | met |
| M2 | velocity 1.10e-14, pressure 2.84e-12, angle 1.78e-15; images 1 to -3, the end near -3.8 pitches | 1e-10 | met |
| M3 | 2.37e-13; images -3 to 1 | 1e-8 | met |
| M4 | mirror 9.08e-15 and 1.98e-12; 1e-13 beside the boundary 1.29e-12 | 1e-10; 1e-8 | met |
| C1 | volume 1.47e-14, flux taken over 1.12e-13, continuity 1.12e-13, wrap pairs 1.11e-14 | 1e-12, 1e-10, 1e-10, 1e-12 | met |
| C2 | velocity 2.45e-14, pressure 6.12e-14 | 1e-10 | met |
| A1 | 8.34e-14 backwards, 4.91e-14 back and forth (Euler), 5.96e-14 back and forth (BDF2, solved) | 1e-8 | met |
| R1 | 0 for +5e-162 and -5e-162 | 1e-12 | met |
| N1 | 0 of 2537 values differ; k-omega SST runs its 60 steps | 0; no failure | met |
| K1 | 23 of 23 rows | all | met |
| B1 | 0 of 71 meshes differ | 0 | met |
| F1 | 7 of 7 end; the old program: 7 of 7 | every run ends | met |
| F2 | ends on both | every run ends | met |
| F3 | 8 of 8 end; the old program: 4 of 8 | every run ends | met |
| F4 | the longer wall history at 0 of 600 image changes; 158 of 191 step counts to a pitch land on a mesh without direct faces within three pitches | recorded | |
| F5 | 8 of 8 end; the old program: 2 of 8 | every run ends | met |
| F6 | 3 of 3 end; the old program: 0 of 3; 12 of 753 step sizes and 0 of 200 ramps meet the condition | every run ends | met |
| B3 | the 14 of 27 runs that ended on the old program: every bit of velocity, pressure and flux | every bit | met |
| K2 | one `SV307`; the run stops at its step 1002, the step and time named; no warning left with `end_time = 1.001`, nor with `dt = 5.235e-4` | exact | met |
| K3 | one warning for the case of the two tests, at step 4311; none for the four expressions | exact | met |
| T1 | an expression: errors 0.0004 s, warnings 0.0154 s; a constant speed: 0.0012 s and 0.0013 s | 0.1 s | met |
| B2 | existing tests, unedited: rcfd-mesh 337, rcfd-fv 230, rcfd-turb 43 passed (before the merge of the lead's branch and amendment 5); rcfd-cli 13, rcfd-mcp 86, rcfd-api 649 with `baseline_hashes`, rcfd-workspace 40 passed (after both); a first rcfd-mcp run failed 15 tests because `rcfd-runner` had not been built | 0 failed | met |
| Linux | 40 of 40, the new tests and `sliding_keep_flux_f1251`, `sliding_defect_f1258`; two earlier runs: stopped at clippy, and 22 of 23 (amendment 5) | 0 failed | met |

**Mutations: 8 of 8 caught.** MU1 the floor in place of the reduction towards zero, MU2 the rotor's vectors turned the wrong way on a backward image change, MU3 the old side of the offset, MU4 the old function, MU5 the pre-flight without D5, MU6 the wall history without D6. MU2 is committed as `crates/rcfd-fv/tests/sliding_backwards_f1327.mutation.patch`.
The mutation patches of other items that touch the changed files still apply. MU7, an expression looked at like a constant speed, and MU8, a look-ahead with steps twice as long as the run's, are of amendment 5: MU7 by K2 and K3, MU8 by K1, K2, K3 and M3.


**The first older defect: ordinary forward runs were hit.** A step ended on a whole pitch, or on a whole period of the slider, and rounding put the angle just below it; the run stopped with "interface pre-flight: no interface faces". That happens where a whole number of steps makes a pitch, for example 20 steps to a pitch at step 20, or the slider at one period a
second with a step of 0.1 s at step 10. Whether an angle lands below is a matter of rounding: 30 steps to a pitch ran through. 10 of the 27 forward runs of F1 to F6 stopped so on the old program. The code came for the sector with F-711 (1d7d5df53, 2026-11-16) and for the slider with F-729 (d9d8bd3a9, 2026-12-05).

**The second: forward runs with BDF2 were hit, seldom.** The run stopped with an index out of bounds at a step into the next image, where the mesh two levels back has more wrap pairs than the one a level back. Constant speeds of 3/80, 6/160 and 7/160 of a pitch a step stopped so, chosen because they meet the condition; a speed that varies did not meet it in 200 ramps.
A step of 1.05 pitches ran. The code came with F-1047 (5ca49d0d7, 2026-12-22). Only the sector was tried.

**Forward runs that ended keep every bit:** by B3, by B1 on the meshes, and by the existing suites, unedited, `baseline_hashes` among them.

**Limits of the check.** It looks at a fixed `solver.dt` only, at the first 100 000 steps; a solved motion that passes more than one image in a step stops in the run.

**BDF2 with an `angle_expression`** stays refused (ADR 1286), so BDF2 backwards in a case file needs a solved motion.

**Seen, not changed here.** (1) `step_explicit` returns without an error when the flow has diverged, and the clock stands still. (2) With the implicit partner on uneven nodes the flow of M4 grows without bound after a reversal, on the full annulus as on the sector (amendment 3).

### Question 37 for the maintainer: a constant negative speed on a sector

The library runs it now; only the check refuses it. (a) Lift the refusal, with the edits below. (b) Keep it. Recommendation: (a). The edits, each in full:

1. `crates/rcfd-api/tests/feature_registry_f1111.rs`: remove the row `("sl_sector_forwards", "sliding", r#"{"mesh": {"generator": "annulus_3d_sector_cylindrical_interface", "sliding": {"angular_velocity": -1.0}}}"#, r#"{"mesh": {"sliding": {"angular_velocity": -1.0}}}"#, "mesh.sliding.angular_velocity", r#"turns forwards only"#)`; and in `crates/rcfd-api/rules/feature_registry.json` the condition of that id.
2. `crates/rcfd-api/tests/sliding_named_interface_f1031.rs`: remove from `BASE_B2` the entry `"line 16: mesh.sliding.angular_velocity: the rotor sector of annulus_3d_sector_cylindrical_interface turns forwards only: angular_velocity >= 0 (the periodic sliding re-images the rotor one pitch forwards, ADR 0634, ADR 0646)"`, its type `[&str; 5]` to `[&str; 4]`, and the case `se("-1.0"),` that it belongs to.
3. `crates/rcfd-api/tests/sliding_sector_case_f711.rs`, `e1s_refusals_are_located`: remove the first row, `(base.replace("angular_velocity = 1.0", "angular_velocity = -1.0"), "mesh.sliding.angular_velocity",)`.
4. `crates/rcfd-cli/tests/sliding_sector_case_f711.rs`: remove the test `c2_validate_locates_the_negative_angular_velocity`.
5. `crates/rcfd-api/tests/motions_connectors_f1069.rs`: remove the row `("a negative speed on the sector", sector_text, "motions.rotor.angular_velocity", "angular_velocity ="),` and the binding `sector_text`; `assert_eq!(rows.len(), 17)` becomes `assert_eq!(rows.len(), 16)`.
6. `crates/rcfd-api/tests/sliding_sector_named_interface_f1092.rs`, `r1_named_sector_refusals_are_located`: remove part (a), the negative speed `"-1.0"` on the declared pair refused at `mesh.sliding.angular_velocity` with "interface pair 'stage'".
7. This item's `crates/rcfd-api/tests/sliding_backwards_case_f1327.rs`, K1: the rows of a constant negative speed expect a run that ends.

### Size (agent), actual

partial after the first hand-back, now done; 0 further registrations; 1 heavy run (the suites); 1 question for the maintainer; the bytes read were not counted.

### For the lead: roadmap entries

Proposed status: done.

> ADR 1398, 2026-12-23, done: a motion turns a periodic rotor sector backwards, by any amount and with reversals, prescribed (angle_expression, Euler) or solved (Euler and BDF2). The run equals the mirrored geometry turned forwards within 1.1e-14 in velocity and 2.9e-12 in pressure, and the full annulus within 8.4e-14; a rotor at rest whose angle is -5e-162 runs on Windows and Linux. Two older faults also stopped ordinary runs that only turned forwards and are mended: "no interface faces", where a step ended on a whole pitch or period and rounding put the angle just below it (sectors since F-711, 2026-11-16; the planar slider since F-729, 2026-12-05); and an index error with BDF2 on a sector at a step into the next image, for a few step sizes that are a simple fraction of the pitch (since F-1047, 2026-12-22). Of 27 forward runs 13 stopped on the old program; the 14 that ended keep every bit. The check refuses a motion that passes more than one image in a step, a constant speed within 100 000 steps, an expression within 1000; later steps of an expression are the warning SV307, which names the step, the time and how to avoid it. A constant negative angular_velocity stays refused (question 37 of the maintainer). 8 of 8 mutations caught.

> Proposed new item: "A step that diverged is an error of step_explicit". Deps F-1065. Acceptance: Every limit not stated here is registered in the ADR before the run. rcfd_fv::motion_mesh::step_explicit returns Ok today when the flow has diverged, and the clock of the solver stands still. It returns an error that names the step, the time and the divergence, and the caller's mesh and angle stay those of the last good step; the implicit step (step_implicit) and the dynamic mesh are looked at for the same and mended or shown right; a case run in the service still ends with the message it has today; runs that do not diverge keep every bit. At least two mutations.

> Proposed new item: "No growth after a reversal with the implicit periodic partner on uneven nodes". Deps F-1327, F-1293. Acceptance: Every limit not stated here is registered in the ADR before the run. The path of M4 of ADR 1398 (a rotor of 60 degrees sectors at 2 rad/s that reverses on pitch boundaries, uneven nodes along the interface, solver.periodic_partner = implicit with the settings of ADR 1357) grows without bound from step 232 on, just after its first reversal; the full annulus on the same nodes grows in the same way, uniform nodes and the lagged partner do not. The cause is found and shown by a test that switches it alone on and off. Then either the growth is gone, the annulus and the sector staying bounded over at least ten reversals and equal within 1e-8, or the limit is refused or warned about at the key with the measured bound. Defaults keep every bit. At least two mutations.

## Amendment 7 (2026-12-23, after the gate of the landing, before the corrected code)

**A miss, kept.** The gate of the landing merge 066fbf388 was red: `solid_reads_motion_history_f1074`, tests a1, a2 and n1, on main and not edited here. Their case has `angle_expression = "100 [1/s^2] * t^2"`, `dt = 0.005` and `end_time = 100` and makes 60 steps. D4 refused it in `Simulation::new`, because step 227 would move the rotor over two images.
Before F-1327 the case was taken and made its steps. Amendment 5 met the same fault in two other tests, and answered it with a plain bound of 1000 steps chosen from those two; the bound was wrong in kind, since a case that is stepped by hand, or stopped early, never reaches a later step, whatever its number. The run of the existing suites in addendum 1 did not show it:
its selection of test files left out those whose names begin with `solid`.

**D4, changed again (the lead's decision).** `Simulation::new` refuses no case that can make steps. The error stays only where the first step is not possible: it moves the rotor over more than one image, or its angle is not finite. A stop at a later step, within the first 100 000, is the warning `SV307` at the key that gives the motion, now for a constant speed and the planar slider too;
the run stops there with its located error, as before. `EXPRESSION_STEPS` goes. K1 registered the refusal for later steps; its two such rows (a larger jump late in the run; an angle that is not finite) now expect no error, one `SV307`, and a run that stops at the step it names. K2, K3 and T1 stay.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| K4 | f | K1's two rows, a constant speed of 1.5 images a step and the slider at 1.5 periods a step: no error, one `SV307` at the key, and the run stops at the step named | exact | the lead's decision | exact | none | code verification |
| K5 | f | `solid_reads_motion_history_f1074` unedited | 0 failed | rule 2 | 0 | none | unchanged behaviour |
| K6 | f | every case text of `crates/*/tests` that turns or slides a periodic rotor, and of the case files in the repository: a record of what the check says of it. No case that ran before F-1327 is refused; the way of the search is given with its result | none refused | the lead | none | none | unchanged behaviour |

Mutation MU9: the error looks at 1000 steps again (K4 and K5). It is committed as a patch.

### Results of amendment 7 (2026-12-23, code 4137bfa72)

Correction to the text above: not three but ten of the eleven tests of `solid_reads_motion_history_f1074` failed at 066fbf388 (all but n3), every one with the refusal of step 227; the gate shows the same ten and nothing else.

| Id | Result | |
|---|---|---|
| K4 | five rows (the constant speed both by the key and by the motion): no error, one `SV307` at the key, the run stops at the step named, 2, 3 or 4 | met |
| K5 | 11 of 11, unedited | met |
| K6 | no case text outside K1 is refused; below | met |
| K1, K2, K3, T1, A1, M3, N1 | as before, K1 with its two changed and three new rows | met |
| suites | rcfd-api 938, rcfd-cli 22, rcfd-mcp 114, rcfd-workspace 40 passed, 0 failed, `baseline_hashes` among them, no test outside this item edited; clippy clean | met |

**How K6 looked.** The files: every file of `crates/*/tests` whose text holds `mesh.sliding`, `slide_velocity`, `[motions`, `motions.`, `cylindrical_interface` or `angle_expression`, and those selected by name for the sliding, sector, motion, periodic, schema and registry groups. In a probe, not committed, the check wrote down for each case it saw the test, the key and the step at which the run would stop within 100 000 steps,
and all these tests ran with it: 2225 checks. The suites in the table are this run; six files, `baseline_hashes` and the two files of this amendment among them, ran again without the probe: 48 passed. The ignored tests of these files ran with every step taken out, so that their cases are built and checked: 57 checks. Together 182 tests in 44 files have a periodic motion that is known before the run. An ignored test that stops at an
assertion after its first case shows only the cases before it; 6 ignored tests of 150 did not run in the probe. Four tests, besides K1 to K3, have a case that would stop later, all beyond the steps they make: `sliding_defect_f1258` (two, steps 4257 and 4311), `sliding_keep_flux_f1251` (4311) and the case of `solid_reads_motion_history_f1074` (227). They now get the warning. The five case files of the repository outside the ADRs that slide or
turn a rotor pass `rcfd validate`. By its commits, the item has no other new refusal of a case: D5 and D6 only take away stops, and the library refused a step over two images before.

**Mutation MU9** (the error looks at 1000 steps again): caught by K1 with K4 and by ten tests of `solid_reads_motion_history_f1074`; committed as `crates/rcfd-api/tests/sliding_backwards_case_f1327.mutation.patch`. 9 of 9 caught in all.

## Addendum (2026-12-24, by F-1337): the growth seen on M4's path

Point 2 of "Seen, not changed here" and "Why uniform nodes" are explained by [ADR 1446](1446-f1337-registration-growth-on-the-reversing-path-with-the-implicit-partner.md): the growth is the pressure lag of the test's single pressure corrector without relaxation, on the parts of the path that run at 4 rad/s. Neither the reversal nor the implicit partner nor the uneven nodes cause it, and with two correctors, the default of a case, it is gone. No result of this ADR changes.
