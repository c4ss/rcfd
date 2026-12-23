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
