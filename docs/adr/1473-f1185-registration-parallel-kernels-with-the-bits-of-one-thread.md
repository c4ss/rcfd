# ADR 1473: F-1185 registration: the default pressure and momentum kernels on several threads, with the bits of one

Status: **REGISTERED 2026-12-24, before any code of F-1185 was committed and before any run of its checks.** A first form of the sweeps (D1) had been tried in the working tree against made matrices, with 1 and 2 threads; what that showed is under "Tried beforehand". Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on [the brief](briefs/f1185-parallel-kernels.md) (`docs/adr/briefs/f1185-parallel-kernels.md`) and under `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1185-parallel-kernels` at a55a05f15 (lead-batch20-1223 with F-1376), called the base, scratch folder `E:/projects/cfd/w49i-work/f1185-scratch`.

Size (agent): partial; 0; 2; 0; 600000

## The work already done

Five branches of 2026-12-16 lie unmerged, each a part of this item: `f1185-scaling-profile` (ADR 1127), `f1185-parallel-ldu-kernels` (1128), `f1185-parallel-precond-sweeps` (1129), `f1185-parallel-amg-cycle` (1130), `f1185-parallel-fv-assembly` (1131). Their ADRs are on those branches only. All kept the bits; none was timed. What is taken over:

- 1127's finding that 75 to 82 % of L1 to L3 runs on one thread, so that all large serial parts must go together.
- 1128's and 1131's argument: a loop over faces that adds to two cells gives each cell its terms by ascending face, so the same sums cell by cell have the same bits. Here with one list of faces by cell for all of them, kept while the mesh lives.
- 1129's row form of `Ic0` and its condition on the face order. Not its schedule: it runs level by level and so left L1 and L2, whose levels hold about 200 rows, on one thread. D1 replaces it.
- 1130 left the Gauss-Seidel smoother on one thread; D1 covers it. 1128's question 2, the grain of the vector loops, is answered by D4.

## Time by part before the change

Clock reads only, in a copy of the base on a gate branch (Actions run 51526208565, `windows-latest`, AMD EPYC 9V74, 2 cores with 4 logical processors; median of 3 runs). M is the 121 572-cell fan sector of [ADR 1467](1467-f1376-registration-a-fan-sectors-steady-iteration-costs-less.md). Milliseconds a step at 1 thread, and the speed-up at 2 and at 4 threads:

| Part | L1 | L2 | L3 | M |
| --- | --- | --- | --- | --- |
| Ic0 sweeps | 819; 1.01, 1.00 | - | 900; 0.99, 0.98 | - |
| LDU product | 428; 1.02, 1.00 | 34; 0.97, 0.99 | 760; 1.00, 1.00 | 5; 1.03, 1.01 |
| Vector kernels (dot, axpy) | 303; 1.04, 1.35 | 46; 1.19, 1.48 | 380; 1.52, 1.97 | 17; 1.03, 1.30 |
| Krylov, own loops | 6; 0.89, 0.86 | 13; 0.97, 0.90 | 36; 0.99, 0.99 | 13; 1.64, 1.56 |
| Ilu0 sweeps | 33; 1.00, 1.01 | 126; 1.01, 0.99 | 193; 1.00, 1.00 | 49; 1.00, 0.99 |
| Ic0, Ilu0 set-up | 14; 1.00, 1.00 | 22; 1.01, 0.99 | 138; 1.01, 0.99 | 25; 1.03, 1.02 |
| CSR product outside the cycle | 16; 1.63, 1.96 | 74; 1.67, 1.86 | 106; 1.72, 1.94 | 91; 1.38, 1.46 |
| AMG set-up: products | - | 39; 1.12, 1.21 | - | 399; 1.14, 1.20 |
| AMG set-up: prolongator | - | 15; 1.19, 1.32 | - | 44; 1.17, 1.36 |
| AMG set-up: rest | - | 31; 1.01, 0.99 | - | 88; 0.99, 0.99 |
| AMG cycle: Gauss-Seidel | - | 132; 1.00, 0.97 | - | 188; 1.01, 1.01 |
| AMG cycle: products, vectors, coarse | - | 102; 1.31, 1.31 | - | 116; 1.11, 1.13 |
| LDU to CSR | 7; 1.08, 1.05 | 38; 1.01, 0.99 | 40; 1.00, 1.01 | 29; 1.04, 1.03 |
| Assembly (convection, diffusion, relax) | 46; 1.19, 1.31 | 57; 1.20, 1.22 | 567; 1.28, 1.45 | 58; 1.04, 1.17 |
| Gradients, limiter | 33; 1.02, 1.03 | 42; 1.00, 0.96 | 345; 0.99, 1.01 | 18; 1.00, 1.02 |
| Fluxes, pressure system | 31; 1.07, 1.12 | 64; 1.12, 1.17 | 102; 1.21, 1.30 | 33; 1.07, 1.10 |
| Turbulence, own loops | - | - | - | 47; 1.04, 1.04 |
| Engine, own loops | 76; 1.00, 0.98 | 81; 1.00, 0.98 | 294; 1.00, 0.99 | 60; 1.10, 1.10 |
| **Step** | 1812; 1.02, 1.06 | 919; 1.10, 1.11 | 3875; 1.09, 1.13 | 1280; 1.09, 1.14 |

