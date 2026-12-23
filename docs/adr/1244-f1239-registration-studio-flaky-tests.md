# ADR 1244: F-1239 registration: the intermittently failing Studio Playwright tests

Status: **REGISTERED 2026-12-20, written before any code of F-1239 and before any run of its checks.** Results go in
addenda at the end; nothing above them is changed after a run.

Written by Fable 5.2 (`claude-fable-5-2`), a background agent of the lead. It answers the brief
`docs/adr/briefs/f1239-studio-flaky-tests.md` ([the brief](briefs/f1239-studio-flaky-tests.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1239-studio-flaky-tests`,
base 4d11a634c (the commit of the brief). Studio work: [studio-guardrails.md](../studio-guardrails.md) applies.

Size (agent): partial; 1; 8; 2; 400000

(Expected partial: sixteen tests with several unrelated causes, two of them seen on the hosted runners only. One
further registration expected. Heavy runs: 5 local runs of the whole packaged suite and 3 hosted runs. Two questions
expected for the maintainer, on timing limits. About 400 000 bytes read.)

## The acceptance (F-1239, read in full from `docs/roadmap.json`)

> Every limit not stated here is registered in the ADR before the run. For each test that failed on main's CI or in a
> push check between 2026-12-15 and 2026-12-20 without a product change (at least canvas-f1150:167, canvas-f1151:193,
> quiet-f995:371, run-control:268 and :372, runs:231 G7, responsiveness:260, runner-lifetime:259 and :240, a11y:299,
> :326, :403 and :427, commands:156, provenance:252, claude-code:193) the cause of its intermittent failure is named
> from a trace or log; after the fixes the whole packaged suite passes in a registered number of consecutive local runs
> (at least 5) and the studio-web job passes on ubuntu-24.04 and windows-latest in a registered number of consecutive
> hosted runs of one commit (at least 3); no assertion is weakened and no timeout raised without the measurement that
> justifies it; every edit of an existing test is its own commit listed for the maintainer.

## What was read, and what the logs give (before any run)

AGENTS.md, the rules, the brief, the item. `apps/studio-web/playwright.config.ts`, `package.json`, the job `studio-web`
of `.github/workflows/ci.yml` (it has `workflow_dispatch`). The lead's push logs of 2026-12-16 to 2026-12-19 (20
files) and the failed `studio-web` logs of the 24 runs of `ci.yml` on main from 2026-12-16T13:39Z to
2026-12-19T17:22Z that have one (run ids 49809950818 to 50516826428; 47 job logs, 24 of ubuntu-24.04 and 23 of
windows-latest), fetched with `gh run view --log-failed`; the failure artifacts of six of those runs. No run of any
test was made.

Failures counted in those logs (a failed test of a serial file stops the tests after it, so each count is a lower
bound):

| Test | Hosted ubuntu (of 24) | Hosted windows (of 23) | Local push checks | The message |
| --- | --- | --- | --- | --- |
| `quiet-f995.spec.ts:371` | 24 | 0 | 0 | `page.screenshot: Timeout 30000ms exceeded`, after "fonts loaded" |
| `runs.spec.ts:231` (G7) | 11 | 9 | 6 | the poll of line 264 never true in 10 s: the step shown after the restart is not within 120 of the runner's |
| `canvas-f1151.spec.ts:193` | 8 | 11 | 4 | `waitForFunction` of line 266, 60 s |
| `canvas-f1150.spec.ts:167` | 4 | 6 | 0 | S1 `[true, false]` at line 301 |
| `responsiveness.spec.ts:260` | 0 | 11 | 0 | a frame of 151 to 161 ms (limit 150) or a task of 135 to 138 ms (limit 100) in `workspace.tab`, in each of 3 passes |
| `run-control.spec.ts:268` | 6 | 2 | 1 | engine answer to the renderer 23 to 38 ms (limit 20), once a wait of 10 s for the run list |
| `run-control.spec.ts:372` | 4 | 0 | 0 | the same limit, 27 ms; once the DOM commit, 54 ms (limit 50) |
| `a11y.spec.ts:326` | 2 | 0 | 0 | "Shift+Tab goes round the same stops backwards" false |
| `a11y.spec.ts:299` | 1 | 0 | 0 | the same message |
| `a11y.spec.ts:427` | 0 | 0 | 3 | the heading "An empty project" not shown in 30 s after Enter on "Open project…" |
| `commands.spec.ts:156` | 0 | 0 | 2 | the palette's active option `null` 5 s after typing `run.status` |
| `provenance.spec.ts:252` | 1 | 0 | 0 | a focused button reads "inactive" for 5 s |
| `runner-lifetime.spec.ts:259` | 0 | 1 | 0 | `.rcfd/runner.json` not there (ENOENT) |
| `runner-lifetime.spec.ts:240` | 0 | 1 | 0 | `runner.json` has `pid` 2452 where `runner.status` gave `null` |
| `a11y.spec.ts:403` | 0 | 0 | 0 | no failure found in these logs |
| `claude-code.spec.ts:193` | 0 | 0 | 0 | none in these logs; ADR 0804 and 0809 record "Access is denied (os error 5)" from rcfd-mcp's `edit_case` |
| `provenance.spec.ts:379` (not named by the item) | 1 | 0 | 0 | `.fv-readout-value` not shown in 5 s |

Two of the sixteen are not intermittent on one system: `quiet-f995:371` failed in every hosted ubuntu run and
`responsiveness:260` in every windows run that reached it. `runs:231` fails in most runs everywhere.

## Design

There is no algorithm here; the method is first principles. No published source is used and no vendor document was read.

1. **Cause.** For each row above the failure is reproduced with Playwright's trace on (`--trace on`, a command-line
   switch; the configuration file is not changed) or, where the page cannot show it, with temporary logging in a scratch
   copy of the test, and the cause is named from that trace or log. Where a failure cannot be reproduced locally in the
   registered number of tries (R below) the cause is named from the hosted log and artifact alone and the row says so.
   A hypothesis that no trace or log supports is written as a hypothesis, not as the cause.
2. **Fix.** A cause in the product is fixed in the product (`apps/studio-web/src`, or the engine if it is there). A
   cause in a test's set-up (a wait that races, a helper that reads a file before it is written) is fixed in the test or
   its support file. Every commit that edits an existing file under `apps/studio-web/tests` holds nothing else and is
   listed for the maintainer with its reason. No `expect` is removed or loosened, no test is skipped or removed. A
   limit in milliseconds, or a timeout, is raised only with the measured distribution beside it, as its own commit, and
   only where the product cannot be made to meet it; otherwise it stays and the test is reported with its failure rate.
3. **Defaults.** No solver file is touched; `baseline_hashes`, goldens and hash tables are not touched. A workflow step
   is not edited unless a cause lies in it, and then as its own commit listed for the maintainer.
4. **Load.** A sampler in the scratch folder writes, every 15 s during each counted local run, the total CPU load in
   percent, the free physical memory, and the number of `rustc`, `electron` and `rcfd*` processes that are not
   descendants of the run. A local run is counted only if free memory at its start is at least 2 GB and foreign
   `rustc`, `electron` or `rcfd*` processes are seen in at most 10 % of its samples. Whether a run is counted is decided
   by this record alone, before its result is read into the series; a run not counted is recorded with its result and
   is not part of the series either way.

## Checks

The limits come from the acceptance of F-1239 (rule 15), which leaves the numbers to this registration.

| # | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| C1 | The table of causes: one row per named test (16) and one for `provenance:379`, each with the trace or log that shows the cause, the fix and its commit | 16 of 16 named tests with a cause from a trace or log | acceptance, first clause | 12 of 16 | 0.75 | code verification |
| C2 | For each test that is changed or whose product code is changed: its spec file alone, `npx playwright test <file> --repeat-each 10`, once, on the final commit, the load recorded | 0 failures of 10 | acceptance ("passes repeatedly") | 0 | at the limit | code verification |
| C3 | `npm test` in `apps/studio-web` on the final commit, 5 consecutive counted runs (design 4), one series | 5 of 5 with 0 failed | acceptance: at least 5 | 4 of 5 | 0.8 | code verification |
| C4 | `ci.yml` dispatched 3 times on one commit of `gate/f1239-studio-flaky-tests`: the job `studio-web` on ubuntu-24.04 and on windows-latest | 3 of 3 green on each system | acceptance: at least 3 | 2 of 3 on each | 0.67 | code verification |
| C5 | Review of `git diff <base>..HEAD -- apps/studio-web/tests`: every changed `expect`, timeout and millisecond limit listed with old and new value | 0 assertions weakened; 0 limits raised without a measured distribution in this ADR | acceptance, fourth clause | 0 | at the limit | code verification |
| C6 | Commits that touch an existing file under `apps/studio-web/tests` or `.github/workflows` and also any other file | 0 | acceptance, last clause; the brief | 0 | at the limit | code verification |
| C7 | `git apply --check` of every tracked `*.mutation.patch`; `python scripts/process_report.py --check` | every patch applies; 0 failures but `docs/adr/index.md` not current | the brief | 0 | at the limit | code verification |
| R | A test not made stable: its spec file `--repeat-each 20`, once, locally; for a failure seen on a hosted system only, the 3 runs of C4 | the rate is reported; no limit | the brief ("its failure rate over a registered number of runs") | | | code verification |

The series of C3 and C4 are made once. A failed run in a series is a miss: it is recorded, diagnosed, and a new series
is made only under an amendment written and committed before it. The reproduction of design 1 is not a check: up to 20
repeats of one spec file per test, with tracing, before any fix.

## Negative controls and the planned mutation

For each fix in the product, the fix is reverted on a scratch copy and the test it serves is run `--repeat-each 10`:
it must fail at least once, at the line of the logged failure. One of these is committed as
`<spec stem>.mutation.patch` beside a spec file that has no patch of another item (rule 16); the patches that exist
are not edited. If no fix lands in the product, the committed mutation removes the corrected wait of one test fix.

## Decision rule

Done: C1 to C7 all met. Partial: C1 met for at least 8 tests and at least one fix committed, with any of C3 or C4
missed or any test reported under R. Todo: otherwise.

## Not covered

The Linux Docker image of `npm run test:linux-docker` (memory on the shared machine); macOS; the installers; tests that
did not fail in the window. F-992 (traces kept on failure in CI) stays open: tracing here is local.

## Amendment before any run (2026-12-20)

Written before any run of a test, counted or not: up to here only logs were read, the engine build was started and
`npm ci` was run. The lead's commit 26257f6de (the maintainer's strict acceptance of 2026-12-20) is merged, and the
acceptance of F-1239 now reads, in the part that sets numbers:

> (1) Each has a cause named in the code from a trace or log and is made to fail on demand, or at a measured rate over
> at least 50 runs, before the fix; a test with no reproduced cause is not fixed. (2) After the fixes each such test
> passes 200 of 200 runs alone (repeat-each) with retries 0, 100 of them under a registered CPU load of at least 80 %.
> (3) The whole packaged suite passes 30 of 30 consecutive local runs with retries 0 and no test reported flaky, CPU
> load and free RAM recorded beside each. (4) The studio-web job passes on ubuntu-24.04 and on windows-latest in 10 of
> 10 hosted runs of one commit, re-runs counted as failures. No assertion is weakened, no test skipped, removed, marked
> fixme or given retries, no timeout raised and no budget of a timing spec widened; a cause in the product is fixed in
> the product. [...] There is no registered-record route: a test that stays unstable leaves the item partial with its
> measured failure rate.

This amendment replaces rows C1 to C4 and R, the sentence of design 2 that allowed a limit or timeout to be raised with
a measurement, and the decision rule. Rows C5 to C7, the negative controls and the rest stand. No limit below is
amended after the first counted run; a missed limit makes the item partial.

**Scope.** The sixteen tests named by the item; `provenance.spec.ts:379` (one hosted failure in the window, found in
the logs above); `claude-code.spec.ts:177`, `provenance-stall-f1000.spec.ts:66` and `structural-run-f990.spec.ts:146`
(each failed once in the Linux image, ADR 1246, as the lead reports); and any test that fails in any run made for this
item, from the moment it fails. Twenty tests at this writing.

**Design, changed.** No timeout is raised and no millisecond budget of a timing spec is widened, with or without a
measurement. A timing spec that fails because the product is slow is met by making the product faster or stays failing
and is reported. A test whose cause is not reproduced (S1) is not changed.

**The load of S2.** A generator in the scratch folder starts 15 Node processes on the 16 logical processors of the
machine, each a busy loop, before the run and stops them after it. The total CPU load is sampled every 15 s. The
hundred runs count as "under load" only if the mean of the samples over them is at least 80 %; a lower mean is a miss
of S2 for that test, not a reason to repeat it.

**Counting a local run of S3.** Design 4 stands with one change: only a run that passed can be left out for foreign
load. A run that failed counts as a failure whatever the load was, and ends the series.

| # | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| S1 | Before its fix, each test of the scope: its cause named in the code (file and line) from a trace or log, and either a way to make it fail on demand (a stated change of conditions, 3 of 3 tries) or its failure rate over at least 50 runs of the test alone (`--repeat-each 50`, retries 0) with at least one failure of the logged kind; on a hosted system only, the rate over the hosted runs already logged where it is at least 50 %, with the cause shown by a hosted run made for it | 20 of 20 tests of the scope | acceptance (1) | 10 of 20 | 0.5 | code verification |
| S2 | After the fixes, each test of the scope alone, on the final commit: `--repeat-each 100` without load and `--repeat-each 100` under the registered load, retries 0, each made once | 200 of 200 passed, for each of the 20; the mean load of the second hundred at least 80 % | acceptance (2) | 200 of 200 for 10 of 20 | 0.5 | code verification |
| S3 | `npm test` in `apps/studio-web` on the final commit: 30 consecutive counted runs, one series, retries 0, CPU load and free RAM recorded beside each | 30 of 30 with 0 failed and 0 flaky | acceptance (3) | 24 of 30 | 0.8 | code verification |
| S4 | `ci.yml` dispatched 10 times on one commit of `gate/f1239-studio-flaky-tests`: the job `studio-web` on ubuntu-24.04 and on windows-latest; no job is re-run | 10 of 10 green on each system | acceptance (4) | 7 of 10 on each | 0.7 | code verification |
| S5 | The configuration and the tests after the work: `retries`, `test.skip`, `test.fixme`, `test.fail`, removed tests, every changed timeout and millisecond limit under `apps/studio-web/tests` and in `playwright.config.ts`, by `git diff <base>..HEAD` | 0 retries given; 0 tests skipped, removed or marked; 0 timeouts raised; 0 budgets widened; 0 assertions weakened | acceptance, "No assertion is weakened ..." | 0 | at the limit | code verification |

A test of the scope with no reproduced cause, or that misses S2, is reported with its measured failure rate and is
not skipped, marked or recorded as a known miss.

**Decision rule, replaced.** Done: S1 to S5 and C5 to C7 all met. Partial: at least one test of the scope has a
reproduced cause and a committed fix that passes S2, and anything else is missed or not run. Todo: otherwise.

Size (agent), restated before any run: partial; 2; 60; 2; 600000 (heavy runs: 30 runs of the whole suite, 10 hosted
runs, and the repeat runs of twenty single tests).

## Addendum 1: results (2026-12-20)

The agent that made the runs stopped on a usage limit; this addendum was written from its evidence by a second agent,
which ran nothing long. Evidence: the scratch folder `E:/projects/cfd/w49i-work/f1239-studio-flaky-tests-scratch/runs/`
(`s2-summary.txt`, `s4.txt`, the `*.log`, `*.load` files) and the hosted logs of the ten S4 runs, read with
`gh run view <id> --log-failed`. Every count below is N of N with retries 0; a re-run counts as a failure; no limit was
amended after the first counted run.

### The fixes (commits on this branch)

| Commit | Test(s) served | Cause named | Fix | Kind |
| --- | --- | --- | --- | --- |
| efa5a87d0 | runner-lifetime:240, :259 | `crates/rcfd-runner/src/client.rs`: ensure returned before the runner it started had written `.rcfd/runner.json` (ENOENT; a `pid` where `runner.status` gave `null`) | ensure waits for the record; test `ensure_record_f1239.rs` and its mutation | product |
| 99c0efc74 | canvas-f1150:167, canvas-f1151:193 | `Canvas.tsx` / `FieldViewport.tsx`: a press and the keyboard focus landed on the view that a swap of a following panel's two views then hid | the panel keeps them on the view shown across swaps; new spec `canvas-f1239.spec.ts` and its mutation | product |
| 8f614715f | commands:156 | `CommandPalette.tsx`: the search field took the focus a task after the key that opened the palette, so the first typed keys were lost | focus in the key's own task; new spec `commands-f1239.spec.ts` and its mutation | product |
| 83b19957a | quiet-f995:371 | the test's offline window was fully transparent; Chromium on X11 does not paint it, so `page.screenshot` timed out on Linux | the window is not transparent on Linux | existing test edited, **needs the maintainer's approval** |
| 33875833b | runs:231 (G7) | the poll of line 264 used the default intervals (13 looks in 10 s) and missed the short window after each read of the run's progress (8 of 50 runs, `g7-*.log`) | the same assertion looked at every 20 ms (`intervals: [20]`, timeout unchanged at 10 s) | existing test edited, **needs the maintainer's approval** |

### The checks

| # | Limit | Measured | Met |
| --- | --- | --- | --- |
| S1 | 20 of 20 tests of the scope with a cause from a trace or log and a reproduction | a cause named for 8 of 20 (the table above); the reproduction logs (`repro-*.log`, `g7-*.log`) were not re-checked against S1's rule (3 of 3 on demand, or a rate over 50 runs) in this write-up; quiet-f995:371 was not reproduced locally (Linux only); no cause for the other 12 | no |
| S2 | 200 of 200 per test (100 without load, 100 under a mean load of at least 80 %) | see the next table | no |
| S3 | 30 of 30 consecutive whole-suite runs | not run (0 of 30) | no |
| S4 | 10 of 10 green on each system, one commit, no re-run | commit 33875833b: ubuntu-24.04 0 of 10, windows-latest 2 of 10 (runs 1 and 2 green, runs 3 to 10 failed) | no |
| S5 | 0 retries, 0 skipped/removed/marked, 0 timeouts raised, 0 budgets widened, 0 assertions weakened | `git diff 4d11a634c..HEAD -- apps/studio-web/tests` and `playwright.config.ts`: no retries, no timeout raised, no budget changed, no assertion changed; the two new specs carry `test.skip(!mcp, NO_MCP)`, the premise skip the other specs that need rcfd-mcp already use; the poll interval of G7 is shortened, not lengthened | yes, read only |
| C5 | 0 assertions weakened, 0 limits raised | as S5 | yes |
| C6 | 0 commits mixing an existing test or workflow edit with other files | 83b19957a and 33875833b each touch one test file only | yes |
| C7 | every tracked `*.mutation.patch` applies; `process_report.py --check` | 2 patches do not apply, both also not at the base 4d11a634c (not caused by this item): `apps/studio-web/tests/e2e/canvas-f1150.spec.mutation.patch` (ADR 1052) and `crates/rcfd-fv/tests/overset_fingerprints_adr0748.mutation.patch` (ADR 0748); `process_report.py --check`: see the report | no |

S2, each test alone on the final commit 33875833b (`s2-summary.txt`):

| Test | Without load | Under load (mean CPU) | Met |
| --- | --- | --- | --- |
| `commands.spec.ts` (the whole file, 10 tests, `--repeat-each 100`) | 1000 of 1000 | 1000 of 1000 (100 %) | yes |
| `canvas-f1150.spec.ts:167` | 100 of 100 | 73 of 100 (100 %) | no |
| `canvas-f1151.spec.ts:193` | 94 of 100 | 94 of 100 (100 %) | no |
| `runner-lifetime.spec.ts:240` | 100 of 100 | 100 of 100 (100 %) | yes |
| `runner-lifetime.spec.ts:259` | 100 of 100 | 100 of 100 (100 %) | yes |
| `runs.spec.ts:231` | invalid | invalid | no |
| the other 15 tests of the scope | not run | not run | no |

The S2 runs of `runs.spec.ts:231` are **invalid**, neither passes nor product failures: all 100 failed in about 1 ms
with `TypeError: Cannot destructure property 'page' of 'studio' as it is null` at `runs.spec.ts:234`, because G7 uses
the Studio that the earlier tests of its serial file open, and run alone with `--repeat-each` it has none. The run
under load was still writing its log when this addendum was written and fails the same way. A valid S2 of G7 needs the
file's earlier tests run with it.

Before S2, a sanity run on the final commit (`s2-sanity.log`, not a counted check) had `commands.spec.ts:156` fail
once alone (`locator.focus: Timeout 30000ms exceeded`); the two S2 hundreds of the whole file then passed.

### S4: the hosted runs of 33875833b

Runs 50635931709, 50638769043, 50641982904, 50645570101, 50649099018, 50652736980, 50656256646, 50659616354,
50663179025, 50666743095 (numbered 1 to 10). Failed Playwright tests per job; a failure in a serial file stops the
tests after it (up to 11 "did not run" on ubuntu), so each count is a lower bound.

| Test | ubuntu-24.04 (runs) | windows-latest (runs) | Message |
| --- | --- | --- | --- |
| `run-control.spec.ts:268` | 3 of 10 (4, 7, 8) | 0 | engine answer to the renderer over 20 ms (`project.queue_case`, `project.cancel_run`) |
| `run-control.spec.ts:372` | 2 of 10 (2, 6) | 0 | `project.stop_run`: engine answer to the run list in the DOM over its limit |
| `run-control.spec.ts:324` (new in the scope) | 1 of 10 (10) | 0 | `project.resume_run`: engine answer to the renderer over its limit |
| `provenance.spec.ts:252` | 2 of 10 (6, 9) | 0 | `expect(locator).toBeFocused()` failed |
| `a11y.spec.ts:326` | 1 of 10 (8) | 0 | Shift+Tab does not go round the same stops backwards |
| `canvas-f1151.spec.ts:193` | 1 of 10 (10) | 3 of 10 (4, 6, 7) | `waitForFunction` 60 s timeout |
| `canvas-f1150.spec.ts:167` | 0 | 3 of 10 (6, 8, 10) | S1 deep equality |
| `canvas-f1239.spec.ts:122` (this item's new spec) | 0 | 3 of 10 (5, 6, 9) | "the focus one swap after the shown view's frame was focused" |
| `responsiveness.spec.ts:260` | 0 | 7 of 10 (3, 4, 5, 7, 8, 9, 10) | tasks over 100 ms or frames over 150 ms in every pass |
| not a test: `THIRD_PARTY_LICENSES.md is stale` (the step after Playwright, `cargo fetch --locked`) | 3 of 10 (1, 3, 5, each after 980 passed and 0 failed) | 0 | the licence file of the base is stale |

So ubuntu failed all 10 (7 by tests, 3 by the stale licence step that the other 7 did not reach) and windows failed 8.
Not failed in any hosted run that reached them: quiet-f995:371, runs:231, commands:156, runner-lifetime:240 and :259,
a11y:299, :403, :427, provenance:379, claude-code:177, :193. The job "gate and release script self-tests" of the same
runs also failed (`gate_test`, 1 failed); it is not the studio-web job and was not looked into.

### Still unfixed

No cause and no fix for: run-control:268, :372 and :324; responsiveness:260; a11y:299, :326, :403, :427;
provenance:252 and :379; claude-code:177 and :193; provenance-stall-f1000:66; structural-run-f990:146. Fixed in the
product but missing S2 and S4: canvas-f1150:167 (73 of 100 under load; 3 of 10 hosted windows), canvas-f1151:193 (94 of
100 both; 4 hosted failures), and the new canvas-f1239:122 (3 of 10 hosted windows). Hosted measured rates, from the
ten runs: responsiveness:260 7 of 10 on windows; run-control:268 3 of 10 on ubuntu.

### Decision

By the rule of the amendment: partial. Tests of the scope with a reproduced cause and a committed fix that pass S2:
runner-lifetime:240 and :259, and the commands file; S1, S2, S3, S4 and C7 are missed. Not done in any reading.

Size (agent), actual: partial; 2; about 22 local repeat series of single tests, 0 whole-suite series and 10 hosted
runs; 2 (the approvals of 83b19957a and 33875833b); bytes read not recorded by the first agent.

## Open questions for the maintainer

1. **83b19957a (quiet-f995.spec.ts, existing test).** The offline window of quiet-f995 is not transparent on Linux.
   Options: (a) approve; (b) reject and fix the cause elsewhere (in the Studio's window helper). Recommendation: (a): the
   assertion is unchanged, the Studio's own window already does the same on Linux, and quiet-f995:371 failed in none of
   the ten hosted ubuntu runs after it (it failed in 24 of 24 before).
2. **33875833b (runs.spec.ts G7, existing test).** The poll of G7 looks every 20 ms; the assertion and its 10 s timeout
   are unchanged. Options: (a) approve; (b) reject, and make the Studio show the runner's step continuously instead.
   Recommendation: (a): runs:231 failed in none of the twenty hosted jobs after it, against 20 of 47 before.

## For the lead: roadmap entries

Status proposed for F-1239: partial.

> ADR 1244, 2026-12-20, partial: three product fixes (rcfd-runner's ensure waits for runner.json; a following panel keeps press and focus on the shown view across swaps; the command palette's field takes the focus in the key's task) and two existing-test edits awaiting the maintainer (quiet-f995 window not transparent on Linux; runs G7 polled every 20 ms); runner-lifetime:240 and :259 and the commands file pass 200 of 200 alone, canvas-f1150:167 73 of 100 under load, canvas-f1151:193 94 of 100, and the studio-web job on 33875833b was green in 0 of 10 hosted ubuntu runs and 2 of 10 windows runs.

Gap:

> Missing: causes and fixes for run-control:268/:324/:372, responsiveness:260 (7/10 hosted windows), a11y:299/:326/:403/:427, provenance:252/:379, claude-code:177/:193, provenance-stall-f1000:66, structural-run-f990:146, canvas-f1239:122; canvas-f1150:167 (73/100 loaded) and canvas-f1151:193 (94/100); a valid S2 of runs:231; the stale THIRD_PARTY_LICENSES.md; 30/30 local suites and 10/10 hosted on both systems; approval of test edits 83b19957a, 33875833b.

No follow-up item is proposed: the remaining tests are a further registration of F-1239 (rule 13). The same entries
are in `docs/roadmap/proposals/1244-F-1239.json`.

## Answers of the maintainer

- 2026-12-20: the test edits 83b19957a (quiet-f995.spec.ts) and 33875833b (runs.spec.ts poll interval) are held, not
  merged. Only this ADR and the proposal of 7ea1bcada are on main; the product fixes of the branch are not merged yet.

## Addendum 2: run-control.spec.ts, the cause of :268, :324 and :372 (2026-12-22)

Hosted ubuntu-24.04 only; no limit moved, no spec edited, no product code changed. Every rule was committed in the
throwaway workflow before its run; the workflows, logs and scripts are in
`E:/projects/cfd/w49i-work/f1239-stoprun-scratch/` (`workflows/`, `art*/`). Method of all pairs: both sides in one job,
order alternating, retries 0; difference of the medians with a 95 % bootstrap interval. Slower: the interval above 0 and
the difference at least 2 ms (received) or 5 ms (shown). Not slower: the interval's upper end below that size.

"Received" starts when the main process has the engine's answer and ends when the page has the state: the engine's own
time is not in it. "Shown" ends when the run list's note is in the DOM.

### `project.stop_run`, B minus A in ms

| Run | A | B | Pairs | Received | Shown |
| --- | --- | --- | --- | --- | --- |
| 51141645561, 51147223199 | 8c35a729f | cdeb0fe57 (batch 11) | 65 | +1.9 [-2.9, +7.5] undecided | +1.1 [-2.1, +4.9] not slower |
| the same | 8c35a729f | be2bcb4f1 (batch 13) | 62 | +2.8 [-1.8, +7.6] undecided | +6.0 [+1.0, +7.8] slower |
| 51144740599 | 7e7b98342 | 8c35a729f | 36 | -0.3 [-2.4, +1.3] not slower | +0.3 [-1.7, +3.4] not slower |
| 51144740599 | 7e7b98342 | cdeb0fe57 | 39 | +3.2 [-0.2, +7.0] undecided | +2.7 [-0.3, +4.8] not slower |
| 51144740599 | 8c35a729f | cdeb0fe57 | 41 | +3.7 [+0.3, +7.6] slower | +1.4 [-0.9, +5.4] undecided |
| 51151661261 (bisection) | e35cf29f3 | 12f649693 (F-1152/F-1153) | 59 | +5.8 [+2.1, +9.3] slower | +4.2 [-1.7, +7.3] undecided |
| 51156400861 (deferral off on both sides) | e35cf29f3 | 12f649693 | 77 | -0.03 [-0.26, +0.33] not slower | +1.1 [-0.3, +2.6] not slower |

### The cause

Chromium's feature `DeferRendererTasksAfterInput` holds the renderer's other tasks after a key press until the next
frame. The state with the engine's answer is such a task, and on a machine without a GPU the frame waits for the GPU
process, which draws in software. In the slow traces (run 51151879416: 11.4, 13.0 and 16.3 ms) the page's main thread is
idle after the answer while the GPU process works, and the state arrives right after the next frame's commit.

Test of the cause, run 51155572771, commit 12f649693 with the feature on (A) and off (B), 40 repeats each: received
17.1 to 1.6 ms, -15.5 [-19.0, -12.7]; shown 54.3 to 38.2 ms; values over 20 ms 11 of 29 to 0 of 29; failed repeats
31 of 40 to 2 of 40. With the feature off on both sides (run 51156400861) 0 of 80 and 3 of 80 repeats failed, the three
by the wait described below.

The merge 12f649693 does raise the received value as CI measures it. No task longer after it was found: in the traces the
key handlers, layout, paint, raster and GPU work are alike on both commits, and the difference is gone with the deferral
off. The reading is that it moves the moment of the answer against the next frame; the shift itself was not traced. So
there was no task to shorten, and no renderer change was made.

Limits of the evidence: most slow repeats have no trace, because the test ends the Studio when it fails; the traces are of
an unminified build; no machine with a GPU was measured.

### The 10 s wait for `run_case` or `queue_case` to show

41 of 924 repeats, on every commit measured. In the one failing repeat that was traced (B-4 of run 51151879416)
`start_run` took 76 ms, the run list already held the new run, and so the request was settled in the first state the page
got. The run list draws its note (`.rc-pending`) only for a request that is not settled, and `measured()` waits for that
note: it never comes, though the run is in the list. That the other 40 have the same cause is likely, not shown.

### Questions for the maintainer

1. **The deferral.** (a) The Studio turns `DeferRendererTasksAfterInput` off, after a measurement on a machine with a GPU
   and a check of typing and scrolling; (b) the test's switches (`RCFD_TEST_ELECTRON_ARGS` in `ci.yml`) turn it off for the
   hosted ubuntu job only, which then no longer measures the Studio as shipped; (c) nothing, and the test stays red often.
   Recommendation: (a): on a slow display it shows an answer about 16 ms sooner, and the limits stay as they are.
2. **The wait for the note.** (a) `measured()` also accepts the run's own row where the request is settled at once (an edit
   of an existing spec); (b) the run list shows the note for at least one frame. Recommendation: (a): the Studio is right
   not to announce a wait that is over.

Status: F-1239 stays partial. The causes of :268, :324 and :372 are named, the fixes wait for these answers.

## Addendum 3: registration, `DeferRendererTasksAfterInput` on a machine with a GPU (2026-12-22)

**Registered before any counted run.** Question 1 of addendum 2 is decided for now by the lead: the feature is not
switched off in the product, nor in the hosted job alone. This measurement says whether the idea is worth a question to
the maintainer. It changes no product code. It runs once, on the lead's machine with its GPU, when the lead says that the
machine is quiet.

**Script.** `apps/studio-web/scripts/measure-input-defer.mjs --out=<file.json>`, the packaged Studio of one commit, which
is written into the results. Side A: as shipped. Side B: the same with the feature off. 20 pairs, A B, B A, ... Every value
comes from a Studio, a project copy and a runner of its own. Per side and pair:

- `project.queue_case` and `project.stop_run` by keyboard: received and shown, as `run-control.spec.ts` measures them;
- typing: 72 keys, 80 ms apart, in the run filter while a case runs; from the key's own time to the start of the second
  frame after it;
- scrolling: 240 wheel steps of 60 px, 16 ms apart, over a list of 301 runs while a case runs; the times between frames.

**Statistics.** B minus A of the statistic over all pairs, and its 95 % interval from 10000 resamples of the pairs (seed
1239).

**The gain a user must get.** `project.stop_run` shown: the median at least 5 ms lower, with the interval wholly below 0.
Received alone does not count, because nobody sees it. `project.queue_case` shown must not be slower: the interval's upper
end below 5 ms.

**The loss that ends the idea.** Each of these must be shown not to be worse; an interval that reaches the size ends it
too:

| Value | The interval's upper end must be below |
| --- | --- |
| typing, median | 2 ms |
| typing, 95th percentile | 8 ms |
| scrolling, 95th percentile of the time between frames | 4 ms |
| scrolling, share of frames over 33.4 ms | 1 percentage point |

**Decision.** Gain and no loss: a proposal goes to the maintainer with the numbers. Anything else: the idea ends, and this
addendum's result says which line ended it. No second run, no other size, no other quantity afterwards.

**Validity.** Before each side the CPU's use is read for 2 s; over 20 % drops the pair, which is counted. More than 4
dropped pairs, or an error of the script, makes the run invalid: it is reported, and it is repeated once from the start on
a quieter machine. A request whose note was never drawn (addendum 2) has no shown value: that pair drops from that line
and the line gives its number of pairs; fewer than 15 pairs for `stop_run` make the run invalid.

## Addendum 4: the 10 s waits, the proposed edit of `measured()`'s watch, and two windows facts (2026-12-22)

Hosted ubuntu-24.04, product code be2bcb4f1, retries 0, every rule committed in the throwaway workflow before its run. No
spec is edited by this addendum: the edit is the patch file `f1239-measured.patch` in the scratch folder of addendum 2,
where the workflows (`cause.yml`, `proof.yml`, `norow.yml`), seeds, logs and scripts are too.

**Cause (run 51161577657, 300 repeats of the first three tests, the spec unedited).** 19 waits failed, 18 for
`queue_case` and 1 for `run_case`. In all 19 the request was already settled in the first state in which the page got it,
no note was drawn, and the run's own row had been drawn 0.4 to 1.1 ms before that state. In the 579 waits that passed this
never happened. The list's read overtakes `start_run`'s answer. This replaces "likely, not shown" of addendum 2. In 14 of
the 19 the answer also reached the page after more than 20 ms.

**The edit.** Only when a `run_case` or `queue_case` request is accepted and settled in the first state the page gets it in,
the watch waits for the row of that request's run instead of the note. Every other request takes the old path.

**Proof (run 51165429935).**

| Check | The spec as it is | With the edit |
| --- | --- | --- |
| 10 s waits failed, 200 repeats each | 9 | 0 |
| `queue_case` over a limit | 0 | 9 |
| failed repeats, all causes | 60 | 58 |
| seed: the request settled at once, the row right (control), 5 each | 5 in the wait | 0 in the wait |
| seed `noanswer`: never answered, 5 each | 5 in the wait | 5 in the wait |
| seed `nonote`: the request waits, its note is never drawn, 5 each | 5 in the wait | 5 in the wait |
| seed `wrongrow`: rows of other runs only, 5 each | 5 in the wait | 4 in the wait, 1 on the 20 ms limit |
| seed `norow` (run 51171239164), 10 each | 10 in the wait | 10 in the wait |

- **The edit turns no repeat green.** All nine of its cases then failed the 20 ms limit (21.0 to 32.3 ms), with the reason
  named at once instead of after 10 s.
- **`wrongrow` missed its rule** (5 of 5 in the wait), and that result stays. The seed hid the row only once the page had the
  request, so a list that comes first draws the right row; the repeat's values (received and shown both 28.0 ms) fit that,
  its log is missing. `norow` was registered after it: the started run never has a row, and six rows of other runs are drawn.
- **No limit is easier.** 40 repeats with both forms watching the same request: 200 values, new minus old -0.1 to 0.0 ms. Four
  requests had no old value, all over 20 ms. Over the 200 pairs the medians of `run_case` and `queue_case` are the same by
  the rule (largest difference -0.44 ms [-0.97, -0.07], `queue_case` shown).

**responsiveness.spec.ts:260 on windows: open.** `workspace.tab`'s longest task falls in two groups, 67 to 98 ms and 129 to
202 ms, without regard to the commit (the lead's reading of twelve jobs). The processor cannot be read afterwards: the logs
do not name it, and `long-tasks.json`, which holds it, is not in the uploaded artifact. The jobs' build times and unit-test
times do not separate the groups, and one Azure region is in both. The probe cannot tell machines apart by its design: it
is busy until 130 ms have passed, on any machine. To settle it: print the processor in the pass line and add a probe of a
fixed amount of work beside the fixed time; both edit an existing spec.

**runner-lifetime.spec.ts:259 on windows: the program is at fault, and the fix exists.** The file is read before it is
written. `ensure` returns when the runner holds `runner.lock`; `serve` writes `runner.json` after taking the lock, and the
test reads it right after `ensure`. It was not removed: the project is new, and the runner removes the file only at its end.
Commit efa5a87d0 of `f1239-studio-flaky-tests` makes `ensure` wait for the record, with its test and mutation; it is not on
main (addendum 1).

## Addendum 5: registration of the proof that `ensure` waits for `runner.json` (2026-12-22, before any run)

**What is proved.** Two commits of the branch `f1239-runner-ready` (from 6cd356cb3): efa5a87d0 as it was, and a second one.
The second closes what efa5a87d0 left open: a runner that still had no record after 10 s was answered as started, and the
error of a runner that died after its lock said "before it held the lock". Now both are errors that name `runner.json`,
and an exit is reported in the first look after it, also when the lock was still held in the look that saw the exit. No
existing test is edited. A is 6cd356cb3, B is the branch. "Seeded" is either with a delay between the lock and the record,
read from an environment variable; it exists on the throwaway branch only.

**Repeats of runner-lifetime:259 on windows-latest: 120 of A and 120 of B, alternating, in two jobs of 60 pairs.** At 4
failures in 16 (25 %), 11 passes in a row would come by chance in under 5 % of cases and 17 in under 1 %. But 4 of 16
allows a true rate down to about 7 % (its 95 % interval), which needs 60 for 1 %; and the file alone may fail less often
than in the whole suite. 120 passes exclude a rate of 2.5 % at the 5 % level. A runs beside B because of that last point.

| Check | Systems | It passes when |
| --- | --- | --- |
| R1 `:259`, 120 A and 120 B | windows | B: 0 failures with a missing `runner.json`; any other failure is listed. A has at least 1; with 0 in A the repeats prove nothing about the cause and R2 and R3 carry it |
| R2 `:259` seeded with 300 ms, 5 A and 5 B | windows, ubuntu | A fails 5 of 5 at the read of `runner.json`, B passes 5 of 5 |
| R3 the new Rust tests and all others of `rcfd-runner`; the two mutation patches | windows, ubuntu | tests pass, each mutation fails its test |
| R4 cost: 200 pairs of `rcfd-runner ensure --quiet` in a fresh project, A and B alternating, unseeded | windows, ubuntu | reported: medians, the difference with its 95 % interval (10000 resamples, seed 1239), and in how many starts the record was missing at the return. It passes when B has 0 missing and the difference of the medians is at most 25 ms (one step of the 20 ms look, and the write) |
| R5 the runner killed by its pid while it holds the lock without a record (seeded with 30 s), 10 of B | windows, ubuntu | each `ensure` ends with an error that names the exit, within 2 s of the kill |
| R6 the runner stays between lock and record (seeded with 60 s), 3 of B | windows, ubuntu | each `ensure` ends with an error that names `runner.json`, after 10 to 13 s |
| R7 `commands-f1239.spec.ts` (8f614715f, the palette's focus) and `commands.spec.ts`, 3 each; the mutation once | windows, ubuntu | the new spec passes 3 of 3 and fails with the mutation; `commands.spec.ts`'s failures are listed |

Each check is run once. A check whose set-up fails before its first value is repaired and started again, and that is said.

**responsiveness.spec.ts:260: two proposals, open, not worked on.** (1) Print the processor's name in the test's pass line.
(2) Add a probe of a fixed amount of work beside the probe of a fixed time. Both edit an existing spec and need the
maintainer's approval.

## Addendum 6: results of addendum 5 (2026-12-22)

Run 51174760479, B = 4209df8d6, each check run once. The workflow is `ready.yml` in the scratch folder of addendum 2.

| Check | windows-latest | ubuntu-24.04 | Rule |
| --- | --- | --- | --- |
| R1 `:259`, 120 pairs | A 7 failures, B 0 | not planned | met |
| R2 seeded 300 ms | A 5 of 5 fail at the read of `runner.json`, B 5 of 5 pass | the same | met |
| R3 tests of `rcfd-runner` | pass | one failure, `runner_wfix` f04 (below) | **not met on ubuntu** |
| R3 the two mutations | both fail their test | both fail their test | met |
| R4 cost, median of `ensure`, 200 pairs | A 28.7, B 28.8 ms; +0.1 [-0.0, +0.2] | A 32.0, B 32.0 ms; +0.0 [-0.0, +0.0] | met |
| R4 record missing at the return | A 2, B 0 of 200 | A 0, B 0 of 200 | met |
| R5 killed between lock and record, 10 | error in 12 to 22 ms | error in 31 to 64 ms | met |
| R6 stays between lock and record, 3 | error after 10.02 to 10.03 s | error after 10.03 to 10.04 s | met |
| R7 new spec; `commands.spec.ts`; mutation | 3 of 3; 3 of 3; fails | the same | met |

- **R1.** Six failures of A are the missing file. In the seventh the file came between the test's two reads: the pid was read
  as null and the record then held one. That is the same cause. Alone, A fails in 6 % and not in 25 %, so 120 passes of B by
  chance have a probability of about 0.1 %, and 0 against 7 of 120 has 0.7 % (Fisher, one-sided).
- **f04 on ubuntu is not this change.** It starts `serve` directly and never calls `ensure`. Run 51177737472, its rule written
  before it: f04 alone in release fails 20 of 20 with A and 20 of 20 with B. The solver has done its 40000 steps before the
  test looks, 3 s after the restart. The test is not edited; it is open.
- **What `ensure` still does not promise.** A runner found alive at the call is answered at once, also when it is still
  between its lock and its record, so the second of two simultaneous starts can return before the file is there. A start
  that lost the race accepts any record, also one a killed runner left behind.

## Addendum 7: registration of the two gaps of addendum 6 (2026-12-22, before any run)

**The rules.** (1) `ensure` on a runner that is alive and has not written its record waits for it, at most 10 s, with the
error of addendum 5 ("a runner holds the project's lock, but ... was not written in 10 s"). If that runner dies while it is
awaited, the lock is free and another is started, as after a shutdown. (2) A record counts only when it names the live
runner of the project, in every path of `ensure`. No existing test is edited.

**How a record is tied to the holder, without a change of `runner.json`.** Unix: `runner.lock` holds the holder's pid, and
the record must name the same. Windows: the held lock cannot be read, so the runner now takes one more file before the lock,
`.rcfd/runner.on-<pid>`, held as long as the process lives (the way of ADR 0229 D3 for solvers, `sys::alive_file`). A record
counts when the file of its pid is held. The runner removes its own at its end and those of killed runners at its start. A
runner of an older version has no such file: its record is judged by `sys::pid_alive`, and in its own gap between lock
and record it is answered at once, as before. The last point also keeps the unit test S2 of ADR 0229 true, in which the
test itself holds the lock and no runner is there. The start time and a token in the record were not needed.

**Seeds and sides.** A is 09f29f984, B is the commit with this addendum. On the throwaway branch only, both also exist with
two delays read from the environment, one before the lock and one between lock and record. The seeds decide the outcome, so
five repeats each are enough. Systems: ubuntu-24.04 and windows-latest, all checks on both.

| Check | It passes when |
| --- | --- |
| G1 real runner 1.5 s between lock and record, then `ensure`; 5 without and 5 with the record of a killed runner in place | A returns 10 of 10 without the live runner's record, B 10 of 10 with it |
| G2 `ensure` whose runner loses the race to another, which writes after 2 s; the record of a killed runner in place; 5 | A returns 5 of 5 with the killed runner's record, B 5 of 5 with the winner's |
| G3 the runner found alive is killed before its record, 5 of B; it stays for 60 s, 2 of B | a new runner and its record within 3 s; the error after 10 to 13 s |
| G4 cost, A and B alternating: 100 pairs of a normal start, 200 pairs of `ensure` on a live runner | medians' difference at most 25 ms for the start and 5 ms on a live runner; B with a live runner of A is reported only |
| G5 `.rcfd/runner.on-*`: after a kill and a new start, and after a clean shutdown, 5 of B | windows: only the live runner's, then none; ubuntu: never any |
| G6 all tests of `rcfd-runner`; `adopt_f288` and `runner_stdio_w48l` of `rcfd-mcp`; clippy; fmt | pass, except `runner_wfix` f04 on ubuntu (addendum 6) |
| G7 the four mutations of the F-1239 tests of `rcfd-runner` | each fails its test |
| G8 `runner-lifetime.spec.ts`, whole file, 3 of B | `:240` and `:259` pass 3 of 3; other failures are listed |

Beside them, for the wording of a separate item and without a rule: `runner_wfix` f04 with 400000 steps in place of 40000,
5 times on each system, on the throwaway branch only.

## Addendum 8: results of addendum 7, and a race in its own test (2026-12-22)

Run 51180483710, B = 36af7737f, workflow `gap.yml` in the scratch folder of addendum 2. Every rule is met on both systems.

| Check | windows-latest | ubuntu-24.04 |
| --- | --- | --- |
| G1 found alive before its record, 10 | A 0, B 10 with the live runner's record | the same |
| G2 lost the race, 5 | A 5 with the killed runner's record, B 5 with the winner's | the same |
| G3 killed before its record, 5; stays, 2 | a new runner 32 to 39 ms after the kill; error after 10.01 to 10.02 s | 114 ms; 10.03 s |
| G4 normal start, median | A 27.9, B 28.0 ms; +0.0 [-0.1, +0.1] | A 31.8, B 31.9 ms; +0.0 [-0.0, +0.0] |
| G4 on a live runner, median | A 4.6, B 4.7 ms; +0.1 [+0.1, +0.1] | A 15.7, B 15.7 ms; 0.0 |
| G4 B on a live runner of A (reported only) | 48 ms, `tasklist` | 15.7 ms |
| G5 `runner.on-*` | only the live runner's, then none | never any |
| G6 tests, clippy, fmt | pass | pass, f04 too on this machine |
| G7 four mutations | each fails its test | each fails its test |
| G8 `runner-lifetime.spec.ts`, whole, 3 | 3 of 3 | 3 of 3 |

**A race in the new test.** Under the mutation `ensure_holder_f1239.old` on ubuntu, H2 and H3 failed as they should, but H1
failed in its set-up: "Text file busy". The test copied its program and started the copy while a process started by a
parallel test still held it open for writing. With the change in place it did not occur, but it would now and then. The test
now makes a link on Unix; what it checks is unchanged.

**Registration of its repeat, before the run.** `ensure_holder_f1239`, all its tests, 40 times on each system: 0 failures. The
mutation `old` once on each: H2 and H3 fail and no other test does; the mutation `wait` once on each: H1, H2, H4 and H5 fail and
no other. Clippy and fmt pass. Beside them, without a rule: `runner_wfix` f04 with 200000 steps, 5 times on each system.

## Addendum 9: the repeat of addendum 8 (2026-12-22)

Run 51185322519 on 1f401b03e, workflow `repeat.yml` in the scratch folder of addendum 2. Every rule is met.

- `ensure_holder_f1239` passes 40 of 40 on windows-latest and 40 of 40 on ubuntu-24.04. Clippy and fmt pass on both.
- The mutation `old` fails H2 and H3 only, `wait` fails H1, H2, H4 and H5 only, on both systems.
- `runner_wfix` f04, measured for a separate item: 3 s after the restart the solver is at step 21000 to 30000 on windows and
  36000 to 54000 on ubuntu, by the machine. With the test's 40000 steps the run is over on the faster ubuntu machines (20 of
  20 failures in addendum 6) and not on the slower one (it passed in addendum 8). With 200000 steps 5 of 5 pass on each
  system, 13 to 36 s each; with 400000, 5 of 5 on each, 35 to 54 s. The test is not edited.

What stays: a runner of an older version found between its lock and its record is answered at once on Windows.

## Addendum 10 (2026-12-23): two approved edits

- `measured()` of `run-control.spec.ts` (the maintainer's answer of 2026-12-23, item 22 (as the lead's list of that day records it)): applied in commit 7b45d4040. Here it is
  type-checked only (`npm run typecheck` passes); the spec runs in the landing.
- `runner_wfix` f04 with 200000 steps in place of 40000 in release (the maintainer's answer of 2026-12-23, item 25 (as the lead's list of that day records it)):
  commit 8115c447f. It passed here in one run of the whole file.

F-1239 stays **partial**: neither edit gives the runs its acceptance asks for.
