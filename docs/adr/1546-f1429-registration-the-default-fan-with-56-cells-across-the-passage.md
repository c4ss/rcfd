# ADR 1546: F-1429 registration: whether the default 120 mm fan is independent of the mesh with 56 cells across the passage

Status: **REGISTERED 2026-12-25, written before any code of F-1429, before its new meshes were built and before any of its runs.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief `docs/adr/briefs/f1429-fan-family-56.md` ([the brief](briefs/f1429-fan-family-56.md)), by [the rules](../process/agent-rules.md) (`docs/process/agent-rules.md`), version 8. Branch `f1429-fan-family-56` from `origin/f1412-fan-cells-across` 0498a96ed.

Size (agent): done; 0; 4; 0; 100888

**No validation.** No measured data of this fan exist. No solver code, mesh code, default or recorded number is changed. The acceptance is the first follow-up in `docs/roadmap/proposals/1535-F-1412.json`.

## What is known

[ADR 1535](1535-f1412-registration-what-the-default-fan-needs-across-the-passage.md): `n_side` alone, 14 to 56, raises the total rise from 50.70 to 54.47 Pa, and the last step, 40 to 56, is 0.54 %. The other counts stayed those of N2. On N2 cells along the flow alone gave +0.54 Pa and cells along the span +0.15 Pa ([ADR 1423](1423-f1344-registration-a-pressure-rise-of-the-computer-fan-independent-of-the-mesh.md)). The generator refused six variants of a fine mesh with `n_side` 56 to 59. The finest mesh here has the same other counts and `n_side` 79, so it may be refused too: I put that at 65 %.

## The meshes

`offset_seam_settled`. The family has the ratio 1.414 in every count, in the first cell and in the growth, as in ADR 1423.

| Mesh | `n_up, n_chord, n_down, n_side, n_nose, n_core, n_span, n_gap, n_bl` | First cell, growth | Cells by the formula | Run |
|---|---|---|---|---|
| **F0**, coarsest | 10, 21, 14, 40, 3, 1, 21, 8, 3 | 7.07e-5, 1.2942 | 87545 | new |
| **F1**, middle | 14, 30, 20, 56, 4, 2, 30, 12, 4 | 5e-5, 1.2 | 253716 | taken from ADR 1535, Y56, run 51731973356 |
| **F2**, finest | 20, 42, 28, 79, 6, 3, 42, 17, 6 | 3.54e-5, 1.1376 | 704916 | new |
| **X**, F1 finer along the flow | 20, 42, 28, 56, 6, 2, 30, 12, 4 | as F1 | 366060 | new |
| **Z**, F1 finer along the span | 14, 30, 20, 56, 4, 2, 42, 17, 4 | as F1 | 356419 | new |
| **R**, control | 14, 30, 20, 14, 4, 2, 30, 12, 4 | as F1 | 77316 | again, against ADR 1535 |

**Cell cap: 720 000.** The cells of X and Z are worked out by hand from the rows of N1 to N4 and Y20 to Y56; the mesh job gives the real ones.

## Order and hours

Hosted, `ubuntu-24.04`, four threads, at most two jobs at a time, three if the queue is empty. Every run saves its state every 500 iterations and a later part goes on from it.

| Stage | What | Job hours to 3000 iterations | If it needs 6000 |
|---|---|---|---|
| 0 | build, suite tests, mutations, **all meshes: F2 and F0 first** | 1.5 | |
| 1 | F2 | 5.5 | 11 |
| | X, Z | 3 each | 5 each |
| | F0, R | 0.8, 0.5 | 1.4, 0.9 |
| Sum | | 14 | 25 |

Hours from 5.5e-6 to 1.0e-5 s per cell and iteration in ADR 1535, 7e-6 taken, and 4000 iterations with the start. The lead allows 40. **If the generator refuses F2 or F0, or if one is beyond 70 degrees or a skewness of 4, no flow run starts**; I report the reason, F-1430 comes first, and this registration waits. No other mesh takes the place of either.

