# ADR 1466: F-1375 registration: an offset-seam fan mesh that does not depend on the last digit of its inputs

Status: **REGISTERED 2026-12-24, written before any code of F-1375 in the tree and before any run of its checks.** An exploration was made first, with an instrumented copy of the mesh crate in the scratch folder; what it showed is in its own section and is no registered result. Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief `docs/adr/briefs/f1375-offset-seam-last-digit.md` ([the brief](briefs/f1375-offset-seam-last-digit.md)), by [the rules](../process/agent-rules.md) (`docs/process/agent-rules.md`), version 7. Branch `f1375-offset-seam-last-digit`, base 662365722. Scratch folder `E:/projects/cfd/w49i-work/f1375-scratch`.

Size (agent): done; 0; 0; 1; 200000

## The question

[ADR 1422](1422-f1347-registration-an-offset-seam-angle-that-does-not-grow.md) found one decision of `offset_seam` that hangs on the last digit (a layer that has only just opened is left behind) and cured it in `offset_seam_refinable`. [ADR 1431](1431-f1353-registration-a-restart-file-goes-from-one-system-to-the-other.md) then found that the meshes of **both** differ between Windows and Linux, by 5.9e-5 to 2.8e-2 of their size R (largest coordinate). So something else amplifies the last digit too, and ADR 1422 did not see it because it compared angles and not nodes.

## Exploration before this registration (disclosed, not a result)

On Windows, staggers of every station times `1 + k 2.3e-16`. The nodes of ten master layers minimise a shape energy. Each layer goes through passes of 150 steps of a quasi-Newton method (limited-memory BFGS) with an `eps` that shrinks until all corners are open, and then through at most 3000 steps of the same method without `eps`. `S1` (28617 cells with `offset_seam`), default fan, `k` = 0 against 1, first layer, largest distance of a node over the pitch:

| After | `offset_seam` | `offset_seam_refinable` |
|---|---|---|
| the change of the input | about 2e-16 | about 2e-16 |
| 150 steps | 2.2e-6 | 2.2e-3 |
| 300 steps | 2.1e-3 | 2.5e-3 |
| the end | 2.7e-6 | 1.6e-5 |

1. **The passes amplify, by 10 orders and more in 150 steps.** Each step takes its direction from the 20 before it; the method is not contracting on the way, so two runs that start a rounding apart soon walk different ways.
2. **The end does not forget it.** Both walks reach the same energy to 12 digits, so there is one minimum, not two. But the last phase stops before it: at 3000 steps in 9 of 10 layers of `offset_seam_refinable`, or at a step below 1e-9 of the pitch, where the gradient is still far from rounding. What is left of the difference stays in the mesh.
3. Each layer starts from its neighbour, so later layers start 1e-5 apart.

A copy in which only the last phase is exchanged for Newton's method (the exact second derivatives, a band matrix, stop when a step no longer gets smaller) reaches a step of about 2e-16 of the pitch in a few steps. The nodes at the end of the mesh for `k` = 1, 2 and 3 against `k` = 0:

| Fan, counts | Cells | Angle, today and copy | d / R, today | d / R, copy | Time, today and copy |
|---|---|---|---|---|---|
| default, S1 | 26645 | 56.9942, 56.9942 | 6e-5 to 3e-4 | 2.2e-15 | 4.4 s, 1.9 s |
| default, M | 94356 | 52.2932, 52.2936 | 2.9e-4 | 2.3e-15 | 11.4 s, 6.1 s |
| rom, S1 | 34040 | 56.6547 (copy) | | 6e-16 | |
| rom, R2 | 149039 | 54.5634, 54.6026 | 1.6e-3 | 1.4e-15 | 17.8 s, 11.8 s |
| rom, A of ADR 1427 | 41108 | 55.7259 (copy) | | 1.2e-15 | |

No blade but these two fans, no Linux build and no other input than the stagger was probed.

## Design

**D1. A new opt-in value, `mesh.fan.c_grid_construction = "offset_seam_settled"`.** It is `offset_seam_refinable` with one change: the last phase of a master layer is Newton's method in place of the 3000 quasi-Newton steps. The passes before it stay as they are; their differences no longer matter, because Newton's method ends at the minimum to rounding wherever it starts near it.

