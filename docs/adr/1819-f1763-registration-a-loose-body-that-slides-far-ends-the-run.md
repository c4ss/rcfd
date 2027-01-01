# ADR 1819: F-1763 registration: a loose body that slides far ends the run

Status: **REGISTERED 2027-01-01, before any hosted run of its checks.** Results go in addenda at the end.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1763-loose-body.md` ([the brief](briefs/f1763-loose-body.md)). Rules: `docs/process/agent-rules.md`, version 10. Base: F-1744 ([ADR 1800](1800-f1744-registration-friction-on-a-round-surface-of-irregular-faces.md)) joined with F-1758 ([ADR 1814](1814-f1758-registration-a-contact-solve-with-metal-that-yields-ends-at-the-first-try.md)).

Size (agent): done; 0; 0; 0; 44000

## The problem

Without friction nothing holds a ring in a bore along the axis, however large the interference. The check at the start sees such a body only when its hold is at rounding. The flat faces of a mesh lean a little, so they seem to hold it. With the normals of F-1744 they lean far less, and a ring in a general case went 165 mm in a seat 8 mm high. The run ended with a warning and the advice to use `"finite"`, which does not help.

## When a body counts as loose

- D1. **Only where it has gone far.** The check is made at the end of a load step with `sliding = "small"`, when a closed point of a contact without friction has slid by more than 3 mean edges of the faces opposite. That option is meant for a fifth of an edge, so a result beyond it has lost its meaning. Below 3 edges the warning of before comes and nothing else.
- D2. **Only the way that nothing holds.** The rigid motions of all bodies are judged as at the start (ADR 1677), with the contacts closed at the end of the load step. First come the motions that all but the normals of contacts hold at most 1e-10 of the stiffest one; a body held by one node, a tie or friction is out here, however many contact points there are. Of these, a motion is free that the normals hold at most 1e-5 of the stiffest. So normals may lean by about 0.3 % by chance.
- D3. **The way is measured, not the freedom.** The rigid motion nearest to the displacements of each body is split into its free part and the rest. The run ends when the free part alone is more than 3 mean edges; a turn counts with the radius of the body. So a ring that a constraint moves on purpose over many cells goes on, though it may be free to turn.
- D4. The message names the stage, the load step, the body, the way in metres and in edges, the contact and the three remedies: `friction`, a small load that presses the body against another one, one held node.
- D5. Without `sliding = "small"`, and for a model that the check at the start does not judge (supports, rigid sets, cyclic symmetry, nodes that turn), nothing changes.

**What it may still do wrong.** A stop that is closed at fewer than one in 1e5 of the points of its body's contacts counts as no hold. A cone that holds by a slope of less than 0.3 % counts as a cylinder. Both end a run only if the body also went more than 3 edges that way.

## By hand, before this registration

Two rings with a fit of 30 mm and irregular four-node cells, in general cases.

| Case | Outcome |
| --- | --- |
| quarter ring in a seat with a floor, nothing holds it along the axis | ends in load step 1 of 15: 12 mm, 4 edges |
| the same held by 1 MPa; by friction 0.1; by one node | runs to its end; the movements of both sides add up to 0.2001 to 0.2006 mm for 0.2 mm |
| the quarter ring begins 12 mm above the floor and is pressed there | runs to its end, with the warning of before |
| full ring pushed by 10 N, nothing holds it | ends in load step 1: 66 mm, 14 edges |
| full ring moved by 20 mm by a constraint, free to turn | runs to its end, with the warning of before |

The first version looked for free motions among all motions at once. It let the quarter ring go on to 136 mm. The normals lean, so its free motion is mixed a little with the two that the symmetry planes hold, and that seemed to be a hold. D2 is the cure, and a planted fault puts that version back.

## Checks

New test file `crates/rcfd-api/tests/solid_case_loose_body_f1763.rs` (L1 to L3: two rings with a fit of 30 mm, irregular four-node cells, 12 against 10 round the quarter), one test in `solid_case_yielding_search_f1758.rs` (L4, L5) and a unit test in `contact/fields.rs` (U).

| Id | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| L1 | the inner ring pushed along the axis by 10 N, which nothing holds: the run ends, and the message has the body and the three remedies | yes | D1 to D4 | yes | none | code verification |
| L2 | the same with friction 0.2; with one node held: the run ends well, and the ring slid by at most | 1e-4 m | the remedies | 1e-5 | 10 | code verification |
| L3 | both ends of the ring moved by 10 mm without friction: the run ends well with the warning of before; way told, against 10 mm | 1e-4 m | D3 | 3e-5 | 3 | code verification |
| L4 | the quarter ring in a seat of ADR 1814 between its two symmetry planes, with nothing that holds it along the axis; before, it went 136 mm with a warning: the run ends and names the ring | yes | D1 to D4 | yes | none | code verification |
| L5 | the ring of L4 begins 12 mm above the floor, about 4 edges, and 1 MPa presses it there in the first of its load steps: the run ends well, with that way; the force on the floor against pressure times area | 2 % | D2: the contacts at the end of the step count | 0.2 % | 10 | code verification |
| U | a block on a plate, displacements given: the free way when it is moved along a held direction; along a held and a free one; with friction; held on a line and moved along the held direction; turned about that line | 0; 20 mm; 0; 0; 7.5 mm, each within 1e-9 m | D2, D3 | rounding | 1e6 | code verification |
| U2 | a block held along x and y by planes, in contact with a wall that leans by 0.1 %, moved 30 mm along z: the free way | 30 mm within 1e-6 m | D2 | 1e-7 | 10 | code verification |
| R | the tests of F-1744, F-1758, F-1699, F-1736, F-1681 | pass | D5 | pass | none | code verification |
| B | the other tests of contact, unedited, those with recorded bits among them | pass | D5 | pass | none | unchanged default output |

L4 takes the place of the third case of S1 in ADR 1814, which ran the loose ring to its end. Its two other cases stay.

Planted faults, each a patch: the run never ends (L1, L4 must fail); the whole way of the body counts, not the free part (U must fail); normals that lean hold (L1 must fail); the free motions are looked for among all motions at once, not first among those that only contacts resist (L4, U2 must fail).

Not covered: the second part of D2, which matters only beside 1e5 contact points; several loose bodies that move together; loose bodies with `"finite"`.

## Amendment 1, 2027-01-01, after the first run, before the next one: L3 moves the ring 20 mm

Run 53093883737, Linux and Windows: L1, L2, L4, L5, U and U2 pass, and the four planted faults are caught. L3 missed by its own condition: the ring had to go more than 3 edges, and 10 mm are 2.5 edges of 4.0 mm there. So it did not ask what it should. The run itself went on as it must. The ring now goes 20 mm, 5 edges; the limit of 1e-4 m stays.

## Results, 2027-01-01

Status: **DONE.** Two hosted runs on Linux and Windows, of F-1763 joined with F-1758, F-1759 and F-1744: 53093883737, and 53101506248 for the tests corrected after it. The values are the same on both systems to the figures given.

| Check | Value | Limit |
| --- | --- | --- |
| L1, the pushed ring | ends in load step 2 of stage 2: 27 mm, 7 edges; body and remedies named | yes |
| L2, friction; one node held | slid 4.2e-6 m; 4.5e-6 m | 1e-4 m |
| L3, moved by 20 mm, 5.0 edges | runs on; way off by 2e-6 m | 1e-4 m |
| L4, the quarter ring | ends in load step 1: 16 mm, 6 edges; the ring named | yes |
| L5, the ring that lands | runs on; force on the floor 0.14 % off | 2 % |
| U, U2 | pass | as registered |
| R, B | pass, those with bits recorded on Windows too | pass |

Two tests of other items failed in the first run and pass in the second: the forces of ADR 1814, recorded anew (its amendment 3), and a test of F-1732 in the version of its own branch (ADR 1788 amendment 3). The four planted faults are caught. They ran in the first run only.

Size (actual): seven commits of the agent; two hosted runs; not measured.
