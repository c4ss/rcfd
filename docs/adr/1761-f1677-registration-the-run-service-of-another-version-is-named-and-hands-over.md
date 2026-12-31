# ADR 1761: F-1677 registration: the run service of another version is named, and hands over when it is idle

Status: **REGISTERED 2026-12-31, written before any code of F-1677 and before any run of its checks.** Results go in addenda at the end.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: [f1677-service-version](briefs/f1677-service-version.md). Rules: [agent-rules.md](../process/agent-rules.md), version 10. Base: dd340a4da of the main branch.

Size (agent): done; 0; 0; 0; 400000

Read: the files of the brief's reading list, `store.rs`, `sys.rs`, `main.rs` and `started_by.rs` of the runner, parts of `runs.rs`, `admit.rs`, `estimate.rs` and `design.rs` of the workspace crate, and the existing tests that assert `solver_version` or the keys of `run.json`.

## What is wrong, from the source

- `Client::ensure_runner` asks only whether a runner holds the project's lock. It never looks at which build that runner is. A service chooses its solver at its own start: `RCFD_BIN`, else the `rcfd` beside it. That path is in `.rcfd/runner.json` as `rcfd_bin`.
- `Client::solver_version` asks the `rcfd` beside the *client's* runner, and `submit_with` and `rerun` write the answer to `run.json`. So the record can name a version that does not calculate the run. The launch record is right: the service writes it from its own solver ([ADR 734](0734-f828-proposal-run-records-launch-argv-build-id-time-unit-rerun-and-mesh-hash.md), P1).
- `start_run` and its dry run say `"running": true` and no more.

## Design

- **D1, which solver.** The solver of a service is the file at its `rcfd_bin` *now*, since it starts that path at every launch. The solver of the tools is the one a service started by them would use. Both are the same build when the paths are equal or the bytes have the same `fnv64` hash, the `exe_hash` of the launch record. If the service's file is gone, it is another build. If the tools have no solver, or the service's path cannot be judged, nothing is claimed and nothing is done. The record is believed only when it is that of the live holder of the lock.
- **D2, a project never chooses a program.** The client only hashes the file at `rcfd_bin`; it never starts it (the rule of ADR 128, finding 1). A new service writes the version text and `git_rev` of its solver as the additive member `solver` of `runner.json`. For an older service both are unknown.
- **D3, `run.json`.** `solver_version` is that of the service that is alive, else that of the service the tools would start. It is `unknown`, the word for none, when the service is another build that did not record its version. `run.json` gets no new key: existing tests fix its key set, and a queued run can still change hands, so only the launch record can name the build for certain. It has done so since ADR 734 and `run_status` shows it as `launch`.
- **D4, said.** `Client::service()` gives `{running, solver: {path, version, build: {exe_hash, git_rev}}, tools, same_build, warning}`; without a service, `solver` is that of the next one. `runner_config` and `rcfd-runner config` carry it as `service`, the dry run inside `runner`. `start_run` carries `service` only when the build is another one, so its answer is otherwise that of before. `ensure`, `start` and `rerun` print the warning on standard error with exit code 0, and the Studio shows it with the request. The descriptions of the tools stay as they are, since a golden file holds them.
- **D5, the hand-over.** It is looked for at each `ensure_runner`, and before `submit_with` and `rerun` queue a run, so that the old service does not take the new run. If the service is another build and no run is queued, running or paused, the client asks for the clean shutdown, waits for the lock and starts its own service. It does not do so when its own service could not start: no runner program, or a budgets file that does not read. With a run that is not over, the old service stays and the warning gives the number of runs. The next start or `ensure` after they have ended hands over. No process stays behind to wait for that moment.
- **D6, two versions on purpose.** `.rcfd/service-order.json` holds the builds of past hand-overs, oldest first. A build that is not in it is new and may take over. A listed one may take over only from a build before it in the list. An unlisted service is newer than any listed build. So each pair of builds has one direction, and a build that was replaced never takes its place back by itself. `rcfd-runner ensure --take-over` does it by the user's word: it moves the build to the end of the list and fails when a run is not over. A service whose solver file is gone can always be replaced, since it cannot calculate.
  - Not taken: the version number (all builds say `0.1.0`), the time of the file (copying and unpacking change it), the commit (many builds have none, and it has no order), "the last one asks and gets it" (this is the going back and forth), and asking the person (a start by an assistant has nobody to ask).
  - Limit: a trial takes over once, when it is first used on an idle project. Who does not want that gives the trial its own copy of the project, or takes the project back with `--take-over`.
- **D7, records between versions.** Additive members of `runner.json` are ignored by older readers. The budgets file is strict: a service refuses an unknown key, so a file with a key of a newer version keeps an older service from starting; D5 looks at the file before the old service is let go. A newer service adopts a run at work through `events.jsonl`, `residuals.jsonl` and the liveness file, whose forms this item does not change. Check A8 holds this across two builds.

## Checks

Two builds are made from one: a copy of `rcfd`, `rcfd-runner` and `rcfd-mcp` in folder A, and one in folder B whose `rcfd` has 16 more bytes at its end. Both run on Windows and Linux; only the hash differs. The case is a cavity of 10 by 10 cells.

