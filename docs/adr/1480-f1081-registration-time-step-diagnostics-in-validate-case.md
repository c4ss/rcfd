# ADR 1480: F-1081 registration: the time-step diagnostics TS of validate_case

Status: **REGISTERED 2026-12-24, written before any code of F-1081 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief `docs/adr/briefs/f1081-diagnostics-ts.md` ([the brief](briefs/f1081-diagnostics-ts.md)) and follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1081-diagnostics-ts`, base de2819729 (`lead-batch20-1223`), scratch folder `E:/projects/cfd/w49i-work/f1081-scratch`, one build job.

Size (agent): done; 0; 1; 1; 190052

## The acceptance, by clause

(a) TS101: the rotation per step at the largest speed that the set-up states (initial speed, a limit connector's speed, the balance speed of a table torque against an estimate of the fluid's) above F-1033's limit. (b) TS102: fewer steps per period than a registered count for a connector's `sqrt(k/I)`. (c) TS103: the same for the coupled frequency with the fluid's added inertia, and for the lowest mode of a linked solid case. (d) TS104: explicit coupling with `dt` above the bound of ADR 0941 D10. (e) Each suggestion gives the `dt` that meets the limit. (f) Each fires on a seed and is silent one registered step below its threshold. (g) The shipped examples raise no new warning. From the lead's message: (h) the limit of two pressure correctors on a turning pair (ADR 1455), without repeating SV301, and nothing for BDF2 with central convection (F-1380).

## What was read, and the dependencies

Earlier work on F-1081: none (`git log --all --grep`). The nine documents of the brief; beside them, in part, `motions.rs`, `dynmesh.rs`, `inertia_from.rs`, `setup_graph.rs`, `rules.rs` (SV301) of `rcfd-api`. No external source is new: the 5 degrees are F-1033's, the limit of RP105 (addendum 2).

**F-1077 is partial.** Its open point is which codes the refused set-ups of MO001 to MO007 carry. It does not touch this item: a case that the parser refuses gets no TS code, as it gets no MO code. **F-1033 is done**, but RP105 reads only `mesh.sliding.angular_velocity`: a pair that is turned by a motion shows it the speed 0. TS101 therefore takes a prescribed motion of constant speed as well as the solved ones (more than the clause asks, by one line).

## Design

A module `validate_case/time_step_checks.rs`, called after the motion checks with the finished graph; `check` is `time_step`; every code is a warning (ADR 0941 Q4 for TS104). It gives nothing for a steady case, for a case with an error of the parser, or without a mesh. `dt` is `solver.dt`, with a step control its first value, as for RP105. Each diagnostic has `dt_limit`, the largest step that meets the limit (null where none does), and the numbers it used; the suggestion says `dt_limit` rounded down to three digits.

**Which motions.** A motion is *driven* when `mesh.sliding.motion`, `dynamic_mesh.region_motion` (enabled) or a `sources.<n>.motion` names it; a *part* is the set of solved DOFs that connectors join (ADR 1319). Only parts with a driven motion are looked at: the others are not advanced.

**The inertia** of a solved DOF is `inertia`, `mass` or that of `inertia_from`.

**The walls** of a driven DOF are the patches that load it: the graph's `loads` edges for a sliding pair, `force_patches` or else `moving_patches` for a dynamic mesh. With the velocity `w` of a wall point for a unit rate (`e x r`, or `e`), `n` the normal, `rho = physics.rho`, `mu = rho physics.nu`, and `N` the number of sectors of a rotationally periodic mesh (1 otherwise):

- friction: `S = N int |w - (w.n) n|^2 dA`. A thin layer has `K(s) = S sqrt(rho mu s)` for a rate `e^{st}` (ADR 1274: `2 pi rho L R^3 sqrt(nu s)` for a cylinder).
- pressure: `I_p = N rho int |grad psi|^2 dV`, `psi` the potential with `d psi/dn = w.n` on the walls, 0 where the case fixes a pressure or leaves the velocity `zero_gradient` or `freestream`, and no flux elsewhere (`rcfd_fv::potential::potential_flow`, on the mesh as built, whose sliding pair is joined). `I_p = 0` where `int |w.n| dA` is below `1e-9` of `int |w| dA`; not computed above 200 000 cells or where the potential has no solution, and then taken as 0: the estimate is a lower bound, so a warning is missed, not invented. The diagnostic says so (`pressure_part`).

**TS101** (`solver.dt`): a rotation that turns a mesh (a sliding pair or a dynamic mesh, not a frame, as RP105). The speed is the largest of: the initial or the prescribed constant one; the finite bounds of a `limit` connector against the speed; the balance speed. The balance speed needs a `table` against the speed to ground: from the initial speed on, the root of the sum of the DOF's tables, constants and dampers to ground and of the fluid's `-0.664 S sqrt(rho mu |Omega|) Omega`, found within the table (`refuse`) or beyond it (`hold`), and capped by a limit. The fluid's estimate is the mean friction of a laminar plate whose length is the arc of one radian: friction alone, no pressure, no turbulence, so the speed is rather too high. Above 5 degrees per step it warns: `dt_limit = 5 deg/Omega`.

**TS102** (`solver.dt`), a spring of stiffness above 0: `omega = sqrt(k/I)`, between two DOFs `sqrt(k (1/I_a + 1/I_b))`. **Fewer than 20 steps per period** warns: `dt_limit = 2 pi/(20 omega)`. The count: at 20 steps BDF2 loses `2 pi (omega dt)^3/4` = 4.9 % of the amplitude per period and is `(omega dt)^2/3` = 3.3 % slow; the motion itself, Runge-Kutta of fourth order, loses nothing visible. Euler in the flow loses more; the message does not promise accuracy.

**TS103** (`solver.dt`), the highest frequency of a part: the largest eigenvalue of `K x = omega^2 M x`, `K` of all its springs, `M` the inertias plus, for driven DOFs, `I_p + S sqrt(rho mu/(2 omega))` (the part of the friction in phase with the acceleration, at the frequency without it). Same count. It is lower than the TS102 frequency of a single spring and higher where several springs hold one DOF; it is not given for a part that has a TS102, which asks for a step at least as small in the first case and names the cause in the second. **The linked solid case**: the solid case that a driven motion's `inertia_from` names is the only link of a flow case that `rcfd run` takes ([cosim] is hosted elsewhere). Its lowest elastic mode at rest (`modal_analysis`, one mode, or seven where rigid motions are free, the first above `1e-6` of the seventh) with fewer than 20 steps per period warns too, and says that it matters where the run's loads or its motion history go to that solid. Not computed above 20 000 nodes, with superelements, or where the analysis fails.

**TS104** (`motions.<n>.coupling.scheme`, or `dynamic_mesh.region_coupling.scheme`): the DOF of an explicit sliding pair, or of a loose dynamic mesh. ADR 1274 derives `2 I = dt K(2/dt)` for the pair whose walls take the speed of the end of the step; with the friction above and the pressure part that is `I < I_p + S sqrt(rho mu dt/2)`. On a dynamic mesh the walls take the mean speed of the step, and the bound of ADR 0250 D3 is an added mass of twice the body's: there both terms are halved. `dt_limit = 2 (f I - I_p)^2/(S^2 rho mu)`, `f` 1 or 2, null where `f I <= I_p`: then no step helps. The suggestion is `implicit` (`strong`), or the step. Rotating frames are not judged: their load is that of a flow accelerated as a whole, for which no bound was derived.

**TS105** (`solver.n_correctors`), clause (h), a new code beside the catalogue: `[mesh.sliding]`, `time_scheme = euler`, `n_correctors = 2`, no `max_courant`. The Courant number of the turning, the largest over the rotor zone's cells of `dt/(2 V) sum_f |(Omega x r).S_f|`, is that of a rotor in fluid at rest relative to its mesh. ADR 1455 measured bounded runs up to 7.0 (`piso`) and 9.2 (3 outer iterations) and growth at 7.5 and 9.6, numbers of the frame at rest; that relative to the mesh is 0.89 of them. So it warns **above 6.2** with fewer than 3 outer iterations and **above 8.2** with 3 or more: the last bounded rung. The speed is TS101's, or `mesh.sliding.angular_velocity`. SV301 judges the mesh at rest before a run and was silent in ADR 1455 up to 1.5 times the limit; `validate_case` does not give it. TS105 says only what that estimate cannot see, the turning, and names one mesh at `nu = 1e-5` as its source. Nothing is said of BDF2.

## Checks

`crates/rcfd-api/tests/time_step_diagnostics_f1081.rs`. The annulus is ADR 1274's (`R1 = 1`, `R2 = 2`, `L = 0.1`, `rho = nu = 1`), the channel that of ADR 1319's `CHANNEL`.

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| F1 | a to f, h | a seed for each condition: TS101 initial, limit, table balance, prescribed, dynamic-mesh rotation; TS102 to ground, between two DOFs; TS103 two springs on one DOF, the solid case; TS104 pair by friction, channel by pressure; TS105 `piso`, 3 outer iterations: exactly the expected TS code with path, severity, message, suggestion and `dt_limit`, and no error | 13 of 13 | acceptance | 13 | exact | code verification |
| F2 | e, f | each seed of F1 with a finite `dt_limit` again at 0.95 and 1.05 of it (the registered step is 5 %): silent of that code; fires | every one | acceptance | met | exact | code verification |
| F3 | f | clean neighbours: `implicit` and `strong` for TS104; a motion that nothing names; a steady case; `n_correctors = 3`, `bdf2` and `max_courant` for TS105; a frame for TS101 and TS104 | 0 TS codes of the kind | acceptance | 0 | exact | code verification |
| A1 | c, d | `I_p` of the channel's piston against `rho L A` | 2 % | the column of fluid moves as a whole; the limit is a threshold of this protocol | 1e-6 | large | code verification |
| A2 | c, d | `I_p` of the inner cylinder of an annulus moved sideways, against `rho pi a^2 L (b^2 + a^2)/(b^2 - a^2)`; 64 x 24 cells or finer | 5 % | potential flow between cylinders; a threshold of this protocol, a quarter of the 20 % by which the friction bound of ADR 1274's bracket is known | 1 % | 5 | code verification |
| A3 | c, d | the friction part at `dt = 0.005` of the annulus against ADR 1274's exact 0.0338, and of a quarter sector against the annulus | -20 % to 0; 1e-6 | ADR 1274's bracket 0.025 to 0.042; the same rotor | -7 %; 1e-10 | 2.8 | code verification |
| G1 | d | the annulus run 40 steps, explicit, `I` 0.025 and 0.042: TS104 fires; is silent; largest speed over the start speed | >= 10; <= 1 | ADR 1274 E3 | 5e4; 1 | large; exact | code verification |
| G2 | d | the channel's piston, loose, body mass 0.4 and 0.7 of `I_p`, 40 steps from a start speed: TS104 fires; is silent; the largest speed over the start speed | >= 10; <= 1.05 | ADR 0250 D3; as G1, 5 % for the first step of the flow | 1e3; 1 | large; 1.05 | code verification |
| M1 | c | the solid case's frequency in the diagnostic against the same case run as `modal` | 1e-6 relative | the eigensolver's tolerance 1e-10 on the eigenvalue, with room | 1e-10 | large | code verification |
| S1 | g | every case file under `cases`, `bench` and `examples` that has `[mesh.sliding]`, `[dynamic_mesh]` or `[motions]` and whose mesh is there: TS codes | 0, or each justified by name | acceptance; the lead's message | 0 | exact | unchanged default output |
| S2 | g | the recorded cases and the shipped files of ADR 1319's S1 and S3, those that still have their folder: TS codes, each looked at | each true of its case | the lead's message | a few | exact | code verification |
| B1 | rule 2 | unedited: the test files that call `validate_case` or pin codes, `motion_diagnostics_*`, `setup_graph_f1076`, `rotor_rules_f1033`, `baseline_hashes`, the lib tests of `rcfd-api` and `rcfd-mcp` | 0 failed beyond the base's `steep_faces_f1316::s1` | rule 7 | 0 | exact | unchanged default output |

If a test on `origin/main` pins a list that a TS code enters, the edit is written down and put to the lead, not made.

## Mutations

MU1 the count of steps per period is 10 (F2). MU2 the pressure part is left out of TS104 (F1, G2). MU3 the dynamic mesh is judged without its factor 2 (G2). MU4 the sector number is left out (A3). MU5 the balance speed ignores the fluid (F1, by the speed it expects). MU6 TS105 is given with three correctors (F3). MU1 and MU2 are committed as patches.

## Decision rule

Done when F1 to F3, A1 to A3, G1, G2, M1, S1 and B1 hold and every mutation is caught; partial otherwise. S2 is recorded; a TS code there that is not true of its case is a miss.

## Not covered

Turbulent friction (the molecular viscosity is used: the bound of TS104 is then too low). DOFs beyond the driven one in the balance speed. Pre-stressed or rotating modes. `[dynamic_mesh.six_dof]`, whose set-up is not of `[motions]`. The sprung mode's damping. BDF2 with central convection (F-1380).

## Amendment 1 (2026-12-24, after the first run, before the corrected code)

The first run of F1 to F3, A, G, M1 and S1 met M1, S1 and 11 of the 12 bounds of F2 that it reached; F1 gave 9 of 13, F3 7 of 8, G 2 of 4, A stopped. These misses are kept here. No limit of the table is moved.

**A fault of the design, found by G1.** The rotor of 0.025 did not grow although TS104 fired. The seed's mesh has wall cells of 0.125, whose centre is 0.0625 from the wall, while the layer that a step moves is `sqrt(nu dt/2)` = 0.05. The solver takes the friction over that distance, so it cannot be larger than `mu/delta`, `delta` the distance of the wall cell's centre. **The friction of a face is therefore the smaller of `sqrt(rho mu s)` and `mu/delta`**, with `s = 2/dt`: the friction term of TS104 is `(dt/2) N sum_f |w_t|^2 A min(sqrt(2 rho mu/dt), mu/delta)`, and `dt_limit` is its root, found by bisection. In TS103 a face counts only where its layer `sqrt(2 nu/omega)` is at least `delta`. Without this a mesh of ordinary wall spacing would be warned of with a bound far too high. A new row:

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| G3 | d | the annulus with the wall cells of 0.125 at `dt = 0.001`, 40 steps, `I` 0.003 and 0.009: TS104 fires; is silent (without the wall distance it would fire, bound 0.0140); the largest speed over the start speed | >= 10; <= 1 | as G1 | 1e2; 1 | 10; exact | code verification |

and a mutation: MU7 the wall distance is left out (G3).

**A fault of the code.** The settings leave out keys at their default (`against = "speed"`, `min`, `max`), and the module read them as "" and 0, so TS101 did not see the limit and the table. Absent now means the default.

**Defective set-ups of the test.** (1) The generated channel is `lx/nx` = 0.05 deep, not 1: `rho L A` is 0.01 and the piston's masses are multiples of that. (2) The seed of the light rotor compared a wall of 48 chords with a circle (1.006 % against 1 %): it is compared with the polygon. (3) The frame of F3 needs `pimple`. (4) G1 runs on ADR 1274's own mesh (144 and 120 around, 16 and 8 across), whose wall cells resolve the layer; the seeds take 16 and 8 across.

**Two narrower readings.** A sliding pair with `rotor_walls = "rest"` has no wall that turns: its fluid is not estimated. The sectors multiply the fluid's load on a sliding pair only, as in the run.

## Amendment 2 (2026-12-24, after the second run): two set-ups of the test

The second run met A1 (1e-8), A2 (-0.15 %), G2, G3, G1 at 0.025 and S1. It missed the other rows for two faults of the set-up; no limit and no line of the design changes. (1) A mesh of 48 around with 16 across is refused (VC110, 76 degrees), so the seeds did not load: the seeds take 4 and 4 across again, and the light rotor, its implicit neighbour and A3 take ADR 1274's mesh (144 and 120, 16 and 8; the sector a quarter of it). (2) G1 at 0.042 grew by 3.8: the case lacked `solver.component_diagonal = "corrected"`, which ADR 1274's case has. With the default `averaged` the torque beside symmetry planes is too large (ADR 1233, probe 2; F-1223), so the rotor is unstable at a larger inertia than TS104 says. The key is set as in ADR 1274; what the default does to TS104 is stated in the results.

## Amendment 3 (2026-12-24, after the third run and a probe): amendment 2 gave a wrong reason for G1

The third run met every row but G1 at 0.042, whose growth of 3.761 was the same to the last digit: `component_diagonal` was not the cause. A probe of 80 steps shows the cause. The test starts a turning wall in fluid at rest, whose friction in the first step throws the rotor to -3.76 once; after that it decays (0.044 at step 79). From the Couette field, with which ADR 1274 starts, the speed never exceeds its start at 0.034, 0.038, 0.042, 0.05 and 0.07, and from rest every one of them decays too. So the bound is right on both sides, and the set-up was not ADR 1274's. G1 and G3 start from the Couette field; limits as registered. The first step after an impulsive start is no matter of stability, and TS104 does not speak of it.

What amendment 2 expected of `component_diagonal = "averaged"` is not so either: with it the speed decays faster (F-1223), but 0.025 grows and 0.034, 0.038 and 0.042 do not, as with `corrected`.

## Amendment 4 (2026-12-24, after S2 and B1): the faces of the stator

S2 gave a TS code on ten distinct cases of existing tests. Eight were run on, 200 steps each. One warning, on the set-up that two of them share, is **not true, a miss of S2**: an annulus whose wall `zmin` closes rotor and stator (`motions_connectors_f1069`, `f1`; `setup_graph_f1076`, `g2`), inertia 1. TS104 asked for 1.208, and the run is smooth. The friction was summed over the whole patch, but only its rotor faces turn and load the motion. **On a sliding pair the walls are the faces of the rotor zone's cells**; a stator face of the same patch has no flux and no friction. F3 gets a row, the annulus with that wall and inertia 1: no TS104 (with the stator's faces it would fire), and a mutation MU8: the stator's faces are counted (F3). S2 runs again.

B1 found one existing test that pins a list which a TS code enters: `inertia_inside_project_f1261`, `e1`, holds the digest of three whole `validate_case` replies. It is on `origin/main` and is not edited; the results say what would have to change.

## Amendment 5 (2026-12-24, after S2's longer runs on hosted machines): the outer iterations of TS105

The two recorded cases that TS105 names and that were still open were run on (run 51581344904). Both warnings are true: with 2 correctors they diverge at steps 4 and 336, with 3 and 4 they stay bounded. **But the step that TS105 gives as `dt_limit` was wrong for one of them, a miss.** That case has 20 outer iterations; it diverges at step 10 at a Courant number of 6.25 too, where the design allows 8.2. A probe of the same mesh (`sliding_turned_axis_f1209`, `nu` = 0.01, 200 steps, 2 correctors; run 51588143815):

| Outer iterations | Bounded at | Diverges at |
|---|---|---|
| 1 | 6.25 | 8.13 (step 122) |
| 2 | 5.00 | 6.25 (step 29) |
| 3 and 5 | 8.13 | not reached |
| 10 and 20 | 5.00 | 6.25 (steps 13 and 10) |

All six are bounded at 12.5 with 3 correctors. ADR 1455 measured one outer iteration and three, and the design took the first for two and the second for all above three. **The limit is now 6.2 for `piso` and one outer iteration, 8.2 for three to five, and 5.0 for two and for six or more**; between five and ten nothing was run, so the lower number holds there. The message names both ADRs and no longer one viscosity.

F1 and F2 each get two rows, 20 and 2 outer iterations at a Courant number of 5.73 with the limit 5.0: 15 of 15 and 14 of 14. F3 gets one, 5 outer iterations at 5.73: silent. MU9: two and many outer iterations keep the old limits (F1). In S2 one more recorded case can now be named, the same mesh at the speed 60 and a Courant number of 7.5 with 20 outer iterations; it is run on. The other 23 recorded cases with 2 correctors, Euler and those outer iterations turn at 20 or slower and are far below 5.

## Addendum 1: results (2026-12-24)

The program is that of amendment 5. During the last local suite the maintainer decided that tests run only in pull requests. **What this cut off:** the local B1 (70 binaries of `rcfd-api`: 579 tests passed, 1 failed, the one named below) and the longer runs of two cases that TS105 names. Everything since ran on hosted machines, on the merge with `lead-batch20-1223` at 9f405c31f. The numbers of A, G and M1 below are those of Windows with the program of amendment 4, which amendment 5 does not touch; S2 is of that program too. The runs: 51599611353, the final program with every test file that reads diagnostics; 51599610623, the item's own tests on Linux and the mutations; 51581344904 and 51588143815, the cases of TS105.

| Id | Result | |
|---|---|---|
| F1 | 15 of 15 seeds give exactly the expected code, path, message, suggestion and `dt_limit` | met |
| F2 | 14 of 14 are silent at 0.95 and fire at 1.05 of the limit | met |
| F3 | 10 of 10 silent, the stator wall of amendment 4 included | met |
| A1, A2 | the piston 1e-8; the inner cylinder -0.15 % | met |
| A3 | friction -7.1 % of the exact value; the quarter sector 1.6e-15 | met |
| G1 | inertia 0.025 fires and grows by 1.7e8; 0.042 is silent and never exceeds its start | met |
| G2 | body mass 0.4 of `I_p` fires and grows by 103; 0.7 is silent, 1.0 | met |
| G3 | 0.003 fires and grows by 4.4e8; 0.009 is silent, 1.0 | met |
| M1 | 30.150112405 Hz in both | met |
| S1 | one shipped case has a sliding pair, a dynamic mesh or motions and a mesh in the repository, `bench/speed/c11_sliding_annulus.toml`: silent | met |
| S2 | below | **missed twice**, both corrected (amendments 4 and 5) |
| B1 | below | 921 tests, **1 failed**, the one named below |

**S2.** 665 set-ups (423 recorded cases with motions or a sliding pair, 242 shipped files); 143 of them have no mesh or do not parse where they were replayed and were not judged. No shipped file has a TS code. The recorded cases with one, each run on for 200 steps unless said:

| Case, from | Code | Is it true? |
|---|---|---|
| light rotors, 2 cases | TS104, inertia 0.01 against 0.0314 | yes: one stops at step 6, one diverges at step 13 |
| flap | TS104, 0.5 against 1.42 | yes: diverges at step 27 |
| light rotor with a blade's inertia, 1.7e-5 | TS104 and TS103 | not run on; the inertia is 1/1800 of the estimate and the mode has 0.15 steps per period |
| sliding pair, Courant number 12.5, 1 outer iteration | TS105 | yes: diverges at step 34; steady with 3 or 4 correctors or half the step |
| sliding pair, Courant number 12.5, 20 outer iterations | TS105 | yes: diverges at step 4; steady with 3 or 4 correctors. Its `dt_limit` was wrong (amendment 5) |
| sliding pair, Courant number 11.5, `piso` | TS105 | yes, slowly: bounded for 200 steps, diverges at step 336; with 3 or 4 correctors or half the step bounded for 600 |
| the same, Courant number 7.5, 20 outer iterations (named since amendment 5) | TS105 | yes: diverges at step 9; steady with 3 correctors, and with 2 at 0.65 of the step |

Before amendment 4 one more set-up was named, wrongly (its stator's faces were counted); it is silent now.

**B1.** The 153 test files of `rcfd-api`, `rcfd-mcp`, `rcfd-cli` and `rcfd-workspace` that read `validate_case` or diagnostics, unedited, with `baseline_hashes`, on Windows: 920 passed, 1 failed (run 51599611353). The lib tests of the crates and the files that read no diagnostics were not run on the final program; they passed on the program before amendment 4 (`rcfd-api` 938 passed and 2 failed, `e1` and the base's `steep_faces_f1316::s1`, since answered; `rcfd-mcp` 220, `rcfd-cli` 31, `rcfd-workspace` 31 passed).

**The one existing test that a TS code reaches.** `crates/rcfd-api/tests/inertia_inside_project_f1261.rs`, `e1_cases_inside_the_project_keep_their_bytes`, holds the digest of three whole `validate_case` replies of a light rotor; the replies now also have a true TS103 and TS104. The run digests are the recorded ones, and with the TS call taken out the first digest is the recorded one too. The test is on `origin/main` and is **not edited**; it fails until the maintainer answers question 1.

**Mutations:** 9 of 9 caught (Linux, run 51599610623): MU1 by F1 and F2, MU2 by A, F1 and G, MU3 by G, MU4 by A, MU5 by F1, MU6 by F3, MU7 by G, MU8 by F3, MU9 by F1 and F2. MU1 and MU2 are committed as `time_step_diagnostics_f1081.mutation.patch` and `time_step_diagnostics_f1081_pressure.mutation.patch`. Every committed patch applies.

**Misses, kept.** The design left out the wall distance in the friction (amendment 1) and counted the stator's faces (amendment 4); the code read left-out keys as 0 (amendment 1); TS105 took the limits of one and three outer iterations for all counts (amendment 5); amendment 2 gave a wrong reason for G1 (amendment 3).

**Not shown.** Turbulent friction (the bound of TS104 is then too low). TS105's limits rest on two meshes, and between five and ten outer iterations on none. DOFs beyond the driven one. A frame is not judged by TS101 and TS104. Above 200 000 cells the pressure part is left out and the reply says so. On Linux only the item's own seven tests ran (all pass).

### Questions for the maintainer

1. May `e1` of `inertia_inside_project_f1261.rs` leave the TS codes out, as line 187 does for SV305 and as was answered for RP106? The edit is that line: `r.diagnostics.retain(|d| d["code"] != "SV305" && d["check"] != "time_step"); // F-1223, F-1081`. No recorded number changes. The edit was tried on a branch that is never merged (run 51588069542): the whole file passes. Recommended: yes.
2. May the description of the tool `validate_case` name the TS codes, as it names the others? It is in `crates/rcfd-mcp/src/project.rs`, `docs/mcp-tools.md` and the golden `crates/rcfd-mcp/tests/golden/tools_list_project_f270.json`. The sentence to add after that of the motions: "On the time step (warnings, with dt_limit): TS101 a mesh that turns more than 5 degrees a step, TS102 a spring and TS103 a coupled or solid mode with fewer than 20 steps per period, TS104 an explicit coupling below the inertia that the fluid needs at this step, TS105 a sliding pair too fast for two pressure correctors." Recommended: yes. Without it the codes still arrive with their own text.

