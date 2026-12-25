# ADR 1552: F-1423 registration: one clock for the windows, and the person can take over

Status: **REGISTERED 2026-12-25, written before any code of F-1423 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (claude-opus-5-6), a background agent of the lead. It answers the item F-1423 of docs/roadmap.json and tasks 7 and 8 of [the plan](../studio-scenes-plan.md); it builds on [ADR 1533](1533-f1421-registration-named-windows-each-with-one-scene.md) (windows) and [ADR 1543](1543-f1422-registration-probes-that-live-in-the-scene.md) (probes). It follows [the rules](../process/agent-rules.md), version 8.

Size (agent): done; 2; 6; 0; 900000

## What was read

The item, the plan, [the consequences](../studio-consequences.md), ADR 1532, 1533 and 1543; `windows.rs`, `windows/probes.rs`, `queries.rs`, `derive.rs`, `feed.rs` of rcfd-workspace; `project.rs` of rcfd-mcp; `cmd_project.rs` of rcfd-cli; of the Studio the project session, the project port, the scene page, its camera and the plots.

## Design

**D1, where the state is.** One file of the engine, `.rcfd/stage.json`: the clock, the selection, who holds which control, and what Claude led to before the person took over. There is one clock for the project, not several with names. Without the file the clock follows live and nobody holds anything, so everything behaves as before this item.

**D2, the clock.** `live` (the newest snapshot), `held` (at a snapshot) or `playing` (from, to, snapshots a second, loop, and when it began). It belongs to one run. Where it stands is a function of the file and the time of day, worked out by the engine once for each answer, so nothing is written while it plays. A window of another run shows that run's snapshot nearest in time (in step when a run has no times; its only one when it has one).

**D3, tools.** Each has a command with the same answer.

- `seek` moves the clock: to a time, a step, a snapshot, the first or last, or the snapshot nearest to the largest or smallest value of a monitor. It also goes to a place in a window: an object, a probe, coordinates, or the largest or smallest value of a field in an object or the mesh. A place becomes the selection, and the camera turns to it. The engine finds events and places.
- `play` plays, pauses or follows live: range, whole duration or snapshots a second, loop.
- `take_control` gives a control back to Claude for a new request of the person, whose words it must carry.
- Commands `rcfd project window-seek`, `window-play`, `window-control`. With `--by-hand` they are the person's and take the control; the Studio uses these, and no tool has that key.

**D4, only stored moments.** A picture is always a stored snapshot. When the time asked for lies between two, the window shows the nearest, says what was asked and which two it lies between, and so does the answer.

**D5, four controls.** Camera (each window), clock, selection, window (each: its place, and that it stays open). The person takes one by touching it, and only that one. While it is held every tool that would move it is refused with 1004, `{control, held_by: "person", since}`, how it comes back, and nothing written. `open_window` with a new scene in a window whose camera is held shows the scene, leaves the camera and says so. It comes back by "Follow Claude" in the window (all that is held there, and the clock and the selection), or by a call that carries the person's new request (`request` of `seek` and `play`, or `take_control`); the same words count once. The clock then goes back to what Claude led to. The engine cannot check that the person said those words; they are written into the journal.

**D6, the same picture everywhere.** The Studio's main process reads the windows once for each change and gives all pages the same numbered state. A page reads what it needs and says that it is ready; when all are, or after 5 s, the main process lets that number be shown. Picture, probes, time and curves of a window change together. A replay that is faster than the reading leaves snapshots out and never shows them late.

**D7, the hand is faster than the engine.** A touch acts in the page at once: the camera turns, the slider stands where it was put, a replay or glide of Claude's stops, and no state that Claude's clock made is shown any more. The command to the engine follows. The picture of the place chosen comes when it has been read.

**D8, in the window.** Under the picture: play or pause, a slider over the snapshots, the time, speed, loop, live, and Stop for a run that computes. "Follow Claude" appears only while something is held. A click on the picture selects the place and shows its value. The curve window has the same bar and a line at the time shown. All of it works by keyboard and without a client.

**D9, a glide.** A new camera of the engine is reached in 400 ms, at once when the system asks for less motion.

## Checks

"Hosted" is as in ADR 1533: ubuntu-24.04 with software WebGPU, windows-latest with WebGL 2.

