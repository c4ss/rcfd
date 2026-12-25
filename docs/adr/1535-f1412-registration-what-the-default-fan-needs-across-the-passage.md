# ADR 1535: F-1412 registration: what the default 120 mm fan needs across the passage to be mesh independent

Status: **REGISTERED 2026-12-24, written before any code of F-1412, before any of its meshes was built and before any of its runs.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief `docs/adr/briefs/f1412-fan-across-passage.md` ([the brief](briefs/f1412-fan-across-passage.md)), by [the rules](../process/agent-rules.md) (`docs/process/agent-rules.md`), version 7. Branch `f1412-fan-across-passage`, base f566b580a (branch of F-1344). Scratch folder `E:/projects/cfd/w49i-work/f1412-fan-across-passage-scratch`.

Size (agent): done; 0; 0; 1; 104027

**No validation.** No measured data of this fan exist. This item changes no solver code, no mesh code, no default and no recorded number. **No run starts before the lead's word.**

## What is known

[ADR 1423](1423-f1344-registration-a-pressure-rise-of-the-computer-fan-independent-of-the-mesh.md), `ComputerFan::default()`, 0.065025 m^3/s, 3000 rpm, `tvd_minmod`, outlet in radial equilibrium:

| Mesh | Cells | Total rise [Pa] | Static rise [Pa] | Torque [N m] |
|---|---|---|---|---|
| N2 | 77316 | 50.702 | 11.341 | 0.0130110 |
| NY: N2 with `n_side` 14 to 20 and `n_core` 2 to 3 | 102864 | 52.036 | 12.255 | 0.0132128 |
| N3: everything 1.414 times as fine | 217576 | 52.375 | 12.515 | 0.0132288 |
| N4 | 618552 | 53.893 | 13.412 | 0.0134461 |

G1 and G2 are missed: the index on N4 is 35 % for the total rise, without bound for the torque, 3.6 Pa for the static rise. `linear_upwind` with its limiter lies 1.0 Pa in total rise and 0.65 % in torque above `tvd_minmod` on S3. In [ADR 1397](1397-f1324-registration-convection-scheme-of-the-computer-fan.md) a wall cell of half the height moved the total rise by +1.1 % and the torque by +0.8 % on mesh M.

**By hand, from the formulas of the generator** (`capped_cells`, `graded_rows` in `crates/rcfd-mesh/src`), before any run. Outside the wall layers the `n_side - n_bl` free rows grow from the last layer by one ratio until 1.5 times their mean height. That ratio is not a key; it follows from the others:

| Mesh | Free rows | First free row [mm] | Growth of the free rows at hub, mid-span, tip | Largest row at mid-span [mm] |
|---|---|---|---|---|
| N2 | 10 | 0.104 | 1.65, **1.89**, 1.95 | 1.61 |
| N2 with `n_side` 20 | 16 | 0.104 | 1.23, 1.32, 1.35 | 1.01 |
| N2 with `n_side` 28 | 24 | 0.104 | 1.10, 1.14, 1.16 | 0.67 |
| N2 with `n_side` 40 | 36 | 0.104 | 1.04, 1.06, 1.07 | 0.45 |
| N2 with `growth` 1.4 | 10 | 0.192 | 1.36, 1.53, 1.59 | 1.59 |
| N3 | 14 | 0.077 | 1.39, 1.53, 1.56 | 1.15 |

So on N2 a row next to the wall layers is almost twice as high as the one before it. More cells across the passage cure two things at once, the size of the cells and this jump. That is why (a) needs a run that changes the one without the other.

## The runs

Case, start, length, criterion and values of ADR 1423: `upwind` for at most 1000 iterations, then the scheme of the run; it stops at 3000 if it is settled then, else at 6000, or below 1e-9; means over the last 1000. A run that the time cuts goes on from its restart file. Each run is made once.

**Construction: `offset_seam_settled`**, which [ADR 1470](1470-f1379-registration-the-settled-offset-seam-mesh-in-a-flow.md) recommends for new studies, and not the `offset_seam_refinable` of N2. So N2 is run again as **R**, and every change is measured against R.

| Run | Changed against R, one thing each | Cells | Job hours to 3000 | to 6000 |
|---|---|---|---|---|
| **R** | nothing: counts, first cell and growth of N2 | 77316 | 1.6 | 2.7 |
| **Y20** | `n_side` 20 | 102516 | 2.1 | 3.6 |
| **Y28** | `n_side` 28 | 136116 | 2.7 | 4.8 |
| **Y40** | `n_side` 40 | 186516 | 3.7 | 6.5 |
| **G** | `growth` 1.4: same number of cells, same first cell, the jump of the free rows as mild as on N3 | 77316 | 1.6 | 2.7 |
| **W** | the wall layers alone: first cell 3.54e-5 as on N3, 5 layers with growth 1.2095, so that the stack stays 0.2684 mm; `n_side` 15, `n_span` 32, `n_gap` 14, so that the number of free cells stays | 89330 | 1.8 | 3.1 |
| **C3** | `n_core` 3 | 77664 | 1.6 | 2.7 |
| **RL**, **YL** | R and Y20 with `linear_upwind` and `barth_jespersen` | as R, Y20 | 1.8, 2.3 | 3.2, 4.2 |
| **RK**, **YK** | R and Y20 with `turbulence.convection = "tvd_van_leer"`; so far k and omega had `upwind` | as R, Y20 | 1.6, 2.2 | 2.8, 3.8 |
| **P0**, **P2** | the family around the mesh found, only if stage 1 finds one | below | 0.9 and 7.7, or 1.3 and 10.5 | twice as much at most |