## The case

That of ADR 1535: `ComputerFan::default()`, 0.065025 m^3/s, 3000 rpm, `tvd_minmod`, `radial_equilibrium_outlet`; `upwind` for at most 1000 iterations, then `tvd_minmod`; it stops at 3000 if settled, else at 6000; means over the last 1000. The harness is repeated in a new file, since a test file of another item is not edited.

## Definitions

- **Index, limits, another flow**: those of ADR 1535. Index of ADR 1423 with the ratio 1.414 on F2 from F0, F1, F2. Limits: 3 % for total rise and for torque (G1), 2.08 Pa for the static rise (G2). A run that has not settled, or whose flow radius behind the blade or before the outlet differs by more than 2 mm, enters no index.
- **Independent of the mesh**: all three limits are met on F2. Then "with 56 cells across" holds for F1 if F1 is enough by the next line.
- **Enough**: a mesh whose distance to F2 plus the index on F2 stays within the limit, for all three quantities. Candidates are F0, F1, X, Z and the row of ADR 1535: R, Y20, Y28 and Y40. **The smallest mesh that is enough** is the candidate with the fewest cells; if none is, F2 itself. If the index on F2 misses, there is none.
- **Time** of that mesh: the job time of its run on a hosted runner with four threads, with mesh and start, and the time to rest: until torque and static rise stay within 0.5 % of their end.
- **Directions**: steps from F1 to X and F1 to Z in the three quantities. If the index misses, the direction with the larger step in the missed quantity is named; if both are below a quarter of the step from F1 to F2, the rest (across the passage, wall layers) is.

## Checks

`crates/rcfd-api/tests/fan_family_56_f1429.rs`.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| M1 | F0 and F2 are built; angle and skewness of every new mesh | `<= 70` degrees; `<= 4` | SV101, SV102; ADR 1535, P2 | 57; 2.5 | 13 degrees; 1.5 | code verification |
| R0 | R against ADR 1535: torque, total rise; static rise | `<= 1e-4` relative; `<= 0.01` Pa | the same case on another build and processor; 5e-6 between two constructions there | 1e-8; 1e-6 Pa | 1e4 | solution verification |
| S1 | every run settles | by 6000 | ADR 1397 | 3000 | 2 | solution verification |
| D1 | the steps of X and Z | stated | the acceptance | 0.6 Pa; 0.2 Pa in total rise | none | solution verification |
| G1 | index of total rise and of torque on F2 | `<= 3 %` each | ADR 1423 | 2.5 %; 2 % | 1.2; 1.5 | solution verification |
| G2 | index of the static rise on F2 | `<= 2.08` Pa | ADR 1423 | 1 Pa | 2 | solution verification |
| E1 | the smallest mesh that is enough, and its time | stated | the acceptance | Y40 or F1 | none | solution verification |
| A1 | mass balance; efficiency, stated with its index | `<= 1e-3`; above 0, at most 1 | ADR 1381, A2 and A3 | 1e-12; 0.83 | 1e9; 0.17 | solution verification |
| P1 | every case differs from F1 in its counts, first cell and growth and in the title, and in nothing else; X and Z only in the counts of their direction; the case file of F1 is the one that ADR 1535 ran, byte for byte but for the title | as said | "one direction at a time" | as said | exact | code verification |
| P4 | on made-up numbers: the index on the NASA example; `enough` just inside and just outside each limit; the smallest candidate and none; an unsettled run and another flow enter nothing | 1.786170, 0.103083 %; as said | negative controls of G1, G2, E1 | as said | exact | code verification |
| P5 | the criterion, its stop and a run in parts on made-up series | as said | negative controls of S1 | as said | exact | code verification |

P1, P4, P5 and M1 for F0 stay in the suite; the other meshes and the flow runs are ignored tests. The byte comparison in P1 is made in the hosted job, against the case file kept with run 51731973356.

