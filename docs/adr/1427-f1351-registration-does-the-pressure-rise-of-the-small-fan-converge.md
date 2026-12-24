# ADR 1427: F-1351 registration: does the pressure rise of the small 120 mm fan converge on a family of similar meshes?

Status: **REGISTERED 2026-12-24, written before any code of F-1351, before any mesh of its family was built and before any of its runs.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief `docs/adr/briefs/f1351-small-fan-mesh-study.md` ([the brief](briefs/f1351-small-fan-mesh-study.md)) under `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1351-small-fan-mesh-study`, base 7eadf6a1f. Scratch folder `E:/projects/cfd/w49i-work/f1351-scratch`.

Size (agent): done; 0; 6; 1; 250000

**No validation.** No measured data of this fan exist. This item changes no solver code, no default, no shipped case and no recorded number.

## What is known

- [ADR 1412](1412-f1338-registration-the-small-fan-with-an-outlet-in-radial-equilibrium.md), `ComputerFan::rom_reference()`, 0.01836835 m^3/s, 3000 rpm, `upwind`, `radial_equilibrium_outlet` in the short duct behind the frame, meshes C, M, F of `offset_seam` with 43305, 121572 and 341600 cells (57.0, 59.0, 62.6 degrees): static rise 15.60, 15.88 and 21.20 Pa, total rise 29.42, 28.86 and 31.99 Pa, torque 2.903e-3, 3.018e-3 and 3.039e-3 N m. C and M settled, M only after 3000 iterations. F cycled with a period of 53 iterations. The largest y+ on the blade was 5.36, 4.55 and 3.61. With `tvd_minmod` M cycled.
- ADR 1423 (F-1344, on its branch at d27d448e9): on the default fan a family with growth 1.2 on every mesh has a stack of wall layers that thickens with refinement, and its series turn back. Its second family takes the growth `1.2^(1/l)`; the stack still varies by 12 %, because the count of layers is rounded.
- [ADR 1422](1422-f1347-registration-an-offset-seam-angle-that-does-not-grow.md): `offset_seam_refinable`. Its family R1 to R4 of this fan has 55699, 149039, 411444 and 1165069 cells, at most 56.3 degrees and a skewness of at most 2.54. No flow was run on it with this fan. Its stacks also vary: 0.260, 0.248 and 0.277 mm on R1 to R3.

## The family

**The ratio is 1.5 and not 1.414**, because 4, 6, 9 are whole numbers: no count has to be rounded except one. The first cell falls by 1.5. The growth is solved so that the stack of wall layers has the same height on all three meshes. So layers, first cell (y+) and all other lengths follow one ratio.

| Mesh | `n_up` | `n_chord` | `n_down` | `n_side` | `n_nose` | `n_core` | `n_span` | `n_gap` | `n_bl` | First cell [m] | Growth | Stack [mm] | Last over first layer |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| A | 8 | 28 | 16 | 8 | 4 | 2 | 20 | 12 | 4 | 5e-5 | 1.2 | 0.2684 | 1.728 |
| B | 12 | 42 | 24 | 12 | 6 | 3 | 30 | 18 | 6 | 3.3333e-5 | 1.1169 | 0.2684 | 1.738 |
| K | 18 | 63 | 36 | 18 | 9 | 4 | 45 | 27 | 9 | 2.2222e-5 | 1.0720 | 0.2684 | 1.744 |

`n_core` of K would be 4.5; it only divides the space above the blade tip, inside its outline. Mesh M of ADR 1412 has the same stack, 0.2684 mm.

**Expected**, by the formula of the generator and by hand: about 41 000, 140 000 and 475 000 cells. y+ from ADR 1412, scaled with the first cell from M and F (4.55 at 5e-5, 3.61 at 3.5e-5): about 4.6, 3.4 and 2.4 at most on the blade. The angle is not known; by ADR 1422 about 54 to 57 degrees.