Cells by the formula of the generator, with the offset of N2 (17 nodes); it gives N2, NY and N3 exactly. Hours: 1.8e-5 s per cell and iteration, from N2 to N4 (1.65e-5 to 1.85e-5), 4000 iterations; `linear_upwind` 1.18 times as long, from S3; for `tvd_van_leer` on k and omega I assume 1.05.

**Before the first flow run** a hosted job builds all these meshes and an amendment gives their cells, largest angle and skewness. A mesh that is refused, or beyond 70 degrees or a skewness of 4, is replaced by the next larger `n_side` that is not, at most 2 more; if there is none, the run falls out and that is said. No mesh is exchanged after a flow run.

## The order, and what can end the item early

Hosted, `ubuntu-24.04`, four threads, at most two jobs at a time, on a gate branch deleted at the end.

| Stage | Runs | Job hours | By the clock | What it answers | What can end here |
|---|---|---|---|---|---|
| 0 | build, suite tests, meshes, mutations | 1 | 0.6 | the meshes | |
| 1 | Y40 and R, then Y28 and Y20 | 10.1 | 5.3 | (c), first half | **stage 4 falls away if the cells across the passage alone still miss the limits** |
| 2 | G, W, C3 | 5.0 | 3 | (a) | |
| 3 | RL, YL, RK, YK | 7.9 | 4 | (b) | |
| 4 | P0, P2 | 9 or 12 | 8 to 11 | (c), second half | |

**Sum**: 24 job hours without stage 4, 33 to 36 with it. If every run went to 6000 iterations: about 45, and up to 24 more for stage 4. (d) comes from the same runs.

The question that can end most of the work stands first: stage 1 costs 10 hours and can answer (c) with no. Stages 2 and 3 are still made then, because (a) and (b) ask for a cause and not for a mesh. If R misses its row R0, everything stops and I report.

## Definitions

- **Index**: the grid convergence index of ADR 1423, ratio 1.414. The real ratios of 14, 20, 28, 40 are 1.43, 1.40, 1.43.
- **Index across the passage** on Y28 from R, Y20, Y28 and on Y40 from Y20, Y28, Y40: the same formula with only `n_side` refined. It measures the error of that direction and says nothing about the others.
- **Limits, unchanged**: 3 % for total rise and torque (G1), 2.08 Pa for the static rise (G2). G1 of ADR 1423 also asks this of the efficiency; the lead asks for three quantities, so the efficiency is stated beside them with the same limit and decides nothing.
- **n\***, the `n_side` that is enough: the smaller of 28 and 40 whose index across the passage is at most **half** of each limit, since the other directions need room too. If neither is, but Y40 meets the full limits, 40. If Y40 misses one of them: **there is none**, and stage 4 falls away.
- **The family around n\***: P1 is Y28 or Y40. P0 and P2 have the counts, first cell and growth of N1 and N3 of ADR 1423, with `n_side` 20 and 40 for n\* 28 (46945 and 382776 cells), 28 and 57 for n\* 40 (63185 and 523196).
- **The cell count registered: 700 000.** `n_side` 56 as n\* would need a P2 with 79 rows and 704 916 cells; so 40 is the largest n\* that fits.
- **The smallest mesh that is enough**, (c): G1 and G2 for the three quantities on P2 from P0, P1, P2. If they are met, a coarser mesh of the family counts as enough if its distance to P2 plus the index on P2 stays within the limits; the smallest such mesh is the answer. If they are missed: **none of the registered meshes with up to 700 000 cells is enough.** That says nothing about counts that were not tried.
- **Share** of a run in the step across the passage: its change against R over that of Y20, for the total rise; torque and static rise are stated beside it.
- **The answer to (a)**, by the total rise: G at least one half: **the grading** carries the step; at most one quarter: **the number of cells**; between: both. The wall distance is a **cause of its own** if W reaches at least one quarter of the step from R to N3 (1.67 Pa). `n_core` matters if C3 reaches at least one quarter of the step from R to Y20.
- **The answer to (b)**: `1 - (YL - RL)/(Y20 - R)`, the part of the step that goes when `tvd_minmod` is replaced; the same with YK and RK for the scheme of k and omega. At least one half: the step belongs mainly to that scheme; at most one quarter: it does not. Also stated: the difference of the schemes on each mesh, and the remainder of the false torque (ADR 1423, addendum 4).
- **Another flow**: mean radius of the flow through the planes 5 mm behind the blade and 5 mm before the outlet, by the cut of ADR 1501, amendment 2. If it moves by more than 2 mm between two runs, their difference is called a change of flow and enters no index and no share. 2 mm is between the 0.7 mm and the 3.3 mm that ADR 1501 found on the plane at 45 mm within one flow and between its two.
- **Iterations to rest** as in ADR 1470: the first iteration after which torque and static rise stay within 0.5 % until the end (static rise: of 69.32 Pa).
- **Cost**, (d): seconds per iteration, processor, time to build case and mesh, iterations to rest and job hours of every run; for the mesh of (c), the hours for one operating point. If there is none, the hours of P2 or, without stage 4, of Y40.
- A run that does not settle in 6000 iterations gets its mean, range and period and enters no index and no share.

