# ADR 1549: F-1430 registration: opening a folded layer of the settled offset seam from one with fewer rows

Status: **REGISTERED 2026-12-25, written before any code of F-1430 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief `docs/adr/briefs/f1430-offset-seam-fold.md` ([the brief](briefs/f1430-offset-seam-fold.md)), by [the rules](../process/agent-rules.md) (`docs/process/agent-rules.md`), version 8. Branch `f1430-offset-seam-fold` from `origin/main` 124aa46e5.

Size (agent): done; 0; 1; 0; 110332

## What is known

The settled construction ([ADR 1466](1466-f1375-registration-an-offset-seam-mesh-and-the-last-digit.md)) places the nodes of each master layer in two phases. The first opens a layer that starts folded: up to 60 rounds of at most 150 steps of a quasi-Newton method on a shape energy whose determinant is smoothed by `eps`, `eps` times 0.6 a round. The second is Newton's method on the energy itself, which ends at a minimum to rounding. Refused is a layer that the first phase leaves folded.

Default fan, `offset_seam_settled`, counts `n_up, n_chord, n_down, n_side, n_nose, n_core, n_span, n_gap, n_bl`:

| Mesh | Counts, first cell, growth | Today | Source |
|---|---|---|---|
| A40 | 20, 42, 28, **40**, 6, 3, 42, 17, 6; 3.54e-5; 1.1376 | built, 54.88 degrees, skewness 2.081 | ADR 1535, run 51701265647 |
| A56, A57, A58, A59 | the same with `n_side` 56 to 59 | refused at r = 0.02417, 0.02417, 0.02417, 0.03062 m | ADR 1535 |
| B7, B5 | A57 with `n_nose` 7 and 5 | refused at 0.03062, 0.02417 | ADR 1535 |
| F2 | the same with `n_side` 79 | refused at 0.05800, after 6 s | ADR 1546, run 51763509203 |
| X | 20, 42, 28, 56, 6, 2, 30, 12, 4; 5e-5; 1.2 | refused at 0.02417, after 136 s | ADR 1546 |

ADR 1535 and 1546 are on the branches of F-1412 and F-1429 and not yet on main.

**By reasoning, before any run: a valid layer exists for A56 to A59 and F2.** What is held in a layer is the blade outline, the outer edge of the wall stack, the inlet plane and the outlet plane. None of these depends on `n_side`: A40 and F2 hold the same outline and the same stack. A40 has an open layer at every master radius. Cut each of its free rows into thinner ones, in the C block and along the matching side of the outlet block: a quadrilateral whose four corners all open is convex, and cutting a convex quadrilateral by straight lines between points at equal shares of two opposite sides gives convex ones again. So the layer with more rows is open too, with the held nodes where they were. The fold would then be a failure of the first phase and not of the counts. The measurement comes first all the same.

## Step 1: the cause, measured on the refused layers

A unit test in `fan_offset.rs`, ignored, prints for the first refused master layer of A56, A59, F2 and X, and for the same radius of A40 as the control:

1. **Held cells**: smallest corner of the cells of the wall stack on the blade, and of every free cell whose nodes are all held. Folded means a corner of zero or less.
2. **The minimiser**: for every round `eps`, steps taken, why it stopped (150 steps, a step below the tolerance, no lower energy along the line), the number of folded corners and the smallest corner.
3. **Existence**: the open layer with fewer rows at the same radius, its rows cut as above, and the number of folded corners of the result.

| Cause | Named if |
|---|---|
| **the held cells** | (1) finds a folded one |
| **the minimiser** | (1) finds none and (3) gives a layer without a folded corner |
| **not decided** | neither |

If the held cells are the cause, step 2 is not made; the second way of the acceptance is taken, a message with counts that would be built, in an amendment.

## Step 2: the repair, only if the minimiser is the cause