At most 1.14 times faster with 4 threads. What runs on one thread whatever the pool: the sweeps of `Ic0`, `Ilu0` and Gauss-Seidel (45, 28, 28 and 18 %), the product by faces, all set-up but the sparse products, gradients, the conversion to CSR, the loops of the engines. The products of the hierarchy use the pool only on levels above 32 768 rows; the level of 6767 rows of M forms 140 million terms on one thread.

## Tried beforehand

The sweeps of D1 on a 400 x 400 and a 100 x 100 x 100 grid on this machine, other work running: with 2 threads `Ic0` took 0.65 and 0.55 of the time of 1, `Ilu0` 0.56 and 0.65, with the same bits. Matrix entries read in the order of the mesh made the 3D sweeps slower than on one thread, so D1 stores them in the order of the tiles. The constants of D1 were chosen there.

## Design

No result may depend on the number of threads. Each change keeps, for every number stored, the operations and their order.

**D1, sweeps in tiles** (`wave.rs`). In a forward sweep row `i` needs the new values of its neighbours before it. The rows are cut into strips of consecutive rows, and by level (1 + the highest level among the neighbours before the row) into bands. A row's neighbours before it lie in no later strip and no later band. So a tile (strip, band) may run when the tile before it in its strip and the same band of the strip before are done, for any matrix. Threads take ready tiles; a thread that finds none looks again and never blocks another, so one thread alone finishes a sweep that others have not joined. The backward sweep takes the tiles in reverse. Values pass through atomics (`Relaxed`, with `Release` and `Acquire` on the count of finished tiles), as `unsafe` is forbidden here. A pattern in which a row after `i` does not depend on it although `i` reads it takes the old loop. Used by `Ic0` and `Ilu0` (factorisation and sweeps) and by the Gauss-Seidel smoother of the hierarchy. The tiles are kept for the last patterns.

**D2, faces by cell** (`rows.rs`). For each addressing the faces of every cell in ascending order, built once and kept while the addressing lives. With it cell by cell: the product of an `LduMatrix`, its `H` operator, its sums of magnitudes, its conversion to CSR, and in rcfd-fv the gradients, divergence and the scatter of the assembly.

**D3, work, not rows** (`matrix.rs`, `amg.rs`). A sparse product goes to the pool by its number of terms. Strength, filter and spectral radius of a level by rows on the pool.

**D4, vector loops.** The three updates and the norm at the end of a CG step in one pass over the same chunks; the loops of BiCGStab in chunks on the pool. The chunk of 4096 entries, which fixes the order of every sum, stays.

**D5, what is left** in the engines (`simple.rs`, `pimple.rs`, `sst.rs`), where a loop over cells or faces writes one entry each and the table for the tip shows it large enough.

One thread keeps the present loops, so its time should not change.

**Estimate** at 4 threads on 2 cores: a part that moves to the pool gains 1.8, as the CSR product does. L1 0.57, L2 0.65, L3 0.62, M 0.66 of the time of 1 thread. At 16 threads on 8 cores, gains of 4 to 6 for the sweeps and products and 10 to 15 % left on one thread: 0.3 to 0.4.

