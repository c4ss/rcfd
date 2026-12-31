# ADR 1755: F-1673 registration: friction iterations that hardly grow with the mesh

- Status: registered 2026-12-31, before the code and before any hosted run. The trial below was made first; its numbers are given, so that a reader can tell which limits were set with knowledge.
- Item: F-1673. Builds on ADR 1698 (friction), ADR 1720 (faces held after a circle), ADR 1743 (saved states).
- Source: message of the lead of 2026-12-31. No vendor code or document was used.

## The problem

A load step with friction takes more Newton iterations on a finer mesh. A block of 0.02 x 0.02 x 0.01 m is pressed on a wider plate by 400 N and pushed by 40 N, friction 0.15, Hex8, five load steps a stage. Iterations of a step (one computer, the built program):

| Mesh (cells of the block) | mean of ten steps | most in a step | most in one Newton solve |
| --- | --- | --- | --- |
| coarse, 5 x 5 x 3 | 23.3 | 26 | 9 |
| middle, 10 x 10 x 5 | 26.4 | 31 | 14 |
| fine, 16 x 16 x 8 | 33.6 | 43 | 20 |

## Diagnosis

- **It is one Newton solve of each step.** The second solve, the first in which the points know a bound, takes 5 to 9, 5 to 14 and 5 to 20 iterations. The others take 2 to 8 on every mesh. The number of updates (augmentations) does not grow.
- **The tangent is exact.** The solve ends quadratically. With the bound held there is no coupling with the pressure to leave out.
- **It looks for the points that slide and their directions.** The residual falls slowly and then all at once. The exact tangent of a sliding point is `(b/|t*|)(I - s s^T)`: it takes the direction of the present trial force as the direction of the friction force, though the two agree only at the end. Far from the end that is a poor guess, and the finer the mesh, the more points there are to correct each other.
- "points changed" in the progress line counts other faces and opened or closed points, not a change between sticking and sliding. That stays.

## Method

The primal-dual form of the same Newton method, known from the literature on semismooth Newton methods for friction with a given bound (Hüeber, Stadler, Wohlmuth, SIAM J. Sci. Comput. 30, 2008). It keeps for each point a friction force `l` of its own beside the trial force.

- D1. For a sliding point the tangent becomes `(b/|t*|)(I - sym(l s^T)/b)`, with `s = t*/|t*|`. At the end `l = b s`, so it is the exact tangent there. The symmetric part keeps the matrix symmetric, and with `|l| <= b` it is positive semidefinite, so the search along the energy still finds a way down.
- D2. `l` follows each step taken: with `d` the change of the trial force, `l' = b s + (b/|t*|)(d - (l/b)(s . d))`, scaled back to the length `b` if it is longer. After a sticking iterate `l` is the trial force, scaled back likewise. At the start of a Newton solve it is the multiplier.
- D3. The force does not change, nor any tolerance, the updates, the search or what counts as done. Only the way to the same end changes.
- D4. `coupled_friction` keeps its tangent. Without friction nothing is computed, and the bits stay.
- D5. A saved state carries `l`, since a run that goes on within a Newton solve needs it. The number of its form goes to 3 (2 is taken by another item). Older files are refused by the message that exists.

## Trial before this text

The built program with D1 and D2, the three meshes: mean 23.8, 25.2 and 27.1; most in a step 27, 30 and 34; most in a solve 7, 9 and 10. The displacements differ from those of the old tangent by 3e-15, 4e-7 and 3e-7 of the largest. On a middle mesh with the plate moved off the lines of the block they differ by 1.3e-6, from the second Newton solve on, though both solves end at a residual of 1e-14. That is the size and the kind of what amendment 6 of ADR 1698 found: a point near an edge keeps one or the other of two faces. Whether it is so here is check E.

A larger mesh still runs. Up to now its longest solve took 11 iterations, where the old tangent took up to 27.

## Checks

New test file `crates/rcfd-fem/tests/sa_contact_friction_iterations_f1673.rs`, by library calls. The model is the block above; the coarse, middle and fine mesh have 5 x 5 x 3, 10 x 10 x 5 and 16 x 16 x 8 cells in the block and 7 x 7 x 3, 14 x 14 x 5 and 22 x 22 x 7 in the plate.

