# ADR 1528: F-1192 registration: cost of an outer iteration of the coupled route of ADR 1097

Status: **REGISTERED 2026-12-24, written before any code of F-1192 on this branch and before any run of the checks below.** An earlier attempt had code and local runs; they are named under "The earlier attempt" and were known when this text was written. Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the lead's message of 2026-12-24 and [the brief](briefs/f1192-coupled-iteration-cost.md) (`docs/adr/briefs/f1192-coupled-iteration-cost.md`, written for the earlier attempt), under `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1192-work` at cf79fc2f5, called the base. Scratch folder `E:/projects/cfd/w49i-work/f1192-scratch`.

Size (agent): done; 0; 0; 1; 230000

## The item

F-1192, a follow-up of [ADR 1097](1097-f1130-registration-coupled-steady-solve-at-the-segregated-fixed-point.md). Acceptance: "Every limit not stated here is registered in the ADR before the run. C4 of ADR 0943 by the coupled route of ADR 1097 to 1e-8 with a 1-thread CPU time at most 0.5 of the 22.3 s of ADR 1097 and fields within 1e-6 of the default's; the default stays bit-identical."

C4 is `example-projects/wind-tunnel/cases/step-re400.toml` ([ADR 0943](0943-speedup-registration-benchmark-set-bit-identity-checks-and-opt-in-limits.md)): a backward-facing step, Re 400, 200 x 40 cells, SIMPLEC, linear upwind. The coupled route is the coupled engine after `Simulation::set_coupled_segregated_fixed_point(true)`.

**How the time is judged. This reading of the acceptance is the lead's word (2026-12-24), not the maintainer's.** The 22.3 s were measured on the maintainer's machine, where nothing is timed any more. A hosted runner is another machine, so its seconds cannot be held against 22.3 s. Instead the old route and the new route run in the same job on the same runner, the ratio of their CPU times is held against 0.5, and the median of several jobs decides. The 22.3 s are only reported.

**Which code is the old route.** ADR 1097 took its 22.3 s at c495b717e, so the old route is that commit, built in the same job. The base has become faster since (sparse products of ADR 1467, among others), and those gains are not this work's. So the base is timed in the same jobs too and its ratio is reported beside the deciding one, without a limit. If the limit is met only with the help of the earlier gains, the results say so.

## The earlier attempt

The local branch `f1192-coupled-iteration-cost` (37953f438 to e36d9abec, 2026-12-16, never merged or pushed) holds a registration under the number 1152, code and tests. It stopped before its timing and its gate run. Its text, code and logs were read in full. Its local runs, on a base of 2026-12-16:

| Run | Result |
| --- | --- |
| cavity 32 x 32, kept against rebuilt | 300 and 300 outer iterations (the cap), 2 and 300 builds, 591 and 592 linear iterations, fields 3.4e-12 apart |
| step channel 48 x 8, the same | 57 and 55 outer iterations, 3 and 55 builds, 607 and 614 linear iterations, 1.9e-12 apart |
| C4 | default 613 steps, coupled 123 (118 in ADR 1097), both converged, fields 6.70e-7 apart |
| its four mutations | each caught |

No time was taken. This work takes the design and the code over. So U1, V1, A1 and A2 below repeat checks whose outcome on the older base is known, and only A3 is open. The limits are those of the earlier registration, the tolerance table and the acceptance; none was set from these results.

## Design

All of it acts only with `CoupledSolver::segregated` set, that is on the route of ADR 1097. Without it the arithmetic is that of today.

**D1, the pattern of the continuity block is built once.** For C4 every outer iteration pushes about 700 000 triplets and sorts them into about 104 000 entries. The (row, column) sequence of the list depends only on the mesh and the boundary conditions. `TripletPattern` keeps, for every position of the list, its slot in the matrix and whether it is the first of its group. The values are then put in place in the order of the list: the first of a group is stored, the others are added. The sort of `CsrMatrix::from_triplets` is stable, so these are the same additions in the same order and give the same bits. A list that does not fit the pattern makes a new pattern, so a wrong pattern costs time and never changes a matrix.

