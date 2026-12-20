# ADR 1235: CI main red registration: the script self-tests job's checkout, and the 15 skips of the Windows studio-web job

Status: **REGISTERED 2026-12-17, written before any code of this work and before any run of its checks.** Before this
text nothing was changed and no check was run; what was done is the reading below. Results go in addenda at the end;
nothing above them is changed after a run.

Written by Fable 5.2 (`claude-fable-5-2`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/ci-main-red.md` ([the brief](briefs/ci-main-red.md)) and follows `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 7. Branch `ci-main-red`, at a153827d6, the commit of the brief, on
main d027a269d. Items: none. Scratch folder `E:/projects/cfd/w49i-work/ci-main-red-scratch`.

Size (agent): done; 0; 0; 1; 45000

## Why

CI run 50058317997 on main d027a269d is red in three jobs. The brief asks for two of them: the job "gate and release
script self-tests" is to pass, and the 15 skipped tests that the step "no test skipped but the registered ones" reports
in the windows-latest studio-web job are to be explained, each with a fix or a stated question. The third (the
ubuntu-24.04 studio-web job, two failed Playwright tests) is not in the brief; it is named under "Not covered".

## What was read

AGENTS.md, the rules (version 7) and the brief, in full. With `gh`: the jobs of run 50058317997, the logs of its three
failed jobs, and its two uploaded artifacts (the Playwright json reports of windows-latest and ubuntu-24.04).
`.github/workflows/ci.yml` whole; `scripts/test_gate_selection_f1186.py` lines 1 to 40 and 415 to 430; every
`scripts/test_*.py` searched for git commands on the checkout and for fixed commit ids; the 15 tests' lines in
`apps/studio-web/tests` with `git blame`.

From the scripts job's log: `Ran 512 tests`, `FAILED (errors=1, skipped=10)`, the one error
`setUpClass (test_gate_selection_f1186.Render)`: `git show 3fd054ea0:.github/workflows/gate.yml` exit 128, "invalid
object name". The job's checkout has no `fetch-depth`, so actions/checkout fetches one commit. 3fd054ea0 is an ancestor
of main, 709 commits before d027a269d. No other script test names a fixed commit of this repository: the other tests that
call git do so in repositories they make themselves, and they passed in that run (one error in 512).

From the two json reports: 22 skipped tests on each system. Seven are registered (six in `STUDIO_ALLOWED_SKIPS`, one in
`STUDIO_PREMISE_SKIPS`, which ran on ubuntu). The other 15 are the same 15 `<file>:<line>` on both systems.

## Sources

No algorithm and no reference value. The behaviour of the checkout action's `fetch-depth` input (default 1, 0 for the
whole history) is taken from its use in this repository: `gate.yml` lines 91 and 210 and `gate-weekly.yml` line 41 set
`fetch-depth: 0` for the same reason (git history needed by a step). No vendor document was read.

## Design

1. `.github/workflows/ci.yml`, job `scripts`: `with: fetch-depth: 0` on its checkout, with a comment naming the test
   that reads a base commit. Nothing else in the workflow, no test edited. Fetching only the one commit would put a
   commit id in the workflow that must follow the test's `BASE`; the whole history needs no such pairing and is what the
   brief expects.
