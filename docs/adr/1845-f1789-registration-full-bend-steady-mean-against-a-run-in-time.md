# ADR 1845: F-1789 registration: a full bend, the mean of a steady run against a run in time

Status: **REGISTERED 2027-01-01, before any case or run of this item.** No run is started before the lead has decided on the cost below.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Branch `f1789-bend-in-time`, on `main` 4e8d1b769. Rules: `docs/process/agent-rules.md`, version 10.

Size (agent): medium, one pull request. Nothing in the program changes.

## Question

A steady run that does not come to rest swings around a mean. May a user trust that mean?

## What was seen

A square duct (side 1, mean speed 1, Reynolds 1e5) with a bend of 90 degrees of radius 1.0 on the centre line, 1 before it and 3 behind it, uniform inflow. `k_omega_sst`, `simplec`, `linear_upwind` with `barth_jespersen`, 22 layers from 2e-4 on the walls, 20 cells over the height. "Half" has a plane of symmetry in the middle, "full" has four walls. Runs [53064297505](https://github.com/c4ss/rcfd/actions/runs/53064297505) (half) and [53096843117](https://github.com/c4ss/rcfd/actions/runs/53096843117) (full), made for F-1747; that item is parked and its record is not on `main`.

| | bricks, half | bricks, full | tetrahedra, half | tetrahedra, full |
|---|---|---|---|---|
| loss coefficient, mean of the last 300 iterations | 0.4192 | 0.4320 | 0.4229 | 0.4394 |
| velocity residual at the end | 1.4e-7 | 5.0e-3 | 1.3e-4 | 5.6e-3 |
| loss in the last 1000 iterations, lowest to highest | converged after 857 | 1.3 percent | below 0.01 percent | 2.8 percent |
| strongest period, iterations | | 29 | | 20 |

- **The full model leans.** Its flow is not its own mirror image across the middle plane: rms distance 0.25 (bricks) and 0.27 (tetrahedra) of the mean speed. It is as large in the mean of 15 states as in each of them, so the flow stays on one side. In bricks the loss stands at the half model's value for 600 iterations before it leaves it.
- **It swings and does not drift.** The residual stays at its height from about iteration 1500 on. Means over 250 iterations agree within 0.05 percent over the last 2000.
- **Where** (tetrahedra, iteration 4000 against 4300; for bricks only one state is stored): the velocity changes most on the inner side from the second half of the bend to two widths behind it. Rms in the core 0.010 in the second half of the bend, 0.030 within half a width behind it, then 0.016, 0.005 and 0.001 up to the outlet; 0.0001 or less before the bend and in its first half.

Iterations of a steady solver are not times, so neither the period nor the swing says anything about the real flow. Whether the lean is chosen by the start or pushed by the program is the subject of run 53112368938, which was still going when this was written. Should the program push it, this item waits for that repair.

## Plan

**A. The coarsest mesh that swings.** The same bend, full, in bricks, steady, 4000 iterations, with 10 and 14 cells over the height; the layers stay. A mesh counts as swinging when the median velocity residual of the last 1000 iterations is above 1e-3 and the loss in them differs by at least 0.3 percent from lowest to highest. The coarsest such mesh is taken, otherwise 20 cells. The half model runs on the same mesh. **The steady mean and the half model's loss are then those of that mesh;** 0.4319 and 0.4192 belong to 20 cells.

**B. In time.** `pimple`, `bdf2`, two outer iterations, same schemes, started from the steady state by `--restart-from`. Step 0.4 of a cell length at mean speed: 0.04, 0.028 or 0.02 with 10, 14 or 20 cells. One passage is the length of the centre line over the mean speed, 5.57. The first 3 passages are dropped, the next 20 are averaged.

**C. Half the step,** continued from the end of B, 1 passage dropped and 10 averaged.

**The error of the mean.** The 20 passages are cut into 10 blocks of 2. The error is 2.26 times the standard deviation of the block means over the root of 10 (Student, 95 percent, 9 degrees of freedom). If neighbouring blocks correlate by more than 0.5, the blocks are made twice as long and the factor is 2.78 (5 blocks).

## Rows

| Id | What | Limit | Basis | Type |
|---|---|---|---|---|
| T1 | error of the mean in time | 0.5 percent of it | a third of what T3 has to tell apart | precondition |
| T2 | mean with half the step against B | 0.5 percent plus both errors | as T1 | solution verification |
| T3 | steady mean against the mean in time | 1 percent plus the error | the full and half model differ by 3 percent at 20 cells; 1 percent leaves that visible | the question |
| T4 | mean in time above the half model's loss | at least 1 percent plus the error | half of the smallest gain seen, rounded down | whether the lean is there in time |
| T5 | the lean, speed at `z > 0.5` less that at `z < 0.5` behind the bend: how often it changes sign in the 20 passages | reported | | diagnosis |

If T1 is missed, B is lengthened once by 20 passages; if it is missed again, the item ends as "not decided". A row that is missed is recorded as missed.

**How it is read**

- T3 holds: on this bend the steady mean gives the loss within 1 percent of a run in time. The docs say that, with the swing as the sign to look for and the mean over at least 10 periods as the way.
- T3 is missed: the steady mean is not to be trusted for such a flow, and the docs say by how much it was off.
- T4 is missed: the lean is a thing of the steady solver, and a half model is as good as a full one here.

## Cost

Measured: bricks of 399,600 cells took 76 minutes for 4000 steady iterations on a hosted Linux machine with 4 threads, 1.15 s an iteration. **Assumed, not measured:** one step in time with two outer iterations costs as much as 3 steady iterations, and the cost goes with the number of cells.

| Mesh | Cells, about | Steps in B | A and half model | B | C | In all, hours |
|---|---|---|---|---|---|---|
| 10 cells | 150,000 | 3200 | 0.6 | 1.2 | 1.1 | 3 |
| 14 cells | 240,000 | 4600 | 1.5 | 2.6 | 2.5 | 7 |
| 20 cells | 400,000 | 6400 | 1.5 | 6.1 | 5.8 | 13 |

The assumption may be wrong by a factor of 2 either way, and a lengthening for T1 adds B once more. A job may last 5.75 hours, so the last line needs at least three jobs, continued from checkpoints. Each step ends before the next one is started, and the first 50 steps of B give the true price.

## Not covered

One bend, one Reynolds number, one turbulence model. A run in time with `k_omega_sst` resolves no turbulence: it is the same set of equations without the steady shortcut, and no measurement. Tetrahedra. A developed inflow: the round pipe of F-1781 with 40 diameters before the bend came to rest as a full model in its first run (53114409169, radius 1.0, `upwind`), so a full model need not swing.

## Amendment 1, 2027-01-01, before any run: the rows in the form of rule 14

`scripts/process_report.py --check` found the table above without the columns of rule 14, no brief, and a size line without its five values. Limits and plan are unchanged. The brief is filed as `docs/adr/briefs/f1789-full-bend-steady-mean-against-a-run-in-time.md` ([the brief](briefs/f1789-full-bend-steady-mean-against-a-run-in-time.md)). Size in the form of rule 17: partial; 0; 1; 1; 86135.

The estimates are guesses: no run in time of this bend exists.

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| T1 | error of the mean in time | 0.5 percent | a sixth of the 3 percent between full and half model, run 53096843117 | 0.3 percent | 1.7 | solution verification |
| T2 | mean with half the step | 0.5 percent plus both errors | as T1 | 0.3 percent | 1.7 | solution verification |
| T3 | steady mean against the mean in time | 1 percent plus the error | a third of the same 3 percent | 0.5 percent | 2 | solution verification |
| T4 | mean in time above the half model | at least 1 percent plus the error | a third of the same 3 percent | 3 percent | 3 | solution verification |
| T5 | changes of sign of the lean | none, reported | no limit | 0 | none | solution verification |

## Amendment 2, 2027-01-01, before any run: what is released, and when a coarse mesh may speak for the fine one

**Released by the lead:** part A (the search) and the line of 10 cells, after run 53112368938 has been read and only if the program does not itself choose the side of the lean. If 10 cells do not swing, the item stops after the search with 14 cells and the lead decides again. 20 cells are not released.

**A further condition on part A.** An answer from a coarser mesh carries over only if its steady flow swings at the same place and leans like the one with 20 cells. So the steady runs store states at iterations 3400, 3700 and 4000, and a mesh is taken only if all of these hold for the change of velocity between them, core only, both pairs:

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| A1 | section with the largest rms change | between the middle of the bend and two widths behind it | the 20-cell run with tetrahedra, "Where" above | half a width behind | none | solution verification |
| A2 | in that section, rms change of the inner half over that of the outer half | above 1 | the same | above 1 | none | solution verification |
| A3 | rms change before the bend over the largest | at most 0.1 | the same: 0.0001 against 0.030 | 0.003 | none | solution verification |
| A4 | largest rms distance from the own mirror image | 0.13 to 0.38 of the mean speed | half to one and a half times the 0.25 of 20 cells in bricks | 0.25 | none | solution verification |

The place at 20 cells is known from tetrahedra. For bricks with 20 cells only one state was stored; if run 53112368938 or a later one gives two, the place in bricks is added here as a finding and the limits stay.

A mesh that swings and misses one of A1 to A4 is not used for part B. That is then reported as "swings, but not like the finer mesh".

## Note, 2027-01-01, before any run: the opposite starts, and the place of the swing in bricks

Run [53112368938](https://github.com/c4ss/rcfd/actions/runs/53112368938), 20 cells, bricks; told in full in ADR 1803 (branch `f1747-half-models`). Starts with a flow across of 0, +0.05 and -0.05 lean by -0.153, +0.152 and +0.151, with losses of 0.43193, 0.43195 and 0.43188. So both sides exist and are equal, but the sign of the start does not choose between them. A fixed push of the program is not seen; that its small unevenness picks the side is certain for the start without a flow across, and its size is not measured. Whether the condition of amendment 2 is met by this is for the lead to say. No run is started.

The place in bricks, from the two runs that lean to the same side: the change is largest 0.5 to 1 width behind the bend (rms 0.013 in the core, 0.018 in its inner half against 0.003 in its outer half), and 1e-5 before the bend. So the bricks with 20 cells themselves lie inside A1, A2 and A3, and with 0.25 inside A4. The limits stay.
