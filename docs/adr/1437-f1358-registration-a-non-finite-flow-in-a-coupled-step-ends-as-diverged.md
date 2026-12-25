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

## Addendum 1: results (2026-12-24)

Windows, release profile, two threads. The program is that of amendment 2; the first program had met the same rows.

| Id | Result | |
|---|---|---|
| L1 | annulus, sector and strong body: the record names step 3 and a velocity that is not finite; the solver is put back; a good step clears the record | met |
| K1 | implicit rotor, strong body, strong region: `diverged`, 6; the text of before, then `; PIMPLE divergence guard: velocity is NaN (not finite) at step 3, outer iteration 1, momentum predictor, cell 0 at ...`; `divergence_json` as registered | met |
| K2 | the binary: exit code 6, the `finish` event `diverged` with its `divergence`, both cases | met |
| K3 | the cap reached with a finite flow: `failed`, 1, no `divergence` | met |
| B1 | whole, trip, lag, stop and service: equal bytes; `not_finite`: only the three named lines differ, in state, code and reason | met |
| B2 | on the merge with `lead-batch20-1223` at a4e7038bb, unedited but for amendment 1, with `baseline_hashes`: rcfd-fv 519, rcfd-api 1396, rcfd-turb 84, rcfd-cli 85, rcfd-mcp 154, rcfd-runner 4, rcfd-post 82, rcfd-workspace 20 passed; 1 failed, `steep_faces_f1316::s1_every_shipped_case_is_silent`, known from the base (ADR 1410, addendum 1) | met but for that test |

**Mutations: 4 of 4 caught.** MU1 by L1, K1 and K2; MU2 by L1, K1 and K2; MU3 by K1 and K2; MU4 by L1. MU1 is committed as `crates/rcfd-fv/tests/nonfinite_trial_f1358.mutation.patch`. Every committed patch applies.

**A miss of the first program, kept.** It broke the context of one committed patch of ADR 1425 (amendment 2).

**Not shown.** The strong coupling's error for a load that is not finite keeps the record by the same line, but no test reaches it with a finite velocity. A load that overflows without a trip stays `failed` by reading only. No run in the service has a coupled step whose flow is not finite. Linux was not run.

### Size (agent), actual

done; 0 further registrations, 2 amendments; 2 heavy runs (the suites, once for each program); 1 question, to the lead (the edit of amendment 1); the bytes read were not counted.

### For the lead: roadmap entries

Proposed status: done.

> ADR 1437, 2026-12-24, done: a case whose implicit rotor or strongly coupled body or region gives a flow that is not finite ends with the state diverged and exit code 6; before, it ended as failed with 1. The message is the one it had, which names the step and the iteration of the coupling, followed by that of the divergence guard, and the finish event has the divergence. A coupling that does not converge within its cap with a finite flow stays failed, as does a load that is not finite while the guard has not tripped. The library calls return the errors they had and keep the record of the guard beside them in PimpleSolver::trial_divergence. Runs that do not diverge keep every bit. 4 of 4 mutations caught.
