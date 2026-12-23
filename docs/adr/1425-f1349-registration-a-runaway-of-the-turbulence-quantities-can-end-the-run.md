# ADR 1425: F-1349 registration: a runaway of the turbulence quantities can end the run

Status: **REGISTERED 2026-12-23, written before any code of F-1349 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on [the brief](briefs/f1349-turbulence-runaway-stop.md) (`docs/adr/briefs/f1349-turbulence-runaway-stop.md`) and under `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1349-turbulence-runaway-stop` at a16e85d69, scratch folder `E:/projects/cfd/w49i-work/f1349-scratch`.

Size (agent): done; 0; 1; 0; 350000

## The acceptance, by clause

(a) An opt-in, off by default, ends a steady or transient run at the first iteration or step at which the watch of ADR 1415 finds a quantity outside its range, with state `diverged`, exit code 6 and the sentence as the reason. (b) The annulus of ADR 1415 ends at step 23, the steady channel at iteration 3. (c) A run in range gives the same bytes with and without the key. (d) Without the key every bit stays, the hash and the text of a case among them; no existing test or golden is changed. (e) It fits F-1336 (ADR 1410), which ends a moving step that diverged.

## What was read

ADR 1415 and its code (`turbulence_range.rs`, `watch_range`, the ends in `runctl.rs`, `service.rs`, the CLI); the opt-in stop of ADR 1387; the coarse pre-solve (`init.rs`); the diff of `f1336-diverged-step-is-an-error` at 537faef97 and its ADR 1410. **Not blind**: ADR 1415 has the two runs, with step 23 and iteration 3.

## Design

**D1, the key.** `turbulence.stop_on_runaway`, boolean, default `false`, left out of the hash and of the written text at its default. It does nothing for a laminar case or a model without transport equations, which have nothing to watch. For the stresses of `rsm` and the quantities of a plugin it acts on a value that is not finite only, as the watch does.

**D2, the end.** The watch looks after each step, as today. With the key, the first quantity outside its range sets the failure and the stop reason of the simulation to the sentence of ADR 1415, marks the step as the last and not converged, and `diverged()` is true. This wins over a step that converged, met a stop condition or reached the end time in the same step: its numbers are no solution. `runctl::drive` ends the run right after that step, before a periodic checkpoint and before the step limit, as it does for the steady guard.

**D3, a run's own message stays.** If the same step already has a failure, a trip of a divergence guard or a residual that is not finite, that message ends the run as today and the runaway is said beside it.

**D4, said once.** The reason has the sentence, so there is no `warning` event besides (as ADR 1387 does with its opt-in stop). The `finish` event has `turbulence_runaway` as today and a `divergence` record of `kind = "turbulence_range"`: `solver`, `quantity`, `iteration` or `step`, `cell`, `position`, `value`, `limit`, `last_good` (the step before).

**D5, the service.** `run.start` and `run.step` end the session's run as `failed` with the sentence and an `error` event, as for the steady guard; `run.headless` returns the outcome of `drive`.

**D6, the coarse pre-solve.** `initial.method = "coarse"` runs the case on a coarse mesh to get a start. That run ignores the key, as it ignores other ends: else a pre-solve that ran away would give the run another start with the key than without, against clause (c).

**D7, a live change of the model** after such an end starts a new watch and clears the failure, so the session can go on, as it can after a normal end.

**D8, F-1336.** That item makes a moving step whose flow tripped the guard an error inside the library and keeps `diverged`, message, state and exit code of the case run. It sets the solver's own record; D2 sets the simulation's. By D3 the solver's record goes first. The two are merged in a scratch copy and both files of tests are run there.

