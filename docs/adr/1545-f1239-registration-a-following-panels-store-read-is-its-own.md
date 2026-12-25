# ADR 1545: F-1239 registration: a following panel's read of its store is its own

Status: **REGISTERED 2026-12-25, written before any code and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the lead's task of 2026-12-25 (given as text: name the cause of the unsteady test `canvas-f1151.spec.ts:193`) and under [the rules](../process/agent-rules.md), version 8. It follows ADR 1053 (F-1151) and ADR 1049 (F-1148). Base: main at bd9fc6036.

Size (agent): done; 0; 0; 1; 400000

## What was read

The test failed twice in CI on Ubuntu, in two different ways. Both traces were read.

**Failure A** (main, run 51735750557, line 341, `[true, false]`). The mesh grid was not lost: the test's own line says that no sample after the choices failed to show them, in either panel. What was false is `c.live`: the run had ended (800 of 800 snapshots) before the choices in panel 1 were made. One click, on "Fixed colour range" in panel 0, took 22.6 s of a run of about 28 s. Playwright finds the button once and tries that same element again until it is shown and still. The panel swaps its two views about every 305 ms (71 intervals, 171 to 607 ms), so the element is out of sight half of the time; Playwright tries every 550 to 600 ms, nearly one whole turn of 610 ms, and met the hidden half again and again. A person does not have this difficulty: they press on a place, not on an element, and a press holds the swap (F-1164). **This is the test's own race.** It is not changed here; the proposed text goes to the maintainer.

**Failure B** (pull request 384, run 51704395939, attempt 1, line 283, 60 s). Panel 1 stayed at snapshot 791 of a finished run whose last is 799, for the 60 s until the end of the test, with one view left. Panel 0, of the same run, showed 799 after 0.13 s. **This is a defect a person sees:** a finished run's panel shows a picture that is not the last, and says nothing.

## The cause of B, from the source

`useFollowedStore` (`renderer/canvas/Canvas.tsx`) names each read of the store `canvas-follow-<run>-<state>/<step>-<tick>`, and cancels by that name when it reads again or goes. `cancelLoads` cancels every waiting read of the window with the name. Two panels that follow the same run count their ticks alike, so they use the same name, and one cancels the other's read. While the run is active the other tries again 250 ms later. Once it has ended there is no next time: the panel keeps what it had.

`useStore` in `renderer/workspace/RunWorkspace.tsx` names its reads in the same way (`ws-store-<run>-…`), and the canvas can hold two `run` panels of one run. `FieldViewport` numbers its views (`field-view-<n>`) and has no such fault.

That B happened in this way is not shown by its trace, which holds no data messages. Check C4 is there for that.

## The repair

Each read of the two hooks gets a name of its own, by a counter in the module, as `FieldViewport` does. Nothing else changes: the times of the reads, what a failed read keeps, and what is drawn.

## Checks

| Check | What | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| C1 | new e2e `canvas-follow-f1239.spec.ts`, packaged Studio and rcfd-mcp, every data request 5 s late (the tests' own delay, F-832): panel 0 follows a case, panel 1 its finished run with no snapshot named. While both first reads wait, the next run of the case is started, and panel 0 goes over to it | panel 1 shows the finished run's last snapshot, drawn | the lead's task: a new test that fails without the repair; the time to wait is no limit | as stated | none | code verification |
| C2 | C1 on the base | fails: panel 1 never holds a field view | the lead's task | as stated | none | code verification |
| C3 | the committed mutation, which gives the canvas's reads their old names | C1 fails | rule 16 | caught | none | code verification |
| C4 | hosted Ubuntu, scratch file: runs of 80 snapshots followed by six panels, 60 rounds on the base and 60 on the branch; the main process notes each open, cancel and answer of the data port | branch: no panel left behind the last snapshot 3 s after the end, and no read cancelled by another panel. Base: counts, and for each panel left behind whether its last read was cancelled by another panel | own way of measuring; 3 s is 12 periods of the store's reading (250 ms) | base: a few of 360 panels | none | code verification |
| C5 | the existing Studio tests | pass, none edited; `canvas-f1151.spec.ts:193` named if it fails at line 341 (failure A) | the lead's task | pass | none | unchanged default output |
| C6 | `npm run typecheck`; `process_report.py --check` | pass | rule 7 | pass | none | unchanged default output |

Decision: the repair is `done` if C1 to C3, C5 and C6 are met and the branch's part of C4 is met. If C4 shows no panel left behind on the base, B's cause is named from the source and from C1, and that is said. F-1239 itself stays `partial`: its other tests are not touched here.

## Not covered

- A last read that fails for another reason, a time-out for example, is still not tried again after the run's end.
- Failure A and the text of `canvas-f1151.spec.ts`.
