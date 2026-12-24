# ADR 1463: F-1372 registration: an Escape right after a number was pressed

Status: **REGISTERED 2026-12-24, written before any code of F-1372 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief `docs/adr/briefs/f1372-provenance-focus.md` ([the brief](briefs/f1372-provenance-focus.md)) and follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1372-provenance-focus` from a4e7038bb. Scratch folder `E:/projects/cfd/w49i-work/f1372-provenance-focus-scratch`.

Size (agent): done; 0; 0; 1; 140000

## The question

In CI run 51486113861 `provenance.spec.ts:252` failed once: the button "Provenance of lid_drag" was focused, and for 5 s it did not have the focus. The brief supposes that the panel was drawn again after the focus was set.

## What the trace of the failed run shows

The trace in the run's artifact holds the page after every step (times in ms):

| Time | Step | Page |
|---|---|---|
| 748564 | Enter on "solver time" | |
| 748572.5 | after Enter | its popover is mounted and the root of the page is `inert`; the focus is still in the page (the tab panel has `data-focused`) |
| 748574 to 748577 | the test reads the popover's text | |
| 748578.6 to 748580.7 | Escape | no change of the page |
| 748589 | count of the report buttons | **the popover of "solver time" is still open**; now the focus has left the page |
| 748595 | `focus()` on "lid_drag" | refused: the page is inert |
| 753615.5 | the test gives up | the popover is still open |

So the button was not drawn again and did not lose a focus. The Escape was lost, 14 ms after Enter; the popover stayed open and kept the page inert.

## The cause, as read in the code

Escape closes a popover through React Aria's handler, which only sees the key when the focus is in the popover. The dialog takes the focus in an effect of its own, some tasks after it is mounted. ADR 0845 (RD1) closed this window for Ctrl+I: `askOpen` of `registry.ts` keeps a token until the dialog has the focus, and an Escape until then closes the popover from the registry. A number opened by Enter, Space or a click calls `entry.open()` without `askOpen`, so it has no token. ADR 0871 (RX'') helps only when the focus is on no element; here it was still on the number.

A person loses the key in the same way: Enter or a click, then Escape before the dialog has the focus. On a fast machine the window is some milliseconds, on a loaded one as long as the page is held. The popover then stays open against the key. That is a fault of the application, and the existing test is right.

## The change

FP1. Every way to open a number goes through `askOpen`: the click of the button `Provenance` (Enter and Space come as a click), `openMember` and `openTrigger`. Nothing else changes: the token's rules are those of ADR 0843 and ADR 0845.

What follows from the token for these ways: an Escape before the popover is mounted cancels the open; an Escape after that and before the dialog has the focus closes it; afterwards the key is React Aria's as before.

KK5d of `tests/unit/provenance-focus-f1000.spec.ts` says in its title that a popover "opened by a click" is not closed by the registry. It calls `setOpened` with no open asked for, so it checks something that stays true (no token, no action) and is not edited. Its title no longer describes a click; that goes to the maintainer as a question.

## Checks

The new e2e spec makes the order by force: a MutationObserver sends the Escape in the microtask after the popover is mounted, before any other task, so before the dialog's effect. It first asserts that the popover is there and the focus is not in it; if that does not hold, the case fails as not forced.

| Check | What | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| Q1 | cause: the new e2e spec against the base's sources | FO1 and FO2 fail, each with the popover open after Escape | the trace above | both fail | none | code verification |
| Q2 | FO1: Enter on a number of the selected run, Escape forced before the dialog has the focus, 10 times | every time: no popover after ten frames and 200 ms, the focus on the number, and the next number then takes the focus | the brief | 10 of 10 | none | code verification |
| Q3 | FO2: the same with a mouse click, 10 times | as Q2 | the brief | 10 of 10 | none | code verification |
| Q4 | FO3: Enter, no Escape until the dialog has the focus, then Escape | the popover opens, takes the focus, closes; focus on the number | unchanged behaviour | passes on base and branch | none | unchanged default output |
| Q5 | unit: `openTrigger` and `openMember` followed by an Escape before the mount and before the focus | cancelled; closed once, and the key stopped | ADR 0845 KK5a, KK5c | pass; fail on the base | none | code verification |
| Q6 | mutations: the button's open without `askOpen`; `openMember` and `openTrigger` without it | each caught | rules | caught | none | code verification |
| Q7 | all existing `provenance*` specs, unit and e2e, unedited | pass locally; pass in 6 hosted ubuntu jobs, processor models recorded | the brief of F-1370 | 6 of 6 | none | unchanged default output |
| Q8 | `npm run typecheck`, `npm test` whole, `docs_site`; every existing mutation patch applies | pass | rules | pass | none | unchanged default output |

The passes of Q7 do not prove the cure, since the race is rare (one failure among the known runs); Q1 to Q3 do.

Decision: `done` if Q1 to Q8 are met. If Q1 does not fail on the base, the cause above is wrong and the work stops for an amendment.

## Not covered

Keys other than Escape pressed in the window; other overlays of the Studio (lists, menus), whose focus is React Aria's own; a number without a subject, whose press opens nothing and leaves a token for ten frames, as Ctrl+I does today.

## Amendment 1 (2026-12-24, before any change of the application and before any counted run)

**The first try of Q1 did not force the order.** On the base FO1 and FO2 stopped at their own first assertion: in the microtask after the popover was mounted the dialog had the focus already. FO3 passed. By the decision rule the work stopped here for this amendment.

**What a probe showed.** It noted each click, mount and change of focus in four openings on the base. In three, React drew the popover and ran the dialog's effect in one go. In one, the popover was there, the root was `inert` and the number still had the focus; the dialog took it 1.4 ms later. The state of the failed CI run is the second kind. React runs such an effect either at once or in a task of its own, and ADR 1460 found that Chromium holds such tasks after a key press until the next frame. So the cause stands, but the microtask after the mount is not always in the window.

**The order is now forced in two ways:**

- *Late focus* (FO1 with Enter, FO2 with a click): the page's `focus()` of the popover's dialog, and of nothing else, is put off by one task. In that task the Escape comes first and then the focus, if the dialog is still there. This is the second kind above, every time. The case asserts that at the Escape the popover is there and the focus is not in it.
- *Keys in a row* (FO5): the click and the Escape are sent in one task, as a held page gets them. The case asserts that no popover is there at the Escape.

| Check | What | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| Q1 | cause: FO1, FO2 and FO5 against the base's sources | each fails with the popover open after Escape, not at the assertion of the order | above | all fail | none | code verification |
| Q2, Q3 | as registered, 10 times each, with the late focus | as registered | as registered | 10 of 10 | none | code verification |
| Q9 | FO5, 10 times | as Q2 | as Q2 | 10 of 10 | none | code verification |

All other checks stay as registered. If one of the three does not fail on the base as said, the work stops again.

**A correction to the size**: further registrations 1.

## Amendment 2 (2026-12-24, before the second run of Q7 and the first whole run of Q8)

**The first run of Q7 failed**: hosted run 51513759760 on e088052de, 6 jobs (EPYC 9V45 twice, EPYC 7763 three times, Xeon 8573C). In every job all existing `provenance*` specs and FO1, FO2, FO3 and FO5 passed, and one new unit case failed, FO4a with `openTrigger`; 59 passed, 1 skipped, 1 failed.

**The cause is in the new unit test, not in the application.** Playwright runs several spec files in one process. `registry.ts` adds its listeners once, to the window of the file that loaded it first (`provenance-focus-f1000.spec.ts`), so the Escape of the new file went to a window nobody listened to. Run alone the new file passes, and so does the rest of it after the failure, in a new process. `provenance-record-f1000.spec.ts` has met this before and loads the registry with a query of its own; the new spec now does the same.

The local `npm test`, begun on the same commit, was stopped before its end and counts for nothing.

**The second run of Q7**, once, exactly as the first, with that repair; no limit is changed. Q5 and the unit mutation of Q6 are run again, together with the other unit specs of the provenance.

**A correction to the size**: further registrations 2, heavy runs 2.

## Addendum 1 (2026-12-24): results

| check | measured | met |
|---|---|---|
| Q1 | on the base FO1, FO2 and FO5 fail at the first of ten times, with the popover open after Escape and the order forced | yes |
| Q2 (FO1), Q3 (FO2), Q9 (FO5) | 10 of 10 each | yes |
| Q4 (FO3) | passes on the base and on the branch | yes |
| Q5 (FO4) | 6 of 6 cases pass; the four of the window fail on the base | yes |
| Q6 | the button without `askOpen`: FO1, FO2, FO5 fail; `openMember` and `openTrigger` without it: four of the FO4 cases fail | yes |
| Q7 | second run 51514992439 on 70e486e11: 6 of 6 jobs, 60 passed, 1 skipped, 0 failed in each; EPYC 7763 three times, EPYC 9V74 twice, EPYC 9V45. The first run failed on the new unit test (amendment 2) | yes |
| Q8 | type checks pass; `npm test` on Windows 1015 passed, 0 failed, 21 skipped; `docs_site` passes; every existing mutation patch applies | yes |

The skipped case of Q7 is SC KT KQ of `provenance-f828.spec.ts`, which has its own condition and was not touched.

**The answer to the brief's question.** The button did not lose a focus: it never got it. The Escape before had been lost, the popover stayed open, and the page behind it was inert. A person who presses Escape soon after Enter or a click meets the same, so it was a fault of the application and it is repaired there. No existing test is edited.

**Deviations.** The first way of forcing the order did not work (amendment 1); the first hosted run failed on a fault of the new unit test (amendment 2).

Size (actual): done; 2; 2; 1; about 170000

**Not shown.** The failure of CI run 51486113861 was not reproduced as such; its state was made by force. It was seen once, so the hosted passes alone say little. Keys other than Escape in the window, and other overlays of the Studio, were not looked at. A number without a subject, whose press opens nothing, holds an Escape for ten frames, as Ctrl+I does.

**Decision.** `done`.

## Open questions for the maintainer

1. The title of the existing test KK5d (`apps/studio-web/tests/unit/provenance-focus-f1000.spec.ts:142`) says "a popover opened by a click, or one whose dialog has had the focus, is not closed by the registry". The first half is no longer true of a click; the test itself opens a popover that nobody asked for, and still passes. May the title say "a popover opened without being asked for" instead? Options: change the title only (recommended), or leave it.

## For the lead: roadmap entries

> Proposed status: done

> ADR 1463, 2026-12-24, done: an Escape pressed right after a provenance number was opened by Enter or a click was lost while the popover did not have the focus yet; the popover stayed open and kept the page inert, so the next number could not take the focus (CI run 51486113861). Such an opening now holds the Escape until the dialog has the focus, as Ctrl+I has done since ADR 0845. Forced orders fail on the base and pass 10 of 10 on the branch; all provenance specs pass unedited in 6 of 6 hosted ubuntu jobs (run 51514992439).
