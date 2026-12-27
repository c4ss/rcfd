# ADR 1534: F-1340 registration: a runaway is said wherever the end of a run is read

Status: **REGISTERED 2026-12-25, written before any code of this part of F-1340 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the lead's brief of 2026-12-25 (given as text: the open part of F-1340, the gap of [ADR 1415](1415-f1340-registration-a-runaway-of-the-turbulence-quantities-is-reported.md)) and under `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1340-runaway-says-so` from 34ac1badb. Tests run hosted only.

Size (agent): partial; 0; 0; 1; 700000

## The task, by clause

(a) Every place where the end of a run is read is listed, with what it says today of a runaway, a run that did not converge and a good run. (b) The end itself says it, in one field owned by the engine that every reader passes on; a healthy run keeps every byte. (c) No other exit code than today's without the maintainer; an opt-in, and the question. (d) A limit for low values and for the Reynolds stresses only if it can be derived, and only if no committed case trips it. (e) Tests with a real runaway, a healthy run and one that only did not converge, and planted faults, each caught by its own test. (f) No existing test, golden or mutation patch is edited.

## What was read

ADRs 1415, 1425 (`turbulence.stop_on_runaway`), 1410, 1436, 1451 and 1456 (`diverged: true`); the watch, `runctl.rs`, `service.rs`, `study.rs`, `chain.rs`, `design/case_eval.rs`, `design/opmap.rs`; the runner's `finalize`; `queries.rs`, `runs.rs` and `design.rs` of rcfd-workspace; the CLI; the Python package; the Studio's run models; the skills of the plugin. **Not blind**: ADR 1415 has the two runs that run away, at step 23 and at iteration 3.

## Clause (a): who reads the end, and what it says today

"R" is a runaway in a transient run that reaches its end time (the annulus of ADR 1415), "N" a steady run at its iteration cap, "G" a good run. From reading the code.

| Reader | G | N | R today |
| --- | --- | --- | --- |
| Exit code of `rcfd run` | 0 | 5 | **0** |
| `finish` event: `state`, `ok` | `converged` or `finished`, true | `not_converged`, false | **`finished`, true** |
| `finish` event: `reason`, `turbulence_runaway` | the reason, absent | the reason, absent | the sentence, the record |
| Last line of `rcfd run`; report page | nothing | a warning | the sentence |
| `RunOutcome` in the library, `outcome` of `run.headless` | as the event | as the event | only in the text of `reason` |
| `status.read`, `read_status_stream` | state, code, reason | the same | only in the text of `reason` |
| `status.json` of a project run, so `run_status`, `wait_run` | `finished`, 0 | `finished`, 5 | `finished`, 0; only in the text of `reason` |
| `metrics.json`, `read_metrics` | the `finish` event | the same | the record, inside `solver_finish` |
| `list_runs`, `compare_runs` | `finished` | `finished` | **`finished`** |
| Session: `run.status`, `run.wait`, `finished` event | `finished`, `converged: true` | `converged: false` | **`converged: true`**; the record two levels down in `simulation` |
| `session.list` | `finished` | `finished` | **`finished`** |
| `rcfd study`: row, message | `ok`, 0 | `failed`, 5, the reason | **`ok`, 0, no message** |
| `rcfd map`: row, message | `converged` | `not_converged` | **`converged`, no message** |
| Design study: candidate | usable | not usable | **usable, no message** |
| Chain: `stage_finish`, `chain_finish` | accepted, 0 | 5 | **accepted, 0; later stages start from it** |
| Python `RunResult` | `ok` | not `ok` | **`ok`** |
| Studio: list, bands, run page | converged or finished | finished, with the reason | **the same as a good run**; the reason is hidden on the page |
| Studio: plots and settings page | "has finished and converged" | "without converging" | **"has finished and converged"** |

With `turbulence.stop_on_runaway = true` every row above says `diverged` or `failed`, exit code 6, today.

## Design

**D1, the field.** `turbulence_runaway`, the record that the `finish` event has since ADR 1415 (`quantity`, `value`, `limit`, `cell`, `position`, `step`, `message`). No second name is made. **It is there if and only if a quantity left its range; a reader needs to look for nothing else.** A run in range has no such member anywhere, so that its bytes stay. Where only text fits, the `message` is there.