## Checks

`crates/rcfd-api/tests/fan_across_passage_f1412.rs`; what is needed of the harness of ADR 1423 is repeated there, and that file is not edited.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| R0 | R against N2 of ADR 1423: torque; total rise; static rise | `<= 0.16 %`; `<= 0.64 %`; `<= 0.27` Pa | ADR 1470, F1: the construction alone | 0.01 %; 0.02 %; 0.01 Pa | 16 | solution verification |
| S1 | every run: settled or not, the four values, false torque and its parts, y+, mean radius of the flow | stated for all | the lead's (a) to (d) | all settle | none | solution verification |
| N1 | (a): shares of G, W and C3, and the answer by the definition | stated | the lead's (a) | G 0.4; W 0.15; C3 0.05 | none | solution verification |
| B1 | (b): the two parts by the definition | stated | the lead's (b) | 0.3; 0.1 | none | solution verification |
| C1 | (c), first half: index across the passage on Y28 and Y40, and n\* | `<= 1.5 %`, `<= 1.04` Pa; else on Y40 `<= 3 %`, `<= 2.08` Pa; else none | half of G1 and G2; G1 and G2 | on Y40 1.5 %, 0.8 Pa | 1 to 2 | solution verification |
| C2 | (c), second half: total rise, torque and static rise on P2 | `<= 3 %`; `<= 3 %`; `<= 2.08` Pa | G1 and G2 of ADR 1423 | 4 %; 3 %; 2 Pa | none | solution verification |
| D1 | (d): the cost by the definition | stated | the lead's (d) | the hours above | none | solution verification |
| A1 | mass balance; efficiency of every settled run | `<= 1e-3`; above 0, at most 1 | ADR 1381, A2 and A3 | 1e-9; 0.8 | 1e6; 0.2 | solution verification |
| P1 | every case is accepted, survives a round trip and differs from R in the keys of its row and the title, and in nothing else; R differs from N2 in the construction only | as said | "one change at a time" | as said | exact | code verification |
| P2 | cells, largest angle and skewness of every mesh | those of the amendment; `<= 70` degrees; `<= 4` | the build job; SV101, SV102 | 56; 3 | 14 degrees; 1 | code verification |
| P3 | the heights by hand: W keeps the stack within 1e-3 and the number of free cells in all three directions; G keeps counts and first cell | as said | the table above | 1e-5 | 100 | code verification |
| P4 | on made-up numbers: n\* in its four outcomes, the answers to (a) and (b), each bound just inside and just outside; a change of flow enters no index; the index on the NASA example of ADR 1423 | as said; 1.786170, 0.103083 % | negative controls of N1, B1, C1, C2 | as said | exact | code verification |
| P5 | the criterion, the stop at 3000 and the iterations to rest on made-up series | as said | negative controls of S1 | as said | exact | code verification |

P1, P3, P4, P5 and the parts of P2 below 105000 cells stay in the suite; the larger meshes and the flow runs are ignored tests, chosen by the environment.

**Mutations** (hosted, on a copy): MU1 W keeps 14 rows across the passage, P3 must fail (committed); MU2 n\* is chosen by the full limit and not by half of it, P4 must fail; MU3 a run that has not settled enters the index, P4 must fail; MU4 the scheme of k and omega stays `upwind` in YK, P1 must fail.

## What I expect

The step from Y20 to Y40 falls clearly, because the jump of the free rows is gone by Y28: 60 % that there is an n\*, and then 40. The grading carries about 40 % of the step, the wall about a sixth of the step to N3. That the family then meets G1: 35 %, because the cells along the flow alone gave +1.1 % on N2 and the wall drifts too. So I expect "none within 700 000 cells" with about 80 %, and as the more useful result the cause.

## Decision rule

**Done** if (a) to (d) are answered by the definitions, R0, A1 and P1 to P5 are met, and `docs/fan-flow.md` carries the result. "None" is an answer. Every run of stages 0 to 3 has to be made; a run that does not settle, or a change of flow, is a result, and the question it leaves open is named: if that is (a), (b) or (c), the item is **partial**. No limit is moved.

