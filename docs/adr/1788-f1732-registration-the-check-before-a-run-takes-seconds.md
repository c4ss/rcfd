# ADR 1788: F-1732 registration: the check before a run takes seconds

Status: **REGISTERED 2026-12-31, after measuring where the time goes and before any change of the code.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Rules: [agent-rules.md](../process/agent-rules.md), version 10. Base: be4aa868a, the branch of F-1694.

Size (agent): done; 0; 0; 0; 200000

Read: `contact.rs`, `contact/fields.rs`, `contact/friction.rs`, `tie.rs` and `nonlinear.rs` of `rcfd-fem`; `sparse_chol.rs` of `rcfd-linalg`; `solid_case.rs`, `bodies.rs`, `before.rs` and `cost.rs` of `rcfd-api`.

## Where the time goes

Two boxes of 60 by 1 by 60 cells of 10-node tetrahedra, one on the other: 87 846 nodes, 14 641 on each side of the joint. `rcfd solid --check` with timers, one run each on a busy machine, seconds:

| Part | No joint | Contact | Tie by nodes, default tolerance | Tie by nodes, tolerance of 7 cells |
| --- | --- | --- | --- | --- |
| mesh | 0.3 | 0.2 | 0.2 | 0.2 |
| rows of the tie | | | 1.7 | **149** |
| bodies that nothing holds: the contact at the start | 0.1 | **17.4** | 0.1 | 0.1 |
| heat, materials, equations (ADR 1763) | 0.0 | 0.0 | 0.2 | 0.3 |
| how the surfaces lie to each other (ADR 1779) | | 0.6 | 0.6 | 0.6 |
| estimate: the contact with every point closed | | **20.2** | | |
| estimate: its entries added to the matrix | | **13.4** | | |
| estimate: order and count of the factor | 0.7 | 9.9 | 1.8 | 1.8 |
| whole program | 3.7 | 66 | 7.5 | 155 |

- **From 19 s to 43 s:** the 19 s of the older build are the contact at the start. The rest came with the estimate of the memory of a contact (ADR 1713 amendment 5, ADR 1764), which looks for the contact a second time and adds its entries. That goes first.
- **The contact.** For every face near a point the second derivative of its gap is made, and spread over the nodes of the point's own face, before it is known whether this face is the nearest one. The first question needs no second derivative at all.
- **The entries.** Each pair of unknowns is listed once for every point that has it, some hundred million entries of 24 bytes, and then sorted.
- **The tie.** With a wide tolerance the nearest face is looked for by a full projection on every face within that tolerance, here more than a thousand for each node.
- The heat check of ADR 1763 and the search of ADR 1779 cost little.

## Design

- **D1.** The second derivative is made for the nearest face alone, after the search. Where no caller reads it, it is not made.
- **D2.** The entries of the closed contact go into their rows as they come, and each is kept once. Only their places matter to the estimate, not their values. Adding entries to a matrix sorts within a row and not the whole list; the sums keep their order, so their bits.
- **D3.** A tie and a heat contact look at the faces in the order of the distance to their boxes, and leave out those that cannot win. The rules that choose the face stay: for a tie, one with its foot inside before one without, then the nearest, then the first in the set. A face is left out only where a bound with room for rounding shows that it loses.
- **D4.** What the estimate counts, every output of the check, and every number of a run stay the same bits.
- **D5.** The order and count of the factor stay as they are.

## Checks

New file `crates/rcfd-api/tests/solid_check_time_f1732.rs` (T1, T2) and `crates/rcfd-fem/tests/tie_search_f1732.rs` (T3, T4).

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| T1 building and estimating the case of the table with a contact, hosted, release | 30 s | the table | 15 s | 2 | cost |
| T2 the same with a tie of 7 cells tolerance | 15 s | the table | 5 s | 3 | cost |
| T3 ties with a wide tolerance against a search over all faces written in the test: nodes, coefficients, distances; flat, tilted and curved faces of 3, 4, 6 and 8 nodes, nodes beyond the outline, nodes on an edge between faces | the same bits | D3 | equal | exact | code verification |
| T4 contact points found by the grid and by the loop over all faces, with their gaps; the tangent against differences of the force | the same bits; 1e-6 relative | D1 | equal; 1e-8 | exact; 100 | code verification |
| T5 by hand on Windows: the check of the table, smallest of three, the program before and after | contact 3 times, tie 15 times as quick | the table | 4; 40 | 1.3; 2.6 | cost |
| T6 by hand: the answer of the check, the report and the fields of runs, before and after, on cases of the existing tests with contacts, friction, ties, preloads, heat and states | the same bytes | D4 | equal | exact | unchanged default output |
| T7 every existing test, unedited | 0 failed | rule 3 | 0 | exact | unchanged default output |

**Planted fault,** a patch: a face is left out when its box is farther than half of the nearest distance so far. T3 must fail.

