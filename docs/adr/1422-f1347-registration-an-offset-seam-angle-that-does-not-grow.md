# ADR 1422: F-1347 registration: an offset-seam fan passage whose largest angle does not grow with refinement

Status: **REGISTERED 2026-12-23, written before any code of F-1347 and before any run of its checks.** The study below was made first, with a changed copy of the generator in the scratch folder, and is disclosed. Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief `docs/adr/briefs/f1347-seam-angle-refined.md` ([the brief](briefs/f1347-seam-angle-refined.md)), by [the rules](../process/agent-rules.md) (`docs/process/agent-rules.md`), version 7. Branch `f1347-seam-angle-refined` at b29d1dccf. Scratch folder `E:/projects/cfd/w49i-work/f1347-scratch`.

Size (agent): done; 1; 1; 2; 250000

## Where the largest angle sits

`offset_seam` as it is ([ADR 1368](1368-f1300-registration-fan-passage-seams-that-match-with-an-offset.md)), the counts M of [ADR 1417](1417-f1319-registration-counts-for-the-offset-seam-fan-passage.md) times `l`, growth 1.2. "Default" is `ComputerFan::default()`, "rom" is `rom_reference()`; degrees; `(column, row, layer)` in the C block.

| `l` | Default: cells, angle, place, column of `u_s` | Rom: cells, angle, place, columns of `u_s`, `u_p` |
|---|---|---|
| 0.75 | 46579, 68.0, (40, 5, 31) | 55699, 57.4, (39, 3, 0), 1 and 41 |
| 1 | 102420, 67.4, (19, 11, 0), 20 | 121572, 59.0, (51, 4, 0), 1 and 54 |
| 1.33 | 242192, 70.2, (26, 16, 0), 27 | 288784, 62.1, (71, 17, 0), 1 and 71 |
| 1.6 | 411238, 72.1, (31, 18, 0), 32 | 490164, 65.1, (86, 20, 0), 1 and 86 |
| 2 | refused as folded | 976632, 67.1, (98, 10, 0), 1 and 108 |

From M on it is in the hub layer, for the default fan always in the column beside `u_s`, in the outer rows; for rom beside or near `u_p`. In the plane `u_s` and `u_p` are one point, the upstream end of the seam, and six cells meet there where a regular grid has four.

## Why it grows

One layer (the hub, default fan) was built alone and measured before and after each step of the generator. Four causes, each separate:

1. **The free rows are divided again after the nodes have been placed.** The energy places the lines for rows of equal height; `fill_c_block` then moves the nodes along each line so that the rows grow from the wall stack. Lines beside the corner are longer than their neighbours, so the same row lands at another share of the length and the rows tilt. The placed nodes have 56.1, 57.9 and 59.9 degrees at `l` 0.75, 1 and 1.6; after the division 63.9, 66.7 and 71.4. The first height of the free rows is that of the wall stack and does not follow the mesh in the same proportion, so the tilt grows. This is the largest part.
2. **The energy does not see the corner.** With six cells at a point the best map there is `z^(2/3)`: its derivative is unbounded, so cells next to the point are longer than others by a factor that grows as they shrink. The sum of `mu^3` over the cells is a mean over the area. The few cells at the corner lose weight with refinement, and the sum buys a small gain everywhere with a large angle there.
3. **The offset is chosen too long at the hub.** ADR 1368 lets it overshoot a square crossing by 20 degrees at the hub, which was the best value while cause 1 was in place. It shears every cell between the blades at the hub to corners of about 40 degrees.
4. **The minimiser can stop at a layer that has only just come unfolded** (from about `l` = 2). Its corners are then nearly zero, the gradient is huge, the first step is below the tolerance, and it returns an energy twice that of the neighbouring layers (8.8e4 against 4.6e4 at r = 42 mm). And a start at the hub, where the offset is longest, ends in a tangle whose corners are all positive (138 degrees).

