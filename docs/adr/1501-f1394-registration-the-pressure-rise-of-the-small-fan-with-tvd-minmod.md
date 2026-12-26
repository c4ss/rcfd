# ADR 1501: F-1394 registration: the pressure rise of the small 120 mm fan with tvd_minmod, and the flow behind the blade

Status: **REGISTERED 2026-12-24, written before any code of F-1394 and before any of its runs.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief `docs/adr/briefs/f1394-small-fan-pressure.md` ([the brief](briefs/f1394-small-fan-pressure.md)), by [the rules](../process/agent-rules.md) (`docs/process/agent-rules.md`), version 7. Branch `f1394-small-fan-pressure`, base 2ab1de671. Scratch folder `E:/projects/cfd/w49i-work/f1394-scratch`.

Size (agent): done; 0; 4; 0; 200000

**No validation.** No measured data of this fan exist. This item changes no solver code, no default, no shipped case and no recorded number.

## What is known

- [ADR 1427](1427-f1351-registration-does-the-pressure-rise-of-the-small-fan-converge.md), `rom_reference`, design point, three meshes with the ratio 1.5:

| Run | Cells | Verdict | Torque [N m] | Total [Pa] | Static [Pa] | False part |
|---|---|---|---|---|---|---|
| `A/U` | 41108 | settled | 2.9227e-3 | 30.457 | 15.797 | 0.573 |
| `B/U` | 138168 | settled | 3.0540e-3 | 30.334 | 16.922 | 0.383 |
| `K/U` | 460323 | settled | 3.1093e-3 | 33.165 | 22.219 | 0.277 |
| `A/T` | 41108 | settled | 3.4179e-3 | 35.934 | 25.613 | 0.089 |
| `B/T` | 138168 | cycles, period 57 | 3.1689e-3 | 30.990 | 16.32 (15.98 to 16.62) | 0.077 |

`U` is `upwind`, `T` is `tvd_minmod`. `A/T` and `K/U` have no backflow and a high static rise, `B/U` and `B/T` have backflow and a low one. **So there may be two flows, and the meshes and schemes may choose between them.** Then the jump would be no error of the mesh in the usual sense, and a finer mesh alone would not settle it. This is a guess to be tested here.

- **Seen beforehand (disclosed),** from the stored fields, plain means over rings of cells 5 mm behind the blade: A and B alike, on K the air further out (1.3 against 2.1 m/s at r 29 mm, 2.2 against 1.3 m/s at r 54 mm). From those figures the mean radius of the flow is by hand about 42 mm on B and 45 mm on K. Row W1 is thus a check of a thing seen, with proper weights, and not a prediction.
- [ADR 1397](1397-f1324-registration-convection-scheme-of-the-computer-fan.md) (F-1324): on the default fan `tvd_minmod` settles with the default relaxation, starts from `upwind` and from rest end within 2e-6 on the coarse mesh, and the false part is below 1.1 %. Other schemes were compared there and are not repeated. F-1384 (ADR 1484) concerns the Spalart-Allmaras model, which is not used here. F-1374 (ADR 1465) asks which jet stands in the room behind this fan; this item keeps the short duct and says nothing about the room.

## The runs

Case, meshes, outlet, criterion and lengths of ADR 1427, unchanged: at least 3000 iterations, the end at the first multiple of 1000 at which the run is settled, at the latest 6000; means over the last 1000. **The program is that of ADR 1427**, the stored test binary of hosted run 51477054429 (code of 234d20f80), so that solver and harness are the same. The new runs differ from the old ones in the start alone.

| Run | Mesh, scheme | Start | Why | At most |
|---|---|---|---|---|
| `K/T` | K, `tvd_minmod` | the end of `K/U`, exact restart | stage 1 | 6000 |
| `K/T*` | K, `tvd_minmod` | the end of `A/T`, transferred to K | does the end hang on the start | 6000 if `K/T` settles, else 3000 |
| `B/T*` | B, `tvd_minmod` | the end of `A/T`, transferred to B | has B the flow without backflow too | 6000 |
| `B/U*` | B, `upwind` | the end of `K/U`, transferred to B | the same for `upwind` | 6000 |