**D1. When the first phase of `offset_seam_settled` leaves a layer folded, it starts again from a layer with fewer free rows.** The same outline, columns, offset and wall stack, with `nf' < nf` free rows: 3/4, 1/2, 3/8 and 1/4 of `nf`, rounded up, at least 2, tried in this order. The first that opens by the present first phase is cut: free row `k` of `nf'` into `floor` or `ceil` of `nf / nf'` rows, by equal shares, so that no new row crosses an old line. The result is open by the reasoning above; it goes through the quasi-Newton method with today's last setting (`eps` 1e-30, at most 3000 steps) and then Newton's method, as every settled layer ends. If none of the four opens, the message is today's.

**D2. No new value and no new key.** Only layers that are refused today take this way, so every mesh that is built today keeps its bits by construction. `offset_seam_settled` is itself an opt-in; the default stays `pursuit`. `offset_seam` and `offset_seam_refinable` are not touched, also not their refusals: they repeat recorded results.

**D3. The minimum is that of the full layer**, not a trace of the start: row Q1 checks it on a layer that opens both ways.

## Step 3: checks

`crates/rcfd-mesh/tests/offset_seam_fold_f1430.rs`, and unit tests in `fan_offset.rs`.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| C1 | the cause, by the table of step 1 | named | acceptance | the minimiser | none | code verification |
| B1 | A56, A57, A58, A59 are built; largest angle; skewness | built; `<= 70` degrees; `<= 4` | acceptance; SV101, SV102 | 55; 2.5 | 15 degrees; 1.5 | code verification |
| B2 | the same for F2 and X | the same | the lead; ADR 1546, M1 | 55; 3 | the same | code verification |
| B3 | B7 and B5: built or not, the same numbers | stated | ADR 1535 | built | none | code verification |
| B4 | cells of the built meshes against `offset_seam_cells_of` | equal | the estimate serves the cell cap | equal | exact | code verification |
| Q1 | one master layer of S1 of ADR 1466 (tip and hub, default fan) and of A40 (hub): Newton's end from today's first phase against Newton's end from the cut layer, largest distance over the pitch | `<= 1e-9` | ADR 1466, X1: the same minimum whichever way it came | 1e-13 | 1e4 | code verification |
| Q2 | the cut of an open layer has no folded corner, for `nf / nf'` whole and not whole | exact | the reasoning above | met | exact | code verification |
| H1 | points of the meshes that are built today, `origin/main` against the branch, hosted Linux: S1, M, R1 of both library fans, A40, and R, Y56, F0 and Z of ADR 1535 and 1546 | equal bit for bit | acceptance | equal | exact | unchanged default output |
| H2 | `offset_seam_refinable` still refuses A56 with today's text | as said | D2 | met | exact | unchanged default output |
| H3 | a layer that no way opens is refused with today's text: `offset_seam_settled` with a wall stack so high that it folds at the trailing edge (ADR 1422) | as said | negative control of B1 | met | exact | code verification |
| L1 | X built on Windows and on Linux: cells; largest distance of a point over the size | equal; `<= 1e-9` | ADR 1466, L1 | 1e-14 | 1e5 | code verification |
| T1 | time to build each mesh of B1 and B2 on a hosted runner | stated | what a user waits | 1 to 10 min | none | code verification |

In the suite: Q1 on S1, Q2, H2 or a smaller refused mesh with the same behaviour if step 1 finds one, and H3. The others are ignored tests, run hosted.

**Mutations** (hosted): MU1 the cut starts again without its fewer rows, that is, the second try is left out, the suite test that builds a refused mesh must fail (committed); MU2 the cut puts a new row across an old line (rows by equal shares over all rows), Q2 must fail; MU3 the end is today's quasi-Newton method without Newton's, Q1 must fail.

**Hours**: step 1 0.5, B1 to B4 2, H1 0.7, L1 0.5, suite and mutations 0.5: 4.2 of the 6 job hours. No flow run.

## What I expect