- The matrix is the exact Hessian of the energy in the free coordinates, stored as a band after a Cuthill-McKee numbering and factored by Cholesky. Where it is not positive definite its diagonal is lifted until it is.
- A step is halved until all corners stay open and the energy falls; once the step is below 1e-6 of the pitch, where the energy cannot see it, only the corners count.
- It ends when a step without lift is below 1e-8 of the pitch and not smaller than half the one before: rounding is reached.
- A layer that does not get there in 200 steps is refused in one message that names the radius. It is not passed on unsettled.

No new crate, no `unsafe`. `rcfd_mesh::fan_offset::build_settled_offset_seam_mesh` is the library function.

**D2. What stays.** `offset_seam` and `offset_seam_refinable` keep every bit; the default stays `pursuit`.

**D3. What still hangs on a last digit** and cannot be avoided: the choice of the offset (a whole number of nodes) beside a blade at which it switches, and whether one more pass is needed; the second leads to the same minimum.

## Set-ups

Counts `n_up, n_chord, n_down, n_side, n_nose, n_core, n_span, n_gap, n_bl`, first cell, growth: S1 10, 21, 14, 10, 3, 1, 21, 8, 3, 7.07e-5 m, 1.2; M 14, 40, 20, 14, 4, 2, 30, 12, 4, 5e-5, 1.2; R1 11, 30, 16, 11, 3, 2, 23, 9, 3, 6.67e-5, 1.2752; R2 15, 42, 22, 15, 4, 2, 32, 13, 4, 4.71e-5, 1.1876; R3 21, 60, 30, 21, 6, 3, 45, 18, 6, 3.33e-5, 1.1292.

**Known**: `ComputerFan::default()` and `rom_reference()` with S1, M and R1.

**Held out** (no probe has touched them, with no construction): NACA 4 sections, camber position 0.4, linear between two stations, with S1 and R1.

| | Blades | `r_hub`, `r_tip`, gap [m] | Chord [m] | Stagger [deg] | Camber | Thickness | Tip sweep, lean [m] | Extent, `z_le_root` [m] |
|---|---|---|---|---|---|---|---|---|
| V1 | 5 | 0.018, 0.046, 0.0008 | 0.020, 0.034 | 58, 71 | 0.04, 0.02 | 0.07, 0.04 | 0.002, 0.003 | 0.08, 0.025 |
| V2 | 9 | 0.030, 0.070, 0.001 | 0.018, 0.026 | 48, 63 | 0.05, 0.03 | 0.08, 0.05 | 0, 0 | 0.10, 0.03 |
| V3 | 6 | 0.025, 0.060, 0.001 | 0.022, 0.030 | 62, 74 | 0.03, 0.03 | 0.06, 0.04 | 0, 0.004 | 0.09, 0.03 |

If V1, V2 or V3 is refused by the new construction for a reason that `offset_seam_refinable` gives too, it is reported and does not count; two of them must be built.

## Checks

