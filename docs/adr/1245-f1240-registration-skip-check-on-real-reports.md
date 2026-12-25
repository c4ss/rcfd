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

## Addendum 2: results against the strict limits (2026-12-20)

Written by Fable 5.2 (`claude-fable-5-2`). Hosted run 50623915020 (`ci.yml` dispatched on
`gate/f1240-skip-check-real-report` at 969f9eeeb) ended; one attempt, no re-run. Its two reports were downloaded and
the unchanged script run on them: W3 (windows-latest, job 156207487019) and L3 (ubuntu-24.04, job 156207487024). The
branch was deleted from origin afterwards.

| Row | Limit | Measured | Met |
|---|---|---|---|
| C0 | script and `env` byte-equal to `ci.yml` | equal at 3d8c69bb9 and at the head, 1872 bytes | yes |
| S1 | exit 0 on a hosted report of each system, 2 of 2 | windows-latest: W1 exit 0 (Addendum 1, output quoted there; a run with one failed test), W3 exit 1 (4 refused). ubuntu-24.04: L1, L2, L3 exit 1 (7, 4, 4 refused). No report of a run without a failed test exists on either system | **no** (1 of 2 at best, and that one from a run with a failure) |
| S2 | every skipped test in the table, three classes only | W1 22 of 22 in the three classes. W3 26 = 8 allowed + 1 premise + 13 record + 4 not run. L1 27 = 8 + 12 + 7 not run; L2 24 = 8 + 12 + 4; L3 24 = 8 + 12 + 4. No row unexpected; the rows outside the three classes are all tests not run after a failed test of their serial file | **no**, on ubuntu-24.04 and on W3 |
| S3a | unlisted skip with no reason: exit 1, named | W1: exit 1, `skipped: e2e/f1240-added.spec.ts:1 [electron] F-1240 added skip` | yes |
| S3b | reasons `ADR 12` and `see ADR 1234`: exit 1, named, 2 of 2 | W1: exit 1 and the same line, 2 of 2 | yes |
| S3c | an allowed entry whose test no longer exists: exit 1, named, 2 of 2 | W1 with `e2e/canvas-f1146.spec.ts:177` removed from the report: exit 0, `998 tests in the report, 0 skipped and not in the registered list`, nothing names it. W1 with the entry `e2e/f1240-gone.spec.ts:1` added to the list: exit 0, nothing names it. 0 of 2 | **no: a finding** |
| S3d | the premise entry with the reason `no WebGPU adapter`: exit 1, named | W1: exit 1, `skipped: e2e/workspace-first-open.spec.ts:59 [electron] no task over LONG_TASK_LIMIT_MS when the workspace first opens while the GPU process is busy` | yes |
| S4 | run 50623915020, attempt 1: the step's conclusion success on both systems | windows-latest: Playwright failed (4 failed, 4 did not run, 969 passed), the step skipped. ubuntu-24.04: Playwright failed (2 failed, 4 did not run, 973 passed), the step skipped. 0 of 2 | **no** |
| S5 | 9 of 9 list entries traced to an ADR | 9 of 9, the table below | yes |
| C5 | `git diff --name-only 4d11a634c..<head>`, less the merge of 26257f6de | this ADR and `docs/roadmap/proposals/1245-F-1240.json` | yes |
| P1 | as registered | as in Addendum 1: two mutation patches of other items do not apply, the index is not current, `docs_site` not run | as there |

The rows of W3 and L3 for S2. The skips made by code are those of Addendum 1's table, with the same file, line,
project, reason and class: W3 has W1's 22 (8 A, 1 P, 13 R); L3 has L2's 20 (8 A, 12 R). The rest, all of the project
`electron`, with no reason in the report:

| Test (`apps/studio-web/tests/`) | Why skipped | W3 | L3 |
|---|---|---|---|
| `e2e/runner-lifetime.spec.ts:259`, `:277`, `:312`, `:346` | not run after `:240` failed | D | - |
| `e2e/quiet-f995.spec.ts:396`, `:406` | not run after `:371` failed | - (`:396` is R there) | D |
| `e2e/run-control.spec.ts:404`, `:456` | not run after `:372` failed | - | D |

