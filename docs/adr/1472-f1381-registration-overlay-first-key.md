# ADR 1472: F-1381 registration: no overlay of the Studio loses a key pressed right after it opens

Status: **REGISTERED 2026-12-24, written before any code of F-1381 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (claude-opus-5-6), a background agent of the lead. It answers the brief [f1381-overlay-first-key](briefs/f1381-overlay-first-key.md) and follows [the rules](../process/agent-rules.md), version 7. Branch f1381-overlay-first-key, merged with f1389-field-device-let-go at 6a509b714.

Size (agent): done; 1; 3; 2; 144463

## The question

An overlay takes the keyboard when the focus is in it. Between the event that opens it and that moment a key still goes to the page. F-1372 repaired this for the provenance popover. Is it so for the others?

## The overlays, listed from the source (`apps/studio-web/src/renderer`)

| | Overlay | Drawn by | Ways of opening | How it gets the focus |
|---|---|---|---|---|
| O1 | provenance popover (numbers, plots, the workspace, numbers on the Canvas) | `provenance/Provenance.tsx` | press, Ctrl+I, the palette | F-1372; not changed here |
| O2 | command palette: its list | `commands/CommandPalette.tsx`, loaded at first use by `PaletteHost.tsx` | its keys, a request of the page | layout effect; the first time only after the file is loaded |
| O3 | command palette opened on one command: a choice, a form, a confirmation, a result | the same | a shortcut (Ctrl+. for Stop), a step in the palette | `autoFocus` |
| O4 | decision panel: close with changes not saved, undo and redo, trash, a site's connection, close the session | `history/DecisionPanel.tsx`, 5 users | a button; an answer of the engine; the close of the window | effect, on the safe choice |
| O5 | confirmation of Stop and Cancel of a run | `runs/RunControls.tsx`, `Confirm` | the buttons Stop… and Cancel… | effect, on the choice that keeps |
| O6 | lists of a field | `ui/Select.tsx` | press, arrow keys | React Aria |
| O7 | menu of Play's speed | `workspace/TimePanel.tsx` | press, arrow keys | React Aria |
| O8 | "Remove … from the session?" | `settings/Groups.tsx` | the button Remove | `autoFocus`, **on Remove** |
| O9 | form for a run with settings | `runs/RunControls.tsx` | the button Queue… | read in the measurement |
| O10 | the runner's budgets | `runs/RunExtras.tsx` | its button, the palette | read in the measurement |
| O11 | the help for Claude Code | `project/claudeCode.tsx` | its button | read in the measurement |

O8 to O11 stand in the page and do not cover it. For them a key that acts on the page behind is a key that does something other than it would have done before the opening.

Tooltips take no key. Parts that open in place (`details`, the steps and records of the Canvas, a group of settings) leave the focus on their button, and the page goes on as before; no key can be lost there. The Canvas has no overlay of its own besides O1.

A unit test holds this list: it looks through the source for the roles `dialog`, `alertdialog`, `menu` and `listbox`, for the overlay components of React Aria and for `DecisionPanel`, and fails for a file that is not in the list.

## Plan

**Stage 1, the matrix on the base** (gate branch only). In the packaged Studio, for O2 to O11 and each way of opening: the opening event and the key are sent in one task, by the page's own input (`webContents.sendInputEvent` twice without a wait in between, and by CDP `Input.dispatchKeyEvent` without waiting for the answer), 10 rounds for each. The keys are Escape, Tab, and the key that confirms (Enter; Space for a button). For each round it is noted what had the focus when the key came, what the key did, and at the end: the overlay open or closed, the focus, whether the page is inert, and whether anything was carried out. For O2 the first opening in a new window and a later one are separate rows.

**Stage 2, the repair**, is registered in an amendment before its code: one shared route for all overlays that lose a key, if the code allows it, and which ones do.

## Checks

| Check | What | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| K1 | the matrix of the base | every row filled; at least one row that loses a key named, or the item ends with "none does" | the lead | O2 at its first opening | none | measurement |
| K2 | new e2e, every row of the matrix, 10 rounds each, on hosted Ubuntu and Windows | Escape closes the overlay; Tab moves inside it; the confirming key acts on what has the focus in it when it is open: 0 keys lost, 0 on the page | the lead | 0 | none | code verification |
| K3 | the key that opened O3, O4, O5 or O8, held down (repeats) and pressed twice in one task | nothing is destroyed, removed, stopped or closed, in 10 of 10 rounds | the lead | 0 | none | code verification |
| K4 | after closing by Escape and by the choice that keeps | the page is not inert, and the focus is on the opener, within 500 ms | the lead; the time is my own | 1 frame | 480 ms | code verification |
| K5 | rows that lose a key on the base | the same test fails there | rules | as K1 | none | code verification |
| K6 | the unit test of the list | passes; fails when a role is added to a file not in the list | own limit | as stated | none | code verification |
| K7 | the committed mutation that takes the shared route away | K2 fails | rules | caught | none | code verification |
| K8 | existing tests of keys, focus, palette, provenance and accessibility | pass unchanged; none edited | the lead | pass | none | unchanged default output |
| K9 | `npm run typecheck`; the Studio's jobs of ci.yml | pass; known failures (ADR 1475, addendum 3) named if they come | rules | pass | none | unchanged default output |

Decision: `done` if K1 to K9 are met; else `partial` with the misses named.

## Not covered

- Screen readers and other programs that send keys by themselves.
- The system's own dialogs.
