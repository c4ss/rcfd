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

## Addendum 1: results on the reports (2026-12-20)

Written by Fable 5.2 (`claude-fable-5-2`). The hosted rows C4w and C4l are not in this addendum: the branch
`gate/f1240-skip-check-real-report` was pushed at 969f9eeeb (the registration) and `ci.yml` dispatched on it, run
50623915020, still running when this was written. They, the decision and the roadmap entries go in a later addendum.

Local Node v22.19.0 (the job's). The reports, each a `playwright-results.json` of a hosted job, 999 tests each:
L1 run 50516826428 ubuntu-24.04 at d265e05c0 (970 passed, 2 failed); L2 run 50376993702 ubuntu-24.04 at 51ed74d30
(971 passed, 4 failed); W1 run 50376993702 windows-latest at 51ed74d30 (976 passed, 1 failed,
`e2e/canvas-f1151.spec.ts:193`). W2, the local full run, was not made: 1.4 GB of memory available when it would have
started, and 1.6 GB later, against the registered 8 GB. No local full run was made at all.

| Row | Limit | Measured | Met |
|---|---|---|---|
| C0 | script and both `env` values byte-equal at 3d8c69bb9 and at the head | equal (1872 bytes of script) | yes |
| C1w | exit 0, `<n> tests in the report, 0 skipped and not in the registered list`, n > 900 | W1: exit 0, n = 999, output below. The run had one failed test, in a file that is not serial, so nothing after it was left unrun | yes, on a report of a run with one failure; a report of a run with none: not obtained |
| C1l | the same | L1: exit 1, 7 refused; L2: exit 1, 4 refused; every refused test of class D | no |
| C2 | every skip classed; the sum equals the report's count; the script's refused set equals D + U | W1 22 = 8 A + 1 P + 13 R; L1 27 = 8 A + 12 R + 7 D; L2 24 = 8 A + 12 R + 4 D; U = 0 in all three; refused set equal to D + U in all three; D equals the job logs' "7 did not run" and "4 did not run" | yes |
| C3 | exit 1 and the line `skipped: e2e/f1240-added.spec.ts:1` | W1 unchanged plus the one skip: exit 1, the line present, `1000 tests in the report, 1 skipped and not in the registered list`. L1 and L2 with class D removed (exit 0, 992 and 995 tests) plus the one skip: exit 1, the line present. L1 and L2 unchanged plus the one skip: exit 1, 8 and 5 `skipped:` lines against 7 and 4 | yes |
| C5 | this ADR and the proposal file only | this ADR only so far | yes so far |
| P1 | patches apply; process report exit 0 but for a generated file; `docs_site` | 348 of 350 tracked `*.mutation.patch` apply; two do not, at the base as well (this branch changes no file they touch): `apps/studio-web/tests/e2e/canvas-f1150.spec.mutation.patch` (Canvas.tsx:360) and `crates/rcfd-fv/tests/overset_fingerprints_adr0748.mutation.patch` (overset.rs:2026). `process_report.py --check`: one failure, `docs/adr/index.md` not current (the lead's). `docs_site`: not run (memory, the 8 GB rule) | no for the two patches, which are other items'; else yes |

N2: the added skip with the reason `ADR 9999: a record` gave exit 0 and its `skipped, registered record` line; with
`premise not met: x` exit 1; with `see ADR 0807` exit 1; a report with no test exit 1 (`0 tests in the report`). The
same on all three reports. M1 (no `|| bad.length > 0`): C3 gave exit 0, caught. M2 (the pattern without `^`): N2's
third case gave exit 0, caught.

### The script's output

W1 (exit 0):

```
999 tests in the report, 0 skipped and not in the registered list
skipped, premise not met: e2e/workspace-first-open.spec.ts:59 [electron] premise not met: no WebGPU adapter in this window’s GPU process (a machine without a GPU); the GPU process cannot be held (ADR 0818 amendment 3, ADR 0787)
skipped, registered record: unit/quiet-f995.spec.ts:110 [unit] ADR 1056: known miss, 15 files and 25 calls against 0
skipped, registered record: e2e/canvas-f986-a1.spec.ts:189 [electron] ADR 0859 amendment 2: the set-up of E7 whose samples can miss the last snapshot; see canvas-f986-a2.spec.ts
skipped, registered record: e2e/canvas-f986-a1.spec.ts:222 [electron] ADR 0859 amendment 2: the set-up of E7 whose samples can miss the last snapshot; see canvas-f986-a2.spec.ts
skipped, registered record: e2e/canvas-f986-a1.spec.ts:329 [electron] ADR 0859 amendment 2: the set-up of E7 whose samples can miss the last snapshot; see canvas-f986-a2.spec.ts
skipped, registered record: e2e/canvas-f986.spec.ts:184 [electron] ADR 0859 amendment 1: the defective set-up of the plot count (read_residuals over the size budget); see canvas-f986-a1.spec.ts
skipped, registered record: e2e/canvas-f986.spec.ts:217 [electron] ADR 0859 amendment 1: the defective set-up of the plot count (read_residuals over the size budget); see canvas-f986-a1.spec.ts
skipped, registered record: e2e/canvas-f986.spec.ts:324 [electron] ADR 0859 amendment 1: the defective set-up of the plot count (read_residuals over the size budget); see canvas-f986-a1.spec.ts
skipped, registered record: e2e/quiet-f1153.spec.ts:314 [electron] ADR 1058: known miss, E2 32 findings against 0
skipped, registered record: e2e/quiet-f1153.spec.ts:321 [electron] ADR 1058 amendment 1: the record of E2o, replaced by E2o_a1
skipped, registered record: e2e/quiet-f1153.spec.ts:329 [electron] ADR 1058: known miss, E2o_a1 9 findings against 0
skipped, registered record: e2e/quiet-f995.spec.ts:242 [electron] ADR 1056 amendment 1: the record of E0, replaced by E0a
skipped, registered record: e2e/quiet-f995.spec.ts:396 [electron] ADR 1056: known miss, E0a ink control 0.104, E1 21 findings, E2 33 findings, against the limits
skipped, registered record: e2e/reason-f273.spec.ts:235 [electron] ADR 0837 amendment 1: the defective set-up of A4 and A5; see reason-f273-a1.spec.ts
```

L1 (exit 1): the first line `999 tests in the report, 7 skipped and not in the registered list`; no premise line; 12
`skipped, registered record` lines, W1's 13 without `e2e/quiet-f995.spec.ts:396`; then

```
skipped: e2e/quiet-f995.spec.ts:396 [electron] E0a_E1_E2_known_miss (ADR 1056 amendment 1): the negative controls, the Studio views and the Canvas views
skipped: e2e/quiet-f995.spec.ts:406 [electron] E3 and E4 (ADR 1056 amendment 1): the exported pages, and the coverage
skipped: e2e/run-control.spec.ts:324 [electron] pause and resume by keyboard: the request shows within P2, then the runner holds and releases the solver
skipped: e2e/run-control.spec.ts:359 [electron] G7: a run started from the Studio goes on when the Studio is closed; the next start shows it running
skipped: e2e/run-control.spec.ts:372 [electron] stop, confirmed in words that name what is lost; Escape keeps it running; the solver stops cleanly
skipped: e2e/run-control.spec.ts:404 [electron] refused actions name the problem and the way out: an unavailable control, the main process, and the engine
skipped: e2e/run-control.spec.ts:456 [electron] no runner alive: a request the runner does not act on is marked after 3 s; Start the runner lets it act
```

L2 (exit 1): `999 tests in the report, 4 skipped and not in the registered list`, the same 12 record lines, then
`skipped:` for `e2e/quiet-f995.spec.ts:396` and `:406` and `e2e/run-control.spec.ts:404` and `:456`.

### Every skipped test, by name

Class: A in `STUDIO_ALLOWED_SKIPS`; P in `STUDIO_PREMISE_SKIPS` with the reason "premise not met:"; R the reason
begins with an ADR number; D did not run after a failed test of the same serial file (no skip annotation, no result
that started). The reason is the report's. "-" means the test ran in that report. Every test is of the project
`electron` but `unit/quiet-f995.spec.ts:110`, of `unit`.

| Test (`apps/studio-web/tests/`) | Reason in the report (start) | W1 | L1 | L2 |
|---|---|---|---|---|
| `e2e/canvas-f979.spec.ts:162`, `:175`, `:208`, `:244` | ADR 0807 amendment 1: the defective set-up of E1 (no factor) | A | A | A |
| `e2e/workspace.spec.ts:389` | ADR 0818: the record of the race of reading the line and the count apart | A | A | A |
| `e2e/provenance-f828.spec.ts:288` | ADR 0818 amendment 3: the record of the scan that counts the renderer fallback label | A | A | A |
| `e2e/canvas-f1146.spec.ts:177` | none (`test.skip(title, body)`) | A | A | A |
| `e2e/export-fonts-f994.spec.ts:253` | none (`test.skip(title, body)`) | A | A | A |
| `e2e/workspace-first-open.spec.ts:59` | premise not met: no WebGPU adapter in this window's GPU process | P | - | - |
| `unit/quiet-f995.spec.ts:110` | ADR 1056: known miss, 15 files and 25 calls against 0 | R | R | R |
| `e2e/canvas-f986.spec.ts:184`, `:217`, `:324` | ADR 0859 amendment 1: the defective set-up of the plot count | R | R | R |
| `e2e/canvas-f986-a1.spec.ts:189`, `:222`, `:329` | ADR 0859 amendment 2: the set-up of E7 whose samples can miss the last snapshot | R | R | R |
| `e2e/quiet-f1153.spec.ts:314` | ADR 1058: known miss, E2 32 findings against 0 | R | R | R |
| `e2e/quiet-f1153.spec.ts:321` | ADR 1058 amendment 1: the record of E2o, replaced by E2o_a1 | R | R | R |
| `e2e/quiet-f1153.spec.ts:329` | ADR 1058: known miss, E2o_a1 9 findings against 0 | R | R | R |
| `e2e/quiet-f995.spec.ts:242` | ADR 1056 amendment 1: the record of E0, replaced by E0a | R | R | R |
| `e2e/reason-f273.spec.ts:235` | ADR 0837 amendment 1: the defective set-up of A4 and A5 | R | R | R |
| `e2e/quiet-f995.spec.ts:396` | W1: ADR 1056: known miss, E0a ink control 0.104, E1 21 findings, E2 33 findings; L1, L2: none, not run after `:371` failed | R | D | D |
| `e2e/quiet-f995.spec.ts:406` | none, not run after `:371` failed | - | D | D |
| `e2e/run-control.spec.ts:324`, `:359`, `:372` | none, not run after `:268` failed | - | D | - |
| `e2e/run-control.spec.ts:404`, `:456` | none, not run after `:268` failed (L1), after `:372` failed (L2) | - | D | D |
| Sum | | 22 | 27 | 24 |

What the table says. On Windows every skip is in a registered class. On Linux the 20 skips made by code are the same
as on Windows less the premise test, which runs there (the job gives Linux a WebGPU adapter), and less
`quiet-f995.spec.ts:396`, which was not reached; no skip is unexpected. The step refused only tests that were never
run, which is what it is for; a Linux run with no failed test would have 21 skips (8 A, 13 R) and none refused.

The 15 skips of the Dependabot agent's report are the 13 of class R and the two A without a reason above (ADR 1235,
Addendum 1, the same `<file>:<line>`).

Deviations: W2 not made and `docs_site` not run (memory). Not run: nothing else of the registration but C4.

## Amendment 1: the strict limits of the rewritten acceptance (2026-12-20)

Written by Fable 5.2 (`claude-fable-5-2`), after the lead's commit 26257f6de was merged into this branch (the
acceptance of F-1240 rewritten and the brief's STRICT clause, the maintainer, 2026-12-20). **This is not an amendment
before any run.** The lead asked for one under that heading if no counted run had been made; the runs of Addendum 1
(commit ed7777f09) had been made and written down before his message was read, and hosted run 50623915020 had been
dispatched. So this text says which of the strict checks already have a known outcome and which are new, and it is
committed before any of the new ones is run. The limits below replace the weaker ones of the registration; none of
them is lower than the acceptance, and none is changed after this commit. By the acceptance's own rule a missed limit
makes the item partial; what Addendum 1 measured already makes it partial (S1 and S2 on ubuntu-24.04).

| Row | Check | Limit (the acceptance's) | Known before this text? | Kind |
|---|---|---|---|---|
| S1 | the script, byte for byte as in `ci.yml` (C0), on the JSON report of a hosted ubuntu-24.04 job and of a hosted windows-latest job | exit 0 on both, output quoted; 2 of 2; a local report does not count | yes: W1 exit 0, L1 and L2 exit 1 (Addendum 1). Not met on ubuntu-24.04. W1 is of a run with one failed test; a report of a run with no failed test is counted as not obtained | code verification |
| S2 | the table of every skipped test of both reports with file, line, project, reason and class | row count equal to the report's skipped count; classes allowed list, premise not met, ADR record only; 0 rows of any other class | yes: W1 22 of 22 in the three classes; L1 7 and L2 4 rows of class D ("did not run"), which is not one of the three. Not met on ubuntu-24.04 | code verification |
| S3a | negative, on the real report W1: one unlisted skip with no reason added | exit 1 and a `skipped:` line naming the test | yes (C3): met | code verification |
| S3b | negative, on W1: an unlisted skip whose reason only resembles an ADR number; two cases, `ADR 12` and `see ADR 1234` | exit 1 and the line naming the test, in 2 of 2 | in part: `see ADR 0807` gave exit 1 (N2). `ADR 12` is new | code verification |
| S3c | negative, on W1: an allowed-list entry whose test no longer exists. Two forms: the test removed from the report with the list unchanged; the list given one more entry `e2e/f1240-gone.spec.ts:1` with the report unchanged | exit 1 and a line naming the entry, in 2 of 2 | new. Expected from reading the script: exit 0 in both, since the script walks the report and never the list. If so it is a finding, reported and not fixed here | code verification |
| S3d | negative, on W1: the premise entry `e2e/workspace-first-open.spec.ts:59` with its reason replaced by `no WebGPU adapter` (not beginning with the premise text) | exit 1 and a `skipped:` line naming it | new (N2 used an unlisted file). Also run, as an observation with no limit: the same entry with the reason `ADR 0818: no adapter` | code verification |
| S4 | hosted run 50623915020 (dispatched on `gate/f1240-skip-check-real-report` at 969f9eeeb before this text), its first attempt: the step "no test skipped but the registered ones" of the `studio-web` job | conclusion success on windows-latest and on ubuntu-24.04, 2 of 2, on attempt 1. No re-run is made: the re-runs of the registration's design are withdrawn (the brief: a re-run counts as a failure). Earlier runs on main are named beside the result and are not counted | running; expected not met on ubuntu-24.04 (12 of 12 failures before) and uncertain on windows-latest (4 of 12 reached the step) | code verification |
| S5 | each of the 8 entries of `STUDIO_ALLOWED_SKIPS` and the 1 of `STUDIO_PREMISE_SKIPS` traced to an ADR file of `docs/adr/` that names the spec and registers the skip, with the commit that put it in the list | 9 of 9; an entry without one is reported | new as a check. Read so far: the commits (87ea95d5c, 88ce8fdfc, 3d8c69bb9, 14442f021), not the ADR files | code verification |

S3 on the Linux reports is run too and reported, but they exit 1 before anything is added, so only the presence of the
added line can be read there; the limit is on W1. C0, C5 and P1 stand as registered. The decision rule: done only if
S1 to S5, C0, C5 and P1 are all met; otherwise partial. If the step or its list needs a change, it is a proposed
commit of its own, listed for the maintainer, and the item is partial until decided.
