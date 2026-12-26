# ADR 1566: F-1423 registration: a short hold on the camera

Status: **REGISTERED 2026-12-26, written before any code of F-1423's short hold and before any run of its checks.** Results go in addenda
at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, under `docs/process/agent-rules.md` version 8,
for the brief `docs/adr/briefs/f1423-short-hold.md`. Branch `f1423-short-hold`, base d8664e5b5 (in main as pull request 1371).

Size (agent): done; 0; 1; 0; 300000

## What was seen, and the supposed cause

In run 51841240631 (Windows, ADR 1561) step 6 of the trial failed once: the person had turned the camera, a request took it back, Claude
moved it, and the picture stayed where the person had left it. The next run of the same commit passed.

`ScenePage.tsx` keeps `mine`, true from the person's touch "until the engine says so too". It is cleared only while the page shows a
state in which the engine holds the camera. The page learns of the engine's states by looks. If the hold is taken and given back between two
looks, no such state comes, `mine` stays true, and the page keeps the camera for ever. The engine then says that nobody holds it, so
"Follow Claude" is not even offered. This is read from the code; H1 has to show it.

## Design

**D1, the state's own number.** The main process numbers the states it reads (`Stage.n`), one after the other. The answer to a command of
the person's hand now carries the number of the first state that was read after the engine had carried it out; if that read
failed, the number of the next one. From that state on the engine's word counts: a hold stands if it says so, and has been given
back if it does not. How often the page looks no longer matters, nor whether the answer or the state comes first.

**D2, every touch goes to the engine.** With D1 alone the other direction would open: the person touches again after the hold was given
back, the page has not seen that yet and believes that the engine knows, and the next state lets Claude have the camera. So each
touch is sent, also while the page believes the camera is held: one command on its way, and one more after it for all touches in
between, as the clock's slider does it. The engine puts touches and requests into one order. While a touch has not been answered no state
moves the camera. A command that changes nothing writes nothing, and the main process reads no state for it.

**D3, one class.** `src/shared/grip.ts` holds this for one control and knows no window; the page uses it for the camera, the main process
for the window's frame. A command that failed leaves the control with the person, says why, and the next touch tries again.

**D4, the other controls.**

| Control | Same fault? | What is done |
|---|---|---|
| clock (time) | no: the page gives its own value up after the answer, held or not | it now waits for the state of D1, so that a failed read does not show the older moment |
| selection | no, the same class | the same |
| window (frame) | the other direction: a touch is not sent while the main process believes the window is held, and a new place read while a touch is on its way moves the window out of the hand | D2, and the window is not moved while it is held or a touch is on its way; a place that was not taken for that reason is taken when the hold has been given back |
| field | nobody can hold it; the coloured field is part of the scene | nothing |

## Checks

| Check | What | Limit | Margin | Source | Kind |
|---|---|---|---|---|---|
| H1 | the packaged Studio: the main process's reads of the windows are held back by the test; the person turns the camera; the engine has the hold; a request takes it back and Claude moves the camera; the reads go on. Without a press the picture has Claude's camera, to the last digit | exact; on the base the same test fails, with the person's camera still there and no hold in the engine | exact | the brief, 1 | code verification |
| H2 | the same order, and the person turns the camera once more after the request, before the reads go on | from that touch to the end no camera but theirs is drawn; the engine ends with their hold | 0 other cameras | the brief, 3: Claude never moves what is held | code verification |
| H3 | the class of D3 against a model of engine, looks, failed reads and messages: every order of up to 7 events | the camera follows in 0 orders where a touch is not yet in the state shown or the engine has the hold; it follows in all orders where all is delivered and the engine has no hold; it does not in all where it has | 0 exceptions | D1, D2 | code verification |
| H4 | the main process: the number in the answer after a good read, after a failed read and after a command that changed nothing | the state's; the next one's; the present one's, and no read | exact | D1, D2 | code verification |
| H5 | the window's frame: no move while held or while a touch is on its way; afterwards the place that was not taken; 100 touches during one command | 0 moves; 1 move; at most 2 commands | exact | D4 | code verification |
| H6 | existing tests of the windows, unit and e2e, static checks, `process_report.py --check`, `doc_links.py` | pass, none edited | none | the brief, 4 | unchanged default output |