## Checks

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| T0 | by part | the table above for the tip, same runner type | given | the brief | given | none | unchanged default output |
| L1 | D1 | `Ic0` (factor, sweeps), `Ilu0` (factor, sweeps) and one cycle of the hierarchy against copies of the present loops in the test, at 1, 2, 3, 4 and 16 threads: 2D and 3D grids, a grid with its cells renumbered at random, a random symmetric pattern, a grid with periodic links, a pattern that is not symmetric, a face order in which the loops are no sweeps | 0 values with other bits | tolerance table, bit-identity | 0 | exact | code verification |
| L2 | D2 | product, `H` operator, sums of magnitudes, relaxation, CSR of an `LduMatrix` that is not symmetric, against copies of the present loops, at 1, 2, 3, 4 and 16 threads; two addressings in turns | 0 values with other bits | as L1 | 0 | exact | code verification |
| L3 | D3 | `hierarchy_bits_f1376` unedited; and all levels of a hierarchy whose third level has many terms, at 1, 2, 3, 4 and 16 threads | 0 values with other bits | as L1 | 0 | exact | code verification |
| G1 | D2 | gradients, limiter, divergence, corrected flux, convection and diffusion on a skewed 3D mesh and a fan sector: 1 thread (the present loops) against 2, 3, 4 and 16 | 0 values with other bits | as L1 | 0 | exact | code verification |
| N1 | built at all | with 4 threads `Ic0` and `Ilu0` of a 400 x 400 grid and of a 60 x 60 x 60 grid sweep in tiles; with 1 thread not | as stated | the brief | as stated | exact | code verification |
| B2 | same results | digests of L1 to L3 (`large_mesh_bench`) at 1, 2, 3, 4 and 16 threads | those of ADR 1096: `55395195cb5a7303`, `007cc333ed9869d3`, `7d5336325385940c` | acceptance | equal | exact | unchanged default output |
| B3 | same results | digest of all fields, flux and monitors of M and M2 (14 iterations) and of the shipped sector (100), base at 1 thread against tip at 1, 2, 3, 4 and 16 | equal | acceptance | equal | exact | unchanged default output |
| V4 | 4 threads | hosted, 6 jobs, 5 rounds in turns: median run time of the tip at 4 threads over its median at 1; the median of the jobs' ratios, for each of L1, L2, L3 | `<= 0.70` | brief: a 4-thread limit from the parts | 0.57, 0.65, 0.62 | 1.08 | unchanged default output |
| V4M | 4 threads, fan | the same for M, mean of iterations 5 to 14 | `<= 0.75` | as V4 | 0.66 | 1.14 | unchanged default output |
| V1 | one thread not slower | same runs: tip at 1 thread over base at 1 thread, for each of L1, L2, L3, M | `<= 1.05` | tolerance table, run time | 1.00 | 1.05 | unchanged default output |
| V16 | 16 threads | on the maintainer's machine when it is quiet, by one script: medians of 5 runs of the tip at 16 threads over 1 thread, for each of L1, L2, L3 | `<= 0.5` | acceptance | 0.3 to 0.4 | 1.25 | unchanged default output |
| R1 | unchanged | unedited: `baseline_hashes` with 1 and with 4 threads; all of rcfd-linalg; `--lib` of rcfd-fv, rcfd-turb and rcfd-post; rcfd-fv `amg_reuse_pressure_adr1098`, `pressure_matrix_shared_f1225`; rcfd-turb `f207_channel_les`, `sst_true_seams_f1252`; rcfd-fem `si_amg`; rcfd-api `fan_sector`, `fan_cgrid_case`, `fan_iteration_f1376`, `large_mesh_bench_f1129`, `rotor_interface`, `cancel_inside_lag_f1303`; rcfd-cli `serve_cancel_f1281` | 0 failed; a failure is shown on the base too | rule 3 | 0 | exact | unchanged default output |
| Q | rules | rustfmt, clippy of the crates touched, `process_report.py --check`, `docs_site`, `git apply --check` of all mutation patches | clean, but for generated pages | rules 7, 9 | clean | exact | code verification |

V4 and V1 come from one workflow on a gate branch of this item, as in ADR 1467: base and tip built in each job, the order of tip at 4, tip at 1 and base at 1 reversed every round, digests compared in every run. Every job that ends counts; one that breaks off for a cause outside the code is started again once, recorded. Recorded, not judged: the tip at 2 threads, the base at 4.

### Mutations

MA a tile does not wait for the strip before: L1. MB inside a tile a backward sweep takes the rows forward: L1. MC the test of the pattern (a row that `i` reads but which does not depend on `i`) is left out: L1. MD the faces of a cell descending: L2, G1. ME the kept tiles are used without comparing the pattern: L1. MF the CSR takes the owner's value on both sides of a face: L2. MG no tiles are ever made: N1. **MB, MD and ME are committed beside the tests.** MA is a race: it counts as caught when it fails at least once in 5 runs.

## Decision rule

**done** when every row is met in its registered run and every mutation is caught. While V16 has not run the item is **partial**. If V4, V4M, V1 or V16 is missed the changes stay, since they give the same bits, and the item is partial with the number. A value with other bits stops the change that made it.

## Not covered

Runs over several processes (rcfd-dist); the GPU; solid solvers; Linux and macOS timings; the parts before the first step (mesh, wall distance); machines with more than 16 logical processors; memory, which grows by the lists of D1 and D2.
