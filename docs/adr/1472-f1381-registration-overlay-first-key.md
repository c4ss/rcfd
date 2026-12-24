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

## Amendment 1 (2026-12-24, after stage 1, hosted run 51601473757, before any code)

**The matrix of the base** (hosted Ubuntu, 10 rounds for each cell; the opening and the key given to the window one directly after the other, without a wait):

| | Escape | Tab | Confirming key |
|---|---|---|---|
| O2, first opening in a window | **lost**: went to the page, the palette opens and stays | **lost** | **lost** |
| O2, later openings | closes | moves inside | acts inside |
| O3 (Ctrl+., after the palette has been opened) | closes | moves inside | acts inside |
| O5 | closes, focus back | moves inside | on "Keep it running" |
| O6, O7 | closes, focus back | stays inside | chooses |
| O9, O11 | closes, but **the focus is nowhere afterwards** | moves inside | stays in the field; nothing |
| O10 | a disclosure: the focus stays on its button, and nothing covers the page | goes on in the page | closes it again |
| O4, O8 | not measured: my test did not find O4's button, and Escape does not close O8, so its next rounds had no button to press | | |

So a key sent as a person sends it is lost at one place only: **the first opening of the palette in a window**, in 30 of 30 rounds, because its file is loaded then and the state of the window is waited for (up to 400 ms). Everywhere else the browser gives the next key only after React has drawn the overlay and given it the focus.

Two events sent by a script within one task of the page go to the page before any overlay of O2 to O11 is drawn. No keyboard can do that, so this is not a loss of a key. The way by CDP without waiting for the answer, which the plan names, was not measured; the new tests have it.

**Found in the source besides:**

- O4 also opens on an answer of the engine. Its focus is then given in a later task than the one that draws it. A key between the two goes to the page behind.
- O8 has the focus on `Remove`, the choice that loses something, and no Escape. The rule for all other overlays (G18) is the choice that keeps. **An existing test holds it so** (`tests/e2e/settings.spec.ts:354`: `Remove` has the focus, and Enter removes). So that is not changed here, and a second press of Enter still removes the entry: K3 is not met for O8, and the item can end `partial` at most until the maintainer has answered.

**The repair.**

1. `commands/firstKeys.ts`, used by `PaletteHost.tsx`. From the request until the palette has the focus in one of its controls, the keys that belong to an overlay are kept: characters, Enter, Tab, Escape, Backspace, Delete, the arrows, Home, End, Page up and down. They do not reach the page. Afterwards they are given to the palette one by one, in their order, each in a task of its own; a key pressed meanwhile joins the end of the line. Escape takes the request back at once: the palette does not open. Chords of the menu and modifiers alone are not touched. If the file cannot be loaded, the keeping ends. No time is waited for.
   Only for the commands that always open the palette: `palette.open`, `help.shortcuts`, `project.run_case`, `project.stop_run`. The others (Ctrl+1 and so on) act on the page, and a key after them belongs to it.
2. One shared hook, `ui/overlayFocus.ts`, for O4, O5, O9 and O11: the focus is given in the task that draws the overlay, and goes back to the opener when the overlay closes while it has the focus.
3. O8: Escape is `Keep`, and the focus goes back to `Remove entry`.

O10 is taken off the list of overlays: it is a disclosure like `details`.

**Checks, made exact.** K2 has the rows O2 (first and later), O3 (first and later), O4 (trash, and closing a project with a change not saved), O5, O6, O7, O9, O11, and O8 for Escape and Tab. Added:

| Check | What | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| K10 | O4 opened by an answer of the engine: the focus when the page's task that draws it has ended (read by a MutationObserver) | inside, in every round; on the base outside | the lead; own way of measuring | as stated | none | code verification |
| K11 | text typed directly after the first Ctrl+K of a window, "runs" and Enter | the field holds the whole text before Enter acts, and the command carried out is the one a later opening carries out | own limit | as stated | none | code verification |

