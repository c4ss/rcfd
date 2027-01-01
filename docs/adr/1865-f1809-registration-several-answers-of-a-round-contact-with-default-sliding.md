# ADR 1865: F-1809 registration: several answers of a round contact with the default sliding

Status: **REGISTERED 2027-01-01, a study; no code, and none of its checks has run.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1809-answers-of-a-round-contact.md` ([the brief](briefs/f1809-answers-of-a-round-contact.md)). Rules: [agent-rules.md](../process/agent-rules.md) (`docs/process/agent-rules.md`), version 10. Base: the branch of F-1772 ([ADR 1828](1828-f1772-registration-the-bodies-of-a-cut-out-named-by-the-user.md), amendment 10), where it was found.

Size (agent): done; 0; 0; 0; 150000

## What is known

A press fit, a quarter of a shaft in a ring (radii 30, 40 and 50 mm, 20 mm high, interference 20 um, pressure in the bore), 8-node bricks, the same cells on both sides of the contact. Runs on a desktop. Largest von Mises stress of the shaft at the contact over all rows, MPa:

| Cells through the wall, on the quarter circle, along the axis | default sliding | `small` | by how much the gap would differ on the other face, um (from the warning) |
| --- | --- | --- | --- |
| 6, 6, 2 | 96.8 | 90.3 | 0.28 |
| 6, 6, 4 | 93.8 | 90.4 | 0.23 |
| 6, 6, 6 | 107.2 | 90.5 | 1.0 |
| 6, 6, 8 | 107.2 | 90.5 | 1.0 |
| 2, 6, 4 | 107.6 | 92.9 | 0.98 |
| 6, 12, 4 | 101.4 | 90.3 | 0.28 |
| 6, 3, 4 | 106.9 | 92.4 | 2.7 |
| 6, 4, 4 | 108.3 | 90.6 | 2.0 |

The mean pressure by row is the same in all to 2 %. The case 6, 6, 4 seems to end in another answer on Linux than on Windows, which is concluded from a piece that was cut out of it. Every run with the default sliding ends without an error and has one warning: "N points rest on a face that was held to end the iterations, where another one is as near; ... so the pressure there is not settled". It names the pressure and not the stress.

## Questions

1. What decides which answer comes? To look at: the face that each point takes at a node shared by several faces, and the order of the faces; the hold that ends the iterations (ADR 1765); the number of load steps; rounding.
2. Is the warning enough? A user reads "the pressure there is not settled", and the mean pressure is right while the stress is up to 19 % too high.
3. Is `small` the better default for a press fit? It has one answer here. It is not for a contact that slides by more than a part of a face, and it changes results.

**No default is changed by this item.** The record ends with the numbers and a recommendation, and the maintainer decides.

## Checks

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| A the eight cases above with `small`, against the closed solution of two thick rings with the plain strain or stress that fits the ends, von Mises at the contact | 5 % for 6 cells through the wall | Lame | 3 % | 1.7 | code verification |
| B the same with the default sliding: how far each is off | none, told | as A | up to 19 % | none | solution verification |
| C each case of B with the numbering of the nodes and of the faces turned round, with 1, 3 and 10 load steps, on Linux and Windows: which of them moves the answer by more than 1 % | none, told | question 1 | the numbering | none | solution verification |
| D the share of the runs of B and C that are off by more than 5 % and have the warning | none, told | question 2 | all | none | solution verification |
| E the same fit with linear and quadratic tetrahedra | none, told | | less, since their faces do not match | none | solution verification |

Then, for the recommendation: a fit that is pushed along its axis by one cell, where `small` is off by its nature, and by how much.