**The meshes are measured before any flow run** and written into an amendment: cells, largest angle, skewness, first cells and stack on the blade. If one of the three is refused, is above 70 degrees or a skewness of 4, or if the length ratio `(cells)^(1/3)` of a step is outside 1.45 to 1.55, the family falls and R1, R2, R3 of ADR 1422 (ratio 1.414) take its place, as they are. Nothing else is tried without a further amendment. No mesh is exchanged after a flow run.

## The runs

The case of ADR 1412, run `design/C` (steady, `simplec`, k-omega SST, `upwind`), with **the outlet at the same place**: the short duct behind the frame, `axial_extent` as the design gives it. Only the title and the mesh change. Two arms:

| Run | Mesh | Convection | Start |
|---|---|---|---|
| `A/U`, `B/U`, `K/U` | A, B, K | `upwind`, as in ADR 1412 | the uniform inflow |
| `A/T`, `B/T` | A, B | `tvd_minmod`, which [the page on fan flow](../fan-flow.md) recommends | the solution of the same mesh with `upwind` |
| `K/T` | K | `tvd_minmod` | the same; **only if `A/T` and `B/T` both settle** |

The arm `U` answers the acceptance, because ADR 1412 measured its jump with `upwind`. The arm `T` is stated and decides nothing about done.

**Length.** A run stops at 3000 iterations if it is settled then, else at the first multiple of 1000 at which it is settled, at the latest at 6000. Below 1e-9 it is done. Each run is made once.

**Parts.** A hosted job ends after 358 minutes. K needs about 8 s per iteration (5.8 on F with 341600 cells), so 6000 iterations take about 13 hours. A run is therefore cut into jobs of at most 330 minutes, each starting from the restart file and the table of the one before. The table goes on, so the criterion sees one series. This is the plan and not a second try.

Hosted, `ubuntu-24.04`, four threads, a temporary workflow on `gate/f1351-small-fan-mesh-study`, **at most three fan jobs at a time**. About 14 to 30 runner hours.

## Definitions

- **Settled, not settled, diverged; torque, total rise, static rise, efficiency, backflow, false part of the torque**: as in ADR 1381 and ADR 1412, means over the last 1000 iterations. The scale of the static rise is 32.64 Pa.
- **Error band**: the grid convergence index by the rule of ADR 1412 with the ratio 1.5 (or 1.414 for R1 to R3), for torque, total rise, static rise and efficiency.
- **Converged**: the index of a quantity on K is at most 3 %, or 0.98 Pa for the static rise (3 % of its scale). 3 % is the limit that ADR 1397 and ADR 1423 ask of a mesh.
- **The jump is found again** if the static rise changes from B to K by more than 2.66 Pa in the same direction (half of the 5.32 Pa of ADR 1412); it is **not found** if it changes by at most 0.98 Pa in either direction; between the two, or downwards by more, the number is stated and called neither.

**If a run does not settle in 6000 iterations**, this counts:

1. Its verdict is "not settled". It is a result, not a miss, and it is not run again with other settings.
2. The mean over the last 1000 iterations is given with the smallest and the largest value and the period, and is called the mean of a cycle, not a result of the fan.
3. **No error band** is given for an arm in which one of three runs did not settle, and nothing in it is called converged.
4. The jump is judged only if the whole range of the static rise of B and of K gives the same answer; else it is "open".
5. It is said where the flow changes most: over the last complete 500 iterations every cell keeps the smallest and the largest value of each velocity component; the length of that span is the change of the cell. Stated are the place of the largest change (r, z, near wall or not) and the shares of the volume integral of its square before, within and behind the blade and in the inner, middle and outer third of the span and in the gap.

## Checks

`crates/rcfd-api/tests/small_fan_mesh_study_f1351.rs`; what is needed of the harness of ADR 1412 is repeated there, and that file is not edited.