### Size (agent), actual

done; 0 further registrations, 5 amendments; 3 heavy local runs (the suites twice, the mutations); 2 questions, to the maintainer; the bytes read were not counted.

### For the lead: roadmap entries

Proposed status: done.

> ADR 1480, 2026-12-24, done: validate_case warns of a time step that is too large for what moves, with the step that meets the limit in dt_limit. TS101 a mesh that turns more than 5 degrees a step at the largest speed that the set-up states, TS102 a spring with fewer than 20 steps per period, TS103 the same for the frequency coupled with the inertia of the fluid and for the lowest mode of a linked solid case, TS104 an explicit coupling whose inertia is below what the fluid needs at this step, TS105 a sliding pair too fast for two pressure correctors with Euler. TS104 was checked against runs on both sides of its bound. No shipped case gets a warning. BDF2 with central convection gets none before the result of F-1380. Not judged: turbulent friction, freedoms beyond the driven one, rotating frames. 9 of 9 mutations caught.

## Addendum 2 (2026-12-24): a citation taken out

"What was read" cited a paper by its arXiv number for the 5 degrees of TS101, with no place in it. The author of this record did not read that paper; the number was copied from the text of RP105. The citation is taken out there. The source of the limit in this record is F-1033's rule RP105, and the limit is unchanged. The message of TS101 still names the paper and the section, word for word as RP105's message does; that reference is F-1033's reading, not checked again here.