| Id | Kind |
|---|---|
| K1 | code verification |

## Amendment 2 (2026-12-24, after hosted run gate/f1381-3, before the next run)

**Result of the first run with the repair** (Ubuntu 24.04 and Windows, 10 rounds for each row): 7 of 10 rows pass on Windows and 6 of 10 on Ubuntu. The base fails 6 of 10, both mutations are caught, the unit tests (5) and the neighbouring tests (86) pass on both. The rows that fail:

| Row | System | What happens | Cause, from the source |
|---|---|---|---|
| O2 first, Tab | both | the key reaches the palette, but the focus stays in the field | a key given by a script has no action of its own in the browser. In the list the field stops the event before React Aria's focus scope sees it, so nobody moves the focus |
| K11 | both | the text is in the field, but Enter does nothing | React Aria's list marks its first entry only after a `beforeinput` of the kind `insertText`. `document.execCommand` sends none |
| O11, Tab | both | the panel stays open after one Escape of my own closing step | the focus is on an icon button, whose tooltip is open. React Aria's tooltip takes the first Escape. Nothing in the repair touches that, so the base should do the same (not measured) |
| O5, Tab | Ubuntu | the strip stays open after one Escape of my own closing step | not known. A tooltip under the resting pointer would explain it |

The causes in the first two rows are read from the source of the library, not measured one by one. The next run decides whether they are right.

**Changes.** `firstKeys.ts` does for a kept key what the browser does for a pressed one: `beforeinput` before an edit, the next control for Tab, and Enter or Space on a `summary`. The test's closing step closes an open tooltip first and expects that the overlay is still there then. If an overlay stays open all the same, the step prints the tooltips and the focus, and fails. No limit is changed, and no check is taken away.

An open tooltip that takes the first Escape is not counted as a lost key: that key does what the open tooltip is there for, and the overlay's own first Escape (K1) is tested right after its opening.

## Addendum: results (2026-12-24)

Hosted run gate/f1381-4 (Ubuntu 24.04 and Windows, the packaged Studio with the real engine, 10 rounds for each row and key).

| Check | Result |
|---|---|
| K1 | met (amendment 1). One place loses a key: the first opening of the palette in a window, 30 of 30 rounds |
| K2 | met: 10 of 10 tests on both systems. No key lost, none on the page. For O8 only Escape and Tab are tested |
| K3 | met for O3, O4 and O5. **Not met for O8:** `Remove` has the focus, so a second press of Enter removes the entry. An existing test holds it so |
| K4 | met: the page is not inert, and the opener has the focus within 500 ms |
| K5 | met: on the base 6 of 10 tests fail, for the rows O2 first, O3 first, K11, K10, O9 and O11 |
| K6 | the list was caught at work: it failed on both systems, because a selector `[role="dialog"]` in my own `firstKeys.ts` looked to it like an overlay. The pattern now leaves selectors out; read over the source, it finds the 16 listed files and no other. The pull request's jobs run it |
| K7 | met: both mutations caught (the kept keys taken away; the focus given in a later task) |
| K8 | met: 86 passed and 1 skipped on both systems, no existing test edited |
| K9 | `npm run typecheck` passed; the Studio's jobs run on the pull request |
| K10 | met: inside in 10 of 10 rounds; on the base outside in the first |
| K11 | met in both ways. The text is "go.studio" and not "runs" as registered, because its command leaves a trace in the address that can be compared |

The causes given in amendment 2 for O2 with Tab and for K11 hold: with the two changes both rows pass. For O5 on Ubuntu nothing is proven: the row passes since the closing step closes an open tooltip first, and I did not see the tooltip itself. In amendment 2, "(K1)" in the last sentence should read K2.

Decision by the registered rule: **partial**. The one miss is K3 for O8.

**Not covered.** The kept keys are given to the palette by a script. A caret moved with the arrows, Home or End inside the text is not repeated for them, and a chord pressed before the first opening is not kept.

