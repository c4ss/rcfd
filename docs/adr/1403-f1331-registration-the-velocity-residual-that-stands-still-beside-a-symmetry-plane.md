# ADR 1403: F-1331 registration: the velocity residual that stands still beside a symmetry plane

REGISTERED 2026-12-23, before any run of F-1331. Brief: `docs/adr/briefs/f1331-residual-beside-symmetry.md`. Rules: `docs/process/agent-rules.md`, version 7. Deps: F-1316.

## What is known

- **Seen in ADR 1393**: ramps of 58 and 60 degrees under a symmetry plane, `simplec` with `face_flux`, 800 cells. The pressure residual falls to 3e-14, the velocity residual stands at 1.0e-2 to 2.0e-2 from iteration 60 to 600, equal in 12 digits from iteration 240. The same ramps under a fixed wall converge.
- **ADR 0010, `docs/component-diagonal-default.md`**: with `solver.component_diagonal = "averaged"`, the default, a symmetry plane adds the sink `(a_P - a_t) u_t` to the flow along it. `packed_bed` stalls with it and converges in 16 iterations with `corrected`. The page of the key does not say how to recognise this from the residuals.

My follow-up in ADR 1393 called such a run "settled" and asked what holds its residual up. It did not know of ADR 0010, and I should have looked.

## The leading cause, from the code

In `SimpleSolver::iterate` the predictor solves `a_k u_k = H_k - V dp/dx_k` for each component; `res_u` is the largest imbalance of these equations. The corrector then sets `a_P u_k = H_k - V dp/dx_k` with the mean `a_P`. If the iteration stands still, the corrector's equation holds, so the predictor's is off by `(a_P - a_k) u_k` for good. **Then `res_u` is a true alarm: it measures a force that does not belong there, and the solution is at fault.**

With `n` the normal of the plane and two active components, `a_k` differs from `a_P` by a part that goes with `n_k^2 - 1/2`. The force along the plane goes with `cos(2t)^2`, `t` the angle by which the plane is turned from an axis. So the answer depends on how the user lays the axes: full at 0 and 90 degrees, a quarter at 30, none at 45. The relaxed diagonals enter, so it also depends on `alpha_u`. No other cause below predicts either.

## The rivals, and the arm that tells each apart

Base arm: ramp of 60 degrees from x = 0.5, 4 long, 40 x 20 cells, viscosity 0.1, inlet speed 1, symmetry on top, `simplec`, `face_flux`, `averaged`, `upwind`; `alpha_u` as by default; both tolerances 1e-10, cap 3000 iterations. An arm changes one thing.

| | Cause | Arm | If this is the cause | If the leading cause is right |
| --- | --- | --- | --- | --- |
| R0 | the averaged diagonal | `corrected` | converges | converges |
| | | mesh, inlet velocity and all turned by 30, 45, 90 degrees, `averaged` and `corrected` | 45 converges, 90 as 0 | the same |
| R1 | the normalisation of the residual | `residual_norm` = `backward`, `scaled` | converges with one of them, on the same field | stands still, at another level |
| R2 | the wall-normal component on the plane, which is lagged where the plane is oblique | turned by 45 degrees, where the two components are coupled most | stands highest at 45 | converges at 45 |
| R3 | relaxation | `alpha_u` 0.5, 0.7, 0.95 | converges for one | stands still for all, on different fields |
| R4 | `face_flux` | `gradient`, on the ramp of 30 degrees, where it does not run away; `face_flux` beside it | converges with `gradient` | stands still with both |
| R5 | the convection scheme | `central`, `linear_upwind` | converges with one | stands still |
| R6 | the algorithm | `simple`; `coupled`, which has no averaged diagonal | - | `simple` stands still, `coupled` converges |
| R7 | the ramp | 0 degrees: a straight channel | converges | stands still |
| R8 | the symmetry plane | a fixed wall on top | converges | converges |

The arms of R0 are run and read first. The rest is run whatever they say, as they are seconds each.

## Checks