**D2, the preconditioner is kept while it works.** The ILU(0) factors, the Schur matrix and its AMG hierarchy only precondition GMRES. With right preconditioning GMRES stops on the residual of the current system whatever the preconditioner is, so the fixed point does not move; only the number of linear iterations can. The preconditioner is built in the first outer iteration, and again after a solve that needed more than twice the iterations of the first solve after the last build. The factor 2 is the usual bound of rent or buy: the extra iterations of one solve never exceed what a fresh preconditioner needs. The rule counts iterations and reads no clock, so runs repeat. New public fields of `CoupledSolver`: `preconditioner_growth: Option<f64>` (default `Some(2.0)`; `None` builds every time, as ADR 1097) and the counter `preconditioner_builds`.

The route of ADR 1097 so takes another path to the same fixed point. It is an opt-in library call without a case key; no default uses it.

**D3, only if T0 asks for it.** If T0 below gives a ratio above 0.45, further work on this route that leaves its bits as D1 and D2 leave them may follow before the registered jobs (for example putting the values in place without the list of triplets). Anything that changes its bits needs an amendment first.

No published source is used; D1 and D2 follow from the repository's code and first principles.

## Checks

Tests: `coupled.rs` `tests::triplet_pattern_gives_the_bits_of_from_triplets` (U1), `crates/rcfd-fv/tests/coupled_iteration_cost_f1192.rs` (V1), `crates/rcfd-api/tests/coupled_iteration_cost_f1192.rs` (A1, A2). `m(a, b)` is the measure of ADR 1097: the largest, over `ux`, `uy` and `p - mean(p)`, of the largest difference over the largest value.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| A1 | to 1e-8 | C4 by the coupled route reports converged at 1e-8 | within 500 steps | acceptance; the cap of ADR 1097 | 123 | 4 | code verification |
| A2 | fields | C4, the default converged to 1e-8 within 20000 steps, `m(coupled, default)` | `<= 1e-6` | acceptance | 6.7e-7 | 1.5 | code verification |
| A3 | time | C4 by the coupled route, 1 thread, process CPU time (user and kernel): new over old route, medians of 3 rounds in one job; the median of 3 jobs | `<= 0.5` | acceptance, in the lead's reading above | 0.40 | 1.25 | unchanged default output |
| A4 | default | `baseline_hashes`, unedited (it holds the coupled engine without the opt-in); in the jobs of A3 the digest of the default C4, base against new | pass; equal | acceptance; tolerance table, bit-identity | equal | exact | unchanged default output |
| U1 | D1 | matrix of the pattern against `from_triplets`: a `-0.0` first in a group and alone, rows out of order, an empty row; a shorter list and one with a changed column | equal bits; both refused | tolerance table, bit-identity | equal | exact | code verification |
| V1 | D2 | cavity 32 x 32 and step channel 48 x 8 of ADR 1097's V1, to 1e-12 or 300 outer iterations: `m(kept, rebuilt)`; builds | `<= 1e-8`; kept fewer than the outer iterations, `None` equal to them | tolerance table, two routes; D2 | 3e-12 | 3000 | code verification |
| R1 | unchanged | unedited: `--lib` of rcfd-fv; of rcfd-fv `coupled`, `coupled_open`, `coupled_solid`, `coupled_segregated_f1130`; of rcfd-api `coupled`, `coupled_cht`, `coupled_steady_f1130`, `f126_interfaces_transient_coupled`, `nonfinite_coupled_exit_f1358`, `w36b_coupled_guard` | 0 failed; a failure is shown on the base too | rule 3 | 0 | exact | unchanged default output |
| Q | rules | rustfmt, clippy, `process_report.py --check`, `docs_site`, `git apply --check` of all mutation patches | clean, but for generated pages | rules 7, 9 | clean | exact | code verification |

