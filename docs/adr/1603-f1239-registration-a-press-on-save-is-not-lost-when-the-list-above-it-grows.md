# ADR 1603: F-1239 registration: a press on Save is not lost when the list above it grows

Status: **REGISTERED 2026-12-26, written before any code and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the lead's task of 2026-12-26 (given as text: read the traces of two e2e tests that failed on Ubuntu in the pull request 1356, and say for each whether the program or the test is at fault) and under [the rules](../process/agent-rules.md), version 9. It follows ADR 1545 and ADR 1551. Base: main at 2ab5453fc.

Size (agent): done; 0; 0; 1; 300000

## What was read

Run 51977593627, Ubuntu, 1165 passed, 2 failed; Windows of the same run passed both. Pull request 1356 changes nothing under `apps/`.

**`error-walk.spec.ts:191`, "1201 LOCK_BUSY": the program.** The lock has no part in it: no save was started. The trace shows, in ms after the start of the press on Save:

| ms | What the page's snapshots show |
|---|---|
| -200 | Enter commits `solver.max_iterations`; the list "Settings a save writes" has two rows |
| -40 | the list still has two rows; the press goes to the middle of Save (y 197, the button from 184 to 210) |
| +57 | the list has three rows; the button reads "Save", is pressed and focused |
| +66 | the same |
| +30075 | the button reads "Save" and is not pressed; five changes not saved, no notice |

The list stands above the button (`CasePanel`, `CaseEditorPage.tsx`), so its third row, about 25 px by the style sheet, moves the button out from under the pointer. A press that begins on a button and ends beside it is given up by the control (React Aria, `usePress`: `cancelEvent`), as it should be. The rows are read from the snapshots; that the button moved between the press's beginning and its end is concluded from them, since a trace holds no places after the press. Every end of `save()` but the user's own Cancel shows a notice or loads the case again, and neither happened.

**A person meets this in ordinary use.** A value that is typed and not yet committed is committed when its field loses the focus. A press on Save takes the focus, so it is itself what makes the list grow while the button is held. The press is then lost, nothing is saved and nothing is said, except that the changes stay marked as not saved.

**`workspace.spec.ts:450`, "Follow live": the test.** See "Not repaired here".

## The repair

The row with Save goes above the list of what a save writes, below the case file's name. What stands above the button then does not change while the case is edited. Nothing else changes: no word, no control, no style.

The hand pages are frozen except for crashes and data loss. The lead's task counts a lost message of a save as data loss; a lost save without a message is taken to be the same. The lead judges this in the pull request.

## Checks

| Check | What | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| C1 | new e2e `save-press-adr1603.spec.ts`, packaged Studio, `rcfd` and `rcfd-mcp`: with one change pending, a second value is typed and not committed; Save is pressed with the mouse and held until the list shows the second key, then let go | the notice "Saved 2 settings" and both values in the file; the button at the same place before and after | the lead's task: a new test that fails without the repair | as stated | none | code verification |
| C2 | C1 on the base | fails: no save | the lead's task | as stated | none | code verification |
| C3 | the committed mutation, which puts the row back below the list | C1 fails | rule 16 | caught | none | code verification |
| C4 | hosted Ubuntu, scratch file: 20 times on the base and 20 on the branch, a value typed and Save pressed for 100 ms, not waiting for the list | branch: 20 of 20 saved. Base: a count | own way of measuring; 100 ms is taken as the length of an ordinary press, not from a source | base: most are lost | none | code verification |
| C5 | the existing Studio tests | pass, none edited; `workspace.spec.ts:450` named if it fails as below | the lead's task | pass | none | unchanged default output |
| C6 | `npm run typecheck`; `process_report.py --check` | pass | rule 7 | pass | none | unchanged default output |

Decision: the repair is `done` if C1 to C6 are met. F-1239 itself stays `partial`.

## Not repaired here

**`workspace.spec.ts:450`.** The helper `settled` (lines 79 to 94) waits until the field shows the line's snapshot, drawn, and reads that in three separate calls. The run wrote about 2600 snapshots in the 20 s. In the 163 states of the trace the field went over to the line's snapshot again and again, 82 % of the time on the same one, never left behind. Its mark "drawn" was there in four of them, for 31 to 82 ms, 1 % of the time: the next snapshot came before the picture before it was reported as finished. So the line and the field do not stay wrong, and the test asks for a moment that is rare on a slow machine and reads it in three parts. The text for the maintainer is tried in the same hosted run and goes in the results.

## Not covered

- With no change pending, Save is disabled, and a press on it while the first value is still being typed only commits the value.
- Other buttons below lists that grow.

## Addendum 1 (2026-12-26): results of the hosted run

Run 51989827276, Ubuntu, packaged Studio with the engine of the same commit.

| Check | Measured | Met |
|---|---|---|
| C1 | 3 of 3 pass on the branch | yes, on Ubuntu; both systems in the pull request |
| C2 | fails 3 of 3 on the base: the list has grown, the press ends, no save within 20 s | yes |
| C3 | the committed patch is the base's order; the mutations job of the pull request runs it | see there |
| C4, branch | 20 of 20 saved | yes |
| C4, base | **0 of 20 saved, and none of the 20 with a notice** | a count |
| C5 | run by the checks of the pull request | see there |
| C6 | the typecheck passes (part of the build); `process_report.py --check` has 0 failures | yes |

On the base, a value typed and then saved with a press of 100 ms on Save, with another change already pending, was never saved in 20 tries. Ctrl+S saved it each time.

**Follow live.** The text foreseen in the registration (the same condition, read in one task of the page every 10 ms) is no remedy. Both texts pass 15 of 15 on the free machine, and both fail 15 of 15 with four busy loops beside them: the mark "drawn" does not come at all in 20 s then. Reading in three parts is therefore not what fails the test; waiting for "drawn" while the run writes on is. That text is withdrawn. Whether the field is drawn soon after the run's end is measured before another is proposed.

Correction: the helper `settled` stands in lines 75 to 89 of `workspace.spec.ts`, not 79 to 94.

Existing tests, goldens and mutation patches edited: none. New F ids: none.

## Addendum 2 (2026-12-27): Follow live, a text that holds

The checks of pull request 1453 passed on both systems (Ubuntu 1172, Windows 1166 passed, none failed), and its mutations job caught the mutation: C1, C3 and C5 are met, and the repair is **done**.

A second text for `workspace.spec.ts:450` waits, while the run goes on, for the line and the field to show the same snapshot, drawn or not, and after the run's end for the last snapshot to be drawn. Run 52025627508, Ubuntu: 20 of 20 on the free machine and 20 of 20 with four busy loops, where the present text fails 15 of 15. The last snapshot was drawn 0.3 to 1.1 s after the cancel on the free machine and 0.6 to 3.9 s on the loaded one, so the field does not stay wrong. In the text now proposed the helper stands after line 448, not where it stood in these runs, since `ci.yml` names the skipped test by its line 389.

Not kept: a live run's picture is no longer required to be reported as drawn before the run ends.