`crates/rcfd-mesh/tests/offset_seam_settled_f1375.rs`, a unit test in `fan_offset.rs` for D2 of the table, and a case-file test in `crates/rcfd-api/tests/offset_seam_settled_case_f1375.rs`. d is the largest distance of a mesh point from the same point of the other mesh. 25 changes means `k` = -12 to 12.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| D1 | the last phase switched alone: `offset_seam_refinable` against `offset_seam_settled`, S1, default fan, `k` = 1 against 0: d / R | `>= 1e-6` with the first; `<= 1e-12` with the second | acceptance; exploration | 6e-5; 2e-15 | 60; 500 | code verification |
| D2 | one layer, the first of S1: distance over the pitch after one pass of 150 steps from starts that differ by `k` = 1; after today's last phase; after Newton's method from the same two states | `>= 1e-10`; `>= 1e-9`; `<= 1e-12` | acceptance: the step that amplifies, and the step that does not forget | 2e-3; 1e-5; 2e-15 | | code verification |
| X1 | known, 6 set-ups, 25 changes of the staggers: spread of the largest angle; d / R | `<= 0.1` degrees; `<= 1e-9` | acceptance | 1e-9; 1e-14 | 1e8; 1e5 | code verification |
| X2 | **held out**, V1 to V3, S1 and R1, 25 changes of the staggers: the same | the same | acceptance | the same | | code verification |
| X3 | **held out**, V1 to V3, S1, 25 changes of the chords, and 25 of `z_le_root` and the lean: the same | the same | other inputs than the one explored | the same | | code verification |
| X4 | R3 of both fans, `k` = 0 and 1: d / R | `<= 1e-9` | the size of a mesh study | 1e-14 | 1e5 | code verification |
| L1 | all set-ups of X1 and X2 at `k` = 0, built on Windows and on Linux: cells; d / R | equal; `<= 1e-9` | acceptance | 1e-14 | 1e5 | code verification |
| L2 | control: `offset_seam_refinable` on the same set-ups, Windows against Linux: largest d / R | `>= 1e-6` | that L1 can see the fault | 1e-3 | 1000 | code verification |
| L3 | L1 against the bounds of ADR 1431 for a restart across systems, 1e-10 R and 1e-6 of the shortest edge | stated | what a user gets | within | | code verification |
| W1 | largest angle, new construction less `offset_seam_refinable`, X1 and X2 at `k` = 0 | `<= 0.5` degrees | acceptance; today's own scatter is below 0.1 | 0.05 | 10 | code verification |
| W2 | the same less `offset_seam`; and every built mesh at most 70 degrees and a skewness of 4 | `<= 2` degrees; 70; 4 | acceptance; SV101, SV102. The held-out blades are stated and not limited in the second part: nobody has seen them | -5 | 7 | code verification |
| C1 | the case file: the new value is accepted, survives a round trip, builds the mesh of the library function bit for bit, and `cell_estimate` gives its cells | as said | rule 3; the estimate serves the limit of cells | met | exact | code verification |
| H1 | mesh hashes of `offset_seam` and `offset_seam_refinable` on the six known set-ups, base against branch, Windows | equal | acceptance | equal | exact | unchanged default output |
| H2 | `baseline_hashes`, `offset_seam_refinable_f1347`, `offset_seam_counts_f1319`, `c_grid_last_digit_f1348`, `docs_site`, unedited, Windows | 0 failed | rules 3 and 7 | 0 | exact | unchanged default output |
| T1 | time to build M, new construction against `offset_seam_refinable` | stated | | about half | | code verification |

In the suite: D1, D2, X1 for S1 of the default fan and X2 for S1 of V1 with `k` = -2 to 2, C1. The others are ignored and run once. Linux is WSL (Ubuntu 20.04) with files of the points written by an ignored test, compared by another; and the suite tests on hosted `ubuntu-24.04`.

**Mutations**, all in `fan_offset.rs`: MU1 the new construction ends with today's last phase, D1 must fail (committed); MU2 Newton's method stops at a step of 1e-4, D1 must fail; MU3 the mixed second derivative has the wrong sign: D1 or a refusal must catch it.

## Decision rule

**Done** if every row with a limit is met and the mutations are caught. A miss of X, L or W: **partial**, with the row as an ignored `*_known_miss` test and its limit intact. No set-up, count or limit is exchanged after a run.

## Not covered

The angle between layers of `offset_seam` on hosted Linux (row P1 of ADR 1417, 63.7 against 60 degrees): that construction keeps its bits, so the test keeps its miss there. A flow run on the new mesh: the minimum is the one that the flow runs of ADR 1422 came near to. macOS. The four elliptic constructions (ADR 1424).

## Open questions

For the maintainer: should `offset_seam_settled` replace `offset_seam_refinable`, or `offset_seam`, for the fan? It would move the meshes and so the results a little. Nothing is replaced here. Recommendation in the addendum.

## Addendum 1 (2026-12-24): results

Windows and WSL (Ubuntu 20.04, glibc 2.35), commit d3fed2e8a, each registered row run once; H2 on the merge 6e533adbe. The suite tests also passed on hosted `ubuntu-24.04`, run 51508823711, with D1 at 1.0e-4 and 2.2e-15.