More iterations are not the answer: at `l` = 1 and 1.6 the energy falls by less than 6e-4 of itself between 3000 iterations and full convergence (10500 to 23400), and the angle by at most 0.1 degrees.

## The new construction

`mesh.fan.c_grid_construction = "offset_seam_refinable"`, `rcfd_mesh::fan_offset::build_refinable_offset_seam_mesh`. Topology, seam, wall stacks, first cell and patches are those of `offset_seam`. The changes, one per cause:

- **D1** The wanted heights of the free rows are those of the graded division, faded to equal rows along the wake strip as `fill_c_block` does, for the start and for the wanted side ratio of every cell. The nodes are then not divided again.
- **D2** Each cell's `mu^3` gets the weight `max(1, n/d)^(1/2)`, `n` the rows of the C block in a master layer, `d` the larger of the distances of its centre, in cells, from the nearer of `u_s` and `u_p` along the block's edge and from the edge itself, for the C block and the front block. The outlet block has weight 1. The weight has an integral over the area, so it does not dominate as the mesh is refined.
- **D3** The offset is the largest one that does not overshoot (0 degrees instead of 20).
- **D4** Master layers go from the tip to the hub, and the phase that unfolds a layer ends when the smallest corner determinant is above its smoothing length `eps`, not merely above zero.

The derivation of the energy and its source are in ADR 1368. The exponent 2/3 is the angle count: six right angles of the map onto `2 pi`.

**`offset_seam` is not touched.** Its meshes are known, cited in four studies and hashed; a changed default is not proposed.

## Study of the new construction (disclosed)

A family with a constant ratio: M times `l = 0.75 * 2^(k/2)`, `k` = 0 to 3, by the rule of ADR 1417, and here also the growth, `1.2^(1/l)`, so that the wall stack keeps its height while its cells shrink. With a constant growth of 1.2 the stack becomes 1.5 times as high from M to `l` = 2.12 and folds at the trailing edge of the default fan's hub; both constructions refuse that.

| Mesh | Counts | Growth, first cell [m] |
|---|---|---|
| R1 | 11, 30, 16, 11, 3, 2, 23, 9, 3 | 1.2752, 6.67e-5 |
| R2 | 15, 42, 22, 15, 4, 2, 32, 13, 4 | 1.1876, 4.71e-5 |
| R3 | 21, 60, 30, 21, 6, 3, 45, 18, 6 | 1.1292, 3.33e-5 |
| R4 | 30, 85, 42, 30, 8, 4, 64, 25, 8 | 1.0897, 2.36e-5 |

(`n_up`, `n_chord`, `n_down`, `n_side`, `n_nose`, `n_core`, `n_span`, `n_gap`, `n_bl`)

| | R1 | R2 | R3 | R4 |
|---|---|---|---|---|
| Default: cells, angle, skewness | 43539, 52.2, 1.52 | 115109, 52.2, 1.39 | 320724, 51.5, 1.90 | 910885, 52.5, 2.33 |
| Rom: the same | 55699, 53.5, 2.26 | 149039, 54.6, 2.22 | 411444, 56.2, 2.55 | 1165069, 56.2, 2.34 (before the second half of D4) |

What was tried for the weight: exponent 0 (default 57.6 to 62.6 and rom 55.2 to 65.3 degrees between `l` 0.75 and 1.78), 1 (53.6 to 54.4, 56.2 to 57.7, but skewness up to 3.49) and 2 (worse in the plane). For the overshoot: 0, 5, 10, 20 (57.2, 59.1, 60.7, 64.3 at the hub, exponent 0). `mu^4` in place of `mu^3` lowers all angles by 3 to 4 degrees and leaves the growth. Not taken.

Also seen: the new construction on M has 52.3 (default) and 54.2 degrees (rom), and 52.1 on the default fan's mesh F of [ADR 1397](1397-f1324-registration-convection-scheme-of-the-computer-fan.md), where `offset_seam` has 70.8.