One amendment is allowed before stage 4 and only then: if (a) names the grading, the family may take a larger growth on all three meshes, by a rule that uses no result of stage 4. It is committed before P0 and P2.

## Not covered

Validation; another flow, fan or outlet; a changed default mesh recipe, which would be a question to the maintainer with the list of tests it moves; the other directions one at a time (ADR 1423, step 3); limited schemes at the turned periodic faces, whose limiter works on the components of the velocity in fixed axes and may see the seam (rule SV304); the error of the turbulence model; runs in time.

## Open questions

None now. The one question in the size line is the recipe, if (c) finds a mesh.

## Amendment 1 (2026-12-24, before any code was committed and before any run): the lead's order, parts of a run, one check more

1. **The lead's word.** Stages 0 and 1 start when batch 20 has landed and the lead says so. **After stage 1 I stop and report**, before stages 2 and 3, because the item may then end with another question than the registered one. The decision rule stays: if stages 2 and 3 are not made, (a) and (b) are open and the item is partial, unless the lead changes the item.
2. **Every run saves its state**, its table and restart file, every 500 iterations and at its end. A later part reads both and goes on; the criterion sees one table. A settled run can also be made longer that way, instead of being made again.
3. One check more, since the reader of the flow behind the blade is written out again here:

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| P6 | the cut with a plane on the mesh P0 for n\* 28, 5 mm behind the blade and 5 mm before the outlet: its area against the annulus; the mean radius of a uniform flow against `2/3 (b^3 - a^3)/(b^2 - a^2)`; a flow that falls with the radius has a smaller one | `<= 2 %`; `<= 1 %`; smaller by more than 1 mm | ADR 1501, W4; closed form; as said | 0.05 %; 0.2 %; 4 mm | 40; 5; 4 | code verification |

P6 stays in the suite. The hosted job also reads the answers to (a), (b) and (c) from the result files with the rules that P4 tests, so that no answer is worked out by hand.

## Amendment 2 (2026-12-25, before any run and any test of this item was started): the number, the base, and what the roadmap asks beyond the plan

1. **Number and base.** This ADR was registered on 2026-12-24 as ADR 1524 on the local branch `f1412-fan-across-passage` (9298a07a3) and never pushed. It now has the number 1535, on the branch `f1412-fan-cells-across` from `origin/main` 34ac1badb; only the number is different above. Since the old base `crates/rcfd-fv/src/simple.rs` has an option of ADR 1506 that is off here. R0 would show a change.
2. **What the roadmap entry of F-1412 asks and the plan above does not make.** The entry on main wants `n_side` raised up to four times its count, `n_core` and the wall each in two steps, and the place in the passage where the flow changes. So these are added, all against R, with the same case, length and criterion:

| Run | Changed against R | Cells | Job hours to 3000 | to 6000 |
|---|---|---|---|---|
| **Y56** | `n_side` 56, four times that of R; the steps 14, 20, 28, 40, 56 have the ratios 1.43, 1.40, 1.43, 1.40 | 253716 | 5.1 | 8.9 |
| **C4** | `n_core` 4 | 78012 | 1.6 | 2.7 |
| **W2** | the wall layers alone, a second step: first cell 2.5e-5, half that of R, 6 layers with growth 1.2310, so that the stack stays 0.2684 mm; `n_side` 16, `n_span` 34, `n_gap` 16, so that the number of free cells stays | 102144 | 2.0 | 3.6 |

They belong to **stage 2**, which so costs 13.7 job hours in place of 5.0; the sum without stage 4 is 33. Stage 1 stays as it is, and so does the stop after it. Y56 needs a second part if it does not settle by 3000.

3. **No limit and no definition above changes.** Y56 does not enter n\*, whose cap of 700 000 cells rules it out. Added definitions:
   - **Steps below 1 %**: for every step of the row R, Y20, Y28, Y40, Y56 the change of total rise and torque relative to the finer mesh. Named is the first `n_side` from which both stay below 1 % in every later step, itself included, or it is said that there is none.
   - C4 and W2 answer by the same bounds as C3 and W: at least one quarter of the step from R to Y20, and of the step from R to N3. If the two steps of one key disagree, the larger one decides and both are stated.
   - **Where the flow changes**: in the plane 5 mm behind the blade ten rings of equal width between hub and casing, with the area mean of the axial and of the absolute tangential velocity of the cut cells, by their centroid; and the torque of the blade in the same ten rings, by the centres of its faces, with the pressures and viscosities of the reported moment. Stated as differences to R; named are the rings with the largest change of each. One plane and ten rings; no statement about the flow between the blades.
4. **One check more**, and one in the runs:

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| P7 | on the mesh P0 for n\* 28: the ring areas add up to the area of the cut; a flow that turns with the rotor and has an axial speed equal to its radius gives each ring `omega` times its own mean radius, and that radius lies inside the ring; the ring torques of a made-up wall pressure are those of a sum over the faces by hand, and with a made-up viscosity they add up to the moment of the whole blade | `1e-12`; `1e-12` relative; as said; `1e-10` relative; `1e-10` relative | identities | 1e-15; 1e-15; 1e-13; 1e-13 | 1e2 or more | code verification |
| P8 | in every flow run the ring torques add up to the reported moment of the blade | `<= 1e-9` relative | identity | 1e-13 | 1e4 | code verification |