| Check | Limit | Where the limit comes from |
| --- | --- | --- |
| A1 mean iterations of a step, fine over coarse | 1.25 | the wish "nearly independent"; the trial gave 1.14, the old tangent 1.44 |
| A2 most iterations in one Newton solve, each mesh | 12 | the trial gave 10, the old tangent 20 |
| A3 the same two on a case that no trial has seen: the push turned by 30 degrees and the plate moved by a third of its cell | 1.25; 12 | as A1, A2 |
| E displacements against `coupled_friction`, middle mesh, both over the same faces | 1e-8 of the largest | the tolerance table, one problem by two routes, as U1 of ADR 1698 |
| S a run that goes on from its state inside a Newton solve with sliding points ends with the bits of the whole run | equal bits | ADR 1743, K2 |
| F every friction check of ADR 1698 and every other contact test | as registered there, unedited | |

Planted faults, a patch each: (1) `l = b s` in the tangent, the old one: A2 must fail. (2) the state leaves `l` out when it is put back: S must fail.

Decision: all met: done. A miss of A3 alone: partial, with the miss as an ignored `*_known_miss`. Any other miss: not merged.

## Not covered

- The coupled tangent, which has no energy and is not the default.
- The number of updates, and the solves without friction.

## Addendum 1, 2026-12-31: the end of the trial (before any hosted run)

The larger mesh of the trial has ended: mean 28.0 iterations of a step, at most 35 in a step and 11 in one solve. The old tangent was stopped in the second step, where one solve had taken 27. No check uses this mesh.

## Addendum 2, 2026-12-31: the hosted runs

Runs 52910848030 (Windows) and 52910850571 (Linux), 43 test files with contact, friction or saved states. The counts and the displacements of the new checks are the same on both.

| Check | Value | Limit | |
| --- | --- | --- | --- |
| A1 mean iterations of a step, fine over coarse | 27.0 / 23.7 = 1.14 | 1.25 | met |
| A2 most in one Newton solve: coarse, middle, fine | 7, 11, 10 | 12 | met |
| A3 the unseen case: fine over coarse; most in one solve | 28.5 / 23.8 = 1.20; 7, 10, 11 | 1.25; 12 | met |
| E displacements against `coupled_friction` | 1.1e-10 | 1e-8 | met |
| S a run that goes on inside a Newton solve | equal bits | equal bits | met |
| F the friction checks and the other contact tests | Windows 0 failed; Linux 3 failed | unedited | met on Windows |

The three on Linux are `b_contact_default_bits_f601`, `b_contact_default_bits_f615` and `b1_contact_default_bits`. They compare with bits recorded on Windows and stand in the list of known Linux failures.

Planted faults, on both: `direction` fails A with 14 and 20 iterations in one solve and a ratio of 1.44; `state` fails S; `bound` of F-1615 fails K2. All three at the assertion they were made for.

The new test file takes 42 minutes on Windows and 56 on Linux, nearly all of it in A, A3 and E.

## Amendment 1, 2026-12-31: the long parts leave the usual tests (after the hosted runs)

42 and 56 minutes for one test file are too much for every pull request. No limit changes and no check is dropped, but three parts no longer run by themselves:

| Test | Holds | Seconds, Windows |
| --- | --- | --- |
| `a_the_iterations_hardly_grow_with_the_mesh` | A2 on the coarse and the middle mesh | about 210 |
| `a3_nor_on_a_case_that_no_trial_has_seen` | A3, most in one solve, on the same two | about 220 |
| `s_a_run_goes_on_within_a_newton_solve_with_its_bits` | S, as before | 85 |
| `a_long_on_the_finest_mesh`, ignored | A1, and A2 on the fine mesh | about 730 |
| `a3_long_on_the_finest_mesh`, ignored | A3 on the fine mesh, with the ratio | about 720 |
| `e_the_answers_are_those_of_the_coupled_tangent`, ignored | E, as before | 549 |

- **The times** of A and A3 are estimates from the iterations and the time of E; only the sums were measured. The three usual tests should so take about 9 minutes on Windows.
- **E goes too,** since it alone takes 9 minutes. U1 of ADR 1698 makes the same comparison with the same limit on three other models in every run.
- **The proof of the ignored ones** is addendum 2: the same meshes, options and limits, in one test each at that time. In the new form they have only been compiled.
- **What the usual tests no longer see:** the ratio of fine to coarse. The old tangent still fails there, with 14 iterations in one solve on the middle mesh against 12, so the planted fault `direction` keeps its test.
- **No run starts the ignored ones by itself.** The weekly run takes its tests from `scripts/gate_schedule_only.tsv`. That list takes a test only on the maintainer's word for it, and none that is marked as ignored.