- `RunOutcome` has it, so `outcome` of `run.headless` and the tasks of the service; `summarize_stream` passes it on.
- A session that finished has it in `run.status`, `run.wait`, the `finished` event and its row of `session.list`; `converged` is `false` then, since the numbers are not a solution.
- `run_status`, `wait_run` and the rows of `list_runs` and `compare_runs` take it from `metrics.json`, as `diverged` (ADR 1456), so recorded runs are told apart too. `status.json` keeps its members: an existing test makes the record by its full list of fields. Its `reason` has the sentence.
- `stage_finish` has it, and `chain_finish` that of the first stage that ran away, with `stage`: a later stage starts from that state, takes it for its own start, and finds nothing.
- The tables of a study and of a map, and a candidate of a design study, have the message in `message`; `rcfd study`, `rcfd map` and a chain print it as a warning at the end.
- Python: `RunResult.turbulence_runaway`.
- The Studio says "ran away" beside the state and shows the message; a mark of convergence is not drawn.
- The three skills of the plugin say what the member means.

**D2, the exit code stays.** `docs/run-control.md` says that state and exit code are what they were, and `r1` of `turbulence_range_f1340.rs` pins `finished` and 0. By the brief it is not changed, and neither are `ok`, the status words of a study or a map and what a design study accepts, which all follow it. The opt-in exists: `turbulence.stop_on_runaway`. A second one, which would only change the code and let the run go on, is not made: it would add a key without a use.

**D3, a limit for the Reynolds stresses.** `R_ij = <u_i u_j>` is a covariance, so `R_ii >= 0`, `R_11 + R_22 + R_33 = 2 k`, hence `R_ii <= 2 k`, and by the Cauchy-Schwarz inequality `|R_ij| <= sqrt(R_ii R_jj) <= (R_ii + R_jj) / 2 <= k`. ADR 1415 has `Q = max(start of k, U^2)` for k. So the reference of each of the six is `2 max(k_start, U^2)`, with `k_start` half the sum of the largest starts and prescribed values of the three normal stresses, which is at least the largest k of the start. The limit is 1000 times that, on the absolute value. The start of the three is taken together, because a shear stress starts at zero and may grow where the flow is at rest.

**D4, no limit for low values.** What can be derived: at a smallest omega inside the flow the gradient of omega is zero, so convection and the cross-diffusion source `2 sigma / omega grad k . grad omega` vanish, diffusion and production are not negative, and `d omega/dt >= -beta omega^2`. A transient run thus has `omega >= 1 / (1 / omega_0 + beta t)`, with `omega_0` the smallest start and boundary value; from omega 5 the floor of 1e-10 is not reached in 1e11 s. A cell at the floor is therefore an error of the scheme. But (1) a steady run has no time, so no such limit; (2) k, epsilon and nuTilda may go to zero where the flow is laminar; (3) a committed test, G2 of `gradient_schemes_sector_f1322.rs` with `quick` for k and omega, is said by ADR 1415 to have cells at the floor for 60 steps without a jump, and passes. A limit that holds would call it a runaway, so by clause (d) none is set. Row L measures (3).

