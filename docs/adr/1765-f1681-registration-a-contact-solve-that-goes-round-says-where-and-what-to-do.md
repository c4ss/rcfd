# ADR 1765: F-1681 registration: a contact solve that goes round in a circle says where and what to do, and gets out by itself

Status: **REGISTERED 2026-12-31 in two parts.** Part 1, the message, before any hosted run of its checks. Part 2, the way out, gets its limits in an amendment before its code. Results go in addenda at the end.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1681-contact-circle.md` ([the brief](briefs/f1681-contact-circle.md)). Rules: `docs/process/agent-rules.md`, version 10. Base: `5be6e7a62`, the branch `solid-trial-9`. Builds on F-427 ([ADR 0507](0507-f427-registration-frictionless-contact-augmented-lagrangian.md)), F-1639 ([ADR 1720](1720-f1639-registration-a-contact-solve-that-goes-round-in-a-circle.md)) and F-1643 ([ADR 1724](1724-f1643-registration-the-contact-solve-of-a-joint-spends-its-time-in-the-matrix-factor.md)). Source: a complaint of a design session, passed on by the lead.

Size (agent): done; 0; 0; 0; 66034

## The problem

Tightening a bolted joint with contact at the joint and under the heads, no friction, four-node cells, ends before any load in "the active set cycled 4 times in one Newton solve". The message lists node numbers, hundreds of them, and says neither which contact it is nor what to do.

## The case here

A cover of 60 x 20 x 12 mm on a flange, two bolts at its ends whose heads reach 8 mm over it, 20 kN each, interference 1e-7 m, `condense = "on"`. The upper face of the cover has a ridge 0.03 mm high under the edge of each head. All of four-node cells; the meshes do not match.

- It ends in the same message, in the tightening, at the Newton iteration 8.
- **The cause is the size of the first steps.** At the start every point is closed by the interference. The first full Newton step opens most of them, the next closes too many, and so on: no iterate is near enough for the set of closed points to settle. This solve takes every Newton step whole. The solve with friction does not: it ends each step at the lowest energy (ADR 1698), and the 200 circles that it is allowed are for points that change between sticking and sliding.
- In other meshes of the same joint the first step opens **all** points of a body. The matrix is then singular, and the message is one about a pivot. It is the same fault.
- More load steps make the first step smaller. They divide the tightening too. Of 15 meshes and shapes of this joint on which one step failed, `steps = 10` got 13 through and `steps = 3` got 10. So it helps often and not always.
- An edge shared by four faces, far from the contacts, was in the mesh of the complaint. That mesh solves with a flat surface under the heads or with more load steps, so the edge does not stop the solve.

## Part 1: the message

- D1. The error of a circle names for each contact how many of its points open and close in turn, and the point with the largest pressure, with the pressure, the overlap there and the place in the undeformed model. Of the nodes at most 20 are listed, with the number of the others.
- D2. The error of a solve that ends at `max_iterations` has the same point for each contact. It already names the points that still change (ADR 1720). Where only rounding is left it says none of this, since neither surfaces nor steps are to blame.
- D3. Both advise more load steps and a look at the two surfaces at that place.
- D4. The words that were there stay where they were. No number of any solve changes.

The pressures belong to an iterate that is no solution. They point at a place and are no result.

## Checks of part 1

New test file `crates/rcfd-api/tests/solid_case_contact_circle_f1681.rs`, the case above.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| M1 | the circle: each of the three contacts with its number of points; the place under a head lies on the cover below it, with an overlap and a pressure above the mean of 2.1e8 Pa; the advice; length | all; 2000 characters | D1, D3 | all | none | code verification |
| M2 | `max_iterations = 3`: the same without the circle | all; 2000 characters | D2, D3 | all | none | code verification |
| M3 | `steps = 10` solves the case | solved | the advice must hold here | solved | none | solution verification |
| T | the tests that read the old messages, unedited: C1 of ADR 0507, C4 of ADR 1720, N1 and N2 of F-1653, R2 of F-1576 | pass | D4 | pass | none | unchanged default output |

Planted fault: the point with the smallest pressure instead of the largest. M1 or M2 must fail.

## Trial of part 1 (by hand, before any hosted run)

M1: 26, 8 and 8 points open and close in turn, largest pressure 1.06e12 Pa with an overlap of 4.4e-4 m under the edge of the head, 1086 characters. M2: 2.7e9 Pa, 1518 characters. M3: solved.