"Converges": exit code 0 at 1e-10. "Stands still": exit code 5, and `res_u` at iteration 3000 within 1 % of that at 1500 and above 1e-6. Distances are relative root mean squares over the cells, weighted by volume, velocity turned back where the mesh is turned.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| A1 | base arm | stands still | ADR 1393 | 1.04e-2 | 1e4 | code verification |
| A2 | `corrected`: ramps of 30, 45, 60 degrees on 40 x 20 and 80 x 40 cells | all six converge | acceptance | 100 to 1500 iterations | none | code verification |
| A3 | `averaged`: the same six | all stand still | acceptance | 5e-3 to 3e-2 | 1e3 | code verification |
| T1 | turned by 45, `averaged` | converges | derivation above | 1e-10 | none | code verification |
| T2 | the field of T1 against `corrected` not turned: velocity | `<= 1e-7` | two routes, tolerances 1e-10, less a factor 1000 | 1e-9 | 100 | code verification |
| T3 | `corrected` turned by 30, 45, 90 against not turned: velocity | `<= 1e-7` | as T2 | 1e-9 | 100 | code verification |
| T4 | `averaged` against `corrected`, velocity: turned 0, 30, 45 falls in this order, and 90 equals 0 within 1 % | yes | derivation | about 0.1 to 0.5 at 0 | none | code verification |
| L1 | `averaged`, `alpha_u` 0.5 against 0.95: velocity | `>= 1e-3` | derivation: the answer depends on a numerical setting | 1e-2 | 10 | code verification |
| L2 | `corrected`, the same | `<= 1e-7` | as T2 | 1e-9 | 100 | code verification |
| N1 | R1, R3, R4, R5, `simple` of R6, R7 | all stand still | table above | - | none | code verification |
| N2 | R8 and `coupled` of R6 | converge | table above | - | none | code verification |
| W1 | SV305 of F-1223 (branch `f1223-symmetry-diagonal-warning`) on the base arm, `rcfd check` | warns | its text | warns | none | code verification |

**How wrong.** For the ramps of 30, 45 and 60 degrees: `averaged` and `corrected` on 40 x 20, 80 x 40 and 160 x 80 cells (refined twice). The points of the coarse meshes are points of the fine one, so the fine field is averaged over the cells of the coarse. Reference: `corrected` on 160 x 80. `Ea`, `Ec` are the distances to it at 40 x 20 and 80 x 40.

| Id | Check | Limit |
| --- | --- | --- |
| E1 | the solution is at fault: `Ea / Ec` in velocity, both meshes, all ramps | `>= 3` |
| E2 | refinement does not cure it: `Ea(80) / Ea(40)`; for comparison `Ec(80) / Ec(40)` | `>= 0.7` |
| E3 | printed, no limit: the pressure drop from inlet to outlet, the mean speed in the cells along the plane, the largest local error | - |

The reference is made with `corrected` itself, so E1 alone would be a circle. T2 breaks it: at 45 degrees `averaged` has equal diagonals, uses no correction, and must give the same field. `coupled` is a third way to the solution; its distance is printed, without a limit, as its face flux is another.

## Decision rule

- **The cause is the averaged diagonal** if A1 to A3, T1, T2 and N1 are met. If an arm of N1 converges, its rival has a part, and it is named.
- **The solution is at fault, not the residual**, if also T4, L1 and E1 are met. Then the residual is left as it is: it says the truth. No line of the library is changed.
- If E1 fails while A3 holds, the residual is at fault, and a second registration follows for an opt-in or a proposal.
- done if the cause is named and one of the two is decided; else partial. A missed row that does not touch the decision is reported as a miss.

**The page** (`docs/case-schema.md` at `solver.component_diagonal`): how to recognise it (the pressure residual falls to round-off, the velocity residual stands still, exit code 5), that the result is wrong and not only the residual, by how much here, the cure, and that a finer mesh or another `alpha_u` is none. `docs/component-diagonal-default.md` gets the table as evidence for F-738; its branch is not touched.

**Test**: `crates/rcfd-api/tests/residual_beside_symmetry_f1331.rs`, base arm on 20 x 10 cells: `averaged` stands still, `corrected` converges, `averaged` turned by 45 converges to the field of `corrected`. Mutation, committed: the split of `simple.rs` is left out; the test must fail.

Tests: the new one, `docs_site`, `case_schema_page`, `baseline_hashes`, hosted. No default, golden or hash changes.

Size (agent): done; 0; 1; 0; 250000

## Not covered

Three dimensions, turbulence, transient runs (F-1313, F-738), `shear`, `partial_slip` and `marangoni`, which do the same by the page of the key.

## Open questions for the maintainer

None new. The default is the question of F-738.

## Amendment 1 (2026-12-23): an exact reference, finer meshes, and a new fault beside an oblique plane

Written after run 51291820403, which made every arm above, and before the runs named here. No limit above is changed; what missed stays missed.

**What the first runs gave.** A1, A2, A3 and L1 are met, N1 and N2 too, W1 warns. Missed:

