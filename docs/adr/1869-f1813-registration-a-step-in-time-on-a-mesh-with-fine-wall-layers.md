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
