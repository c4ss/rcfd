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