**T0, a trial run, recorded and not judged:** one job with one round of the arms of A3, before the registered jobs. It shows whether the arms build and whether D3 is needed.

**Runs of A3:** a workflow on a gate branch of this item, Windows runners, one job at a time, `RAYON_NUM_THREADS=1`. Each job builds c495b717e, the base and the new code, and runs `f1130_bench c4` in turns, the order reversed every round: the coupled route of all three, and the default of the base and of the new code. All coupled runs must converge with one digest for each code; otherwise A3 is missed. A job that breaks off for a cause outside the code is started again once, recorded.

**Recorded, not judged:** the seconds of every arm beside the 22.3 s and 10.4 s of ADR 1097; new over base; the coupled route over the default (2.14 in ADR 1097); steps; the ratio of every job.

The other checks run by `gate.yml -f only` and in the pull request.

## Mutations

| Id | Mutation | Must be caught by |
| --- | --- | --- |
| MU1 | D2 never keeps a preconditioner | V1 |
| MU2 | D1 stores every value of a group instead of adding it | U1 |
| MU3 | D1 accepts a list with a changed column | U1 |

All three are committed as patches and run hosted.

## Decision rule

**done**: every row met without an amendment to a row and every mutation caught. **partial**: A4 met and another row missed, not run or met only after an amendment, or a mutation not caught. **todo**: A4 missed; the code is then taken out.

## Not covered

- The number of outer iterations. The title names it, the acceptance does not. It is not lowered here (118 before, about 123 expected).
- C2, whose clauses belong to F-1130, and the limit 0.2 of F-1130 on C4.
- More than one thread, other cases, and the seconds on the maintainer's machine.

## Amendment 1 (2026-12-24): a solve that did not converge ends the kept preconditioner

Written before the code is committed and before any run. Read while the code was taken over: the rule of D2 has a hole. GMRES stops at 400 iterations. If the first solve after a build stops there, no later solve can need more than twice as many, and a bad preconditioner is kept for the rest of the run. So D2 gets a second reason to build anew: **the last solve did not converge.** A run whose solves all converge is not changed by it. V1 runs on to residuals of 1e-12, where a solve may fail by rounding, so its number of builds may differ from the earlier attempt's. No row or limit changes.

Also corrected here: D2 says that the extra iterations of one solve never exceed what a fresh preconditioner needs. That holds for every solve but the last before a build, which is the one that breaks the rule and has no bound but the cap.

## Addendum 1 (2026-12-24): T0 says that the design is not enough

T0, run 51633686591, one job (AMD EPYC 7763), one round, at 0cc7a1796; CPU seconds on 1 thread:

| Code | Coupled C4 | Steps | Default C4 | Steps |
| --- | --- | --- | --- | --- |
| c495b717e (old route) | 46.09 | 118 | not run | |
| base | 45.36 | 118 | 19.89 | 613 |
| new (D1, D2) | 41.72 | 123 | 19.55 | 613 |

New over old **0.905**, against the limit 0.5 and the estimate 0.40. The default has equal digests in the base and the new code. The coupled route still takes 2.13 times the default.

The estimate rested on ADR 1097's reading, taken over by the earlier attempt and by this registration, that the assembly and the building of the preconditioner are the larger part of an outer iteration. That reading came from counts, never from a profile, and it is wrong: with nearly all of that work gone, nine tenths of the time are left. D3 aims at the same part and cannot help. A3 stays open, its limit stays, and no registered job was run.

## Amendment 2 (2026-12-24): a profile before any further design

