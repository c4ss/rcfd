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
