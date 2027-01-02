# ADR 1883: F-1827 registration: a cycle tells how the two sides of a contact move against each other

Status: **REGISTERED 2027-01-02, written before any code of F-1827 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1827-how-the-sides-of-a-contact-move.md` ([the brief](briefs/f1827-how-the-sides-of-a-contact-move.md)). Rules: [agent-rules.md](../process/agent-rules.md) (`docs/process/agent-rules.md`), version 10. Base: branch `f1826-the-swing-judges`, which is not in `main` and was not compiled when this was written.

Size (agent): done; 0; 0; 0; 150000

Read: [ADR 1882](1882-f1826-registration-the-swing-can-judge-that-a-cycle-repeats.md), [ADR 1873](1873-f1817-registration-a-cycle-goes-on-from-its-last-pass.md), ADR 1868; `contact.rs`, `contact/keep/cycle.rs`, `solid_case/last_pass.rs`, `states_contact.rs`.

## The problem

With friction a ring can walk round its seat or along it by a little in every pass. The program tells how much the stress still changes, and for each state the slip on the way to it, but not whether one body moves on against the other. A user has to work that out from the displacements of two results.

## Design

- **D1, the movement of a point.** For each contactor point (a node, or a point inside a face) the place opposite is taken once, in the undeformed model, with the faces that the contact finds there. So the same two pieces of material are followed through all states and passes. The movement is the displacement of the point less that of the place opposite, less what the turn of the second side as a whole adds over the gap between the two. Without that last part two bodies that turn together would seem to move. Against a rigid target it is the displacement of the point. Points without a place opposite are left out and counted.
- **D2, the best rigid motion** is the shift `s` and the turn `t` (a vector, rad) for which the sum of `w |d - s - t x (x - c)|^2` is smallest. `w` is the area of the point, so a fine patch counts no more than a coarse one. `c` is the centre of these points by area, in the undeformed model. It is told, and the shift is that of `c`. The solid cases are linear, so the turn is a small one.
- **D3, what it leaves.** The elastic movement is no rigid motion. `rest` is the rms by area of what the motion leaves, and `moved` the rms of the movement that the motion makes at the points. The two can be held against each other: where `rest` is the larger one, the surfaces breathe more than they move.
- **D4, a turn that is not determined.** The movement is known in all three directions, so a flat face has a turn too, also about its normal. What gives none is a set of points on one line, or a strip so narrow that it is as good as a line. Let the matrix of the turn have the determinant `D` and the trace `T`. Below `D = 1e-6 (T/2)^3`, a strip about a thousand times longer than wide, the turn is `null`, with `turn_unknown` in words. The shift is told all the same, and `rest` then holds the turn too.
- **D5, since when.** Each is told since the unloaded start, and as the change since the pass before, in the same state. The change is the best motion of the difference of the movements.
- **D6, for which state.** For all of them, in `states.<name>`. `state` names the one whose change makes the largest `moved`; in the first pass the one with the largest `moved`.
- **D7, the slip** is the part of the movement along the surface, by the normal opposite in the undeformed model, at the points that are closed in the state: the largest since the start and the largest change, with a node and its position. It is how far the two pieces lie from each other, not the length of the way, which `largest_slip` of the state tells. For a point inside a face the node is the nearest of that face by its shape function.
- **D8, where.** `passes.contacts.<name>` of the report has all of it, and `changes` with one value a pass: the size of the change of the shift, of the turn and of the slip, each the largest over the states. The line of a pass from the second on tells the contact with the largest change. Both also hold for the last pass of a cycle that did not repeat, and for a single pass the report.
- **D9, it decides nothing.** No verdict looks at it, and no displacement, stress or `.vtu` changes.
- **D10, the file of a cycle** gets the movement at each point of each state, 24 bytes each, and the rows of `changes`. They go into the form 3 that F-1826 brings, since no program has written that form yet. From a file of form 2 a run goes on, and has the first change one pass later than one without a break.

Not chosen: a best motion of each surface by itself and the difference of the two, since the opposite surface can be much larger than the contact. A seventh unknown for a uniform swelling, since the rms says it. The faces opposite in the last state, since the material followed would then change from pass to pass.

**What to know when reading it.** A swelling gives no shift on a surface that closes round its axis. On a part of it, as in a quarter model with symmetry planes, the centre lies off the axis, and the same swelling shows as a shift along the middle of the arc. The symmetry prevents any real one. The guide says so, and check C has it.

## Checks

Unit tests beside the code in `crates/rcfd-fem/src/contact/against.rs` and a new file `crates/rcfd-api/tests/solid_case_sides_f1827.rs`.

The carrier of F and G: a long bar, held at one end and resting on rollers, carries a short block, and a rigid wall presses on the block from above. Friction acts on both sides of the block. Four states follow one another: pressed down, pressed down with the bar pulled, pressed up with the bar pulled, pressed up. The bar takes the block along and goes back without it. With `F` the pull, `k` the stiffness of the bar up to the middle of the block, and `Ta`, `Tb` the least friction that the wall and the bar can bear, each pass moves the block by `(F - Ta - Tb) / k`.

**Known before:** nothing of this was run. The formula is worked out by hand for rigid blocks.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| A a ring in a hole, 3-D cells, its nodes moved by a known shift and a known small turn about a skew axis, the hole by another rigid motion: the shift, the turn and `rest` | 1e-10 of the largest displacement; the turn times the radius alike | D1, D2 | 1e-15 | 1e5, for the sum over the points | code verification |
| B both bodies turned and shifted together, with a gap between them | shift, turn times radius and `rest` at most 1e-10 of the displacement | D1 | 1e-15 | 1e5 | code verification |
| C the ring swells by the same amount at each node: shift, turn and `rest`; the same for a quarter of it, by the sums that the test works out from the nodes | shift and turn times radius at most 1e-10 of the swelling; `rest` within 1e-10 of the swelling on the nodes; the quarter has a shift of 0.9 of it, to 2 % | D2, D3; `2 sqrt(2) / pi` = 0.900 | 1e-15; 0.9 | 1e5; the facets | code verification |
| D a flat face whose two halves have cells of different size, moved by `x^2` along x: shift and turn against the integrals over the face | 1e-10 relative where the points integrate exactly | D2 | 1e-14 | 1e4 | code verification |
| E a contactor on one line, and a strip of 1 by 2000: no turn, the reason in words, the shift is the mean; a strip of 1 by 100 has a turn | met | D4 | met | exact | code verification |
| F the carrier, passes 3 to 6: the change of the shift of block against wall, state by state, against the mean of the displacements over the block's face that the test takes from two runs, one pass apart | 1e-9 of the change | D1, D5 | 1e-12 | 1000, for small differences of displacements | code verification |
| F2 the same change against `(F - Ta - Tb) / k`, with the normal forces that the report gives | 5 % | above | 1 % | 5, for the length over which the block gives its force to the bar | solution verification |
| F3 the line of pass 3 names one contact, the one with the largest change | met | D8 | met | exact | code verification |
| G on from the file of pass 3, against the run that went through | `passes` equal, the `.vtu` and the states the same bits | D10 | equal | exact | code verification |
| H on from the same file in form 2 | goes on, the same bits of states and `.vtu`; no change in the first pass after it, equal ones from the second | D10 | met | exact | code verification |
| I a cycle that stops at `max_passes = 1` and one at 3 | `passes.contacts` is there; without and with a change | D8 | met | exact | code verification |
| J every existing test, unedited but for the one line below | 0 failed | D9, rule 3 | 0 | exact | unchanged default output |
| K the bar of ADR 1868 and a small press fit, by hand: the `.vtu` of the program before F-1827 and of this one | the same bytes | D9 | equal | exact | unchanged default output |

**An edit of a test of F-1826,** which is not in `main`: check H there takes the rows of the swing off the end of the file by their length. With more behind them it has to take off both. It will ask the state itself for its bytes without them.

**Planted faults,** a patch each: (1) every point counts alike, whatever its area: D must fail. (2) The movement is that of the second side against the first: A must fail. (3) The turn of the second side is not taken off: B must fail.

**Decision rule.** Done when A to J hold on every system the pull request runs on, K by hand on one, and the three faults are caught; partial otherwise. A missed limit is recorded and stays.

## Not covered

- **Open, by order of the lead:** whether such a number should decide when a cycle repeats. A body that walks by the same step in every pass can have a stress that repeats, and the cycle then counts as repeated while the body walks on. The report shows it; the verdict does not.
- Large turns. Ties. The way between two states. A static case, which has one state and `largest_slip`.

For the lead: roadmap entries

> F-1827: each pass of a cycle of states tells for every contact by which shift and turn its first side moved against the second, since the start and since the pass before, what elastic movement is left, and the largest slip with its node.

## Amendment 1, 2027-01-02: with the code written and nothing compiled

- **Check D** moves the face by `x^2` along its normal, not along x: only then does the movement have a turn. The integrals over x from 0 to 2 give the shift 4/3 and the turn -2 about y.
- **The names in the report** under `passes.contacts.<name>`: `centre`, `area`, `points`, `left_out`, `state`, `states` and at the end of the cycle `changes` with `shift`, `turn` and `slip`. A state has `shift`, `turn`, `moved`, `rest`, `slip` (`length`, `node`, `position`) and `change` with the same, which is `null` in the first pass. `turn_unknown` stands at the contact.
- **F3** reads the line of the pass that the program gives to whoever watches the run.
- **The test of F-1826** was changed as announced: it asks the state for its bytes with both lists empty.
- **Check K** runs on the hosted runners, with the program built from 2edfeb512, the last commit before F-1827, and the one of this branch: the bar and a press fit of ten-node tetrahedra, four passes each. So do R and S of ADR 1882.

## Amendment 2, 2027-01-02: after hosted run 53240785529 on Linux

That run was stopped before its Windows half began, since the faults below would have been the same there. A to H passed on Linux, and the three planted faults were caught.

- **Check I** asked for a cycle with `max_passes = 1`, which no case may have: the least is 2. The cycle with a single pass is now one that is stopped in its first pass. What is checked stays.
- **Check K** did not run, since the commit to compare with, 2edfeb512, does not compile. It is now f2ad8ee96, the branch of F-1826 that this one stands on.
- **Check J: one test of F-1817 failed,** `b1_the_bar`, in the part that holds the size of the saved file to 1.2 times `16 values + 48 places * states` (B9 of ADR 1873). D10 adds 24 bytes for each contact point and state, and the bar has many points for its size: 21374 bytes against the 19353 allowed. In the same test the bits, the report, the `.vtu` and the state had passed. The guide tells these 24 bytes already. The test would have to count them as the guide does, with the same 20 % on top. F-1817 is not in `main`, but its test is another item's, so **the change is a proposal until it is approved.** The next hosted run has it on its own branch only.

**Agreed by the lead, 2027-01-02:** the change of the size rule is in this branch. F-1817 and F-1827 go to `main` in one request, with F-1816 and F-1826, so no test that is in `main` is changed by it.

**This replaces the rule of row B9 in the table of ADR 1873** for the size of the saved file. The file has more in it since D10, and the rule there knows nothing of that. The 20 % on top stay as registered, and ADR 1873 itself is not changed.

## Amendment 3, 2027-01-02: the file also has the numbers of the tightening; registered before its code and before any run of its check

**Why here.** A run that goes on from its file tightens the sections of `[preloads]` again before its next pass. F-1849 is to leave that out. For this the file has to have what the later passes take from the tightening. Form 3 is in no `main` and was written by no released program, so the pieces go into it now and the form changes once.

- **D11, the pieces.** For each tightened section the length to lock and the force found, 16 bytes. For each load step of the tightening how many solves were begun again, and what its last one says of points between two faces, which only the report reads. Nothing for a node or a contact point: the next pass starts from the end of the last state, which is in the file already.
- **D12, until F-1849** a run that goes on tightens again as before and uses its own numbers. It holds them against those of the file and refuses the file when a length or a force differs by more than 1e-6 of the largest one. A file of form 2 has no such numbers and goes on as before.
- **Why a tolerance and not the bits.** The guide promises the same bits only for one machine and one number of threads. A file from another system or with other threads must go on, and there the sums of the solver are made in another order, which changes the last digits. 1e-6 is a choice: far above such rounding, and far below any change of a preload that matters. On one machine the numbers are the same to the bit, and check L asks for that.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| L the bolted blocks of ADR 1873, 3 passes: the lengths and forces in the file against those that the report of the run has | the same bits | D11 | equal | exact | code verification |
| M on from that file with one length, or one force, changed by 1e-5 of itself: refused, and the message names the tightening. Changed by 1e-8: goes on, with the bits of the run without a stop | met | D12 | met | 10 and 100 to the limit of 1e-6 | code verification |

**A planted fault more:** (4) the numbers are not compared: M must fail. The decision rule above holds with L and M in it.

## Amendment 4, 2027-01-02: check M after a small change, and a row that stays strict; before any run of L and M

**This loosens a part of check M that is registered above, before its first result.** M asks for the bits of the run without a stop after a number in the file was changed by 1e-8. That holds only as long as a run that goes on tightens again and uses its own numbers. With F-1849 (ADR 1905) it uses the length in the file, and another length gives other last digits. The test is in no `main`, and the lead agreed to the change.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| M, the part with 1e-8: the run goes on, and the largest difference of a displacement and of a stress from the run without a stop, each over the largest of them | 1e-6 | the tolerance of D12 | 0 now, about 1e-8 with F-1849 | 100 | code verification |
| N on from the **unchanged** file: the displacements and stresses against those of the run without a stop | the same bits | B1 of ADR 1873 | equal | exact | code verification |

- **The refusal at 1e-5 stays** as in amendment 3.
- **N is never loosened:** it holds now and after F-1849.
- The decision rule holds with N in it. The test is named `l_m_n_the_numbers_of_the_tightening`.

## Amendment 5, 2027-01-02: check I, the stop after one pass

The cycle that is stopped in its first pass (amendment 2) ended without a result on Linux in run 53266831914, in which another item had joined this branch: "i_1: stopped without a result". The fault is in the test. It made its token without `stops_twice`, and such a token ends the run at once and not after the pass in hand. The program makes it with `stops_twice` (ADR 1868 D5), and now the test does too. What is checked stays.

## Results, 2027-01-02: the hosted run on both systems

Hosted run 53291599258, commit bb1792441, Windows and Linux: every step passed on both, with clippy clean on both. The numbers are the same on both systems to the digits given.

| Check | Result | Limit |
| --- | --- | --- |
| A, B, C, D, E, F3, G, H, I | passed | |
| F the change of the shift against the displacements, passes 3 to 6, four states | at most 7.0e-16 | 1e-9 |
| F2 the same against the formula | 4.43 % in every pass and state | 5 % |
| J the near tests in that run | 282 passed, 0 failed on each system | 0 failed |
| K the `.vtu` of the program of f2ad8ee96 and of this one, the bar and the press fit | 15188 and 236994 bytes, the same | the same |
| L the numbers of the tightening in the file | the same bits as in the report | the same bits |
| M changed by 1e-5, a length and a force | refused, the tightening named | refused |
| M changed by 1e-8, a length and a force | goes on, 0 apart | 1e-6 |
| N on from the unchanged file | the same bits | the same bits |
| the four planted faults | caught on both systems | |

- **F2 is near its limit:** the estimate was 1 %. The formula is for rigid blocks and for a force that the bar takes at the middle of the block. Nothing was changed for it.
- **J in full:** the tests of the linear algebra, the tool server and the workspace ran in 53261031493. One failed on Windows and five on Linux: `s2_e1_built_file_equals_the_generator_mesh` on both, which is of F-1663 and of which this branch had an older state, and four that compare with numbers recorded on Windows (`docs/investigations/f1311-linux-gate/skip-list.tsv`). **All other tests of the repository run with the pull request,** and a failure there that comes from this item takes the decision back.
- **The size of the file,** by hand: the bolted blocks of check B3 of ADR 1873, 890 nodes, 63 points of contact, two states, after four passes: 136 kB, and 361 kB with condensed bodies. Before D10 it was 133 and 358.

**Decision: done,** with the word on J above.

Size, actual: done; 0; 0; 0; about 1200.