**The proposed status of addendum 1 was wrong.** The decision rule asks for B1, and B1 does not hold while `e1` fails: the item is partial until question 1 is answered and `e1` passes. The amendments stand in the way of a proposal "done" as well (`scripts/apply_proposals.py check`); the lead decides that by the registered rule.

### For the lead: roadmap entries, in place of those of addendum 1

Proposed status: partial. Gap: The registered row B1 does not hold yet: e1 of inertia_inside_project_f1261 holds the digest of whole validate_case replies that now also have a true TS103 and TS104, and waits for the maintainer's answer to question 1 of ADR 1480.

> ADR 1480, 2026-12-24, partial: validate_case warns of a time step that is too large for what moves, with the step that meets the limit in dt_limit. TS101 a mesh that turns more than 5 degrees a step at the largest speed that the set-up states, TS102 a spring with fewer than 20 steps per period, TS103 the same for the frequency coupled with the inertia of the fluid and for the lowest mode of a linked solid case, TS104 an explicit coupling whose inertia is below what the fluid needs at this step, TS105 a sliding pair too fast for two pressure correctors with Euler. TS104 was checked against runs on both sides of its bound. No shipped case gets a warning. BDF2 with central convection gets none before the result of F-1380. Not judged: turbulent friction, freedoms beyond the driven one, rotating frames. 9 of 9 mutations caught.

## Note of the lead (2026-12-25): F-1081 is done

Row B1 holds: `e1` of `inertia_inside_project_f1261`, edited on the maintainer's word, passed in pull request 94 (run 51658853685).