P1 to P3 cover the three new meshes too (W2 like W; the first free row is 0.88 times as high as that of R with W and 0.84 times with W2). P7 stays in the suite.

## Amendment 3 (2026-12-25, after the first hosted run of stage 0, before any flow run): the made-up pressure of P7 was defective

Run 51700051098, build job: P1 to P6 passed and P7 failed in its last clause; the mutation job caught MU1 to MU4. The large meshes and the short run in two parts were not reached. The rings and the whole differed by 5.2e-18 of 3.6e-3 N m, which is 1.5e-15 relative. The clause measures against the torque of the made-up pressure, though, and that pressure ran along the axis only: such a pressure has no moment about the axis on a closed blade, so the scale was close to zero. The clause with a sum by hand was as empty for the same reason.

**P7 now takes a pressure that grows with the angle about the axis**, `900 theta`, whose moment is `900 rho` times the volume of the blade and cannot vanish; the test also asks that this moment is at least 1e-3 of the sum of the amounts over the faces. Quantities, limits and all other clauses stay. The test with the old pressure stays as an ignored record, `p7_with_a_pressure_along_the_axis_known_miss`.

## Amendment 4 (2026-12-25, before any flow run): the meshes as built, and P2 for n\* 40 is refused

Hosted, run 51701265647: P1 to P7 passed, MU1 to MU4 were caught by their tests, and the meshes are:

| Mesh | Cells | Largest angle [deg] | Skewness |
|---|---|---|---|
| R, G | 77316 | 54.24 | 1.520 |
| Y20 | 102516 | 54.24 | 1.520 |
| Y28 | 136116 | 54.24 | 1.520 |
| Y40 | 186516 | 54.24 | 1.520 |
| Y56 | 253716 | 56.19 | 2.720 |
| C3 | 77664 | 54.24 | 2.281 |
| C4 | 78012 | 54.24 | 3.042 |
| W | 89330 | 60.73 | 1.520 |
| W2 | 102144 | 65.96 | 1.520 |
| P0 for n\* 28 | 46945 | 56.99 | 1.031 |
| P0 for n\* 40 | 63185 | 56.99 | 1.154 |
| P2 for n\* 28 | 382776 | 54.88 | 2.081 |
| P2 for n\* 40, `n_side` 57 | refused | | |

All cells are those of the formula. The generator refuses P2 for n\* 40: "the cells of the layer at r = 0.02417 m stay folded with these counts". By the rule above the next larger `n_side` takes its place, 58 and then 59, with 531456 and 539716 cells by the formula. A second job builds both and an addition here says which one it is, before the first flow run. No other mesh is replaced.

The angle grows with thinner wall layers (54, 61, 66 degrees for R, W, W2). So a part of what W and W2 show may be the angle and not the wall distance; that is said with the result.

**Addition, 2026-12-25, still before any flow run** (run 51703498150): `n_side` 58 and 59 are refused too, with folded layers at r = 0.02417 and 0.03062 m. By the rule of the registration P2 for n\* 40 falls out. The short run in two parts of 20 and 10 iterations on R works: the parts join, P8 gives 3e-15 relative, and an iteration takes 0.58 s, 2.4 times as fast as estimated. It printed "R0 MISSED"; that is the reader at 30 iterations and no result.

## Amendment 5 (2026-12-25, before any flow run): a last try for P2 of n\* 40

Without that mesh the second half of (c) could not be answered if n\* is 40, which is the outcome I expect. So the rule is widened once, by the mesh alone and before any flow is known. In this order, the first mesh that is built with at most 70 degrees and a skewness of 4 is P2 for n\* 40:

1. `n_side` 56: 40 times 1.414 is 56.56, so 56 is as good a rounding as 57; 514936 cells by the formula;
2. `n_side` 57 with `n_nose` 7;
3. `n_side` 57 with `n_nose` 5. The generator's message names `n_nose`; the ratio asks for 5.66, so 7 and 5 stand beside the registered 6.

If all three are refused, P2 for n\* 40 stays out. If n\* is then 40, C2 cannot be made, the second half of (c) is open and the item is partial.

**Addition, 2026-12-25, still before any flow run** (run 51705150257): all three are refused, with folded layers at r = 0.02417, 0.03062 and 0.02417 m. P2 for n\* 40 stays out. So of the registered plan only a family around 28 can answer the second half of (c); if n\* is 40, that half stays open. Stage 1 takes the binary of this run (sha256 6583824760087da34befd5152ed21677582d88b5ceb783085aea5a2ec750913b).

## Addendum 1 (2026-12-25): stage 1, only `n_side` raised

Hosted run 51707921803, every run in its first part, all settled at 3000 iterations. **There is no n\*.**