## Checks

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| S1 | a, b | the annulus of ADR 1415, 30 steps asked, with the key, through `runctl::drive`: state, exit code, number of steps, reason; no `warning`; the `divergence` record; fields against a run without the key stopped after 23 steps | `diverged`, 6, 23, the sentence and no more; equal bits | acceptance | as stated | exact | code verification |
| S2 | a, b | the steady channel of ADR 1415 (row R6), 5 iterations asked | `diverged`, 6, 3, the sentence | acceptance | as stated | exact | code verification |
| S3 | a | a small steady channel: k, omega, epsilon, nuTilda set to 1e12 after 5 iterations, each | ends at iteration 6 and names it | acceptance | as stated | exact | code verification |
| S4 | a | in S2 with 3 iterations asked, so that the iteration limit is met in the same step, and with `max_steps` 3 | `diverged`, 6 | D2 | as stated | exact | code verification |
| S5 | d | the Courant guard trips in the annulus before step 23 (Euler, a rotor that speeds up from step 15), with and without the key | equal state, exit code and reason, the guard's | D3 | equal | exact | code verification |
| S6 | a | the service: `run.start`, `run.step`, `run.headless` on S2 | `failed` with the sentence, one `error` event; the same; outcome `diverged`, 6 | D5 | as stated | exact | code verification |
| S7 | c | the coarse case of a case with the key against that of the case without | equal content hash | D6 | equal | exact | code verification |
| S8 | a | after the end of S2 a live change of the model to one that stays in range | goes on, no failure | D7 | as stated | exact | code verification |
| C1 | a | the program `rcfd run` on S1 and S2 | exit code 6, the sentence on the standard error | acceptance | as stated | exact | code verification |
| B1 | c | 18 cases in range (SST, k-epsilon, Spalart-Allmaras; steady and transient; `upwind`, `linear_upwind`, `tvd_van_leer`), the key against none: output files, standard output, exit code | equal bytes, but for the echo of the case text or its hash where a file has one | acceptance | equal | exact | code verification |
| B2 | d | the same 18, S1, S2 and S5 without the key: the base's program against this one | equal bytes | acceptance | equal | exact | unchanged default output |
| H | d | content hash and text: no key against `false`; against the value of the base build; `true` differs and is read back the same | equal; equal; as stated | acceptance | as stated | exact | unchanged default output |
| B3 | d | unedited: `baseline_hashes`, `case_hashes_w48u`, `w48v_case_hashes`, `turbulence_range_f1340`, `residual_growth_f1315`, `divergence_guard_w32c`, the tests that read the schema, the rules, the outcome or the service, `--lib` of rcfd-api, `docs_site`, the Studio's inventory test | 0 failed; a failure of the base is named and shown on the base | rule 3 | 0 | exact | unchanged default output |
| F | e | a scratch merge with 537faef97: S1 to S8, H and the two test files of F-1336 | 0 failed | brief | 0 | exact | code verification |
| Q | | rustfmt, clippy, `process_report.py --check` | clean, but for generated pages | rules 7, 9 | clean | exact | code verification |

A test that pins a list of every schema key and fails for the added row alone is reported as an additive golden edit (rule 3) and not edited here; the row of the Studio's `inventory.json` is added here, as the brief allows.

### Mutations