`A/T` is the one settled field with `tvd_minmod`. The program refuses to carry a turbulent state to another mesh, so a new test writes the start file: velocity and pressure by `RemapMethod::Gradient`, `k`, `omega` and the eddy viscosity from the nearest cell, the rest as a new run has it. The face fluxes come from the velocity; they do not balance at first, and the first pressure correction has to mend that. A run that diverges within 200 iterations from a transferred start says nothing about the flow; it is stated and not repeated.

**Time.** 10 to 12 s per iteration on K, 2.7 s on B. `K/T` 9 to 20 hours, `K/T*` 9 to 20, `B/T*` 2.3 to 4.5, `B/U*` 2.1. At most 47 machine hours, more likely 30; two jobs at a time, so about a day by the clock. Jobs of 325 minutes, each from the restart file and the table before.

## Definitions

Settled, torque, rises, efficiency, backflow, false part, the place of the largest change: as in ADR 1427.

**The same end.** Two settled runs of one mesh and scheme have the same end if torque and total rise differ by at most 0.5 % and the static rise by at most 0.5 % of 32.64 Pa; these are the bounds inside which a run counts as standing still. If both cycle, their means may differ by 1 % and 1 % of the scale. If one settles and the other cycles, or beyond these limits, they are **two ends**.

**The flow behind the blade.** Cells whose centre lies in a slab of z, behind the blade (its last edge is at 39.7 mm): S1 42 to 48 mm, S2 60 to 70 mm, S3 85 to 95 mm. All sums are weighted with the volume of the cell. For each slab:

- the **mean radius of the flow**, sum of `uz r` over sum of `uz`;
- in five rings of equal width between hub and shroud: mean `uz`, mean absolute swirl, share of the flow;
- the share of the volume with `uz < 0`.

**The outward shift** is found again if in S1 the mean radius on K is larger than on B by at least 1 mm and by at least three times the change from A to B.

**The parts of the pressure.** The static rise is the total rise less the change of the dynamic pressure. Averaged with the flow, at the outlet: static pressure, dynamic pressure of the axial, the swirling and the radial speed.

**Error band** by the rule of ADR 1427, only if on A, B and K a settled run with `tvd_minmod` exists. For B that may be `B/T*`; then it is said that B has two ends.

## Checks

`crates/rcfd-api/tests/small_fan_pressure_f1394.rs`; no existing test is edited.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| R1 | `K/T`: verdict, torque, rises, efficiency, backflow, false part; a cycle with mean, range, period and place | stated | acceptance | settles; 3.3e-3 N m, 24 Pa | none | solution verification |
| I1 | `K/T*` against `K/T` | same end or two ends, by the definition | acceptance | same end | none | solution verification |
| I2 | `B/T*` against `B/T`, `B/U*` against `B/U` | the same | the guess above | same ends | none | solution verification |
| G1 | the error band with `tvd_minmod`, or why there is none | stated | acceptance | none | none | solution verification |
| W1 | the outward shift, from the stored `A/U`, `B/U`, `K/U` | found again or not, by the definition | acceptance | found, 3 mm against 0.3 mm | 2 mm | solution verification |
| W2 | rings, backflow and the parts of the pressure, all runs | stated | acceptance | none | none | solution verification |
| W3 | the mean `uz` of a slab times the area of the annulus, against the flow | `<= 2 %` | continuity: the flow through every section is the same; the ragged edge of the slab is the error | 0.5 % | 4 | code verification |
| A1 | mass balance; efficiency of settled runs | `<= 1e-3`; above 0, at most 1 | ADR 1427 | 1e-8; 0.6 | 1e5; 0.4 | solution verification |
| P1 | the start file: transferred to the same mesh it gives velocity, pressure, `k`, `omega` back; on another mesh a linear velocity comes back; `k`, `omega`, eddy viscosity stay positive; the file loads as an exact restart | equal; `<= 1e-2` of the largest value in the mean; `> 0`; as said | `Remapper` returns the identity on the same mesh; `Gradient` is exact for a linear field up to its limiter | equal; 1e-3 | exact; 10 | code verification |
| P2 | on made-up numbers: same end and two ends, just inside and outside; the shift, each condition just inside and outside; a slab with a known profile gives its mean radius, rings and share of backflow | as said | negative controls | as said | exact | code verification |