| Id | Limit | Result | Met |
|---|---|---|---|
| D1 | `>= 1e-6`; `<= 1e-12` | 6.1e-5 with today's last phase, 2.2e-15 with Newton's method | yes |
| D2 | `>= 1e-10`; `>= 1e-9`; `<= 1e-12` | after one pass 3.1e-2 of the pitch, after today's end 4.3e-4, after Newton's method 2.0e-15 (WSL: 1.1e-2, 1.7e-4, 2.0e-15) | yes |
| X1 | `<= 0.1` degrees; `<= 1e-9` | spread at most 3.3e-11 degrees, d / R at most 5.8e-15 | yes |
| X2 | the same | 2.1e-11; 4.5e-15. All six held-out set-ups were built | yes |
| X3 | the same | 1.8e-11; 3.6e-15 | yes |
| X4 | `<= 1e-9` | default, 320724 cells: 5.6e-15; rom, 411444 cells: 5.8e-16 | yes |
| L1 | cells equal; `<= 1e-9` | equal; at most 1.5e-15 | yes |
| L2 | `>= 1e-6` | `offset_seam_refinable`: 6.1e-5 to 3.9e-3 | yes |
| L3 | stated | at most 1.5e-15 R and 2.0e-12 of the shortest edge: far inside the bounds of ADR 1431, 1e-10 and 1e-6 | stated |
| W1 | `<= 0.5` degrees | between -0.013 and +0.003 | yes |
| W2 | `<= 2` degrees; 70; 4 | 1.2 to 15.1 degrees **less** than `offset_seam`; known fans at most 57.0 degrees and a skewness of 2.43 | yes |
| C1 | as said | met | yes |
| H1 | equal | the 12 hashes are equal | yes |
| H2 | 0 failed | all pass, with `docs_site`, 180 tests of `rcfd-api --lib` and clippy | yes |
| T1 | stated | M: 8.8 s against 15.0 s | stated |

Largest angles at `k` = 0 [degrees], the new construction, `offset_seam_refinable` and `offset_seam`:

| Set-up | Cells | New | Refinable | `offset_seam` |
|---|---|---|---|---|
| default S1, M, R1 | 26645, 94356, 43539 | 56.99, 52.29, 52.20 | 56.99, 52.29, 52.20 | 62.84, 67.39, 66.27 |
| rom S1, M, R1 | 34040, 121572, 55699 | 56.65, 54.25, 53.47 | 56.65, 54.27, 53.47 | 57.85, 58.98, 57.95 |
| V1 S1, R1 | 31575, 50835 | 54.41, 48.51 | 54.41, 48.52 | 59.63, 61.74 |
| V2 S1, R1 | 29110, 47795 | 50.04, 51.03 | 50.04, 51.03 | 59.63, 65.37 |
| V3 S1, R1 | 33547, 54483 | 52.69, 51.94 | 52.69, 51.94 | 58.97, 58.83 |

**The step.** The quasi-Newton passes amplify a last digit to 1e-3 to 1e-2 of the pitch, and the last phase stops before the minimum, so what is left stays in the mesh. Exchanging that phase alone removes it. This holds for both present constructions, since the meshes of both differ between the systems. In `offset_seam` the unopened layer of ADR 1422 comes on top and moves the largest angle.

**One estimate was off.** The exploration had 2.2e-3 after one pass, D2 has 3.1e-2: D2 starts the tip layer with another first `eps`. It does not touch a limit.

**Mutations.** MU1, MU2 and MU3 are caught by D1 and by the test of X on hosted Linux; MU3 through the refusal, since a wrong second derivative never comes to rest. A fourth, committed with the case-file test, sends the new value to `offset_seam_refinable`; C1 catches it.

**Deviations.** None in set-ups or limits. The first version of the comparison of hashes printed its first line behind the name of the test; it was compared by hand.

**Not proven.** macOS and other processors. Blades that change the offset within a last digit (D3): none was looked for. No flow was run on a mesh of the new construction. How far its nodes lie from those of `offset_seam_refinable` was not measured; the largest angles agree to 0.02 degrees. The row P1 of ADR 1417 still misses on Linux, since `offset_seam` keeps its bits.

**Decision by the rule: done.**

Size (agent), actual: done; 0; 0; 1; 180000

### Open questions

For the maintainer, one: may `offset_seam_settled` become the construction that the pages recommend for a new fan study, and may later items use it in place of `offset_seam_refinable`? Recommended: yes for new work; keep the two older values as they are, so that every recorded mesh and result can be made again. Making it take the place of an existing value would move recorded meshes, and nothing here needs that.

### For the lead: roadmap entries

> Status: done.

> Note: see `docs/roadmap/proposals/1466-F-1375.json`.

No follow-up.