In a copy: MA the stop acts on transient runs only: S2. MB the key enters the hash at its default: H (against the base's value). MC the runaway replaces a failure or a trip of the same step: S5's committed part. MD the coarse case keeps the key: S7. ME `diverged()` leaves the runaway out: S1. MF `run.step` ends as finished: S6. **MB and ME are committed beside the test.**

For MC, S5 has a second part: k is set outside its range just before the step in which the guard trips, so that both are found in one step.

## Decision rule

**done** when every row is met in its registered run and every mutation is caught. A miss becomes an ignored `*_known_miss` and the item is **partial**.

## Not covered

A default of `true`; a stop on low values; a stop for the library without `Simulation`; the exit of a run that ran away without the key, which stays as it is.


## Addendum 1 (2026-12-23): results

Library of the runs: f7b772330, the only library commit.

| Row | Limit | Measured | Met |
| --- | --- | --- | --- |
| S1 | `diverged`, 6, 23, the sentence; equal bits | so: omega 2.553e10 at step 23; velocity, p, k, omega and nut equal bit for bit to 23 steps without the key | yes |
| S2 | `diverged`, 6, 3, the sentence | so: omega 1.542e12 at iteration 3 | yes |
| S3 | iteration 6, named | k, omega, epsilon, nuTilda, each at iteration 6 | yes |
| S4 | `diverged`, 6 | so, with 3 iterations allowed and with `max_steps` 3 | yes |
| S5 | equal, the guard's | Courant guard at step 18 with and without the key; in one step with a runaway of k (step 17) the guard's message stays | yes, second part at the fifth form, see below |
| S6 | as stated | so, in all three calls | yes, after a repair, see below |
| S7 | equal | equal | yes |
| S8 | goes on, no failure | 20 iterations with `tvd_van_leer` | yes |
| C1 | 6, the sentence | S1: 6 (0 without the key); S2: 6 (5 without) | yes |
| B1 | equal bytes | 18 of 18; no file has an echo of the case, so nothing was left out of the comparison | yes |
| B2 | equal bytes | 21 of 21, the standard error too | yes |
| H | as stated | so; base value d3bf00074c6e0476 | yes |
| B3 | 0 failed | rcfd-api with its lib tests 1108 passed (the 8 new ones among them), rcfd-cli 54, rcfd-mcp 318 and 1 failed, rcfd-workspace 46, rcfd-runner 11, `docs_site` 2, the Studio's four test files on the schema and the inventory 38. The one failure, `structural_run_f990`, asks for `rcfd-solid-run.exe`, which this build folder did not have; with it built the test passes | yes, see left |
| F | 0 failed | the merge has no conflict; the 8 tests here, 6 and 6 of the two files of F-1336 pass, see below | yes |
| Q | clean | rustfmt and clippy clean; `process_report.py --check` names `docs/adr/index.md` only; all 538 tracked mutation patches still apply | yes |

**Mutations.** Six of six caught; the control passed first in the same copy. MA: S2, S3, S6, S8. MB: H. MC: S5. MD: S7. ME: S1, S2. MF: S6. MB and ME are committed beside the test.

**Additive edits of generated files.** One row and its counts in the Studio's `inventory.json`, and the counts in `docs/studio-coverage.md`, both written by `npm run capabilities` from this engine. No other list or golden needed an edit.

**By clause.** (a) S1 to S6, S8, C1. (b) S1, S2. (c) B1, S7. (d) B2, H, B3. (e) F.

**Deviations.**

- **S6 failed in its first run**: `run.wait` returned before the `error` event was there, because the worker set the state first. The event now goes first for this end. The older ends of the worker have the same order still and are not changed here.
- **The second part of S5 needed five forms** to get both ends into one step; no limit was changed. With k at 1e15 the flow became so viscous that the guard did not trip and the runaway rightly ended the run (forms one and four); omega at 1e15, and k in one cell only, were back in range after the step (two and three). In the last one the rotor jumps by about 50 rad in step 17. An intermediate try of that form had the jump one step before k was set; it passed and was corrected, since it did not show what it says.
- **Row F failed in its first run**, 3 tests of F-1336 and S6: the build folder was that of the mutations, and cargo took the library of the last one, MF, for current, since the files of the merged copy were older. After a touch of all sources the same copy passed.
- The hand-written inventory row lacked the counts; four tests of the Studio failed until the file was generated.

Size (actual): done; 0; 1; 0; about 450000

**Decision by the rule: done.**

**Not shown.** The end was run in the library, the program and the service, not in the Studio's window. The stop on a value that is not finite is held by the watch's own test of ADR 1415; no run of this item ends that way. The library's `Simulation` ends at a runaway only if the step has no residual that is not finite (D3).

## Open questions for the maintainer

None.

## For the lead: roadmap entries

> Proposed status: done.

> ADR 1425, 2026-12-23, done: the new key turbulence.stop_on_runaway, false by default, ends a steady or transient run at the first iteration or step after which k, omega, epsilon or nuTilda is outside the range of ADR 1415, or a turbulence quantity is not finite: state diverged, exit code 6 and the sentence of ADR 1415 as the reason, with a divergence record of kind turbulence_range. The sliding annulus ends at step 23 and the steady channel at iteration 3, also when that iteration is the last one allowed. If the same step ends with a message of its own, such as that of the Courant guard, that message stays. A session of the service ends as failed with the sentence. The coarse pre-solve of initial.method ignores the key. In 18 runs in range (three models, three schemes, steady and transient) every output file is the same byte for byte with and without the key; without it the files, the hash and the text of a case are those of the base. It merges cleanly with F-1336 and the tests of both pass together. Six of six mutations caught.
