# ADR 1551: F-1239 registration: a run folder that is still being copied is read again

Status: **REGISTERED 2026-12-25, written before any code and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the lead's task of 2026-12-25 (given as text: every end-to-end test of the staying parts of the Studio that failed and later passed without a change of code since 2026-12-20 gets a named cause) and under [the rules](../process/agent-rules.md), version 8. It follows ADR 1244, ADR 1289 and ADR 1545. Base: main at 7fb274e7e.

Size (agent): done; 0; 0; 1; 250000

## What was read

284 finished Studio jobs of CI (144 Ubuntu, 140 Windows), 2026-12-20 12:16 to 2026-12-25, with their logs, and the traces that were kept. The table of all failing tests goes in the addendum with the results. One failure is a defect of the program that is still on main:

`project.spec.ts:155`, "edits made outside the Studio show within 2 s", failed twice on Ubuntu (jobs 157513051446 and 159474055626), both times at line 180: a run folder copied into the project is not in the run table within 2 s. The page's text at the end of the test names the reason, the same in both: the home lists an issue, "runs/r-20261116T120000-f805/run.json: EOF while parsing a value at line 1 column 0", and the run as failed to read.

## The cause, from the source

The test copies the folder and then writes `run.json` anew, so the file is empty for a moment. The Studio read the project in that moment. By then it had taken the news from the feed, and no more came:

- The Studio reads its lists again only when `read_feed` has a new entry (`ProjectSession.poll`, `src/main/project/session.ts`), or, for the run list, while a run is active.
- The feed makes entries of a run only from new lines of its `events.jsonl`. Every other change under `runs/` is seen by its watcher and dropped (`feed.rs`, step 4 of `Feed::poll`).

So a run that was read too early stays an issue until something else in the project changes or the person presses "Read again". **This is a defect a person sees:** they copy a run folder into the project by hand. `events.jsonl` comes before `fields/`, `run.json` and `status.json` in the order of names, and `fields/` can take long. Runs made by the runner are not affected: it writes `run.json` in one step before the first event.

## The repair

