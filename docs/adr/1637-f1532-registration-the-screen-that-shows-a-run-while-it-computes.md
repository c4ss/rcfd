# ADR 1637: F-1532 registration: the screen that shows a run while it computes

Status: **REGISTERED 2026-12-27, written before any code of F-1532 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1532-progress-screen.md` ([the brief](briefs/f1532-progress-screen.md)). It is the follow-up `progress-screen` of [ADR 1625](1625-f1521-registration-the-studio-as-screens-only.md), D9. Rules: `docs/process/agent-rules.md`, version 10.

Size (agent): done; 0; 0; 1; 700000

## The maintainer's words

Screens are "for displaying progress and results".

## What was read

The rules, the guardrails, ADR 1533, 1543, 1552, 1595 and 1625; `windows.rs`, `windows/probes.rs`, `windows/stage.rs`, `value_state.rs`, `queries.rs` and `series.rs` of rcfd-workspace; what the runner writes of a run (`runner.rs`, `store.rs`, `records.rs`) and what the solver says at its start and end (`runctl.rs`, `sim.rs`); the Studio's project session, the page of curves and the plots.

**Today.** Residuals and watched values are recorded in `runs/<id>/residuals.jsonl`, one line a step, and `read_residuals` gives them. No screen shows them. The change feed names a run when it has stored fields or changed its state, not when a line was added.

## Design

**D1, a kind of scene.** A window's scene has either `objects` or `chart`:

`{version: 1, chart: {of: "progress", run: "<run id>", watch?: [<1 to 8 names of watched values>]}}`

`open_window` takes it with no new tool, argument or schema, since its `scene` is an object already. Without `watch` the first four by name are shown, and the answer names the rest in `left_out`. The run needs no stored fields. The window's file, the limit of four, place, pin, close, return and the start of a Studio are those of every window. `change_scene` changes only the place of such a window, and `place_probe` does not take it: 1004, as for a window of curves. A run or a name that is not there is refused with what is possible (1003) before anything is written, also when a closed window comes back.

**D2, what a chart is.** `list_windows` gives an open window of this kind a member `chart`. Nothing in its form is about residuals, so that later screens (an efficiency map, a torque curve, the history of runs) are another `of` with the same page:

- `run`, `state`, and `says`: the state in a sentence;
- `unusual`: sentences, empty when there is nothing;
- `x`: `{name, unit}`, one axis for all plots;
- `plots`: a list of `{name, unit, log, limits: [{name, value}], series: [{name, x, value}]}`: the last value of each named series and where it is. A limit is drawn as a line. `unit` is null where the engine does not know it.

The points come with `sample_field {window, history: true, max_points?}`, which gives probes their histories today: each series then has `points: {x, y, of}`, thinned by `decimate_minmax`, which keeps the first, the last and the extremes.

**D3, progress.** The plots are the residuals on a log scale, with the case's targets as limits for a steady run, and one plot for each watched value. The axis is the time for a run in time, else the iteration. The unit of a watched value is the one the solver gives its report. Further members: `step`, `time`, `elapsed_s` and `left`.

- `elapsed_s` is the solver's own number once it has ended. Before that it is the time from its `start` event to the last `status.json`, less the pauses that `events.jsonl` records.
- `left` is `{seconds, to, at_most}`, or null without a basis. With `d` the part of the way done since the first recorded line and `r` the part left to the end the case names, it is `elapsed_s * r / d`: the mean speed so far is taken to last. The end is `solver.end_time` for a run in time; for a steady run it is `solver.max_iterations`, which it may not need, so `at_most` is true. The run's `max_steps` counts when it comes first. There is none before 10 further steps are recorded, unless the run is running, for a run with more than one start (a chain), or for a case that does not read.

**D4, the words.** `says` begins with the state, the step, the time so far and the time left. After it stands, for a run that is not simply running, the sentence of `value_state` as ADR 1595 gives it. `unusual` has the reason the runner recorded for a failed run, a divergence among them, and the messages of the notices of `value_state`, so a turbulence that ran away, a growing residual and the others are said in the solver's words. No new judgement is made.

**D5, reading.** The engine keeps what it has read of a run's lines and reads on from there, up to the last whole line; a file that became shorter is read again. So a look each second costs the new lines, not the file.

**D6, live.** While an open window shows the progress of a run that has not ended, the project session reads the windows again each second (`RUN_POLL_MS`), and at once when the feed reports the run's state. It stops with the run. Windows of other kinds are read as before.

**D7, the page.** `ProgressPage` is `CurvePage` for charts: the sentence, what is unusual, the plots with their legends, the pin, Stop with its question, "Follow Claude" and what was given back. It has no clock: it shows the run's newest line. The clock of the other windows does not see a chart's run, so nothing changes there.

**D8, zoom.** One range of the axis for all plots, held by the page. The wheel zooms about the pointer, a drag over a plot shows that part, and with the focus on a plot `+`, `-`, the arrows and `0` do the same. A zoomed page keeps its range while the run goes on; "Reset view" follows it again. The height follows what is seen, and a value is never clamped. A zoom shows the points that were read, at most 1000 of each series.

**D9, the description.** Claude learns of the kind from `open_window`'s description, which is in a golden. That change is handed to the lead as a patch. Until it is applied the kind is described in [the tools' page](../mcp-tools.md) only. So is `chart` in the list of possible keys of a scene, which an existing test pins.

## Checks

"Hosted" is as in ADR 1533. R: `progress_f1532.rs`. U: `progress-f1532.spec.ts`, unit. E: the same name, on the packaged Studio.

| Check | What | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| L1 (R) | the values of `chart` and of its points against the lines of `residuals.jsonl`, for a steady run and one in time | equal, bit for bit; the last always there | acceptance of `progress-screen` | equal | none | code verification |
| L2 (R) | the file grows between two looks, has half a line at its end, becomes shorter | what a fresh engine gives | D5 | equal | none | code verification |
| L3 (R) | `elapsed_s` and `left` of written runs: steady, in time, paused in between, `max_steps`, continued | the numbers by hand | D3 | 1e-12 relative | none | code verification |
| L4 (R) | the cases without a basis: 9 steps, paused, ended, two starts | null | D3 | null | none | code verification |
| L5 (R) | the words for a run that waits, runs, is paused, met its rule, did not, ran away, failed | state, step and the sentences of `value_state` | D4 | equal | none | code verification |
| L6 (R) | a wrong run, kind, name, key; `objects` or `camera` beside `chart`; 9 names | 1003 at the key with what is possible; no file | D1 | all | none | code verification |
| L7 (R) | limit of four, pin, close, return, return after the run is gone, a scene in its place and back, `change_scene`, `place_probe` | as D1 | acceptance | all | none | code verification |
| L8 (R) | tool and command line | the same answer | G16 | equal | none | code verification |
| L9 (R) | the clock of `list_windows` with and without a progress window beside a scene | equal | D7 | equal | none | unchanged default output |
| L10 (U) | the session: reads each period while the run is open, and not after its end nor for other windows | as D6 | D6 | all | none | code verification |
| L11 (U) | the range over a table: about the pointer, drag, keys, both ends, a growing run | as D8; every seen point in the axis | D8, the range rule of F-811 | all | none | code verification |
| L12 (E) | `open_window` with no Studio starts one with the progress of a running case; a step in the file until it is on the page, at least 6 times | 3000 ms each | ADR 1543 P12 | 1500 ms | 2 | code verification |
| L13 (E) | the legend's numbers against the file; zoom by wheel, drag and key, kept while the run goes on; reset; pin; Stop | as D7, D8 | acceptance | all | none | code verification |
| L14 | existing tests and goldens | pass, none edited | acceptance | pass | none | unchanged default output |
| L15 | clippy with `-D warnings`, fmt, type checks, `process_report.py --check` | pass | rules | pass | none | unchanged default output |

**Planted faults**, each a patch beside its test: the pauses counted as computing (L3); half a line taken as whole (L2); the session that does not look again while the run computes (L10).

## Decision

`done` if L1 to L15 are met and every planted fault is caught; else `partial` with the misses named. The patch of D9 does not decide.

## Not covered

Other sources of a chart than the progress of one run. Several runs in one chart. A zoom that reads finer points from the engine. The estimate for a run whose steps become slower or faster: it is the mean so far. How the screen looks to a person.

## Addendum 1 (2026-12-27): the two approved changes of D9

Asked for three changes of the Studio, two of them for this record, the maintainer answered on 2026-12-27: "yes to all three studio changes". Applied here, and nothing beyond:

- The description of `open_window` gains one sentence of 295 bytes, which tells Claude of the kind, and `tools_list_project_f270.json` the same. The list with a project then has 98,091 bytes by calculation, the 97,796 of [ADR 1599](1599-f1463-registration-the-tool-list-stays-small.md), addendum 2, and these 295; the limit is 99,200. Test S1 of that record measures it.
- `chart` is in the list of possible keys of a scene, in `windows.rs` and in the expected list of `windows_f1421.rs`, line 528. That is the one existing test that this pull request edits, so L14 is met but for this approved line.

The third change is the switch of [ADR 1625](1625-f1521-registration-the-studio-as-screens-only.md), step 1, in a pull request of its own.

No check of this record has run yet.
