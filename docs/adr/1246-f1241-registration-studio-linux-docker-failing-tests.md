# ADR 1246: F-1241 registration: the tests that fail in the workflow "Studio Linux test (Docker)"

Status: **REGISTERED 2026-12-20, written before any code of F-1241 and before any run of its checks.** Before this text
nothing was changed and no check was run; what was done is the reading below. Results go in addenda at the end; nothing
above them is changed after a run.

Written by Fable 5.2 (`claude-fable-5-2`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1241-studio-linux-docker.md` ([the brief](briefs/f1241-studio-linux-docker.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1241-studio-linux-docker`
on 4d11a634c. Item: F-1241. Scratch folder `E:/projects/cfd/w49i-work/f1241-studio-linux-docker-scratch`.

Size (agent): partial; 1; 0; 0; 20000

## Why

The workflow `.github/workflows/studio-linux-test.yml` has run five times, each on a Sunday schedule on main, and failed
each time in its step "docker run (docker/linux-test/run.mjs)". Its log gives counts only. F-1241 asks which tests fail
and why, for the fix, and for the workflow green in consecutive hosted runs of one commit.

## What was read

AGENTS.md, the rules and the brief in full; F-1241 in `docs/roadmap.json`; the workflow; `apps/studio-web/docker/linux-test/`
(`run.mjs`, `inside.sh`, `Dockerfile`); `tests/support/launch.ts`; the failing lines of the spec files named below. With
`gh`: the list of the workflow's runs (five, no other), the failed log of each and the artifact of each (Playwright's
`e2e.json`, `e2e.log`, `summary.txt`). Every run had one worker and no retry.

The unexpected results of `e2e.json`, run by run (absent: the test did not exist yet):

| Test | 45022040346, 2bab1863b, 11-22 | 46265643512, 5bc1acaa4, 11-29 | 47652759312, c7260ba40, 12-06 | 49149881813, c7260ba40, 12-13 | 50610499441, d265e05c0, 12-20 |
|---|---|---|---|---|---|
| `responsiveness.spec.ts:260` | failed | failed | failed | failed | passed |
| `claude-code.spec.ts:177` | failed | passed | passed | passed | passed |
| `run-control.spec.ts:268` | passed | failed | passed | passed | passed |
| `provenance-stall-f1000.spec.ts:66` | absent | failed | passed | passed | passed |
| `structural-run-f990.spec.ts:146` | absent | failed | passed | passed | passed |
| `quiet-f995.spec.ts:371` | absent | absent | failed | failed | failed |
| `runs.spec.ts:231` (G7) | passed | passed | passed | failed | failed |
| `canvas-f1151.spec.ts:193` | absent | absent | passed | passed | failed |

The three of d265e05c0, with what the report says:

1. `quiet-f995.spec.ts:371`, "E2 and E3 (visits)": `page.screenshot` times out after 30 000 ms at line 140, called from
   line 386, which is the photograph of the first exported page opened offline (`openOffline`, a second window made with
   `show: true, opacity: 0, focusable: false`). The live photograph of the same view at line 380 was taken. The test ran
   34.3 s in each of the three runs: the same place each time, 3 failures of 3 since the test was added (F-995, ADR
   1056, 2322185da of 2026-12-05, first in a run at c7260ba40).