In `ProjectSession`: when a reading of the feed brings nothing new and the last list names runs that could not be read, the size and time of their `run.json`, `status.json` and `metrics.json` are compared with those before the last such attempt. If they differ, the lists are read once more. A run that stays broken costs one more reading of the lists, and after that three file queries per run (at most 20 runs, the engine's limit of the list) at each reading of the feed.

Nothing changes for a project whose runs can all be read. The feed and the engine are not changed: a new kind of entry would reach every client.

## Checks

| Check | What | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| C1 | new `tests/unit/run-copied-f1239.spec.ts`, the session on a real folder with a server that stands in for the engine and a feed without news: (a) a run whose `run.json` is finished later; (b) the same for `status.json` | the run is listed without a feed entry, 2 of 2 | the defect | met | none | code verification |
| C2 | the same file: a run that stays broken, 30 readings of the feed | the lists are read at most 2 times after the opening | own limit: no endless reading | 1 | 1 | code verification |
| C3 | new `tests/e2e/run-copied-f1239.spec.ts`, packaged Studio and engine: a run folder with an empty `run.json`; the issue is shown; 3 s later the file is written whole | the run is in the table and the issue is gone within 2 s of the write | `project.spec.ts:155` has 2 s for an edit made outside | below 1 s | 1 s | code verification |
| C4 | C1 and C3 on the base | both fail | the lead's rule: a test that fails without the repair | as stated | none | code verification |
| C5 | the committed mutation, which takes the comparison out | C1 fails | rule 16 | caught | none | code verification |
| C6 | the existing Studio tests on both systems | pass, none edited | the lead's rule | pass | none | unchanged default output |
| C7 | typecheck; `process_report.py --check` | pass | rule 7 | pass | none | unchanged default output |

Decision: the repair is `done` if C1 to C7 are met. F-1239 stays `partial`.

## Not covered

- Other changes under `runs/` that no feed entry tells, such as a changed `metrics.json` of a run that was read well.
- The tests of the frozen pages.

## Addendum 1 (2026-12-25): results

| Check | Measured | Met |
|---|---|---|
| C1 | (a) and (b) pass, 3 of 3 each (hosted run 51770890177, Ubuntu) | yes |
| C2 | 1 more reading of the lists in 30 readings of the feed, 3 of 3 | yes |
| C3 | the run is in the table 118, 222 and 241 ms after the write, 3 of 3 | yes, on Ubuntu; both systems in the pull request |
| C4 | on the base C1 (a), C1 (b) and C3 fail, 9 of 9 (same run) | yes |
| C5 | the committed patch is run by the mutations job of the pull request | see there |
| C6 | run by the checks of the pull request | see there |
| C7 | typecheck and `process_report.py --check` pass | yes |

### Every Studio test that failed since 2026-12-20

284 finished Studio jobs of CI, 144 on Ubuntu (U) and 140 on Windows (W), 2026-12-20 12:16 to 2026-12-25. "Same code": how many of the failures have a pass of the same commit on the same system.

**The parts that stay**

| Test | Failed | Same code | Cause and evidence | State |
|---|---|---|---|---|
| `project.spec.ts:155` | U 2 | 0 | this ADR: the page's text of both failures | repaired here |
| `claude-code.spec.ts:193`, line 229 | U 1 | 1 | the test's own race, below | text below, for the maintainer |
| `canvas-f1008.spec.ts:162`, line 291 | W 1 | 0 | **not found**, below | open |
| `canvas-f1151.spec.ts:193` | U 5, W 8 | 5 | ADR 1289 and ADR 1545 | repaired; the text of ADR 1545 waits for the maintainer |
| `canvas-f1150.spec.ts:167` | W 8 | 3 | the test focused in two calls and a swap came between (ADR 1289, K4) | all 8 before 9544600ce |
| `runner-lifetime.spec.ts:259`, `:240` | W 5, W 2 | 1, 0 | `ensure` came back before `runner.json` was written (ADR 1244) | all 7 before 3309b2a6a |
| `canvas-f977.spec.ts:261`, `canvas-f978.spec.ts:227` | U 1, U 1 | 1, 1 | the page stops in the graphics lock (ADR 1475): both traces end with the start of new views (three messages of three.js) and hold no answer of the page after them | both before 45b0a1a63 |
| `runs.spec.ts:231` (G7) | U 12, W 8 | 0 | line 274, 10 times: the time of a reading (ADR 1289); line 334, 10 times: "1.34e4" for a whole count, no flake | before f975df45b; before 7859eb2b9 |
| `quiet-f995.spec.ts:371` | U 14 | 0 | the picture of a transparent window on Linux (ADR 1289) | all 14 before 4412b6303 |
| `project-states-f1370.spec.ts:208` (H4) | U 21 | 0 | Linux writes the core dump first (ADR 1475 addendum 3, ADR 1514), no flake | all before aefece67f |
| `graphics-lock-f1382.spec.ts` R5d, R5e, R8 | W 20, W 20, U 16 | 0 | faults of the new tests on hosted machines (ADR 1475), no flake | all before aefece67f |
| `canvas-f1239.spec.ts:122` | W 3 | 3 | a repair of 2026-12-20 that ADR 1289 replaced | never on main |

One more hung page, job 158218615380 in `canvas-f1151`, is before 45b0a1a63 too. No trace was kept then, so its cause is probable, not proven.

**The frozen pages** (no work): `responsiveness.spec.ts:260` W 25; `run-control.spec.ts:372` U 12, `:268` U 10 and W 2, `:324` U 3, `:197` U 1; `provenance.spec.ts:252` U 7, `:379` U 1; `a11y.spec.ts:280`, `:299`, `:326` U 1 each; `idle-frames.spec.ts:153` W 1.

**Failed on both systems for the code of one branch**, no flake: `shell.spec.ts:36`, `capabilities.spec.ts:175`, `diverged-f1367.spec.ts:151`, `run-list-f1403.spec.ts:97`, `provenance.spec.ts:104`, and the planted test of F-992.

### claude-code.spec.ts:193: the test's own race

The test presses Restore, waits until the case is in the list and then reads the journal once. The engine moves the file first and writes the journal line after it (`restore_trash`, `trash.rs`); the feed is made for that order (`EXTERNAL_WAIT`, `feed.rs`). The kept trace has the case in the list 198 ms after the wait began and the reading of the journal at once after it. With 500 ms put before the engine's line, the old text fails 3 of 3 and the text below passes 3 of 3; on the unchanged engine the new text passes 20 of 20 (hosted run 51770959361). It failed once in the 284 jobs.

### canvas-f1008.spec.ts:162: no cause

One of 280 runs: snapshot 9 was drawn 2117 ms after the test saw it in the store, against 1600 ms. The next largest value of all runs is 491 ms and the median about 315 ms. The page was alive: it answered the test 141 times in the 12.1 s of the test, the usual rate. No trace was kept at that time. By the rule of F-1239 a test with no reproduced cause is not repaired. A failure from now on leaves a trace.

Existing tests, goldens and mutation patches edited: none. New F ids: none.

Size (actual): done; 0; 0; 1; about 350000

Decision by the registered rule: the repair is **done** once C5 and C6 are green in the checks of the pull request. F-1239 stays `partial`.

## Open questions for the maintainer

1. May lines 228 to 230 of `claude-code.spec.ts` get the text below? Options: (a) yes; (b) leave them and accept a failure now and then. Recommendation: (a). What is asserted stays the same.

Old:

```ts
  const journal = readJournal();
  expect(journal.filter((j) => j.who === 'restore_trash').map((j) => j.actor?.client)).toEqual(['studio']);
  expect(journal.filter((j) => j.who === 'new_case').map((j) => j.actor?.client)).toEqual(['mcp']);
```

New:

```ts
  // the restored file shows before its journal line is there: restore_trash writes the line after the move, see ADR 1551
  await expect.poll(() => readJournal().filter((j) => j.who === 'restore_trash').map((j) => j.actor?.client)).toEqual(['studio']);
  expect(readJournal().filter((j) => j.who === 'new_case').map((j) => j.actor?.client)).toEqual(['mcp']);
```

## For the lead: roadmap entries

> F-1239 stays `partial`; the entry is in `docs/roadmap/proposals/1551-F-1239.json`.

## Addendum 2 (2026-12-26): the open question answered

The maintainer said yes on 2026-12-26: lines 228 to 230 of `apps/studio-web/tests/e2e/claude-code.spec.ts` have the text above. What
is asserted is the same; the journal is read again until the line of `restore_trash` is there. Checked by the Studio jobs of the pull
request that carries this addendum.