## Checks

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| O1 | b, c, e | `runctl::drive` on the annulus of ADR 1415, 30 steps, and on its steady channel, 5 iterations: outcome, `finish` event, `summarize_stream` | the same record in all three; state and code `finished` 0 and `not_converged` 5 | D1, D2 | as stated | exact | code verification |
| O2 | b, e | controls: the annulus with `tvd_van_leer`; the channel with `upwind` at its cap of 5 | no `turbulence_runaway` in any event, outcome or summary; 0 and 5 | D1 | as stated | exact | code verification (negative control) |
| S1 | b, e | the service on the annulus by `run.start`, `run.step` and `run.headless`: status, `finished` event, `session.list`; controls of O2 | the record at each, `converged: false`; the controls have none, `true` and `false` | D1 | as stated | exact | code verification |
| T1 | b, c, e | a study over `turbulence.convection` on the annulus, `run_case` on both points, and the map's row | the message at the point that ran away and nowhere else; `ok`, `converged` and 0 as today | D1, D2 | as stated | exact | code verification |
| C1 | b, c, e | a chain whose first stage runs away and whose second does not; the same chain with `tvd_van_leer` first | the record in the first `stage_finish` and in `chain_finish` with `stage`; none in the control; code 0 | D1 | as stated | exact | code verification |
| P1 | b, c, e | the program: `rcfd study` and `rcfd map` on the annulus and its control | the warning names the point; exit codes as today | D1, D2 | 0, 0 | exact | code verification |
| M1 | b, e | a project's runner and `rcfd-mcp`: a run that runs away, one at its cap, one that converges: `list_runs`, `run_status`, `wait_run`, `compare_runs` | the record for the first only | D1 | as stated | exact | code verification |
| Y1 | b | `RunResult.turbulence_runaway` from events | the record; `None` without one | D1 | as stated | exact | code verification |
| W1 | b, e | the Studio's unit tests: list entry, run detail, mark, note, band, plot sentence, list words | "ran away" with the message; every other row as before | D1 | as stated | exact | code verification |
| R1 | d, e | the watch on six stresses: just below and just above the limit, positive and negative, a shear stress from zero with the flow at rest; a run with `rsm` in which `Rxy` is set to 1e12 | found above, not below; named at the next step | D3 | as stated | exact | code verification |
| R2 | d | every committed test that solves for the stresses, in a copy whose model writes its largest `value / limit` | no value above 1 | brief (4) | below 1e-3 | 1e3 | unchanged default output |
| L | d | the annulus with `quick` for k and omega, 60 steps | recorded: cells at the floor, the largest omega, nothing said | D4 | some cells | none | code verification |
| B | b, f | unedited: `baseline_hashes`, `turbulence_range_f1340`, `turbulence_runaway_stop_f1349`, `service_diverged_f1357`, `list_runs_diverged_f1369` and what the required check of the pull request selects | 0 failed | rule 3 | 0 | exact | unchanged default output |
| Q | f | rustfmt, clippy, `process_report.py --check`, `git apply --check` of the tracked patches | clean, but for generated pages | rules 7, 9 | clean | exact | code verification |

### Mutations, each a committed patch

MA the outcome has no record: O1. MB the summary drops it: O1. MC a session that ran away has `converged: true`: S1. MD the row of a study has no message: T1. ME `chain_finish` drops it: C1. MF `list_runs` drops it: M1. MG the stresses have no limit: R1. MH the Studio draws a converged mark: W1.

## Decision rule

**done** for this part when every row with a limit is met and every mutation caught. The item stays **partial** while the exit code waits for the maintainer; what remains is then stated. A miss becomes an ignored `*_known_miss`. If R2 finds a value above 1, D3 is taken out again.

## Not covered

A run continued or restarted from the file of a run that ran away takes the large values for its start and says nothing; only a chain is covered. A person who opens only `solution.vtu` or `monitors.csv` is not told. `linear_upwind` for the turbulence keeps having no limiter.

## Amendment 1 (2026-12-25): the brief as a file; before any code

The brief is now in the repository: [the brief](briefs/f1340-runaway-says-so.md) (`docs/adr/briefs/f1340-runaway-says-so.md`). Nothing else changes.

## Amendment 2 (2026-12-25): the speed of D3 is the one before the step; after the first run of R1 and R2

The second half of row R1 failed in the hosted runs 51701121652 and 51702456813: with `Rxy` set to -1e12 in a flow at rest nothing was said. The printed state after the step: `Rxx` 3.5e19 and a speed of 6.1e13. The stresses drive the momentum equation directly, so a stress that runs away raises `U` in the same step, and with it its own limit, `2000 U^2 = 7.5e30`. D3 as registered was blind to the very case it is for. The check is not changed; the code is.

**D3 now**: `U` in the reference of a stress is the largest speed seen **before** the step just taken; at the first step, where there is none, that of the step. The limit can only become lower by this. The other quantities keep the reference of ADR 1415: they act on the flow through the viscosity.

**R2 is run again** with a stricter reference, the speed at the first update of each model and never raised, which no form of D3 can be below. Limit and estimate stay: 1, and below 1e-3. One planted fault more: **MI**, the stresses take the speed of the step itself: R1.

## Addendum 1 (2026-12-25): results

Pull request 446. Hosted runs, by number: Ubuntu 51701121652, 51702456813, 51704701516 (numbers printed); Windows 51703931195; R2 51701885734 and, after amendment 2, 51703930673.

