# ADR 1604: F-1239 registration: a late frame does not take the focus out of the strip that asks

Status: **REGISTERED 2026-12-27, written before any code and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the lead's task of 2026-12-27 (given as text: find why, in one container run, the focus stayed on "Stop…" after Enter and Tab, and show it on demand) and under [the rules](../process/agent-rules.md), version 9. It follows ADR 1472 (F-1381). Base: main at 4c1ec2f0a.

Size (agent): done; 0; 0; 1; 250000

## What was read

Container run 52035644161: `overlay-first-key-f1381.spec.ts:310`, first round. The step "Escape" passed in 47 ms. The step "Tab" that follows it at once sent Enter and Tab to the button "Stop…"; the strip was open, and the focus was on "Stop…" for 5 s. The container keeps no trace; the steps and the message are all there is.

When the strip closes, the focus is given back twice (`runs/RunControls.tsx`):

1. `useOverlayFocus` (ADR 1472) gives it to the button at once, and only when nothing else has it.
2. `refocus`, older than that, gives it to the button in the next animation frame, whatever has it by then.

If the strip is opened again before that frame, the second one takes the focus out of the open strip. The strip hears keys only while it has the focus, so neither its Tab nor its Escape works then. The test's step "Escape" ends as soon as the first one has acted, so its next step can come before the frame. This order of events is read from the source; the failed run does not show it.

## The repair

`refocus` gives the focus only when nothing has it, as `useOverlayFocus` does. It stays for the case that the button was replaced meanwhile (Stop… by Cancel… or by the words why there is none).

## Checks

| Check | What | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| C1 | new e2e `strip-focus-adr1604.spec.ts`, packaged Studio and `rcfd-runner`: the page's animation frames are held, as on a machine that draws late; Escape closes the strip, Enter opens it, then the frames run; Tab | the focus stays in the strip, and Tab goes to "Stop the run" | the lead's task | as stated | none | code verification |
| C2 | C1 on the base | fails: the focus is on "Stop…" | the lead's task | as stated | none | code verification |
| C3 | the committed mutation, which takes the condition away | C1 fails | rule 16 | caught | none | code verification |
| C4 | hosted Ubuntu, scratch file, nothing held: with the strip open, Escape, Enter and Tab handed over at once by the window's own input, 20 times on the base and 20 on the branch | branch: 20 of 20 on "Stop the run". Base: a count | own way of measuring | base: most lose the focus | none | code verification |
| C5 | the existing Studio tests, `overlay-first-key-f1381.spec.ts` among them | pass, none edited | the lead's task | pass | none | unchanged default output |
| C6 | `npm run typecheck`; `process_report.py --check` | pass | rule 7 | pass | none | unchanged default output |

Decision: the repair is `done` if C1 to C6 are met. If C2 passes on the base, the cause is not shown; a second hosted run is made at most, and then it is said so. F-1239 itself stays `partial`.

## Not covered

- Other places of the Studio that give the focus in a later frame (`project/ProjectHome.tsx`, `project/claudeCode.tsx`, `case/closeGuard.tsx`).

## Addendum 1, 2026-12-27: results

One hosted run (Ubuntu, 52046791584) built both versions; the base is main's `RunControls.tsx` with everything else equal.

| Check | Result |
|---|---|
| C1 | branch: 3 of 3 pass |
| C2 | base: 3 of 3 fail; the keep button has lost the focus after the held frames ran |
| C4 | branch: 20 of 20 on "Stop the run"; base: 0 of 20, each time on "Stop…" with the strip open |
| C6 | both pass |
| C3, C5 | run in the pull request |

Not registered, and measured in the same run: `overlay-first-key-f1381.spec.ts`, O5, ten times on a machine with four busy loops. Base: 5 of 10 fail, four of them with the words of the container run (expected `/^Stop the run/`, received "Stop…"), one because Escape no longer closed the strip. Branch: 10 of 10 pass. Without load it passes once on each.

So the program is at fault and not the test. A person who closes the strip and opens it again within one frame, or before a busy machine has drawn, finds that Tab and Escape do nothing in it.