**Mutations** (hosted): MU1 the distance to F2 is left out of `enough`, P4 must fail (committed); MU2 X also takes the finer span, P1 must fail; MU3 an unsettled run enters, P4 must fail.

## What I expect

If F2 is built: G1 met at 55 %, G2 at 85 %. Along the flow about +0.6 Pa, along the span +0.2 Pa. The wall layers may pull the other way (ADR 1535: -0.1 Pa).

## Decision rule

**Done** if F0, F2, X, Z and R are run and settled, R0, A1, M1 and P1 to P5 are met, and G1, G2 and E1 are stated with their numbers; a missed G1 or G2 is a recorded answer, "not independent up to 720 000 cells". **Partial** if a run does not settle, the flow changes, or R0 is missed. If F2 is refused, the item waits for F-1430. `docs/fan-flow.md` carries the result.

## Not covered

Validation; another flow, speed, fan, scheme, outlet or turbulence model; runs in time; a changed default. If a mesh is enough, a larger `n_side` as the default is a question for the maintainer, with the list of tests it moves.

## Open questions

None.

## Addendum 1 (2026-12-25): stage 0, the generator refuses F2 and X; no flow run was started

Hosted run 51763509203.

| Mesh | Cells | Largest angle [deg] | Skewness | |
|---|---|---|---|---|
| F0 | 87545 | 56.97 | 1.928 | built |
| F2 | | | | **refused after 6 s**: "the cells of the layer at r = 0.05800 m stay folded with these counts" |
| X | | | | **refused after 136 s**: the same at r = 0.02417 m |
| Z | 356419 | 56.19 | 2.712 | built |
| R | 77316 | 54.24 | 1.520 | built |

P1, P4 and P5 passed, the case of F1 is byte for byte the one that ADR 1535 ran, MU1 to MU3 were caught, and a run in two parts works. **M1 is missed by F2.** By the registration no flow run starts, no other mesh takes its place, and the item waits for F-1430. F1 with its 56 cells across is built, so the fold comes with the finer counts along the flow and not with `n_side` alone.

## Amendment 1 (2026-12-25, before any flow run): F2 and X can be built, stage 0 is made again

F-1430 ([ADR 1549](1549-f1430-registration-opening-a-folded-layer-of-the-settled-offset-seam.md)) builds both: F2 with 704916 cells, 59.21 degrees and a skewness of 2.841, X with 366060 cells, 57.87 degrees and 1.387. The meshes of F0, F1, Z and R have the same bits as before. This branch now stands on that of F-1430.

- **Stage 0 runs again** on this state, with a new binary, and has to meet M1 for every mesh. Only then do the flow runs start.
- **Meshes, limits, cap, definitions and decision rule stay as registered**, and so do the hours: 14 to 25 job hours, at most 40, at most two jobs at a time.
- **Order**: F2 in up to three parts of 325 minutes in one row of jobs; X, Z, F0 and R after one another in a second row, each in up to two parts.
- F1 comes from the binary of ADR 1535 and the others from the new one. R0 compares R between the two.

## Addendum 2 (2026-12-25): stage 0 again, M1 is met; the flow runs were started

Hosted run 51792162770, 17 job minutes.

| Mesh | Cells | Largest angle [deg] | Skewness | Built in [s] |
|---|---|---|---|---|
| F0 | 87545 | 56.97 | 1.928 | 12 |
| F2 | 704916 | 59.21 | 2.841 | 230 |
| X | 366060 | 57.87 | 1.387 | 149 |
| Z | 356419 | 56.19 | 2.712 | 62 |
| R | 77316 | 54.24 | 1.520 | 4 |

All cells are those of the formula. P1, P4 and P5 passed, the case of F1 is that of ADR 1535, MU1 to MU3 were caught.

## Addendum 3 (2026-12-25): the default fan is independent of the mesh within the limits, and `n_side` 40 is enough

Hosted run 51794281817, with the binary of run 51792162770. All five runs settled at 3000 iterations, each in its first part. F1 is Y56 of ADR 1535.

