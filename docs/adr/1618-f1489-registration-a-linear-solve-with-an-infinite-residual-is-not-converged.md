# ADR 1618: F-1489 registration: a linear solve with an infinite or undefined residual is not converged

Status: **REGISTERED 2026-12-27, before any code and any run of F-1489.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1489-nonfinite-residual.md` ([the brief](briefs/f1489-nonfinite-residual.md)). Rules: `docs/process/agent-rules.md`, version 10. The branch is based on that of F-1482, whose record it corrects.

Size (agent): done; 0; 0; 0; 30000

## The fault, read from the code

A solve has converged when `res <= tol_abs || res <= tol_rel * res0`. When the numbers of a system are so large that the square of the residual overflows, from a norm of about 1e154 on, both norms are infinite, and `inf <= tol_rel * inf` is true. The solve returns after 0 iterations, `converged`, with the old state. In F-1485 (hosted run 52091137439) 14 boxes that had blown up to about 1e78 m/s stood still there for this reason: their change per iteration was 0, and nothing that looks at changes can tell this from a solution.

A residual that is not a number is not affected: every comparison with it is false.

**Where the rule stands.** Read: every function in `crates/*/src` that iterates to a tolerance on a residual.

| Place | Affected |
|---|---|
| `rcfd-linalg` `solvers.rs`: `cg`, `bicgstab`, `gmres` | yes, one common function |
| `rcfd-linalg` `amg.rs`: `Amg::solve` | yes, the loop and the verdict |
| `rcfd-dist` `krylov.rs`: `cg`, `bicgstab` | yes |
| `rcfd-gpu` `cuda/system.rs`: `cg`, `bicgstab` | yes, the verdict; the device loops stop at a residual that is not finite |
| `rcfd-fem` `gyro.rs` `minres` | no, it returns nothing for a product that is not finite |
| `rcfd-fem` `solve.rs`, `rcfd-api` `solid_parallel.rs`: the loops around `cg` | no, they end with "non-finite iterate" |

## Design

One function, `SolveControl::met(res, res0)`, used by all of them: the residual has to be finite, and the relative test counts only against a finite initial residual. For finite residuals it is the old expression, so no finite solve changes.

The solves then go on as they do today when a residual is not a number: the Krylov loops run to their cap, and the state is no longer finite. The non-finite check of the steady guard, which is active also with `steady_divergence_guard = "off"`, then ends the run (ADR 0077 K1). `Amg::solve` goes on with its cycles, and stops at once if the residual is not a number, as today.

No key, no new message, no changed default.

## Checks

`crates/rcfd-linalg/tests/nonfinite_residual_f1489.rs`, `crates/rcfd-dist/tests/nonfinite_residual_f1489.rs`, `crates/rcfd-fv/tests/nonfinite_residual_f1489.rs`.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| L1 | a Poisson matrix with a right side of 1e200: `cg`, `bicgstab`, `gmres`, `Amg::solve`, and `cg` and `bicgstab` of `rcfd-dist` | none reports convergence | the acceptance | as stated | exact | code verification |
| L2 | L1 for `cg`, `bicgstab`, `gmres`: the state returned | not finite in some entry, so not the old state | the acceptance | as stated | exact | code verification |
| L3 | L1 with a right side that is not a number | none reports convergence | the acceptance | as today | exact | code verification |
| L4 | control: the same with a right side of 1e100 | all converge | the acceptance | as today | exact | code verification |
| R1 | the coupled solver from a uniform velocity of 1e90 m/s in a closed box, one iteration; the steady guard with the runaway checks off | the guard trips with `non_finite` | the acceptance | as stated | exact | code verification |
| B1 | the existing tests that the pull request's check selects, and `baseline_hashes`, unedited | pass | rule 3 | pass | exact | unchanged default output |

**The code before** must fail L1 (without the not-a-number part) and R1; the committed mutation restores the old expression, and L1 must catch it. R1 starts from a huge velocity, and not from a box that diverges, because F-1485 may repair those boxes.

**Decision rule.** Done if all rows hold and the mutation is caught. An existing test that changes is not edited: it is listed for the maintainer, and the item waits.

**The runs** are the pull request's own checks, on ubuntu-24.04.

**Not covered.** The device solvers are changed and compiled but run nowhere here, since no runner has a device; after a residual that is not finite they still return the old state, now as not converged. A caller that ignores `converged` and gets a finite state from `Amg::solve` learns nothing.

## Cost

No run of its own; the checks of one pull request.

## Amendment 1 (2026-12-27, before any run): one short run first

The rows L1 to L4 and R1, both mutations and the existing tests of divergence run once on a branch of their own before the pull request, so that the pull request carries its results and its checks run once. The decision rule does not change; B1 is decided by the checks of the pull request, and by this run for the tests it names: all of `rcfd-linalg` and `rcfd-dist`, and those of `rcfd-fv` and `rcfd-api` whose subject is a flow that is not finite, the steady guard, or the box one cell deep.

There are two mutation patches with the same change, one beside the tests of `rcfd-linalg` (L1) and one beside that of `rcfd-fv` (R1). The second shows that R1 fails on the code before.

The branch stands on that of F-1482 (pull request 1465), since the correction of C3 edits text that is not on main yet.

## Amendment 2 (2026-12-27, after the first run): an infinite residual returns at once, and the guard acts on the mark

First run 52096840514 (ubuntu-24.04, commit `ea7df699d`). **The change as registered misses B1:**

| Id | Measured | Met |
|---|---|---|
| L1, L3, L4 | no solver reports convergence at 1e200 or for a residual that is not a number; all converge at 1e100 | yes |
| L2 | `cg`, `bicgstab`, `gmres` return a state that is not a number, after all 200 iterations | yes, as registered |
| R1 | the guard trips with `non_finite` at iteration 1; on the code before it does not trip | yes |
| Mutations | all three caught (L1, R1, W2 of F-1482) | yes |
| **B1** | `a6_off_lets_the_finite_runaway_run_to_its_cap` (`crates/rcfd-api/tests/w35b_steady_guard.rs`, line 213): with the guard off the run has to reach its 3000 iterations as `not_converged`. **It ends as `diverged` at iteration 48, the velocity is not a number** | **no** |
| B1 | `f624_b_g1_g2_supernodal_bits` (`crates/rcfd-linalg/tests/sa_supernodal_f624_bits.rs`) fails | not from this change, see below |

**The change of design.** The registered way let the Krylov loops iterate on an infinite residual until the state was no number. That is the cause of the miss: with the guard off a finite run, however large, is to go to its cap (ADR 0077). Now:

- **The solvers.** If the initial residual is infinite, `cg`, `bicgstab`, `gmres` and `Amg::solve` return at once, with the state untouched and 0 iterations, and not converged. The state is then that of the code before in every bit; only the mark differs. The two distributed solvers do the same. The device solvers do this already with the change of the verdict.
- **A residual that is not a number stays as it is today:** the Krylov loops run to their cap and the state is no number. To return at once there too would leave a finite state standing where a run ends as diverged today, which is the fault this item removes. This differs from the lead's proposal, which names every residual that is not finite.
- **The mark reaches the guard.** `IterationInfo` gets a field `overflow`: a momentum solve of `SimpleSolver`, or the solve of `CoupledSolver`, began with an infinite residual. With the runaway checks on, the guard trips on it with the kind `non_finite` and the quantity `linear residual`. It looks at this last, so a run that trips today trips with the same record. With `off` it does not look at it.

**The rows that change,** all others stay:

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| L2 | L1 for all six solvers: the state and the iterations returned | the state of before in every bit; 0 iterations | the acceptance (bit identity) | as stated | exact | code verification |
| R1 | one iteration from a uniform velocity of 1e90 m/s, `CoupledSolver` and `SimpleSolver`, the guard on | trips with `non_finite` | the acceptance | as stated | exact | code verification |
| R2 | the same with the runaway checks off | no trip, the state finite | ADR 0077, test A6 | as stated | exact | code verification |

R2 for `SimpleSolver` is reported, not asserted: its pressure step may leave a state of its own.

**The test of F-624** compares bits recorded on Windows. It is in the list of tests that hold on Windows only (`docs/investigations/f1311-linux-gate/skip-list.tsv`, row `sa_supernodal_f624_bits`; class "recorded hash differs" in ADR 1143), and its direct factorisation uses none of the changed functions. The second run shows it: the test runs there on the code of `c9aa5a998` too, and has to print the same numbers as on the new code.

**Not covered, in addition.** The solve of the pressure in `SimpleSolver` and the transient solvers do not pass the mark on. The momentum residual overflows long before that of the pressure, near 1e77 m/s against 1e154.

**The mutations** follow the design. Beside the tests of `rcfd-linalg` the old expression comes back into `SolveControl::met`, and L1 has to fail. Beside that of `rcfd-fv` the guard ignores the mark, and R1 has to fail; for the state that is the code before.

## Addendum 1 (2026-12-27): results of the second run, all rows met

Hosted run 52101867762, commit `4b6d8c530`, ubuntu-24.04, 8 minutes.

| Id | Measured | Limit | Met |
|---|---|---|---|
| L1 | at 1e200 none of `cg`, `bicgstab`, `gmres`, `Amg::solve`, and none of the two distributed solvers on one and two ranks, reports convergence | none | yes |
| L2 | the same solves: 0 iterations, the state as it was in every bit | as stated | yes |
| L3 | a right side that is not a number: none reports convergence; the Krylov solvers run to their cap as before, `Amg::solve` stops at once as before | none | yes |
| L4 | at 1e100 all converge | all | yes |
| R1 | `CoupledSolver` and `SimpleSolver` from 1e90 m/s, the guard on: both trip at iteration 1, `non_finite`, `linear residual` | trips | yes |
| R2 | the runaway checks off: the coupled run does not trip and its largest change is 0. Reported for `SimpleSolver`: no trip either; its pressure step changes the velocity by 1.2e90 m/s, finite | no trip, finite | yes |
| B1, in this run | all tests of `rcfd-linalg` and `rcfd-dist` but the one below, the chosen ones of `rcfd-fv` and `rcfd-api`: pass, unedited, `a6_off_lets_the_finite_runaway_run_to_its_cap` among them | pass | yes |
| Mutations | the old expression: L1 fails. The guard without the mark: R1 fails for both solvers. That of F-1482: W2 fails | caught | yes |

**The test of F-624** prints the same four numbers on the code of `c9aa5a998` and on this one (`0xe6af3ca3fba62e75 0xe67e63a5212de961 0x2d867322dd35f626`; `0xb223a27de772a22e`). It fails on Linux with both, and not from this change.

`baseline_hashes` and the other selected tests are decided by the checks of the pull request. No existing test is edited, and none is known that would have to change.

Size (actual): done; 0; 0; 0; not measured

## For the lead: roadmap entries

Status of F-1489: done, once the checks of the pull request are green. Proposal: `docs/roadmap/proposals/1618-F-1489.json`, with one follow-up for what is not covered.

> ADR 1618, 2026-12-27, done: a linear solve whose initial residual is infinite, as at speeds near 1e77 m/s, was reported as converged, and the run stood still as if it had settled. Such a solve now returns at once, marked not converged, with the state as before, and the steady guard ends the run as diverged. With the guard off a run goes on as before. Finite solves are unchanged. Not covered: the pressure solve of SIMPLE, transient runs; the CUDA change was compiled but not run.