P1 on mesh A and a coarser one, and P2, stay in the suite. The writer of start files and the reader of fields are ignored tests, chosen by the environment.

**Mutations** (hosted, on a copy): MU1 the flow is not weighted with the volume, P2 must fail (committed); MU2 `omega` is not transferred, P1 must fail; MU3 "same end" does not look at the static rise, P2 must fail.

## What each outcome says, and stage 2

| Outcome of stage 1 | What it says | Stage 2 |
|---|---|---|
| `K/T`, `K/T*` settle at the same end, and a band exists with static rise `<= 0.98` Pa and total rise `<= 3 %` | converged | not needed |
| the same, but no band or a wider one | open: K may be right | **the fourth mesh L is worth its time** |
| two ends on K, or on B | the jump is a choice between two flows; the end hangs on the start | not made: a finer mesh would again show one of two ends. What selects the flow must be asked first |
| `K/T` cycles | no steady flow with this scheme; a finer mesh damps less | not made: a run in time is the next step |

If two ends exist on B but not on K, the row of the two ends counts for B, and row two still holds for K.

**Stage 2, if it is worth it**: L with counts 1.5 times those of K, about 1.55 million cells, `tvd_minmod`, from the end of `K/T` transferred. At about 37 s per iteration 3000 iterations take 31 hours, in six jobs. **What it would decide**: if static rise and total rise of L lie within 0.98 Pa and 3 % of K, the numbers of K can be used with that uncertainty; if not, steady runs of one passage give no pressure rise to design with, on any mesh that this project can afford. Its limits are registered in an amendment, and the lead is told before it starts.

## Decision rule

**Done** if R1, I1, I2, G1, W1 and W2 are stated, W3, A1, P1 and P2 are met, `docs/fan-flow.md` carries the result, and the table above names the outcome; with stage 2 made if the table asks for it and the lead does not object. A cycle, two ends and "not converged" are answers. **Partial** otherwise. No limit is moved.

## What I expect

`K/T` settles near 25 Pa, like `A/T`: 60 %. `B/T*` falls back into the cycle of `B/T`: 60 %. If it does not, that is the more useful finding.

## Not covered

Validation; the default fan; another point or outlet; the room (F-1374); runs in time; other schemes and turbulence models; why a flow is chosen.

## Open questions

None.

## Amendment 1 (2026-12-24, before any run): the order of the runs

The registration names no order. By the lead's word `B/T*` and `B/U*` start first, then `K/T` and `K/T*`; limits, lengths and the meaning of the outcomes stay as they are.

## Amendment 2 (2026-12-24, before any flow run, after W1 to W3 were read on the stored fields): W3 is missed, and a better section

The stored fields of ADR 1427 were read as registered (hosted run 51566479287; the mutations MU1 to MU3 were caught there, and no flow run started). **W3 is missed**: the flow through the slab differs from the flow of the fan by up to 5.1 % on A, 22.3 % on B (S3) and 3.1 % on K; in S1, on which W1 rests, by 2.0, 0.4 and 0.2 %. W1 by its definition: 42.44, 41.59, 45.17 mm, found again. The miss stays on record with its limit, and the reader that made it stays as a known miss.

The cause: the cells far behind the blade are longer in z than I took them for, and they do not end on planes of constant z. A slab that takes whole cells by their centre then has a ragged edge as large as itself.

**In its place, W4**: the section with a plane of constant z, at 45, 65 and 90 mm, the middles of the slabs. Every cell that the plane cuts counts with the area of the cut and its own velocity. The areas then cover the annulus. Everything else, rings, mean radius, share of backflow (now of the area), stays as defined for the slabs.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| W4 | the areas of the cuts against the annulus sector; the flow through each plane against the flow of the fan, every run | both `<= 2 %` | as W3 | 0.5 %, from the edges of the sector; 1 % | 4; 2 | code verification |
| W5 | the outward shift by W4 at 45 mm | found again or not, by the definition of W1 | acceptance | found | 2 | solution verification |
| P3 | the area of a cut on made-up cells: a box cut across, a box cut askew by its position, a prism, a plane that misses; the sum over a mesh | 1e-9 | exact by construction | 1e-14 | 1e5 | code verification |

