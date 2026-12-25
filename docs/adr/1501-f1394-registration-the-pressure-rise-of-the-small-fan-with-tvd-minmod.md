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