The minimiser is the cause: 90 %. D1 builds A56 to A59: 80 %, F2: 75 %, X: 80 %. The most likely miss is a layer between two master layers that folds by the interpolation in the radius, or an angle above 70 degrees at the corner of the seam on F2.

## Decision rule

**Done** if C1 is named, B1, B2, B4, Q1, Q2, H1 to H3 and L1 are met and the mutations are caught. If A56 to A59 are built but F2 or X is not: **partial**, with the numbers and the finest family that can be built, for F-1429. No limit is moved. One amendment is allowed between step 1 and step 2, by what step 1 shows and before any mesh of B1 is tried.

## Not covered

Flow on these meshes; other blades than the two of the library; the refusals of the other constructions; the time of the first phase that fails before the second try.

## Open questions

None.

## Amendment 1 (2026-12-25, after step 1 and before any mesh of B1 was tried): the cause is the minimiser

Hosted run 51765364143, the unit test `c1_why_a_layer_stays_folded`; job time 8 minutes. Corners are in units of the square of the pitch.

| Mesh | First refused layer | Held cells folded, smallest corner | Folded corners at the start, at the end | Rounds that used all 150 steps | From about round 30 on | Open layers with fewer free rows, cut |
|---|---|---|---|---|---|---|
| F2 | the first, 0.05800 m, 73 free rows | **0**, 1.4e-5 | 666, 1358 | at least the first 21 | a step below the tolerance or no lower energy: 0 to 3 steps a round | from 55, 37, 28, 19 rows: **0 folded**, smallest 4e-7 to 1.3e-6 |
| A56 | the ninth, 0.02417 m, 50 | **0**, 4.7e-5 | 173, 1360 | the same | the same | from 38, 25, 19, 13: **0 folded** |
| A59 | the eighth, 0.03062 m, 53 | **0**, 3.4e-5 | 171, 1570 | fewer than 21 | the same | from 40, 27, 20, 14: **0 folded** |
| X | the ninth, 0.02417 m, 52 | **0**, 4.4e-5 | 172, 390 | at least the first 21 | the same | from 39, 26, 20, 13: **0 folded** |
| A40 | none, all ten open | | | | | |

**By the table of step 1 the cause is the minimiser, and C1 is met.** It takes its 150 steps while the smoothing shrinks, leaves more corners folded than it began with, and then stands still: with a small `eps` a folded corner has so high an energy that the last digit decides, and no step lowers it. All folded corners at the end lie in the C block on column lines 49 to 62. The held cells are sound, and a valid layer was found for every refused one, in all four ways, with the held nodes at the same place to the last bit.

**One correction to the reasoning.** The lengths of the wake cells hang on the number of free rows, and through the normal at the trailing edge so does one held node. The layer with fewer rows therefore takes the wake lengths of the full one. Otherwise the held nodes of the two would differ.

**Step 2 is made as registered**, D1 to D3 unchanged. The hosted runs also look for a smaller mesh that is refused today, for the suite and MU1, and for the first cell at which H3 folds; both are choices of a test case, not of a limit.

## Amendment 2 (2026-12-25, after steps 1 to 3 and before the result of the suite run was read): the cases of the suite

The hosted run 51774707551 of the suite and the mutations had been started when this was written; its result was not known.

- **MU1 and its test work on one layer, not on a whole mesh.** Registered was "the suite test that builds a refused mesh". The refused meshes take two minutes and more each, too long for the suite. The search found hub layers of a few hundred nodes that the first phase leaves folded: counts 10, 21, 14, `n_side` 70 and 80, 3, 1, `n_bl` 3, first cell 7.07e-5 m, growth 1.2942, started without a neighbour. The test `b1_a_layer_with_many_rows_opens_from_one_with_fewer` opens these two by the whole of `master`. That the full meshes are built stays with the ignored test and its hosted run.
- **H3** takes S1 of ADR 1466 with a first cell of 2e-3 m, a wall stack of about 7 mm. In run 51769686168 it was refused with the same text by `origin/main` and by the branch, at 2e-3, 2.5e-3 and 3e-3. At 4e-3 the refusal stays, but names another radius (0.05533 for 0.05800 m), because the second try opens the first layer.
- **H2 is not in the suite**: no smaller refused mesh was looked for as a whole, and A56 takes 68 s. It stays an ignored test, run hosted.