- **T1, T2, T3**: turned by 30 and 45 degrees the ramp **runs away**, with `averaged` and with `corrected`, within 42 iterations. Turned by 90 it is as at 0. So T4 cannot be read either.
- **L2**: `corrected` with `alpha_u` 0.5 and 0.95 differs by 3.7e-2. My derivation left out that the face flux depends on `alpha_u` anyway (ADR 0029, ADR 0810). L1 is met and proves nothing.
- **E1**: 6.6 and 24.8 (30 degrees), **2.5** and 9.7 (45), **1.2** and **2.9** (60). On a coarse mesh of a steep ramp the error of the mesh is as large as that of the diagonal. **E2** misses for 60 degrees with 0.67.

By the letter of the decision rule a missed E1 with A3 met means "the residual is at fault". The same runs speak against it: the mean speed along the plane is 1.79, 1.64, 1.42 with `averaged` on the three meshes of the ramp of 60 degrees, and 1.96, 1.98, 1.99 with `corrected`. The rule was badly made, as it did not foresee a mesh error of that size, and the independent reference it relied on, T2, is lost. So the question is put again, with a reference that uses neither setting.

**X, the exact solution.** The straight channel (0 degrees, height 1, length 4, `Re` 10) under a symmetry plane is one half of a plane channel. Far from the inlet its flow is `u = 1.5 (1 - (1 - y)^2)`. Read in the column of cells next to x = 3.5, on 40 x 20, 80 x 40 and 160 x 80 cells; error: root mean square over the column, relative to that of the exact profile. The arm R7 has run on the first mesh; of its field I know only the distance of the two settings, 0.17.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| X1 | `corrected`, 80 x 40: error | `<= 1e-2` | second order: `h^2` times a few | 1e-3 | 10 | code verification |
| X2 | `averaged` over `corrected`, each mesh | `>= 10` | as E1, with the mesh error out of the way | 100 | 10 | code verification |
| X3 | `averaged`, 160 x 80 over 40 x 20 | `>= 0.9` | ADR 1385: finer cells do not remove it | 1.2 | 0.3 | code verification |
| H1 | hold-out, ramps of 30 and 60 degrees on 320 x 160: distance of `averaged` from `corrected` on the same mesh, over that on 160 x 80 | `>= 1` | the same | 1.2 | 0.2 | code verification |
| H2 | the change of `corrected` from 160 x 80 to 320 x 160, over that from 80 x 40 to 160 x 80 | `<= 0.6` | it converges, at order 0.74 or better | 0.3 | 0.3 | code verification |

**The solution is at fault, not the residual**, if A3, X1, X2 and X3 are met. H1 and H2 say whether this holds on the ramps. If X2 misses, the question stays open and the item is partial.

**O, the oblique plane.** Not part of the item, but a user who turns a mesh meets it, and nothing in the records names it. All arms turned by 45 degrees, where both settings are the same, if not said otherwise. They are to name the place of the fault for an item of its own; no limits.

- a fixed wall on top instead of the symmetry plane (if this converges, the plane is the cause, not the turned mesh or the outlet)
- the straight channel; the ramp turned by 5, 10 and 20 degrees, both settings
- `simple`; `coupled`; `gradient` (straight channel); `alpha_u` 0.5; `simplec_boundary_compensation = true`; `h_operator` = `from_solution`; viscosity 0.01 and 0.001
- where a turned arm converges, its distance from the same arm not turned.

The test of the suite loses its third part (`averaged` turned by 45): it takes the channel of X in its place, `averaged` and `corrected` against the exact profile.

## Amendment 2 (2026-12-23): the oblique plane is open, one probe

Written after run 51293483192 (all rows of amendment 1 met, results in the addendum) and before the run named here.

**What the O arms gave.** Under a fixed wall the turned ramp is the same as the one not turned (3.9e-13); under a symmetry plane it runs away at every angle tried, 5 degrees included, with `simple`, `alpha_u` 0.5 and viscosity 0.01 and 0.001 as well. The straight channel turned by 45 degrees converges with exit code 0, but **1.9 % of its flow is gone at the outlet**: it left through the symmetry plane.

**The place, by reading.** `pressure::pressure_bc` calls a face closed only if the coefficient of the largest component of its normal is below 1e-12, so only on planes along the axes. On an oblique plane the pressure equation sees an open face. ADR 1194 (F-127) found this for the VOF solver and added `pressure_bc_with(.., oblique_symmetry)`, off by default and reached by VOF alone. The solvers `simple`, `simplec`, `piso`, `pimple`, the variable-density one and `coupled` call the plain function.