Written before the run. **P0, recorded and not judged:** one hosted job runs C4 by the coupled route of the new code at 1 thread, with clocks written into a copy of `coupled.rs` on the gate branch only (nothing of it is committed here). It prints the seconds of the momentum blocks, of the continuity block, of the preconditioner's build and of GMRES; inside GMRES those of the operator, the ILU sweeps and the AMG cycle; the linear iterations of every outer iteration; the residuals of every outer iteration; and the entries of the AMG levels. The design that follows from it is registered in a further amendment before its code.

## Addendum 2 (2026-12-24): P0, where the time goes

Run 51637774796 (Intel Xeon Platinum 8573C). A first start, 51637488697, broke off in the script that writes the clocks into the copy (line ends) before anything was built; it measured nothing. C4 by the coupled route, 123 steps, the digest of T0, 38.36 s of wall time on 1 thread:

| Part | s | Share |
| --- | --- | --- |
| momentum blocks | 0.56 | 1.4 % |
| continuity block (with D1) | 2.72 | 7.1 % |
| preconditioner (with D2) | 0.32 | 0.8 % |
| **GMRES** | **34.04** | **88.7 %** |
| of it: AMG cycle | 17.33 | 45 % |
| of it: ILU sweeps and gradient | 5.67 | 15 % |
| of it: operator | 3.72 | 9.7 % |
| of it: divergence rows | 1.03 | 2.7 % |
| of it: the rest, mostly orthogonalisation | 6.3 | 16 % |

An outer iteration needs 14 to 100 linear iterations up to step 50 and 101 to 104 from there on, whether the preconditioner is fresh or not. The Schur hierarchy has 4 levels and 2.3 times the entries of its first. From about step 45 the outer residual falls by a steady factor of 0.86 a step: the Picard iteration, not the linear solve, sets the count. In step 2 the solve with the kept preconditioner stopped at 400 iterations unconverged, and the rule of amendment 1 built it anew.

## Amendment 3 (2026-12-24): Anderson acceleration of the outer iteration (D4)

Written before the code and before any run of it. "Not covered" said that the number of outer iterations is not lowered. P0 shows that this is what has to happen, and the item's title names it. No limit changes.

**D4.** One outer iteration of the coupled route is a map `G` from the state `x = (u, p, phi)` to a new one, and it converges linearly with one slow mode. Anderson acceleration of depth `m` replaces the new state `G(x_k)` by the combination, with coefficients of sum 1, of the last `m + 1` values of `G` whose combined residual `G(x_j) - x_j` is smallest. Source, read for this amendment: S. Pollock, L. G. Rebholz, M. Xiao, "Anderson-accelerated convergence of Picard iterations for incompressible Navier-Stokes equations", arXiv:1810.08494v1 (2018), Algorithm 2.2, section 4 and section 5 with tables 5.1 to 5.4. There `G` is the Picard linearisation of the steady equations, as here.

- *Fixed point.* At a fixed point every residual is zero and the combination returns the state. The coefficients have sum 1, so prescribed boundary fluxes stay, and a combination of fluxes that satisfy continuity satisfies it. `p` and `phi` take the coefficients found for `u`.
- *Norm.* That of the velocity, as in the paper; here the volume-weighted L2 norm, the paper uses its gradient's.
- *Depth.* **`m = 4`**, the depth with the lowest convergence rate at each of the three Reynolds numbers of the paper's table 5.2. It is not searched for here. The paper calls `m = 3` more stable and suspects its minimiser (`fminsearch`) for that; here the least-squares problem is solved directly.
- *Least squares.* In differences of successive residuals, by modified Gram-Schmidt from the newest to the oldest. A difference of which less than 1e-6 of its norm is left is dropped, since rounding alone would then fix its coefficient to no more than about ten digits.
- *Safeguard.* If the residual norm is more than twice that of the step before, the history is dropped and the step is a plain Picard step. The theory (theorem 2.4) holds only near the solution; a residual that grows has left that range.
- *Where.* Only with `segregated` set. New public field `CoupledSolver::acceleration_depth: usize`, 4 by default; 0 gives D1 and D2 alone. Without `segregated` it is not read.

