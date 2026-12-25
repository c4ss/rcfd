# ADR 1485: F-1385 registration: no window closes over unsaved work without a question

Status: **REGISTERED 2026-12-24, written before any code of F-1385 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief `docs/adr/briefs/f1385-close-question.md` ([the brief](briefs/f1385-close-question.md)) and follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1385-close-question` from 45b0a1a63. Scratch folder `E:/projects/cfd/w49i-work/f1385-close-question-scratch`.

Size (agent): done; 1; 1; 1; 153425

## What the code does today

When a window is closed, the main process asks its page, and the page asks the person if a case has changes not saved (F-837). Read in `src/main/index.ts` and `src/renderer/case/closeGuard.tsx`, five ways lead past that question, or into none:

| | Way | Today |
|---|---|---|
| W1 | the page says nothing for 3 s: it is busy, or has stopped | the window may close; a busy page goes without a question as soon as it is free, and its changes are lost |
| W2 | the page has crashed, or crashes while it asks | the window closes; the changes are lost |
| W3 | the page cannot read the changes: the engine refuses or fails, or the question itself fails | it counts as "nothing unsaved"; the window closes |
| W4 | the page says it is asking, and stops then | the window stays, and every further close waits for the same answer: it can never be closed |
| W5 | W1 with a page that never answers again and a case open | since F-1382 the window stays for ever (ADR 1475, GL3a) |

The changes are not in the page. They are in the engine's session, and the main process's case editor (`src/main/case/editor.ts`) reads and saves them without the page. Only a value typed and not yet entered is in the page alone.

## Decision

**CQ1.** When the page does not answer (W1, W5), has crashed (W2) or says that it cannot tell (W3), the main process looks for itself. With no case open the window closes as today. Else it reads the changes from the engine, for at most 2 s, and asks by the system's dialog (`dialog.showMessageBox` on the window). The dialog names each file and its changes, or says that they could not be read, and says that a value typed and not entered may not be in the list.

**CQ2.** Its choices:

- **Wait** (first, the default, and Escape), when the page may still answer. The request stays open: when the page is free, it asks its own question. For a crashed page the choice is **Load the window again**, which loads the page and keeps the case and its changes; for a page that cannot tell, **Keep editing**.
- **Save and close**, when the engine names changes. The main process saves as the page's own choice does, onto the file as it was opened. If a save fails, nothing is closed and the dialog comes again with the reason.
- **Close and lose them**, or **Close** when the engine names none.

**CQ3.** If the page answers while the dialog is open or about to open, the dialog goes and the page's question takes over. An answer the person has already given counts.

**CQ4.** A further close while a request is open asks again: at once if the page has never answered; if it has, after it has not answered a call for 3 s (W4).

**CQ5.** The page answers `unknown`, a new word of `CLOSE_ANSWERS`, instead of `close` in W3. A session that is no longer on the service holds no changes and is passed over as today.

**CQ6.** In test mode no dialog of the system is opened unless the test has put its own in place: it would stand on the screen of the person who runs the tests. It counts as Wait. A quit in test mode asks nobody, as today.

The words and the order of steps go into a module without Electron, `src/main/closeQuestion.ts`, so that they can be tested without a window.

## Checks

| Check | What | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| Q1 | slow page: a change not saved, the page busy for 9 s, the window closed after 0.3 s | the dialog opens 3 to 6 s after the close and names file and setting; when the page is free the dialog is gone within 1 s and the page's question is there; `Save and close` writes the change. On the base the window closes with no question and the change is lost | the lead | 3.2 s | 2 s for the reading | code verification |
| Q2 | stopped page (endless loop), one test per choice | `Save and close`: the file has the change and the application ends within 10 s. `Close and lose them`: the file is unchanged and it ends within 10 s. `Wait`: the window stays, and the next close asks again within 1 s | the lead | 4 s | none | code verification |
| Q3 | the page answers just as the dialog opens: before the changes are read, between reading and opening, during the call that opens it, and in the same turn as the person's choice | in each order exactly one question is left, or the choice given counts; never a close without either. Unit test of all four orders, and the third in the real Studio, 10 times | the lead | as stated | none | code verification |
| Q4 | the page answers `asking` and stops then; the window is closed again (W4) | the dialog opens within 5 s of the second close | CQ4 | 3.1 s | 1.9 s | code verification |
| Q5 | the page crashes with a change not saved; the window is closed (W2) | the dialog opens within 3 s; `Load the window again` brings the Studio back with the change still not saved | CQ2 | 1 s | 2 s | code verification |
| Q6 | the engine does not answer (W1), and the page cannot read the changes (W3) | the dialog opens within 6 s and says that the changes could not be read | CQ1 | 5 s | 1 s | code verification |
| Q7 | a save that fails from the dialog | nothing is closed; the dialog comes again with the engine's words; the file is unchanged | CQ2 | as stated | none | code verification |
| Q8 | no case open, page stopped | no dialog; the window goes as in ADR 1475, R8, within 10 s | CQ1 | 6.2 s | none | unchanged default output |
| Q9 | the dialog of the system itself, on hosted Windows and Ubuntu: opened on the Studio's window, then taken away as in CQ3 | the call ends within 2 s, and the window can be used afterwards, 5 of 5 on each | CQ3 | below 0.5 s | none | code verification |
| Q10 | mutations: the main process closes as before when the page does not answer; the page answers `close` when it cannot read | Q1 and Q2 fail; Q6 fails | rules | caught | none | code verification |
| Q11 | `npm run typecheck`, `npm test` whole, `docs_site`, every existing mutation patch applies, no existing test edited | pass | rules | pass | none | unchanged default output |

Decision: `done` if Q1 to Q11 are met; else `partial` with the misses named.

## Not covered

- The end of the session of the system (log off, shut down): the system gives a program a few seconds, and no question of the Studio has been built for it.
- `Close project` and `Close the session` have the third way too (W3); the page is alive there and its session goes on, but the changes would be lost. If the repair is the same few lines it is made here, else it is a follow-up.

## Amendment 1 (2026-12-24, before any code)

In W3 the page is alive, so it asks by its own panel. The third way is thereby closed for `Close project` and `Close the session` as well, and leaves "Not covered".

**CQ5, new.** A case whose changes cannot be read, because the engine refuses, fails or has not answered within 5 s, is listed in the page's panel as "changes could not be read", and the panel asks as for a change not saved. `unknown` is answered only when the page cannot even list the open cases, or when its question fails; then the main process asks (CQ1).

**Q6, new.** (a) The page does not answer and the engine does not either: the system's dialog opens within 6 s of the close and says that the changes could not be read. (b) The page is alive and the engine does not answer: the page's panel opens within 7 s and says so, for the window and for `Close project`; nothing is closed before a choice. (c) The page answers `unknown`: the system's dialog opens within 3 s. The second mutation of Q10 takes the listing out: Q6b fails.

## Amendment 2 (2026-12-24, after the first hosted run and before the second)

Hosted run 51574452894: every check passed on Windows. On Ubuntu Q1 to Q4 passed, and Q5 stopped in the test's own preparation: after `forcefullyCrashRenderer()` the renderer wrote "Crashing because hung", and the main process had no `render-process-gone` within the 2 minutes of the test. Q6 to Q9 did not run there.

- Q5 now ends the renderer's process with SIGKILL. Its limits are unchanged.
- **Q5b, new:** the crash as in the first form, without waiting for the event. The dialog opens within 6 s of the close, by whichever way the main process learns of it, and names the change; `Close and lose them` ends the application within 10 s.

## Addendum 1: results (2026-12-24)

| Check | Result |
|---|---|
| Q1 | met: asked 3002 to 3015 ms after the close; the dialog goes when the page is free, the page's own question comes, `Save and close` writes the change |
| Q2 | met: ended 3032 to 3174 ms after `Save and close` (change on the disk) and after `Close and lose them` (file unchanged); after `Wait` the window stays and the next close asks again within 1 s |
| Q3 | met: all four orders in the unit test; in the Studio 10 of 10 rounds, each forced (the page became free inside the call that opens the dialog) |
| Q4 | met: asked 3002 to 3015 ms after the second close |
| Q5 | met in the form of amendment 2: at once after a crash, and `Load the window again` brings the change back |
| Q5b | met: Windows 6 ms ("The window has failed"); Ubuntu 3004 ms ("The window does not answer"): there the main process had not been told of the crash, and W1's way caught it |
| Q6 | met: (a) 5002 to 5028 ms; (b) 5412 to 5540 ms, window and `Close project`; (c) within 3 s |
| Q7 | met |
| Q8 | met: no question, ended after 6041 to 6260 ms |
| Q9 | met: the dialog of the system itself, 5 of 5 on hosted Windows and on hosted Ubuntu; gone 1 to 19 ms after the page was free, and a click in the window works |
| Q10 | caught: the first mutation by Q1 and by each of the three tests of Q2, the second by Q6b |
| Q11 | `npm run typecheck` passed; `npm test` 1066 passed, 0 failed, 22 skipped (this machine, before amendment 2). No existing test edited |

**On the base** (the two source files of 45b0a1a63, the new tests): Q1, Q2 (`Save and close`, `Wait`), Q4, Q5, Q6a, Q6b, Q6c and Q7 fail. In Q1, Q5 and Q6c the application ended with no question.

Hosted runs: 51574452894 (Windows 21 of 21; Ubuntu stopped at Q5, amendment 2) and 51576259709 (22 of 22 on both systems).

Two corrections of the tests' own faults after these runs: they wait until Playwright knows that the application has ended (the fault of F-1382's R8 in CI run 51570549130), and the reason of Q9's skip begins with this ADR's number, as CI's check of skips asks.

**What changes for a person.** A window that is busy for more than 3 s with a case open asks by the system's dialog, also when the engine knows of no change, because a value typed and not entered is known to the page only. Decision D16 of ADR 0801, addendum 13, said that a page that does not answer cannot hold its window; now the person decides.

**Not proven.** The log-off or shutdown of the system. The look of the dialog: it was opened by hosted machines and seen by nobody. macOS.

Size (actual): done; 1 session; 3 hosted runs; the whole local suite once. The gate branches are deleted.

## Open questions for the maintainer

None that holds the item. For information: decision D16 of 2026-11-17 let a page that does not answer go without a question; with a case open a person is asked now.

## For the lead: roadmap entries

> Proposed status: done
> ADR 1485, 2026-12-24, status: done. No window closes over a case with changes not saved without a question: when its page is busy, stopped, crashed or cannot tell, the main process asks by the system's dialog.
> Follow-up: a renderer that crashes while the system writes its core dump (F-1402).

## Addendum 2 (2026-12-25): where Q9 runs

Q9 (`e2e/close-question-f1385.spec.ts:437`) runs in neither Studio job of CI, because it opens a dialog on the screen; it runs only with `RCFD_TEST_SYSTEM_DIALOG=1`. Hosted run 51576259709 ran it on both systems.
