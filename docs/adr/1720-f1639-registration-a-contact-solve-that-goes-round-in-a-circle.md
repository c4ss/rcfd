# ADR 1720: F-1639 registration: a contact solve that goes round in a circle

Status: **REGISTERED 2026-12-28, after the diagnosis below, a prototype of D1, D2 and D5, and a search for meshes on which a small joint goes round; before the checks below were run hosted.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, under [the rules](../process/agent-rules.md), version 10. Branch `contact-cycle`, on `bolt-preload` (F-1576, F-1614).

Size (agent): done; 0; 0; 0; 150000

Acceptance (F-1639, from the message of the lead): a split joint with equal outlines converges without a value the user has to tune, tightened and under load; a circle is broken by a rule that can be defended, not by accepting the state; a solve that still fails names the contact, the number of points that change and some of their nodes with coordinates, and writes its last state with a clear mark that it is no solution; one line per iteration in the log and the progress; the time of an iteration is measured and named, and repaired if that is small; one `expansion` without `temperatures` is allowed or the difference is said; the docs say how wide the `tolerance` of a tie on curved faces must be.

## The cause

The item came from a report on a private model, which stays with its owner; nothing of it is given here. The cause shows as well on a small joint made for this decision (below) and on the study of ADR 1677, amendment 4. Diagnosis runs printed, for each iteration, the target face of every contactor point and the state of every contactor node:

| Case | nodes that open or close once the solve goes round | points that change their face | residual |
| --- | --- | --- | --- |
| joint with equal outlines, 3 x 4 and 2 x 3 cells, tightened | 0 | 1, between the same two faces, every iteration, 2.5 mm inside the outline | 1.038e-4, 1.019e-4 in turn |
| ring on a shaft of ADR 1677, 2 variants of its study | 0 | 1, between the same two faces | 1.7747e-4, 1.7554e-4 in turn |

So neither equal outlines nor the border of the closed zone is the cause.

The cause is the choice of the face. A target face is taken one percent beyond its edges (ADR 0507 amendment 2), so along every edge lies a strip where a point has two faces, and the search takes the one with the smaller gap. Loaded facets are not in one plane, so the two faces give the point two gaps. With face A the body moves so that B is the nearer one, and with B so that A is. The force jumps between the two, no state meets the residual with the face the search picks, and full Newton steps go to and fro for ever. A line search does not help: there is no solution to be found between the two.

Whether a point falls into a strip is chance. That is why another mesh, another penalty or a moved edge can seem to help.

## Decisions

- **D1, a circle is seen.** In a Newton solve, the faces of all contactor points are compared with those of the earlier iterations. When they are the same as in an earlier iteration, with others in between, the solve goes round.
- **D2, from then on a point keeps its face** as long as its projection lies on that face or at most 2 percent beyond its edge, twice the strip of the search. Only a point that leaves it is searched again. Both faces describe the same surface in that strip, and the search itself accepts either, so each is as good a measure of the gap as the other. What is taken away is the change between them. The equations, the tolerances and the test of the gap stay, so the state found is a solution: equilibrium to 1e-10, with a face under every point. The faces stay held through the later solves of the same call, since the circle would come back in each of them. To get back to a face it left, a point must cross two strips.
- **D3, no change without a circle.** A solve whose faces never come back takes every operation it took.
- **D4, what a solve says.** `contact::watch::watching(sink, work)` gives each iteration to a sink of the thread: load step, augmentation, iteration, relative residual, contactor points that changed (another face, opened or closed) per pair, and the displacement. The solid driver writes a line to the log and an event `solve` to the status stream; `rcfd solid` prints the line to standard error. The error of a solve that does not converge names each contact with changing points, their number, and up to 5 of their places. The last state goes to `<name>.not-a-solution.vtu` in the folder of the results, with the arrays `not_a_solution_displacement` and `not_a_solution_changing`, and the error names the file. The exit code and the refusal stay: no report and no `.vtu` of a result are written.
- **D5, the order and symbolic phase of the factor** are kept while the pattern of the matrix stays, by `SupernodalAnalysis` of ADR 0566, whose factor has the same bits.
- **D6, `expansion`** in `[temperature.materials.<name>]` takes one value without `temperatures`, as `conductivity` does: it is the constant of `[materials.<name>]`, and refused when that one is given too.

## Time of an iteration

