# ADR 1423: F-1344 registration: a pressure rise of the 120 mm fan that does not depend on the mesh

Status: **REGISTERED 2026-12-23, written before any code of F-1344 and before any of its runs. Nothing runs before the lead has read it.** No mesh was probed for it; the meshes are those of ADR 1417. Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief `docs/adr/briefs/f1344-fan-mesh-independence.md` ([the brief](briefs/f1344-fan-mesh-independence.md)) under `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1344-fan-mesh-independence` at cb6afd6d5. Scratch folder `E:/projects/cfd/w49i-work/f1344-fan-mesh-independence-scratch`.

Size (agent): done; 0; 7; 1; 250000

**No validation.** No measured data of this fan exist. This item changes no solver code, no default, no shipped case and no recorded number.

## What is known

[ADR 1397](1397-f1324-registration-convection-scheme-of-the-computer-fan.md), `ComputerFan::default()`, 0.065025 m^3/s, 3000 rpm, `tvd_minmod`, one uniform outlet pressure:

| Mesh | Cells | Angle | Total rise [Pa] | Static rise [Pa] | Wall torque [N m] | Efficiency |
|---|---|---|---|---|---|---|
| C | 36675 | 66.4 | 50.13 | 7.04 | 0.013243 | 0.784 |
| M | 102420 | 67.4 | 49.73 | 7.30 | 0.012978 | 0.793 |
| F | 287438 | 70.8 | 51.11 | 8.59 | 0.013085 | 0.808 |

The index on F was 8.2 % for the total rise, 2.5 % for the torque and 5.7 % for the efficiency, because the values turn back or their differences grow. Halving the wall cell of M gave all of the change of the torque from M to F, 40 % of that of the total rise and 15 % of that of the efficiency. F is above 70 degrees. The outlet: with `upwind`, `radial_equilibrium_outlet` raised the static rise by 3.65 Pa and left total rise and torque within 1 %; with `tvd_minmod` this was not run.

From [ADR 1417](1417-f1319-registration-counts-for-the-offset-seam-fan-passage.md): the family S1, S2, S3 has fewer cells along the chord (30 in place of 40 on the middle mesh) and stays below 70 degrees. No flow was run on it.

## Meshes

`c_grid`, `c_grid_construction = "offset_seam"`, growth 1.2. Counts: `n_up`, `n_chord`, `n_down`, `n_side`, `n_nose`, `n_core`, `n_span`, `n_gap`, `n_bl`.

| Mesh | Counts | First cell [m] | Cells | Angle | Skewness |
|---|---|---|---|---|---|
| S1 | 10, 21, 14, 10, 3, 1, 21, 8, 3 | 7.07e-5 | 28617 | 62.8 | 1.04 |
| S2 | 14, 30, 20, 14, 4, 2, 30, 12, 4 | 5e-5 | 83364 | 66.0 | 1.52 |
| S3 | 20, 42, 28, 20, 6, 3, 42, 17, 6 | 3.54e-5 | 233624 | 69.6 | 2.08 |
| S4 | S2 times 2, first cell 2.5e-5: 28, 60, 40, 28, 8, 4, 60, 24, 8 | 2.5e-5 | about 0.65 million | **not known** | |

Ratio in length 1.414. **S4 is conditional**: it runs only if F-1347 gives a way to build it at or below 70 degrees, with S1 to S3 built in the same way. If that way changes S1 to S3, they are run again with it and only that family counts for G1. By ADR 1417 the angle grows with refinement, so S4 without F-1347 is expected above 70 and does not run.

## The case

That of ADR 1397, arm T (`simplec`, default relaxation, `tvd_minmod`, k-omega SST with `upwind` for k and omega, uniform axial inflow in the absolute frame), with one change, the outlet of [the page on fan flow](../fan-flow.md): `radial_equilibrium_outlet`, `radial_reference = "area_average"`, `bc_pressure = 0`, `radial_frame_rate` that of the frame.

**Start**: `upwind` on the same mesh until both residuals are below 1e-9 or for 1000 iterations, then T from the restart file.
**Length of T**: it stops at 3000 iterations if it is settled then, else at 6000, or below 1e-9, or when the job has used 330 minutes. A run that the time cuts before it is settled is continued once from its restart file. Each run is made once.