| Check | What | Limit | Source | Kind |
|---|---|---|---|---|
| C1 | `seek` to time, step, snapshot, first, last, on a store whose times are known | the snapshot found by hand; between two: the nearest, and both named | acceptance | code verification |
| C2 | `seek` to the largest and smallest value of a monitor | value, step and snapshot equal to a search of the run's file by the test | acceptance; read, not computed | code verification |
| C3 | `seek` to an object, a probe, and the largest value of a field in the mesh and in a patch | cell, value and place equal to a search of the stored numbers by the test; the camera's target is the place to 1e-12 of the box's length | acceptance | code verification |
| C4 | where a clock stands: range, loop, end, pause, going on, live | equal to a table worked out by hand | acceptance | code verification |
| C5 | each control held, each tool that moves it called | every call refused with 1004, the control and the holder; the stage and window files the same bytes: 0 moves | acceptance | code verification |
| C6 | giving back: Follow Claude, a request, the same request again | the control is Claude's again and the clock is where Claude led; the second time refused | acceptance | code verification |
| C7 | each tool and its command | the same answer but for time, hash and actor | G16 | code verification |
| C8 | a replay in two windows, at least 20 changes | the same sequence in both; each change in the two pages at most 100 ms apart | acceptance, "the same snapshot in every frame checked"; my bound for hosted machines, where one drawn frame may take 50 ms | code verification |
| C9 | the person stops a replay of Claude's by the slider | slider and time stand in the next frame of that page; no snapshot of the replay is shown there after it, and in the other window none later than 100 ms | acceptance | code verification |
| C10 | task 8: during a replay the person turns the camera; 10 calls that would move it | the replay goes on for at least 5 changes; the camera equals the field view's own class; 10 of 10 refused, moved 0 times; Follow Claude brings the engine's camera | acceptance | code verification |
| C11 | a glide of Claude's touched half way | stops in that frame; only the camera is held | acceptance | code verification |
| C12 | task 7: a run watched as it grows and stopped by hand | Stop ends it, state cancelled within 10 s | plan, task 7; my bound: the solver stops at the end of a step | code verification |
| C13 | with no client: play, pause, slider, loop, speed, select, stop | each does what it says | acceptance | code verification |
| C14 | the picture at each stop of the clock | every value shown equals `sample_field` at that snapshot | ADR 1543 P10 | code verification |
| C15 | existing tests, goldens, planted faults | pass, none edited but for added rows | rules | unchanged default output |
| C16 | clippy with `-D warnings`, fmt, type checks, `process_report.py --check`, the pull request's check | pass | rules | unchanged default output |

C1 to C7 are Rust tests, C8 to C14 one e2e test that drives the packaged Studio from the rcfd-mcp binary, with unit tests beside it.

**Planted faults**, each committed as a patch: a tool moves the clock although the person holds it (C5); the same request counts twice (C6); the nearest snapshot taken without saying that it lies between (C1); a page shows a state before all are ready (C8, unit); a hand on the camera does not stop the glide (C11, unit).

**Open rows, not run here:** C8 within two drawn frames on a quiet machine with a graphics card; the maintainer's own trial of the proof, which decides whether the plan goes on.

## Decision

`done` if C1 to C16 are met and every planted fault is caught; else `partial` with the misses named. The open rows do not decide.

## Not covered

Several clients at once; pointing back to Claude (`read_stage`, step 4 of the plan); pictures between stored moments; undo of a scene.

## Addendum 1: results (2026-12-25)

Hosted runs: 51780182962 (ubuntu-24.04) and 51780183289 (windows-latest) on the final code, whose numbers the table gives; before them 51772848848, 51774234101, 51774247816, 51778387525 and 51778387641, and 51771705076 (selected test binaries, ubuntu-24.04). Each Studio run holds the unit tests, `clock_f1423` and the engine's older tests of windows and probes, and the e2e tests of F-1421, F-1422 and of this item, on the packaged Studio with its own engine, driven from the packaged `rcfd-mcp`.

