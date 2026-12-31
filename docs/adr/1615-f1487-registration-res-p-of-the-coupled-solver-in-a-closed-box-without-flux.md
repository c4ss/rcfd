# ADR 1615: F-1487 registration: `res_p` of the coupled solver in a closed box without flux

Status: **PARTIAL 2026-12-27** (addendum 1), on main since 2026-12-31 (addendum 2); registered on 2026-12-27 before any code and any run of F-1487. Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1487-res-p-closed-box.md` ([the brief](briefs/f1487-res-p-closed-box.md)). Rules: `docs/process/agent-rules.md`, version 10. The branch is based on that of F-1482 ([ADR 1608](1608-f1482-registration-the-coupled-solver-on-a-mesh-one-cell-deep.md)).

Size (agent): done; 0; 0; 0; 60000

## The fault

`CoupledSolver` reports `res_p = R / F`. `R` is the sum over the cells of the absolute continuity residual, `F` is half the sum over the faces of the absolute flux. A run with `algorithm = "coupled"` has converged only when `res_p` is below `solver.tolerance_p` (default 1e-6).

In a closed box of one row of cells whose walls let nothing through, no face has a flux in the solution. `F` is then nothing but the missing mass, and `R / F` is a number of order 1 however well the system is solved. In F-1485 it stood at 0.618, and at 0.616 with a linear tolerance of 1e-10. Such a case never converges, though its velocity stands still. At the default linear tolerance it runs on until the fault of F-1482 makes it diverge.

## Design

`F` gets a lower bound, a share `S` of what the speeds could carry:

- `G = S * U * A`, with `U` the largest speed in the cells and on the boundary at the start of the iteration, and `A` half the sum of the areas of all faces that are not `empty`.
- If `0 < F < G` and `G` is finite, then `res_p = R / G`. In every other case it is the expression of today.

`F = 0` stays as today, so that the first iteration of a run from rest reports what it does now.

**`S` is one of 1e-4, 1e-5 and 1e-6.** The largest of them is taken for which no iteration of an existing test has `0 < F < G` (row P1). If there is none, the rule becomes opt-in, as the lead asks. The choice is written in an amendment before the code.

## From which side bits may change

- Only `res_p` changes, and only in an iteration with `0 < F < G`. The velocity, the pressure and the flux of an iteration do not depend on it.
- It only gets **smaller**. So a run may end earlier than today, by converging, and never later.
- What reads it: the test for convergence, the monitor `res_p`, the event `iteration`, the restart file, the watch for growing residuals (`residual_growth`), the conditions of `convergence.*`, and the rule of the rotor outlet, which looks at `max(res_u, res_p)`. In an iteration with `0 < F < G` all of these may see another number.
- A case that converges earlier has other fields than today at its cap. That is the purpose, and it can happen only where `res_p` is the last criterion open.

## What holds a coupled `res_p` or iteration count today

Listed by searching all tests, cases, goldens and stored runs for `CoupledSolver` and for the value `coupled` of `solver.algorithm`, and reading the lines that use the residual, the number of iterations or a digest. A mesh of several rows has a flux through its inner faces that is a sizeable share of `U * A`; whether it is always above 1e-4 is measured, not read (row P1).

| Where | What it holds | Mesh | By reading |
|---|---|---|---|
| `rcfd-api` `baseline_hashes`, `cavity-coupled` | **59 steps and a digest, one for each system** | cavity, many rows | keeps: the flux is not small |
| `rcfd-mcp` `build_mesh_f1088`, `build_mesh_same_transform_f1088` | the same 59 steps and digest | the same cavity | keeps |
| `rcfd-api` `coupled` | converges at 1e-7; the field against `simplec` | cavities 20 x 20 and 12 x 12 | keeps |
| `rcfd-api` `coupled_cht`, `coupled_solids_f1275`, and `coupled_solids_start_f1275` of `rcfd-mcp` | targets 1e-10, fields; natural convection in a closed cavity, a duct | many rows; from rest | keeps; the first iterations from rest are the ones to measure |
| `rcfd-api` `coupled_steady_f1130`, `coupled_steady_c2_f1130`, `coupled_steady_c2_tight_f1130`, `coupled_iteration_cost_f1192` | converges to 1e-8 within 500 steps, `res_p` printed; most are ignored records | channels, a cavity | keeps |
| `rcfd-fv` `coupled_segregated_f1130`, `coupled_iteration_cost_f1192`, and a unit test in `coupled.rs` | stop at `res_p` below 1e-12, **ratios of iteration counts** | cavities of 8 to 32 rows, a channel | keeps |
| `rcfd-fv` `coupled_open`, `coupled_solid`, `coupled`, `w36b_nan_reports`, and `nonfinite_residual_f1489` and `coupled_shapes_f1485` of the pull requests 1470 and 1471 | stop at the change of the velocity; no `res_p` | - | `res_p` is not read |
| `rcfd-api` `wall_offset_case_f1447`, `f126_interfaces_transient_coupled` | fields after a set number of steps, or to 1e-10 | rings, a wedge | swirl with little flux across is the case to measure |
| `rcfd-api` `bfs_step_re800_f969` | `max(res_u, res_p)`; ignored records | a step with inflow | keeps |
| `rcfd-api` `w36b_coupled_guard` | ends as diverged, at iteration 1 in one | cavity | keeps: the values are not finite or the flux is large |
| `rcfd-api` and `rcfd-fv` `coupled_one_cell_f1482` | converges, or is told once | **one row, but turning sides, so with a flux** | keeps |
| the other tests that name `coupled` (`actuator_disk`, `bc_catalogue`, `gradient_equations_f291`, `mixing_plane_run`, `numbering_*`, `particles_two_way`, `per_component_f1234`, `pressure_interp_f246`, `properties`, `sources`, `symmetry_*`, `w36b_limiter`, `w37a_velocity_correction`, `exp_rot_pab`, the feature registry) | that the solver refuses a setting, or a short run compared with itself | - | holds no value |
| `cases/`, goldens, stored runs | no case file has `algorithm = "coupled"`; the golden `tools_list_project_f270.json` has the word in a description only | - | nothing |

**By reading none of them changes.** The first run measures it.

## The family

24 case files, none run before: closed boxes of one row, 1 m long, through whose walls nothing flows, `central`, from rest. 16 and 40 cells; the height of a cell 1.5 and 3 times its length; `nu` 1, 100 and 1e4 m2/s; the upper side moving at 1 m/s (`lid`), or both long sides against each other (`shear`). Four controls with a flux through the walls: all sides turning (`spin`), 16 cells, both heights, `nu` 1 and 100.

Each runs at `tolerance_u = 1e-10` and `tolerance_p = 1e-6` for at most 400 iterations, once with `pressure_rel_tol = 1e-10` and once with the default 1e-3. The reference is the solver itself with 1e-10 after exactly 400 iterations.

## Checks

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| P1 | today's code, all existing tests with a coupled solver: the iterations with `0 < F < S U A` | none for the chosen `S`; the smallest `F / (U A)` is reported | the lead's message | 1e-3 | 10 for 1e-4 | code verification |
| P2 | today's code: how many of the 24 do not converge with `pressure_rel_tol = 1e-10` | at least 10, else the evidence is thin and the item ends partial | as in ADR 1617 | 24 | 2.4 | code verification |
| V1 | new code: the 24 with 1e-10 converge | all | the item: a closed box without flux converges when it is solved | near iteration 20 | exact | code verification |
| V2 | every run of the 28, at either linear tolerance, that converges: its velocity from the reference, over the largest speed of that | `<= 1e-8` | [tolerances.md](../process/tolerances.md), same discrete problem by two routes | 1e-10 | 100 | code verification |
| V3 | the 28 with the default linear tolerance: how many converge, on both codes; what the others say | reported | - | most converge before the growth starts | none (reported) | code verification |
| V4 | the four controls: iterations, `res_p` of every iteration and the fields | equal bits on both codes | bit identity | equal | exact | code verification |
| B1 | the existing tests with a coupled solver and `baseline_hashes`, unedited, on the new code | pass | rule 3 | pass | exact | unchanged default output |

V2 is the row that can show a run that now ends too early.

A committed mutation takes the lower bound away; V1 must fail.

**Decision rule.** Done if V1, V2, V4 and B1 hold, P2 is at least 10, and the mutation is caught. If P1 leaves no `S`, or an existing test changes in the second run, the rule becomes opt-in by an amendment, and the lead is told. If V2 misses, the change is dropped.

**Runs.** The first is on today's code with a scratch record of `F / (U A)`, and gives P1 and P2. The second has the code and gives all other rows. One job each, on ubuntu-24.04. Windows is left to the checks of the pull request; the 59 steps of `baseline_hashes` are pinned on both.

**Not covered.**

- Fluid at rest in one row. There `U` is itself rounding, so there is no scale to compare with.
- `SimpleSolver`, whose `res_p` is another expression, and the transient solvers.
- The linear solve that leaves the mass balance unsolved (F-1482, F-1491). A box that diverges for that reason before it has converged still does.

## Cost

Two jobs of at most 60 minutes, 2 job hours.

## Amendment 1 (2026-12-27, after the first run, before the code and the second run): the rule becomes opt-in

**The first run**, [52105685995](https://github.com/c4ss/rcfd/actions/runs/52105685995), on the code of today: 17808 iterations of 54 tests, and the family.

P1. Every `S` touches iterations of existing tests:

| `S` | Iterations with `0 < F < S U A` | Tests |
|---|---|---|
| 1e-4 | 587 | 6 |
| 1e-5 | 559 | 4 |
| 1e-6 | 542 | 4 |

- Nearly all belong to two tests of `coupled_one_cell_f1482` in `rcfd-fv`: `c3_a_box_that_did_not_settle` (339 at 1e-6) and `w2_other_boxes_one_cell_deep_settle_or_are_told` (199). They are closed boxes of one row, so the fault itself, and they do not read `res_p`.
- `t6_coupled_frozen_rotor_taylor_couette` and `t11_coupled_frame_against_no_frame` have it in iteration 1 only, where `F` is 6e-17.
- With 1e-4 there are two tests more, on fluid at rest, in iterations 4 to 7.
- In the other tests the smallest `F / (U A)` is 4.1e-4, in `coupled_iteration_cost_f1192`. The reading above missed the rows of `coupled_one_cell_f1482`: its boxes with resting sides have no flux.
- **Not measured:** `coupled_solids_start_f1275` of `rcfd-mcp`. Two of its tests stopped at once because the job had not built the program `rcfd`. The second run builds it first.

No `S` is left, so **the rule becomes opt-in**, as registered. By reading, no assertion of those tests would change; that does not alter the rule.

P2. **18 of the 24 do not converge, at least 10 were asked: met.** The parts differ, and the registration did not foresee it:

- `lid`, 12 of 12 do not converge, with `res_p` between 0.15 and 0.96. This is the fault.
- `shear`, 16 cells: 6 of 6 converge in step 1 with `res_p = 0`. The two sides cancel in the one row, the fluid stands still, and the case says nothing.
- `shear`, 40 cells: 6 of 6 do not converge. In four of them `res_p` is below 0.005 as printed (0.00), so `res_p` is not what keeps them open; `res_u` is, which divides rounding by rounding there. No rule for `res_p` can help these four.
- `spin`: three of the four controls do not converge at 1e-10 either, with `res_p` near 1e-13. The test file demanded that they do, which the registration never said. That demand goes.

**The setting.** `solver.residual_norm` gets one more value, `speed`, for `algorithm = "coupled"` only; with any other algorithm it is an error that names the key. It is the rule of the design with `S = 1e-4`. No existing run can have it, so P1 does not limit `S`; the largest registered one is taken, since it asks the least of the linear solve, and V2 judges whether it is too large. The default `reference` keeps every bit. The other values stay without effect on `coupled`, as today.

**New cases that decide.** `shear` was a poor choice, so 12 boxes are added that no run has seen: `drag`, the upper side at 1 m/s and the lower at 0.5 m/s in the same direction, with the same sizes and viscosities.

**The rows of the second run.** V2 and V3 keep their limits, with the key, and now span 40 cases. V1 as registered is still counted and reported; from the numbers above it must miss for four `shear` cases at least. What decides in its place:

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| V1a | with the key and 1e-10: every closed box whose `res_u` is below `tolerance_u` in some iteration converges within the cap | all | the item: `res_p` is not the last criterion that stays open for ever | all | exact | code verification |
| V1b | of the 24 `lid` and `drag` boxes with 1e-10: how many do not converge without the key and do with it | at least 10, else the item ends partial | P2 | 24 | 2.4 | code verification |
| V4 | the four controls: iterations, `res_p` of every iteration and the fields, with the key against without | equal bits | bit identity | equal | exact | code verification |
| D1 | without the key: the 56 runs of the first run, iterations, `res_p` and fields | the digests of the first run | bit identity | equal | exact | unchanged default output |
| E1 | the key with `simple`, `simplec`, `piso` and `pimple` | an error at `solver.residual_norm` | the message must name the key | error | exact | code verification |

B1 stands as registered, with the program `rcfd` built first.

**Decision rule.** Done if V1a, V1b, V2, V4, D1, E1 and B1 hold and the mutation, which takes the bound away, is caught by V1a or V1b. If V2 misses, the change is dropped. Making the rule the default is not part of this item; it is a decision of the maintainer.

## Addendum 1 (2026-12-27): results of the second run

[Run 52119677699](https://github.com/c4ss/rcfd/actions/runs/52119677699) on ubuntu-24.04, on the code of `6a7f7f1bb`, 64 minutes, ended with success.

| Row | Measured | Limit | Met |
|---|---|---|---|
| P2 (first run) | 18 of 24 do not converge | at least 10 | yes |
| V1a | every closed box whose `res_u` meets its target converges with the key; of the 36, 30 have such a `res_u` | all | yes |
| V1b | 24 of 24 `lid` and `drag` boxes converge with the key and not without it, all at step 10 | at least 10 | yes |
| V2 | the farthest converged run is 3.1e-11 from its reference | 1e-8 | yes |
| V3 | at the default linear tolerance 17 of 40 converge with the key, 7 without | reported | - |
| V4 | the four controls, at both tolerances: equal bits | equal | yes |
| D1 | the 56 digests of the first run, without the key | equal | yes |
| E1 | `simple`, `simplec`, `piso`, `pimple`: an error that names the key | exact | yes |
| B1 | the existing coupled tests and `baseline_hashes`, unedited, pass; now with `coupled_solids_start_f1275` | pass | yes |
| Mutation | without the bound V1b is 0 of 24 | caught | yes |
| **V1 as registered** | **18 of 24 `lid` and `shear` boxes converge** | all | **missed** |

**The miss of V1.** All six are the `shear` boxes of 40 cells. Amendment 1 foresaw four. In the other two, at `nu` 1e4, the key does bring `res_p` from 0.15 and 0.20 to about 1e-8, but `res_u` never meets 1e-10 there either. The fluid stands still in all six, and `res_u` divides rounding by rounding.

**What V3 says.** At the default linear tolerance the key helps where the solve is good enough: ten boxes more converge. 14 of the 24 `lid` and `drag` boxes still blow up (about 1e78 times the speed of the lid). That is the fault of F-1482, and it needs `solver.pressure_rel_tol` or the repair of F-1491.

**Verdict: partial.** The option works on every row that amendment 1 made deciding. But that amendment replaced the deciding rows after the first run, and V1 as registered is missed, so the item is not done. (The first version of this addendum said done; the lead corrected it, and no result changed.) The gap: six boxes at rest stay open by `res_u`, because it divides rounding by rounding. It is a follow-up; F-1491 is about the linear solve and does not cover it.

The default keeps every bit, so a closed box of one row still never converges unless the case sets `solver.residual_norm = "speed"`.

**Not proven.** Turbulent flow, solids and three-dimensional boxes one cell deep were not run with the key. V2 was measured with `tolerance_u` 1e-10 only, not at the default of 1e-6. The runs were on Linux; Windows is left to the checks of the pull request.

**Existing tests edited:** none. Hosted time: 1.4 of 2 job hours.

Size (actual): partial; 0; 0; 0; not measured

## For the lead: roadmap entries

Status of F-1487: partial. One follow-up, in the proposal: `res_u` of a fluid at rest, F-1543, ADR 1649 (both reserved by the lead). Whether `speed` becomes the default of `coupled` is a decision of the maintainer.

> ADR 1615, 2026-12-27, partial: in a closed box one cell deep no face has a flux, so res_p of the coupled solver stayed near 0.1 to 1 and the run never converged. With the option solver.residual_norm = speed all 24 lid and drag boxes converge, at most 3.1e-11 from their solution; without it no bit changes. Missed: V1 as registered, 18 of 24. Six boxes at rest stay open by res_u, which divides rounding by rounding. At the default linear tolerance 14 of 24 still blow up (F-1491).

## Note (2026-12-27, at the merge of main at `81d4a5fcc`)

Since the runs of this record the default of `solver.residual_norm` on main is `auto`, no longer `reference`. It acts on `simplec` only. The coupled solver reads no value of the key but `speed`, so by reading "without the key" means the same as before for it. The hosted runs were made before this merge; the checks of the pull request run on the merged code.

## Addendum 2 (2026-12-31): on main, and the checks on Windows

The code came to main in `a37d384dc`, with the pull request that tested several others together with it. The run of the checks of that pull request is [run 52886436351](https://github.com/c4ss/rcfd/actions/runs/52886436351), on windows-latest and on the merged code, green. It closes what addendum 1 and the note left to it:

| Row | Test | Result |
|---|---|---|
| V1a, V1b, V2, V4 | `v1_v2_v4_a_solved_box_converges_and_no_other` | pass |
| E1 | `e1_another_algorithm_refuses_the_value` | pass |
| B1 | the coupled tests and `baseline_hashes`, unedited, as far as the list of the run holds them | pass |
| Mutation | the bound taken away: V1, V2, V4 | caught |

**What stays open.** V1 as registered is still missed, 18 of 24, and its test stays ignored, so the item stays **partial**. F-1543 is to close it. The 56 digests of D1 were compared on Linux only and before the merge.

**The boxes that blow up at the default linear tolerance** (V3) were left to F-1491. Its key was not delivered. The cause was then derived in F-1602 (ADR 1687), and F-1607 (ADR 1692) brings `solver.coupled_schur = "row_sum"` against it; both are to come to main in a pull request of their own. The two keys have not been run together.

No code and no limit is changed by this addendum.
