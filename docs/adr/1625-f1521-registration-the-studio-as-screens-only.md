# ADR 1625: F-1521 registration: the Studio as screens only, which Claude opens

Status: **REGISTERED 2026-12-27, written before any code of F-1521 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1521-studio-screens-only.md` ([the brief](briefs/f1521-studio-screens-only.md)). It continues [ADR 1532](1532-the-studio-as-windows-claude-opens-record.md) and step 3 of [the plan](../studio-scenes-plan.md). Rules: `docs/process/agent-rules.md`, version 10.

Size (agent): done; 1; 0; 0; 900000

## The maintainer's words (2026-12-27)

"studio is meant to just be openable screens for displaying progress and results to the user for interactions - they shouldn't be a holistic self-navigated studio anymore"

## What was read

The rules, the guardrails (G2, G4, G7, G10, G12, G16, G23), the plan and [its consequences](../studio-consequences.md), ADR 1532, 1533, 1543 and 1552; `windows.rs`, `windows/probes.rs`, `view.rs` and `lib.rs` of rcfd-workspace; `sys.rs` of rcfd-runner; `main.rs` and `project.rs` of rcfd-mcp; `atomic.rs` of rcfd-project; the Studio's main process with its project session, home and runner lifetime; the page of a scene; the tests of F-1421 to F-1423.

**Today.** `open_window` answers 1002 unless a Studio has the project open. That Studio has a main window, and its close closes every window of a scene.

## Design

**D1, the start.** `rcfd-studio --screens <PROJECT_DIR>` makes no main window. It opens the project and shows the project's open windows, each as the same native window as today. The start without the switch is untouched. A "screen" below is a window of ADR 1533.

**D2, no sign when there is none.** With no open screen nothing is shown, no tray icon either, and a Studio without a screen ends by itself (D3). Reasons: a tray icon is a second thing to look after and to navigate from, and many Linux desktops show none; and nothing invisible may stay behind that a person cannot find.

**D3, the end.** A Studio in screens mode that has had no open screen for 10 s ends. It makes no difference whether a run computes: runs belong to the runner (G7), and the next `open_window` starts the Studio again. So the ways to end it are to close the last screen, by hand or by `close_window`. The 10 s keep one process over a close followed by an open.

Before it ends it closes its project server, so that it no longer counts as an open Studio, and only then asks the engine once more for open windows. If one came at the last moment, it opens the project again. Without that order a tool could write a window for a Studio that is just leaving.

It starts no `rcfd serve`: a screen reads its stores and pictures without it. If its project server stops, it starts it again, at most once in 10 s, else it ends. If the folder cannot be opened it says why, on standard error and in a system message for at most 60 s, and ends with code 1.

**D4, the tool starts the Studio.** When `open_window`, or `place_probe` with `curve`, needs a Studio and none has the project open, the engine starts one with `--screens <project>`, waits until it is registered as a canvas, at most 30 s, and goes on. The request is checked first, so a wrong scene starts nothing. A `place_probe` into an open window starts it too, after the probe is written; if that fails the answer is as today, with `studios: 0`. The commands of `rcfd project` do the same (G16).

**D5, which program: the security rule.** A tool call must not be able to choose what is run. The program is one of these two and nothing else:

1. the Studio around the engine: `<studio>/resources/bin/rcfd-mcp` belongs to the `rcfd-studio` (installed on Windows: `rcfd Studio.exe`) in `<studio>`; in a macOS bundle, to the program in `Contents/MacOS`;
2. the absolute path that the person who set up the server gave: `rcfd-mcp --studio <program>`. It comes first.

Never one found on `PATH` or in the working folder, and never one that lies in the project folder, not even by 1 or 2: tools and agents write there. On Windows it must be an `.exe`, since a script would have its arguments read again by the command interpreter. No tool takes a path of a program, and nothing in the project names one. The variables `ELECTRON_RUN_AS_NODE` and `NODE_OPTIONS`, which make an Electron program run other code, are not passed on. The Studio leaves the working folder it inherits.

Without such a program the answer stays 1002 and says what to do.

**D6, one Studio, not two.** The start is decided under the project's edit lock: who holds it looks again for a canvas and for the note of a start that is under way (`.rcfd/studio-start.json`, at most 30 s old), and only without both writes the note and starts. All others wait for the canvas. The note is removed at the end of the wait. A program that ends before it is registered ends the wait at once. In screens mode the project server refuses to be a second canvas, so a second `--screens` by hand ends with the reason.

**D7, `show_view`.** Its view needs the main window, which screens mode does not have. A Studio in screens mode therefore does not count for it, and the refusal (1002) names `open_window`, which takes its place. Nothing is written where nobody would see it.

**D8, tools and texts.** No tool, argument or description changes, so the tool list and its goldens stay as they are.

**D9, progress of a run (acceptance 4).** Windows show fields, probes and probe curves of a computing run live, its state, the time and Stop ([ADR 1552](1552-f1423-registration-one-clock-and-the-person-can-take-over.md) D8), and what became of the run. Missing are the residuals and the monitors. That needs a new kind of window in the engine's file, an argument of `open_window` (a changed golden, and 176 bytes are left of the list's limit), a page and live reading. It is a piece of its own and is proposed as a follow-up below, as the acceptance allows.

## Checks

"Hosted" is as in ADR 1533. E: `screens-f1521.spec.ts` on the packaged Studio. U: unit test of the same name. R: `screens_f1521.rs`.

| Check | What | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| K1 (E) | a start with two open windows and a closed one | exactly the two screens; every page the Studio ever made is a screen, and the first window it made is one | acceptance 1 | 2 | none | code verification |
| K2 (E) | a start with none open | no window at any time; it ends by itself with code 0 at most 40 s after the start; no process of the project is left | acceptance 1, 2; D3: 10 s, and 30 s for a start on a hosted machine (D4) | 15 s | 2.7 | code verification |
| K3 (E) | one of two screens closed by hand | the other keeps page and camera; the engine has the first as closed | acceptance 2 | equal | none | code verification |
| K4 (E) | the last closed, another opened within 5 s | the same process shows it | D3 | same | none | code verification |
| K5 (E) | the last closed | the process ends at most 25 s later, with no process of the project left | acceptance 2; D3: 10 s, and 15 s for the end on a hosted machine, the bound of the older window tests | 12 s | 2 | code verification |
| K6 (U) | the rule of D3 over a table: none, one, a window at the last moment, a stopped server once and twice, a failed open | as D3 says | acceptance 2 | all | none | code verification |
| K7 (R) | `open_window` with no Studio and a program known | one start with `--screens <root>`, `studios: 1`, the window written | acceptance 3 | 1 | none | code verification |
| K8 (R) | four callers at once | 1 start, 4 windows | acceptance 3 | 1 | none | code verification |
| K9 (R) | no program; one in the project folder, in the working folder and first on `PATH`; `--studio` relative, missing or in the project | none started; 1002 with what to do, or the server says why and ends with 2; no window written | acceptance 3; D5 | 0 | none | code verification |
| K10 (R) | the program beside the engine, in the packaged layout | that one is started | acceptance 3 | 1 | none | code verification |
| K11 (R) | a program that never registers, and one that ends at once | 1002 after the limit, and before it; no window and no note left | acceptance 3 | as said | none | code verification |
| K12 (R) | a wrong scene; `place_probe` into an open and a closed window; `show_view` with a Studio of screens only | no start; a start; none; 1002 naming `open_window`, nothing written | D4, D7 | as said | none | code verification |
| K13 (E) | the packaged `rcfd-mcp` with no Studio open: two clients open a window each at the same time | both answers without an error within 30 s; one Studio; after `close_window` of both it ends as in K5. On Linux, where a script may name the port of the page's debugger, both pages have drawn | acceptance 3; D4 | 5 s | 6 | code verification |
| K14 (E) | in a screen of K1: turn, zoom, pan, slider, play and pause, pin, Follow Claude | each does what ADR 1552 says | acceptance 5 | all | none | code verification |
| K15 | existing tests and goldens | pass, none edited | acceptance 6 | pass | none | unchanged default output |
| K16 | clippy with `-D warnings`, fmt, type checks, `process_report.py --check`, the pull request's required check | pass | rules | pass | none | unchanged default output |

**Planted faults**, each a patch beside its test: a start without a look for one under way (K8); a program in the project folder accepted (K9); the last look before the end left out (K6).

## What would have to change to make screens the only way (proposal, nothing of it is done here)

The pages are frozen and end one by one, each with a list of tests that the maintainer approves ([ADR 1532](1532-the-studio-as-windows-claude-opens-record.md)). Found by a search for imports, routes and page words, so each list is read again before its pull request.

**Step 1, screens by default.** The old start needs a switch of its own (`--pages`) while pages are left. 100 of the 106 e2e files start the Studio by `launchStudio` of `tests/support/studio.ts`, which waits for "No project open": one edit there (the switch) keeps them. Six files start it themselves: `shell`, `theme`, `primitives`, `actions-rcfd`, `undo-rcfd` (the switch, where they start the app) and `trial-f1423` (docs/windows-trial.md with `scripts/windows-trial.mjs`). The main window's part of `windows-f1421` A15 and A17 changes its meaning. Pages: none goes.

**Step 2, the pages, in this order.** Each removes its folder under `src/renderer`, its route in `main.tsx` and its ports.

| | Page (lines) | Tests that go or lose cases |
|---|---|---|
| a | command palette and help (`commands` 1806, `help` 143) | e2e `commands`, `commands-f1239`, `overlay-first-key-f1381`; unit `commands-palette`, `commands-shortcuts`, `help-engine`, `first-keys-f1381`; cases in `a11y`, `word-budget`, `quiet-f995`, `quiet-f1152` |
| b | case settings (`settings` 2696) | e2e `settings`, `settings-rcfd`, `settings-ui-f826`, `undo`, `undo-session-events`; unit `settings-schema`, `settings-static` |
| c | case editor (`case` 2353, `history` 449) | e2e `case-editor`, `case-file-adr0737`, `undo-case`, `undo-rcfd`, `save-press-adr1603`; unit `case-editor`, `case-file-adr0737`, `history`, `mesh-preview`; cases in `error-walk`, `f837`, `work`. With it `close-guard` and `close-question-f1385`, as nothing unsaved is left; `close-held-f1382` and `crash-notice-f1402` move to the screens first |
| d | run workspace and comparison (`workspace` 2531) | e2e `workspace`, `workspace-first-open`, `compare`, `plot-first-draw-f1364`, `idle-frames`; unit `workspace`, `compare`; cases in `provenance`, `provenance-f828`, `responsiveness`, `sites` |
| e | run list and control (`runs` 2807) | e2e `runs`, `runs-f1164`, `run-control`, `run-list-f1403`, `run-copied-f1239`, `run-bar-keyboard`, `strip-focus-adr1604`, `lists-diverged-f1369`; unit `runs`, `run-control`, `row-store-f1403`, `same-rows-f1403` |
| f | the canvas of `show_view` (`canvas` 1791) | the 29 e2e files `canvas-*`, `export-*`, `reason-*`, `quiet-*` and the 10 unit files `canvas-*`, `reason-*`, `quiet-*`; `export_view` stays, so its e2e files are rewritten, not dropped |
| g | the project home (`project` 2988, `studio-settings` 385) | e2e `project`, `project-folder`, `project-states-f1370`, `project-answer-f1370`, `trash`, `sites`, `claude-code`, `theme`, `theme-surfaces`; unit `project-home`, `first-path`, `claude-code`, `trash`, `sites` |

Every other e2e file only passes through the home to open a project, and needs the start of step 1's screens in place of `launchStudio`.

**Recommendation.** First the progress screen (D9), since without it residuals can be seen only on pages d and e. Then step 1. Then a, b and c, whose work Claude does by tools already; then d and e; f after a decision which views of `show_view` become screens; g last, because every other page is reached through it. Light or dark needs a place in the screens before g.

## Decision

`done` if K1 to K16 are met and every planted fault is caught; else `partial` with the misses named. D9 does not decide.

## Not covered

A person who opens the normal Studio on a project whose screens are shown sees them twice, as with two Studios today; so do two starts by hand within the same few milliseconds. macOS. How the screens look, which this item does not change. A client that ends its children by force ends the Studio with them.

## Addendum 1 (2026-12-27): which tests start the Studio themselves

Step 1 above names six e2e files that start the Studio without `launchStudio`. That is wrong in three places, by the source: `actions-rcfd` and `undo-rcfd` start no Studio, and `f837` starts one, in "a project folder given on the command line opens at start". The files are five: `shell`, `theme`, `primitives`, `f837` and `trial-f1423`. With the switch `--pages` in them and in `launchStudio`, `windows-f1421` needs no change either.

The maintainer has approved that switch in these six files on 2026-12-27: "yes to all three studio changes". It goes to `main` in a pull request of its own, before the default changes.

## Addendum 2 (2026-12-27): step 1 registered, screens are the usual start

Written by Claude Opus 5.6 (`claude-opus-5-6`) before its code and before any run of its checks. It is F-1546, the follow-up `screens-only-start`.

**E1, the start.** `rcfd-studio <PROJECT_DIR>` shows the open windows of the project and no home, as `--screens` does. `rcfd-studio --pages <PROJECT_DIR>` is the start of before. `--screens` stays, and wins over `--pages`. A start without a folder shows the home, with or without `--pages`, until the pages go: there is no project whose windows could be shown.

**E2, nothing to show.** A person who starts the Studio on a project without an open window would see nothing for ten seconds and then an end. So when it ends without having shown a window, none is open and no other Studio has the project, it says so in a message of the system: no window is open, Claude opens them, and how to reach the pages. The start by a tool (`--screens`) stays silent.

**E3, what a folder on the command line loses.** A folder that is no project, or a Studio without an engine, is said in the message of a failed start (D3), not on the home. The Studio starts no service then.

**E4, the trial.** `scripts/windows-trial.mjs` starts the Studio with `--pages`: the trial compares the windows with the pages, and its Studio has to wait for Claude.

| Check | What | Limit |
|---|---|---|
| S1 (unit) | the rule of E1 for each combination of folder, `--pages` and `--screens`, packaged and by `electron .` | all |
| S2 (e2e) | started with the folder alone, on a project with an open window: that window and no other was ever there; it ends by itself after the close | all |
| S3 (e2e) | started with the folder alone, on a project without one: no window was ever there, the message is said, exit code 0 | all |
| S4 (e2e) | started with `--pages` and the folder: the home of the project | all |
| S5 | existing tests | none edited beyond the approved six |

Planted fault: the rule that does not read `--pages` (S1). In a test the message goes to the error output, as no dialog is shown there; how the dialog looks is not checked.

## Addendum 3 (2026-12-27): a small window where there is nothing to show, registered before its code

The lead's order for F-1546. It replaces two points of addendum 2, of which nothing has been merged: the home at a start without a folder (E1) and the message of the system before a silent end (E2).

**G1, without a project.** `rcfd-studio` alone shows one small window: what this program is, and that Claude opens its windows when it is asked in a project folder. It has no link, no button and no way to the pages, and no engine or service is started. Closing it ends the program. `rcfd-studio --pages` is the home, as it was.

**G2, in a project without an open window.** The same small window, with the name of the project. Whether one is open is asked of the engine (`rcfd project window-list`), since the view of the project says nothing before its first reading. The Studio counts as open meanwhile, so a window that Claude opens comes here and the small one goes. When the person closes the small one, the program looks once more for open windows, as before every end (D3), and ends. Once a window has been shown the small one does not come back: after the last close the 10 s of D3 hold.

**G3, what stays.** The start by a tool (`--screens`) shows no small window and ends silently (D2, K2). A folder that is no project is said in the message of a failed start (E3). `--pages` gives the pages, unchanged.

**G4, scripts.** Those under `apps/studio-web/scripts` that need the home start with `--pages`: the measurements, the gallery, the field view and the check of an installed Studio.

| Check | What | Limit |
|---|---|---|
| S3 (e2e), new text | started with the folder alone, on a project without an open window: the small window alone, with the project's name; `open_window` brings the window into the same process and the small one is gone | all |
| S6 (e2e) | started without a folder: the small window alone, no home, no link and no button; its close ends the program with code 0 | all |
| S7 (unit) | the rule of G2: shown once, only with nothing open; not after a window was shown; gone when one opens; its close by hand ends at once; never for `--screens` | all |
| S8 (unit) | which start shows it, for each combination of folder, `--pages` and `--screens` | all |

S1, S2, S4 and S5 stay. Planted fault: the small window that stays when a window opens (S7).
