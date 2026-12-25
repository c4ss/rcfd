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