| Id | Limit | Measured | Verdict |
| --- | --- | --- | --- |
| O1 | the record in outcome, event, summary; 0 and 5 | the same record in all three: omega 2.553e10 at step 23 (limit 1.819e6), 1.542e12 at iteration 3 (limit 1.311e6); `finished` 0, `not_converged` 5 | met |
| O2 | nothing said; 0 and 5 | nothing; 0 and 5 | met |
| S1 | the record at each of three ways to run; controls without | as stated; `converged` false, false, true, false | met |
| T1 | the message at the point that ran away only; `ok` and 0 | as stated | met |
| C1 | the first `stage_finish` and `chain_finish` with `stage`; code 0 | as stated; none in the control | met |
| P1 | a warning names the point; codes as today | `warning: point 0: omega has run away ...` once in each; 0 and 0 | met |
| M1 | the record for the first run only | as stated in all four tools | met |
| Y1 | the record; `None` without | as stated | met |
| R1 | found above the limit, not below; named at the next step | 48 cases as stated. In the run: missed at first (amendment 2), then `Rxx` 3.499e19 at step 4 against 2.0e3 | met after amendment 2 |
| R2 | no value above 1 | 6.0e-4 the largest of nine tests, all finite; the same with the stricter reference | met |
| L | recorded | 60 steps, 24 of 3480 cells at the floor, largest omega 167.1; nothing said | recorded |
| W1, B, mutations | 0 failed; each caught | run by the checks of pull request 446 (deviation 7) | open when this was written; the result stands in the pull request |
| Q | clean | rustfmt, clippy and `process_report.py --check` clean; all 712 tracked patches apply | met |

**What each reader says now of a transient run that ran away** (before: the table of clause (a)). Unchanged by D2: exit code 0, `finished`, `ok`. New: the record in `RunOutcome`, `run.headless`, `summarize_stream`, `read_status_stream`, `run.status`, `run.wait`, the `finished` event, `session.list`, `run_status`, `wait_run`, `list_runs`, `compare_runs`, `stage_finish`, `chain_finish`, `RunResult`; the sentence in the tables of studies, maps and design studies; "ran away" in the Studio. `converged` of a session is `false`.

**Deviations.** (1) Amendment 2. (2) R1's run plants `Rxy`; the model makes `Rxx` of it within the step, and the watch names the first stress outside, so the test accepts any of the six. (3) The first draft of two tests gave the words of a study under `values` in place of `strings` and failed before any run. (4) The first form of the code moved the context of four committed mutation patches (F-1340, F-1357, two of F-1369); the code was arranged anew, no patch was edited. (5) In the measuring copy, on Ubuntu, `f286_default_bits` fails in three rows without the stress model; on Windows, where its values were recorded, it passes on this branch (51703931195). (6) The warning a chain prints on the command line and the message of a candidate of a design study run by the tools have no test of their own. (7) The first run of the pull request's checks (51705481305) failed in one existing test, `apps/studio-web/tests/e2e/diverged-f1367.spec.ts` P2, on both systems: the Runs view called a diverged run "Failed, diverged", where main says "Failed" with the reason beside it. This was a slip of this branch: the new word was meant for a finished run that ran away. The code is corrected, the test is not touched; compared with main, the project's home, the run list and bands of the workspace, the settings page and the lists of sessions and runs say of a diverged run what they said.

**R2 is no proof for flows with strong shear**: the nine tests are small, and in eight the largest value is the start itself.

Size (actual): partial; 0; 2 amendments; 1; not measured

Decision by the rule: this part is done, the item stays **partial** for the exit code.

## Open questions for the maintainer

**1. Should a run that ran away end with exit code 6 by default?** Today it ends with 0, or with 5 when it is steady and at its cap.

- **(a) Yes: make `turbulence.stop_on_runaway = true` the default (recommended).** The run stops at that step with state `diverged`, code 6, `ok: false`. For scripts: one that stops on a code other than 0 stops here, where today it goes on with wrong numbers; one that accepts 5 must decide about 6. A project run is `failed` in place of `finished`; a study point is `failed` and the study ends with 6; a map ends with 5; a design study rejects the candidate; a chain stops at that stage. Runs in range do not change. Existing tests to change: `r1`, `r5` and `r6` of `crates/rcfd-api/tests/turbulence_range_f1340.rs`, which pin `finished` with 0, a finished session and `not_converged` with 5, and the rows of ADR 1534 that pin the same; `docs/run-control.md`. Whoever wants the old behaviour sets the key to `false`.
- (b) Only the code at the end changes to 6, and the run goes on to its end. The same tests change, and the time after the runaway is spent for numbers that are no solution.
- (c) As it is: the record says it, and a script must look for `turbulence_runaway` or set the key.