**Estimate.** Plain Picard has the rate 0.86. The paper's gains at `m = 4` of 0.77 to 0.80 give about 0.67; half of the 123 steps are before the steady range and gain less. About 50 steps of about 80 linear iterations, 4000 in place of about 11 000: with the 3.6 s outside GMRES reduced in proportion, a ratio of about 0.38 of the old route.

**New row, and the limit of A3 as it was:**

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| V2 | D4 | the two cases of V1: `m(depth 4, depth 0)` where they stop; in the step channel the outer iterations until both residuals are below 1e-8, depth 4 against depth 0 | `<= 1e-8`; fewer | tolerance table, two routes; D4 | 1e-11; 0.7 | 1000; 1.4 | code verification |

V1 now compares kept and rebuilt preconditioners at depth 4, as the route runs.

**New mutation MU4:** the combination has the wrong sign. It must be caught by V2.

**T1, a second trial run like T0, recorded and not judged.** If it gives a ratio above 0.45 the design goes on by another amendment; otherwise the three jobs of A3 follow with the code of T1.

**Reading for the decision rule.** T0 missed the limit, and the design was changed because of it. A3 itself is not amended: its set-up, limit and jobs are those of the registration. The results name this history beside the decision.

## Sources read (2026-12-24)

arXiv:1810.08494v1, from the PDF at `https://arxiv.org/pdf/1810.08494`: the introduction, section 2 with Algorithm 2.2 and theorem 2.4, the head of section 4, section 5. No other source is used.

## Addendum 3 (2026-12-24): T1 gives 0.531

T1, run 51639475915, one job (AMD EPYC 9V74), one round, the code of 9aa69ce8e; CPU seconds on 1 thread: old route 38.95 (118 steps), base 37.56 (118), new 20.67 (**97 steps**), default 17.16 in the base and 17.31 in the new code, equal digests. New over old **0.531**, new over base 0.550, coupled over default 1.19. The limit 0.5 would be missed, and 0.45, from which the registered jobs may start, is not reached. The steps fell from 123 to 97 only; the estimate was 50.

In the same job U1, V1 and V2 passed and MU1 to MU4 were each caught by the named test.

## Amendment 4 (2026-12-24): P1, the profile of the accelerated route

Written before the run. **P1, recorded and not judged:** P0 again on the code of 9aa69ce8e, with these additions in the copy on the gate branch: for every outer iteration the norm of the residual `G(x) - x`, the gain of the least squares (what is left of it over its norm), the coefficients and whether the history was dropped. And, for the cost of a linear iteration, at outer iterations 10, 30 and 60 the same linear system is solved again from the same start with a restart length of 40 and of 100, printing iterations and seconds; these extra solves do not enter the run.

## Addendum 4 (2026-12-24): P1, what the acceleration does and what is left

Run 51643685556 (AMD EPYC 7763). A first start, 51642967507, did not compile: the clock code had a wrong format string, which the local check had shown and I had overlooked. It measured nothing. P1 repeats T1's run bit for bit (97 steps, the same digest).

- **The gain of the least squares is about 0.9, not the 0.77 to 0.80 of the paper.** All four differences are used in every step from the sixth on, so neither the drop rule nor the safeguard limits it (the history was dropped once, in step 2). The coefficients are near zero in most steps: the new residual is nearly orthogonal to the differences. So "one slow mode" in amendment 3 was wrong; the steady factor 0.86 of plain Picard is not one mode. A reading of the cause, not tested: each solve is exact to one tenth only, and that remainder is no function of the state. The acceleration does lower the linear iterations, from about 102 to 40 to 85 a step.
- **A restart length of 100 does not pay.** At steps 10, 30 and 60: 47, 73 and 77 iterations against 50, 85 and 86, but 0.205, 0.280 and 0.294 s against 0.161, 0.278 and 0.284 s. It stays at 40.
- **Where the time is:** GMRES 22.2 of 24.8 s; the AMG cycle 11.1, the ILU sweeps 3.9, the operator 2.0; the continuity block 1.75, the momentum blocks 0.47, the preconditioner 0.35.