| id / check | limit | source | estimate | margin | kind |
|---|---|---|---|---|---|
| R1 `A/U`, `B/U`, `K/U`: verdict, torque, static and total rise, efficiency, backflow, false part | stated for 3 of 3 | acceptance | static rise 16 to 21 Pa | none | solution verification |
| G1 the error band on K, arm U, and which quantities are converged; or which run cycles and where the flow changes most | stated | acceptance | torque 3 %, total rise 5 %, static rise 3 Pa | none | solution verification |
| J1 the jump of the static rise between M and F of ADR 1412 | found again, not found, neither or open, by the definition | acceptance | found in part | none | solution verification |
| T1 the arm T: as R1 and G1 | stated for the runs made | the page recommends this scheme | `B/T` cycles | none | solution verification |
| M1 A, B, K: largest angle; skewness; ratio of `(cells)^(1/3)`; cells of K | `<= 70` degrees; `<= 4`; 1.45 to 1.55; `>= 342 000` | the lead's message, SV101, SV102; the ratio that the index assumes; acceptance | 57; 2.5; 1.50; 475 000 | 13 degrees; 1.5; 0.05; 133 000 | code verification |
| M2 the family is one: ratio of each count but `n_core`; of the first cells; height of the stack | exactly 1.5; 1.5 within 1e-4; equal within 1e-3 | the section "The family"; growth has four decimals | equal; 1e-5; 2e-4 | exact; 10; 5 | code verification |
| Y1 the largest y+ on the blade, arm U, falls with each step | by a ratio of 1.2 to 1.5 | one ratio at the wall; 1.5 for the same shear stress, less because the finer mesh resolves a higher peak | 1.35 | 0.15 | solution verification |
| X1 the parts: `A/U` cut after 1500 iterations and continued, against `A/U` in one piece: torque, total and static rise | `<= 1e-3` relative | both stand still to 1e-5 on C of ADR 1412 | 1e-5 | 100 | code verification |
| A1 mass balance; efficiency of every settled run | `<= 1e-3`; above 0, at most 1 | ADR 1381, A2 and A3 | 1e-7; 0.6 | 1e4; 0.4 | solution verification |
| P1 every case is accepted, survives a round trip, and differs from `design/C` of ADR 1412 in the title and in the mesh counts, first cell, growth and construction; the arm T in the scheme too; in nothing else | as said | the table of runs | as said | exact | code verification |
| P2 the index on the example of the NASA page (0.97050, 0.96854, 0.96178, ratio 2) | order 1.786170, index 0.103083 % | the published digits | equal | exact | code verification |
| P3 on made-up numbers: settled, drifting, swinging; the four answers of J1, each just inside and just outside; no band with a run that is not settled; a table written, read and continued gives the verdict of the uncut series | as said | negative controls of R1, G1, J1, X1 | as said | exact | code verification |

`design/C` is written out in P1 key by key from the file that ADR 1412 used, so P1 does not compare the harness with itself. M1 for A, M2 and P1 to P3 stay in the suite; M1 for B and K is ignored, since K takes minutes and much memory. The flow runs are one ignored test, chosen by the environment.

**Mutations** (hosted, on a copy): MU1 the outlet keeps its rate at 0, P1 must fail (committed); MU2 the growth of B is 1.2, M2 must fail; MU3 the band is given although a run did not settle, P3 must fail; MU4 a continued part forgets the table before it, P3 must fail.

## What I expect

A and B settle. K may cycle as F did: its angle is lower and its wall is refined evenly, but it is finer than F, and `upwind` damps less there. I give 50 % that it settles. If it does, the torque is converged and the static rise is not. `B/T` cycles, as M did.

## Decision rule

**Done** if R1, G1, J1 and T1 are stated for the runs named in them, M1, M2, Y1, X1, A1 and P1 to P3 are met, and the page on fan flow carries the result. A run that does not settle is a result; G1 is then met by naming it and the place. "Not converged" is an answer too. **Partial** otherwise, with what is missing named. No limit is moved, and the finest mesh is not dropped if it spoils the band.