## The runs and what they cost

Hosted, `ubuntu-24.04`, four threads, at most four jobs at a time, on `gate/f1344-fan-mesh`, deleted afterwards. The repository is public, so the runners cost no money; the cost is runner time. Seconds per iteration are scaled by cells from ADR 1397 (T: 0.47 on C, 1.44 on M, 4.4 on F; `upwind` 0.45, 1.4 to 1.75, 4.3 to 5.4).

| Step | Job | Cells | s per iteration, T | Time of the job, T to 3000 | if T goes to 6000 | When |
|---|---|---|---|---|---|---|
| 0 | build, suite tests, 20 iterations; mutations | | | 0.3 h and 0.3 h | | always |
| 1 | S1 | 28617 | 0.37 | 0.4 h | 0.7 h | always |
| 1 | S2 | 83364 | 1.2 | 1.4 h | 2.4 h | always |
| 1 | S3 | 233624 | 3.6 | 4.2 h | 7.2 h, two jobs | always |
| 1 | M-outlet: mesh M of ADR 1397, T, this outlet | 102420 | 1.45 | 1.6 h | 2.9 h | always |
| 2 | S4 | 650000 | 10 to 11 | 12 h, three jobs one after the other | 20 h, four jobs | F-1347 gives it |
| 3 | X, Y, Z: S2 refined in one direction | about 118000 each | 1.7 | 1.9 h each | 3.3 h each | G1 is missed |

**Sum**: step 1 about 7.6 runner hours, 4.5 hours elapsed (at most 13 and 7.5). Step 2 adds 12 to 20, step 3 adds 6 to 10. Memory: F of ADR 1397 ran on the 16 GB of a runner; S4 has 2.3 times its cells and is expected to need below 6 GB.
A job ends at 360 minutes; that is why S4 is cut into parts, each starting from the restart file of the one before. For S4 this is part of the plan and does not count as the one continuation.

**Step 3, one change each on S2:** the counts of one direction as in S3, all else, the first cell too, as in S2.

| Run | Changed |
|---|---|
| X, along the flow | `n_up` 20, `n_chord` 42, `n_down` 28, `n_nose` 6 |
| Y, across the passage | `n_side` 20, `n_core` 3 |
| Z, along the span | `n_span` 42, `n_gap` 17 |

The wall cells are not among them: ADR 1397 measured them on M (row Y1). Whether X, Y and Z stay below 70 degrees is not known; ADR 1417 warns of one count that is too small beside the others. Their angles are found from the meshes before step 3. One above 70 runs all the same and is marked; one that the generator refuses is reported as missing.

## Definitions

Torque, balance torque, false part, total and static rise, efficiency, value of a run (mean over the last 1000 iterations) and **settled** as in ADR 1397; its scale of the static rise, 69.32 Pa, too. **Grid convergence index** by the rule of ADR 1397 with ratio 1.414: order `p` at most 2 and factor 1.25 where the three values run one way with falling differences; else factor 3 with order 2. It is taken on the finest three meshes of the family; with S4 the index on S3 is given beside it.

## Checks

`crates/rcfd-api/tests/fan_mesh_independence_f1344.rs`; what is needed of the harness of ADR 1397 is repeated there, and that file is not edited. "Row n" is the row of [the tolerance table](../process/tolerances.md).

