# ADR 1245: F-1240 registration: the step "no test skipped but the registered ones" on real Playwright reports

Status: **REGISTERED 2026-12-20, written before any code of F-1240 and before any run of its checks.** Before this text
nothing was changed, no report was downloaded and the step's script was not run; what was done is the reading below.
Results go in addenda at the end; nothing above them is changed after a run.

Written by Fable 5.2 (`claude-fable-5-2`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1240-skip-check-real-report.md` ([the brief](briefs/f1240-skip-check-real-report.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch
`f1240-skip-check-real-report`, base 4d11a634c. Item: F-1240. Scratch folder
`E:/projects/cfd/w49i-work/f1240-skip-check-real-report-scratch`.

Size (agent): partial; 1; 0; 0; 60000

## Why

The step of `.github/workflows/ci.yml`, job `studio-web`, that fails on a skipped test outside its lists was changed in
3d8c69bb9 (a skip whose reason begins "ADR NNNN" is a registered record; two specs added to `STUDIO_ALLOWED_SKIPS`).
The brief says it has been checked on a made-up report only. F-1240 asks for it on real reports of both systems, every
skip named, a negative check, and one hosted run per system in which the step ran and passed.

## What was read

AGENTS.md, the rules (version 7), the brief, the item F-1240 of `docs/roadmap.json`, ADR 1235 whole, the `studio-web`
job of `ci.yml` at the base, `apps/studio-web/playwright.config.ts` (one worker, no retry) and the head of
`apps/studio-web/docker/linux-test/run.mjs`. With `gh`, reading only: the jobs of the 12 CI runs made since 3d8c69bb9
(2026-12-18 10:07 UTC), the artifacts of the two newest runs on main, and the log of one Windows job.

What the reading gave, before any check:

- The report: the Playwright step sets `PLAYWRIGHT_JSON_OUTPUT_FILE=playwright-results.json` (in `apps/studio-web`)
  and the step reads that file. It is uploaded only by the step after it, `if: failure()`, as the artifact
  `studio-web-<os>-<sha>`, 14 days. So a report exists as an artifact only for a job that failed; the report of a job
  that passed is not kept, and what remains of it is the step's printed output in the job's log.
- `ci.yml` has `workflow_dispatch`. It differs between 3d8c69bb9 and the base by two lines outside this step
  (`git diff --stat`: 2 insertions, 2 deletions); C0 below checks that the step itself is the same.
- Windows, the 12 runs: the step ran and passed in 4 (runs 50275698882, 50294965806, 50314274875 and, on main at
  d265e05c0, 50516826428, job 155873095259); in the other 8 a Playwright test failed first and the step was skipped. The
  log of job 155873095259: `22 skipped`, `977 passed`, then the step's `999 tests in the report, 0 skipped and not in
  the registered list`, one `skipped, premise not met` line and 13 `skipped, registered record` lines.
- Linux, the 12 runs: the step was skipped in 12 of 12. `e2e/quiet-f995.spec.ts:371` failed in 12 of 12, with one to
  three others that vary (`runs.spec.ts:231` 7 times, `canvas-f1151.spec.ts:193` 4, `run-control.spec.ts:268` 3,
  `shell.spec.ts:36` 2, `canvas-f1150.spec.ts:167` 1, `run-control.spec.ts:372` 1). A failure in 12 of 12 is not
  something a re-run removes; it is F-1239's.
- The 15 skips the Dependabot agent reported are the 15 of ADR 1235's table (Addendum 1 there): 13 with a reason that
  begins with an ADR number, 2 with none (`e2e/canvas-f1146.spec.ts:177`, `e2e/export-fonts-f994.spec.ts:253`).
  3d8c69bb9 is option (b) of that ADR's question.
- The machine: 1.4 GB of memory available (93.6 GB installed) at the time of writing.

## Sources

No algorithm and no reference value. That Playwright's JSON reporter gives a test that did not run after a failure the
status `skipped` with no `skip` annotation is not taken from a document: C2 reads it from the reports themselves (the
job logs' "did not run" counts against the reports' skipped entries). No vendor document was read.

## Design

No file of the repository is changed but this ADR and the proposal file. In the scratch folder:

1. `extract.py` takes the `run:` block of the step from `.github/workflows/ci.yml` of the branch (the text between
   `node --input-type=module -e '` and the closing `'`), and the two `env` values of the step, unchanged.
2. The script is run with `node --input-type=module -e <that text>` in a folder holding the report as
   `playwright-results.json`, with the two variables set to the step's values, under Node 22 (the job's is 22.19.0;
   the local one is named in the addendum).
3. `classify.py` lists every test of status `skipped` in a report with file, line, project, title and skip reason, and
   gives it a class by the lists and the reason, written independently of the step's script: A allowed
   (`STUDIO_ALLOWED_SKIPS`), P premise not met, R ADR record, D did not run (no `skip` annotation, no result that
   started, in a report of a run with a failed test before it in the same serial file), U unexpected (any other).
4. `add_skip.py` copies a report and adds one spec `e2e/f1240-added.spec.ts:1` with one test of status `skipped`.

The reports. Hosted ones are preferred (the brief). L1: artifact of run 50516826428, ubuntu-24.04, d265e05c0. L2 and
W1: the two artifacts of run 50376993702 (ubuntu-24.04 and windows-latest, 51ed74d30). All three are of jobs in which
Playwright tests failed. A report of a run with no failure exists on neither system. W2: one local full run on this
machine (`npm test` with the json reporter added, engine built into the scratch target folder), made only if at least
8 GB of memory is available when it would start (a release link of the engine and the packaged suite; the brief: check
before each heavy step); otherwise not made and said so. No local Linux run: the container of `test:linux-docker` runs
in the WSL machine the brief says to leave.

The hosted run: the branch `gate/f1240-skip-check-real-report` pushed at this branch's head and `ci.yml` dispatched on
it once. A job whose Playwright step fails is re-run with `gh run rerun <id> --failed`, at most 5 times per system,
and on Linux only while an attempt's failures do not include `e2e/quiet-f995.spec.ts:371` (12 of 12 above): a re-run
cannot be expected to remove it. The branch is deleted from origin at the end.

## Checks

| Row | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| C0 | the extracted script and the two `env` values against `ci.yml` at 3d8c69bb9 and at the head | byte-equal at both | the brief, clause 1 ("unchanged") | equal | pass/fail | code verification |
| C1w | the script on a real Windows report | exit 0; first line `<n> tests in the report, 0 skipped and not in the registered list`, n > 900; output quoted | F-1240 acceptance | W1 (failed run): exit 1, naming only tests of class D; W2, if made and no test fails: exit 0, 999 tests, 1 premise line, 13 record lines | pass/fail | code verification |
| C1l | the script on a real Linux report | as C1w | F-1240 acceptance | L1, L2: exit 1, naming only tests of class D (7 and 4 by the logs' "did not run"); not met | pass/fail | code verification |
| C2 | the table of every skipped test of every report, with class | every one in A, P, R or D, or in U with its reason stated; A + P + R + D + U equals the report's count of skipped; the script's refused set equals D + U exactly | F-1240 acceptance | 22 on Windows (8 A, 1 P, 13 R); 20 on Linux (8 A, 12 R; `quiet-f995.spec.ts:396` among D there) plus D; U = 0 | pass/fail | code verification |
| C3 | negative: a report on which the script refuses nothing, with the one skip of `add_skip.py` added | exit 1, and the output has `skipped: e2e/f1240-added.spec.ts:1` | F-1240 acceptance | exit 1 | pass/fail | code verification |
| C4w | hosted, windows-latest: a `studio-web` job whose step "no test skipped but the registered ones" has conclusion success | at least one, in the dispatched run or its re-runs; run 50516826428 on main is named beside it | F-1240 acceptance | met (4 of 12 before; so about 1 in 3 per attempt) | pass/fail | code verification |
| C4l | the same on ubuntu-24.04 | at least one | F-1240 acceptance | not met: `quiet-f995.spec.ts:371` fails every run | pass/fail | code verification |
| C5 | `git diff --name-only 4d11a634c..<head>` | this ADR and `docs/roadmap/proposals/1245-F-1240.json` only | rule 3, the brief | as the limit | pass/fail | unchanged default output |
| P1 | `git apply --check` of every tracked `*.mutation.patch`; `python scripts/process_report.py --check`; `cargo test -p rcfd-cli --release --test docs_site` | all apply; exit 0, except a generated file that is only not current; passes | rule 7, the brief | as the limit | pass/fail | code verification |

C3's report: where no real report makes the script exit 0, C3 is run on a real report from which the class D entries
are removed (stated as such; the removal is of entries the run itself never executed), and again on the real report
unchanged, where the limit is one more `skipped:` line than before. No fmt or clippy: no crate is touched. P1's
`docs_site` is run only if memory allows a build (the 8 GB rule above); otherwise it is named as not run.

## Negative controls and mutations

- **N1** is C3.
- **N2**: the added skip with the reason `ADR 9999: a record` gives exit 0 and a `skipped, registered record` line;
  with the reason `premise not met: x` (its file not in `STUDIO_PREMISE_SKIPS`) gives exit 1; with the reason
  `see ADR 0807` (the number not at the start) gives exit 1. A report with no test gives exit 1.
- **M1** (scratch copy of the script): `|| bad.length > 0` removed; C3 must then exit 0, so C3 catches it.
- **M2** (scratch copy): the `ADR` pattern without its `^`; N2's third case must then exit 0.
- No mutation is committed as a `.mutation.patch`: there is no test file to put it beside, the script lives in a
  workflow, and a patch of a workflow step is not this item's to commit. Recorded as a deviation from rule 16, as in
  ADR 1235.

## Decision rule

Done if C0, C1w, C1l, C2, C3, C4w, C4l, C5 and P1 are all met. Partial if any of them is not, with the cause named.
A skip of class U is not fixed here: it is reported with its reason and a recommendation, and any change of the list
or of the step is a proposed commit of its own for the maintainer. Expected: partial, because the Linux job cannot
reach the step and no Linux report of a run without failures can exist until `quiet-f995.spec.ts:371` passes on
ubuntu-24.04 (F-1239).

## Not covered

Why the Linux tests fail (F-1239). Any edit of the step, of its two lists or of a spec. A local Linux run. Reports
older than the two newest runs on main. Whether a report of a passing job should be uploaded too, other than as a
recommendation.