## Checks

`crates/rcfd-api/tests/offset_seam_refinable_f1347.rs`, meshes built from a case. The flow runs are an ignored test of the same file.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| Q1 | R1 to R4, both fans: largest non-orthogonality | `<= 70` degrees | acceptance, SV101 | 56.3 | 14 degrees | code verification |
| Q2 | the same: largest skewness | `<= 4` | acceptance, SV102 | 2.6 | 1.4 | code verification |
| Q3 | the same: angle across the seam pairs | `<= 70` | row Q3 of ADR 1368 | 50, not probed | 20 | code verification |
| Q4 | the same: aspect ratio; errors of the quality report | `<= 1000`; none | SV103 | 260; none | 3.8 | code verification |
| Q5 | cells of R1; cells of R4; ratio in length between neighbours, the cube root of that of the cells | 40000 to 60000; `>= 600000`; 1.35 to 1.48 | acceptance; the band of row Q6 of ADR 1417 | 43539, 55699; 910885; 1.38 to 1.42 | 8 %; 34 %; 2 % | code verification |
| Q6 | **growth**: the largest angle of R2, R3 and R4 less that of R1, both fans | `<= 5` degrees | acceptance ("a registered amount"); half of what `offset_seam` gains from `l` 0.75 to 2 for rom (9.7) | 0.3; 2.8 | 2.2 degrees | code verification |
| Q7 | M: the largest angle of `offset_seam` less that of the new construction, default fan; and the new one on F of ADR 1397, both fans | `>= 8` degrees; `<= 62` | that the option does what it is for; 62 leaves 8 to SV101 | 15.1; 52 and 57 | 7; 5 degrees | code verification |
| W1 | **held out**: the family rule at `l` 0.6, 0.85, 0.95, 1.2, 1.35, 1.7, and growth 1.2 at 0.88, 1.15, 1.3, both fans: Q1 and Q2 | 18 of 18 | whether it holds between the meshes; 0.88 is the miss of ADR 1417 | 18 of 18 | | code verification |
| P1 | the estimate of cells before meshing and the count of the mesh; the message for an option that the construction does not have (`c_grid_grading`); the tip-gap advice of F-1325 | equal; as for `offset_seam` | ADRs 1368 and 1399 | equal | exact | code verification |
| F1 | **flow**: default fan, design flow 0.065025 m^3/s, 3000 rpm, one passage, M, `tvd_minmod` (arm T of ADR 1397, its case unchanged), from rest, 3000 iterations: relative difference of rotor torque and of total rise between the two constructions | `<= 3 %` each | acceptance; row G1 of ADR 1397, and the spread of C, M and F there (2.0 and 2.7 %): a mesh of equal size may differ by what a change of size does, not by more | 1 to 2 % | none | solution verification |
| F2 | both runs settled by the criterion of ADR 1397 over the last 1000 iterations; mass balance | as there; `<= 1e-3` | ADR 1397, A1 | settled | none | solution verification |
| F3 | static rise, efficiency, false part of the torque, seconds per iteration | stated | what the fan studies ask next | | none | solution verification |
| H1 | mesh hashes of `offset_seam`: C, M and F of ADR 1397 and S1, both fans, on the base and on the tip | equal | acceptance | equal | exact | unchanged default output |
| H2 | `offset_seam_f1300`, `offset_seam_flow_f1300`, `offset_seam_counts_f1319`, `baseline_hashes`, `case_hashes_w48u`, `docs_site`, unedited | 0 failed | rules 3 and 7 | 0 | exact | unchanged default output |

In the suite: R1 and R2 of all rows, Q7 on M, P1. R3, R4, F and W1 are ignored because of their time and run once for this record.