**Decision rule.** Done when T1 to T7 hold on every system the pull request runs on and the fault is caught; partial otherwise.

## Not covered

- The time of a mortar tie, whose dense matrix grows with the square of its nodes.
- What the estimate counts: ADR 1764.

## Amendment 1 (2026-12-31, before the first run of a test)

The tie search is not public, so T3 is a test inside the crate, `crates/rcfd-fem/src/tie/search_tests.rs`, and T4 is `crates/rcfd-fem/tests/contact_search_f1732.rs`. T3 compares the face, the face coordinates, the distance and whether the foot is inside; coefficients are a function of these. T4 has one more part: the places that the estimate counts for a closed contact are those of the tangent with every point closed, each once. No limit changes.

## Amendment 2 (2026-12-31, after the first timing by hand, before the change)

The first timing of the program with D1 to D4 missed T5 for the tie: 85 s against 163 s before, 1.9 times as quick and not 15 times; the contact took 21 s against 64 s. The faces a node looks at were not all of the cost of the wide tolerance. The search enters each face in every cell that its padding touches, and here the padding is 21 cells of the search grid, whose cell is the mean size of a face: about 90,000 cells of a tree for each of the 7,200 faces.

- **D5.** The faces are entered in blocks of as many cells as the padding is wide, and each face keeps its first and last cell. A look takes the block and leaves out the faces whose cells do not hold the point, so the candidates and their order are those of before.

T3 gets a third grid, cells of a face with a padding of three, and compares the candidates of a point and of a box with a look at every face. No limit changes.

## Results by hand (2026-12-31, Windows, with amendment 2)

**T5,** smallest of three on a busy machine, seconds, the two programs in turn:

| | no joint | contact | tie | tie of 7 cells tolerance |
| --- | --- | --- | --- | --- |
| before | 2.55 | 59.5 | 7.1 | 144.5 |
| after | 2.55 | 21.8 | 6.9 | 7.3 |
| times as quick | 1.0 | **2.7** | 1.0 | 19.7 |

The tie holds its limit of 15. **The contact misses its limit of 3.** Before the change, 8.7 s of its time was the ordering of the unknowns for the factor, which D5 leaves alone. How the rest of the 21.8 s is divided now was not measured.

**T6** holds: 256 files of 36 cases (answer of the check, error stream, report and fields) are the same bytes. In the large cases of T5 the answers differ only in what comes from the speed and the free memory of the machine at that moment.

## Amendment 3 (2026-12-31, after hosted run 53036297941, before the next one)

**The run on Linux** (6d22a9b8c, 59 names): 232 of 240 tests pass, T1, T2, T3 and two of the three tests of T4 among them. Red are six tests of recorded bits on the skip list of Linux, `a_the_peak_of_a_joint_against_the_estimate` of F-1680, whose repair this branch does not have, and `t4_the_tangent_is_the_derivative` with "tet10 points: 7.242e1" against 1e-6.

**The test was wrong.** In its state three closed points lie where two curved faces are equally near. On one side of the difference quotient they take one face, on the other side the other, and the force has a step. By hand on Windows the error was 7.25, 72, 724 and 7241 for steps of 1e-6 to 1e-9: one over the step. The search from before F-1732 (eee699432) gives the same bits of the force and the tangent, the same faces and the same errors in all 12 cases of four cell types with points, mortar and small sliding.

**What changes:** the state gets a small displacement without a pattern, and the test now checks that no point opens, closes or changes its face within the step. By hand all 12 cases are then below 1e-10. The limit stays 1e-6.

**Planted fault** (53036323257): caught. T3 fails with a farther face than the look at every face finds.

## Results (2026-12-31, hosted runs 53036297941, 53036323257, 53047991617 and 53048335616)

- **T1, T2 and T3** hold on Linux (53036297941, 6d22a9b8c): T1 18.3 s against 30 s, T2 5.5 s against 15 s. **T4** holds there with the state of amendment 3 (53048335616, 44771ba52, which changes only the test and this record).
- **T5** holds for the tie and **misses for the contact:** 2.7 times as quick against 3.
- **T6** holds by hand.
- **T7:** the ten tests of recorded bits for contacts, ties, joints and follower loads pass on Windows (53047991617, 6d22a9b8c), and on Linux every existing test run by name but those of the skip list and the known one of F-1680. The other names run with the pull request.
- **The planted fault** was caught (53036323257).

**Where nothing is gained.** The search costs much only where many points lie in contact, or where a tie has a tolerance of many faces. The same two blocks with thick bodies, 79,402 nodes of which 1,369 lie on the first surface, take 14.9 s before and 12.9 s after, smallest of three by hand on Windows: most of it is the ordering of the unknowns.

No limit was changed. **Decision:** partial, by the contact in T5. What is left there is the ordering, which D5 keeps, and a part that was not measured again.