`crates/rcfd-runner/tests/service_build_f1677.rs`, each on Windows and Linux:

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| A1 the service of A is idle, B starts a run: the service is B's, and the launch record has the hash of B's solver | met | D5 | met | exact | code verification |
| A2 the service of A has a run at work, B starts another: same service, the second run calculated by A; `run.json` has the version that A's record gives, and `unknown` when the record has none | met | D3, D5 | met | exact | code verification |
| A3 in A2 `service()`, `rcfd-runner config` and the standard error of `ensure` name A's solver and give the warning with the number of runs; after the runs have ended the next `ensure` hands over | met | D4, D5 | met | exact | code verification |
| A4 after a hand-over from A to B, five rounds of A and B asking: the service never changes, and A is told of `--take-over` | 0 changes | D6 | 0 | exact | code verification |
| A5 `ensure --take-over` from A: A serves, and B then does not take it back; with a run not over it fails and names the number | met | D6 | met | exact | code verification |
| A6 a record of an older service (no `solver`): recognised, and A1 holds | met | brief, point 3 | met | exact | code verification |
| A7 the same bytes in another folder: no hand-over, no warning | met | D1 | met | exact | unchanged default output |
| A8 a run launched by A's service, which is then shut down: B's service adopts it and it ends once, finished, with one launch | met | D7 | met | exact | code verification |
| A9 the order as a table of all cases (unit test) | all | D6 | all | exact | code verification |

`crates/rcfd-mcp/tests/service_build_f1677.rs`:

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| B1 `rcfd-mcp` of B on a project where A has a run at work: `start_run`, its dry run and `runner_config` name A's solver and hash and give the warning | met | D4 | met | exact | code verification |
| B2 with its own service: `start_run` has no `service`, and the dry run and `runner_config` name the solver without a warning | met | D4 | met | exact | unchanged default output |

Others:

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| C1 the Studio (unit test): the warning of `start_run` and of `ensure` is in the request that the page shows | met | D4 | met | exact | code verification |
| C2 existing tests of the runner, the workspace crate and the project tools that start a service, unedited | 0 failed | rule 3 | 0 | exact | unchanged default output |

Mutation: `service_build_f1677.mutation.patch` in the runner: another hash counts as the same build, which is the state before this item. A1 must fail.

## Decision rule

**done** when A, B and C1 hold on both systems, C2 holds in the pull request, and the mutation is caught. Otherwise partial, with the row named.

## Not covered

- A service whose own program is old while its solver is the new one, as when files are replaced in place under a running service. The solver is then the right one.
- Tools of a version before this item: they do not look, and take any service as before.
- A run that was queued under one version and is launched by another keeps the version text of its submission in `run.json`; the launch record is right.
- Runs on a remote site: the site's engine calculates them. They count as runs that are not over.

## Amendment 1 (2026-12-31, before any run of a check)

The existing test `started_by_qrl2` fixes the keys of `runner.json`. So D2 is changed: the service writes the version text and `git_rev` of its solver to a file of its own, `.rcfd/service-solver.json`, `{pid, version, git_rev}`, before `runner.json`, and removes it at its clean shutdown. A reader takes it only when its `pid` is that of `runner.json`. In A6 the older service is one without this file. `runner.json` keeps its keys.

## Amendment 2 (2026-12-31, before any run of a check)

Two changes of D6, found while the code was written.

- The list now holds the builds in the order of their first *service* on the project, not only of their hand-overs. A client that has started a service adds its build at the end when it is not there. Without this, old tools that are still open after an update could take the project back once from a new service that had started on a free project, since neither build was in the list.
- A service without `service-solver.json`, so of a version before this item, can always be replaced when idle, also by a listed build. Its own tools take over from nobody, so this cannot go back and forth.

The checks stay as they are; the table of A9 gets the second point.

## Addendum 1: results of the first pair of hosted runs (2026-12-31, commit b49f18c69)

Run 52949934929 on Windows and run 52949938203 on Linux, with the same results on both.

| Check | Result |
| --- | --- |
| A1 | met: the service went from A to B, and the launch record of the run has the hash of B's solver |
| A2 to A8 | **not reached**: the test stopped at its set-up of A2, see amendment 3 |
| A9 | met |
| B1 | **failed at its set-up**, see amendment 3. The dry run named the other solver and its hash; `runner_config` and `start_run` were not reached |
| B2 | met |
| C1 | met: 78 Studio unit tests on Windows, 79 on Linux, 0 failed. The third test of the new file needs a shell script and does not run on Windows |
| C2 | in part: every existing test of the runner crate and of seven test files of the project tools passed, unedited. The rest is for the pull request |
| planted fault | caught in A1 on both |

## Amendment 3 (2026-12-31, after the first pair and before any corrected run)

The set-up of two checks was wrong. Limits and program are unchanged.