| Run | Cells | Total rise [Pa] | Static rise [Pa] | Torque [N m] | Efficiency | False torque | Largest y+ | Flow radius behind the blade, before the outlet [mm] |
|---|---|---|---|---|---|---|---|---|
| R | 77316 | 50.702 | 11.341 | 0.0130109 | 0.8066 | 1.45 % | 5.37 | 43.38, 43.72 |
| Y20 | 102516 | 52.133 | 12.339 | 0.0132207 | 0.8162 | 1.27 % | 5.38 | 43.39, 43.76 |
| Y28 | 136116 | 53.371 | 13.139 | 0.0134303 | 0.8225 | 1.18 % | 5.39 | 43.40, 43.78 |
| Y40 | 186516 | 54.179 | 13.616 | 0.0135698 | 0.8264 | 1.14 % | 5.39 | 43.41, 43.78 |

Angles and skewness are in amendment 4. The flow radius moves by at most 0.07 mm: the flow is the same one in all four.

| Id | Result | Limit | Verdict |
|---|---|---|---|
| R0 | torque 4.7e-6, total rise 5.2e-6 relative, static rise below 0.001 Pa off N2 | 0.16 %; 0.64 %; 0.27 Pa | met |
| C1 on Y28 | torque without a useful bound (the steps are equal), total rise 18 %, static rise 4.07 Pa | 1.5 %; 1.5 %; 1.04 Pa | missed |
| C1 on Y40 | torque 2.55 %, **total rise 3.52 %**, static rise 0.88 Pa | 3 %; 3 %; 2.08 Pa | **missed by the total rise** |
| A1 | mass balance at most 9e-13; efficiency 0.81 to 0.83 | `1e-3`; 0 to 1 | met |
| P1 to P7 | runs 51701265647 and 51705150257; MU1 to MU4 caught | as registered | met |
| P2 | all meshes but P2 for n\* 40, refused six times (amendments 4 and 5) | as registered | met but for that mesh |
| P8 | at most 2.2e-15 | 1e-9 | met |

- **Steps**, relative to the finer mesh: total rise 2.7, 2.3, 1.5 %; torque 1.6, 1.6, 1.0 %. None is below 1 %.
- **Size**: `n_side` alone, 14 to 40, raises the total rise by 3.48 Pa. Everything refined from N2 to N4, 618552 cells, raised it by 3.19 Pa. So this direction carries the drift, and N4 with its 28 rows was too coarse in it.
- **Where**, R to Y40 in the plane 5 mm behind the blade and on the blade:

| Ring from the hub | Mean radius [mm] | Axial velocity [m/s] | Tangential velocity [m/s] | Torque of the blades [1e-4 N m] | Share |
|---|---|---|---|---|---|
| 1 | 23.3 | -0.16 | +0.06 | +0.03 | 0 % |
| 2 | 27.4 | -0.25 | +0.04 | +0.09 | 2 % |
| 3 | 30.9 | +0.03 | -0.01 | +0.11 | 2 % |
| 4 | 34.8 | -0.06 | +0.16 | +0.35 | 6 % |
| 5 | 38.4 | +0.06 | +0.07 | +0.24 | 4 % |
| 6 | 42.2 | +0.04 | +0.16 | +0.66 | 12 % |
| 7 | 45.9 | +0.06 | +0.25 | +0.43 | 8 % |
| 8 | 49.5 | +0.21 | +0.21 | +1.21 | 22 % |
| 9 | 53.3 | +0.25 | +0.45 | +0.98 | 17 % |
| 10 | 56.8 | -0.37 | -0.16 | +1.52 | 27 % |

The largest changes of axial velocity and torque are in the ring at the casing, that of the tangential velocity in the one below it. The outer three rings carry 66 % of the change of torque.

- **Cost**: iterations 0.47, 0.64, 0.90, 1.15 s for R, Y20, Y28, Y40, on four different processors, so not a scaling; case and mesh 8, 16, 28, 75 s. Job time without mesh 29, 43, 56, 74 min. Torque and static rise are at rest after 30 to 40 iterations of the second scheme; the other 2960 are the criterion.

**By the definitions**: without an n\* stage 4 falls away, and the first half of (c) is: none of 28 and 40 is enough. The answer of (c) is then **none of the registered meshes with up to 700 000 cells is enough**. The miss is 3.52 against 3 %, in one of three quantities. It is a miss.

**Expectations**: an n\* of 40 at 60 %: wrong. "The step falls clearly from Y20 to Y40": wrong; from Y20 to Y28 the torque step does not fall at all, although the jump of the free rows is almost gone by then (growth 1.14). That speaks for the number of cells and against the grading; G decides.

**Stop here by amendment 1.** (a), (b) and the runs of amendment 2 are open until the lead's word.

## Amendment 6 (2026-12-25, after stage 1 and before any run of stages 2 and 3): the lead's word, and what is read from Y56 and the rings

