# ADR 1437: F-1358 registration: a flow that is not finite in a coupled step ends as diverged

Status: **REGISTERED 2026-12-24, written before any code of F-1358 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief `docs/adr/briefs/f1358-nonfinite-coupled-exit.md` ([the brief](briefs/f1358-nonfinite-coupled-exit.md)) and follows `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 7. Branch `f1358-nonfinite-coupled-exit`, base 818a2579b merged with `lead-batch20-1223` (109fa90e3), scratch folder `E:/projects/cfd/w49i-work/f1358-scratch`.

Size (agent): done; 0; 1; 1; 133024

## The acceptance, by clause

(a) A case whose implicit or strongly coupled step gives a flow that is not finite ends with the state `diverged` and exit code 6. (b) Its message names the step and the iteration of the coupling. (c) Runs that do not diverge keep every bit. (d) An existing test that pins `failed` is reported with its text, not edited.

## The cause, read

In a trial whose flow is not finite the guard of ADR 0067 trips and writes `PimpleSolver::diverged`. `step_implicit` and `strong_step_motion` see a velocity or a load that is not finite, put the solver back and return their error. Putting it back clears `diverged`. The case run asks only that field, so it takes the error for a failure of the motion: `failed`, exit code 1, no `divergence` in the `finish` event.

## Design

**D1, the record.** A new public field `PimpleSolver::trial_divergence`, `None` by default. The two coupled steps clear it when they start, and at their "not finite" errors they keep the guard's record there before the solver is put back. Their error texts, and the solver put back with `diverged` empty, stay: ADR 1274, ADR 0250 and the tests of ADR 1410 hold them.

**D2, the case run.** After a step's error it takes the record. The reason is the text of today, then `; ` and the guard's message, with the cell's position on the mesh of the last good step, which is the mesh the solver holds again. `Simulation::diverged` is true, so the state is `diverged` and the exit code 6, and `divergence_json` gives the record as after any other trip.

**D3, not changed.** A load that is not finite while the guard has not tripped (an overflow in the sum of finite pressures) has no record and stays `failed`. So do a coupling that does not converge at its cap, `FlowWall::advance` of the solid coupling, the overset step, and the service's background run, which is F-1357.

## Checks

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| L1 | a | library: `step_implicit` with several iterations (annulus, sector) and the strong coupling of a body, a viscosity that is not a number: the record holds the step's number and a quantity that is not finite; the solver is put back, `diverged` empty; a good step afterwards clears the record | every case | acceptance | met | 1 | code verification |
| K1 | a, b | a case run, two good steps and then a viscosity that is not a number: implicit rotor, strong body, strong region: `diverged`, 6; the reason begins with the text of today and holds "step 3", "iteration 1" and the guard's message; `divergence_json` says `non_finite`, step 3, last good step 2; no monitor row of the third step | every case | acceptance | met | 1 | code verification |
| K2 | a | the binary, `rcfd run`, on case files alone, with a start of 1e200 m/s and a Courant limit of 1e300: implicit rotor and strong body: exit code 6, and the `finish` event has the state `diverged` and a `divergence` | every case | acceptance | met | 1 | code verification |
| K3 | a | a coupling that does not converge at its cap with a finite flow stays `failed`, 1, without a `divergence` | exact | D3 | met | 1 | code verification |
| B1 | c | the dumps of `diverged_step_case_f1336` (14 cases: untripped, a Courant trip, the lag refusal, the cap, the service, not finite), old and new program | equal bytes; in `not_finite` only the state, code and reason of `implicit`, `strong body` and `strong region` differ | rule 3 | equal | 1 | unchanged default output |
| B2 | c, d | the existing tests that move a mesh, couple, or read a state or exit code, with `baseline_hashes`, unedited | 0 failed but for the test below | rule 2 | 1 | 1 | unchanged default output |

## The existing test that pins the old state

Read before any run: `crates/rcfd-api/tests/diverged_step_case_f1336.rs`, `k1_k2_a_third_step_that_is_not_finite`, line 325, `("failed", 1)` for `implicit`, `strong body` and `strong region`. It must become `("diverged", 6)`, or the item cannot be. It is not edited here; the edit is put to the lead for the one who may allow it.

## Mutations

MU1 the implicit step keeps no record (L1, K1). MU2 the strong coupling keeps none (L1, K1). MU3 `Simulation::diverged` does not look at it (K1, K2). MU4 the record is not cleared at the start of a step (L1). MU1 is committed as a patch.

## Decision rule

Done when every row is met, the four mutations are caught, and the edit above is allowed and made. Partial until then, or when a clause is missed.

## Amendment 1 (2026-12-24, before any code and any run): the pinned state

The lead allowed the edit named above: the test is of F-1336, taken into batch 20 and not on `origin/main`. Line 325 of `crates/rcfd-api/tests/diverged_step_case_f1336.rs` now expects `("diverged", 6)`. The `("failed", 1)` that it pinned was the old behaviour, recorded by ADR 1410 as seen and not changed. Nothing else in that file is edited; its comment "the coupled steps say so themselves, as before" speaks of the text, which stays.

## Amendment 2 (2026-12-24, after the first run of every check, before the corrected code): where the case run keeps the record

The first program met L1, K1, K2, K3, B1 and B2 (but for one known test) and all four mutations were caught. The check of the committed patches then found that `turbulence_runaway_stop_f1349.mutation.patch` no longer applied, because D2 had added a line to `Simulation::diverged`. The patch is not edited; the design changes. The case run keeps no field of its own. After the step's error it writes the record back to `PimpleSolver::diverged`, as the overset step does, so that `Simulation::diverged` and `divergence_json` stay as they were. What a run shows is the same.

MU3 becomes: the case run does not put the record back (K1, K2). L1, K1, K2, K3, B1 and the four mutations run again on the corrected program with unchanged limits, and B2 on its merge with `lead-batch20-1223` of today.