- The "run at work" asked for 100 000 000 iterations. `solver.max_iterations` allows 10 000 000 at most, so the run failed at once. It now asks for 10 000 000.
- B1 ran after B2, so the tools' build was already in the list, and the warning rightly was the one that names `--take-over`, not the one with the number of runs. The list is now removed before the other service starts, which is the state after an update.
- Found by reading, before it could show: `ensure` was run with its output read through pipes. On Windows the service it starts holds them (ADR 146), so A3 and A5 would have waited for ever. The output now goes to files.

**Open:** A2 to A8 and B1 need one more pair of runs. The lead allowed one pair, so it was not started.

**Decision by the rule:** partial, until A2 to A8 and B1 have run. Size (actual): partial; 0; 0; 0; about 400000.

## For the lead: roadmap entries

> Status of F-1677: partial.

> ADR 1761, 2026-12-31, partial: after an update the run service of the old version is named with its solver in start_run, its dry run, runner_config, rcfd-runner config, ensure and start and in the Studio, with one sentence of warning; it hands over by its clean shutdown when no run is queued, running or paused. Two versions used on purpose have one direction, and rcfd-runner ensure --take-over turns it round. run.json names the version of the service that is alive, or unknown. Runs 52949934929 and 52949938203.

> Gap: Checks A2 to A8 and B1 of ADR 1761 (a run at work keeps the old service, no going back and forth, an older service, adoption by the new one, the texts of the tools) had a wrong set-up in the first pair of hosted runs; the corrected tests have not run yet.

## Amendment 4 (2026-12-31, on the word of the lead, before any run of it)

The lead accepted the rule of D6 and allowed a second pair of runs. The third point of "Not covered" is taken into the item: a run queued under one version and launched by another kept the first version text.

- The service that launches a run writes the version text of its solver to `solver_version` of `run.json`, after the launch record and before the solver starts, only when the text differs. No new key; an ordinary run's file is not touched. Until now `run.json` was made once and never replaced ([ADR 773](0773-f876-registration-the-replace-of-run-json-refused-in-adopt-f288.md)). A replace can be refused on Windows; then the log says so, the run goes on, and the launch record has the truth.
- Not for a solid case, whose driver has a version text of its own that `run.json` never had, and not for a run on a site, which the site's engine calculates.
- A2 is made sharper: with one run at a time, two runs wait behind the one at work. `run.json` has the text that the service's record gives, then `unknown`; after their launch both have the text of their launch record, and no other line of the file differs. A3 therefore names 3 runs.
- A service of before this item does not write it.
- Tried by hand first, as the lead allowed: the built programs on a small scratch project, with a service of before this item and with one of this item. The first form of the write put the members of `run.json` in another order; now only the bytes of the one value change.

## Addendum 2: results of the second pair of hosted runs (2026-12-31, commit 9ab442718)

Run 52957713646 on Windows and run 52957716471 on Linux. Every step passed on both.

| Check | Result |
| --- | --- |
| A1 | met |
| A2 | met: `run.json` had the text of the service's record, then `unknown`, and after the launch the text of the launch record; one line of the file differs |
| A3 | met: the warning names 3 runs and the way out; after the last run had ended, the next `ensure` handed over without a word |
| A4, A5 | met: the pid stayed over ten calls in turn; `--take-over` was refused with a run at work and done without one |
| A6, A7 | met |
| A8 | met: 50 000 of 50 000 steps, launched once, adopted once |
| A9 | met |
| B1, B2 | met |
| C1 | met: 78 Studio unit tests on Windows, 79 on Linux, 0 failed; the reading of the warning of `ensure` is tested on Linux alone |
| C2 | met for every existing test of the runner crate and for seven test files of the project tools, unedited. The rest runs in the pull request |
| planted fault | caught in A1 on both |

By hand on Windows, on a scratch project, the same sequence passed with a real service of 2026-12-27, from before this item: named, kept while a run was at work, handed over after, its run adopted by the new service and ended once. As amendment 4 says, that service leaves `unknown` in `run.json`; the launch record names it.

The third point of "Not covered" no longer holds for a service of this item.

**Decision by the rule:** done, when the pull request is green (C2). Size (actual): done; 0; 0; 0; about 500000.

## Amendment 5, 2026-12-31: one unit test is for Linux

`service-build-f1677.spec.ts` "ensure: a warning on standard error with exit code 0 is read" starts a shell script in place of `rcfd-runner`. Windows does not start such a file, so the test is skipped there and says so with the number of this record. What it checks, that the Studio reads the warning of a program that ends with code 0, has no part that differs between the systems; the warning itself was seen on Windows by hand (above).

## For the lead: roadmap entries, in place of those above

> Status of F-1677: done.

> ADR 1761, 2026-12-31, done: after an update the run service of the old version is named with its solver in start_run, its dry run, runner_config, rcfd-runner config, ensure and start and in the Studio, with one sentence of warning; it hands over by its clean shutdown when no run is queued, running or paused. Two versions used on purpose have one direction, and rcfd-runner ensure --take-over turns it round. run.json names the version of the service that is alive, or unknown, and from the launch on the version that calculates the run. Runs 52957713646 and 52957716471.