| id / check | limit | source | estimate | margin | kind |
|---|---|---|---|---|---|
| C1 S1, S2, S3 settle (and S4 if it runs) | as defined | acceptance needs three values | yes | none | solution verification |
| G1 total rise, wall torque and efficiency run one way over the finest three meshes, and the index of each on the finest | `<= 3 %` | acceptance | 2 to 6 % for the total rise | none | solution verification |
| G2 the index of the static rise on the finest | `<= 2.08` Pa | 3 % of its scale 69.32 Pa, as ADR 1412 weighs the static rise; its own value is a small difference of large numbers | 1 to 4 Pa | none | solution verification |
| B1 false part of the torque on every mesh | `<= 2 %` | ADR 1397, B1 | 0.6 to 1.2 % | 1.6 | solution verification |
| O1 M-outlet against T on M of ADR 1397: change of static rise, total rise, torque, efficiency, backflow | stated | the error that ADR 1397, addendum 2, leaves open for this scheme | static +3 Pa, the rest below 1 % | none | solution verification |
| F1 S2 against M-outlet: what the cells along the chord do | stated | the two families differ in `n_chord` only | below 1.5 % | none | solution verification |
| K1 step 3: change of total rise and efficiency by X, Y and Z as shares of the change from S2 to S3; angle of each | stated for three; a direction is **named as the cause** if its share of the total rise is at least one half and the largest | acceptance ("the cause is named by runs with one change each") | Y or X | none | solution verification |
| A1 mass balance; efficiency of every settled run | `<= 1e-3`; above 0, at most 1 | ADR 1381, A2 and A3 | 1e-9; 0.8 | 1e6; 0.2 | solution verification |
| P1 every case is accepted, survives a round trip and differs from arm T of ADR 1397 in title, outlet and mesh counts and in nothing else; M-outlet in title and outlet only | as said | "one change" | as said | exact | code verification |
| P2 S1, S2 and S3 have the cells of ADR 1417 | 28617, 83364, 233624 | ADR 1417, addendum 1 | equal | exact | code verification |
| P3 S1, S2, S3 as built: largest angle, skewness | `<= 70` degrees, `<= 4` | acceptance; SV101, SV102 | 69.6; 2.1 | 0.4 degrees; 1.9 | code verification |
| P4 the index on the example of the NASA page as in ADR 1397; "one way" on made-up values that turn back and that run on | order 1.786170, index 0.103083 %; no, yes | row 7; negative control of G1 | equal | exact | code verification |
| P5 the criterion on the made-up series of ADR 1397, P3, and the stop at 3000 only for a settled run | as said | negative control of C1 | as said | exact | code verification |

P1, P4, P5 and the parts of P2 and P3 for S1 and S2 stay in the suite; S3 is built in the hosted job, since it takes more than a minute. The flow runs are one ignored test, chosen by the environment.

**Mutations** (hosted, on a copy): MU1 `radial_frame_rate` is left at 0, P1 must fail (committed); MU2 `n_chord` of S2 is 40, P2 must fail; MU3 "one way" ignores the sign, P4 must fail.

## What I expect

S1, S2 and S3 settle. The static rise is about 10 to 12 Pa. The torque meets G1. The total rise is the open one: I give it 40 % to meet 3 %. For it speaks that all angles are below 70 and that the outlet no longer works against the swirl; against it that S1 is very coarse, with 21 cells along the chord and one layer of `n_core`, and that a value which turns back anywhere fails G1 by its first half. If it fails, I expect the direction across the passage or along the flow.

## Decision rule

**Done** if C1, G1, G2, B1, A1 and P1 to P5 are met and O1 and F1 are stated. **Partial** otherwise. If G1 or G2 is missed, step 3 runs and the addendum says which direction is named by K1, or that none is; the item stays partial even then, because its title is not reached. If S4 runs, G1 and G2 are judged with it; the result of S1 to S3 is not withdrawn. No limit is moved, no mesh is exchanged after a run, and the finest mesh is not dropped if it spoils the index.

## Not covered

Validation; transition; another flow than 0.065025 m^3/s; `rom_reference` (F-1338); the length of the domain and a free room behind the fan (F-1339); frame, struts and inlet; the error of the turbulence model; another scheme than `tvd_minmod`, although on F it and `linear_upwind` with its limiter differ by 2.0 % in total rise.

## Open questions

None for the maintainer. For the lead, before step 1: whether the acceptance above is the one of the roadmap; and whether `linear_upwind` with `barth_jespersen` should run on S3 beside T (about 4.5 hours). Two schemes that agree on the finest mesh would be a second, independent sign that the number is right. I left it out because it was not asked for.

## Amendment 1 (2026-12-23, before any code and any run): the lead's answers

1. The acceptance is confirmed word for word as in the follow-up of ADR 1397.
2. **One more run, S3-L**: S3 with `convection = "linear_upwind"` and `linear_upwind_limiter = "barth_jespersen"` (arm L of ADR 1397), everything else as S3, also the start from `upwind` and the length. Cost: 4.9 s per iteration on F in ADR 1397, so about 4.0 s here: 4.5 hours to 3000 iterations; two jobs if it goes to 6000.
3. Order: M-outlet, S1 and S2 first; S3 and S3-L as runners come free. With the runs of F-1338 and F-1339 at most six long jobs at a time.

