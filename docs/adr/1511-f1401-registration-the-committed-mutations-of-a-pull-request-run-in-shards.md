# ADR 1511: F-1401 registration: the committed mutations of a pull request run in shards

Status: **REGISTERED 2026-12-24, written before any code of F-1401 and before any run of its checks.** Results go in
addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief
`docs/adr/briefs/f1401-mutation-shards.md` ([the brief](briefs/f1401-mutation-shards.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1401-mutation-shards`, base
9f405c31f (the tip of batch 20; main is f25b912a7). The check it changes is that of
[ADR 1168](1168-f1195-registration-the-pull-request-check.md) (F-1195).

Size (agent): done; 0; 1; 0; 60000

## The acceptance (F-1401, from the brief; the item is not yet in `docs/roadmap.json`)

> The committed mutation patches a pull request selects run in a matrix of shards whose number follows from the patches and
> their measured time; every shard ends well under 340 minutes. Each shard finds its own part from the repository or a file,
> not from a long variable. Each selected patch runs in exactly one shard, shown by a test over the patches batch 20 selects.
> Patches of one crate and one test binary run in the same shard. The Studio is set up only in a shard with a Studio patch.
> The required check is green only if every shard ran as planned and passed. What is selected is unchanged (F-1195).

## What was read and measured beforehand

Read: `scripts/pr_check.py`, `.github/workflows/pr-check.yml`, `scripts/test_pr_check.py`, `scripts/test_pr_check_f1242.py`,
their two patches, `ci.yml`, whole; `push_main.py` (`sh`, `verify_patch`, `stale_patches`); ADRs 1144, 1168, 1240.

`python scripts/pr_check.py plan --base origin/main --head HEAD` at the base: mode all, 589 patches, 35 753 characters.

The time of one patch (apply, build, failing command, remove):

- Hosted run 49915694901, from the time stamps between the result lines of its job `mutations`: 80 patches in 5 508 s;
  74 of them of rcfd-api, mean 74 s, median 64 s, largest 220 s (the cold build); the Studio patch 23 s; five script
  patches 0 to 3 s. Set-up before the first patch: 8 min with the Studio's.
- The local landings (`land*.log`; the build and test seconds cargo prints, 210 patches with a build, the first of each log
  left out because its lines hold the tests before it), mean seconds: rcfd-cli 76, rcfd-api 74, rcfd-mcp 69, rcfd-io 65,
  rcfd-workspace 57, rcfd-post 51, rcfd-fem 37, rcfd-turb 29, rcfd-runner 27, rcfd-fv 25; largest 435. The 20 patches in
  both sources took 1.10 times as long hosted.
- No time is known for rcfd-linalg, rcfd-mesh, rcfd-project and rcfd-core (28 patches), nor for 17 of the 18 Studio patches.
  320 of the 589 patches have no recorded time of their own; their crate's mean stands for them.

Seconds counted per patch, local mean times 1.1 rounded up: cli 84, api 82, mcp 76, io 72, workspace 63, post 56,
fem 41, turb 32, runner 30, fv 28; 82 for a crate without a record; 60 for a Studio patch and 10 for a script patch (both
above what was measured, since one and five values are few). The 589 then count about 36 700 s, 10.2 hours: one job of 340
minutes cannot hold them, whatever the variable.

## Design

`scripts/pr_check.py`:

- `split(root, patches)`: the patches are grouped by the crate (`-p`) and the test binary (`--test`, or the whole command where
  there is none) of their `# expect-fail:` line; groups stand in the order of their first path, so one crate's patches, and the
  Studio's, are neighbours. The number of shards is the counted seconds over 6 000 s (100 min), rounded up, at least 1 and at
  most 8: the free plan runs 20 jobs at once, `ci.yml` has 8 on a pull request and `tests` 4. A group goes to the shard in
  which the middle of its seconds falls; an empty shard is dropped.
- `plan` gives two more outputs: `mutation_shards`, the matrix (`shard`, `of`, `studio` for each), and `patch_digest`, 16
  characters of the SHA-256 of the selected list, empty when none is selected. `patches` stays in what `plan` prints (existing
  tests read it) and is left out of the job's outputs.
- `mutations --base REV --head REV --shard K/N --digest D` selects again with the same function, on the same merge commit,
  and stops with exit 2 before any patch when the digest or the number of shards differs or its part is empty; then it verifies
  its part as before. Each result line gains its seconds, so that the next measurement needs no arithmetic on time stamps.
- `verdict` is unchanged: the result of a matrix job in `needs` is success only when every one of its jobs succeeded.
  `PLAN_PATCHES` gets the digest: it is read only for empty or not.

`pr-check.yml`: the job `mutations` gets the matrix (`fail-fast: false`), `fetch-depth: 2`, the Studio's set-up by
`matrix.studio`, and a summary step that copies only the lines of `pr_check:` (the whole output of the tests would pass the
1 MiB GitHub allows a step's summary).

Seven shards are expected for batch 20, of about 87 counted minutes each, plus 5 to 15 minutes of set-up and cold builds.

## Checks (rule 14)

New tests in `scripts/test_pr_check_shards_f1401.py`.

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| R0 | the first commit after 9f405c31f holds the brief and this file alone | as stated | rule 1 | as stated | exact | code verification |
| G0 | `git diff --name-only 9f405c31f <head>` | only `pr-check.yml`, `pr_check.py`, the new test file and its patches, the brief, this ADR, its proposal | the brief; rule 2 | as stated | exact | unchanged default output |
| S1 | `test_each_patch_in_exactly_one_shard`: over every tracked patch of the checkout, and over the 589 of batch 20 (its list is every tracked patch less those the test names as not selected) | the parts, joined, are the list, none twice; no part empty | F-1401 acceptance (third sentence) | as stated | exact | code verification |
| S2 | `test_one_binary_stays_together`, over the same | no pair (crate, test binary) in two parts | F-1401 acceptance (fourth sentence) | as stated | exact | code verification |
| S3 | `test_count_follows_from_the_time`: one patch, none, and copies of one patch counted up to and past the cap | 1; 0; the seconds over 6 000 rounded up; 8 | F-1401 acceptance (first sentence) | as stated | exact | code verification |
| S4 | the heaviest shard of the 589, by the counted seconds | at most 180 min | F-1401 acceptance ("well under 340") and the brief's 3 hours | about 90 min | 2 | code verification |
| S5 | `test_studio_only_where_a_studio_patch_runs` | `studio` true exactly for the parts with a path under `apps/studio-web/` | F-1401 acceptance (fifth sentence) | as stated | exact | code verification |
| D1 | `test_a_shard_that_differs_from_the_plan_stops`: a wrong digest, a wrong N, a K past N; the negative control is the right call, which verifies its part | exit 2 and no patch run; 0 | F-1401 acceptance (sixth sentence) | as stated | exact | code verification |
| W1 | `test_workflow_text`: matrix from the plan, `fail-fast: false`, `fetch-depth: 2`, no `patches` output, no variable that holds the list, `studio` steps by `matrix.studio` | as stated | F-1401 acceptance (second, fifth sentence) | as stated | exact | code verification |
| P1 | `plan` for f25b912a7..9f405c31f with the new script against the old one | the same 589 paths in `patches`; `mode`, `only`, `shards`, `hooks`, `studio` equal | F-1401 acceptance (last sentence) | equal | exact | unchanged default output |
| E1 | `test_pr_check.py`, `test_pr_check_f1242.py`, `test_apply_proposals.py`, `test_select_tests_f1219.py`, `test_gate_selection_f1186.py`, unchanged | all pass | rule 7 | pass | exact | unchanged default output |
| E2 | `git apply --check` over every tracked `*.mutation.patch` | none refused | F-1242 | 0 | exact | unchanged default output |
| H1 | one hosted run (below): the longest job of `mutations`, start to end | at most 180 min | F-1401 acceptance and the brief's 3 hours | about 105 min | 1.7 | code verification |
| H2 | the same run: patches run over all shards | the number the plan gives, each once | F-1401 acceptance (third sentence) | 591 or more | exact | code verification |
| H3 | the same run: patches caught | all | F-1195 acceptance ("is caught") | not known: 320 have no recorded run | n.a. | code verification |
| Q1 | `python scripts/process_report.py --check`; `roadmap_proposals.py check` on the proposal | pass, a generated file not current excepted | rules 7 and 9 | pass | exact | code verification |

**The hosted run.** A gate branch whose head is a merge commit of main and this work's tip, as a pull request's merge commit is,
with `pr-check.yml` started by the push to that branch and its job `tests` left out (the tests are not this item's, and
runners are scarce). The required check of that run is therefore red by "tests: skipped", which is right. The run is
made once. A patch that H3 finds uncaught is the check working: it is named and is not repaired here.

## Negative controls and mutations (rule 16)

- X1, committed: the last group is dropped from the split. Expected caught by S1.
- X2, committed: a shard does not compare the digest. Expected caught by D1.
- X3, scratch: groups by path in place of crate and binary. Expected caught by S2.
- X4, scratch: `studio` true in every shard. Expected caught by S5.

## Decision rule

Done if every row is met. Partial if a hosted row is missed or was not run, or if any other row is missed with its cause
named. An uncaught patch in H3 makes the item partial only if its cause is the sharding (for example, a shard's state left by
the patch before it); otherwise it is reported for its own item.

## Not covered

The four hosted pull requests F-1195 still needs. Whether a patch's command fails for the mutation's reason and not for
another (`verify_patch` asks only for a failure, as before). Sharding a long list of tests (ADR 1168, question 2).

## Amendment 1 (2026-12-24): no list in a variable, long lists of tests in shards, chained pull requests

Written before the code it describes and before any hosted run of this item. No limit above is changed. The lead added three things
to the item on that day:

- **Chained pull requests.** `pr-check.yml` runs whatever the base branch (commit 10e3d738f). The line of
  `scripts/test_pr_check.py` that asked for the filter `branches: [main]` is removed on the maintainer's answer of 2026-12-24,
  item 77, as the lead passed it on: "yes, remove that line from test_pr_check.py". G0's list gains that file, for this one line,
  and `scripts/test_pr_check_chained_f1401.py`.
- **The names of the tests.** The job `tests` gets its list through the variable `ONLY`. The list of F-1210 has 51 172
  characters, so its job would stop as `mutations` did on pull request 60 (run 51578694063: exit 126 in the second it began).
- **A long list in one job.** F-1210 selects 1 742 binaries, nearly every one there is; one job has 290 minutes for them.

Design: `pr_check.py names --base REV --head REV --digest D` prints the names one per line, selected again on the same merge
commit, and stops with exit 2 when their digest is not the plan's (`only_digest`, a new output; `only` is left out of the job's
outputs as `patches` is). `shards` for a list is one for each 500 names begun, at most 4; the scheduled gate runs about 350
binaries in each of its 4 shards. `gate_test.py --shard` deals a list as it deals everything ("Sharding works on the selection").

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| N1 | `test_names_are_the_plans`: the right digest prints the plan's names; a wrong one | the names, exit 0; nothing on standard output, exit 2 | F-1401 acceptance (second, sixth sentence) | as stated | exact | code verification |
| N2 | `test_shards_of_a_list`: 1, 500, 501, 1 742 and 5 000 names | 1, 1, 2, 4, 4 | the design above | as stated | exact | code verification |
| N3 | `test_no_list_in_a_variable`: `pr-check.yml` | neither `outputs.only` nor `outputs.patches` in it | F-1401 acceptance (second sentence) | as stated | exact | code verification |
| C1 | `test_pr_check_chained_f1401.py` | no filter under `pull_request`; the diff is from `HEAD^1`; one concurrency group for each pull request | the lead's order of 2026-12-24 | as stated | exact | code verification |
| H4 | the run of this item's own pull request, whose base is `lead-batch20-1223` | it starts, and `required check` is green exactly when the other jobs ran as planned and passed | F-1195 acceptance | as stated | exact | code verification |

No gate branch is made, in place of what the registration says: from 2026-12-24 every test runs in a pull request (the
maintainer's word of that day). H4 is read from this item's pull request. That one selects every test binary (its diff holds
`.github/`) and only a few patches, so it says nothing about 589: H1, H2 and H3 are read from the first run of pull request 60
after this work is merged into its branch, and stay open until then.
The script tests run hosted too, in `ci.yml`'s self-test job. Before that word, one local run of the five files of E1 ended
with one failure and one error, their names not kept; the hosted job decides E1.

Mutation X5, committed: `names` does not compare the digest. Expected caught by N1.

## Note on the local run of E1 (2026-12-24)

Amendment 1 says that one local run of the five files of E1 ended with one failure and one error whose names were not kept. The
hosted self-test job of pull request 67 (run 51582344858) ended "Ran 616 tests in 71.044s, OK (skipped=11)", so E1 is met there.

- The error: `test_gate_selection_f1186.py` imports `yaml` at its head, and this machine's Python has no such module. That file
  cannot be loaded here, which counts as one error. This is deduced from the file; the message was not kept.
- The failure: not known. A likely cause is the brief of this item, whose reading list did not add up to the size it gave; the process
  check that `test_apply_proposals.py` runs reports that. It was corrected before the pull request was opened.

None of the 11 skips is in a file of this item: its new test files hold no skip.

## Addendum 1: results (2026-12-24)

Hosted: pull request 67 (runs 51582344865, 51582344858) and pull request 60 (run 51606583816, head a8b60cde8, 604 patches, 7 shards). S4, P1, G0,
E2 and Q1 were read here with scripts that only read files.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| R0 | as stated | 2a19b97ed holds the two files alone | yes |
| G0 | the files named | those files and `docs/adr/index.md`, a generated page the row does not name | no, by that page |
| S1, S2, S3, S5, D1, W1 | as stated | passed in the self-test job of pull request 67 (616 tests, 0 failed) | yes |
| S4 | at most 180 min | 89 counted minutes | yes |
| P1 | the same 589; the rest equal | the same 589; the rest equal | yes |
| E1 | all pass | passed in the same self-test job | yes |
| E2 | 0 refused | 0 | yes |
| N1, N2, N3, C1 | as stated | passed in the same self-test job | yes |
| H1 | at most 180 min | **185 min**, shard 2; the others 60, 123, 123, 149, 151, 165 | **no** |
| H2 | the plan's number, each once | 604 of 604, each once (70, 63, 65, 66, 146, 69, 125) | yes |
| H3 | all caught | **587 of 604** | **no** |
| H4 | green exactly when the others ran as planned and passed | pull request 67: started, all others passed, green; pull request 60: red mutation shards, red | yes |
| Q1 | pass | 0 failures | yes |

Mutations: X1, X2 and X5 were caught in run 51606583816. X3 and X4 were not run: they are scratch mutations, and since 2026-12-24 no test runs
on this machine.

**H1.** The counted seconds are too small for this runner. The 604 patches took 15.6 h where 10.3 h were counted; rcfd-api took a mean of 150 s
in place of 82, and shard 2 holds only rcfd-api. The job's own limit of 340 minutes was not near. With the means of this run in
`PATCH_SECONDS` and the same cap of 8, the recorded times divide into 97 to 134 minutes for each shard, before set-up. This is arithmetic, not a run.

**H3.** 17 patches were refused, 11 of them because of the shard's state: `wall_velocity_stress_f1246` was not taken back completely by
`git apply -R`, and the 11 after it that need rcfd-fv no longer compiled. That is a state left by the patch before, which the decision rule counts against this item; the
lead's cf79fc2f5 now puts the files back byte for byte. Of the other 6, two no longer compiled by their own text, one aborted, three were not caught by their
test (F-1418, F-1227 and `wall_velocity_stress_f1246`). In addition 12 patches counted as caught because a program was missing ([ADR 1518](1518-f1406-registration-a-planted-fault-counts-only-when-its-own-test-failed.md), section Amendment 4).

Actual size: partial; 0; 1; 0; 16039. Decision by the rule: **partial**, by H1, H3 and G0.

### For the lead: roadmap entries

> F-1401, status partial. ADR 1511, 2026-12-24, partial: the committed mutation patches of a pull request run in up to 8 shards of a matrix, each selecting its own part again from the repository and stopping when it differs from the plan; long lists of test names are sharded the same way, and chained pull requests are checked too. Pull request 60 ran 604 patches in 7 shards, each once, in 60 to 185 minutes.

> F-1401, gap: The longest shard took 185 minutes against the registered 180: patches of rcfd-api take 150 s, not the 82 counted. 17 of 604 patches were refused in that run, 11 of them only because the reverse of an earlier patch left a changed file; that is repaired, the run with all patches caught is still to come.

## Amendment 2 (2026-12-24): the counted seconds of run 51606583816

`PATCH_SECONDS` and the seconds of a Studio and of a script patch take the means of the patches caught in run 51606583816, rounded up; the 180-minute limit of
H1 stays. rcfd-cli keeps 84, because its 8 patches did not compile there. Low by what is not measured: rcfd-mcp and rcfd-runner, whose programs are
now built before each patch ([ADR 1518](1518-f1406-registration-a-planted-fault-counts-only-when-its-own-test-failed.md), section Amendment 4).

## Note of the lead (2026-12-25): F-1401 is done

After the repair and with the limits unchanged, run 51676807331 caught 664 of 664 planted faults in 9 shards, the longest 167.5 minutes
(H1: 180), and the required check was green. Not run: X3 and X4.