## Addendum 1 (2026-12-25): the refused meshes are built

Hosted runs: step 1 51765364143; the meshes, digests and H2 51766674157; Q1 on A40 and L1 51769686168; suite and mutations 51774707551. Run 51766674157 ended red: its unit-test step did not compile, because a print line of a test was pushed unchecked. Its mesh steps had passed and stand; the unit tests were repeated in the next run. The code outside the tests is the same from run 51766674157 to the end of the branch but for comments.

| Mesh | Cells | Largest angle [degrees] | Skewness | Built in [s] |
|---|---|---|---|---|
| X | 366060 | 57.87 | 1.387 | 145 |
| A56 | 514936 | 57.16 | 2.081 | 128 |
| A57 | 523196 | 57.26 | 2.081 | 165 |
| A58 | 531456 | 57.36 | 2.081 | 185 |
| A59 | 539716 | 57.46 | 2.081 | 167 |
| F2 | 704916 | 59.21 | 2.841 | 219 |
| B7 | 525556 | 57.62 | 2.081 | 132 |
| B5 | 522842 | 57.29 | 2.081 | 160 |

| Id | Result | Limit | Verdict |
|---|---|---|---|
| C1 | the minimiser, amendment 1 | named | met |
| B1 | A56 to A59 built; at most 57.46 degrees; 2.081 | 70; 4 | met |
| B2 | F2 and X built; at most 59.21 degrees; 2.841 | 70; 4 | met |
| B3 | B7 and B5 built | stated | stated |
| B4 | cells equal to the estimate in all eight | equal | met |
| Q1 | S1: 2.7e-16, 3.6e-16; A40: 2.7e-16, 7.4e-16 of the pitch | 1e-9 | met |
| Q2 | no folded corner | exact | met |
| H1 | digests of 11 meshes equal between `origin/main` (822c7a85e) and the branch | bit for bit | met |
| H2 | `offset_seam_refinable` refuses A56 with today's text | as said | met |
| H3 | refused at 0.02417 m with today's text, on `origin/main` too | as said | met |
| L1 | cells equal; X 7.6e-16 of the size between Linux and Windows | 1e-9 | met |
| T1 | 128 to 219 s | stated | stated |

MU1, MU2 and MU3 are each caught by the test named for them; MU3 also by the last-digit test of ADR 1466. About 1.3 of the 6 job hours were used.

**What changes for a refused case**: a layer that cannot be opened may be reported at another radius than before (amendment 2). The text is the same.

**Not proven**: that every fine mesh is now built. Eight were tried, all on the default fan, and all eight are built. The rom fan was not tried with such counts. No flow was run on them.

**Expectations**: the cause and all three builds as expected. The angles are 2 to 4 degrees above the estimate of 55.

Size (agent), actual: done; 0; 1; 0; about 130000. The last value is an estimate.

**Decision by the rule: done.**

### For the lead: roadmap entries

`docs/roadmap/proposals/1549-F-1430.json`, no follow-up.

> ADR 1549, 2026-12-25, done: the fold came from the minimiser, not from the counts: the held cells at the blade are sound and a valid layer exists for every refused one. offset_seam_settled now starts such a layer again from one with fewer rows, whose rows are cut. The default 120 mm fan is built with n_side 56 to 59 at 514936 to 539716 cells, at most 57.5 degrees and skewness 2.08, and with every count refined at 704916 cells, 59.2 degrees and 2.84, in 128 to 219 s. No new key; eleven meshes that were built before keep their bits. The other two offset seams still refuse such counts. No flow was run.

### Open questions for the maintainer

None.