| id / check | limit | source | estimate | margin | kind |
|---|---|---|---|---|---|
| L1 S3-L against S3: difference of total rise, static rise, torque and efficiency; settled or not; false part of both | stated, no limit; **it decides nothing about done** | the lead's answer | total rise +2 %, static rise +1 Pa, torque +0.7 %, efficiency +1.3 %: as on F in ADR 1397 | none | solution verification |

What I expect: S3-L settles, and L lies above T by about what it did on F, since S3 is about as fine. A clearly smaller difference would say that part of that on F came from the angle or the outlet. Two schemes that agree on one mesh do not show that the mesh is fine enough; L is run on S3 only, so it has no index of its own. P1 is extended: S3-L differs from S3 in title, scheme and limiter only.

## Amendment 2 (2026-12-23): the family N1 to N4, refined evenly at the wall

**What was known when this was written.** The runs S1, S2, S3 and M-outlet had started and S1 had ended. I had looked at none of their results. I had seen the test of the harness in the build job: S1 after 20 iterations, which says nothing about the end of a run. The choice below comes from the heights of the wall layers and from the lead's answer.

**Why.** F-1347 (ADR 1422) gives `c_grid_construction = "offset_seam_refinable"`, whose angle does not grow with refinement, so S4 can be built. It changes the other three meshes as well; by the section "Meshes" they then run again and only the new family counts for G1. And my registration had a fault: with growth 1.2 on every mesh the stack of wall layers becomes higher as the mesh becomes finer, 0.257, 0.268, 0.352 and 0.412 mm on S1 to S4. The index assumes that all lengths of the mesh fall by one ratio. The new family takes the growth `1.2^(1/l)` with `l` the refinement against N2.

| Mesh | Counts as | First cell [m] | l | Growth | Height of the stack [mm] |
|---|---|---|---|---|---|
| N1 | S1 | 7.07e-5 | 0.7071 | 1.2942 | 0.281 |
| N2 | S2 | 5e-5 | 1 | 1.2 | 0.268 |
| N3 | S3 | 3.54e-5 | 1.4142 | 1.1376 | 0.300 |
| N4 | S4 | 2.5e-5 | 2 | 1.0954 | 0.281 |

What is left (12 % between the lowest and the highest) comes from `n_bl` 3, 4, 6, 8, where the ratio asks for 2.8, 4, 5.7, 8. The other counts are rounded in the same way.

**What changes**

1. N1 to N4 run when three things hold: the registered mesh rows of ADR 1422, its flow check on mesh M (limit 3 %), and the measured cells, angle and skewness of N1 to N4 with the committed generator, added here before the first run. If the flow check misses, nothing of the new family runs and I report to the lead with S1 to S3.
2. C1, G1, G2, B1, A1, P1, P2 and P3 are judged on N1 to N4, with the **same limits**. G1 and G2 are taken on N2, N3, N4; the index on N3 from N1, N2, N3 is given beside them. P2 has no source outside the generator for these meshes: its counts are the measured ones and it only guards that the runs use the meshes named here.
3. S1, S2, S3 and M-outlet are finished, kept and stated, with their own index and with the limitation at the wall. They decide nothing about done. O1 and F1 stay on them, as registered; S3-L stays on S3.
4. Step 3, if G1 or G2 is missed, refines N2 in one direction (NX, NY, NZ), with the counts of X, Y and Z, the new construction and growth 1.2; K1 compares with the change from N2 to N3.
5. One row more:

| id / check | limit | source | estimate | margin | kind |
|---|---|---|---|---|---|
| W1 N2 against S2, N3 against S3: total rise, static rise, torque, efficiency | stated | the two families differ in the construction and, on N3, in the growth | below 2 % | none | solution verification |

**Cost**: N1 to N3 about 6 runner hours, N4 about 12 in three jobs one after the other. With the other fan jobs of all agents at most six at a time.

**What I expect**: all four settle; the index of the torque and of the efficiency meets 3 %; for the total rise I give 55 %, more than the 40 % above, because the finest mesh is finer by one step and the wall is refined evenly.

