# Brief: the two CI jobs that fail on main for reasons of their own (lead, 2026-12-17)

Size (lead): todo; 1; 0; 1; 16039

/goal Make the "gate and release script self-tests" job pass on main, and find out why the Windows studio-web job's skip check reports 15 skipped tests, with a fix or a stated question for each.

## What is known (CI run 50058317997 on main d027a269d)

1. Scripts job: `test_gate_selection_f1186.Render.setUpClass` runs `git show 3fd054ea0:.github/workflows/gate.yml` and
   fails with "invalid object name": the job's checkout is shallow. Expected fix: `fetch-depth: 0` on that job's
   checkout in `.github/workflows/ci.yml` (not an edit of the test). Check every other script test for the same need.
2. studio-web, windows-latest: no Playwright test failed, then the step "no test skipped but the registered ones" failed
   with "999 tests in the report, 15 skipped and not in the registered list" (for example canvas-f1146:177, canvas-f986*,
   export-fonts-f994:253, quiet-f1153:314/321/329, quiet-f995:242/396, reason-f273:235). Suspected, not proven: the step
   was never reached before because a Playwright test always failed first. Find for each of the 15 why it skips on
   Windows (the skip reason in the report; the code of the test), and whether the same tests skip on ubuntu.

## What is asked

- Registration ADR 1235 first and alone.
- Fix 1 and prove it with a pull-request-free run: push only a branch `gate/ci-main-red` and read the CI workflow's result on it
  if the workflow runs on that branch; otherwise say how it was checked.
- For 2: do NOT add entries to STUDIO_ALLOWED_SKIPS or STUDIO_PREMISE_SKIPS and do not edit any existing spec file; those
  are the maintainer's to approve. Report the 15 with reasons and the smallest change you would propose for each group.
- No commit trailers. Never `taskkill`; stop only what you started. The repository is public: no personal names or
  emails in anything pushed. Hand back a report; the lead merges.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