Why (a): the limit is 1000 times what the case explains, and the largest value in the tests with a turbulence model was 0.0019 of it (ADR 1415), so a false stop is unlikely, and code 0 for numbers that are not a solution is the more costly error.

## For the lead: roadmap entries

> Proposed status of F-1340: partial.

> ADR 1534, 2026-12-25, partial: a run whose turbulence quantities ran away says so wherever its end is read. The record turbulence_runaway is in the run outcome, the summary of a stream, sessions (converged is false then), the lists of sessions and runs, run_status, wait_run, compare_runs, the closing events of a chain and Python's RunResult; the tables of a study, a map and a design study have its sentence, and the Studio says ran away. A run in range has no such member. The Reynolds stresses have a limit, 1000 times 2 max(k of the start, U^2) with U before the step; the largest value in the nine committed tests that sweep the model is 6.0e-4 of it. State and exit code stay; the question whether a runaway should end with code 6 by default is with the maintainer.

> Gap: A run that ran away still ends with exit code 0 (state finished; 5 for a steady run at its cap) and ok = true unless turbulence.stop_on_runaway is set; its record says it, the code does not, and studies and design searches still use its numbers. Low values have no limit. A run restarted by hand from the file of a run that ran away says nothing. linear_upwind for the turbulence has no limiter of its own; its accuracy against tvd_van_leer on the finest mesh of row A is not known.

> No follow-ups.

## Amendment 3 (2026-12-26): the answer to open question 1, before any code of it

The maintainer said yes on 2026-12-26: (a), `turbulence.stop_on_runaway = true` is the default. Branch `f1340-stop-by-default` from main ec01c02fa. D2 above no longer holds; the rest does.

Size (agent): done; 0; 0; 1; 300000

**D5, the default.** The key is `true` when it is not written, for every model with transport equations. The run ends at the first iteration or step outside the range, with state `diverged`, exit code 6, `ok: false` and the sentence as its reason; its results up to there are written as those of any diverged run. A project run is `failed`, a study point `failed` with 6, a map point `diverged`, a candidate of a design study rejected, and a chain stops at that stage. **To switch it off: `stop_on_runaway = false` under `[turbulence]`, or `--set turbulence.stop_on_runaway=false`**; the run then goes on and says so, as before this amendment.

**D6, hash and text.** The key stays out of the hash and of the written text at its default, which is now `true`. So a case without the key keeps its hash and its text. A case that says `false` now has it in both; one that says `true` no longer has. No case in the repository says either, outside the tests.

**D7, the tests that change by the answer.** `r1`, `r5` and `r6` of `turbulence_range_f1340.rs` pin the new end. The tests of this record are about a run that goes on, so their two case texts get the line `stop_on_runaway = false`, and nothing else in them changes.

**D8, what the answer did not name.** `turbulence_runaway_stop_f1349.rs` (ADR 1425) pins the old default in `s1` (a run without the key goes on) and `h` (the text and the hash of `false` are those of the default), and its patch `turbulence_runaway_stop_f1349_hash.mutation.patch` has the old line in its context. The question of addendum 1 left them out. They are not edited here; the lines go to the maintainer.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| E1 | the annulus and the channel without the key: outcome and `finish` event; a session (`r1`, `r5`, `r6`) | `diverged`, 6, at step 23 and iteration 3; no `warning` event; session `failed` with the sentence | the answer; D5 | as stated | exact | code verification |
| E2 | the same with `false`: the end, the one `warning` event, the reason; every test of this record | `finished` 0 after 30 steps and `not_converged` 5 after 5 iterations, as before | D5 | as stated | exact | code verification |
| E3 | without the key: a study, a map, a design point and a chain; the program `rcfd run`, with and without `--set turbulence.stop_on_runaway=false` | the first point `failed` with 6, the second `ok`; the study ends with 6, the map with 5; the design point `diverged`; the chain ends with 6 after one stage; the program 6 and 0 | addendum 1, (a) | as stated | exact | code verification |
| E4 | hash and text of a case without the key, with `true` and with `false` | without: the text has no such key and the hash is that of `true`; `false` differs and survives writing and reading | D6 | as stated | exact | code verification |
| E5 | every case file under `cases/` and in the example projects that solves for a turbulence quantity, run as it is, in a hosted job | none ends by a runaway; a run cut by the job's time says so | the answer: no shipped case may end differently | none | exact | solution verification |
| E6 | what the check of the pull request selects | 0 failed, but for `s1` and `h` of D8 and the patch named there | rule 3 | as stated | exact | unchanged default output |