Size (actual): partial; 1 session; 4 hosted runs; none on this machine.

## Open questions for the maintainer

1. "Remove … from the session?" opens with the focus on `Remove`, so Enter pressed twice removes the entry. `tests/e2e/settings.spec.ts:354` to `:356` hold it so. Options:
   - **(a) `Keep` has the focus first, as in every other confirmation (recommended).** Two lines are added to that test before line 355: `Keep` has the focus, then Shift+Tab. No line is removed.
   - (b) It stays as it is: a removed entry can be brought back by undo as long as the session is open.

## For the lead: roadmap entries

> Proposed status: partial
> ADR 1472, 2026-12-24, status: partial. Keys pressed while the palette opens for the first time in a window are kept and given to it (before: lost in 30 of 30 rounds), and five other overlays have the focus from the start and give it back. Missed: Enter pressed twice on "Remove entry" still removes it; an existing test holds that focus, so the maintainer decides.

## Amendment 3 (2026-12-24, after the maintainer's answer, before its run)

The maintainer answered question 1 with option (a) (item 93, passed on by the lead): `Keep` has the focus when "Remove … from the session?" opens.

- `settings/Groups.tsx`: the focus is on `Keep`. `Keep` stands last, so Tab would leave the question; as in the strip of Stop it now goes round the two choices.
- `tests/e2e/settings.spec.ts`: exactly the two approved lines are added before line 355 (`Keep` has the focus; Shift+Tab). No line is removed or changed.
- `tests/e2e/overlay-first-key-f1381.spec.ts`: the row O8 now has its confirming key, and K3 for O8: Enter pressed twice, and held down. The entry must still be there.

Limits as registered. 10 rounds on hosted Ubuntu and Windows, with `settings.spec.ts` beside it. K3 for O8 is each of the two presses in both ways, 5 rounds, so 10 for each press. If they pass and the pull request's jobs pass, the item is `done`.

**Result of its run, and a fault of mine** (gate/f1381-5, both systems): O8 passes with the confirming key and with K3, `settings.spec.ts` passes with the two lines, and the list of overlays passes. But the results above call K3 met for O3, O4 and O5, and my test pressed there only once in each way, so 2 rounds and not the 10 that K3 asks for. The test now makes 10 for each press, and is run once more. The limit is as registered.

## Addendum 2: results after the maintainer's answer (2026-12-24)

Hosted run gate/f1381-6, Ubuntu 24.04 and Windows. The rows of the first addendum that change:

| Check | Result |
|---|---|
| K2 | met for O8 with its confirming key too: Enter right after the opening acts on `Keep`, 10 of 10 rounds on both systems |
| K3 | **met for O3, O4, O5 and O8:** the key pressed twice, and held down, 10 of 10 rounds each on both systems. Nothing was removed, stopped or closed. This replaces "met for O3, O4 and O5" above, which rested on 2 rounds |
| K6 | met: the list passes on both systems |
| K8 | met: 37 tests of settings, undo and accessibility pass. One existing test is edited, with approval: `tests/e2e/settings.spec.ts` has two lines more before line 355, none removed |
| K9 | `npm run typecheck` passed; the pull request's jobs run on this commit |

The mutations and the base were not run again: the kept keys and the shared hook are as they were.

Decision by the registered rule: **done**, if the pull request's Studio jobs pass on this commit.

Size (actual): done; 1 session; 6 hosted runs; none on this machine.

## Open questions for the maintainer (addendum 2)

None. Question 1 is answered.

## For the lead: roadmap entries (addendum 2, replaces the one above)

> Proposed status: done
> ADR 1472, 2026-12-24, status: done. Keys pressed while the palette opens for the first time in a window are kept and given to it (before: lost in 30 of 30 rounds), five other overlays give the focus back, and "Remove entry" asks with the focus on Keep, so Enter pressed twice removes nothing.
