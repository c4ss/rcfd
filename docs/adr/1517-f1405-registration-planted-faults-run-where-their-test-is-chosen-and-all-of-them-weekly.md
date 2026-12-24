# ADR 1517: F-1405 registration: planted faults run where their test is chosen, and all of them weekly

Status: **REGISTERED 2026-12-24, written before any code of F-1405 and before any run of its checks.** Results go in
addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief
`docs/adr/briefs/f1405-mutation-selection.md` ([the brief](briefs/f1405-mutation-selection.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1405-mutation-selection`, base
14af1b876 (`f1404-selector-backtick`, itself on `f1401-mutation-shards`). It rests on the maintainer's answer of 2026-12-24 to item
78, as the lead passed it on: "yes pls do" (the question is in the brief). It changes the acceptance of F-1195
([ADR 1168](1168-f1195-registration-the-pull-request-check.md)), whose words were "every committed mutation patch of a changed
crate, and every committed mutation patch that patches a changed file, is caught".

Size (agent): partial; 1; 0; 0; 16039

(Expected partial: the scheduled run on main can only be shown once the workflow is on main.)

## Why

Measured on 2026-12-24 at each item's own head: F-972 adds a test and selects 39 test binaries, but all 231 patches of
rcfd-api, about 5.3 hours at the measured times (F-1401). For 217 of them the selector found nothing in the diff that the patch's
test compiles or reads, so the patch's outcome is the one it has on main.

## Design

`pr_check.select_patches(files, crates, patches, names=None)`: with `names`, the test binaries the plan selected, a patch that is
chosen only by its crate needs its binary among them. The binary is read from the `# expect-fail:` command: `-p CRATE` with
`--test T` is `CRATE/T`, with `--lib` the crate's own library binary. A command without these runs as before; so does every patch
when `names` is not given, which is mode all and every fault. Of the 638 patches at the base, 547 name a binary and 91 (scripts,
Studio) do not. What this can miss is what the selector misses: a file it does not see being read.

`.github/workflows/mutations-weekly.yml` ("Weekly committed mutations"): `pr_check.py every` prints the matrix and the digest of
all tracked patches, and `pr_check.py mutations --every --shard K/N --digest D` verifies one part, by the functions of ADR
1511 (F-1401). Saturdays 14:00 UTC, on main, and by hand. The daily gate starts at 02:00 and has ended by 09:20, the weekly one starts
Saturdays at 05:00 with a limit of 340 minutes, the Linux ones on Sundays; this one's own limit ends it by 20:00. A shard with a
patch not caught is red and writes an error line with the patch's name, which GitHub shows on the run's page. Cost at the counted
times: about 640 patches, 10.7 hours, in 7 shards of about 92 minutes, and 12 to 13 job hours with set-up and cold builds.

## Checks (rule 14)

New tests in `scripts/test_pr_check_binary_f1405.py`; they run in `ci.yml`'s self-test job.

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| R0 | the first commit after 14af1b876 holds the brief and this file alone | as stated | rule 1 | as stated | exact | code verification |
| B1 | `test_by_the_crate_only_with_its_binary`: a patch under a touched crate, its binary selected; not selected; `--lib` | runs; does not; runs exactly when the library binary is selected | the maintainer's answer, item 78 | as stated | exact | code verification |
| B2 | `test_in_the_diff_or_patching_a_changed_file_always`: no name selected | both run | the brief | as stated | exact | code verification |
| B3 | `test_no_binary_in_the_command_runs_as_before` | runs | the brief | as stated | exact | code verification |
| B4 | `test_mode_all_and_a_fault_run_all`: the selector prints `ALL`; it fails | the patches of the old rule, both times | the brief | as stated | exact | code verification |
| B5 | `test_never_more_than_before`: for every crate of the checkout, one changed test file and an empty, a full and a one-name selection | a subset of the old rule's patches; equal for the full one | the design | as stated | exact | code verification |
| W1 | `test_weekly_workflow`: its text | a schedule at an hour none of the other workflows' schedules holds; `every` and `mutations --every`; no list in a variable; `contents: read` | the brief | as stated | exact | code verification |
| W2 | `test_every_patch_weekly`: `every` on the checkout | the parts hold each tracked patch once; a patch not caught is named in an error line, exit 1 | the brief | as stated | exact | code verification |
| E1 | the existing script tests, unchanged | all pass | rule 7 | pass | exact | unchanged default output |
| C1 | the plans of F-1210, F-1393, F-1397, F-972 before and after | counts reported | the brief | F-972 231 to about 14 | none (reported) | solution verification |
| H1 | the weekly workflow on main, first run | every patch run once; no job over 180 min | the limit of F-1401 for one job | about 110 min | 1.6 | code verification |
| Q1 | `git apply --check` of every tracked patch; `process_report.py --check` | none refused; no failure | rules 7, 16 | pass | exact | code verification |

Mutations: X1, committed: the binary is not asked for (B1). X2, committed: a patch that patches a changed file also needs its
binary (B2).

## Decision rule

Done if every row is met. Partial if H1 has not run, or a row is missed with its cause named.

## Not covered

Whether every patch is caught on main today: 320 of batch 20's had no recorded run (F-1401). The first weekly run shows it.

## Amendment 1 (2026-12-24, before any run): the planted faults need pyyaml

Three committed patches (`scripts/test_apply_proposals`, `test_gate_linux_f1343` and `test_gate_selection_f1186`) name a test file that
imports `yaml`. The mutation jobs do not install it, so the command fails at the import, with the fault or without it, and the patch
counts as caught. Both workflows' mutation jobs now install `pyyaml==6.0.3`, as ci.yml's self-test job does.

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| Y1 | `test_the_mutation_jobs_have_pyyaml`: the mutation job of pr-check.yml and of mutations-weekly.yml installs the version ci.yml installs, before the patches run | both | rule 16: a patch is caught by its test, not by a missing module | both | exact | code verification |

## Addendum 1: results (2026-12-24)

Measured by `pr_check.py plan` and `every`, which start no test. B1 to B5, W1, W2, Y1, E1 and the two mutations run in the pull
request's own checks; it cannot merge while one is red.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| R0 | as stated | the first commit holds the two files alone | yes |
| C1 | reported | patches of a pull request before and after: F-1210 96 and 2; F-1393 231 and 231; F-1397 287 and 235; F-972 231 and 14 | - |
| H1 | every patch once; no job over 180 min | not run: the schedule and the first run need the workflow on main. Planned: 640 patches in 7 shards | open |
| Q1 | none refused; no failure | none refused; 0 failures | yes |

Actual size: partial; 1; 0; 0; 16039. Decision by the rule: partial, since H1 has not run.

### For the lead: roadmap entries

> F-1405, status partial. ADR 1517, 2026-12-24, partial: in a pull request a planted fault chosen by its crate alone runs only if its test binary is selected (F-972 14 patches instead of 231, F-1210 2 instead of 96); mutations-weekly.yml runs all of them on main on Saturdays at 14:00 UTC and names those not caught; the mutation jobs install pyyaml, without which three patches counted as caught.

> Gap: the weekly run of all committed patches on main has not run yet (H1: each patch once, no job over 180 min).

## Correction to amendment 1 (2026-12-24)

Two patches count as caught by the missing module, not three: those of `test_gate_linux_f1343` and `test_gate_selection_f1186`, which
import `yaml` at the head of the file. The hosted log of 2026-12-16 (run 49915694901) shows it for the second: "ModuleNotFoundError: No
module named 'yaml'", then "failed as expected". `test_apply_proposals` leaves out one test without the module and its patch is caught
by the others. In the note proposed above, "three patches" is therefore "two patches"; the proposal file says so.