Planted faults, each a patch: **MJ** the default is `false` again: E3. **MK** the written text leaves `false` out: E4.

If E5 finds a case that ends differently, the work stops and the list goes to the lead. The item is **done** when E1 to E6 are met and D8 is answered.

## Addendum 2 (2026-12-27): results of amendment 3

Pull request 1443. On 2026-12-26 the maintainer said yes to the last list of existing tests as well (D8 and what the runs below found). All runs are on Ubuntu 24.04. Runs 51977104077 and 51977077456 were made on the code before main was merged and before the last correction below.

| Id | Limit | Measured | Verdict |
| --- | --- | --- | --- |
| E1 | `diverged`, 6, at step 23 and iteration 3; session `failed` | `r1`, `r5` and `r6` pass (51977104077) | met |
| E2 | the end and the one warning as before with `false` | the 8 tests of this record pass (51977104077) | met |
| E3 | study, map, design point, chain, program | the three library tests pass. The program gave the codes 6, 0, 6 and 5, but `rcfd map` did not print the sentence: **missed at first**, corrected (deviation 2) | the corrected test runs in the checks of the pull request: open when this was written |
| E4 | hash and text | as stated | met |
| E5 | no shipped case ends by a runaway | none of the 13 that solve for turbulence; 11 converge, the two copies of `fan01-passage-upwind` stop at their cap of 1500 with 5, as in their stored runs | met |
| E6 | 0 failed but for D8 | 361 binaries of the api, cli, mcp and workspace crates (51977077456): 2203 passed, 23 failed, 568 ignored; see below | the edited tests run in the checks of the pull request: open when this was written |
| MJ, MK | caught | in the checks of the pull request | open when this was written |

**The 23 failures of E6.** Five come from the default: `s1`, `h`, `r4`, `f884_ft_s` and `d1_the_annulus_itself_leaves_its_pitch`. One is the missing sentence of `rcfd map`. Two (`f884_ft_g`, `f884_ft_t`) have the Linux values that [ADR 1142](1142-f1191-registration-why-three-flow-results-differ-on-linux.md) records for main. **The other 15 failed with the same output, digit for digit, on main ec01c02fa without the default** (control run 51995670987), so none of them comes from it.

**The existing tests edited, beyond D7, as the maintainer allowed: seven places in six files.** No limit and no expected value of a flow changes; the runs that are to go on past a runaway now say `stop_on_runaway = false`.

| Place | Edit |
| --- | --- |
| `turbulence_runaway_stop_f1349.rs`, `s1` | the comparison run says `false` |
| the same, `h` | `true` and `false` exchanged |
| `turbulence_runaway_stop_f1349_hash.mutation.patch` | its context |
| `turbulence_range_f1340.rs`, `r4` | `false` |
| `naca0012_17_degrees_steady_f884.rs`, `fast_case` | `false` |
| `periodic_scheme_scalars_f1433.rs`, the text with SST | `false`; it serves `d1` and the ignored `r2` |
| `gradient_schemes_sector_f1322.rs`, the ignored `g2_linear_upwind_for_k_and_omega_known_miss` | `false`, in the text of this test only |

**The slow tests, which no check runs.** A search of the sources found 220 ignored tests that name a turbulence model and seem to run something; reading added a few that take their model from a file. 45 slow tests, 41 of them known misses, were run with the new default (52001122003). **43 were not ended by it.** The two that were are the last two rows of the table.

**Not checked:**