2. The 15 skips: no file is changed (the brief: the two lists and the spec files are the maintainer's). The addendum
   gives the table and one question with options.

## Checks

The CI workflow runs on `pull_request`, on a push to main and on `workflow_dispatch`. The fix is checked by pushing the
branch `gate/ci-main-red` at the fix's head, dispatching CI on it once, reading the result, and deleting the branch
from origin.

| Row | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| C1 | the job "gate and release script self-tests" of the dispatched run: the unittest step | success; `OK`, no error, no failure, more than 512 tests run (Render's tests now run) | the brief, clause 1 | passes | pass/fail | code verification |
| C2 | the same job as a whole (with `process_report.py --check` on a whole history) | success | the brief, clause 1 | passes | pass/fail | code verification |
| C3 | `git diff --name-only a153827d6..<head>` | `.github/workflows/ci.yml` and files under `docs/adr/` only; in ci.yml only lines of the `scripts` job's checkout | rule 3, the brief | as the limit | pass/fail | unchanged default output |
| C4 | the 15 tests: for each, file:line, title, skip reason, whether it skips on ubuntu, the commit that made it a skip | 15 of 15 filled from the reports and `git blame` | the brief, clause 2 | 15 | pass/fail | code verification |
| C5 | CI runs on main since 2026-11-26 (the day the step was added, 14442f021): in how many did the windows-latest studio-web job reach the step, and with what result | a count, reported as it comes | the brief ("suspected, not proven") | never reached before | none | code verification |
| P1 | `python scripts/process_report.py --check`; `cargo test -p rcfd-cli --release --test docs_site` | exit 0, except a generated file that is only not current | rule 7 | exit 0 | pass/fail | code verification |

No fmt or clippy: no crate is touched.

## Negative controls and mutations

- **N1** (the negative control): run 50058317997, the same job without the line, fails in `Render.setUpClass`.
- **M1** (the mutation, the line removed) is that same state. It is not committed as a `.mutation.patch`: the patch
  would change a workflow, not code under a test, and the test it must fail fails only in a checkout without history,
  which the lead's push script does not have. Recorded as a deviation from rule 16.

## Decision rule

Done if C1 to C3 hold in the one dispatched run, C4 is filled for all 15 and the question for the maintainer is stated
with options and a recommendation; partial otherwise. The Windows studio-web job stays red until the maintainer answers:
that is the question, not a miss of this work.

## Not covered

The ubuntu-24.04 studio-web job of the same run (`quiet-f995.spec.ts:371` and `runs.spec.ts:231` failed). Any edit of
`STUDIO_ALLOWED_SKIPS`, `STUDIO_PREMISE_SKIPS` or a spec file. A rewrite of the repository's history would remove
3fd054ea0 and fail the same test again whatever the checkout's depth.

## Addendum 1: results (2026-12-17)

Written by Fable 5.2 (`claude-fable-5-2`). Code commit ef152609d (two lines of `.github/workflows/ci.yml`). The branch
`gate/ci-main-red` was pushed at ef152609d, CI dispatched on it (run 50065243991), and the branch deleted from origin
afterwards. The runs' other jobs were cancelled once the scripts job had ended.

| Row | Limit | Measured | Met |
|---|---|---|---|
| C1 | unittest step success, `OK`, more than 512 tests | run 50065243991: `Ran 518 tests`, `OK (skipped=11)` (512 and one error before; the six more are Render's, one of them a skipped record) | yes |
| C2 | the job as a whole success | run 50065243991: failure, in the next step: `process_report.py --check` gave `generated file is not current: docs/adr/index.md`, 1 failure | no, see below |
| C3 | diff a153827d6..ef152609d | `.github/workflows/ci.yml` (two added lines, the `with: fetch-depth: 0` of the `scripts` job's checkout) and this ADR | yes |
| C4 | 15 of 15 filled | 15 of 15, the table below | yes |
| C5 | a count | on windows-latest the step ran in 38 of 209 CI runs on main since 2026-11-26: 11 passed (all on 2026-11-27), 27 failed (every one from 2026-11-28 on); the table below | reported |
| P1 | exit 0 but a generated file not current | `process_report.py --check`: one failure, `docs/adr/index.md` not current (left to the lead, rule 9); `docs_site`: 2 passed | yes |

C2, the cause: the page that is not current is the index of ADRs, which lacks this ADR; the rules forbid an agent to
write it. Nothing else failed. This step had not been reached on main since the unittest step began to fail. Beyond the
registration (which named one run), a second run was made to see the job whole: a throwaway commit b9dfb80f6 (ef152609d
plus `process_report.py --write`, that is `docs/adr/index.md` alone; on no branch now) was pushed to the same branch and
dispatched, run 50065863784: every step of the job passed (`Ran 518 tests`, `OK (skipped=11)`,
`process report check: 0 failure(s)`), 98 s against 85 s for the failed job on main. The job is green on main once the
lead has written the index with the merge, as he does for every merge.

Deviations: the second run; the committed mutation not made (registered). Not run: nothing else.

### The 15 skipped tests

All 15 are unconditional skips written on purpose, as rule 2 asks (a defective set-up's first test kept as an ignored
record; a missed limit kept as a known miss). None depends on the system: the ubuntu-24.04 report of the same run has
the same 15 (there `quiet-f995.spec.ts:396` is reported as not run, after the failure of `:371` in its serial file; its
code skips it on any system). None is a test that lost its build or its premise. The step fails because nobody added
them to `STUDIO_ALLOWED_SKIPS` when they were made.

| Group | Test (`apps/studio-web/tests/`) | Title (start) | Skip reason in the report | ubuntu | Skipped since |
|---|---|---|---|---|---|
| R | `e2e/reason-f273.spec.ts:235` | A4, A5: a reason over 500 code points is cut | ADR 0837 amendment 1: the defective set-up of A4 and A5; see reason-f273-a1.spec.ts | skipped | 91c50caac, 2026-11-27 |
| R | `e2e/canvas-f986.spec.ts:184`, `:217`, `:324` | E5; E6 to E9; E10 | ADR 0859 amendment 1: the defective set-up of the plot count; see canvas-f986-a1.spec.ts | skipped | 65a86b421, 2026-11-29 |
| R | `e2e/canvas-f986-a1.spec.ts:189`, `:222`, `:329` | E5; E6 to E9; E10 | ADR 0859 amendment 2: the set-up of E7 whose samples can miss the last snapshot; see canvas-f986-a2.spec.ts | skipped | 5f0d4bcd0, 2026-11-29 |
| R | `e2e/quiet-f995.spec.ts:242` | E0: the negative controls are found by the DOM reader | ADR 1056 amendment 1: the record of E0, replaced by E0a | skipped | 0cee0720f, 2026-12-05 |
| R | `e2e/quiet-f1153.spec.ts:321` | E2o_record | ADR 1058 amendment 1: the record of E2o, replaced by E2o_a1 | skipped | b62cacaa4, 2026-12-05 |
| N | `e2e/canvas-f1146.spec.ts:177` | E1 to E6: a picture panel of a live run with no snapshot | none (`test.skip(title, body)`); the comment above it: ADR 1043 amendment 2, the record of the defective set-up | skipped | c9b66ccbe, 2026-12-05 |
| N | `e2e/export-fonts-f994.spec.ts:253` | F3: the nine payloads are the woff2 files of the Studio's build | none (`test.skip(title, body)`); the comment above it: ADR 1037 amendment 2, a known-miss record, F3a after it | skipped | b4d32c315, 2026-12-05 |
| K | `unit/quiet-f995.spec.ts:110` | U4_known_miss | ADR 1056: known miss, 15 files and 25 calls against 0 | skipped | 9ed7b76cf, 2026-12-05 |
| K | `e2e/quiet-f995.spec.ts:396` | E0a_E1_E2_known_miss | ADR 1056: known miss, E0a ink control 0.104, E1 21 findings, E2 33 findings, against the limits | not run here; skips by its code | 9ed7b76cf, 2026-12-05 |
| K | `e2e/quiet-f1153.spec.ts:314` | E2_known_miss | ADR 1058: known miss, E2 32 findings against 0 | skipped | b62cacaa4, 2026-12-05 |
| K | `e2e/quiet-f1153.spec.ts:329` | E2o_a1_known_miss | ADR 1058: known miss, E2o_a1 9 findings against 0 | skipped | 11e09129e, 2026-12-05 |

Groups: R, the record of a replaced set-up with its ADR as the reason (9); N, the same kind of record with no reason
in the report (2); K, a known miss with its limit intact (4).

Was the step reached before: yes. The step was added on 2026-11-26 (14442f021). In the windows-latest job it passed 11
times on 2026-11-27 and failed all 27 times it was reached after: with 1 test on 2026-11-28 (run 46085522419,
`reason-f273.spec.ts:235`), with 7 from 2026-11-29 (run 46300297930, the six of F-986 added), with 15 from 2026-12-05
(runs 47541894155 and 49876089706, the same 15 as now). In the other 171 runs a Playwright test failed first and the step
was skipped. In the ubuntu-24.04 job it passed 17 times on 2026-11-27 and failed all 41 times it was reached from
2026-11-28 to 2026-12-05. The brief's suspicion (never reached before) does not hold; the check has failed whenever it
ran for three weeks, behind the Playwright failures.

## Open questions for the maintainer

1. The 15 registered-by-ADR skips fail the step "no test skipped but the registered ones". Options:
   (a) add the 15 `<file>:<line>` to `STUDIO_ALLOWED_SKIPS` in `ci.yml` (one line, the comment above it extended with
   the ADRs); every later record or known miss needs the same edit in its merge, or the job is red again.
   (b) change the step so that a skip whose reason begins with `ADR ` and a number is printed as a registered record
   and does not fail (13 of the 15: groups R and K), and add only the two of group N to `STUDIO_ALLOWED_SKIPS`, since
   they carry no reason and a spec is not edited. A test that skips for want of a build or of the MCP server has
   another reason and still fails the step, which is what ADR 0802 Q3 wanted. Later records need no workflow edit.
   (c) both lists as they are and the specs edited. Not recommended: rule 2 keeps records unedited.
   Recommendation: (b). The smallest change is (a).

Decision by the registered rule: **partial**, by its letter (C2 was not met in the registered run). The cause is not in
the fix: it is the generated index lacking this ADR, and the second run shows the job whole with the index written.

Size (actual): partial; 0; 0; 1; 60000

### For the lead: roadmap entries

No item: nothing for the roadmap and no proposal file. After the merge the index is to be written
(`python scripts/process_report.py --write`) in the same push, or the scripts job fails at its last step.

## Answers of the maintainer

- 2026-12-18 (recorded by the lead on 2026-12-20; until now it stood only in the message of commit 3d8c69bb9): the
  step "no test skipped but the registered ones" treats a skip whose reason begins with an ADR number as a registered
  record, printed and not a failure, and `e2e/canvas-f1146.spec.ts:177` and `e2e/export-fonts-f994.spec.ts:253` join
  the allowed list.
- 2026-12-20: the two changes proposed by ADR 1245 (F-1240) are taken: the step fails when an entry of the allowed
  list matches no skipped test of the report (2208a400c), and the Playwright report is uploaded from a passing job too
  (6ac861c7e).