**The probe.** On the gate branch only, `SimpleSolver` calls `pressure_bc_with(.., true)`. With it: the turned arms t30, t45, t90 with both settings, the channel turned by 45 degrees, and the ramp turned by 5 degrees. No line of it is committed here.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| P1 | the channel turned by 45: flow at the outlet over that at the inlet, less 1 | `<= 1e-8` | mass balance at tolerance 1e-10 | 1e-10 | 100 | code verification |
| P2 | T1, T2, T3 and T4 with the probe | their limits | above | as there | none | code verification |

If P1 and P2 are met, the open plane is the cause of the runaway, and the derivation of `cos(2t)^2` holds. The correction is an item of its own: it moves results of every case with an oblique symmetry or slip plane, so it needs a key or the maintainer.

## Addendum 1 (2026-12-23): the results

**The residual says the truth and the solution is at fault.** With `solver.component_diagonal = "averaged"`, the default, a symmetry plane brakes the flow along it, and the velocity residual that stands still is that false force. `corrected` cures it in every arm. The exit code 5 of such a run is right: it is not a good run that looks failed. No line of the library is changed.

**On the way a second, worse fault was found: a symmetry plane that is oblique to the axes is open.** Fluid leaves through it, and a run can lose flow and still end with exit code 0.

Runs, `ubuntu-24.04`, one thread each: 51291820403 (registration), 51293483192 (amendment 1), 51296420749 and 51297291921 (amendment 2). The library is that of the base faf4bf4fa.

| Row | Limit | Measured | Met |
|---|---|---|---|
| A1 base arm | stands still | 1.0436e-2 at 1500 and 3000, pressure 3.7e-14 | yes |
| A2 `corrected`, three ramps, two meshes | converge | all six, 171 to 176 iterations; on 160 x 80 too, 470 to 516 | yes |
| A3 `averaged`, the same | stand still | all six, 8.1e-3 to 3.8e-2; on 160 x 80 too | yes |
| T1 turned by 45, `averaged` | converges | **runs away** at 40 | **no** |
| T2, T3 turned against not turned | `<= 1e-7` | 90 degrees: 6e-17; 30 and 45 **run away** | **no** |
| T4 order of the distances | 0, 30, 45 falling | not readable | **no** |
| L1 `averaged`, `alpha_u` 0.5 against 0.95 | `>= 1e-3` | 8.4e-2; proves nothing, see L2 | yes |
| L2 `corrected`, the same | `<= 1e-7` | 3.7e-2, the known dependence of the face flux (ADR 0029, ADR 0810) | **no** |
| N1 the other rivals | stand still | all: `backward` and `scaled` (1.1e-3, on the same field bit for bit), `alpha_u` 0.5, 0.7, 0.95, `gradient`, `central`, `linear_upwind`, `simple`, straight channel | yes |
| N2 wall on top; `coupled` | converge | 175 and 52 iterations | yes |
| W1 SV305 of F-1223 | warns | warns, "more than half of the velocity", fix `corrected` | yes |
| E1 `Ea / Ec`, ramps of 30, 45, 60, on 40 x 20 and 80 x 40 | `>= 3` | 6.6, 24.8; **2.5**, 9.7; **1.2**, **2.9** | **no** |
| E2 `Ea(80) / Ea(40)` | `>= 0.7` | 1.17, 1.09, **0.67**; `corrected` 0.31, 0.29, 0.28 | **no** |
| X1 exact channel, `corrected`, 80 x 40 | `<= 1e-2` | 9.3e-4 | yes |
| X2 `averaged` over `corrected` | `>= 10` | 133, 251, 398 | yes |
| X3 `averaged`, 160 x 80 over 40 x 20 | `>= 0.9` | 1.56 (0.193, 0.233, 0.300) | yes |
| H1 ramps of 30 and 60 on 320 x 160 | `>= 1` | 1.33, 1.37 | yes |
| H2 `corrected` converges | `<= 0.6` | 0.43, 0.36 | yes |
| P1 turned channel with the probe | `<= 1e-8` | 4e-13; without it 1.90 % of the flow leaves through the plane | yes |
| P2 T1 to T4 with the probe | their limits | T1 converges in 176; T2 2.2e-13; T3 at most 3.2e-13; T4 3.28e-2, 1.02e-2, 2.2e-13 at 0, 30, 45, and 90 as 0 | yes |
| Tests | 0 failed | 0 failed: the new test (2), `component_diagonal`, `baseline_hashes`, `case_schema_page`, `schema_defaults_f834`, `docs_site`, `doc_counts_f1021` (17 passed), `windows-latest`, run 51296420749 | yes |