## Not covered

Validation; the default fan (F-1344); the outlet further away and the free room (ADR 1412, ADR 1413); the point towards stall; a transient run; the error of the turbulence model; `linear_upwind`; a fourth mesh.

## Open questions

None.

## Amendment 1 (2026-12-24, before any flow run): the family as measured

Built with the generator of the base on Windows. All three meshes keep M1, so the family stands and R1 to R3 are not needed.

| Mesh | Cells | Largest angle | Skewness | Largest aspect ratio | Ratio in length to the one before | First cell [m] | Stack [mm] | y+ on the blade, estimate |
|---|---|---|---|---|---|---|---|---|
| A | 41108 | 55.73 | 1.546 | 208 | | 5e-5 | 0.26840 | 4.6 |
| B | 138168 | 53.28 | 2.075 | 209 | 1.498 | 3.3333e-5 | 0.26839 | 3.4 |
| K | 460323 | 51.39 | 2.491 | 214 | 1.494 | 2.2222e-5 | 0.26840 | 2.4 |

The largest angle falls with refinement. The skewness grows and stays below 4. The runs use the meshes of Linux, whose nodes are not bit-equal to these ([ADR 1422](1422-f1347-registration-an-offset-seam-angle-that-does-not-grow.md)); each run prints its own figures.

One detail of the harness: the change of the flow (rule 5 above) is taken over iterations that end at a multiple of 500, so the last complete span can end up to 499 iterations before the end of a run that the time stops.

## Addendum 1 (2026-12-24): results

**Decision: done.** R1, G1, J1 and T1 are stated, every row with a limit is met, and `docs/fan-flow.md` carries the result.

**The answer: no.** All three runs with `upwind` settle, the torque converges, and the pressure rise does not. The jump of ADR 1412 is found again on meshes that differ by one ratio everywhere, so it does not come from the uneven refinement of the old family, nor from the cycle of its finest run.

Hosted runs 51477054429 and 51521013842, `ubuntu-24.04`, code of commit 234d20f80, about 18 hours of computation. Each run was made once.

| Run | Cells | Verdict | Torque [N m] | Total rise [Pa] | Static rise [Pa] | Efficiency | Backflow | False part of the torque | y+ | Mass balance |
|---|---|---|---|---|---|---|---|---|---|---|
| `A/U` | 41108 | settled at 3000 | 2.922697e-3 | 30.4568 | 15.7973 | 0.60928 | 0 | 0.573 | 4.365 | 6.3e-10 |
| `B/U` | 138168 | settled at 3000 | 3.053996e-3 | 30.3339 | 16.9223 | 0.58074 | 0.030 | 0.383 | 3.597 | 1.1e-13 |
| `K/U` | 460323 | settled at 3000 | 3.109304e-3 | 33.1652 | 22.2187 | 0.62365 | 0 | 0.277 | 2.951 | 1.1e-13 |
| `A/T` | 41108 | settled at 3000 | 3.417886e-3 | 35.9340 | 25.6125 | 0.61471 | 0 | 0.089 | 4.591 | 5.8e-12 |
| `B/T` | 138168 | **not settled** at 6000, period 57 | 3.168915e-3 (3.1399e-3 to 3.1953e-3) | 30.9899 | 16.3163 (15.975 to 16.623) | 0.57178 | 0.108 | 0.077 | 3.768 | 6.1e-10 |
| `K/T` | | not run, because `B/T` did not settle | | | | | | | | |

The figures of `B/T` are the mean of a cycle, not a result of the fan. In the last 1000 iterations of `K/U` the torque ranges over 3.1e-5 of itself and the static rise over 0.0016 Pa. `K/U` was made in two jobs (1963 and 1037 iterations), `B/T` in two (3692 and 2308).

**G1, error band on K, arm U, ratio 1.5:**

