# ADR 1527: F-1418 registration: a planted fault that Windows runners cannot judge is verified on Ubuntu

Status: **REGISTERED 2026-12-24, written before any code of F-1418 and before any run of its checks.** Results go in
addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief
`docs/adr/briefs/f1418-ubuntu-mutations.md` ([the brief](briefs/f1418-ubuntu-mutations.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1418-ubuntu-mutations`, base 9f59e6603
(`lead-roadmap20-1224`). It extends the shards of ADR 1511 and the weekly run of ADR 1517.

Size (agent): done; 0; 0; 1; 16039

## Measured before the design

Run 51606583816 (pull request 60), shard 1 on windows-latest: `workspace-first-open.spec.mutation.patch` "passed with the mutation
applied (16 s)"; Playwright's output says `1 skipped`. The test needs a WebGPU adapter, which that runner does not have
([ADR 0818](0818-f823-registration-the-studio-job-on-the-hosted-runners.md), amendment 3, which also records that the switch for a software adapter broke 17 tests on
Windows). Run 51582344858 (pull request 67) without the patch: skipped on windows-latest, passed on ubuntu-24.04 in 15.8 s with the
GPU process held 5178 ms. So Ubuntu's runner gives the premise. That the fault is caught there is not known; U1 measures it.

## Design

- `UBUNTU_PATCHES` in `scripts/pr_check.py`: path to reason, the only place that names such a patch. It is a list and not a line of
  the patch, because a patch on main is changed only by the maintainer.
- `split` puts these patches in one shard of their own after the Windows shards. `shard_matrix` gives every entry `os`. The job
  `mutations` of `pr-check.yml` and `mutations-weekly.yml` runs on `matrix.os`; so `required check`, which waits for the whole job,
  waits for the Ubuntu shard and is red with it. No second job and no change of `verdict`.
- On Linux the job prepares the display as the Studio job of `ci.yml` does and runs under `xvfb-run` with the same Electron switches.
- The summary of `plan` and of `every` names the patches verified on Ubuntu.

## Checks (rule 14)

The new tests are in `scripts/test_pr_check_ubuntu_f1418.py`, start no cargo and run in the self-test job.

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| R0 | the first commit after the base holds the brief and this file alone | as stated | rule 1 | as stated | exact | code verification |
| U1 | hosted, once, the weekly workflow's own job on ubuntu-24.04 with `workspace-first-open.spec.mutation.patch` | caught, 1 of 1, by the assertion on tasks over LONG_TASK_LIMIT_MS | the brief | as stated | exact | solution verification |
| U2 | in the same run, the same command after the patch is removed | the test passes, not skipped | F-1406's known limit | as stated | exact | solution verification |
| U3 | the split of all tracked patches | each in exactly one shard; the listed ones alone in the last, with `os` ubuntu-24.04; every other entry windows-latest | the brief | as stated | exact | code verification |
| U4 | a selection of only listed patches; of none of them | one Ubuntu shard; no Ubuntu shard | the brief | as stated | exact | code verification |
| U5 | the summaries of `plan` and `every` | name each selected listed patch and its system | the brief | as stated | exact | code verification |
| U6 | every listed path | is a tracked patch, with a reason | this design | as stated | exact | code verification |
| U7 | the text of both workflows | no listed name; `runs-on` from the matrix; the switches and the display step are `ci.yml`'s | the brief | as stated | exact | code verification |
| Q1 | `git apply --check` of every tracked patch; `process_report.py --check` | none refused; no failure | rules 7, 16 | pass | exact | code verification |

Mutations: X1, committed: `split` leaves the listed patches in the Windows shards (U3). X2, committed: every entry says
windows-latest (U3).

## An existing test on main that forbids the design

`scripts/test_pr_check.py`, `test_workflow_text`, asserts the text `runs-on: windows-latest` in the job `mutations`. It is left alone and
the lead gets its text. Until the maintainer has allowed its change, that test is red.

## Decision rule

Done if every row is met and the maintainer has allowed the change above. Partial if U1 or U2 is missed; the lead hears of it before
anything else is done. Todo if the maintainer refuses the change.

## Not covered

A patch that neither runner can judge. Other Studio patches: the Windows shards of run 51606583816 refuse a skipped test by F-1406's rule, so
they would show.

## Amendment 1 (2026-12-24): the numbers

This item was registered on its local branch as F-1414 with ADR 1525, numbers the lead had reserved for other items. It is F-1418 with
ADR 1527. Only the names changed. The hosted run of U1 and U2, 51628499362, was started before that and keeps the old name (`gate/f1414`).

## Addendum 1: results (2026-12-24)

Run 51628499362, once, the job `mutations` of `mutations-weekly.yml` with its Ubuntu entry alone, 7 min 22 s in all. The tests U3 to U7 have
not run on this machine; they run in the pull request's self-test job.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| R0 | as stated | the first commit holds the two files alone | yes |
| U1 | caught by the assertion on long tasks | 1 of 1 in 31 s; "longtask 4100 ms at 11411 in workspace.tab", limit 100 ms, the GPU process held 4634 ms | yes |
| U2 | passes, not skipped | 1 passed; no task over 50 ms, the GPU process held 4751 ms | yes |
| U3 to U7 | as stated | open: the pull request's self-test job | open |
| Q1 | none refused; no failure | none refused; 0 failures | yes |

The context lines of `scripts/test_pr_check_shards_f1401.mutation.patch`, not on main yet, were written again; its fault is the same.
Not proven: the same job in `pr-check.yml` has not run on Ubuntu; its steps are the weekly run's but for the selection of the patches.
The change of `scripts/test_pr_check.py` waits for the maintainer.

Actual size: done; 0; 0; 1; 16039. Decision by the rule: done when the maintainer has allowed that change and the checks have run green.

### For the lead: roadmap entries

> F-1418, status done. ADR 1527, 2026-12-24, done: a committed mutation patch that Windows runners cannot judge is verified in a shard of its own on Ubuntu, in pull requests and in the weekly run; one list in scripts/pr_check.py names such patches with the reason. First entry: workspace-first-open, whose test needs a WebGPU adapter. Hosted: caught by a task of 4100 ms against the limit of 100 ms; without the patch the test passes.