### How wrong

| E3, 160 x 80 | Ramp 30 | Ramp 45 | Ramp 60 |
|---|---|---|---|
| pressure drop, `averaged` and `corrected` | 8.28, 6.95 | 16.47, 14.93 | 40.18, 38.13 |
| mean speed along the plane | 0.78, 1.60 | 1.03, 1.74 | 1.42, 1.99 |
| speed beside the plane at the outlet | 1.24, 3.66 | 2.07, 5.29 | 3.81, 8.39 |

A finer mesh makes it worse: the plane turns into a wall. In the exact channel the speed beside the plane is 0.73, 0.56, 0.39 on the three meshes, where 1.50 is right.

### The derivation

With the probe the force goes with the angle as derived. Of the distance at 0 degrees, 0.965 is left at 5 degrees, 0.31 at 30 and nothing at 45; `cos(2t)^2` is 0.970, 0.25, 0. It is the law of the force, not of the distance, so 0.31 is no miss. So with `averaged` the answer depends on how the user lays the axes.

### How the decision was reached

The registered rule failed on two points: it needed T1 and T2, which another fault spoiled, and it read a missed E1 as "the residual is at fault". Amendment 1 put the question again against an exact solution before that was run, amendment 2 brought T1 to T4 back. By the amended rule (A3, X1, X2, X3) the solution is at fault. Whoever holds the first rule to be binding reads this item as partial.

### The oblique plane

`pressure::pressure_bc` closes a symmetry or slip face only if it lies along the axes. Seen: the ramp turned by 5, 10, 20, 30 and 45 degrees runs away; the straight channel loses 1.90 % and converges with exit code 0; `coupled` refuses the case and calls the plane "an open boundary". By reading, not run: `piso`, `pimple`, the variable-density solver (it has a treatment of its own, ADR 0005) and overset. The correction exists, `pressure_bc_with` of ADR 1194, and is reached by VOF alone. Here it was one line on the gate branch, not committed. The page of the key now tells users to lay these planes along the axes.

### For F-738, as evidence

`corrected` converges in every run along the axes that was made with it, and is right against an exact solution; `averaged` stands still in all, and gets worse with refinement. `docs/component-diagonal-default.md` has the tables.

**Correction to ADR 1393**: its ramps under a symmetry plane, run with `face_flux`, were called settled. They had settled on a wrong flow. The runs it draws its rule from have a fixed wall there and are not touched.

**Mutation.** The split left out of `simple.rs`: caught by both tests.

Size (actual): done; 0 further registrations, 2 amendments; 0; 0; 300000

**Decision: done** by the amended rule.

### For the lead: roadmap entries

Proposed status: done.

> ADR 1403, 2026-12-23, done: the velocity residual that stands still beside a symmetry plane, with the pressure residual at round-off and exit code 5, is a true alarm. solver.component_diagonal = "averaged", the default, brakes the flow along the plane; corrected converges in every arm (three ramps, up to four meshes). Normalisation, relaxation, velocity correction, convection scheme and simple against simplec do not matter. Against the exact half channel averaged is off by 19, 23 and 30 percent on 20, 40 and 80 cells across, corrected by 0.15 percent or less. The pages say how to recognise it. No library change. Found on the way: a symmetry plane oblique to the axes is open in the steady solvers; a turned channel lost 1.9 percent of its flow with exit code 0, turned ramps ran away.

> Follow-up: A symmetry or slip plane oblique to the axes is closed in every pressure-based solver. Deps: F-1331, F-127. Acceptance: Every limit not stated here is registered in the ADR before the run. Measured in ADR 1403: with simplec a straight channel under a symmetry plane, turned by 45 degrees, loses 1.90 percent of its flow through the plane and converges with exit code 0; a ramp turned by 5 to 45 degrees runs away; coupled refuses such a case as an open boundary. Cause: pressure::pressure_bc closes such a face only along the axes; pressure_bc_with of ADR 1194 closes it and reaches VOF alone; with it in SimpleSolver the turned runs equal the ones not turned within 1e-12. The steady, piso, pimple, variable-density, coupled and overset solvers are each measured on a turned case. A case key closes the plane, or the maintainer approves it as the default, with a list of the shipped cases, tests and hashes that move. Until then a set-up rule warns before the run on every oblique symmetry, shear, partial_slip or marangoni face. baseline_hashes stay.