The lead: stages 2 and 3 as registered, with amendment 2. "No n\* up to 40" stands as the answer to the first half of (c), and the cap of 700 000 cells is not raised. The runs take the binary of stage 1. Two readings are added; they have no limit, change no verdict, and the first is material for a new item and not a result of this one.

1. **If a step of total rise or torque from 40 to 56 is still 1 % or more, or the index on Y56 misses a full limit**, an estimate for infinitely many cells across the passage, all other counts as in R: for each quantity `f56 + (f56 - f40) / (1.414^p - 1)` with the observed order `p` of Y28, Y40, Y56, not above 2. Its uncertainty is the larger of the index on Y56 and the distance to the same estimate from Y20, Y28, Y40. If the steps do not fall, there is no estimate. The `n_side` at which the index would be 3 % (2.08 Pa), and half of it, follows from `index ~ n_side^-p`.
2. **Would more cells near the tip alone do?** The rings are read for R to the finest of the row. For every ring: the change of the blade torque, and of the angular momentum that leaves in the plane 5 mm behind the blade, `rho omega r c_theta w A` summed over the ring from its means. The part of the inner seven rings in the change of the torque, relative to the whole torque of the finest mesh, is what stays wrong if only the outer three rings (r above 48 mm) are refined: at most 1.5 %, half of the limit: the tip alone would do; at most 3 %: only with nothing left for the other directions; more: no. The part is scaled up to the estimate of point 1 if there is one. This takes the rings as independent, which they are not: the flow can move between them. So the answer is an estimate; the proof would be a mesh with cells near the tip alone, which the generator cannot make, since `n_side` holds for the whole span.

## Addendum 2 (2026-12-25): stages 2 and 3

Hosted run 51731973356, with the binary of stage 1. Eight of the ten runs settled at 3000 iterations; the two with `tvd_van_leer` for k and omega diverged.

| Run | Changed against R | Total rise [Pa] | Static rise [Pa] | Torque [N m] | Efficiency | False torque | Largest y+ | Flow radius behind the blade, before the outlet [mm] |
|---|---|---|---|---|---|---|---|---|
| R | | 50.702 | 11.341 | 0.0130109 | 0.8066 | 1.45 % | 5.37 | 43.38, 43.72 |
| Y56 | `n_side` 56 | 54.474 | 13.786 | 0.0136137 | 0.8282 | 1.11 % | 5.39 | 43.44, 43.76 |
| G | `growth` 1.4 | 50.669 | 11.311 | 0.0130060 | 0.8064 | 1.43 % | 5.01 | 43.40, 43.76 |
| W | wall, first step | 50.658 | 11.332 | 0.0130010 | 0.8065 | 1.49 % | 4.32 | 43.39, 43.72 |
| W2 | wall, second step | 50.575 | 11.282 | 0.0129828 | 0.8063 | 1.49 % | 3.26 | 43.40, 43.73 |
| C3 | `n_core` 3 | 50.561 | 11.220 | 0.0129946 | 0.8053 | 1.46 % | 5.35 | 43.36, 43.71 |
| C4 | `n_core` 4 | 50.537 | 11.210 | 0.0129908 | 0.8052 | 1.45 % | 5.37 | 43.37, 43.71 |
| RL | `linear_upwind`, limited | 50.916 | 11.284 | 0.0129211 | 0.8156 | 0.78 % | 5.25 | 43.33, 43.70 |
| YL | the same on Y20 | 52.634 | 12.308 | 0.0132216 | 0.8240 | 0.80 % | 5.26 | 43.39, 43.73 |
| RK | `tvd_van_leer` for k and omega | diverged at 17 | | | | | | |
| YK | the same on Y20 | diverged at 15 | | | | | | |

| Id | Result | Verdict |
|---|---|---|
| N1, (a) | share of the step from R to Y20 in total rise: G -0.02, C3 -0.10, C4 -0.12; share of the step from R to N3: W -0.03, W2 -0.08 | stated: **the number of cells across the passage carries the step**; the grading, the wall distance and `n_core` are no causes |
| B1, (b), `tvd_minmod` | part of the step that goes with `linear_upwind`: -0.20 in total rise, -0.43 in torque, -0.03 in static rise | stated: **not the scheme**; with `linear_upwind` the step is larger |
| B1, (b), k and omega | no part, both runs diverged | **open** |
| C1, C2, (c) | no n\*; stage 4 not made | **none of the registered meshes with up to 700 000 cells is enough** |
| A1 | settled runs: mass balance at most 2.5e-12; efficiency 0.80 to 0.83 | met |
| P8 | at most 3e-15 in every run | met |
| D1, (d) | job time with mesh and start: R 29, Y20 43, Y28 57, Y40 76, Y56 95 min; the others 30 to 51 min; all 14 runs 9.7 job hours | stated |