**Mutations** of `fan_offset.rs`, each puts one cause back: MU1 the free rows are divided again (cause 1); MU2 the weight is 1 (cause 2); MU3 the overshoot is 20 degrees (cause 3). MU1 and MU3 must fail Q7 on M; MU2 must fail Q6 on R4 of rom. MU1 is committed beside the test. If Q7 lets MU3 pass, that is reported as a hole in the table, not repaired by a new limit.

The flow runs are local, two threads, one after the other; about two hours each.

## Decision rule

Every row met in its one registered run and the mutations caught as said: **done**. Otherwise **partial**, the missed row an ignored `*_known_miss` test with its limit intact. No count, scale, exponent or limit is exchanged after the run.

## Not covered

- Validation, and whether the pressure rise of the default fan becomes mesh independent on the new meshes: that takes a family of flow runs (follow-up).
- Other blades. Both fans are strongly staggered.
- `offset_seam` keeps its growth; the page on meshing says so.
- A stack that becomes too high for the trailing edge is still refused.

## Open questions

None that needs the maintainer. The name of the value and the choice of a new value instead of a change of `offset_seam` were taken on the maintainer's standing instruction of 2026-11-11 (take the recommendation).

## Amendment 1 (2026-12-23, written before the code was committed and before any registered run): a decision that hangs on the last digit

**The finding of the lead.** S1 of ADR 1417 on the default fan (28617 cells, `offset_seam`) has 62.84 degrees on Windows and 68.11 on the Linux runner (hosted run 51384435043); S2 has 66.00 on both.

**Which decision it is.** Cause 4 above, on a coarse mesh. `minimise` stops when a step moves no node by more than 1e-9 of the pitch. The phase before it ends at the first pass after which no corner is folded, however small the smallest corner is. When that corner is nearly zero, its `mu^3` is huge, the line search halves the step many times, the step is below the tolerance, and the layer is returned as it came unfolded. Whether a corner is just above or well above zero at the end of a pass hangs on the last digits.

**Shown on Windows**, without a Linux run: the staggers of S1 times `1 + k 2.3e-16`, `k` = -12 to 12. 23 of the 25 meshes have 62.84 degrees, two have 68.30 and 68.40, with the largest angle in the hub layer. In those two the minimiser stops at the hub layer after 2 steps with an energy of 6.73e3 and 7.99e3; in the other 23 it takes 2449 steps or more there and ends at 5.006796e3. The other nine master layers have the same energy to seven digits in all 25. So nothing else tips: not the choice of the offset, not a tie, and not a second minimum.

**How far a user's mesh may differ between systems.** Topology and cell count are the same. The angle differs where a layer is left behind: by 5.6 degrees on S1. There is no bound from the construction, since a layer that has only just opened may have any angle: the 910885 cells of the study had 75.7 instead of 52.5. Meshes in which no layer is left behind agree in the two decimals that were printed. In five such changes of the digits, M and S2 of the default fan and S1 of rom did not tip.

**The new construction** asks in D4 for a smallest corner above `eps`, so the energy it hands over is close to the smoothed one it has just minimised, and the first step is of ordinary size. That was chosen for the finest mesh and is the cure here too. No change of the design.

**`offset_seam` keeps the fault**, because a cure changes meshes that exist. The page on meshing says so.

**Is it wider than the offset seam?** `minimise` is private to `fan_offset.rs` and has no other caller. The other `c_grid` constructions use an elliptic smoother with a fixed chain of weaker settings for a layer that would fold; which link of the chain is taken is also a decision, and it was not tested here.

New rows:

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| X1 | the new construction on S1 and R1, both fans, staggers times `1 + k 2.3e-16`, `k` = -9 to 9: largest less smallest of the largest angles | `<= 0.1` degrees | the task: no decision on the last digit; 0.1 is a fiftieth of what `offset_seam` shows | 0.01 | 10 | code verification |
| X2 | control: `offset_seam` on S1, default fan, `k` = -12 to 12 | `>= 1` degree on Windows | that X1 can see the fault | 5.6 | 5 | code verification |

