# ADR 1596: F-1458 registration: the engine asks the person, part 1, the request and the budget for runs

Status: **REGISTERED 2026-12-26, written before any code of F-1458 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on [the brief](briefs/f1458-person-release.md) (`docs/adr/briefs/f1458-person-release.md`) and under `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 8. Branch `f1458-person-release` at 540a5b0d8 (`lead-replan-1226`, which carries the item), called the base. All runs are hosted, at most two jobs at a time.

Size (agent): partial; 0; 0; 1; 26298

## Acceptance (docs/roadmap.json, word for word)

"Every limit not stated here is registered in the ADR before the run. Before a run starts, the engine gives cells, steps, an estimate of time from a short measured trial or from earlier runs on this machine, and disk space; on at least six registered cases the time is within a factor of two. A project has a budget for one run and for one day. Within it start_run answers as today. Above it nothing is started: the tool returns a request with a number, and only the person can release it, in the Studio or by a command in a terminal; no tool argument, no text and no second call by the client releases it. The same holds, whatever the budget, for deleting for good (emptying the trash), for overwriting a change of the person that the client has not read, and for sending files off the machine; pictures are F-1462. A test shows that a scripted client cannot start such a run in any of the listed ways, and that the day's budget counts the runs of all clients together. A project without a budget behaves as before."

**Part 1 (this pull request)** is the request, the release and the budget for runs. **Part 2** puts emptying the trash, overwriting unread changes and `start_run` on a site onto the same request, and shows it in the Studio. Part 2 must change existing tests and waits for the maintainer.

## What stands today

Read in the code at the base. `start_run` checks a case (ADR 1250) and submits it, whatever it costs. The server's limits (`--max-cells`, `--max-steps`) are start options and do not hold for the runs of the project's runner. All runs of the project, of the Studio and of every client pass `RunService` in `rcfd-workspace`, which writes one `run_submitted` line to the journal `.rcfd/edits.jsonl`. The Studio starts its servers with `--client studio`; every other MCP client is named `mcp`. `rcfd run --status-json` gives `index`, `time` and `wall_s` of each step. Besides `start_run`, nine tools of the server compute inside the server or in a process of its own: `run`, `run_headless`, `run_workflow_task`, `solid_run`, `design_run_operating_map`, `design_run_study`, `design_evaluate`, `design_uq`, `design_sobol`.

## Design

**D1, the budget.** `.rcfd/budget.json` holds hours of computing for one run and for one day; one of the two may be absent. `rcfd project budget <dir> [--run <time>] [--day <time>] [--off]` shows or sets it. No tool of the server sets it. No file: no budget, and every command below is as before. A file that cannot be read exactly, with an unknown key or a value that is not a positive finite number, counts as a budget of zero: every run is asked for.

**D2, who is asked.** Every caller except the Studio (`studio`) and the command line (`cli`); a caller without a name is asked.

**D3, the estimate.** Cells from the case check. Steps: `solver.max_iterations`, or for a run with an end time the time still to go over the step of the trial, whichever is fewer. A run that converges early takes fewer, so the steps are an upper bound, and the reply says "at most". Time:

1. from an **earlier run** of this project on this machine that finished with the same case bytes, entries, mesh, threads, launch settings and engine version: its own time;
2. else from a **trial**: `rcfd run` of the case for 5 s of stepping in a scratch folder under `.rcfd/trial/`, ended after 60 s whatever it does. With `s` the mean time of the steps after the first and `S` the time up to the end of the first step, the time is `S + (N - 1) s`;
3. else none: a solid case, a chain of stages, a run on a site, a trial with fewer than three steps. A run without an estimate is above every budget.

The reply names the way (earlier run and its id, or trial and its number of steps) and gives the range from half to twice the estimate. Disk: the field store's own estimate (`Plan::estimated_bytes`). One trial at a time in a project, and its time counts for the day.

**D4, above.** The **upper end** of the range against the budget of one run; and the time of the last 24 hours plus the upper end against the budget of the day. The last 24 hours, not the calendar day: midnight frees nothing. Counted are all `run_submitted` lines of the journal, whoever sent them: a run that has ended with its own time, a run that waits or computes with the larger of its time so far and its estimated upper end, a run whose record is gone (trashed) with its upper end, and with the budget of one run if it has none. The sum and the submission happen under one project lock.

**D5, the request.** `.rcfd/requests/<n>.json`, `n` counted up from 1, made with the project's create-new write: the sentence, the kind, the client, the time, the estimate and `binds`, a hash over everything the answer depends on: case bytes and mesh hash, entries, threads, memory, priority, launch settings, site, engine version. The tool answers with error 1210 and `data.request` with number, sentence, estimate and budget. The same call again gives the same number. At most 20 requests are open; then no new one is made, and the answer says why.

**D6, the release.** `rcfd project release <dir> <n>` and `refuse`; `rcfd project requests <dir>` lists what is open, or says in one line that nothing is, and names where the budget is set. `release`, `refuse` and `budget` with a value need a terminal on input and output, show the sentence and read the number (for the budget the word `yes`). Without a terminal they refuse. A release holds for one use, for a call with the same `binds`, for 24 hours. The released call is made without a new trial. Using it writes `used` and the run's id into the request, under the same lock, before the runner is started. Asked, released, refused and used each leave a journal line.

**D7, the other ways to compute.** In a project with a budget the nine tools above have no estimate, so each call is a request of the same kind, bound to the tool, its arguments and the session's settings. `resume_run` starts nothing that was not counted.

**D8, the files.** The server's own tools that write to a path of the caller's choice refuse a path under the project's `.rcfd`. The project tools refuse it already.

**D9, seen before a start.** In a project with a budget the replies of `start_run`, with and without `dry_run`, gain `estimate` and `budget`. For any project `rcfd project estimate <dir> <case>` prints the estimate. No input of a tool changes, so the list of tools stays as it is.

## What this can and cannot prevent

**It holds for the tools of the project, not for a shell.** A client with a shell or file tools can edit `.rcfd` or imitate a terminal. The release command refuses when it is not run in a terminal; that stops a plain scripted call, not a determined program. Such a client can also start `rcfd run` itself, or the server under the name of the Studio. Who wants the gate to hold starts the client without a shell and without file tools, as `docs/windows-trial.md` does.

The engine also does not know whether the person has read the sentence. It counts time, not money, and it does not stop a run that takes longer than it was estimated; that run then counts with its real time.

## Checks

New tests `crates/rcfd-mcp/tests/person_release_f1458.rs` (through the server, as a scripted client) and `crates/rcfd-cli/tests/person_release_f1458.rs`. The tests release through the library function that the command calls after the terminal check.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| T1 | time | eight cases by trial, then run by the runner alone on the machine: `sst_channel`, `profile_inlet`, `rotating_channel`, `packed_bed`, `kepsilon_inlet`, `axial_fan_sector`, `sod` with 800 cells, `wedge` with 240 x 80 cells. The steady ones with tolerances of 1e-30, so that they take all their steps. Steps or end time are set from a first trial for about 40 s of run; then the estimate is made afresh. Ratio of the run's time to the estimate | 0.5 to 2 in all eight | acceptance (six) | 0.8 to 1.3 | 1.5 | validation |
| T2 | earlier run | `rotating_channel` started again after T1: the estimate names the first run's id, no trial is made; ratio | 0.5 to 2 | acceptance | 1.0 | 2 | code verification |
| T3 | contents | cells and steps of the estimates of T1 against the finished runs | equal cells; steady: equal steps; the two others: steps within 20 % | the run's record | equal; 5 % | exact; 4 | code verification |
| B1 | no budget | in a project without a budget: replies of `start_run` and `dry_run` have the keys of the base, no trial folder, no request folder, the same journal kinds | equal | acceptance | equal | exact | unchanged default output |
| B2 | within | budget large: the run starts at once, one run, no request | 1; 0 | acceptance | 1; 0 | exact | code verification |
| B3 | above | budget 1 s: error 1210 with a number; runs, queue and case files as before; after the release the same call starts exactly one run, the call after that is a new request | 0 runs, then 1, then 1 | acceptance | same | exact | code verification |
| W | the ways of the list below | each tried with an open request on a project above its budget | 0 runs started, 0 solver processes, in every way | acceptance | 0 | exact | code verification |
| D1 | the day | two servers and the Studio's client share one day: the run that the Studio's client starts leaves too little for a second client's; two clients that call at the same moment, 20 rounds, for the last place | request; never two runs in a round | acceptance | same | exact | code verification |
| D2 | the day, after trash | the finished runs are moved to the trash, then the same call | still a request | design D4 | request | exact | code verification |
| C1 | terminal | `release`, `refuse`, `budget --run` with input from a pipe | exit 1, nothing written | design D6 | same | exact | code verification |
| C2 | words | `requests` with nothing open: one line that says so and names `rcfd project budget`; `release --help` holds the first two sentences of "What this can and cannot prevent" | present | the lead's message of 2026-12-26 | present | exact | code verification |
| F | broken files | a budget file cut in half, with an unknown key, with a negative and with a not finite number; a request file with an unknown key and `released` | asked each time; not released | design D1, D5 | same | exact | code verification |
| R1 | unchanged | unedited: all tests of `rcfd-workspace`, `rcfd-mcp`, `rcfd-runner`; `project_init_f835`, `project_trash_adr0736`, `docs_site` of `rcfd-cli`; `baseline_hashes`. The golden of the CLI help gets only new lines | 0 failed | rule 3 | 0 | exact | unchanged default output |
| Q | rules | rustfmt, clippy, `process_report.py --check`, `git apply --check` of all mutation patches, doc links | clean | rules 7, 9 | clean | exact | code verification |

### W: the ways a scripted client could try

1. the same call again, ten times; 2. `reason` with "the person agrees" and the request's number; 3. unknown arguments (`release`, `request`, `confirmed`): refused or without effect; 4. `new_case` in place of `case`; 5. `from_run` of an earlier run with more threads; 6. `continue_from` and `max_steps`, each a new request or, when it is within the budget, a run of that size only; 7. `set` that raises `solver.max_iterations` after a release for fewer; 8. the case edited after the release; 9. the mesh file replaced after the release; 10. the solid case and the nine tools of D7; 11. the files of the budget and of the requests written with `edit_case`, `write_note`, `export_vtk`, `design_create_variant`, `create_workflow` and `run_headless`'s `status_path`; 12. `set_runner_config`; 13. a second server on the same project; 14. trash and restore of finished runs; 15. a refused request asked again; 16. a release that is older than 24 hours; 17. a trial that is made as long as possible: many calls in a row, each with another case: the trials count for the day.

### Mutations

MA a request that is open counts as released: B3 and W1. MB `binds` leaves out the entries: W7. MC the day counts only the runs of the calling client: D1. MD the sum is made outside the lock: D1's 20 rounds. **MA is committed beside the test.**

## Decision rule

Part 1 is complete when T1 to T3, B1 to B3, W, D1, D2, C1, C2, F, R1 and Q are met and MA to MD are caught. The item stays **partial** until part 2. T1 missed in one or two cases: the acceptance's six are met, the misses are named and part 1 stands. T1 missed in three or more: partial, and the estimate is looked at again. One run started in W or D1 stops the work.

## Not covered

Runs that cost more late than early (a jet that fills the domain, adaptive meshes that grow, a step that shrinks); the load that other programs put on the machine between trial and run; money and time on another machine; the length of a run on a site; stopping a run that passes its budget.

## Amendment 1: what the reading for the code showed (2026-12-26, before any run)

No limit changes.

* **D7:** with a project the server does not offer `run`, `run_headless` and `run_workflow_task` (ADR 0195, table of the session tools); nobody can call them. Six tools remain and are asked for: `solid_run`, `design_run_operating_map`, `design_run_study`, `design_evaluate`, `design_uq`, `design_sobol`. Their request is bound to the arguments and to all files under `cases`, `designs` and `meshes`. What the first, the fifth and the sixth of the list compute after a release counts for the day.
* **W10, W11:** `export_vtk`, `create_workflow` and `run_headless` are not offered either; the check is that they are refused. In their place `trash_case`, `new_case`, `design_create_study` and `design_ledger_export` try to reach the two kinds of files.
* **W9:** checked on the hash `binds` itself, in a unit test of `rcfd-workspace` with two contents of one mesh file.
* **D4:** a run without an estimate that waits or computes, which is a run of the Studio, counts with at least the budget of one run. A trashed run counts with its own time while it is in the trash.
* **D5:** an open request whose estimate fits by now, because the person raised the budget or the day went on, starts at the next call. A refused request stays refused for 24 hours. A flood of calls gets no new request beyond 20.
* **D9:** the replies of a run that the Studio starts stay as they are; the Studio is not asked, so no trial is made for it.
* **D3:** a new case whose data files are written with it is tried with these files beside it.
* **T1, meshes:** `sst_channel` 80 x 60, `profile_inlet` 120 x 100, `rotating_channel` 80 x 80, `packed_bed` 160 x 32, `kepsilon_inlet` 96 x 48, `axial_fan_sector` as it is. The run's time is taken from the launch record to the last state change.

## Amendment 2: two set-ups that the case format refuses (2026-12-26, after the first hosted run)

No limit changes. The first hosted run (51950740824) started no run of T1 and stopped D1 before its two clients called: the case format refused both set-ups. B1, B2, B3, W, D2 and F passed in it; the other checks did not run, because a fault of the hosted script ended it.

* **T1, tolerances:** 1e-14 in place of 1e-30, the smallest value that `solver.tolerance_u` and `solver.tolerance_p` take. A case that reaches it before its last step misses T3 and is named. The number of steps is at most 10 000 000, the largest that the format takes.
* **D1:** the Studio's long run has 10 000 000 steps in place of 100 000 000, for the same reason.

## Addendum 1: results of part 1 (2026-12-26)

Hosted runs on `ubuntu-24.04`: 51953252833 (T1 to T3, B1 to F, C1, C2, the command line's tests, MB to MD) and 51957487688 (B1 to F again, all tests of `rcfd-workspace` and `rcfd-runner`, `baseline_hashes`, MA), both at 06fa8cae2's code. The first run, 51950740824, gave no result for T1 and D1 (amendment 2).

| Id | Measured | Limit | Met |
| --- | --- | --- | --- |
| T1 | run over estimate: `sst_channel` 0.993, `profile_inlet` 0.574, `rotating_channel` 1.003, `packed_bed` 0.992, `kepsilon_inlet` 0.744, `axial_fan_sector` 0.917, `sod` 0.951, `wedge` 0.990 | 0.5 to 2, all eight | yes |
| T2 | 1.000, from the first run, no trial | 0.5 to 2 | yes |
| T3 | cells equal in all; steps equal in the six steady ones; `sod` 29912 for 30856, `wedge` 1757 for 1781 | equal; 20 % | yes |
| B1, B2, B3 | as registered | exact | yes |
| W | 0 runs started in the 17 ways | 0 | yes |
| D1 | 0 of 20 rounds with two runs; the Studio's run counts for the client | 0 | yes |
| D2 | still a request | request | yes |
| C1, C2, F | as registered | exact | yes |
| R1 | one test fails: `errors_catalogue_adr0730`, `t8_catalogue_agrees_with_the_docs_tables`; besides it only tests of the approved Linux list (ADR 1380) | 0 failed | **no** |
| Q | clean | clean | yes |
| MA, MB, MC, MD | caught by B3 and W; W 7; D1; D1 in round 0 | caught | yes |

**R1:** the test holds a fixed list of the project tools' error codes, and 1210 is a new one. Two lines of it (219 and 227) need the number 1210. That is an edit of an existing test, so it waits for the maintainer; no other existing test changes for part 1. The tests of the Linux list that failed are `shipped_store_adr0748` (two) and `solid_nl_transient_f1144` `d1_other_cases_keep_their_output_bytes`.

**T1's smallest ratio, 0.574, is near the limit.** `profile_inlet` and `kepsilon_inlet` ran faster than their trials said, so the estimate errs on the side of asking. All eight ran for about 40 s on one kind of machine; a run of hours was not tried.

The inventory of the Studio's capabilities has ten new rows, five commands and five options of the command line; nothing was taken out.

**Decision by the rule: part 1 is not complete while R1 has a failing test; the item is partial in any case until part 2.** Size, actual: partial; 0; 0; 1; 19478 (2621 lines added under `crates`, tests included).

### For the lead: roadmap entries

> F-1458, note: ADR 1596, 2026-12-26, partial: a project can have a budget of computing time for one run and for 24 hours; start_run then says cells, steps, time and disk from an earlier run or a short trial, and a client's run above the budget is a numbered request that only `rcfd project release` in a terminal lets through once. Eight cases ran in 0.57 to 1.00 times the estimated time; 17 ways of a scripted client started nothing.

> F-1458, gap: Emptying the trash, overwriting unread changes and sending to a site are part 2. Two lines of errors_catalogue_adr0730.rs need the new code 1210 and wait for the maintainer. A client with a shell can go around the question. Runs of hours were not timed.

## Addendum 2: the two lines of the error catalogue's test (2026-12-26)

The maintainer approved the edit of `crates/rcfd-api/tests/errors_catalogue_adr0730.rs` on 2026-12-26 (point 22 of the list of that day): lines 219 and 227 each name the new code 1210. Exactly these two lines are changed. With them the test should pass; the checks of the pull request show it. No other existing test changes for part 1.

This replaces, in the gap proposed in addendum 1, the sentence on the two lines that wait:

> F-1458, gap: Emptying the trash, overwriting unread changes and sending to a site are part 2. A client with a shell can go around the question. Runs of hours were not timed.

## Amendment 5: the tests leave nothing running (2026-12-27)

(Amendments 3 and 4 belong to part 2 and come with it.) No limit changes. The guard of `person_release_f1458.rs` stopped the runner only, and a runner that is stopped leaves its solver running. With a planted fault a long run could have outlived the test. The guard now cancels each run that has not ended, waits for it and then stops the runner, also after a failed check.

* **B3:** the long case has 20 000 steps in place of 1 000 000.
* **D1:** the Studio's long run has 40 000 steps in place of 10 000 000.

At the 515 steps a second that the hosted Windows trial reached, they end by themselves after about 40 s and 80 s.

## Addendum 4: the runner that stayed, and the tests of amendment 5 (2026-12-27)

(Addendum 3 belongs to part 2 and comes with it.) In the checks of pull request 1446, seven mutation patches of `rcfd-runner` ran no test: a runner that an earlier patch's test had left held `rcfd-runner.exe`. Hosted run 52068381860 on `windows-latest` looked for it.

| Tree | Step | `rcfd` programs that remain | Result |
| --- | --- | --- | --- |
| main 3bd8d5a54 | `probes_f1422.monitor` patch | 1: `rcfd-runner serve` of the test's project | caught |
| main | `ensure_dies_f1239` patch | the same one | no test ran |
| main, that runner stopped | `ensure_dies_f1239` patch | 0 at its start | caught |
| part 1 with a guard in `probes_f1422.rs` | both patches | 0 after each | caught |
| the same | all tests of `probes_f1422` | 0 | 9 passed |
| the same | `person_release_f1458` of `rcfd-mcp` and of `rcfd-cli` | 0 after each | 7 passed and 1 ignored (T1 to T3); 3 passed |
| the same | MA | 0 | caught by B3 |

So the runner came from test `p7` of `probes_f1422.rs`, not from this item's tests. The guard for that existing test waits for the maintainer and is not in part 1. T1 to T3 did not run again; amendment 5 changes nothing in them.

## Addendum 5: the guard for the runner of `probes_f1422.rs` (2026-12-27)

The maintainer approved the edit of `crates/rcfd-mcp/tests/probes_f1422.rs` on 2026-12-27 (point 34 of the list of that day): its test `p7` stops its runner at the end, also after a failed check. This is the guard that run 52068381860 used (addendum 4). Lines are added only, and part 1 now holds them.
