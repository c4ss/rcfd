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