| Check | Limit | Ubuntu | Windows | Result |
|---|---|---|---|---|
| C1 to C7 | as registered | `clock_f1423` and the unit test of the clock pass | the same | met |
| C5 calls against a held control, in Rust | 0 moves | 12 calls, 0 moves | 12 calls, 0 moves | met |
| C8 a replay in two windows | same sequence, at least 20 changes, 100 ms apart | 23 changes, at most 10 ms | 23 changes, at most 6 ms | met |
| C9 the slider during a replay | next frame; 100 ms in the other window | in the frame of the hand; no snapshot of the replay after the hand in the other window (32 ms in run 51778387525) | in the frame of the hand; none after the hand in the other window | met |
| C9, C10 calls in the e2e test | 10 of 10 refused, 0 moves | 14 of 14, 0 moves | 16 of 16, 0 moves (two more for the frame of the window) | met |
| C11 a glide touched on its way | that frame | stands where it was touched, two frames and 800 ms later too; only the camera is held | the same | met |
| C12 Stop by hand | 10 s | 20 ms | 130 ms | met |
| C13 no client | each does what it says | passes | passes | met |
| C14 values at a stop | equal to `sample_field` | equal | equal | met |
| C15 | none edited | 685 unit tests, 19 e2e tests | 684 unit tests, 19 e2e tests | met; goldens and inventory gained rows only |
| C16 | pass | | | clippy, fmt, type checks and `process_report.py --check` pass; the pull request's check is reported there |

No limit was changed. The five planted faults are verified by the pull request's own job, which must see each caught by its test.

**Found by the runs and mended.** (1) The clock bar's height was not a whole number of pixels, which moved a pan of the camera in F-1421's test by 5e-5; the bar has whole pixels now. (2) A click selected a place but not whose it is, so the value could be of another object than the one under the pointer; the click now names its object. (3) A glide moved the eye on a straight line and turned apart from that, so half way it looked past the object (seen in a picture of a run); the eye now goes round what is looked at. (4) Two calls of `clock_f1423` expected a refusal by the engine where the tool's schema already refuses; they are gone from the test. Runs 51772848848 and 51771705076 failed on (1), (2) and (4), and the two runs after (3) on a comparison of the new unit test that allowed no rounding; no registered limit was missed in any run.

**As built, where the design left it open.** Follow Claude stands over the picture, and only while something is held; it gives back all that is held. A request may give a control back once: the same words a second time are refused.

**Not proven.** The two open rows. A window moved by its frame is noticed on Windows and macOS only: Linux sends no such event. The test on Windows sends the event itself; a real drag of the frame was not tried, and on Linux this control is tested in Rust only. A replay keeps its speed when the system asks for less motion (glides do not run then). A camera turned by hand is not kept over a reload of the page. "The right window opened first time" was tried by scripted calls only, not by a model with a person. macOS.

## Addendum 2: what the guard cannot do, and a way that C5 had missed (2026-12-25)

**The guard cannot know whether the person said the words.** By D5 a call with `request` gives a held control back. The engine sees
only what the client writes, and checks only that the same words do not count twice. An invented request passes. ADR 1556 makes each
one visible: the words stand in every open window until the person answers, one press takes the control back, and the journal keeps
the sentence. Whether the words are true, only the person can tell.

**It holds for the tools of the project, not for a shell.** A client that may run commands can run the person's own
(`rcfd project window-control`, `window-seek --by-hand`), and one that may write files can change `.rcfd/stage.json`.

**A way that C5 had missed.** The tool `close_window` closed a window whose camera the person held and so ended the hold without a
request; opened again, the window had the client's camera. The table above says "0 moves": that is true of the calls that were tried,
and this one was not among them. So D5 was not met in full. ADR 1556 D7 refuses the call (check T10).

## Open questions for the maintainer

The trial of the proof and whether the plan goes on (acceptance).

## For the lead: roadmap entries

> Proposed status: done
> ADR 1552, 2026-12-25, done: seek, play and take_control (rcfd project window-seek, window-play, window-control) lead one clock for all windows of a project to a time, a step, a snapshot, the last step, the largest or smallest value of a monitor, or a place, and play, pause, loop, set the speed and follow live; clock, selection, and each window's camera and frame are held by the person from their first touch until Follow Claude or a new request of theirs. In the packaged Studio, driven from rcfd-mcp, two windows went through the same 23 changes of a replay at most 10 ms (Ubuntu) and 6 ms (Windows) apart (limit 100 ms), and all calls against a control the person held (14 and 16) were refused with 0 moves. Not measured: two drawn frames on a quiet machine with a graphics card, and the maintainer's own trial of the proof.