- **171 slow turbulent tests** of those 220, none of them a known miss. 75 of them state no time, the others about 14 hours together. One of them may end earlier now and then fail or record something else.
- Eight known misses that take an hour or more, or need a mesh that is not in the repository. Their records name no runaway and no divergence, by reading; those of the FAN-01 runs are older than the watch and could not have named one.
- The record of the diverged B0 of [ADR 0768](0768-f882-registration-fan01-rotor-loss-budget-and-a-finer-mesh.md) (`f882_b0_loss_state_record` and `f882_acceptance`), which the velocity guard stopped at iteration 106. If a turbulence quantity left its range before that, the run ends earlier now, with another message. Both tests fail in either case.

**Recorded runs that would end differently**: the four of KS-a15 and KS-a17 in [ADR 1558](1558-f1434-registration-sa-newton-as-the-default-linearisation.md), where nuTilda ran away at steps 921 to 951 and the run then met its residual targets with code 0. That record already calls them spoiled. Its files stay as they are.

**Deviations.** (1) MK was registered as "the written text leaves `false` out"; it is built as "the text has the key at its default". (2) `rcfd map` named only a point that had finished; it now names each point whose turbulence ran away. (3) The question of addendum 1 named three existing tests; seven more places were needed and went to the maintainer as a second list.

Size (actual): done; 0; 1 amendment; 1; not measured

Decision by the rule: **done**, if the checks of the pull request pass E3, E6, MJ and MK. The answer closes open question 1; there is no other.

## For the lead: roadmap entries (addendum 2)

> Proposed status of F-1340: done.

> ADR 1534, 2026-12-27, done: a run whose turbulence quantities ran away now ends there by default (turbulence.stop_on_runaway = true), with state diverged, exit code 6 and a sentence that names the quantity, the step and the cell; stop_on_runaway = false lets it go on and only say so. The record turbulence_runaway is in the outcome, the stream, sessions, run lists, run_status, wait_run, compare_runs, chains and Python's RunResult; studies, maps and design studies have the sentence. None of the 13 shipped cases that solve for turbulence runs away; 43 of 45 slow tests run with the new default were unaffected, 171 slow turbulent tests were not checked. Low values have no limit, and a run restarted by hand from the file of a run that ran away says nothing.

> No follow-ups.

## Amendment 4 (2026-12-27): the coarse pre-solve writes the key only where it can act; before any run of it

The first checks of pull request 1443 (run 52026251053, Windows, shard 1) failed in one test, `a2_the_three_counts_are_divided` of `crates/rcfd-mcp/tests/coarse_pipe_sweep_f1285.rs`. It compares a case with its coarse one key by key. Its own output names the cause for all three pipes: `other keys changed ["turbulence.stop_on_runaway"]`.

**Cause.** By [ADR 1425](1425-f1349-registration-a-runaway-of-the-turbulence-quantities-can-end-the-run.md) D6 the pre-solve of `initial.method = "coarse"` ignores the stop: `pre_solve` in `crates/rcfd-api/src/init.rs` wrote `false` wherever the key was true. With the default `true` that was every case, laminar ones too. The three pipes are laminar.

**D9.** The pre-solve writes `false` only for a model with transport equations. Without a model, or with an algebraic one (`smagorinsky`, `wale`, `mixing_length`), the watch has no quantity to look at, so the key ends nothing and stays at its default. D6 of ADR 1425 holds as before for every model that can run away. No result changes: the start of a laminar or algebraic case is the same with both values. The test is not edited.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| E7 | the coarse case of a duct with `k_epsilon`, `k_omega_sst`, `k_omega_wilcox` and `spalart_allmaras`, with the key unwritten, `true` and `false`; and without a model and with `mixing_length` | the key is `false` and the content hash the same in all three; without transport equations the key is `true` and not in the text | D9; ADR 1425 D6 | as stated | exact | code verification |
| E8 | `coarse_pipe_sweep_f1285`, unedited; `s7_the_coarse_pre_solve_ignores_the_key` of ADR 1425 | 0 failed | rule 3 | as stated | exact | unchanged default output |

Planted fault **MP**: the pre-solve obeys the stop where it can act: E7.

`s7` already holds D6 of ADR 1425 for one channel with SST; it had no planted fault of its own.

**The same effect elsewhere, by search:** `init.rs` is the only place of the program that sets this key. Hash and written text leave it out at its default (D6 above), so the texts of `migrate_case`, stored cases and golden texts have no new line.

## Addendum 3 (2026-12-27): the open rows of addendum 2, and amendment 4