The script's output on W3 (exit 1): `999 tests in the report, 4 skipped and not in the registered list`, W1's premise
line and 13 record lines, then `skipped:` for the four of `runner-lifetime.spec.ts`. On L3 (exit 1): the same first
line, 12 record lines, then `skipped:` for `e2e/quiet-f995.spec.ts:396`, `:406` and `e2e/run-control.spec.ts:404`,
`:456`.

The failed tests of run 50623915020. windows-latest: `e2e/canvas-f1150.spec.ts:167`, `e2e/canvas-f1151.spec.ts:193`,
`e2e/responsiveness.spec.ts:260`, `e2e/runner-lifetime.spec.ts:240`. ubuntu-24.04: `e2e/quiet-f995.spec.ts:371`,
`e2e/run-control.spec.ts:372`. They are F-1239's.

S4 beside the count, not counted: the step ran and passed on attempt 1 on windows-latest in 4 of the 12 CI runs made
between 3d8c69bb9 and this item (runs 50275698882, 50294965806, 50314274875, and 50516826428 on main at d265e05c0, job
155873095259: `999 tests in the report, 0 skipped and not in the registered list`, 1 premise line, 13 record lines). On
ubuntu-24.04 it has not run once since 3d8c69bb9: `e2e/quiet-f995.spec.ts:371` failed in 13 of 13 jobs.

S3d, the observation with no limit: the premise entry with the reason `ADR 0818: no adapter` gives exit 0 and a
`skipped, registered record` line. Any skip whose reason begins with an ADR number passes, also a conditional one;
that is the rule of 3d8c69bb9. No conditional skip of `apps/studio-web/tests` has such a reason today (searched).

### S5: where each list entry comes from

| Entry | Registered by | Put in the list by |
|---|---|---|
| `e2e/canvas-f979.spec.ts:162`, `:175`, `:208`, `:244` | ADR 0807 amendment 1 (the defective set-up of E1), the reason of the skip in the spec | 87ea95d5c, F-823, ADR 0818 |
| `e2e/workspace.spec.ts:389` | ADR 0818 (the record of the Follow live race) | 87ea95d5c |
| `e2e/provenance-f828.spec.ts:288` | ADR 0818 amendment 3 | 88ce8fdfc |
| `e2e/canvas-f1146.spec.ts:177` | ADR 1043 amendment 2 (the comment above the test; the skip has no reason) | 3d8c69bb9, on ADR 1235 question 1 option (b) |
| `e2e/export-fonts-f994.spec.ts:253` | ADR 1037 amendment 2 (the comment above the test; the skip has no reason) | 3d8c69bb9, the same |
| `e2e/workspace-first-open.spec.ts:59` (premise) | ADR 0818 amendment 3 | 88ce8fdfc |

None is without an ADR. One thing is missing from the records: the maintainer's answer of 2026-12-18 to ADR 1235
question 1 is written only in the message of 3d8c69bb9; ADR 1235 has no "Answers of the maintainer".

### Proposed commits for the maintainer