Planted faults, committed as patches: a touch during a command is dropped (H3, the danger of the brief's point 3); the state's number is
not looked at (H3); a window is moved while held (H5). H1 on the base stands for the fault itself.

## Decision

The repair is done if H1 to H6 are met, H1 fails on the base for the reason named, and every planted fault is caught. F-1423 stays partial until
the maintainer has tried the windows. If H1 passes on the base, the cause is another one and is looked for first.

## Not covered

Two touches of the person and a request within the time of one command are ordered by the engine, in the order they reach it. Other clients
that take a control by the command line. The frame of a window on Linux, where the system sends no word of it.

## Amendment 1 (2026-12-26, after the first runs, 51862773375 on Ubuntu and 51862773647 on Windows)

**The cause is proven.** On the base H1 fails on both systems for the reason named: the picture keeps the person's camera, the engine
has no hold, and Follow Claude is not offered. With the design above H1 to H5 were met on both, and the planted faults were caught.

**But D2 was wrong.** `trial-f1423.spec.ts` failed on Windows, at a call of Claude's after the request: two key presses followed each other, the
second waited for the answer to the first, a request took the camera back in between, and then the engine got the second touch and
made it a new hold, although the person had touched before the request. H3 did not see it, since its model took the order in which the engine
is told for the order in which things happened.

**D2 as it is now.** Only the first touch is sent. Later ones are kept with their time, while the command is on its way and while the
hold stands. When a state comes that has no hold any more, the last touch is compared with the time of the request that ended it (`at`, which the
engine gives with each entry of `taken`; engine and Studio run on one machine, by one clock). An earlier touch belongs to the hold that has
ended, and Claude leads. A later one is a new hold: it is sent, and the camera does not move meanwhile. A hold that ended without a request was
ended by the person, by the button of the window or by a command; then a touch counts as later only if no state with the hold has come after it.

**H3 as it is now.** The model gives each event a time. Whose the camera is follows from the last touch and the last request alone. Limit: in every order of
up to 7 events Claude moves the camera 0 times while it is the person's, and when all has arrived the camera follows, and the engine has
no hold, if and only if it is not. H5: 100 touches during one command make at most 2 commands, as before. No limit is loosened; H3 is stricter. A touch in the same millisecond as the request counts as later, so that in
doubt Claude waits.

**One case more for H1**, in the packaged Studio: the person touches twice before the request, the second time while the answer to the first is held back by
the test. Limit: as H1, and the engine has no hold afterwards, also after Claude's next call.

**One planted fault more**: an earlier touch is taken for a later one (H3). The fault "a touch is dropped" is now planted as "a later touch is taken for an earlier one".

## Amendment 2 (2026-12-26, after the runs 51866269358 on Ubuntu and 51866269197 on Windows)

On Ubuntu all was met. On Windows the trial passed, H1 to H5 were met and all planted faults were caught, but C11 of `clock-f1423.spec.ts` failed:
the engine still had the person's hold of the window's frame, though Follow Claude had been pressed at the end of the test before.

**Supposed cause, read from the code.** "Follow Claude" gives back all controls of the window. The page tells its own class of D3, but the main process's
class for the frame was not told. If no state with the hold had come to it since the last touch, amendment 1 made it take the frame again.
The new e2e case below forces that order.

**Changes.**

- Follow Claude goes through the class of the frame too, after its commands on the way. Commands to give back follow one another, and none is dropped.
- A touch that a command sent after it has told the engine is settled: when a later state has no hold, that hold has ended, whoever ended it. Any other touch
  is a new hold unless a request came after it. The class no longer guesses from having seen a hold: a state may be older than the touch.
- A window that is opened again starts with nobody's hand on its frame.

**Checks.** H3 gets an event more: another client ends the hold without a request. Claude still moves the camera 0 times while it is the person's, in every
order of up to 7 events. If such an end comes while a touch has not been told to the engine, the class cannot know which was first, and takes the control
again: Claude waits, and Follow Claude is offered. Those orders are counted, and only they are free of the condition on the end.
H1 gets the case of the frame, on Windows: three moves of the frame, then Follow Claude, all before the main process has its next state. Limit: the engine has no
hold afterwards, in 10 looks. A planted fault more: a touch that was told to the engine is taken for a new one (H3).

## Addendum 1: results (2026-12-26)

Hosted runs 51868851933 (Ubuntu) and 51868852054 (Windows), of one commit; the first two pairs are in the amendments. No limit was changed.

| Check | Limit | Ubuntu | Windows | Result |
|---|---|---|---|---|
| H1 a hold that the page never saw | exact, fails on the base | Claude's camera without a press; on the base the person's camera stays, no hold in the engine, no Follow Claude | the same | met |
| H1 two touches before the request | exact, no hold afterwards | as wanted | as wanted | met |
| H1 the frame, then Follow Claude | no hold in 10 looks | not run, the system sends no word of the frame | 0 of 10 | met on Windows |
| H2 a touch after the request | 0 other cameras | 0 | 0 | met |
| H3 every order of up to 7 events | 0 exceptions | 11132 orders, 0 wrong; in 1771 a hold was given back that the page never saw | the same | met |
| H4 the number in the answer | exact | as wanted | as wanted | met |
| H5 the frame of a window | 0 moves; 1 move; at most 2 commands | 0; 1; 1 | the same | met |
| H6 existing tests | pass, none edited | 698 unit tests, 28 e2e tests of the windows with the new ones | 697 and 29 | met |

In 1172 of the 11132 orders of H3 another client ends the hold without a request while a touch is untold (amendment 2). There Claude waits.

**Planted faults.** All five are caught on both systems: a later touch taken for an earlier one (H3, 35461 times Claude moves what is the person's, or the end is wrong), an earlier one
for a later one (1172), a told touch for a new one (925), the state's number not looked at (22061), a window moved while held (H5).

**Existing tests found two faults of this item's own first designs**, both on Windows: step 6 of the trial (amendment 1) and C11 of the clock (amendment 2). Both pass
now, unedited.

**Not proven.**

- The cause of the C11 failure is read from the code. The new case of the frame passes with the repair; it was not run without it.
- Comparing times needs engine and Studio to use one clock, as they do on one machine. If the system's clock is set back between a request and a later touch, that touch can be
  taken for an earlier one, and Claude would lead until the next touch.
- macOS. A hand on a real frame: the test sends the system's event itself.

**Known limits.** A window whose place in the scene has not changed is not moved back when its hold ends: it stays where the person put it until Claude gives it another place.
If another client ends a hold by the command line right after a touch, the control is taken once more.

## Open questions for the maintainer

None. The trial itself is still to be done.

## For the lead: roadmap entries

> F-1423: partial, until the maintainer has tried the windows. ADR 1566, 2026-12-26: a hold on the camera that begins and is given back between two looks of the page no longer
> keeps the camera: the page follows Claude again without a press. A touch after the request stays the person's, in every order of up to 7 events. The frame of a window
> has the same rule; clock and selection wait for the state after the command.

## Amendment 3 (2026-12-26, after the first checks of pull request 1378)

In the first checks of the pull request all tests passed on both systems (1170 on Ubuntu), but the Ubuntu job failed, since it allows no skipped test outside its list
and the case of the frame of H1 was skipped there. The skip was not needed: the test sends the event of the frame itself. The case now runs on Ubuntu too, with
the same limit. Its result there is that of the pull request's Ubuntu job, which fails if the case fails or is skipped.

**What this does not show.** On Linux the Studio listens for the same event, but the system sends none when a person drags or sizes a window by its frame. So there
the frame is not held, and Claude may move, size or close the window: the first limit of the trial, that Claude never moves what a person holds, is not kept for the
frame on Linux. It was so before this item: addendum 1 of ADR 1552 lists it as not proven. Camera, clock and selection do not depend on that event. The trial's page says it, and the gap of F-1423 names it.
