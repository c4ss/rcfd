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
