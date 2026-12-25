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