## Amendment 3 (2026-12-23): N1 to N4 as measured, before any run of them

Built from the committed generator of F-1347 (`58749ef7d`, its code that of `b120b43ef`) with the growth of amendment 2 rounded to four decimals, on Windows. No flow result of any run of this ADR had been read, except the 20 iterations named in amendment 2.

| Mesh | Growth | Cells | Largest angle | Skewness |
|---|---|---|---|---|
| N1 | 1.2942 | 26645 | 56.99 | 1.031 |
| N2 | 1.2 | 77316 | 54.24 | 1.520 |
| N3 | 1.1376 | 217576 | 53.71 | 2.081 |
| N4 | 1.0954 | 618552 | 54.25 | 2.528 |
| NX | 1.2 | 119100 | 53.68 | 1.387 |
| NY | 1.2 | 102864 | 54.24 | 2.281 |
| NZ | 1.2 | 108619 | 54.24 | 1.520 |

All are within P3 (70 degrees, 4). P2 now asks for the cells of N1 to N4. The ratios of the length `(cells)^(1/3)` are 1.426, 1.412 and 1.417; the index keeps 1.414. The runs use the meshes of Linux, whose node positions are not bit-equal to these (ADR 1422); the build job prints its own angles and the addendum states them. N4 takes more than a minute and is measured in the hosted job, as N3.

## Addendum 1 (2026-12-23): M-outlet, S1, S2, S3 and S3-L, stated only

Hosted run 51384435043, `ubuntu-24.04`, four threads, harness of commit `56bfa025d`. By amendment 2 these runs decide nothing about done. N1 and N2 had ended when this was written and N3 and N4 were running; none of their results had been read. No measured data of this fan exist: nothing here is a validation.

All five settled at 3000 iterations; the ranges over the last 1000 are at most 1e-5. The mass balance is at most 7e-12 and no flow comes back through the outlet.

| Run | Cells | Angle (Linux) | Total rise [Pa] | Static rise [Pa] | Torque [N m] | Efficiency | False part | s per iteration |
|---|---|---|---|---|---|---|---|---|
| S1 | 28617 | 68.11 | 50.37 | 10.91 | 0.013229 | 0.7881 | 1.70 % | 0.36 |
| S2 | 83364 | 66.00 | 49.50 | 10.51 | 0.012905 | 0.7939 | 1.24 % | 1.23 |
| S3 | 233624 | 69.54 | 50.57 | 11.43 | 0.012973 | 0.8069 | 0.94 % | 3.80 |
| S3-L | 233624 | 69.54 | 51.58 | 11.91 | 0.013057 | 0.8177 | 0.69 % | 4.48 |
| M-outlet | 102420 | 67.39 | 49.97 | 10.90 | 0.012970 | 0.7975 | 0.99 % | 1.41 |

S1 has 68.11 degrees here and 62.84 on Windows (section "Meshes"): a fault of `offset_seam` that ADR 1422, amendment 1, explains.

**Index on S3 from S1, S2, S3** (ratio 1.414). No quantity runs one way with falling differences, so factor 3 and order 2 hold for all:

| Quantity | S1 to S2 | S2 to S3 | Course | Index on S3 | Limit of G1, G2 |
|---|---|---|---|---|---|
| Total rise | -0.87 Pa | +1.07 Pa | turns back | 6.4 % | 3 % |
| Wall torque | -2.5 % | +0.5 % | turns back | 1.6 % | 3 % |
| Efficiency | +0.0058 | +0.0130 | one way, differences grow | 4.8 % | 3 % |
| Static rise | -0.40 Pa | +0.91 Pa | turns back | 2.7 Pa | 2.08 Pa |

**This family would have missed G1 and G2.** It is refined unevenly at the wall and its angle goes 68, 66, 69.5 degrees, so the index is not a clean measure of the error; it is not evidence that a better family fails too.