P3 stays in the suite. MU4: the corners of a cut are not put in order before its area is taken, P3 must fail.

The flow runs do not hang on this and start now.

## Amendment 3 (2026-12-24, before any result of a flow run of this item was seen): W4 read on the stored fields, and two kinds of flow

**W4**: the areas cover the annulus to 0.016 %, met. The flow through the planes is off by at most 1.0 % at 45 mm and 1.2 % at 90 mm, but by 5.0 % on `A/U` and 4.0 % on `B/T` at 65 mm: **missed**. The cells there are long and each counts with one velocity. No third method is tried: the differences that matter below are ten times larger. **W5**: 41.12, 41.86, 45.13 mm on A, B, K at 45 mm: the shift is found again.

**What the planes show** goes beyond the shift. At 90 mm, just before the outlet:

| Run | Mean radius of the flow | Area with backflow | Axial speed in five rings, hub to casing [m/s] | Static rise [Pa] |
|---|---|---|---|---|
| `A/U` | 34.9 mm | 0 | 4.13, 3.90, 2.85, 0.68, 0.11 | 15.8 |
| `B/U` | 33.6 mm | 27 % | 4.28, 4.22, 3.07, 0.94, -0.22 | 16.9 |
| `B/T` (one state of the cycle) | 30.5 mm | 37 % | 5.22, 5.12, 3.08, 0.27, -0.62 | 16.3 |
| `K/U` | 43.4 mm | 0 | 1.38, 1.88, 2.20, 2.39, 1.71 | 22.2 |
| `A/T` | 42.6 mm | 0 | 2.01, 1.98, 1.95, 2.19, 1.46 | 25.6 |

So the five runs show two flows in the duct behind the blade: the air **fills the duct** (`K/U`, `A/T`) or runs as a **jet at the hub** with still or returning air at the casing (`A/U`, `B/U`, `B/T`). The first has the high static rise, the second the low one. My guess of the registration sorted `A/U` by its missing backflow at the outlet; that was the wrong mark.

**A name for it, fixed now**, for all runs of this item: mean radius of the flow at 90 mm at least 40 mm: fills the duct; at most 37 mm: jet at the hub; else between. The five values above were seen when these bounds were chosen. It is stated beside "same end or two ends" and changes no rule: the table of outcomes stands.

**What B/T\* and B/U\* now test**: both start from a flow that fills the duct. If they keep it, mesh B carries both flows, and the jump from B to K is a choice of the flow.

## Amendment 4 (2026-12-25, after the four registered runs): a third start for K, and where tests now run

**The two starts of K were of one kind.** `K/T` and `K/T*` cycle about the same mean (22.571 and 22.568 Pa) and so have the same end by the registered rule. But both started from a flow that fills the duct, `K/U` and `A/T`. On B just this start and the jet gave two ends. That K has no second end is therefore not shown.

So one run is added: **`K/Tj`**, mesh K, `tvd_minmod`, from the last state of `B/T` (jet at the hub), transferred to K as before; 3000 iterations, as `K/T*`; same program, same definitions, made once. About 10 hours, in up to three jobs.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| I3 | `K/Tj` against `K/T`, and the kind of its flow | same end or two ends; jet, fills, between | acceptance: the end must not hang on the start | leaves the jet: 60 % | none | solution verification |

If it keeps the jet, K has two ends too. If it goes to the flow that fills the duct, K keeps that flow from every start tried. Neither changes the outcome of the table, which B has settled: no fourth mesh.

**Tests.** From 2026-12-24 on no test runs on the lead's machine. Nothing of this item was cut off by that. P1 to P3 ran there before, and run hosted again with the committed code; MU4 and the reading of all fields run hosted only.

## Addendum 1 (2026-12-25): results; the run `K/Tj` is still open

**Decision by the registered rule: partial**, because W3 and W4, two checks of the way the sections are evaluated, are missed. Every clause of the task is answered. `K/Tj` (amendment 4) runs as hosted run 51772426518 and comes as a second addendum; the outcome does not depend on it.