Neither is on this branch; both are on the local branch `f1240-proposed-ci` (this branch's 2b4182a47 plus the two),
so that a merge of this item changes no workflow. Neither was run on a hosted runner.

1. 2208a400c, the step: it fails, naming the entry, when an entry of `STUDIO_ALLOWED_SKIPS` is not a skipped test of
   the report or an entry of `STUDIO_PREMISE_SKIPS` is not a test of it. Reason: S3c. The lists are by
   `<file>:<line>`; an entry left behind allows whatever test later stands at that line. With it: W1 exit 0 as before,
   both forms of S3c exit 1 with `listed, but no such skipped test in the report: <entry>`, every other check here
   unchanged on W1, L1 and L2.
2. 6ac861c7e, the upload step: `if: ${{ !cancelled() }}` in place of `if: failure()`. Reason: S1. The report of a job
   that passed is not kept, so the script can never be shown on the report of a run without a failed test.

## Open questions for the maintainer

1. Take proposed commit 1 (the step refuses a list entry that names no test)? Options: (a) take it; (b) leave the step
   and check the lists by hand at each merge that moves a listed spec. Recommendation: (a).
2. Take proposed commit 2 (keep the report of a passing job)? Options: (a) take it, about 2 MB per job for 14 days;
   (b) leave it, and accept the step's printed lines in the log as the evidence. Recommendation: (a).

Decision by the registered rule: **partial**. Not met: S1 and S2 on ubuntu-24.04, S3c, S4 on both systems. Deviations:
the registration's runs were made before the strict limits (Amendment 1 says so); no local full run and no `docs_site`
(1.4 to 1.6 GB of memory available against the registered 8 GB); no mutation patch committed (registered).

Size (actual): partial; 1; 0; 2; 75000

### For the lead: roadmap entries

Status: partial.

> ADR 1245, 2026-12-20, partial: the unchanged script of the step exits 0 on the report of a hosted windows-latest job (999 tests, 22 skipped: 8 allowed, 1 premise, 13 ADR records; a run with one failed test) and exits 1 on three hosted ubuntu-24.04 reports and a second Windows one, refusing only tests that did not run after a failure; an unlisted skip, a reason that only resembles an ADR number and a premise entry with another reason are refused, a list entry whose test is gone is not (finding, proposed commit 2208a400c); 9 of 9 list entries are traced to an ADR; in the dispatched run 50623915020 the step was reached on neither system (Playwright failed on both).

> Missing: a hosted run per system whose Playwright step passes on the first attempt so that the step runs (ubuntu-24.04: quiet-f995.spec.ts:371 fails in 13 of 13 jobs, F-1239); the script's exit 0 on a hosted ubuntu-24.04 report and on a report of a run without a failed test, which needs the report kept from a passing job (proposed commit 6ac861c7e); the maintainer's decision on proposed commit 2208a400c (the step does not refuse a list entry that names no test).

No follow-up item: what is missing waits on F-1239 and on the two answers.

## Addendum 3 (2026-12-25): registration of the checks on the corrected step

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the lead's task of 2026-12-25, under
[the rules](../process/agent-rules.md), version 8. Committed before any check below is run. Base: main at 822c7a85e.
Every limit is one of the acceptance of F-1240; none is changed.

### Who decided questions 1 and 2

Both are answered, and the answer is on record in another file: ADR 1235, "Answers of the maintainer", 2026-12-20, says
that "the two changes proposed by ADR 1245 (F-1240) are taken", and names 2208a400c and 6ac861c7e. That text came with
commit fe5aa1ac3 (2026-12-20 15:36 UTC), two minutes after the merge of the two commits into batch 12 (285208e02); the
batch came to main with b0315c96d. This ADR did not point there, so the gap of F-1240 says that it records no answer.
Git shows no other record. The two commits still carry the word PROPOSED in their titles.

### What is known before the run

CI run 51731589224 (push to main at b9fa0f9fc, 2026-12-25) is green. Its two `studio-web` jobs are at attempt 1, and in
both the Playwright step and the step "no test skipped but the registered ones" have the conclusion success: jobs
159922460264 (ubuntu-24.04) and 159922460137 (windows-latest). The reports' own counts were read: 1105 passed, 22
skipped, 0 failed, 0 flaky on ubuntu-24.04; 1099, 28, 0 and 0 on windows-latest. So T1 and T4 are expected to be met.
The names and reasons of the skips, and all of T3, were not read or run before this text.

The reports are U (ubuntu-24.04) and W (windows-latest), `playwright-results.json` of the two artifacts of that run
(kept until 2027-01-01). SHA-256: U b20487961728164691e5fd7104478102762e025e71d6f4a4b489b509a81a7ce6, W
820f1e2ae50a1ebba3d68420f4e814dca681af800cacff23f42aca5c1b8703da.

### Checks

They run in one hosted job on a gate branch that is never merged: it downloads the two artifacts, cuts the script and
the two lists out of `ci.yml`, and runs the script under Node 22.19.0. The classes are given by a script of its own, as
in the design above; "did not run" is a class outside the three.

| Row | Check | Limit (the acceptance's) | Estimate | Kind |
|---|---|---|---|---|
| T0 | script and both lists in `ci.yml` at b9fa0f9fc, at 2208a400c and at the base; SHA-256 of both reports | byte-equal in all three; as above | met | code verification |
| T1 | clause 1: the script on U and on W | exit 0, 2 of 2, output quoted | met | code verification |
| T2 | clause 2: the table of every skipped test of U and W with file, line, project, reason, class | rows equal to the report's skipped count (22 and 28); classes allowed list, premise not met and ADR record only; 0 others | met | code verification |
| T3a | clause 3: one unlisted skip with no reason | exit 1 and a line naming it, on U and W | met | code verification |
| T3b | the same with a reason that only resembles an ADR number: `ADR 12`, `see ADR 1234` | exit 1 and a line naming it, 4 of 4 | met | code verification |
| T3c | S3c again, on the corrected step: the listed `e2e/canvas-f1146.spec.ts:177` taken out of the report; the list given the entry `e2e/f1240-gone.spec.ts:1` | exit 1 and a line naming the entry, 4 of 4 | met | code verification |
| T3d | the premise entry `e2e/workspace-first-open.spec.ts:59` skipped with the reason `no WebGPU adapter` | exit 1 and a line naming it, on U and W | met | code verification |
| T4 | clause 4: the step in run 51731589224 | conclusion success, attempt 1, on both systems | met | code verification |
| T5 | clause 5: the 9 entries against the table S5 of Addendum 2 | the same 9 entries; the ADR named there names the spec file, 9 of 9 | met | code verification |
| T6 | `process_report.py --check`; `roadmap_proposals.py check`; the diff of the branch | pass; pass; this ADR, the proposal and the index only | met | unchanged default output |

Controls of the checks: with `|| bad.length > 0` taken out of the script T3a must give exit 0; with
`|| stale.length > 0` taken out T3c must give exit 0 in both forms. A control that does not is a miss. No mutation patch
is committed, for the reason registered above. Observations with no limit: a listed test that passes instead of being
skipped; the premise entry taken out of the report; T1 on the reports of the newer green run 51749262270.

Decision: **done** if T0 to T6 and the controls are met, otherwise partial with the miss named. How S3c's miss of
2026-12-20 is read: it was measured on the step before 2208a400c; the acceptance leaves the item partial until the
needed change is decided, and it is decided. The miss stays on record in Addendum 2.

Not covered: whether a reason that begins with an ADR number is true; the later runs of main; F-1239.


## Addendum 4 (2026-12-25): results on the corrected step

Written by Claude Opus 5.6 (`claude-opus-5-6`). One hosted run, 51767506865 (ubuntu-24.04, Node 22.19.0), on a gate
branch at the registration commit; the branch is deleted. It was run once and nothing was changed after it.

| Row | Measured | Met |
|---|---|---|
| T0 | script (2627 bytes) and both lists equal at b9fa0f9fc, 2208a400c and 822c7a85e; both SHA-256 as registered | yes |
| T1 | exit 0 on U and on W, 1127 tests each, 0 refused; output below | yes, 2 of 2 |
| T2 | U 22 rows = 8 A + 14 R; W 28 rows = 8 A + 1 P + 19 R; the reports count 22 and 28; no other class | yes |
| T3a | exit 1, `skipped: e2e/f1240-added.spec.ts:1 [electron] F-1240 added skip`, on U and W | yes, 2 of 2 |
| T3b | exit 1 and the same line, both reasons, on U and W | yes, 4 of 4 |
| T3c | exit 1, on U and W: `listed, but no such skipped test in the report: e2e/canvas-f1146.spec.ts:177`, and the same line with `e2e/f1240-gone.spec.ts:1` | yes, 4 of 4 |
| T3d | exit 1 and a `skipped: e2e/workspace-first-open.spec.ts:59` line, on U and W | yes, 2 of 2 |
| T4 | jobs 159922460264 and 159922460137: attempt 1, the Playwright step and this step both success | yes, 2 of 2 |
| T5 | the same 9 entries; the ADR of each names its spec | yes, 9 of 9 |
| T6 | `process_report.py --check` and `roadmap_proposals.py check` pass; the branch changes this ADR, the proposal and the index | yes |

Controls: without `|| bad.length > 0` T3a gives exit 0, without `|| stale.length > 0` both forms of T3c give exit 0, on
U and on W. Observations: a listed test that passes, and a premise entry whose test is gone, are each refused with exit 1
and named. On the reports of the newer green run 51749262270 (71d818522, 1131 tests, 22 and 28 skipped) the script
gives exit 0 on both systems.

### The script's output

U, ubuntu-24.04 (exit 0):

```
1127 tests in the report, 0 skipped and not in the registered list
skipped, registered record: unit/quiet-f995.spec.ts:110 [unit] ADR 1056: known miss, 15 files and 25 calls against 0
skipped, registered record: e2e/canvas-f986-a1.spec.ts:189 [electron] ADR 0859 amendment 2: the set-up of E7 whose samples can miss the last snapshot; see canvas-f986-a2.spec.ts
skipped, registered record: e2e/canvas-f986-a1.spec.ts:222 [electron] ADR 0859 amendment 2: the set-up of E7 whose samples can miss the last snapshot; see canvas-f986-a2.spec.ts
skipped, registered record: e2e/canvas-f986-a1.spec.ts:329 [electron] ADR 0859 amendment 2: the set-up of E7 whose samples can miss the last snapshot; see canvas-f986-a2.spec.ts
skipped, registered record: e2e/canvas-f986.spec.ts:184 [electron] ADR 0859 amendment 1: the defective set-up of the plot count (read_residuals over the size budget); see canvas-f986-a1.spec.ts
skipped, registered record: e2e/canvas-f986.spec.ts:217 [electron] ADR 0859 amendment 1: the defective set-up of the plot count (read_residuals over the size budget); see canvas-f986-a1.spec.ts
skipped, registered record: e2e/canvas-f986.spec.ts:324 [electron] ADR 0859 amendment 1: the defective set-up of the plot count (read_residuals over the size budget); see canvas-f986-a1.spec.ts
skipped, registered record: e2e/close-question-f1385.spec.ts:437 [electron] ADR 1485: it opens a dialog on the screen; run with RCFD_TEST_SYSTEM_DIALOG=1
skipped, registered record: e2e/quiet-f1153.spec.ts:314 [electron] ADR 1058: known miss, E2 32 findings against 0
skipped, registered record: e2e/quiet-f1153.spec.ts:321 [electron] ADR 1058 amendment 1: the record of E2o, replaced by E2o_a1
skipped, registered record: e2e/quiet-f1153.spec.ts:329 [electron] ADR 1058: known miss, E2o_a1 9 findings against 0
skipped, registered record: e2e/quiet-f995.spec.ts:244 [electron] ADR 1056 amendment 1: the record of E0, replaced by E0a
skipped, registered record: e2e/quiet-f995.spec.ts:398 [electron] ADR 1056: known miss, E0a ink control 0.104, E1 21 findings, E2 33 findings, against the limits
skipped, registered record: e2e/reason-f273.spec.ts:235 [electron] ADR 0837 amendment 1: the defective set-up of A4 and A5; see reason-f273-a1.spec.ts
```

W, windows-latest (exit 0):

```
1127 tests in the report, 0 skipped and not in the registered list
skipped, premise not met: e2e/workspace-first-open.spec.ts:59 [electron] premise not met: no WebGPU adapter in this window’s GPU process (a machine without a GPU); the GPU process cannot be held (ADR 0818 amendment 3, ADR 0787)
skipped, registered record: unit/core-dump-f1402.spec.ts:45 [unit] ADR 1514: only Linux has /proc and is asked
skipped, registered record: unit/quiet-f995.spec.ts:110 [unit] ADR 1056: known miss, 15 files and 25 calls against 0
skipped, registered record: e2e/canvas-f986-a1.spec.ts:189 [electron] ADR 0859 amendment 2: the set-up of E7 whose samples can miss the last snapshot; see canvas-f986-a2.spec.ts
skipped, registered record: e2e/canvas-f986-a1.spec.ts:222 [electron] ADR 0859 amendment 2: the set-up of E7 whose samples can miss the last snapshot; see canvas-f986-a2.spec.ts
skipped, registered record: e2e/canvas-f986-a1.spec.ts:329 [electron] ADR 0859 amendment 2: the set-up of E7 whose samples can miss the last snapshot; see canvas-f986-a2.spec.ts
skipped, registered record: e2e/canvas-f986.spec.ts:184 [electron] ADR 0859 amendment 1: the defective set-up of the plot count (read_residuals over the size budget); see canvas-f986-a1.spec.ts
skipped, registered record: e2e/canvas-f986.spec.ts:217 [electron] ADR 0859 amendment 1: the defective set-up of the plot count (read_residuals over the size budget); see canvas-f986-a1.spec.ts
skipped, registered record: e2e/canvas-f986.spec.ts:324 [electron] ADR 0859 amendment 1: the defective set-up of the plot count (read_residuals over the size budget); see canvas-f986-a1.spec.ts
skipped, registered record: e2e/close-question-f1385.spec.ts:437 [electron] ADR 1485: it opens a dialog on the screen; run with RCFD_TEST_SYSTEM_DIALOG=1
skipped, registered record: e2e/crash-notice-f1402.spec.ts:172 [electron] ADR 1514: this system writes no core dump that holds a crashed process
skipped, registered record: e2e/crash-notice-f1402.spec.ts:194 [electron] ADR 1514: this system writes no core dump that holds a crashed process
skipped, registered record: e2e/crash-notice-f1402.spec.ts:217 [electron] ADR 1514: this system writes no core dump that holds a crashed process
skipped, registered record: e2e/crash-notice-f1402.spec.ts:245 [electron] ADR 1514: a process is held by SIGSTOP, which this system has not
skipped, registered record: e2e/quiet-f1153.spec.ts:314 [electron] ADR 1058: known miss, E2 32 findings against 0
skipped, registered record: e2e/quiet-f1153.spec.ts:321 [electron] ADR 1058 amendment 1: the record of E2o, replaced by E2o_a1
skipped, registered record: e2e/quiet-f1153.spec.ts:329 [electron] ADR 1058: known miss, E2o_a1 9 findings against 0
skipped, registered record: e2e/quiet-f995.spec.ts:244 [electron] ADR 1056 amendment 1: the record of E0, replaced by E0a
skipped, registered record: e2e/quiet-f995.spec.ts:398 [electron] ADR 1056: known miss, E0a ink control 0.104, E1 21 findings, E2 33 findings, against the limits
skipped, registered record: e2e/reason-f273.spec.ts:235 [electron] ADR 0837 amendment 1: the defective set-up of A4 and A5; see reason-f273-a1.spec.ts
```

### Every skipped test of both reports

Under `apps/studio-web/tests/`. A: allowed list. P: premise not met. R: ADR record. "-": the test ran in that report.

| Test | Project | Reason in the report | U | W |
|---|---|---|---|---|
| `e2e/canvas-f1146.spec.ts:177` | electron | none given (ADR 1043 amendment 2) | A | A |
| `e2e/canvas-f979.spec.ts:162` | electron | ADR 0807 amendment 1: the defective set-up of E1 (no factor); see canvas-f979-a1.spec.ts | A | A |
| `e2e/canvas-f979.spec.ts:175` | electron | ADR 0807 amendment 1: the defective set-up of E1 (no factor); see canvas-f979-a1.spec.ts | A | A |
| `e2e/canvas-f979.spec.ts:208` | electron | ADR 0807 amendment 1: the defective set-up of E1 (no factor); see canvas-f979-a1.spec.ts | A | A |
| `e2e/canvas-f979.spec.ts:244` | electron | ADR 0807 amendment 1: the defective set-up of E1 (no factor); see canvas-f979-a1.spec.ts | A | A |
| `e2e/canvas-f986-a1.spec.ts:189` | electron | ADR 0859 amendment 2: the set-up of E7 whose samples can miss the last snapshot; see canvas-f986-a2.spec.ts | R | R |
| `e2e/canvas-f986-a1.spec.ts:222` | electron | ADR 0859 amendment 2: the set-up of E7 whose samples can miss the last snapshot; see canvas-f986-a2.spec.ts | R | R |
| `e2e/canvas-f986-a1.spec.ts:329` | electron | ADR 0859 amendment 2: the set-up of E7 whose samples can miss the last snapshot; see canvas-f986-a2.spec.ts | R | R |
| `e2e/canvas-f986.spec.ts:184` | electron | ADR 0859 amendment 1: the defective set-up of the plot count (read_residuals over the size budget); see canvas-f986-a1.spec.ts | R | R |
| `e2e/canvas-f986.spec.ts:217` | electron | ADR 0859 amendment 1: the defective set-up of the plot count (read_residuals over the size budget); see canvas-f986-a1.spec.ts | R | R |
| `e2e/canvas-f986.spec.ts:324` | electron | ADR 0859 amendment 1: the defective set-up of the plot count (read_residuals over the size budget); see canvas-f986-a1.spec.ts | R | R |
| `e2e/close-question-f1385.spec.ts:437` | electron | ADR 1485: it opens a dialog on the screen; run with RCFD_TEST_SYSTEM_DIALOG=1 | R | R |
| `e2e/crash-notice-f1402.spec.ts:172` | electron | ADR 1514: this system writes no core dump that holds a crashed process | - | R |
| `e2e/crash-notice-f1402.spec.ts:194` | electron | ADR 1514: this system writes no core dump that holds a crashed process | - | R |
| `e2e/crash-notice-f1402.spec.ts:217` | electron | ADR 1514: this system writes no core dump that holds a crashed process | - | R |
| `e2e/crash-notice-f1402.spec.ts:245` | electron | ADR 1514: a process is held by SIGSTOP, which this system has not | - | R |
| `e2e/export-fonts-f994.spec.ts:253` | electron | none given (ADR 1037 amendment 2) | A | A |
| `e2e/provenance-f828.spec.ts:288` | electron | ADR 0818 amendment 3: the record of the scan that counts the renderer fallback label as a number; see the corrected test after it | A | A |
| `e2e/quiet-f1153.spec.ts:314` | electron | ADR 1058: known miss, E2 32 findings against 0 | R | R |
| `e2e/quiet-f1153.spec.ts:321` | electron | ADR 1058 amendment 1: the record of E2o, replaced by E2o_a1 | R | R |
| `e2e/quiet-f1153.spec.ts:329` | electron | ADR 1058: known miss, E2o_a1 9 findings against 0 | R | R |
| `e2e/quiet-f995.spec.ts:244` | electron | ADR 1056 amendment 1: the record of E0, replaced by E0a | R | R |
| `e2e/quiet-f995.spec.ts:398` | electron | ADR 1056: known miss, E0a ink control 0.104, E1 21 findings, E2 33 findings, against the limits | R | R |
| `e2e/reason-f273.spec.ts:235` | electron | ADR 0837 amendment 1: the defective set-up of A4 and A5; see reason-f273-a1.spec.ts | R | R |
| `e2e/workspace-first-open.spec.ts:59` | electron | premise not met: no WebGPU adapter in this window’s GPU process (a machine without a GPU); the GPU process cannot be held (ADR 0818 amendment 3, ADR 0787) | - | P |
| `e2e/workspace.spec.ts:389` | electron | ADR 0818: the record of the race of reading the line and the count apart; see the corrected test after it | A | A |
| `unit/core-dump-f1402.spec.ts:45` | unit | ADR 1514: only Linux has /proc and is asked | - | R |
| `unit/quiet-f995.spec.ts:110` | unit | ADR 1056: known miss, 15 files and 25 calls against 0 | R | R |
| Sum | | | 22 | 28 |

### Found besides

- Addendum 2 said that no conditional skip has a reason that begins with an ADR number. That is no longer so. Six tests
  of ADR 1514 and ADR 1485 skip by the system or by a variable, and count as records. Five of them run on
  ubuntu-24.04; `e2e/close-question-f1385.spec.ts:437` runs in neither job.
- Neither of those two ADRs names the spec files. ADR 1514 says that D1, D3 and D5 skip on Windows, and ADR 1485 says it
  of Q9; the skips of D4a (`crash-notice-f1402.spec.ts:217`) and of the time of one reading
  (`core-dump-f1402.spec.ts:45`) are not written in ADR 1514. The step reads only the form of a reason.

Clause 5 asks for an ADR for the entries of the allowed list only, so neither point touches a limit.

Deviation: no mutation patch is committed (registered). Existing tests, goldens and mutation patches edited: none.
`ci.yml` changed: no.

Size (actual): done; 1; 0; 0; about 150000

Decision by the registered rule: **done**. The misses of 2026-12-20 (S1, S2, S3c and S4) stay on record in Addendum 2;
they were measured on the step before 2208a400c and on runs with failed tests.

### Open questions for the maintainer

None. Questions 1 and 2 above were answered on 2026-12-20 (ADR 1235).

### For the lead: roadmap entries

> F-1240 is `done`: `docs/roadmap/proposals/1245-F-1240.json`, which replaces the applied proposal of 2026-12-20.
