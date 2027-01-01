# ADR 1869: F-1813 registration: a step in time on a mesh with fine wall layers is not affordable

Status: **REGISTERED 2027-01-01, before any code and any run of this item.** What had been seen by then is under "Seen before".

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1813-step-in-time-with-wall-layers.md` ([the brief](briefs/f1813-step-in-time-with-wall-layers.md)). Rules: `docs/process/agent-rules.md`, version 10.

Size (agent): partial; 0; 0; 1; 132853

## Seen before

F-1789 (ADR 1845): a square bend in bricks with 22 fine wall layers, first cell at y+ about 1, aspect ratio of cells above 1000, `k_omega_sst`. With `pimple`, `bdf2`, 2 outer passes and 2 correctors one step took 429 s on 4 threads. With up to 10 passes, or with consistent correctors, no step ended in 900 s, also with the relative tolerance of momentum and pressure at 1e-3. On the same kind of mesh with 48,598 cells no step ended within 40 s, while a steady iteration takes about 0.2 s. Nothing was printed about the linear solves.

Read in the code: in time the pressure is solved by conjugate gradients with an algebraic multigrid preconditioner (above 2000 cells) to 1e-7 of its start, at most 3000 iterations, and momentum to 1e-8, at most 500. The steady solver asks for much less.

**Suspicion:** the pressure solve, or the momentum solve, runs into its cap without converging.

## Part A: what a step spends its time on

A trial build, not for main, prints for every linear solve: the place in the code that asked for it (pressure, momentum, k, omega), solver and preconditioner, iterations, first and last residual, converged or not, seconds. Linux, 4 threads, one run at a time.

Two meshes of the bend with about the same number of cells:

- **L**: 4 cells over the height and 22 layers at every wall, 48,598 cells.
- **N**: equal cells without layers, as near to that number as the mesh allows.

| Run | Meshes | What |
|---|---|---|
| A0 | L, N | steady, `simplec`, 300 iterations; it gives the start of the others |
| A1 | L, N | 3 steps in time, setting a of ADR 1845 (`bdf2`, 2 passes, default solves), step 0.1 |
| A2 | L, N | as A1, relative tolerances of momentum and pressure 1e-3 |
| A3 | L | as A1, step 0.01 |
| A4 | L | as A1, laminar |

A run that has not ended after 20 minutes is stopped; what it printed by then counts.

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| A-1 | of every run: seconds a step or iteration, cells a second, share of each kind of solve and of the rest | reported | no limit | pressure above 80 percent on L | none | solution verification |
| A-2 | solves that end at their cap without converging, and the residual they reach | reported | no limit | most pressure solves of A1 on L | none | solution verification |
| A-3 | seconds printed for the solves and the rest against the time of the run | at least 90 percent of the time of the step is named, the rest as "not in a solve" | a diagnosis that misses more names nothing | 98 percent | none | code verification |

**Reading, fixed now.** The cause is the kind of solve that takes more than half of the time of A1 on L, if its time per cell there is at least 5 times that on N. If it ends at the cap, the question is the solver or its preconditioner on thin cells. If it converges, the question is the tolerance, and A2 shows what looser ones gain. If no kind takes half, the time outside the solves is looked at next. If L and N cost about the same, the layers are not the reason.

Nothing is repaired in part A. A repair is registered here as an amendment before it is written, off by default if it changes a result.

**Not covered.** Moving meshes, tetrahedra, the graphics card, other turbulence models.

## Amendment 1, 2027-01-01, before the run of part A

- **A4** starts from a laminar steady run of its own, 300 iterations: a laminar case may not start from a turbulent state.
- **N** has 21 by 21 cells over the section, 51,597 cells.
- **Seen while the script was tried** with an ordinary program (2 threads, starts after only 3 steady iterations, whole runs of one step with reading and writing): on N, A1 took 4 s and A2 3 s. On L no step of A1, A2 or A4 ended within 12 s, while A3 (step 0.01) ended after 12 s. So the turbulence model is not needed for it, and a looser tolerance does not obviously cure it. The estimates above stay as written.

## Results of part A, 2027-01-01

[Run 53184724779](https://github.com/c4ss/rcfd/actions/runs/53184724779) (Linux, 4 threads, branch `gate/f1813-a`). All runs ended.

**The suspicion is wrong: no solve of any run ended at its cap, all converged.** In time the pressure needs 8 to 14 iterations of 3000 allowed (4 to 7 with tolerance 1e-3), momentum at most 10 of 500.

| | L, with layers, 48,598 cells | N, without, 51,597 cells |
|---|---|---|
| A0, steady iteration | 0.113 s | 0.151 s |
| A1, the three steps themselves, without the estimates below | 2.2 s each | 0.44 s each |
| A1, pressure: median of iterations in a solve | 12 | 9 |
| A1, pressure: time of an iteration for each cell | 582 ns | 82 ns |
| A1, share of the pressure in the time of the run | 93 percent | 59 percent |
| A1, whole run | 58 s | 8 s |
| A2, tolerances 1e-3, whole run | 27 s | 5 s |
| A3, step 0.01, whole run | 14.5 s | |
| A4, laminar, whole run | 49 s | |

**By the reading fixed above:** the pressure takes more than half of A1 on L, and its time for each cell there is 11.6 times that on N. So it is the cause. It converges, so the question would be the tolerance, and A2 gains a factor of 2. But that reading did not foresee what the numbers show: two other things cost more.

**1. An estimate at the start, not the steps, takes most of these short runs.** The setup rule SV301 (`solver.pressure_lag_check`, on by default) tests the stability of the pressure coupling by up to 60 repetitions of the pressure part of a step before the run, and looks again in a later step. Of the 148 pressure solves of A1 on L, 12 belong to the three steps and 136 to the estimates. Without them the three steps take about 6.6 of the 58 seconds. The estimates come once at the start and then rarely (at most five looks and one more for each 500 steps), so a long run hardly feels them. A short one is judged wrongly.

**That corrects ADR 1845:** its 429 s a step were measured over two steps and hold these estimates. The true price there is lower, by a factor that was not measured.

**2. One iteration of the pressure costs seven times as much on thin layers.** In time the preconditioner is a multigrid. Its first coarse level has 29 percent of the cells on L and 12 percent on N. The cycle visits each coarser level twice as often as the one above it, so levels that do not shrink fast are paid for many times. That this is the reason is an inference from the code and the level sizes. The steady solver uses an incomplete factorisation instead: 55 iterations to 1e-3 at 11 ns for each cell, that is 0.03 s a solve, where the multigrid takes 0.15 s on L for the same tolerance. On N it is the other way round: 0.06 s against 0.02 s.

**A-3 is missed in part.** Of the time, 95 to 97 percent is named in the runs in time on L, but 75 and 84 percent on N, and 47 to 55 percent in the steady runs. The rest lies outside the linear solves. For the runs on L that decide, the limit is held.

## Amendment 2, 2027-01-01, before its runs: part B, where the time of a multigrid iteration goes

A second trial build, not for main. It prints for every level its size, its entries and the time spent on it. Meshes, starts and step 0.1 as in A1, tolerances as they are, 5 steps, `pressure_lag_check = "off"`, so that only steps are timed.

| Run | Meshes | Changed |
|---|---|---|
| B0 | L, N | nothing |
| B1 | L, N | incomplete factorisation in place of the multigrid |
| B2 | L, N | each coarser level visited once (V-cycle) |
| B3 | L | one thread |
| B4 | L | connections counted as strong from 0.25 on in place of 0.08 |

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| B-1 | of every run: seconds a step, iterations and seconds of a pressure solve, time and entries of each level | reported | no limit | B2 three times faster than B0 on L | none | solution verification |
| B-2 | every pressure solve converges to the tolerance asked for | all | otherwise the times do not compare | all | none | code verification |
| B-3 | pressure at the inlet after 5 steps against B0 | 1e-5 relative | a hundred times the tolerance of the solve | 1e-7 | 100 | solution verification |

**Reading, fixed now.** A change is a candidate for a repair if a step on L takes at most half the time of B0 and a step on N at most 1.2 times. If only B1 does it on L, the candidate is a choice by mesh. If none does, the time of the levels says where to look next. A repair is registered before it is written.