In the suite: X1 on S1 of the default fan with `k` = -2 to 2. X1 with all, and X2, are ignored and run once. A fourth mutation, MU4: the phase ends at a smallest corner above zero, as in `offset_seam`. It must fail X1 with all its meshes or Q on R4 of the default fan (75.7 degrees in the study).

If the lead allows a hosted run, S1, R1 and R2 are also built on Linux and compared; that is not a row.

## Amendment 2 (2026-12-23, before any registered run): where the runs are made

The lead moved the flow runs off this machine. Both run at the same time on hosted runners, `ubuntu-24.04`, four threads, on `gate/f1347-seam-angle`, which is deleted afterwards; each writes its result to a file, and the comparison F1, F2 is one run of the same test over the two files. The mutations run there too. The mesh rows Q, W1, X1, X2 and H1 are run on Windows as registered; the tests of the suite run on both systems, and their printed angles are compared. No limit changes. The order of the mutations on the hosted runner is MU1, MU3, MU2, MU4.

## Addendum 1 (2026-12-23): results

Meshes: Windows, commit 58749ef7d, one run (`reg.log` in the scratch folder). Flows and mutations: hosted run 51392387460, `ubuntu-24.04`, same source and the workflow file.

| Id | Result | Limit | Met |
|---|---|---|---|
| Q1 | at most 56.28 degrees (R3 of rom) | 70 | yes |
| Q2 | 2.54 | 4 | yes |
| Q3 | 47.84 degrees | 70 | yes |
| Q4 | 266; no errors | 1000; none | yes |
| Q5 | R1 43539 and 55699 cells, R4 910885 and 1165069; ratio in length 1.383 to 1.416 | 40000 to 60000; 600000; 1.35 to 1.48 | yes |
| Q6 | growth 0.27 degrees (default), 2.82 (rom) | 5 | yes |
| Q7 | M: 67.39 to 52.29, 15.1 degrees less; F: 52.08 (default), 56.87 (rom) | 8 less; 62 | yes |
| W1 | 18 of 18, at most 57.11 degrees and a skewness of 2.54 | 18 | yes |
| X1 | spread below 0.001 (S1, both fans), 0.001 (R1, default), 0.016 degrees (R1, rom) | 0.1 | yes |
| X2 | 22 meshes 62.84, three 68.38, 68.11 and 68.16 degrees | spread of at least 1 | yes |
| P1 | passes | | yes |
| F1 | rotor torque 0.53 %, total rise 2.17 % | 3 % each | yes |
| F2 | range over the last 1000 iterations 5.6e-6 and 1.5e-7; mass balance 3.0e-13 and 3.0e-15 | 5e-3; 1e-3 | yes |
| H1 | 8 of 8 hashes equal | equal | yes |
| H2 | 0 failed; also `case_schema_page`, `fan_tip_gap_message_f1325`, `fan_tip_gap_check_f1325`, `fan_gap_f1325` and the library tests of rcfd-mesh | 0 | yes |

F3, the flow on M at design flow:

| | `offset_seam` | `offset_seam_refinable` |
|---|---|---|
| Cells | 102420 | 94356 |
| Rotor torque [N m] | 0.012978 | 0.013047 |
| Total rise [Pa] | 49.73 | 50.81 |
| Static rise [Pa] | 7.30 | 7.95 |
| Efficiency | 0.793 | 0.806 |
| False part of the torque | 0.83 % | 1.05 % |
| Seconds per iteration (two different runners) | 1.42 | 1.02 |

**The static rise differs by 8.8 %.** It is a small remainder of the total rise and has no limit here. A pressure rise from one mesh of this size is not mesh independent, on either construction, and this record does not say which of the two is nearer to the answer. The residuals of momentum stall at 3.2e-5 on `offset_seam` and at 7.5e-7 on the new mesh.

