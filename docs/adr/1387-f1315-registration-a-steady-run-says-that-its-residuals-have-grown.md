# ADR 1387: F-1315 registration: a steady run says that its residuals have grown

Status: **REGISTERED 2026-12-23, written before any code of F-1315 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief `docs/adr/briefs/f1315-steady-growth-message.md` ([the brief](briefs/f1315-steady-growth-message.md)) under `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 7. Branch `f1315-steady-growth-message` off a018fda6e. Scratch folder `E:/projects/cfd/w49i-work/f1315-steady-growth-message-scratch`.

Size (agent): done; 0; 1; 1; 300000

## The fault

ADR 1377 (branch `f1310-default-passage-runaway`, fad788d73, not on main yet): the default passage of `axial_fan_sector` leaves its solution after iteration 70, runs to its cap of 6000, ends with exit code 5 and reports a torque of +0.186 N m; the converged value is -0.0466. The only words are "stopped after 6000 iterations without meeting the tolerances", the same as for a run that was nearly done. The guard of ADR 0077 does not trip: it needs a continuity 1e6 times larger.

The brief calls this passage "120 mm". It is the sector passage with every key of `mesh.fan` at its default (138192 cells); the 120 mm fan was not run in ADR 1377.

## What was read

`runctl.rs` (`drive`, `summarize_stream`), the steady guard in `rcfd-fv/src/simple.rs` and its use in `sim.rs`, `service.rs` (`run_loop`, `headless`, `status`), `rcfd-runner/src/runner.rs` (`finalize`), the end of `rcfd run` in the CLI, `docs/run-control.md`, ADRs 0077 and 0084 in the parts on the guard and on the angles. F-1281 changes one line of `runctl.rs`, in `check_only`; this item does not touch that function.

**From this reading:** the reason of the `finish` event is copied into the status and the metrics of the runner (`metrics.json`, `run_status`), into the answer of `run_headless` and into `read_status_stream`. Words put there reach every one of them without a change in those crates.

## The measure

Per steady iteration, on the normalised residual of the velocity and on that of the pressure, each by itself. `W` = 50 iterations, `F` = 10.

- *Held level* at iteration `n`: the largest value over the last `W` iterations. *Lowest held level* `L`: the smallest held level so far.
- **Grown**: every value of the last `W` iterations is above `F * L`.
- **Recovered**: later, every value of the last `W` iterations is at or below the `L` of the moment it was called grown. The run is then no longer grown, and may be called grown again.
- Until `W` iterations are done nothing is said. A residual of exactly zero (prescribed flow) never counts.

Reported: the residual that was called grown first; its lowest single value before that and the iteration of it; its largest value since then, with the iteration; the factor between the two; the iteration at which it was called grown.

**Why these numbers.** `F` = 10 is the class "grows" of ADR 1377. `W` = 50 is the window of the steady guard (`STEADY_GROWTH_WINDOW`, ADR 0077). A single dip or spike, and a cycle of any shape shorter than `W`, changes neither side: a cycle keeps its largest value within every window, so all values above ten times it cannot happen.
Both sides use the same window, so a residual that falls, stands still or swings gives a ratio of at most 1.

**What was known when this was fixed.** The measure was tried on the residual histories recorded for ADR 1377, by a script, before this text was written. Three pairs were tried: (20, 10), (50, 5), (50, 10). The largest ratio of lowest-of-50 to `L`, over the run and both residuals:

| Runs of ADR 1377 | Largest ratio | Called grown at |
|---|---|---|
| G (= V) 45; T 27; K3 27; K4 36; K8 32; K9 32; K10 37; R0 16; G1 62 | 16 to 62 | 182 to 229; G at 199, its pressure residual was lowest at 41 |
| the capped passage, 3000 iterations | 29 | 1465 |
| W, from the solution | 1185 | 426 after the start |
| C1, which stands still in its mode | 6.6 | not |
| K1, K2, K2a, K5, capped with `face_flux`, `n_mid` 1 with `face_flux`, the shipped sector and its capped twin | 0.13 to 0.78 | not |
| U1, U2: the FAN-01 example | 1.00 | not |
| K6, K7 | 1.0 | not: the guard stops them at 144 and 118 |

So rows A1 and A2 repeat known numbers with the code of the product. (50, 5) would call C1 grown, at 6.6; ten is kept, because nothing outside these records says that 5 is safe. The shipped cases (A3) were **not** looked at.

## What the user gets

1. **During the run**, once: a `warning` event, `kind = "residual_growth"`, with the numbers as fields. `rcfd run` prints it as it prints every warning.
2. **At the end**, if the run is still grown and has not converged, and did not end as `diverged` or `failed`: the same sentence is added to the reason of the outcome, and the `finish` event gets the object `residual_growth`. `rcfd run` prints it as its last warning. The report page gets one more line in its summary. The state and the exit code stay.
3. **In a session** (`run.start`, `run_status` of a session): `simulation.residual_growth` in the status, and a line in the log.

A run that is not grown has none of these keys, lines or events. No golden pins a grown run, as far as reading shows; row X checks it. If one does, the work stops there and the text goes to the lead.

The sentence, with its numbers for G: "the pressure residual has grown: lowest 1.32e-2 at iteration 41, largest since 5.6e-1 at iteration 200, 42 times; the run has left its solution or never reached one, so its reported numbers (forces, pressure drop, fields) are not a solution". In the event during the run it ends "the numbers so far are not a solution".

**Advice**, added only if the algorithm is `simplec`, `solver.velocity_correction` is `gradient`, and the mesh has an internal face of at least 55 degrees: "the mesh has faces of up to 73.4 degrees, where simplec can leave its solution: try solver.velocity_correction = \"face_flux\" (ADR 0084, ADR 1377)". 55 is the smallest angle at which ADR 0084 records a divergence. Otherwise no advice: ADR 1377 showed that the usual one, a lower `alpha_u`, made the growth faster.

**Stopping early** is opt-in: a third value of the existing key, `solver.steady_divergence_guard = "residual_growth"`: everything `on` does, and the run ends at the iteration at which it is called grown, as `diverged`, exit code 6, with `divergence.kind = "residual_growth"`. A new value and not a new key, since it is the same question to the user: when shall a steady run be ended for him. With `on` and with `off` no run ends earlier or later than before. Taken on the maintainer's standing instruction of 2026-11-11 (take the recommendation).

**Bits.** The measure reads two numbers per iteration and writes none that the solver reads.

## Checks

| id / check | limit | source | estimate | margin | kind |
|---|---|---|---|---|---|
| A1 the recorded histories of G, V, G1, T, K3, K4, K8, K9, K10, R0, the capped passage and W, through the product's code | each called grown; G at most 300 iterations after the lowest value | acceptance | 158 | 1.9 | code verification |
| A2 those of K1, K1 continued, K2, K2a, K5, the two with `face_flux` beside another change, the shipped sector and its capped twin, U1, U2 | none called grown | acceptance | none | 10 | code verification |
| A3 every steady case in `cases/` and `example-projects/`, run to its own end by `rcfd run`, base and branch, same runner | no message; exit code, `monitors.json`, `monitors.csv`, `solution.vtu`, `report.html` and the status stream without its wall times equal byte for byte | acceptance; rule 3 | none; equal | none | code verification |
| A4 G by `rcfd run`, cap 600 | exit 5; the event at most 300 iterations after the lowest value; reason, `finish` object, last warning and report page name residual, iteration, factor, "not a solution" and `face_flux`; monitors equal to those of the base | acceptance | event at 199 | 1.9 | code verification |
| A5 G with the opt-in value | exit 6, state `diverged`, ended at the iteration of the event of A4 | this design | 199 | exact | code verification |
| A6 a small growing case: answers of `run_headless`, `read_status_stream`, `run_status` of a session, and of the project tools through the runner's metrics | each holds the sentence | acceptance | as said | none | code verification |
| A7 the advice | present with `simplec`, `gradient`, 55 degrees or more; absent when any one of the three is changed | acceptance | as said | exact | code verification |
| N1 made-up histories: falling; standing; a cycle of 1 to 40; a spike of 49 iterations; zeros | not grown | negative controls | not | exact | code verification |
| N2 a rise that is held for 50 iterations; then a fall below `L` | grown at the 50th; then recovered | negative control of N1 | as said | exact | code verification |
| X `baseline_hashes`, `case_hashes_w48u`, `w35b_steady_guard`, `run_control`, `w19c_run_control`, the unit tests of `rcfd-api`, the MCP goldens | 0 failed | rules 3 and 7 | 0 | exact | unchanged default output |

A1 and A2 read the recorded files from the runs of ADR 1377; they are ignored tests, since the files are not in the repository. A3 to A5 are hosted, `ubuntu-24.04`, by a temporary workflow on a gate branch, deleted afterwards. X is hosted on `windows-latest`.
The small case of A6 is found by trying, with the measure as fixed here; what was tried is said in the addendum.

**Mutations:** MU1 the lowest of the window is replaced by its latest value (N1, the spike; committed). MU2 the sentence is left out of the reason (A6).

**Additive golden edits expected** (rule 3), given as a diff to the lead: the new value in the schema golden, if there is one, and in `apps/studio-web/capabilities/inventory.json`.

## Decision rule

**Done** if every row meets its limit. **Partial** otherwise, with the miss named. If a shipped case gets the message in A3, the thresholds are not moved after the run: the case is reported.

## Not covered

- A run that stands still in a wrong state without a tenfold growth: C1 of ADR 1377 (6.6), or a cycle from the start. "Not converged" stays the only word there.
- The first 50 iterations, and growth that starts from a level never held for 50; the guard of ADR 0077 covers the violent ones.
- The residuals of energy, turbulence and scalars; the monitors; transient runs; the inner steps of the adaptive loop of `[mesh.adapt]`.
- A continued run looks only at its own iterations.
- Whether `face_flux` should be the default: F-1316.

## Addendum 1 (2026-12-23): the results

**A steady run that has left its solution now says so, in `rcfd run`, in its result record and in the MCP answers, and every shipped steady case keeps its bytes.** The passage of ADR 1377 is told at iteration 199, 158 after its lowest residual; before, it ran on to iteration 6000 in silence.

What it says, at the end of that run:

> warning: the pressure residual has grown: lowest 1.28e-2 at iteration 41, largest since 6.42e-1 at iteration 591, 50 times; the run has left its solution or never reached one, so its reported numbers (forces, pressure drop, fields) are not a solution; the mesh has faces of up to 73.4 degrees, where simplec can leave its solution: try solver.velocity_correction = "face_flux" (ADR 0084, ADR 1377)

Code as in commit 478daa86b. Flow runs: `ubuntu-24.04`, x86_64, four threads, run 51257655646. Tests: `windows-latest`, run 51257655834, and 51262007650 for one test (below).

| Row | Limit | Measured | Met |
|---|---|---|---|
| A1 the 12 recorded histories that grow | all called grown; G within 300 of its lowest value | 12 of 12; G at 199, lowest at 41: 158 | yes |
| A2 the recorded ones that settle or cycle | none called grown | 0 of 11; also not C1 | yes |
| A3 the shipped steady cases, base and branch | no message; equal bytes | 22 cases, 0 messages, all files equal | yes |
| A4 G by `rcfd run`, cap 600 | as registered | exit 5; event at 199, 158 after the lowest value; all words in the reason, the `finish` object, the last warning and the report page; `monitors.json`, `monitors.csv` and `solution.vtu` equal to the base | yes |
| A5 G with `steady_divergence_guard = "residual_growth"` | exit 6, `diverged`, ended at the iteration of A4 | exit 6, `diverged`, ended at 199 | yes |
| A6 the small case: `run_headless`, `read_status_stream`, session status and log; `read_metrics`, `run_status` | the sentence in each | in each | yes |
| A7 the advice | only with all three conditions | present at 73.4 and 55.0 degrees; absent at 54.9, with `simple`, `coupled` and `face_flux` | yes |
| N1, N2 | as registered | as registered | yes |
| X | 0 failed | 375 passed, 0 failed, 13 ignored in 33 test binaries, this item's own tests in `rcfd-api` and `rcfd-cli` included | yes |

**A3 in detail.** `packed_bed` (1700 iterations) and the FAN-01 example (1500) end with exit code 5 as before and get no message; the other cases converge or end by themselves. The 22 are every case that is not `piso` or `pimple`; `sod` and `wedge` among them are transient, so 20 are steady. `cases/cavity/adapt_re100` is one of these, but the watch does not see the inner steps of its adaptive loop: for it the row shows only that nothing changed.

**A4 in detail.** Against the base the status stream has one more event (the warning), and in the `finish` event a longer `reason` and the new object; the report page has one more row. Nothing else in them differs but the wall times and the sequence numbers after the new event.

**The small case.** Looked for with the measure as registered: small fan passages (refused by the mesh checks), the lid-driven cavity with both relaxation factors at 1 or near it, and a ramp of 40 to 60 degrees with viscosities from 0.01 to 1. The cavity and the steep ramp are high from the first iteration and are **not** called grown, as "Not covered" says. Three of the tried cases ended with exit code 6 by the guard that exists; the others converge or reach the cap. None of them falls first and grows afterwards.
What is used: the ramp of 60 degrees, viscosity 0.5, 800 cells, taken to 1e-7 with `face_flux` and continued with `gradient`. It falls to 1.3e-10 and then leaves the solution, as W did in ADR 1377.

**Changed from the registered design**

- Factors of 10000 and more are written as 8.3e5 and not in full.
- The first hosted run (51253917552) was made with the code before this change of the text and before the advice became a function of its own. Its rows A3 and A5 gave the same results; the numbers above are those of the final code.
- The first run of the MCP test failed: the test read the exit code at the wrong place of the `wait_run` answer. The test was corrected (478daa86b, no product code) and passed in run 51262007650.
- With the opt-in stop the reason says everything, so no separate warning event is sent.

**Mutations.** MU1 (committed): caught by n1 and n2. MU2: caught by a5 and a6.

**With F-1281** (2ebcb16e6): `git merge-tree` of the two branches gives one conflict, in the module list of `crates/rcfd-api/src/lib.rs`: keep both lines, `requests` before `residual_growth`. The merged tree was not compiled. `runctl.rs` is changed at the end of `drive` only: the warning during the run uses the list of run-time warnings that `drive` reads already.

**Additive golden edits.** `apps/studio-web/capabilities/inventory.json`, one line: the `enum` of `case:solver.steady_divergence_guard` is `["on","off","residual_growth"]`, it was `["on","off"]`. `docs/studio-coverage.md` does not change. The vitest check of the inventory was not run. No golden pins the record of a run that has grown.

**Not covered, beside the registered list.** The advice of the steady guard (ADR 0077) to lower the relaxation factors, which ADR 1377 found to make this growth faster, is not changed. A run that this guard ends keeps the guard's own reason, without the new sentence. A run ended by `max_steps` or by a stop request after it has grown gets the sentence by the same code; that was not measured.

Size (actual): done; 0; 1; 0; 300000

**Decision by the rule: done.**

### For the lead: roadmap entries

Proposed status: done.

> ADR 1387, 2026-12-23, done: a steady run whose velocity or pressure residual has been above ten times its lowest held level for 50 iterations says so in words, with both iterations, the factor and that the numbers are not a solution: a warning event during the run, then the reason and residual_growth of the finish event, the last warning of rcfd run, the report page, run_headless, read_status_stream, run_status and read_metrics. It names velocity_correction = "face_flux" only for simplec with the gradient correction on faces of 55 degrees or more. The default passage of ADR 1377 is told at iteration 199, 158 after its lowest residual; 12 of 12 recorded growing runs are found, none of the 11 that settle or cycle, none of the 22 shipped cases run, whose files stay equal byte for byte. Ending the run early is opt-in: solver.steady_divergence_guard = "residual_growth" (exit code 6). Not reported: growth below ten times and residuals high from the start.