## Amendment 5 (2026-12-24): a Schur matrix of the compact stencil (D5)

Written before the code and before any run of it. No limit changes.

**D5.** The preconditioner works on `S = C - sum_k D_k diag(M_k)^-1 G_k`, with 101 604 entries on C4, 12.7 a row. Let `A_c` be the compact pressure operator (5 points in 2-D) and `A_w = -D G` the wide one, both with the coefficient `V / diag(M)`. ADR 1097 gives the flux the coefficient `alpha V / diag(M)` with the segregated `alpha`, while the route's own relaxation is 1. So the continuity block is `C = alpha A_c - alpha A_w`, and

    S = alpha A_c - alpha A_w + A_w = alpha A_c + (1 - alpha) A_w.

On a smooth pressure `A_w` and `A_c` agree, and on a uniform mesh `0 <= A_w <= A_c`. So `alpha A_c <= S <= A_c`: with C4's `alpha = 0.9` the compact matrix is within 10 % of `S` in every mode. The route therefore uses `A_c` in place of `S`, in the preconditioner only: the coefficient of a face is the linear interpolation of `V / a_P` (`a_P` the mean of the diagonals of the `M_k`) times the face's Laplacian coefficient; an open face keeps its term `rAtU |S| / dn` of the continuity block; the reference row stays `p = p_ref`. That is 39 520 entries in place of 101 604. The system that is solved does not change, so the fixed point does not either.

New public field `CoupledSolver::compact_schur: bool`, `true` by default and read only with `segregated` set.

**Estimate.** The AMG cycle costs in proportion to its entries: 11.1 s become about 4.5 s, 0.74 of the route of T1, with at most a few per cent more iterations. Ratio to the old route about 0.40.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| V3 | D5 | the two cases of V1: `m(compact, full)` where they stop; in the step channel (`alpha = 0.9`) the linear iterations until both residuals are below 1e-8, compact over full | `<= 1e-8`; `<= 1.25` | tolerance table, two routes; D5: a bound of 1 / 0.9 = 1.11 on the spread of the modes, rounded up for the paths of the outer iteration | 1e-11; 1.05 | 1000; 1.2 | code verification |

V1 and V2 now run with the compact matrix, as the route does.

**New mutation MU5:** the compact matrix takes the coefficient without the interpolated `V / a_P`. It must be caught by V3.

**T2, a third trial run like T1**, recorded and not judged, with the same rule for going on (0.45). V1 to V3, U1 and the mutations run in the same job after the timing.

## Addendum 5 (2026-12-24): T2 gives 0.403; MU5 is not caught

T2, run 51645399392, one job (AMD EPYC 9V45), one round, the code of da01fb4ba; CPU seconds on 1 thread: old route 28.77 (118 steps), base 31.17 (118), new 11.58 (94), default 12.84 in the base and 12.72 in the new code, equal digests. New over old **0.403**, new over base 0.371, coupled over default 0.91. So the registered jobs may follow.

In the same job U1 and V1 to V3 passed; V3 (b) took 0.976 times the linear iterations of the full matrix, (a) 0.996. MU1 to MU4 were caught by the named tests. **MU5 was not caught: V3 passed with it.** A wrong size of the whole pressure block moves one cluster of eigenvalues of the preconditioned system and leaves it a cluster, and GMRES needs as many iterations as before. So the iteration count of V3 cannot see this fault. MU5 stands as not caught by its registered check.

## Amendment 6 (2026-12-24): a test of the bound that D5 rests on