**The answer.** The pressure rise does not converge, and not because of a slow error of the mesh. Behind the blade the air has two flows: it **fills the duct** (static rise 22 to 26 Pa) or runs as a **jet at the hub** (16 to 17 Pa). On mesh B with `tvd_minmod` both stand on the same mesh, and the start decides. On the finest mesh K the flow that fills the duct never comes to rest: the static rise swings by 3.7 Pa.

Hosted run 51567805102, the program of ADR 1427, each run made once, 40 hours of computation.

| Run | Start | Verdict | Torque [N m] | Total [Pa] | Static [Pa] | Efficiency | Backflow | False part | y+ |
|---|---|---|---|---|---|---|---|---|---|
| `K/T` | `K/U` | **not settled** at 6000, period 94 | 3.0552e-3 (2.879e-3 to 3.179e-3) | 30.825 | 22.571 (20.45 to 24.17) | 0.590 | 0 | 0.020 | 3.04 |
| `K/T*` | `A/T` | **not settled** at 3000, period 95 | 3.0552e-3 (2.890e-3 to 3.178e-3) | 30.835 | 22.568 (20.59 to 24.15) | 0.590 | 0 | 0.021 | 3.03 |
| `B/T*` | `A/T` | **not settled** at 6000, period 70 | 3.1401e-3 (3.113e-3 to 3.160e-3) | 31.931 | 22.972 (22.65 to 23.21) | 0.595 | 0 | 0.045 | 3.74 |
| `B/T` (ADR 1427) | `B/U` | not settled at 6000, period 57 | 3.1689e-3 (3.140e-3 to 3.195e-3) | 30.990 | 16.316 (15.98 to 16.62) | 0.572 | 0.108 | 0.077 | 3.77 |
| `B/U*` | `K/U` | settled at 3000 | 3.0539e-3 | 30.335 | 16.924 | 0.581 | 0.030 | 0.383 | 3.60 |
| `B/U` (ADR 1427) | uniform | settled at 3000 | 3.0540e-3 | 30.334 | 16.922 | 0.581 | 0.030 | 0.383 | 3.60 |

The figures of a run that did not settle are means of a cycle and no results of the fan. The flow in `K/T` changes most at r 24.0 mm, z 31.6 mm, at the root of the blade's leading edge, not in a cell at a wall, by 10.4 m/s; 75 % of the change lies in the inner third of the span.

**Same end or two ends:**

| Pair | Torque | Total rise | Static rise | Answer |
|---|---|---|---|---|
| I1: `K/T*` against `K/T` | 0.002 % | 0.03 % | 0.003 Pa | **same end**; both starts filled the duct, so this says little (amendment 4) |
| I2: `B/T*` against `B/T` | -0.9 % | +3.0 % | **+6.65 Pa** | **two ends** |
| I2: `B/U*` against `B/U` | 0.002 % | 0.003 % | 0.001 Pa | **same end**, although the start filled the duct |

**G1: no error band.** B and K do not settle with `tvd_minmod`. The band of ADR 1427 for `upwind`, 12.7 Pa, goes over a change of the flow and does not measure the mesh.

**W2, the flow just before the outlet** (z = 90 mm, method of W4), and the dynamic pressure there, averaged with the flow:

| Run | Kind | Mean radius [mm] | Area with backflow | Axial speed in five rings, hub to casing [m/s] | Swirl [m/s] | Dynamic pressure, axial and swirl [Pa] |
|---|---|---|---|---|---|---|
| `A/U` | jet at the hub | 34.9 | 0 | 4.13, 3.90, 2.85, 0.68, 0.11 | 3.6, 4.6, 6.2, 6.8, 6.5 | 7.3, 16.1 |
| `B/U` | jet at the hub | 33.6 | 27 % | 4.28, 4.22, 3.07, 0.94, -0.22 | 3.5, 4.4, 5.9, 6.8, 6.7 | 8.8, 14.4 |
| `B/U*` | jet at the hub | 33.6 | 27 % | 4.28, 4.22, 3.07, 0.94, -0.22 | 3.5, 4.4, 5.9, 6.8, 6.7 | 8.8, 14.4 |
| `B/T` | jet at the hub | 30.5 | 37 % | 5.22, 5.12, 3.08, 0.27, -0.62 | 3.9, 4.3, 6.1, 6.7, 6.2 | 14.8, 12.4 |
| `B/T*` | fills the duct | 45.3 | 0 | 0.84, 1.55, 1.90, 2.41, 2.16 | 4.0, 3.1, 3.3, 2.3, 3.2 | 2.8, 5.5 |
| `K/U` | fills the duct | 43.4 | 0 | 1.38, 1.88, 2.20, 2.39, 1.71 | 4.0, 3.5, 3.3, 3.4, 4.2 | 2.6, 8.4 |
| `K/T` | fills the duct | 45.7 | 0 | 0.75, 1.55, 1.96, 2.42, 2.30 | 3.7, 2.9, 2.6, 2.2, 3.0 | 2.8, 4.7 |
| `K/T*` | fills the duct | 45.7 | 0 | 0.81, 1.53, 1.90, 2.43, 2.33 | 3.7, 2.9, 2.6, 2.2, 2.9 | 2.9, 4.7 |
| `A/T` | fills the duct | 42.6 | 0 | 2.01, 1.98, 1.95, 2.19, 1.46 | 4.1, 3.8, 3.9, 3.1, 3.5 | 2.4, 8.1 |

For runs that cycle this is the last state. The jet leaves with 23 to 27 Pa of dynamic pressure, the filled duct with 7.5 to 11 Pa. The total rise differs by at most 6 Pa over all runs. So **most of the difference in static rise is pressure that the jet does not recover behind the blade**, and little of it is work of the rotor.

| Id | Limit | Result | Verdict |
|---|---|---|---|
| R1, I1, I2, G1, W2 | stated | above | stated |
| W1, W5 | the definition | 42.44, 41.59, 45.17 mm in the slab; 41.12, 41.86, 45.13 mm in the plane | found again, both |
| W3 | `<= 2 %` | up to 22.3 % | **missed** |
| W4 | area and flow `<= 2 %` | area 0.016 %; flow up to 5.0 % (`A/U` at 65 mm; 4.0 % `B/T`), at 45 and 90 mm at most 1.2 % | area met, flow **missed** |
| A1 | `<= 1e-3`; 0 to 1 | at most 2.0e-9; 0.581 | met |
| P1, P2, P3 | as said | pass | met |
| MU1, MU2, MU3 | the test must fail | caught, hosted run 51566479287 | caught |
| MU4 | P3 must fail | in run 51772426518, still queued | open |
| I3 | stated | in run 51772426518 | open |

**Stage 2 is not made.** The registered table asks for the fourth mesh only if K settles at one end. B has two ends and K cycles; each alone rules it out.

**What I expected and what came.** `K/T` settles near 25 Pa, 60 %: wrong. `B/T*` falls back to the cycle of `B/T`, 60 %: wrong, and that is the main finding. The guess of two flows was right; the mark I gave for it, backflow at the outlet, was not (amendment 3).

**How to read it beside two other items.** [ADR 1435](1435-f1356-registration-the-exchange-between-fan-passage-and-room-comes-to-rest.md) and [ADR 1465](1465-f1374-registration-which-jet-leaves-the-fan-free-or-along-the-wall.md) found two flows of this fan in a room behind it, a free jet and a jet along the wall. [ADR 1423](1423-f1344-registration-a-pressure-rise-of-the-computer-fan-independent-of-the-mesh.md) found the static rise of the default fan climbing on every mesh, 10.40, 11.34, 12.52 and 13.41 Pa, with all runs settled. Nothing here shows that they have a cause in common with the two flows in the duct.

**Deviations.**

- The sections of the new runs were read with a script from the stored field files, by the definition of W4. It gives the figures of the test for `A/T`, `B/T` and `B/U`. The test itself reads all fields in run 51772426518.
- The static pressure at the outlet that the first form of the reader printed (run 51566479287) was wrong: -41.5 Pa on `A/U` in place of -8.8 Pa. Right after a restart, before the first iteration, `boundary_field("p")` does not give the outlet pressure that the file holds (`bc.outlet.p`). No figure here rests on it; the reader takes the file's values. It is a matter for whoever reads boundary pressures from a loaded file, and was not followed up.

