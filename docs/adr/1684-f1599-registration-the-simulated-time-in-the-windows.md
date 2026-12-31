# ADR 1684: F-1599 registration: the simulated time in the windows

Status: **REGISTERED 2026-12-27, written before any code of F-1599 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1599-simulated-time.md` ([the brief](briefs/f1599-simulated-time.md)). Rules: `docs/process/agent-rules.md`, version 10.

Size (agent): done; 0; 0; 1; 250000

## The maintainer's words

"it's really hard to see the time in seconds or ms that has passed in the simulation - can only see iterations".

## What was read

`Clock.tsx`, the pages of a scene, of curves and of a chart, `PlotFrame.tsx`, the project session, the windows' stage and chart in rcfd-workspace, and ADR 1543, 1552 and 1637.

**Today.** The clock shows `t = 0.00213 s` in body size when a stored snapshot has a time other than 0, else `it 700`. A steady run is not named as one. No window of a scene knows the end of the run: `list_windows` does not give it. The end stands in `runs/<id>/case.snapshot` and in the settings of `run.json`, which the engine's `read_project_file` already gives the Studio.

## Design

**D1, the kind of a run.** In time, when the clock's or the chart's axis is the time or `simulatedTime` gives a number; steady, when `timeNote` says "none, steady"; else not known. A run that is not known to be in time is never given a time.

**D2, the end.** The session reads `case.snapshot` and `run.json` once for each run that an open window shows, and keeps `solver.end_time` and `solver.max_iterations`, with the settings given at the start over those of the case. Only a plain number in a form the reader knows counts. In any doubt there is no end, and the page names none. A failed read costs the end only, never the windows. For a run with `max_steps` no iteration limit and no time left is named, since it may stop sooner.

**D3, the unit.** s, ms or µs: the largest in which the end is at least 1; below 1 µs it is µs. Without an end the run's latest time stands for it, so the unit can then only grow while the run does. It is one function of the run, so all windows agree.

**D4, the words.** The main number is in the headline size:

| Run | Main | Small beside it |
|---|---|---|
| in time | `2.13 ms` `of 5 ms` | `step 1240` |
| steady | `steady, iteration 700` `of 800` | `no time passes in it` |
| not known | `step 700` | `not known whether time passes in it` |

Numbers go through the one glance formatter. In a progress window the same words stand above the engine's sentence, for the run's newest line.

**D5, the pace.** Only for a run in time that is running. In a window with a clock the page notes the time and `updated` of the run's status as they come. From at least 3 notes with a growing time over at least 10 s, and from none older than 5 minutes, it says `about 0.4 ms a minute` and, with an end and no `max_steps`, `about 6 min left`. A pause, an end or a time that falls starts the notes again. In a progress window the pace is worked out from the engine's `left`, which its sentence already says, so the two agree. Both are the speed so far, not a promise.

**D6, the slider.** For a run in time the clock takes a time, in the unit shown or with its own ("300 us"). Enter goes to the nearest stored snapshot by the same command as the slider, and says so when the time asked for is not a stored one. While the slider is dragged the time of the snapshot under it is shown at once. The times come from the run's store. Without them there is no field. The slider still counts snapshots, since they need not be evenly spaced.

**D7, the curves.** An axis of time is labelled in the unit of D3, `time, ms`. Only the labels change: the data and the attributes the tests read stay in seconds. `PlotFrame` takes the unit as an optional property, and without it draws as before, so the pages worked by hand do not change.

## Checks

"Hosted" is as in ADR 1533. U: `simtime-f1599.spec.ts`, unit. E: the same name, on the packaged Studio.

| Check | What | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| T1 (U) | unit and words over a table of ends from 1e-7 s to 1e6 s, with and without an end | those of D3 and D4 by hand | D3, D4 | equal | none | code verification |
| T2 (U) | the unit over every time from 0 to the end | one unit | acceptance, point 1 | 1 | none | code verification |
| T3 (U) | steady, not known, not started, a time of 0 in a run in time | as D1; no unit of time for the first two | acceptance, points 2 and 5 | all | none | code verification |
| T4 (U) | pace and time left of written notes | the numbers by hand | D5 | 1e-12 relative | none | code verification |
| T5 (U) | 2 notes, 9 s, a pause, an end, a time that falls, `max_steps`, no end | nothing said, or no time left | D5 | all | none | code verification |
| T6 (U) | a time typed: units, spaces, comma, wrong text, between two, beyond the ends | nearest snapshot, or refused in words | D6 | all | none | code verification |
| T7 (U) | the end from written cases: TOML, JSON, comments, a key in another table, a multi-line text, a setting over it, a value that is no number | the numbers by hand, or none | D2 | all | none | code verification |
| T8 (U) | the session: reads of a run's files over 5 looks; a failed read | 2 reads; the windows as without | D2 | all | none | code verification |
| T9 (E) | a stored flow in time in a scene and its curve: the number against the store's time, over all snapshots; one unit; the caption | equal to the digits shown; one unit; `time, ms` | acceptance, points 1 and 4 | equal | none | code verification |
| T10 (E) | a time typed that is stored, and one between | the nearest snapshot in both windows within 15 s; the second is said | D6 | all | none | code verification |
| T11 (E) | a steady run in a scene and in a progress window | the words of D4, with the case's limit | acceptance, point 2 | all | none | code verification |
| T12 (E) | the size of the main number against that of the step | at least 1.8 times | "at a glance"; 22 px to 12 px or less | 1.83 | 1.02 | code verification |
| T13 | existing tests and goldens | pass, none edited | acceptance | pass | none | unchanged default output |
| T14 | type checks, lint, `process_report.py --check` | pass | rules | pass | none | unchanged default output |

**Planted faults**, each a patch beside its test: the unit chosen from the time shown in place of the end (T2); a steady run treated as one in time (T3); the pace over a pause (T5).

## Decision

`done` if T1 to T14 are met and every planted fault is caught; else `partial` with the misses named.

## Existing tests that read the old words

None of them needs a change by this design, as read. `probes-f1422.spec.ts`, line 247, and `progress-f1532.spec.ts`, line 265, expect the caption `time, s`: both runs end at 1,000,000 s, so their unit is s. `clock-f1423.spec.ts`, line 283, reads "is between", which stays. The attributes of the clock, which the others read, stay. Should the hosted checks show another, its exact edit goes to the maintainer.

## Not covered

The engine's own sentence in a progress window stays in seconds, since an MCP answer does not change. The clock does not move between stored snapshots. A pace for a steady run: the progress window has the engine's time left. How it looks to a person.

## Addendum 1 (2026-12-27): a failed read is not kept

By the lead's review, before any run of the checks. D2 as first coded kept a failed read for good, so a window opened while the run's files were still being written would never have named the end. Now a failed read is forgotten and done again at the next look at the windows. T8 checks that too: after a failure one look finds the end, and the looks after it read nothing.
