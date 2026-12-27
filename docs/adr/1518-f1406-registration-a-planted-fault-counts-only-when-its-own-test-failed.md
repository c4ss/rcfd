# ADR 1518: F-1406 registration: a planted fault counts only when its own test failed

Status: **REGISTERED 2026-12-24, written before any code of F-1406 and before any run of its checks.** Results go in
addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief
`docs/adr/briefs/f1406-caught-by-its-test.md` ([the brief](briefs/f1406-caught-by-its-test.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 8. Branch `f1406-caught-by-its-test`, base be39078d5
(`f1197-codeowners`). It tightens what "is caught" means in the pull request check
([ADR 1168](1168-f1195-registration-the-pull-request-check.md)).

Size (agent): done; 0; 0; 1; 16893

## Measured before the design

`push_main.verify_patch` asks only that the command fails. Recorded output of 281 different patches (one hosted run and the landings
kept on the lead's disk) says why each last failed: 264 cargo and 7 script and 4 Studio commands print a failed test; 1 failed because
its file could not be imported (`scripts/test_gate_selection_f1186.mutation.patch`; F-1405 installs the module); for 5 the log
kept no output. No compile error and no missing target was found. That the failed test is the *named* one was not compared. The
other tracked patches have no record at hand.

## Design

`push_main.verify_patch` gets a parameter `judge`; without it, it works as before, so `push_main.py` itself and its tests are
unchanged. `pr_check.py mutations`, which the pull request and the weekly run use, passes `caught_by`:

- `cargo test`: the output's last lists "failures:" name the failed tests. One of them must hold a name filter of the command
  (equal it with `--exact`); without a filter any failed test of the binary counts. Otherwise the patch is red, with the reason: the build
  failed, no such target, no test ran, another test failed (named), or the program ended without a result.
- Other commands: a failed test in the output counts: `FAIL:` or `ERROR:` with a test of unittest, but not its stand-in for a file that
  cannot be loaded (`_FailedTest`), or Playwright's list of failed tests. Without one, the command is run again with the patch removed and must pass.
- A patch that is meant to stop the build says so in its second line, `# stops-the-build: <text>`; then the output must hold that text.

## Checks (rule 14)

The new tests are in `scripts/test_caught_by_f1406.py` and start no cargo; they run in the self-test job.

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| R0 | the first commit after the base holds the brief and this file alone | as stated | rule 1 | as stated | exact | code verification |
| J1 | outputs of cargo: the named test failed; with a filter by part of the name, with `--exact`, without a filter | caught | the brief | as stated | exact | code verification |
| J2 | outputs of cargo: compile error, no such target, 0 tests run, another test failed, abnormal end | red, each with its reason | the brief | as stated | exact | code verification |
| J3 | `stops-the-build` with its text in the output; without it | caught; red | the brief | as stated | exact | code verification |
| J4 | real unittest runs in a scratch repository: a failed test; a file that cannot be imported, with the patch only and always | caught; caught; red | the brief | as stated | exact | code verification |
| J5 | Playwright's output with a failed test; a failed build that also fails without the patch | caught; red | the brief | as stated | exact | code verification |
| J6 | `verify_patch` without `judge`; the patch is removed before the second run | as before; yes | this design | as stated | exact | code verification |
| G1 | the judge on the 276 recorded outputs that are not empty | the 275 with a failed test accepted, the import error not; each difference named | the measurement above | 275 and 1 | exact | solution verification |
| Q1 | `git apply --check` of every tracked patch; `process_report.py --check` | none refused; no failure | rules 7, 16 | pass | exact | code verification |

Mutations: X1, committed: a failed test that is not the named one counts (J2). X2, committed: the second run is not asked for (J4).

## Decision rule

Done if every row is met. Partial if G1 shows a committed patch that its test did not catch: it is named, and changing it is for the
maintainer. Todo if an existing test on main forbids the design.

## Not covered

Patches without a recorded output: the first weekly run (F-1405) judges each by the new rule and names those it refuses.

## Amendment 1 (2026-12-24, before any test run): an error of a script test asks for the second run

Of unittest's output only `FAIL:`, a refused assertion, counts by itself. `ERROR:` does not, whatever test it names: a missing module or
tool gives it with and without the patch, which is the fault this item is about. The command is then run again without the patch and
must pass. This is stricter than the design above; J4 gains the case of a test that errors with the patch only (caught). The file
`scripts/test_pr_check_shards_f1401.py`, not on main yet, plants a command that always fails and calls it caught; its command now fails with
the patch only.

## Addendum 1: results (2026-12-24)

J1 to J6 and the two mutations have not run on this machine; they run in the pull request's own checks, which must be green before
it merges.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| R0 | as stated | the first commit holds the two files alone | yes |
| J1 to J6 | as stated | open: the pull request's self-test job | open |
| G1 | 275 accepted, 1 not | 275 accepted, for each cargo patch by the named test; `scripts/test_gate_selection_f1186.mutation.patch` refused, its test file could not be imported | yes |
| Q1 | none refused; no failure | none refused; 0 failures | yes |

No existing test on main had to change. `scripts/test_push_main.py` (`test_verify_requires_failure_and_always_reverts`) counts any
failure without output as caught, so `push_main.py --run` keeps the old rule; only `pr_check.py` applies the new one.

Actual size: done; 0; 0; 1; 16893. Decision by the rule: done when the pull request's checks have run green.

### For the lead: roadmap entries

> F-1406, status done. ADR 1518, 2026-12-24, done: in pull requests and the weekly run a planted fault counts as caught only when its own test failed. For cargo the output must name that test; a build error, a missing target or another failed test is red with the reason. Other commands must name a failed test or pass without the patch. Of 276 recorded outputs one is refused (test_gate_selection_f1186, a missing Python module, installed by F-1405).

## Amendment 2 (2026-12-24): the branch now starts from F-1407

The lead asked for F-1406 before F-1197. Both commits were moved, before they were pushed, from be39078d5 to 0d9821724
(`f1407-applicable-checks`). There `docs/process/agent-rules.md` is version 7 and the reading list has 16039 bytes, not 16893;
version 8 comes with F-1197. No check or limit changes.

## Amendment 3 (2026-12-24): a known limit, and the weekly run on a red main

**Known limit.** For scripts and the Studio a failed test in the output counts, and the command is not run again. A test that
fails without the patch too therefore makes its patch count as caught; the same holds for a cargo test. In a pull request the
self-test job, the Studio job or the job `tests` shows such a test red. The Studio job is not a required check, so for a Studio patch
somebody has to look. It happened on 2026-12-24 in the first run of pull request 75: three patches were reported caught while their test files were red without them.

The weekly run has no such job beside it. Its plan job now reads the last finished run of `ci.yml` and of `gate.yml` on main and, when
one is not green or cannot be read, says on the run's page that a patch whose test is red there is not verified. It needs the
permission `actions: read`, for that job alone.

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| J7 | the text of `mutations-weekly.yml` | the step and its permission are in the plan job | the lead's order of 2026-12-24 | as stated | exact | code verification |

The step itself first runs when the workflow is on main.

## Amendment 4 (2026-12-24): programs beside the tested one, found in the first run of pull request 60

Shard 6 of run 51606583816 refused `cancel_f1281.mutation.patch`: the test program ended without a result. The cause is not the
planted fault. The tests of rcfd-mcp and rcfd-runner start `rcfd` and `rcfd-runner` from the folder of the tested program, and
`cargo test -p rcfd-mcp` builds only that program. On a hosted runner they were missing; the test's assertion failed, its guard
asserted the same while the test unwound, and the program was ended.

In the same shard 7 more patches were counted as caught by exactly that missing program, with the named test failing:
`adopt_f288`, `adopt_f288_f968`, `canvas_process_f978`, `case_revisions_f1034`, `design_build_parameter_f1292`, `design_journal_f274`,
`design_rules_f1334`. The rule of this item cannot see it: the right test failed, for the wrong reason.

So `pr_check.py` now builds `rcfd`, `rcfd-runner` and `rcfd-mcp` before the command of a patch that tests rcfd-mcp or rcfd-runner, in the
same target folder and with the patch applied; when that build fails, its output is judged as the command's.

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| J8 | the build comes first for these two crates and no other, in the command's target folder; its failure ends the patch | as stated | this amendment | as stated | exact | code verification |
| G2 | one hosted run of the patches of these two crates whose tests need the programs | each caught by its named test, no output with "missing" programs | the brief's goal | not known | n.a. | code verification |

## Addendum 2 (2026-12-24): the hosted run of amendment 4

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| G2 | each caught by its named test, no missing program | run 51617712802, 38 patches of rcfd-mcp and rcfd-runner: 38 caught, no output names a missing program; each panic was read and shows the planted fault | yes |
| J8 | as stated | runs with the next self-test job | open |

Among the 38 are `cancel_f1281`, which now fails by name, and the 7 patches listed in amendment 4. One of the 38 was a copy of
`export_view_f1006_u3.mutation.patch` with `replace('\\', "/")`: the patch on main has one backslash there and never compiled. With the
second one the test fails as it should. The file on main changes only on the maintainer's word.

## Amendment 5 (2026-12-24): a program that an earlier test left running

In run 51643680864 (pull request 60) `cancel_headless_f1304` counted as not caught with "no test ran": cargo could not replace
`rcfd.exe` ("failed to remove file", os error 5). The patch before it, `cancel_f1281`, makes its test fail, and a run which that test
had started still used the program. In run 51617712802 the same two patches passed one after the other, so it depends on the time.

`pr_check.py` now runs a patch's build or test again when cargo says that it cannot replace such a file: after 15, 30, 60, 120
and 120 s. No program is stopped, and no other failure is repeated. If the file is still held after that, the patch counts as not
caught, as before. The self-test is `scripts/test_pr_check_held_f1406.py`, its planted fault the patch beside it (no waiting).

Addendum to amendment 5 (2026-12-25): in pull request 94 (run 51658853685) the waiting was needed and `cancel_headless_f1304` was caught,
but the file was free only after the fourth of five waits. The last two waits are 240 s each now, 705 s in all.