Hosted runs: 52026251053, the checks of pull request 1443 before amendment 4 (Windows, two parts), and 52058337042, six test files on the code of amendment 4 (Ubuntu 24.04).

| Id | Limit | Measured | Verdict |
| --- | --- | --- | --- |
| E3 | the program: 6, 0, 6 and 5, and the sentence in each that ran away | as stated, `rcfd map` too | met |
| E6 | 0 failed | one failure, `a2_the_three_counts_are_divided`, the subject of amendment 4; every edited test that is not ignored passes | met after amendment 4 |
| MJ, MK | caught | both, and the patch of `turbulence_runaway_stop_f1349_hash` with its new context | met |
| E7 | the pre-solve with and without transport equations | as stated | met |
| E8 | `coarse_pipe_sweep_f1285` and `s7`, unedited | 0 failed; so do `init_methods`, `w39c_coarse_step` and `refine_built_mesh_f1099` | met |
| MP | caught | in the checks of the pull request | open when this was written; the result stands in the pull request |

The two edited tests that are ignored (`r2` of F-1433 and `g2` of F-1322) were compiled and not run again.

**Deviation.** (4) The first form of the default changed the coarse case of laminar runs in one key, without effect on a result; amendment 4 takes that back.

Decision by the rule: **done**, if the checks catch MP. The roadmap entries of addendum 2 stay.

## Addendum 4 (2026-12-27): seven tests of F-1452, and results stored before the change

**The checks of pull request 1443** (run 52064516511) failed in seven tests of `sliding_restart_f1452`, all with `k_omega_sst`: in `rcfd-api` `n1_every_old_level_counts`, `r1_r2_annulus_sst`, `r1_r2_sector_sst`, `r3_resting_walls`, `r3_the_options` and `r3_a_named_pair`, in `rcfd-cli` `r4_the_command_line_goes_on_with_a_sliding_run`. They came to main with F-1452 after the list of E6 was made. Nothing else failed in the 4197 tests of both parts.

**Cause.** In these small sliding cases omega does run away (steps 3 to 11 with `bdf2`, 1.5e7 to 1.4e9), so the runs now end where the watch finds it. The tests ask whether a continued run has the bits of the uninterrupted one, over 55 steps; that needs a run that goes on. Why omega runs away there is the subject of F-1486.

**The edit.** `stop_on_runaway = false` in the one constant `SST` of `crates/rcfd-api/tests/f1452/mod.rs`, which both test files use. Approved by the maintainer on 2026-12-27, 10:28 UTC (point 35), with `f1340-item123.patch` (point 28). No limit and no stored value changes.

**Measured before the approval**, on a throwaway branch with this line: run 52080623009, ten test files on Windows, 0 failed, both files of F-1452 among them. The planted fault **MP** of amendment 4 is caught in the checks of the pull request: `e7_a_coarse_pre_solve_ignores_the_stop_where_it_can_act` fails with it.

### Results stored before the change

`NUMERIC_DEFAULTS` ([ADR 1386](1386-f738-registration-corrected-component-diagonal-as-the-default.md) D4) tells results made under other defaults apart, because the case text and the version string can be equal. This record had not looked at it. The change belongs to it: a run whose turbulence ran away ended before as `finished`, with numbers, and ends now as `diverged`. The text of a case leaves the key out at its default, so nothing but the counter tells the two apart, and a design study could take the old numbers for its own. A run that stayed in its range has the same bits under both.

Pull request 1450 (F-1428) raises the counter from 1 to 2 for two other defaults. **That one raise covers this change as well, if 1450 reaches main first and no version is published between the two.** No run made before either change carries a 2, so none of them is adopted or used on. This pull request therefore names its default beside the constant and does not raise it.

- **If this one landed first**, the counter would stay at 1 while a default changed, and old runs would pass for new ones. So it lands after 1450.
- **What the one raise leaves open:** a run made by a build that has 1450 and not this change carries a 2 too. If its turbulence ran away, a later study can adopt it as finished; its record still says so in `turbulence_runaway`. This concerns only those who build main between the two merges.
- **A raise to 3** would close that. It would change the checksums of `design_journal_f274.tsv` again and mark the stored runs of `quick-start`, made under 2, as older. Those values are approved for 2 only, so 3 would be a new question to the maintainer. I do not recommend it.

Decision by the rule: **done**, as before. The roadmap entries of addendum 2 stay.