**Not proven.** Whether K keeps the jet when it starts from it (`K/Tj`). Which of the two flows a real fan has. What chooses the flow, and whether it does so in the duct or at the blade root. That the swing on K is a motion of the air and not of the iteration: an iteration is not a time step. That the short duct in radial equilibrium does not itself favour one of the flows. Any other fan, point, outlet or turbulence model. No validation: the fan was never measured.

Size (agent), actual: partial; 4; 5; 0; 230000

The last value is an estimate; the agent has no counter.

### Open questions

None.

### For the lead: roadmap entries

`docs/roadmap/proposals/1501-F-1394.json`: F-1394 partial, and one follow-up, a run in time of the high-pressure flow.

## Addendum 2 (2026-12-25): the run `K/Tj`, and what was still open

**The finest mesh has two flows too.** Started from the jet of mesh B, K keeps the jet at the hub. So the statement "on K the air fills the duct" held for the starts tried, not for the mesh.

Hosted run 51772426518 (jobs Kj-T-1 and Kj-T-2, 9.9 hours of computation), the program of ADR 1427, made once, 3000 iterations; means over the last 1000.

| Run | Start | Verdict | Torque [N m] | Total [Pa] | Static [Pa] | Efficiency | Backflow | False part | y+ |
|---|---|---|---|---|---|---|---|---|---|
| `K/Tj` | `B/T`, the jet | **not settled** at 3000, no period found | 3.1018e-3 (2.989e-3 to 3.187e-3) | 28.793 | 15.180 (13.78 to 16.23) | 0.543 | 0.111 | 0.046 | 3.10 |
| `K/T`, for comparison | `K/U` | not settled at 6000, period 94 | 3.0552e-3 (2.879e-3 to 3.179e-3) | 30.825 | 22.571 (20.45 to 24.17) | 0.590 | 0 | 0.020 | 3.04 |

| Id | Limit | Result | Verdict |
|---|---|---|---|
| I3 | same end or two ends; the kind | torque +1.5 %, total rise -6.6 %, static rise **-7.39 Pa**; mean radius at 90 mm 30.2 mm, backflow over 37 % of the plane | **two ends**; jet at the hub |
| A1 | `<= 1e-3`; 0 to 1 | 2.3e-9; 0.543 | met |
| MU4 | P3 must fail | failed as it must | caught |

The static rise crept up from 13.3 Pa at the start and then stood: 15.07, 15.23 and 15.13 Pa over the last three stretches of 500 iterations. Nothing in the run points to a change of the flow. That it would still change after more iterations is not excluded.

At 90 mm the axial speed in five rings from hub to casing is 5.19, 5.46, 2.55, 0.05 and -0.66 m/s, the swirl 3.5, 4.0, 6.6, 7.3 and 7.0 m/s. The dynamic pressure at the outlet, averaged with the flow, is 17.3 Pa axial and 11.2 Pa swirl. These figures come from the script of addendum 1, not from the test.

**What this changes.** The outcome of the registered table stays, and no fourth mesh is made. The difference between the two flows does not shrink with the mesh: 6.7 Pa on B, 7.4 Pa on K. Neither flow is therefore a fault of the middle mesh.

**The test read all nine fields of the other runs** in the same hosted run. Mean radii, rings, kinds and pressures are those of addendum 1.

**Correction to addendum 1.** It gave the miss of W3 as up to 22.3 %. That was the largest value of the `upwind` fields only. With the `tvd_minmod` fields it is **27.5 %** (`B/T`, S3). W4 stays at 5.0 %. Both limits were missed before and are missed now.

**What I expected:** K leaves the jet, 60 %. Wrong.

**Decision: partial**, as in addendum 1, for the misses of W3 and W4. Not proven: which flow stands in time (F-1431), and everything else named there except the start of K.

Size (agent), actual: partial; 0; 0; 0; 30000

The last value is an estimate for this addendum alone.

### Open questions

None.

### For the lead: roadmap entries

`docs/roadmap/proposals/1501-F-1394.json` is renewed: the note and the gap no longer say that the run is open. Its follow-up is in the roadmap as F-1431 and is left out.