| Run | Cells | Total rise [Pa] | Static rise [Pa] | Torque [N m] | Efficiency | False torque | Largest y+ | Flow radius behind the blade, before the outlet [mm] | Job time |
|---|---|---|---|---|---|---|---|---|---|
| F0 | 87545 | 52.971 | 12.845 | 0.0134370 | 0.8160 | 1.59 % | 6.62 | 43.40, 43.67 | 32 min |
| F1 | 253716 | 54.474 | 13.786 | 0.0136137 | 0.8282 | 1.11 % | 5.39 | 43.44, 43.76 | 95 min |
| **F2** | 704916 | **54.824** | **13.972** | **0.0136333** | 0.8323 | 0.84 % | 4.46 | 43.42, 43.74 | 306 min |
| X | 366060 | 54.445 | 13.834 | 0.0135629 | 0.8309 | 0.85 % | 5.51 | 43.39, 43.71 | 134 min |
| Z | 356419 | 54.516 | 13.694 | 0.0136318 | 0.8277 | 1.08 % | 5.06 | 43.49, 43.81 | 155 min |
| R | 77316 | 50.702 | 11.341 | 0.0130109 | 0.8066 | 1.45 % | 5.37 | 43.38, 43.72 | 24 min |

| Id | Result | Limit | Verdict |
|---|---|---|---|
| M1 | addendum 2 | 70 degrees; 4 | met |
| R0 | torque 6e-8, total rise 8e-7 relative; static rise 1e-6 Pa; the last two are the rounding of the recorded numbers | 1e-4; 0.01 Pa | met |
| S1 | all settled at 3000 | by 6000 | met |
| D1 | F1 to X: total rise -0.03 Pa, torque -0.37 %, static rise +0.05 Pa; F1 to Z: +0.04 Pa, +0.13 %, -0.09 Pa | stated | stated |
| G1 | index on F2: **total rise 0.80 %, torque 0.18 %** | 3 % each | **met** |
| G2 | index of the static rise on F2: **0.23 Pa** | 2.08 Pa | **met** |
| E1 | **Y40, 186516 cells, 76 min** | stated | stated |
| A1 | mass balance at most 4.5e-12; efficiency 0.807 to 0.832; its index on F2 0.6 % | 1e-3; 0 to 1 | met |
| P1, P4, P5 | run 51792162770; MU1 to MU3 caught | as registered | met |

**What is enough.** Distance to F2 plus the index on F2:

| Mesh | Cells | Total rise | Torque | Static rise | Enough | Total rise if the order were 1 |
|---|---|---|---|---|---|---|
| R | 77316 | 8.32 % | 4.74 % | 2.86 Pa | no | |
| F0 | 87545 | 4.18 % | 1.62 % | 1.36 Pa | no | 5.31 % |
| Y20 | 102516 | 5.71 % | 3.21 % | 1.87 Pa | no | 6.84 % |
| Y28 | 136116 | 3.45 % | 1.67 % | 1.06 Pa | no | 4.58 % |
| **Y40** | 186516 | **1.97 %** | 0.65 % | 0.59 Pa | **yes, the smallest** | **3.10 %** |
| F1 | 253716 | 1.44 % | 0.32 % | 0.42 Pa | yes | 2.57 % |
| Z | 356419 | 1.36 % | 0.19 % | 0.51 Pa | yes | 2.49 % |
| X | 366060 | 1.49 % | 0.70 % | 0.37 Pa | yes | 2.62 % |

