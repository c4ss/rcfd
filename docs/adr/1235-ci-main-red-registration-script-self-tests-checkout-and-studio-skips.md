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