- **The climb ends across the passage.** The step from 40 to 56 is 0.54 % in total rise and 0.32 % in torque; 56 is the first count from which both stay below 1 %. The index across the passage on Y56 is 0.68 % in total rise, 0.40 % in torque and 0.21 Pa in static rise. By amendment 2 Y56 does not enter n\*, so (c) stands. By amendment 6 no estimate for infinitely many cells is made, since neither of its conditions holds. The observed order, 2.9 to 3.3, is above that of the scheme and was cut to 2 as registered; the index is therefore no sharp bound.
- **What this does not say**: that a fan with `n_side` 56 is independent of the mesh. The other directions stay at the counts of N2, where cells along the flow alone gave +0.54 Pa (ADR 1423).
- From R to Y56 the total rise climbs by 3.77 Pa or 7.4 %, the torque by 4.6 %, the static rise by 2.44 Pa. Y28 has 71 % of the climb in total rise with 1.8 times the cells of R, Y40 has 92 % with 2.4 times.
- W and W2 have larger angles than R (61 and 66 against 54 degrees). Both effects together are below 0.13 Pa, unless they cancel.

**Would more cells near the tip alone do?** From the change R to Y56:

| Ring from the hub | Mean radius [mm] | Axial velocity [m/s] | Tangential velocity [m/s] | Torque of the blades [1e-4 N m] | Share |
|---|---|---|---|---|---|
| 1 | 23.3 | -0.19 | +0.14 | +0.03 | 1 % |
| 2 | 27.4 | -0.29 | +0.15 | +0.11 | 2 % |
| 3 | 30.9 | -0.03 | +0.04 | +0.12 | 2 % |
| 4 | 34.8 | -0.09 | +0.09 | +0.38 | 6 % |
| 5 | 38.4 | +0.09 | +0.04 | +0.26 | 4 % |
| 6 | 42.2 | +0.02 | +0.21 | +0.73 | 12 % |
| 7 | 45.9 | +0.12 | +0.16 | +0.47 | 8 % |
| 8 | 49.5 | +0.23 | +0.24 | +1.33 | 22 % |
| 9 | 53.3 | +0.26 | +0.52 | +1.06 | 17 % |
| 10 | 56.8 | -0.39 | -0.19 | +1.57 | 26 % |

The outer three rings carry 65 % of the change. The inner seven carry 2.10e-4 N m, 1.54 % of the torque: just above the 1.5 % of amendment 6, so the answer is **only with nothing left for the other directions**, an estimate. If the total rise is divided like the torque, about 1.3 Pa or 2.4 % of it would stay wrong. The reading of the angular momentum by ring is of no use: the cut cells are given to rings by their centres, and the areas of the rings differ by up to 23 % between the meshes. The torque rings have the same weakness to a smaller degree; it was not measured.

**The divergence with `tvd_van_leer`** starts within ten iterations of the settled `upwind` field, on both meshes, and ends at speeds beyond ten times that of the tip. The cause was not looked for. F-1340 found a runaway of omega with `linear_upwind` for k and omega on another case; whether this is the same is not known. Each registered run is made once, so nothing was repeated.

**Expectations**: G 0.4, W 0.15, C3 0.05 as shares: wrong, all are zero or slightly negative. The scheme's part 0.3: wrong. All runs settle: wrong for two.

Size (agent), actual: partial; 0; 0; 1; about 120000. The last value is an estimate.

**Decision by the rule: partial.** (a), (c) and (d) are answered, R0, A1 and P1 to P8 are met but for the refused mesh of amendments 4 and 5. (b) is open for the scheme of k and omega. F-1344 stays partial: no mesh was shown to meet G1 and G2 in all directions.

### For the lead: roadmap entries

`docs/roadmap/proposals/1535-F-1412.json` with two follow-ups; the text for F-1344 stands here only.

> ADR 1535, 2026-12-25, partial: the default 120 mm fan depends on the number of cells across its passage and not on their grading, the wall distance or n_core. n_side 14, 20, 28, 40, 56 alone: total rise 50.70, 52.13, 53.37, 54.18, 54.47 Pa, torque 0.01301, 0.01322, 0.01343, 0.01357, 0.01361 N m. No n_side up to 40 keeps the limits (3.52 against 3 percent in total rise), so none of the registered meshes up to 700000 cells is enough; at 56 the steps fall below 1 percent. linear_upwind makes the step larger, not smaller. 29 to 95 minutes per run hosted.

> Gap: What the convection scheme of k and omega contributes is open: with tvd_van_leer both runs diverge within 17 iterations. No family of meshes was run around a sufficient n_side: the generator refuses the finest one around 40, and 56 with the other directions refined was beyond the registered cap of 700000 cells.

For F-1344, status partial, in place of its gap:

> Gap: No mesh is shown to keep the limits (3 percent, 2.08 Pa) in all directions. ADR 1535 confirms the cause: the number of cells across the passage. With n_side 56 on the second mesh that direction alone is down to an index of 0.7 percent in total rise and 0.4 percent in torque; along the flow and the span the counts have not been refined there. The false part of the torque misses 2 percent on the coarsest mesh.

## Open questions for the maintainer

None now. Whether the recipe of the default fan gets a larger `n_side` is a question for the time when one of the follow-ups has a mesh; no default is changed here.