Written before the test and before its run. D5's reason is `alpha A_c <= S <= A_c`, and no check looks at it. With `r` the value of `V / a_P` in a cell, a uniform mesh and any pressure `x` that is zero in the reference cell, `x . A_w x = sum_c r_c |sum_f (x_f - x_c) S_f|^2 / V`, and in each direction the square of the mean of the two face differences is at most the mean of their squares; summed over the cells that is `x . A_c x` with the interpolated `r`. So the bound holds exactly, not only for smooth pressures.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| U2 | D5 | cavity 8 x 8, SIMPLE at `alpha = 0.7`, the two matrices of the first outer iteration: `x . S x / x . A_c x` for a smooth, a chequered and three uneven pressures, zero in the reference cell | between `0.7 - 1e-12` and `1 + 1e-12` | derived above; tolerance table, rounding | inside | exact | code verification |

MU5 must be caught by U2. This does not make up for the miss of V3: by the decision rule a mutation that its registered check did not catch means partial, and the results say so. The assembly of the compact matrix moves into a function; its bits do not change, and the jobs of A3 run on the code after this change.

## Addendum 6 (2026-12-24): results

Model: Claude Opus 5.6 (`claude-opus-5-6`). Timed code: 3718c222b; the merge ab19e345d of the pull request's base after it changes no solver file, and the tests below ran on that merge.

| Row | Limit | Measured | Met |
| --- | --- | --- | --- |
| A1 | converged at 1e-8 within 500 steps | 94 steps, `res_u` 9.8e-9, `res_p` 5.0e-11 | yes |
| A2 | `<= 1e-6` | **8.09e-7** (default 613 steps, converged); above the estimate of 6.7e-7 | yes |
| A3 | `<= 0.5` | jobs 0.376, 0.381, 0.368; median **0.376** | yes |
| A4 | pass; equal | `baseline_hashes` passed, unedited; default C4 with one digest in the base and the new code in all jobs | yes |
| U1 | equal bits; both refused | equal; refused | yes |
| U2 | in [0.7, 1] | 0.954, 0.718, 0.787, 0.790, 0.786 | yes |
| V1 | `<= 1e-8`; fewer; equal | 1.5e-11 and 1.3e-12; 2 builds in 300 and 3 in 47 iterations; 300 and 46, one a step | yes |
| V2 | `<= 1e-8`; fewer | 7.1e-11 and 4.2e-12; 33 against 39 | yes |
| V3 | `<= 1e-8`; `<= 1.25` | 1.7e-11 and 1.2e-12; 0.976 | yes |
| R1 | 0 failed | 0 of 183 (run 51660845774: the 14 binaries of the rows A1 to R1, `gate.yml -f only`) | yes |
| Q | clean, but for generated pages | rustfmt and clippy of rcfd-fv and rcfd-api clean; all 652 mutation patches apply; `docs_site` in the checks of the pull request | yes, `docs_site` open here |

**A3 in seconds** (run 51648685251, 1 thread, process CPU time, medians of 3 rounds):

| Job | Processor | Old route | Base | New route | Default |
| --- | --- | --- | --- | --- | --- |
| 1 | AMD EPYC 9V74 | 40.36 | 38.81 | 15.17 | 17.38 |
| 2 | AMD EPYC 9V74 | 38.91 | 37.77 | 14.83 | 17.06 |
| 3 | Intel Xeon Platinum 8573C | 41.75 | 40.23 | 15.34 | 15.36 |

Steps 118, 118, 94 and 613; every run converged, one digest for each code. ADR 1097 measured 22.3 s for the old route and 10.4 s for the default on the maintainer's machine; those seconds are not comparable with these. New over base: 0.391, 0.393, 0.381, so the limit is met without the gains made since ADR 1097. Coupled over default: 0.873, 0.869, 0.999 (2.14 in ADR 1097). F-1130's limit of 0.2 for that ratio on C4 stays missed.

What each part gave, from the trial runs, over the old route: D1 and D2 0.905; with D4 0.531; with D5 0.403 (one round each, on three different runners).