| Quantity | A to B | B to K | Order | Index | Converged |
|---|---|---|---|---|---|
| Torque | +1.313e-4 | +5.53e-5 | 2.13 (2 used) | 1.8 % | **yes** (`<= 3 %`) |
| Total rise | -0.12 Pa | +2.83 Pa | none, it turns | 20.5 % (6.8 Pa) | no |
| Static rise | +1.13 Pa | +5.30 Pa | none, the steps grow | 57 % (12.7 Pa) | no (0.98 Pa) |
| Efficiency | -0.0285 | +0.0429 | none, it turns | 16.5 % | no |

Where there is no order the rule takes three times the last step over `1.5^2 - 1`. Such a number says that nothing is known better, not that the value lies in that range.

| Id | Limit | Result | Verdict |
|---|---|---|---|
| R1 | 3 of 3 stated | above | stated |
| G1 | stated | above; no run of the arm U cycles | stated |
| J1 | the definition | B to K +5.30 Pa; the whole ranges give +5.29 to +5.30, above 2.66 | **found again** |
| T1 | stated | A settles, B cycles, no band | stated |
| M1 | 70 degrees; 4; 1.45 to 1.55; 342 000 | 55.73, 53.28, 51.39; 1.546, 2.075, 2.491; 1.498, 1.494; 460323 | met |
| M2 | as said | passes | met |
| Y1 | 1.2 to 1.5 | 1.213 and 1.219 | met, close to the lower limit |
| X1 | `<= 1e-3` | the cut `A/U` equals the uncut one in every printed digit | met |
| A1 | `<= 1e-3`; 0 to 1 | at most 6.3e-10; 0.58 to 0.62 | met |
| P1, P2, P3 | as said | pass | met |
| MU1 to MU4 | the test must fail | all four caught | caught |

**Where the flow changes most** in the run that cycles, `B/T`: 4.19 m/s at r 23.7 mm, z 37.9 mm, near the hub (r 21.5 mm) and inside the blade (z 31.9 to 39.7 mm), not in a cell at a wall. Of the volume integral of the square 22 % lie before the blade, 66 % within and 12 % behind; 91 % in the inner third of the span.

**What was expected and what came.** I gave 50 % that K settles; it did, and faster than A in its residuals. Expected on K: torque 3 %, total rise 5 %, static rise 3 Pa; the last two are four times worse. y+ falls less than the 1.35 expected.

**Seen afterwards, not registered, a hint only.** 5 mm behind the blade the plain means over rings of the axial velocity are nearly the same on A and B. On K the air has moved outwards: 1.3 against 2.1 m/s at about r 29 mm and 2.2 against 1.3 m/s at about r 54 mm, with more swirl outside. So K does not refine the flow of A and B, it has another flow. Which of the two a still finer mesh keeps is not known.

**Disclosed.** After the registration and amendment 1, and before the hosted runs, the harness was tried on Windows on mesh A: 510 iterations with `upwind` and 10 with `tvd_minmod`. They showed a torque of about 3.07e-3 N m and 19 Pa while still moving; no limit was touched. The meshes are those of Linux; `offset_seam_refinable` places nodes differently on Windows, which changes the results on mesh A by at most 1.2e-4 ([ADR 1470](1470-f1379-registration-the-settled-offset-seam-mesh-in-a-flow.md)). The two parts of `K/U` may have run on different processors.

**Not proven.** That the pressure rise converges at all, and to what; one more mesh would have to show it. That the converged torque is right: `upwind` still leaves 28 % false torque on K, and `tvd_minmod` gives 17 % more torque than `upwind` on A. Whether `tvd_minmod` settles on K. The cause of the jump. Any other fan, point or outlet. No validation: the fan was never measured.

Size (agent), actual: done; 0; 0; 1; 200000

The last value is an estimate; the agent has no counter.

### Open questions

None.

### For the lead: roadmap entries

`docs/roadmap/proposals/1427-F-1351.json`: F-1351 done, and one follow-up, a fourth mesh of about 1.5 million cells and the finest present mesh with `tvd_minmod`.