| Row | Result |
|---|---|
| O1 M-outlet against T on M of ADR 1397 | static rise +3.60 Pa (7.30 to 10.90), total rise +0.24 Pa (+0.5 %), torque -0.06 %, efficiency +0.005; backflow 0. Expected +3 Pa and below 1 % |
| F1 S2 against M-outlet (30 against 40 cells along the chord) | total rise -0.94 %, static rise -0.39 Pa, torque -0.50 %, efficiency -0.45 %. Expected below 1.5 % |
| L1 S3-L against S3 | total rise +2.0 %, static rise +0.48 Pa, torque +0.65 %, efficiency +1.3 %; both settled; false part 0.69 against 0.94 %. Expected +2 %, +1 Pa, +0.7 %, +1.3 %: only the static rise differs, by half |

The difference between the two schemes, 1.0 Pa in total rise, is as large as the step from S2 to S3. It is the same as on F of ADR 1397, with another outlet and an angle about one degree smaller, so neither of these seems to be its cause.

## Addendum 2 (2026-12-24): the family N1 to N4, G1 and G2 are missed

Hosted run 51415780468, `ubuntu-24.04`, four threads, harness of commit `87f591d1a`, N4 in three jobs. Written before any result of step 3; its runs NX, NY and NZ have been started because G1 and G2 are missed. No validation: this fan was never measured.

| Run | Cells | Angle (Linux) | Total rise [Pa] | Static rise [Pa] | Torque [N m] | Efficiency | False part | Largest, mean y+ on the blade |
|---|---|---|---|---|---|---|---|---|
| N1 | 26645 | 56.99 | 49.776 | 10.401 | 0.0130490 | 0.7895 | 2.07 % | 6.6, 2.24 |
| N2 | 77316 | 54.24 | 50.702 | 11.341 | 0.0130110 | 0.8066 | 1.45 % | 5.4, 1.56 |
| N3 | 217576 | 53.71 | 52.375 | 12.515 | 0.0132288 | 0.8195 | 1.07 % | 4.4, 1.10 |
| N4 | 618552 | 54.70 | 53.893 | 13.412 | 0.0134461 | 0.8296 | 0.71 % | 3.7, 0.78 |

All four settled and stand still to 1e-6 over the last 1000 iterations; the mass balance is at most 3e-12 and nothing flows back through the outlet. N4 was cut by the time after 331 and 2073 iterations and ended at 3073 and not at 3000: a continued part needs 1000 iterations of its own before it is judged. Its values at 2073 and 3073 are equal in every printed digit.

**Index** (ratio 1.414; on N4 from N2, N3, N4; beside it on N3 from N1, N2, N3):

| Quantity | N1 to N2 | N2 to N3 | N3 to N4 | Course on the finest three | Order | Index on N4 | Index on N3 | Limit | Verdict |
|---|---|---|---|---|---|---|---|---|---|
| Total rise | +0.93 Pa | +1.67 Pa | +1.52 Pa | one way, falling | 0.28 | **35 %** | 9.6 % | 3 % | missed |
| Wall torque | -0.29 % | +1.67 % | +1.64 % | one way, falling by 0.2 % | 0.005 | **no bound** (the formula gives 1160 %) | 4.9 % | 3 % | missed |
| Efficiency | +0.0170 | +0.0129 | +0.0101 | one way, falling | 0.70 | **5.6 %** | 6.1 % | 3 % | missed |
| Static rise | +0.94 Pa | +1.17 Pa | +0.90 Pa | one way, falling | 0.78 | **3.6 Pa** | 3.5 Pa | 2.08 Pa | missed |

The orders are far below 1 for a scheme that should come near 2. The steps hardly fall, so an index of 35 % says that no limit can be read off these meshes. It does not say that the value lies in that range.

| Row | Limit | Result | Verdict |
|---|---|---|---|
| C1 | N1 to N4 settle | all four | met |
| G1 | one way; `<= 3 %` | one way; 35 %, no bound, 5.6 % | **missed** |
| G2 | `<= 2.08` Pa | 3.6 Pa | **missed** |
| B1 | `<= 2 %` on every mesh | 2.07, 1.45, 1.07, 0.71 % | **missed on N1**, the coarsest; met on the other three |
| A1 | `<= 1e-3`; 0 to 1 | 3e-12; 0.79 to 0.83 | met |
| P1, P2, P4, P5 | as said | pass on Windows and Linux | met |
| P3 | `<= 70` degrees; `<= 4` | 57.0, 54.2, 53.7, 54.7; 1.03, 1.52, 2.08, 2.53 | met |
| W1, N2 against S2 | stated | total rise +2.4 %, static rise +0.83 Pa, torque +0.8 %, efficiency +1.6 % | stated |
| W1, N3 against S3 | stated | total rise +3.6 %, static rise +1.09 Pa, torque +2.0 %, efficiency +1.6 % | stated |
| MU1, MU2, MU3 | the test must fail | caught on Windows and Linux | caught |