### Mutations

| Id | Result |
| --- | --- |
| MU1 | caught by V1 |
| MU2, MU3 | caught by U1 |
| MU4 | caught by V2 (V1 and V3 fail too) |
| MU5 | **not caught by V3, its registered check** (run 51645399392); caught by U2, added afterwards by amendment 6 (run 51648685251, job 1) |

### Deviations

- The test of A1 and A2 ran twice: in run 51660845774, which does not print the numbers of a passed test, and again in run 51664713525 on the same code to read them. It passed both times.
- The registered design (D1, D2) missed by far in a trial run, 0.905 for an estimate of 0.40. D4 and D5 were added by amendments 3 and 5, each before its code, after a profile. No limit changed.
- Two estimates of D4 were wrong: 50 steps (94 to 97 came out) and one slow mode (there are several).
- Three trial runs and two profiles came before the registered jobs. The depth 4, the factor 2 and the restart length were not varied to find a better result; the restart length 100 was measured once, beside the run, and not taken.
- Two starts of the profiles broke off before they measured anything, both by mistakes in my clock script.
- U1, V1 to V3 and the mutations ran in the trial jobs too, as their amendments said.

Size (actual): partial; 0; 0; 1; 300000

### Decision

**partial**, by the registered rule: every row is met, but MU5 was not caught by its registered check. The acceptance itself is met in every clause. Whether the later test U2 is enough for "done" is the lead's to say; I do not say it for my own work.

### Not shown

- The time on the maintainer's machine, and any time with more than one thread.
- Any case but C4 for the time. The step channel and the cavity were checked for the solution and the counts, not timed.
- That depth 4 helps, or does no harm, at higher Reynolds numbers or on 3-D meshes. The safeguard acted once, at step 2 of C4.
- The bound of D5 on meshes that are not uniform. There the compact matrix is still only a preconditioner, so the solution is not at risk, but the number of linear iterations is not known.
- Why the acceleration gains less here than in its paper.

## Open questions for the maintainer

1. The time was judged as a ratio on hosted runners, on the lead's word, because nothing is timed on the maintainer's machine any more. (a) This reading holds for F-1192. (b) One timing on that machine is made when it is quiet. Recommended: (a); the median 0.376 is far enough from 0.5 that the processor does not decide it.

## For the lead: roadmap entries

Status proposed: partial.

> ADR 1528, 2026-12-24, partial by the registered rule, with the whole acceptance met: C4 by the coupled route of ADR 1097 takes 0.376 of that route's 1-thread CPU time (median of 3 hosted jobs, 0.368 to 0.381, limit 0.5; old and new code in the same job, on the lead's word), 94 steps in place of 118, fields 8.1e-7 from the default's (limit 1e-6), defaults bit-identical. It keeps its preconditioner across steps, accelerates the outer iteration (Anderson, depth 4) and preconditions the pressure with the compact operator. One of five mutations was not caught by its registered check; a test added afterwards catches it.

> gap: Nothing of the acceptance is missing. The registered rule gives partial because mutation MU5 was not caught by its registered check V3, only by U2, added by amendment 6. The time was judged as a ratio on hosted runners on the lead's word; the seconds on the maintainer's machine are not measured (ADR 1528, question 1).

No follow-up is proposed.

## Note (2026-12-24)

`process_report.py --check` takes the reference `(ADR 1528, question 1)` in the gap above for a cited source with a year. It is no source: it points to question 1 in this file, section 1 of the open questions.

## Note of the lead (2026-12-24): F-1192 counts as done

Every clause of the acceptance is met and no limit changed. MU5 passed its registered check V3; U2, added by amendment 6, catches it, and
that is enough to guard the coefficient. Question 1 is answered yes, under the maintainer's standing instruction to take the recommended
option: the ratio of old to new code on the same hosted machine counts as the acceptance's time. The seconds on the maintainer's machine
are not measured.
