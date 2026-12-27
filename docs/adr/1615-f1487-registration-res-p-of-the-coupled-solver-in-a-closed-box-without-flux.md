# ADR 1615: F-1487 registration: `res_p` of the coupled solver in a closed box without flux

Status: **REGISTERED 2026-12-27, before any code and any run of F-1487.** Results go in addenda at the end; nothing above them is changed after a run.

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