**Windows and Linux.** R1, R2 (both fans), M and S1 were built on both. The largest angles agree within 0.01 degrees, the skewness within 0.01. Positions are not equal to the bit: across the seam R2 of rom has 46.46 degrees on Windows and 44.69 on Linux. So the promise of the pages is about the largest angle. The other meshes were not compared.

**Mutations.**

| Mutation | Test | Result |
|---|---|---|
| MU1, rows divided again | Q7 on M | caught, 3.75 degrees less where 8 are asked |
| MU2, weight 1 | Q6 | caught, growth 6.19 (R3) and 10.62 degrees (R4) of rom |
| MU3, overshoot 20 degrees | Q7 on M | **not caught**: 55.65 degrees, 11.7 less than `offset_seam` |
| MU4, unfolding ends above zero | X1 | caught, 65.6 and 64.3 degrees on some meshes of R1 |
| MU4 | Q on R4, default | not caught on Linux, 52.23 degrees |

MU3 is a hole, as registered: no test sees that the overshoot comes back. With causes 1, 2 and 4 cured it costs 3.4 degrees on M. For MU4 the registration asked for one of the two tests; that Q let it pass on Linux and showed 75.7 degrees on Windows is the fault itself.

**Decision.** Every row is met. The registration asks for the mutations "caught as said" and says of MU3 that a pass is reported as a hole; read that way the item is **done**. A reader who takes "must fail" as a condition of its own would call it partial for MU3.

**Corrections.** The brief's total of bytes was 250000 and is now 163991, the sum of its reading list. Not run: the end-to-end part of `npm test`, because the packaging step needs a program of another package; the type check and the unit project pass (581 passed, 29 skipped). The Studio inventory has the appended enum value.

Size (agent), actual: done; 1; 0; 1; 400000

### Open questions

None.

### For the lead: roadmap entries

> Status: done.

> Note: ADR 1422, 2026-12-23, done: behind the opt-in c_grid_construction = "offset_seam_refinable", four meshes of the default fan and four of rom_reference, 43539 to 1165069 cells, each about 1.4 times as fine as the one before, have at most 56.3 degrees and a skewness of 2.54; the angle grows by at most 2.8 degrees. The largest angle of offset_seam sits at the hub beside the upstream end of the seam, where six cells meet; it grows because rows were divided again after the nodes had been placed. At design flow the rotor torque differs from that on offset_seam by 0.53 % and the total rise by 2.17 % (limit 3 %); the static rise, which has no limit, by 8.8 %. offset_seam keeps its hashes and can give another angle on another system (62.8 and 68.1 degrees); the new construction does not hang on the last digit. One mutation, the overshoot of the offset put back, is not caught by a test.

> Follow-up: The pressure rise of the default computer fan on a family of refinable offset-seam meshes. Deps: F-1347, F-1344. Acceptance: The default fan at design flow on at least three meshes of the family R1 to R4 of ADR 1422, or of the family that F-1344 registers with offset_seam_refinable, settled: torque, total rise and static rise with their grid convergence index, and a statement whether each is mesh independent within a registered limit. If F-1344 has already answered this with that construction, the item is closed by a reference. Every limit not stated here is registered in the ADR before the run.

> Follow-up: Whether the layer fallbacks of the elliptic c_grid constructions hang on the last digit (F-1348, ADR 1424). Deps: F-1347. Acceptance: For pursuit, smoothed, camber_seam and camber_seam_h: the staggers of at least two fans and two mesh sizes each are changed by factors 1 + k 2.3e-16, k = -12 to 12, and the ADR states which link of the fallback chain every layer took and the spread of the largest angle. A construction whose spread exceeds a registered amount is named in docs/meshing.md, with a control that shows the check can see the fault (offset_seam on S1 of ADR 1417 does). Every mesh that can be built today keeps its hash; a cure is a new opt-in. Every limit not stated here is registered in the ADR before the run.
