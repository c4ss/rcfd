# ADR 1790: F-1734 registration: a place is judged by the whole picture

Status: **REGISTERED 2026-12-31, written before any code of F-1734 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1734-a-place-judged-by-half-a-picture.md` ([the brief](briefs/f1734-a-place-judged-by-half-a-picture.md)). Rules: `docs/process/agent-rules.md`, version 10.

Size (agent): done; 0; 0; 0; 92408

Check W7 of F-1581 went red now and then: the wall was not where the test looked for it, because the view had moved.

## What was found, before this registration

Run 53017513305 (Windows) did W7 40 times and wrote down what the window knew when it judged the reading of the probe. The probe is on a wall that the body hides from the eye; its place is well in the middle of the view.

| In the picture at that moment | Repeats | Judged | View | W7 |
|---|---|---|---|---|
| `cut` only | 36 | free | stays, body not faint | passed |
| `body` only, or both | 4 | hidden | moves, body faint | failed |

A first picture grows object by object, and a reading is judged once, as soon as one object is there. So the same commands give one view or the other by the order in which the objects are read. **A person sees this**: mostly a mark behind a solid body, with nothing said of it, and now and then a view that moves for no gain, since a move in the same direction does not free the place. It is a fault of the program. W7 passes for the wrong reason in the other cases and is not changed.

It corrects what ADR 1773 says of W7 in its third addendum: the place was not in sight.

## Design

It refines D7 of ADR 1682.

**D1.** A reading is judged when all that the window wants to show is in its picture: not while the first picture grows, and not while the objects of another time are being read. It is judged at the next whole picture.

**D2.** A place that is well in the middle of the view and hidden does not move the view. What hides it is drawn at a quarter of its opacity, as today. The view moves only for a place that is not well seen (D7: the middle six tenths, a section not from its edge), or while it is still on its way.

## Checks

| Row | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| H1 | a window with a body and a cut opens, and a probe on a wall hidden by the body is placed at once; three windows one after the other, the last with a seek before the probe | in each the body is faint, and the camera has the eye and the target of the scene | D1, D2 | as stated | exact | code verification |
| H2 | W7, unchanged, 40 times on Windows | 0 red | 4 of 40 before | 0 | exact | code verification |
| H3 | the existing tests; type checks, lint, `process_report.py --check` | pass, none edited | rules | pass | exact | unchanged default output |

W7 asks for a colour distance over 20 between body and ground. With H1 the body is faint in it: any colour of the map is at least 170 from the ground of the picture, so a quarter leaves more than 40.

**Planted faults,** committed, each caught by H1: M1, a reading is judged as soon as one object is there; M2, a hidden place moves the view. M1 depends on the order of the reads: one window shows it in about 36 of 40 cases, three in all but one of a thousand.

## Decision rule

**Done** if H1 to H3 are met and both faults are caught. **Todo** if H1 or H2 fails.

## Not covered

- What hides a place is found once per reading. When the clock then moves and another object comes before the place, nothing changes until the next reading, as D7 has it.
- Turning the view so that a hidden place is in open sight.

## Addendum 1 (2026-12-31): the design as registered fails H2

Run 53021414359 (Windows): H1 10 of 10 green. **H2: W7 40 of 40 red.** At its second time the test finds the wall at pixel 228 and expects 229.06, 1.06 away with a limit of 1; in the opaque body it was 229 in all 36 repeats of the first run that came so far. The camera is where the scene has it (H1), so what differs is that the body is now faint in every repeat. Why the edge of the faint body is found one pixel further out was not looked into.

The pull request's check of the planted faults (run 53021339491) caught M1 and M2.

## Amendment 1 (2026-12-31, after run 53021414359, before the code of it and before any run with it)

The failure shows more than a pixel. With D1 a hidden reading always makes the body faint, and D7 keeps it so until the next reading: whoever then plays the run sees a faint body at all times, for a value that belongs to one of them.

**D3.** What hides a reading is faint only while the window shows the time it was read at. When the window shows another time that ends, and it does not come back with the clock. A reading of another time than the one shown makes nothing faint; whether the view moves for it is as in D2.

This takes the place of "until the next reading" in D7 of ADR 1682 where the time changes first. H2 keeps its limit, 0 red of 40, and nothing of W7 is changed.

| Row | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| H4 | in the last window of H1, after its body is faint: a seek to another time, then back | nothing is faint at the other time, nor after the way back; the camera is the scene's | D3 | as stated | exact | code verification |

**Planted fault** M3: the body stays faint at another time (H4 must fail). **Done** now needs H1 to H4 and the three faults.

## Addendum 2 (2026-12-31): the results with amendment 1

Run 53026549953 (Windows, the pull request's commit 860b26773): **H2 met,** W7 0 of 40 red, and the wall is found where it was before F-1734 (226, 229 and 234 px). **H1 and H4 met,** 10 of 10.

**H3 met** (runs 53026514355 and 53026514404, the same commit): the Studio's tests 1257 passed on Linux and 1249 on Windows, none failed and none edited; the planted faults M1, M2 and M3 are caught. All rows are met, so F-1734 is **done** by its decision rule as amended.
