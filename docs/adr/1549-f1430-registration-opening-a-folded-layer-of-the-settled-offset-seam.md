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