**What was expected and what came.** I gave 55 % that the total rise meets 3 %; it misses by far. I expected the torque and the efficiency to meet it; both miss. W1 was expected below 2 % and goes to 3.6 %. The old family S1 to S3 looked better in the torque (1.6 %) only because its course turned back.

## Addendum 3 (2026-12-24): step 3, the cause, and the decision

Hosted run 51563610555, two jobs at a time, the binary of the runs N1 to N4 (sha256 `0b205960...`). All three settled at 3000 iterations; the mass balance is at most 3e-13, nothing flows back.

| Run | Refined against N2 | Cells | Angle, skewness | Total rise [Pa] | Static rise [Pa] | Torque [N m] | Efficiency | False part |
|---|---|---|---|---|---|---|---|---|
| NX | along the flow | 119100 | 53.67, 1.39 | 51.246 | 11.827 | 0.0130338 | 0.8138 | 1.22 % |
| NY | across the passage | 102864 | 54.24, 2.28 | 52.036 | 12.255 | 0.0132128 | 0.8151 | 1.22 % |
| NZ | along the span | 108619 | 54.24, 1.52 | 50.849 | 11.425 | 0.0130506 | 0.8065 | 1.43 % |

**K1**, share of the change from N2 to N3:

| Run | Total rise | Efficiency | Static rise | Torque |
|---|---|---|---|---|
| NX | +0.54 Pa, 33 % | +0.0072, 56 % | 41 % | 10 % |
| NY | +1.33 Pa, **80 %** | +0.0086, 66 % | 78 % | 93 % |
| NZ | +0.15 Pa, 9 % | -0.0001, -1 % | 7 % | 18 % |
| Sum | 121 % | 122 % | 126 % | 121 % |

**The direction across the passage is named as the cause**: its share of the total rise is above one half and the largest. The three together give a fifth more than N3. What is left, about -20 %, is the finer wall (first cell, layers, growth), which only N3 has, and what the directions do to each other; the runs do not tell these apart.

**Decision by the rule: partial.** G1 and G2 are missed, and B1 on N1. K1 names the cause.

| Expected | Came |
|---|---|
| the total rise meets 3 % (55 %) | 35 % |
| if it fails, the direction across the passage or along the flow | across the passage, along the flow second |

**What it means for the default fan.** The four quantities still climb at 618552 cells. No mesh used so far, M of ADR 1397 with 102420 cells included, gives a pressure rise, a torque or an efficiency to design from. From M-outlet (`offset_seam`) to N4 the total rise is 7.8 % higher, the static rise 2.5 Pa, the torque 3.7 %. NY reaches with 102864 cells nearly what N3 gives with 217576 (52.0 against 52.4 Pa), so extra cells pay most there.

**Beside F-1351** ([ADR 1427](1427-f1351-registration-does-the-pressure-rise-of-the-small-fan-converge.md)): the pressure rise of the small fan does not converge either, with `upwind`; there the torque does. Two fans and two schemes, so the outcome is not a peculiarity of one of them; that the cause is the same has not been tested.

**Not proven.** That the values converge at all, and to what. That more cells across the passage remove the dependence: only one step was made, from 14 to 20. Whether `n_side` or `n_core`, the cells over the thickness of the blade in the tip gap, does it, for NY changes both. The effect of the wall alone: y+ falls from 6.6 to 3.7 at most over the family, and the automatic wall treatment may change with it. The runs use `offset_seam_refinable`, as registered before [ADR 1470](1470-f1379-registration-the-settled-offset-seam-mesh-in-a-flow.md) recommended `offset_seam_settled`; on one mesh of the small fan the two agree to 0.02 %. One operating point, one passage, steady. No validation: this fan was never measured.