With several ten thousand unknowns the numbers of the factor take the most time by far, then its order and symbolic phase, then adding up and reducing the matrix; the search and the contact forces take next to nothing. D5 takes away the second while no face changes. The first is the size of the factor. Fewer factorisations would need a Newton method that keeps the factor of the last solve, or a contact without repeated solves; neither is small, and neither is done here.

## Checks

New tests in `solid_case_joint_f1639.rs` (rcfd-api) and `solid_run_contact_f1639.rs` (rcfd-workspace), run hosted on Windows and Linux.

The joint: a base and a cover, each 20 x 20 x 15 mm, with equal outlines, Tet10 on meshes that do not match, and beside them nut, bolt and head, tied to them, with 5 kN of preload; then 2 kN that lift the cover. The solver before this decision goes round on the meshes used: cover and base of 3 x 4 and 2 x 3 cells, and of 3 x 5 and 4 x 4 cells (both while tightening), and of 4 x 3 and 2 x 3 cells (under load); 2 along the height. The search ran each mesh once and printed whether the solve ended; for the first mesh its forces were seen too (force of the bolt 5148.5 N).

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| C1 the joint, tightened, and under load: ends; every residual | 1e-10 | default tolerance | 1e-13 | 1e3 | acceptance |
| C2 the preload; the force of the joint along its normal against that of the bolt, tightened | 1e-6 of the preload | [tolerance table](../process/tolerances.md), closed form (equilibrium) | 1e-9 | 1e3 | closed form |
| C3 force of the bolt under load, and mean opening at the edge away from the bolt, against the joint with 4 x 4 cells in both | 2e-2; 1e-1 | estimate, coarse meshes | 5e-3; 3e-2 | 4; 3 | consistency |
| C4 with 2 iterations allowed: the error has the name of the contact, a number of points and a place inside the joint; the file is there with both arrays and no array of a result; no `.vtu` or report of a result | all | acceptance | all | exact | code verification |
| C5 lines, and events of a run: under load as many as `contact_steps` has iterations and solves together; the last residual of each solve at most 1e-10 | equal | acceptance | equal | exact | code verification |
| C6 one `expansion` against the same value in `[materials]`: displacements | equal bits | D6 | equal | exact | code verification |
| C7 the existing tests of contact, ties, conversion and solid cases, unedited | 0 failed | rule 3 | 0 | exact | unchanged default output |

Planted fault MU1: the faces are never held. C1 must fail with "not converged". Negative control N1: on the first mesh, tightened, the lines show two iterations in succession in which points change their face and none opens or closes, so C1 meets the circle.

A wider look, reported and not a check: the same joint on 384 pairs of meshes, how many end.

The outcome on private models is not part of this record.

Decision: all met: done. Any miss: not merged as done, no limit changed.

## Not covered

A circle of nodes that open and close: ADR 0507 D6 counts and names it, and none was seen here. Friction: F-1615 follows by itself. Contactor nodes one of whose points has nothing opposite: they carry no force (ADR 0551), so a joint whose round outlines differ by the height of a chord loses its outermost nodes; seen in the first case (81 points), not changed here.

## Addendum 1, 2026-12-28: first results, on one computer (Windows, 2 threads)

The limits stood in the text before these runs and were not changed. The hosted runs are still to come; C7 and the planted fault have not run.

| Check | Result |
| --- | --- |
| C1 | three meshes, tightened and under load: all end; largest residual at an end 2.4e-12 |
| C2 | preload to 2e-16, forces in balance to 1.5e-14 of the preload |
| C3 | bolt 8.3e-3, 2.6e-3, 4.7e-3; opening 6.3e-2, 3.4e-2, 1.2e-2 |
| C4, C5, C6 | met, those of the run as well |
| N1 | seen |

The wider look has not been completed. Before this decision 9 of the first 128 pairs did not end.

## Addendum 2, 2026-12-28: the first hosted runs

- **Linux**, run 52227550275, the 9 test files named for it (`solid_case_joint_f1639`, `solid_run_contact_f1639`, `solid_case_bodies_f1576`, `solid_case_preload_f1614`, and 5 of the contact solve): C1 to C6 and N1 are met. Two tests are red, `b_contact_default_bits_f615` and `b1_contact_default_bits`. Both compare with a hash recorded on Windows, and both stand on the approved list of tests that Linux leaves out.
- **Windows**, run 52229384040, those two tests and the two new files: all green. So a contact solve that does not go round has the bits it had (D3).

C7 with all existing files and the planted fault have still to run.
