# ADR 1787: F-1722 registration: the solve of the mesh displacement does not lose with threads

Status: **REGISTERED 2026-12-31: the measurement of step 1 only, before any run of it.** The limits of steps 2 and 3 are not known yet. They are registered here by amendment after step 1 has been read, and before any run that judges them. Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1722-displacement-threads.md` ([the brief](briefs/f1722-displacement-threads.md)). Rules: `docs/process/agent-rules.md`, version 10. Branch `f1722-displacement-threads` on top of [ADR 1772](1772-f1688-registration-the-displacement-of-a-stretched-mesh-is-solved-until-its-cells-stand-still.md).

Size (agent): partial; 0; 0; 1; 60000

## The fault

On 105,456 tetrahedra the solve of the mesh displacement is 85 to 95 percent of a compressible step, and it takes 19 percent (Linux) and 36 percent (Windows) longer with 4 threads than with one ([ADR 1679](1679-f1594-registration-the-moving-compressible-step-on-several-threads.md)). Why is not known.

## What the code does

For each direction `smooth` makes up to six passes. Each one builds the matrix and the factor of `Ic0` anew, solves with conjugate gradients and takes a gradient for the next. The matrix belongs to the first mesh, so only the right side changes, over the passes and over the steps.

**A calculation, not a measurement.** The rule of [ADR 1473](1473-f1185-registration-parallel-kernels-with-the-bits-of-one-thread.md) that decides whether the sweeps run in tiles, worked out by a script for this mesh: with 2 threads the expected gain is 1.33 and it needs 1.5, so the sweeps stay on one thread; with 4 threads it is 1.79 and tiles are used.

## Steps

1. **Measure**, with `crates/rcfd-fv/examples/displacement_solve_bench.rs` and no change of the library.
2. **Keep the matrix and the factor** over the passes, and over the steps while the mesh is the same. If step 1 shows that assembly, factor and lists together take less than 5 percent of the solve at every number of threads, this step is dropped and that is said here.
3. **Choose serial or parallel once per solve**, by a limit taken from step 1.

Steps 2 and 3 must give the bits of today at every number of threads.

## Step 1

| Part | What is timed |
|---|---|
| `parts` | the passes made again from public functions: assembly, factor, lists for the product, product, sweeps, the other vector loops of the solver, gradient |
| `whole` | `MovingMesh::points` on the pool, and in the same process on a pool of one thread: what step 3 can reach |
| `once` | five steps with a solve in every step and with one solve per direction of motion ([ADR 1685](1685-f1600-registration-one-smoothing-solve-per-direction-of-motion.md)), `laplacian`, `inverse_volume` 1 and `inverse_distance` 2 |

Boxes of 48,000, 105,456 and 235,824 tetrahedra (`once`: the first only), at 1, 2 and 4 threads, three rounds, the order of the threads reversed every round; one job each on `ubuntu-24.04` and `windows-latest`. The median of the rounds is read. Two jobs say which way it goes and judge no limit of time.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| S1 | the parts are the solve | `total_ms` of `parts` over `pool_ms` of `whole`, each size, system and number of threads, medians | 0.8 to 1.1 | `parts` leaves out the fit at the points | 0.95 | 2 | code verification |
| S2 | same bits | digests of `parts` and of `whole` over the threads, within a system; `same_bits` | equal | ADR 1473 | equal | exact | code verification |

If S1 fails, the parts are not read as those of the solve.

## Not covered

More than 4 threads, other meshes than this box, another numbering of the cells or another preconditioner. The last two would change bits.