2. `runs.spec.ts:231`, G7: the poll at lines 262 to 274 (the step shown after the Studio was closed and started again
   lies between the runner's step before and after the reading, and above the step at closing) is false for 10 000 ms.
   Passed at c7260ba40 on 12-06 and failed at the same commit on 12-13: intermittent, not begun by a commit between
   two runs.
3. `canvas-f1151.spec.ts:193`, S1: `page.waitForFunction` at line 266 times out after 60 000 ms (the shown view of a
   following panel never shows the mesh grid, the fixed range and the derived picture together). Passed twice at
   c7260ba40, failed at d265e05c0: the first failure in this workflow; the test dates from fa476b05e (2026-12-05).

All three, and `responsiveness.spec.ts:260` and `run-control.spec.ts:268` of the earlier runs, are in the list of
intermittent Studio tests that F-1239 (ADR 1244) is given to diagnose and fix. The lead's instruction for this item:
a failure that is one of F-1239's is named here and left to that item. ADR 1235 recorded `quiet-f995.spec.ts:371` and
`runs.spec.ts:231` failing in the ubuntu-24.04 studio-web job of CI run 50058317997 too, so neither is special to the
container.

One defect of the container files was found in the reading. Each run's log ends "no summary.txt: the container ended
before writing it", yet the artifact holds a `summary.txt`, without the line `source: <commit>` that `run.mjs` adds.
The container writes the file as root into the mounted folder; on the hosted runner `run.mjs` runs as another user,
its `writeFileSync` on the root-owned file throws, and the `catch` prints the wrong message. It fails no test.

## Sources

No algorithm and no reference value. No vendor document was read.

## Design

1. No spec file, no product file and no workflow step is changed: every failing test is F-1239's.
2. `apps/studio-web/docker/linux-test/run.mjs`: the root-owned `summary.txt` is removed and written anew (the folder is
   the caller's own, so it may replace a file in it), in place of being rewritten in place.
3. Two hosted runs of the four spec files that failed in the last three runs, on their own, tell whether each failure
   needs the whole suite before it and whether it needs WebGL on the software rasteriser; the result is handed to
   F-1239 in the addendum. They change nothing.

## Checks

Hosted runs are dispatched on the branch `gate/f1241-studio-linux-docker` (the only thing pushed), at the head with the
change of design 2. SPECS below is `quiet-f995.spec.ts runs.spec.ts canvas-f1151.spec.ts responsiveness.spec.ts`.

| Row | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| A1 | the tests that failed in the five runs, named with file, line, the message and the runs they failed in | all 8 of the table above; the 3 of d265e05c0 with the first failing run | the acceptance, clause 1 | 8 | pass/fail | code verification |
| D1 | one dispatched run, `specs` = SPECS, `gpu_blocklist` = ignore (as the schedule): each of the four tests | none: the result of each is recorded | the brief ("with their cause") | quiet-f995 fails, the others unknown | none | code verification |
| D2 | one dispatched run, `specs` = SPECS, `gpu_blocklist` = keep: each of the four tests | none: the result of each is recorded | the brief | unknown | none | code verification |
| C1 | the log of D1 and of D2 holds the line `source: ` under `---- <out>/summary.txt` and not "no summary.txt"; the artifact's `summary.txt` begins `source: ` | both, in both runs | the header of `run.mjs` ("Results: <out>/summary.txt") | holds | pass/fail | code verification |
| G1 | the whole workflow, `gpu_blocklist` = ignore, no `specs`, dispatched twice in a row on one commit | 2 of 2 green, 0 failed in unit and e2e | the acceptance (at least 2) | not reachable before F-1239's fixes are in this branch's base | pass/fail | code verification |
| G2 | the local docker run (`npm run test:linux-docker`) | exit 0 | the acceptance | not run unless 8 GB are free and G1 is green | pass/fail | code verification |
| C3 | `git diff --name-only 4d11a634c..<head>` | `apps/studio-web/docker/linux-test/run.mjs`, files under `docs/adr/` and `docs/roadmap/proposals/1246-F-1241.json` only | rule 3, the brief | as the limit | pass/fail | unchanged default output |
| P1 | `python scripts/process_report.py --check`; `git apply --check` of every tracked `*.mutation.patch`; `python scripts/roadmap_proposals.py check` | exit 0, except a generated file that is only not current | rule 7, the brief | exit 0 | pass/fail | code verification |

G1 is run only once the three tests of d265e05c0 are fixed on this branch's base by F-1239; a run before that would
fail by the tests this item is told to leave. Each of D1, D2 is made once. No fmt or clippy: no crate is touched.
`npm test` in `apps/studio-web` is not run: the brief forbids the packaged suite on Windows today, and `run.mjs` is not
read by any test.

## Negative controls and mutations

- **N1** (the negative control of C1): the log of run 50610499441 ends with "no summary.txt" and its artifact's
  `summary.txt` begins `image: `.
- **M1** (the mutation, design 2 undone) is that same state. It is not committed as a `.mutation.patch`: no test stands
  beside `run.mjs`, and the fault shows only where the container's root is not the caller. Recorded as a deviation from
  rule 16.

## Decision rule

Done if A1, C1, C3, P1, G1 and G2 hold. Partial if A1, C1, C3 and P1 hold and G1 or G2 is not run or not met because
tests of F-1239 still fail. Todo otherwise.

## Not covered

The root cause of each of the three failures below what the report and D1, D2 show: Playwright traces are not kept by
this workflow (F-992 is open), and the fix is F-1239's. The 22 skipped tests of the run. The `bench` input. The job
`linux-test` of `studio-installers.yml`, which uses the same container.

## Amendment 1 (2026-12-20): the acceptance was made stricter after D1 and D2

The lead rewrote the acceptance of F-1241 in commit 26257f6de (merged into this branch as bb79708e9) on the
maintainer's word that the definition of success be strict. The new acceptance replaces the numbers of the brief and
of the table above. **Made before this amendment, under the registration as first written:** the reading of the five
scheduled runs (A1), the change of `run.mjs` (2aa01d41f), and the two dispatched runs D1 (50623868162) and D2
(50623894692), both at 2aa01d41f. No run was made after it. Nothing above is changed; these rows replace A1, G1, G2
and the decision rule:

| Row | Check | Limit | Source of the limit | Kind |
|---|---|---|---|---|
| A1' | every test that failed in the workflow's last ten runs on main (there are five runs in all) | each named with the first commit on which it failed and its cause in the code or the container, reproduced on demand or at a measured rate; a symptom is not a cause | the acceptance, clause 1 | code verification |
| G1' | the whole workflow dispatched ten times on one commit, retries 0, a re-run counted as a failure | 10 of 10 green; the same e2e test count as before the fix (395 on d265e05c0: 370 passed, 3 failed, 22 skipped) and no added skip | the acceptance, clause 2 | code verification |
| G2' | the local docker run | 3 of 3 exit 0 | the acceptance, clause 3 | code verification |

Decision rule: done only if A1', G1', G2', C1, C3 and P1 hold; a failure left to F-1239 leaves the item partial.

## Addendum 1: results (2026-12-20)

| Row | Limit | Measured | Met |
|---|---|---|---|
| A1' | name, first failing commit and cause of each | 8 tests named with the runs they failed in (the table under "What was read"); for none is a cause in the code or the container shown: what is recorded is where each stops and, from D1 and D2, what it does and does not need | no |
| D1 | recorded | 50623868162, ignore: e2e 5 passed, 2 failed, 3 skipped | recorded |
| D2 | recorded | 50623894692, keep: e2e 3 passed, 3 failed, 4 skipped | recorded |
| C1 | `source: ` line in log and artifact, no "no summary.txt", both runs | both runs: the log has `---- .../summary.txt` then `source: 2aa01d4`, no "no summary.txt"; each artifact's `summary.txt` begins `source: 2aa01d4` (N1: run 50610499441 had the wrong message and began `image: `) | yes |
| G1' | 10 of 10 | not run: the tests left to F-1239 still fail | no |
| G2' | 3 of 3 | not run | no |
| C3 | `run.mjs`, `docs/adr/`, the proposal | those, and the files of the lead's merged commit 26257f6de | yes |
| P1 | exit 0 | `process_report.py --check`: only `docs/adr/index.md` not current (the lead's); `git apply --check`: 348 of 350 patches apply, `apps/studio-web/tests/e2e/canvas-f1150.spec.mutation.patch` and `crates/rcfd-fv/tests/overset_fingerprints_adr0748.mutation.patch` do not, neither touching a file of this item; `roadmap_proposals.py check` of the proposal (base 26257f6de, the commit that rewrote the acceptance): exit 0 | yes, with those named |

### For F-1239: what D1 and D2 show, test by test

D1 and D2 ran four spec files alone (10 tests), one worker, no retry, at 2aa01d41f (the product of d265e05c0).
"ignore" is `--ignore-gpu-blocklist`, WebGL 2 on llvmpipe, as the schedule runs; "keep" has no WebGL.

| Test | Whole suite, ignore (five scheduled runs) | D1: four files, ignore | D2: four files, keep | Needs the suite before it | Needs software WebGL |
|---|---|---|---|---|---|
| `quiet-f995.spec.ts:371` | failed 3 of 3 since added, 34.3 s each | failed, 34.2 s, the same `page.screenshot` timeout at line 140 from line 386 (the first exported page opened offline; the live photograph at line 380 was taken) | not reached: E1 at line 266 failed first (click on the tab "Runs" at line 315 timed out) and the file is serial | no: 4 of 4 on Linux with WebGL, on demand | not shown: without WebGL the file stops earlier |
| `responsiveness.spec.ts:260` | failed 4 of 5 (frames of 152 to 190 ms against 150) | failed: frames of 165, 206 and 156 ms in the three passes, one long task of 114 ms | failed otherwise: "timed out waiting for the small run drawn" (line 264), which is the field view without WebGL | no: 5 of 6 with WebGL, alone or not | the measured miss is with it; without it the test cannot draw |
| `runs.spec.ts:231` (G7) | failed 2 of 5 (the last two) | passed, 14.6 s | passed, 13.6 s | not shown: 2 of 7 in all, 0 of 2 alone | no sign of it |
| `canvas-f1151.spec.ts:193` | failed 1 of 3 (line 266) | passed, 25.2 s | failed at another place: `waitForFunction` at line 247, 60 s, before any choice is made | no for the line 266 failure being reproduced (it passed alone); 1 of 4 with WebGL | the line 247 failure is the one without WebGL and is a different one |

`quiet-f995.spec.ts:371` is the only one that fails on demand: any Linux run with `--ignore-gpu-blocklist` of that file
reaches the same timeout. The second window is made in the spec (`openOffline`, lines 192 to 204), not by the product;
whether the page never paints under Xvfb or the capture itself hangs is not shown by a report without a trace. The
failures of D2 at `quiet-f995.spec.ts:266` and `canvas-f1151.spec.ts:247` are new observations of the run without
WebGL, which the schedule never makes; ADR 0801 Addendum 19 lists the specs that cannot pass there.

Deviations: M1 not committed as a patch (registered). Not run: G1', G2', `npm test`, any local docker run.

Size (agent), actual: partial; 1; 0; 0; about 60000.

Decision by the rule of amendment 1: **partial**. C1, C3 and P1 hold; A1' is missed (no cause shown, only where each
test stops and its rate), and G1' and G2' were not run because every failing test is left to F-1239.

### Open questions for the maintainer

None.

### For the lead: roadmap entries

Status: partial.

> ADR 1246, 2026-12-20, partial: the eight tests that failed in the workflow's five runs are named with the runs they failed in, all left to F-1239 with no cause shown; of the three of d265e05c0, quiet-f995:371 fails on demand in four spec files alone (page.screenshot of the exported page, 4 of 4), runs:231 and canvas-f1151:193 passed alone; run.mjs now writes summary.txt with its source line on a hosted runner (confirmed in runs 50623868162 and 50623894692); no green run was made.

> gap: No cause in the code or the container is shown for any failing test (quiet-f995:371 fails on demand; runs:231 at 2 of 7, canvas-f1151:193 at 1 of 4, responsiveness:260 at 5 of 6, all F-1239's). Not run: 10 of 10 hosted runs of one commit and 3 of 3 local docker runs, which wait for F-1239's fixes.

## Addendum (2026-12-26): the run with 58 failures had no Chromium switches

Run 52007987948 (dispatched on `f1471-run-roots`, `gpu_blocklist` left at its default "keep") ended with 293 passed, 58 failed and 143 skipped. Read from its reports, no new run:

- **The switches explain the 58.** The run says "chromium switches for the tests: none". 44 of the 58 passed in this container in the scheduled run 50610499441, which had `--ignore-gpu-blocklist`; one more, `canvas-f1151.spec.ts:193`, failed there by a race of the test, whose text was changed since (F-1239, pull request 1442). The other 13 are newer than that run. All 58 pass in `ci.yml`'s Ubuntu job (job 160651942895) with `--ignore-gpu-blocklist --enable-unsafe-webgpu`. For the 13 newer ones this rests on that job alone, not on the container.
- **Nothing points to the container.** No test reports a crash of the Studio or a lack of memory or space; the two "browser has been closed" follow the tests' own time-outs. There is no limit of one hour: the suite ran to its end in 3605 s, of which the failing tests waited 2710 s.
- **The temporary folder of PR 1448 plays no part.** `run.mjs` does not pass `TMPDIR` into the container, so the tests use the container's own `/tmp`.

Changed: `run.mjs` passes both switches of `ci.yml` unless `--gpu-blocklist=keep` is given, and a dispatched run has "ignore" as its default. The scheduled run gets the second switch with it. The hosted run that checks this is recorded in the pull request.
