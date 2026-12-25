# ADR 1514: F-1402 registration: a window that has failed says so, also while Linux writes its core dump

Status: **REGISTERED 2026-12-24, written before any code of F-1402 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief `docs/adr/briefs/f1402-linux-crash-noticed.md` ([the brief](briefs/f1402-linux-crash-noticed.md)) and follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1402-linux-crash-noticed` from `f1385-close-question`, 74cc45827.

Size (agent): done; 1; 1; 1; 129293

## What is known (ADR 1475, addendum 3; hosted run 51576907638)

- After `forcefullyCrashRenderer()` on hosted Ubuntu the renderer has crashed, and the kernel hands its memory to systemd-coredump. Until that ends the process is not gone: Electron gave no `render-process-gone` within 40 s in 8 of 8, on origin/main as well, and `isCrashed()` was false. One dump was still being written after 88 s.
- In all 8 `/proc/<pid>/status` of the renderer said `CoreDumping: 1`.
- After SIGKILL and SIGABRT the event came within 9 ms.
- Read in the code: the Studio does nothing when a renderer is gone, on any system. The window stays blank without a word; only a close asks (F-1385).

## Decision

**LC1, how it is noticed.** On Linux the main process reads the line `CoreDumping` of `/proc/<pid>/status` of each window's renderer once a second. The kernel sets it to 1 only for a process that has already crashed and whose memory is being written. A page that is busy, stopped in a loop or waiting has 0. So no time and no missing answer is taken for a crash. On Windows and macOS `render-process-gone` comes at once and nothing is read.

**LC2, what is said.** When a renderer is gone or is dumping core, the main process shows the system's dialog on the window, once per crash: the window has failed, and, with a case open, what the engine holds as not saved (as F-1385 reads it). While the dump is being written it says that too.

- **Load the window again**, the default.
- **Wait for the report** while a dump is being written, else **Not now**; also Escape. The window stays as it is; a close asks as in F-1385.

**LC3, ending the process.** Weighed:

| | Way | For | Against |
|---|---|---|---|
| a | end it by itself after some seconds | the window comes back without a question | the dump is lost, which somebody may have set up on purpose; any number of seconds is a guess |
| b | never end it | the dump is kept | the window cannot be loaded again until the dump is done: minutes, or more |
| c | **end it only when the person chooses to load the window again (taken)** | nobody loses a dump without having chosen so; no time to guess | one question |

So it is ended after no time at all, only by a choice, and the button's words say it: "Load the window again (ends the report)". Just before, the main process reads the line again; unless it still says 1 for the same process, nothing is ended.

**LC4, unsaved work.** The case and its changes are in the engine's session and come back with the page. A close while the renderer is dumping core is treated as F-1385's crash (asked at once, not after 3 s), and its choice "Load the window again" goes the same way as LC3. If a question of F-1385 is open, no second dialog is shown.

**LC5, test mode.** As CQ6 of ADR 1485: no dialog of the system unless the test has put its own in place.

## Checks

All on hosted Ubuntu; those without a core dump on hosted Windows as well.

| Check | What | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| D1 | a renderer that crashes with a core dump, a change not saved | the dialog opens within 3 s of the crash, names the change and says that a report is being written. On the base no dialog in 20 s | the lead | 1 to 2 s | 1 s | code verification |
| D2 | its choice `Load the window again` | the page is back within 10 s, the change still not saved, the file unchanged | LC4 | 2 s | 8 s | code verification |
| D3 | its choice `Wait for the report` | 10 s later the process still says `CoreDumping: 1`: nothing has ended it; no second dialog | LC3 | as stated | none | code verification |
| D4 | the window is closed while the dump is being written | F-1385's question for a crash within 2 s, and one dialog only; `Save and close` writes the change and the application ends within 10 s | LC4 | 1 s | 1 s | code verification |
| D5 | a renderer that is only busy: an endless loop for 30 s, and the same with a debugger's stop | no dialog, and the process is there with the same number afterwards | the lead | as stated | none | code verification |
| D6 | a renderer that is gone at once (SIGKILL), on both systems | the dialog within 2 s; `Load the window again` brings the page back within 10 s | LC2 | 0.1 s | 1.9 s | code verification |
| D7 | unit tests of the reader: the line with 1, 0, missing, no such process, another process under the number | a crash only for 1; nothing ended unless 1 is read again for the same process | LC1, LC3 | as stated | none | code verification |
| D8 | mutations: the reader never says 1; the process is ended without a choice | D1 fails; D3 fails | rules | caught | none | code verification |
| D9 | cost: the time of one reading, 1000 readings on hosted Ubuntu | 95th percentile at most 1 ms (0.1 % of a second) | own limit | 0.05 ms | 20 times | cost |
| D10 | `npm run typecheck`, the Studio's jobs of ci.yml on the pull request, every existing mutation patch applies, no existing test edited | pass; the two known failures (ADR 1475, addendum 3) named if they come | rules | pass | none | unchanged default output |

**M1, reported without a limit:** how much has been written to systemd-coredump after 10, 60 and 300 s, and whether the event comes by itself within 7 minutes. My guess is that the renderer's large reserved address ranges are written as zeros; it is a guess.

Decision: `done` if D1 to D10 are met; else `partial` with the misses named.

## Not covered

- A crash of the main process or of the graphics process.
- A system that forbids reading `/proc/<pid>/status` of one's own processes: there it stays as it is today.

## Amendment 1 (2026-12-24, before any code)

**One dialog instead of two.** The notice of LC2 is F-1385's question for a crash, opened by the main process as soon as it knows of the crash and not only at a close. Its choices are then: Load the window again; Wait for the report (while a dump is being written) or Not now (Escape); Save and close, when the engine names changes; Close and lose them, or Close. With no case open the notice asks too; a close by the person closes such a window, as in F-1385. If the person has chosen to wait and the dump ends by itself, the dialog comes once more, because the window can be loaded without a loss now.

**D4, new.** The window is closed (a) while the dialog is open: no second dialog; (b) after `Wait for the report`, while the dump is still being written: the question comes within 2 s, `Save and close` writes the change, and the application ends within 10 s.

**D5, made exact.** "A debugger's stop" is SIGSTOP for 10 s and then SIGCONT: the state in which a debugger holds a process.

## Amendment 2 (2026-12-24, after the first hosted run, 51592166071)

Windows met D5, D6 and D7 in 3 of 3 rounds. On Ubuntu the notice came 614 to 708 ms after the crash (D1 so far as it went), D7 and D9 were met, and both mutations were caught. **D2 to D6 were not measured on Ubuntu**, by two faults of mine:

- The test asked the page for its list while the old page was being replaced. That call is refused ("Render frame was disposed before the request completed") and ended the test in 3 of 3 rounds. It now counts as "nothing listed yet"; the limit of 10 s is unchanged.
- The base was not built, because the new unit test, which needs the new code, was left in the tree.

Nothing of the application is changed. The run is repeated.

## Addendum: results (2026-12-24)

Hosted runs 51592166071 (Windows, 3 rounds, unit tests on both systems) and 51598010739 (Ubuntu, 3 rounds, neighbours, mutations, base). The commit measured on Ubuntu is 27569a273; Windows ran d48483481, and between the two only the test file and this text differ.

| Check | Result |
|---|---|
| D1 | met: the dialog 637 to 685 ms after the crash, the dump still being written, 3 of 3; on the base none in 20 s |
| D2 | met: the page is back 576 to 593 ms after the choice, the change still not saved |
| D3 | met: 10 s after `Wait for the report` the process still dumps core; no second dialog |
| D4 | met: (a) no second dialog; (b) the question 1 to 2 ms after the close, the change written, the application ended 3165 to 3229 ms after the choice |
| D5 | met on both systems, 3 of 3 each: busy for 30 s and held for 10 s, no dialog, the same process afterwards |
| D6 | met: the dialog 10 to 12 ms (Windows) and 13 to 15 ms (Ubuntu) after the end; `Load the window again` works. On the base (Ubuntu) no dialog |
| D7 | met |
| D8 | both mutations caught, by D1 and by D3 |
| D9 | met: median 0.15 to 0.17 ms, 95th percentile 0.22 to 0.31 ms |
| D10 | `npm run typecheck` passed; the neighbours (`close-question-f1385`, `close-guard`, `close-held-f1382`, `project-states-f1370`) passed on Ubuntu; every committed mutation patch applies; no existing test edited. The Studio's jobs run on the pull request and are reported there |

The table of checks calls D9's kind "cost", which is not one of the four kinds of the rules. It is:

| Id | Kind |
|---|---|
| D9 | code verification |

**M1 (one dump, hosted run 51595865249).** Left alone, the renderer's end was told by itself after 211.7 s, as a crash. Ended by SIGKILL 2 s into the dump, it was told within 35 ms, 3 of 3. How much had been written after 10, 60 and 300 s was not measured, so the guess about the zeros stays a guess.

**Not proven.** The look of the dialog: nobody has seen it. macOS. Whether the report is still usable when it was ended by the person's choice: it is not expected to be, and the button says so.

Size (actual): done if the pull request's Studio jobs pass; 1 session; 3 hosted runs; none on this machine.

## Open questions for the maintainer

None.

## For the lead: roadmap entries

> Proposed status: done
> ADR 1514, 2026-12-24, status: done. A window whose page has crashed says so within 3 s on Linux too, while the system still writes its report; the report is ended only when the person chooses to load the window again, and a busy page is never taken for a crashed one.

## Addendum 2 (2026-12-24, the pull request's jobs, and a correction)

CI run 51603557519 of pull request 83: every job green. Studio on Ubuntu 1081 passed, 22 skipped; on Windows 1075 passed, 28 skipped. D10 is met, so the item is `done`.

**Correction of the results table, row D5.** The page held as a debugger holds it was measured on Ubuntu only. It is held by SIGSTOP, which Windows does not have; there the test is skipped with that reason. On both systems it is measured that a page busy for 30 s brings no dialog and is not ended.

## Note of the lead (2026-12-24): both mutations are verified on Ubuntu

The tests D1 and D3 need a core dump by Linux and skip on Windows, so in pull request 94 both mutations passed there. They stand in
`UBUNTU_PATCHES` of `scripts/pr_check.py` now (F-1418).

## Addendum 3 (2026-12-25): the skips on Windows, in full

Written by Claude Opus 5.6 (`claude-opus-5-6`), after the reading of the skipped tests in ADR 1245, addendum 4. Two tests of this item skip on Windows and were not named above. They are registered here with the reason that each gives; no test is changed.

| Test (`apps/studio-web/tests/`) | Check | Reason on Windows |
|---|---|---|
| `e2e/crash-notice-f1402.spec.ts:217` | D4a | "ADR 1514: this system writes no core dump that holds a crashed process" |
| `unit/core-dump-f1402.spec.ts:45` | D9, the time of one reading | "ADR 1514: only Linux has /proc and is asked" |

The others that skip there are D1 with D2, D3 with D4b, and the part of D5 with SIGSTOP (`crash-notice-f1402.spec.ts:172`, `:194` and `:245`). All five run on Ubuntu, so D4a and D9 are measured on Ubuntu only.

Beside this, of ADR 1485: `e2e/close-question-f1385.spec.ts:437` (Q9) runs in neither job of CI, only with `RCFD_TEST_SYSTEM_DIALOG=1`.
