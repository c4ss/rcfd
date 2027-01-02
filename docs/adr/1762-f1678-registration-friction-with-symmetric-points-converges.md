# ADR 1762: F-1678 registration: a contact with friction and `symmetric_points` converges

Status: **REGISTERED 2026-12-31, before any run of its checks.** The diagnosis and the trial below were made first, by hand on one computer (Windows); their numbers are given, so that a reader can tell which limits were set with knowledge. Results go in addenda at the end.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1678-friction-points.md` ([the brief](briefs/f1678-friction-points.md)). Rules: `docs/process/agent-rules.md`, version 10. Base: `5be6e7a62`, the branch `solid-trial-9`. Builds on F-1615 ([ADR 1698](1698-f1615-registration-coulomb-friction-for-the-contacts-of-the-solid-case-file.md)), F-1639 ([ADR 1720](1720-f1639-registration-a-contact-solve-that-goes-round-in-a-circle.md)), F-1667 ([ADR 1749](1749-f1667-registration-the-contact-pressure-at-single-nodes-where-the-faces-do-not-match.md)) and F-1673 ([ADR 1755](1755-f1673-registration-friction-iterations-that-do-not-grow-with-the-mesh.md)).

Size (agent): done; 0; 0; 0; 48790

## The problem

With `symmetric_points` the two pressed cylinders of F-1615 end in the second load step without an answer: 200 iterations, the relative residual the same in each. Without the key every load step ends in 45 to 57 iterations.

## The cause

Every iteration was printed with its step length, the points that change between sticking and sliding, open or closed, and face.

- In the fourth Newton solve of the step the search along the energy cuts the step to 0.48 and from then on to 1e-10. No point changes between sticking and sliding, and none opens or closes.
- Just beyond that place **one** contactor point gets another target face, and the slope of the energy jumps there from 1 to -0.86 of its value at the start. This is what ADR 1720 describes: near an edge a point has two faces with two gaps, and with either face the body moves so that the other one is nearer.
- ADR 1720 cures it by holding the faces once a solve has come back to faces it had before. **With friction the solve never comes back:** no step goes beyond the lowest point of the energy (ADR 1698), so it stands still on the border instead of going round.
- The tangent of F-1673 leaves nothing out. As soon as the faces are held, the same solve ends in two iterations.
- Whether a point meets such a border is chance. The same cylinders with 3 and with 5 cells over the half-width solve with the key. A flat block on a flat plate whose faces do not match (5 cells along the edge) stands still with the key in its first solve, at a share of 7e-8, and solves without it. The nine points can meet a border as well; no such case is known.

## The method

- D1. When the search cuts a step below 1e-6 of its length and a contactor point has another face just beyond that share, the faces are held as they are, by D2 of ADR 1720, and the search is made again. Standing still at a border so counts as a circle.
- D2. Only with `symmetric_points`. Without the key nothing is computed, so every result keeps its bytes.
- D3. Forces, tolerances, updates and what counts as solved stay as they are.

## Trial before this text

| Case | iterations of the four load steps without the key | with it, before | with it, D1 |
| --- | --- | --- | --- |
| cylinders, 4 cells | 49, 57, 47, 45 | none | 55, 67, 60, 51 (1.18 times) |
| block, 5 cells | 46, 59, 42, 46 | none | 45, 57, 43, 45 (0.98 times) |

Each held its faces once. The cylinders with 5 cells, which hold nothing, take 55, 67, 58 and 61, so the hold is not what costs the few more.

## Checks

New test file `crates/rcfd-api/tests/solid_case_friction_points_f1678.rs`.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| R1 | cylinders of F-1615 with the key: solved; iterations over those without; most in one Newton solve; faces held | yes; 1.25; 15; yes | "about as many"; the trial | 1.18; 9 | 0.07; 6 | solution verification |
| R2 | the same for the block | yes; 1.25; 15; yes | as R1 | 0.98; 11 | 0.27; 4 | solution verification |
| P | press fit with the key, Q2 of F-1667, unedited | 2.5 % there; stays 0.65 % | ADR 1749 | 0.65 % | none | validation |
| B | the friction and contact tests without the key, unedited; displacements of the cylinders by hand | equal bits | D2 | equal | none | unchanged default output |

Planted fault: the faces are not held at the border. R1 and R2 must fail.

Decision: all met: done. Any miss: not merged.

## Addendum 1, 2026-12-31: more of the trial (before any hosted run)

By hand, without D1 unless it says so:

- **The flat block with 6 cells** meets a border too, in its first solve, and with D1 goes on after one hold. With 4 cells it meets none and takes 178 iterations against 181 without the key.
- **Smaller load steps** are no way out. The cylinders with four load steps a stage solve, since another state meets no border. The block with eight stands still in the same first solve.
- **`coupled_friction`** gets through on both: its search follows the residual and not the energy, so it can go over a border and the circle is seen. It is a choice of the library alone and for small meshes.
- **Several states?** With the nearest faces instead of the held ones the residual of the block's answer is 4.5e-4 to 7.5e-4 instead of 1e-13, for 2 to 8 points. So with the faces that the search would pick this is no solution, as ADR 1720 says of its case; with the held ones it is.
- **A curved block** on the plate was to be the third pair. It had no result: with one mesh the case was refused, since the block was not held at the start, with another the first load step had a singular matrix with and without the key.

## Note, 2026-12-31: used by F-1681

[ADR 1765](1765-f1681-registration-a-contact-solve-that-goes-round-says-where-and-what-to-do.md) takes D1 for its second try of a solve without friction, with or without `symmetric_points`. A point beside the target that is about to come over it now gets the face beyond when faces are held. The report entry `points_between_two_faces` stands in `contact_out_of_circles`, for each load step.

## Addendum 2, 2026-12-31: the hosted runs

Code: `ff1dbb2b8`, together with F-1681; the runs are listed in ADR 1765, addendum 1. The same on Windows and Linux:

| Check | Result | Limit |
| --- | --- | --- |
| R1 cylinders: iterations with the key over those without; most in one solve | 1.18; 9 | 1.25; 15 |
| R2 block: the same | 0.98; 11 | 1.25; 15 |
| P, B: the tests that are there, unedited | passed | |
| planted fault | caught by R1 and R2 | |

**Decision: all met, done.** Size (actual): done; 0; 0; 0; not measured.