**Disclosed.** NX, NY and NZ ran on two kinds of processor (Intel Xeon 6975P-C, AMD EPYC 9V74). The artifacts expire 14 days after the runs; a copy lies in the scratch folder.

Size (actual): partial; 3; 3; 1; 300000

The last value is an estimate; the agent has no counter.

### For the lead: roadmap entries

`docs/roadmap/proposals/1423-F-1344.json`, one follow-up.

> ADR 1423, 2026-12-24, partial: the pressure rise of the default 120 mm fan (0.065025 m^3/s, 3000 rpm, tvd_minmod, radial_equilibrium_outlet) is not independent of the mesh to 3 percent. Four meshes of offset_seam_refinable, ratio 1.414, also at the wall, 26645, 77316, 217576 and 618552 cells, all settled: total rise 49.78, 50.70, 52.37, 53.89 Pa; static rise 10.40, 11.34, 12.52, 13.41 Pa; torque 0.013049, 0.013011, 0.013229, 0.013446 N m; efficiency 0.790, 0.807, 0.819, 0.830. Index on the finest: total rise 35 percent, torque without bound because its steps do not fall, efficiency 5.6 percent, static rise 3.6 Pa (limit 2.08). The cause is named by runs with one change each: the cells across the passage (n_side, n_core) give 80 percent of the step from the second to the third mesh in total rise, along the flow 33, along the span 9. The false part of the torque is 2.07 percent on the coarsest mesh (limit 2) and 0.71 on the finest. Stated beside it: three meshes of offset_seam, a second scheme (linear_upwind, total rise +2.0 percent) and the new outlet (static rise +3.6 Pa on one mesh). docs/fan-flow.md has the table. No validation.

> Gap: The pressure rise, torque and efficiency still climb at 618552 cells: index 35 percent for the total rise, no bound for the torque, 5.6 percent for the efficiency, 3.6 Pa for the static rise (limits 3 percent and 2.08 Pa). The direction across the passage is named as the main cause; it has not been shown that refining it removes the dependence. The false part of the torque misses 2 percent on the coarsest mesh.

> How many cells across the passage the default 120 mm fan needs, with the wall layers and the tip gap refined on their own. Every limit not stated here is registered in the ADR before the run. The default fan at 0.065025 m^3/s and 3000 rpm with tvd_minmod and radial_equilibrium_outlet, as in ADR 1423, on mesh N2 with offset_seam_settled: n_side is raised alone in at least three steps of one ratio up to four times its count, n_core alone in two steps, and the first cell with n_bl and growth alone in two steps. For each it is stated whether the run settles, with total and static rise, torque, efficiency, largest angle and skewness. It is said at which n_side the total rise and the torque change by less than 1 percent per step, or that they do not; which of the three carries the rest; and where in the passage the flow changes, from the radial distribution of axial and tangential velocity behind the blade and the torque per span. A set of counts for a family that is refined to the need of each direction is recommended, or it is said why none can be. No validation: no measured data of this fan exist.

## Open questions for the maintainer

None.

## Addendum 4 (2026-12-24): where the false torque of step 3 comes from, read afterwards, not a registered row

The balance torque is higher than the wall torque in every run; the difference is swirl that no wall supplies (row B1). The harness splits it into the pressure, the Coriolis source and a remainder, which is mostly the convection scheme (the budget of [ADR 1381](1381-f1312-registration-first-flow-of-the-computer-fan.md)). All in 1e-5 N m:

| Run | Refined | False torque | Pressure | Coriolis | Remainder |
|---|---|---|---|---|---|
| N2 | | 18.8 | -0.2 | 9.0 | 10.0 |
| NX | along the flow | 15.8 | -0.2 | 5.9 | 10.1 |
| NY | across the passage | 16.1 | 0.3 | 8.0 | 7.8 |
| NZ | along the span | 18.7 | -0.5 | 9.5 | 9.7 |
| N3 | everything | 14.1 | -0.1 | 6.8 | 7.4 |

Cells along the flow lower the Coriolis part, cells across the passage the remainder. This was seen after the runs, has no limit and changes no verdict. The false torque is not why G1 is missed: it falls from 2.07 to 0.71 % over N1 to N4 while the wall torque climbs by 1.6 % in each of the last two steps.