- **How far to trust the index.** The observed orders are 4.2 for the total rise, 6.3 for the torque and 4.7 for the static rise. The scheme has 2, so the meshes are not in the range where the index is a sharp bound; it was cut to 2 as registered. The last column was not registered and was made after the runs: with an order of 1, as `upwind` for k and omega could give, the index on F2 is 1.93 %, 0.43 % and 0.56 Pa. G1 and G2 would still be met and F1 would still be enough, but Y40 would miss by 0.1 points. So Y40 is the registered answer, and F1 the one with room.
- **Along the flow and along the span** nothing is left to gain at `n_side` 56: X and Z move the total rise by less than 0.05 Pa. The step to F2, +0.35 Pa, is not the sum of the two. The remainder comes from what F2 changes besides: more cells across, thinner wall layers, `n_core`, or both directions together. It was not divided further.
- **ADR 1423 gave +0.54 Pa for cells along the flow** at `n_side` 14. At 56 it is -0.03 Pa: that share belonged to the coarse passage.
- **Time of Y40**: 76 min with mesh and start on a hosted runner with four threads. Torque and static rise stay within 0.5 % of their end from iteration 40 of the second scheme on, about 18 min after the start; the rest is the criterion. F2 needs 214 iterations of the second scheme.

**Expectations**: G1 met at 55 %, G2 at 85 %: both met, by far more than thought. Along the flow +0.6 Pa: wrong. E1 "Y40 or F1": right.

Job hours: 10.9 for the runs, 0.6 for the two stages 0; the estimate was 14 to 25, the leave 40.

**The default recipe: which tests a larger `n_side` would move.** Found by reading, no test was run with a changed default. The key `mesh.fan.n_side` has the default 20, for every topology. Fan studies on `ComputerFan::default()` write their own counts, so a new recipe in the documents moves no test. A new default of the key moves:

| Test | Why |
|---|---|
| `crates/rcfd-api/tests/case_hashes_w48u.rs`, `h1_case_files_are_unchanged_against_the_base_record` | records the written text of every case file, and that lists keys at their default |
| `crates/rcfd-api/tests/steep_faces_f1316.rs`, `s2_the_default_passage_is_warned_plain_and_capped` | pins 328 and 260 steep faces and two angles on the default passage |
| `crates/rcfd-api/tests/default_passage_runaway_f1310.rs`, P1 | bounds two numbers of the default passage; may or may not hold |

`cell_limit_mesh_tools_f1365.rs` and `fan_tip_gap_check_f1325.rs` also use the default counts, but should hold: the first computes its number, the second looks at a refusal of `n_gap`.

Size (agent), actual: done; 0; 1; 0; about 90000. The last value is an estimate.

**Decision by the rule: done.** Every registered run was made and settled, and all checks are met.

### For the lead: roadmap entries

`docs/roadmap/proposals/1546-F-1429.json`, no follow-up; the text for F-1344 stands here only.

> ADR 1546, 2026-12-25, done: the default 120 mm fan is independent of the mesh within the limits. F0, F1, F2 with 87545, 253716, 704916 cells and n_side 40, 56, 79: total rise 52.97, 54.47, 54.82 Pa, static rise 12.85, 13.79, 13.97 Pa, torque 0.013437, 0.013614, 0.013633 N m. Index on the finest 0.80 percent, 0.23 Pa and 0.18 percent against 3 percent, 2.08 Pa and 3 percent. At n_side 56 finer cells along the flow or the span alone move the total rise by less than 0.05 Pa. The smallest mesh that is enough is n_up 14, n_chord 30, n_down 20, n_side 40, n_nose 4, n_core 2, n_span 30, n_gap 12, n_bl 4 with 186516 cells, 76 minutes hosted; with an order of 1 instead of 2 it would miss by 0.1 points, and n_side 56 (95 minutes) would not. No validation.

**F-1344**: by my reading its acceptance is now met by F0, F1 and F2: one family with one ratio, at most 59.2 degrees, total rise, torque and efficiency run one way, index 0.80, 0.18 and 0.6 %, and the false torque of the coarsest is 1.59 % against 2 %. I propose status done with this ADR as the source. The lead decides.

### Open questions for the maintainer

1. **Should the default of `mesh.fan.n_side` go from 20 to 40?** Recommended: no. The key also serves `h_slit` and the other constructions, on which nothing was tested here, and the table above would have to be recorded anew. The recipe stands in `docs/fan-flow.md` instead.
