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
