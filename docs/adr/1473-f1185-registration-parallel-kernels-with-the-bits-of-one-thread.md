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

## Addendum 1 (2026-12-24): results

Code at 6ed354daa; nothing in `crates/` changed after it. Rows L1 to R1 ran on this machine, V4, V4M and V1 on hosted runners, all from that code.

| Row | Limit | Measured | Met |
| --- | --- | --- | --- |
| T0 | given | table below | given |
| L1 | 0 values with other bits | 0 | yes |
| L2 | 0 | 0 | yes |
| L3 | 0 | 0; `hierarchy_bits_f1376` passes | yes |
| G1 | 0 | 0 | yes |
| N1 | tiles at 4 threads, none at 1 | as stated | yes |
| B2 | the three digests of ADR 1096 | equal at 1, 2, 3, 4 and 16 threads | yes |
| B3 | equal to the base at 1 thread | M `6f1fd5e36ba2da9a`, M2 `820e82f5cb4a5c61`, shipped sector `6727a5c4f418bc48`; equal at 1, 2, 3, 4 and 16 threads | yes |
| V4 | `<= 0.70` each | L1 0.640, L2 0.677, L3 0.571 | yes |
| V4M | `<= 0.75` | 0.657 | yes |
| V1 | `<= 1.05` each | L1 1.019, L2 0.970, L3 0.985, M 0.989 | yes |
| V16 | `<= 0.5` each | **not run** | open |
| R1 | pass | all pass | yes |
| Q | clean | rustfmt, clippy, docs site and all 596 mutation patches clean; `process_report.py --check` names only `docs/adr/index.md`, which the lead generates | yes |

V4, V4M and V1 (Actions run 51550835842, `windows-latest`, 2 cores with 4 logical processors, 5 rounds). For each case: tip at 4 threads over tip at 1, then tip at 1 over base at 1:

| Runner | L1 | | L2 | | L3 | | M | |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| AMD EPYC 7763 | 0.622 | 1.019 | 0.689 | 0.984 | 0.607 | 0.982 | 0.671 | 0.976 |
| AMD EPYC 7763 | 0.658 | 1.018 | 0.689 | 0.970 | 0.598 | 0.969 | 0.668 | 1.005 |
| AMD EPYC 9V74 | 0.586 | 1.026 | 0.653 | 0.970 | 0.573 | 0.989 | 0.658 | 0.973 |
| AMD EPYC 9V74 | 0.576 | 1.021 | 0.656 | 0.976 | 0.568 | 0.988 | 0.651 | 0.984 |
| Intel Xeon 6973P-C | **0.777** | 1.016 | 0.685 | 0.969 | 0.503 | 1.007 | 0.657 | 1.005 |
| Intel Xeon 8573C | 0.668 | 1.004 | 0.669 | 0.970 | 0.520 | 0.975 | 0.644 | 0.994 |
| **Median** | **0.640** | 1.019 | **0.677** | 0.970 | **0.571** | 0.985 | **0.657** | 0.989 |

One job alone is above 0.70: L1 on the Xeon 6973P-C. The limit is on the median of the jobs, as registered. L1's sweeps are short (160 000 rows, 0.6 ms each), so threads wait for each other most there. Recorded, not judged: the tip at 2 threads takes 0.74 to 0.91, 0.76 to 0.89, 0.62 to 0.69 and 0.72 to 0.76 of its time at 1; the base at 4 threads took 0.95 to 1.08, 0.86 to 0.92, 0.84 to 0.92 and 0.85 to 0.90 (medians 0.96, 0.88, 0.89, 0.88).

### T0, the tip by part

Actions run 51557625849, AMD EPYC 7763, clock reads added, median of 3 runs. Milliseconds a step at 1 thread, and the speed-up at 2 and at 4 threads. A second job, on a Xeon 8573C, gave 1.55, 1.52, 1.91 and 1.57 for the step at 4 threads. The table of the base came from an EPYC 9V74, so compare the speed-ups, not the times.

| Part | L1 | L2 | L3 | M |
| --- | --- | --- | --- | --- |
| Ic0 sweeps | 932; 1.07, 1.46 | - | 1052; 1.33, 1.40 | - |
| LDU product | 450; 1.48, 1.97 | 35; 1.55, 1.58 | 799; 2.11, 2.34 | 5; 1.40, 1.29 |
| Vector kernels (dot, axpy) | 369; 1.20, 1.54 | 56; 1.27, 1.58 | 473; 1.68, 2.48 | 20; 1.06, 1.23 |
| Krylov, own loops | 6; 0.69, 0.62 | 15; 0.62, 0.72 | 40; 0.90, 0.93 | 13; 1.13, 1.19 |
| Ilu0 sweeps | 36; 1.49, 1.95 | 138; 1.45, 2.24 | 210; 1.67, 2.05 | 56; 1.44, 1.99 |
| Ic0, Ilu0 set-up | 16; 1.54, 1.57 | 28; 1.90, 2.00 | 157; 1.04, 1.11 | 30; 1.95, 2.00 |
| CSR product outside the cycle | 14; 1.29, 1.53 | 69; 1.10, 1.44 | 99; 1.44, 1.70 | 99; 1.45, 1.80 |
| AMG set-up: products | - | 58; 1.40, 1.75 | - | 476; 1.60, 1.92 |
| AMG set-up: prolongator | - | 20; 1.28, 1.68 | - | 60; 1.70, 2.45 |
| AMG set-up: rest | - | 37; 0.97, 0.99 | - | 91; 1.13, 1.14 |
| AMG cycle: Gauss-Seidel | - | 152; 1.16, 1.27 | - | 180; 1.00, 1.00 |
| AMG cycle: products, vectors, coarse | - | 110; 1.15, 1.12 | - | 129; 1.33, 1.38 |
| LDU to CSR | 9; 1.91, 1.95 | 46; 2.15, 2.25 | 52; 0.94, 0.95 | 37; 2.69, 1.74 |
| Assembly (convection, diffusion, relax) | 52; 1.26, 1.32 | 63; 1.24, 1.31 | 640; 1.41, 1.60 | 67; 1.11, 1.17 |
| Gradients, limiter | 38; 2.15, 2.57 | 48; 1.94, 2.28 | 389; 2.32, 2.81 | 18; 0.81, 0.88 |
| Fluxes, pressure system | 32; 1.22, 1.38 | 68; 1.19, 1.36 | 111; 1.31, 1.53 | 40; 1.13, 1.16 |
| Turbulence, own loops | - | - | - | 56; 1.57, 2.00 |
| Engine, own loops | 76; 0.96, 1.06 | 69; 1.11, 1.09 | 212; 1.16, 1.20 | 59; 1.14, 1.14 |
| Other | - | - | - | 3; 0.90, 0.96 |
| **Step** | 2029; 1.19, 1.55 | 1014; 1.27, 1.44 | 4224; 1.52, 1.71 | 1438; 1.34, 1.49 |

What still does not scale, and why:

- **Gauss-Seidel on M (12 % of the iteration) and half of it on L2.** The coarse levels are chains: 34 000 rows in 8000 levels, where at most a few rows are ready at once. No order of work with the same bits helps them. Another smoother or a colouring would, with other bits.
- **Rest of the hierarchy set-up**: the aggregates are formed one after the other, each depending on those before.
- **The engine's own loops**: sums whose order is fixed, and loops over the boundary, each too small to matter alone.

### Mutations

| Mutation | Row | Caught by |
| --- | --- | --- |
| MA | L1 | first run of 5: `Ic0`, plane, 2 threads |
| MB | L1 | `Ic0`, plane, 2 threads |
| MC | L1 | `Ilu0`, entries above the diagonal alone |
| MD | L2, G1 | product, plane; residual, skewed mesh |
| ME | L1 | `Ilu0`, cells renumbered at random |
| MF | L2 | product by row, plane |
| MG | N1 | 400 x 400 grid at 4 threads |

MB, MD and ME are committed as `parallel_kernels_f1185*.mutation.patch`.

### Deviations

- Hosted runs of the parts, and L1 to L3 and M in them, were made four times during development, to choose which loops of D5 to move. V4 and V1 ran once, on the final code.
- **The first local runs of R1 and B2 do not count and were made again.** The mutants had been built in another worktree with the same build folder, and cargo took those builds, and the base's, as fresh. N1 and G1 failed on mutated code. After that all sources were touched and built again, and R1, B2 and B3 ran in full; the table gives these runs. The mutation runs came before the mix-up and rebuilt the file they change.
- Six loops in `pimple.rs`, `simple.rs` and `sst.rs` stay on one thread because committed mutation patches name their lines. Their cost was not measured alone; the parts they lie in suggest about 1 % of a step.

Size (actual): partial; 0; 1; 0; about 600000, an estimate

Decision: every row that ran is met and every mutation is caught, but V16 has not run: **partial**.

### Not shown

- Any time with more than 4 threads. 16 threads were run for the bits only.
- Time on this machine: other programs used it throughout.
- Memory. The lists of faces by cell and the tiles come on top of the matrices; neither was measured.
- Parts before the first step, Linux and macOS, rcfd-dist, the GPU.
- The `ignore`d heavy runs in the files of R1.

## Open questions for the maintainer

1. When can V16 run? The machine should be idle for about 7 minutes after a build: `python scripts/threads_bench_f1185.py` from the repository root. It refuses to start when more than 10 % of the processors are in use, compares the digests in every run and prints whether each case is within 0.5. **Recommended: at the next pause of the agents.**
2. Should a smoother that several threads can share on the coarse levels, off by default, be tried? It gives other bits and perhaps more CG iterations. **Recommended: only after F-1133's result**, as for the question of ADR 1467, since a pressure solve on the GPU may take those levels away from the processor.

## For the lead: roadmap entries

> Proposed status of F-1185: partial.

> ADR 1473, 2026-12-24, partial: the default pressure and momentum kernels run on several threads and give the bits of one thread, shown at 1, 2, 3, 4 and 16 threads on L1 to L3 of ADR 1096 and on three fan sectors. On hosted runners with 2 cores and 4 logical processors, 4 threads take 0.64, 0.68 and 0.57 of the time of 1 thread on L1, L2 and L3 and 0.66 on a fan sector of 121 572 cells (medians of 6 jobs; before the change 0.96, 0.88, 0.89 and 0.88). Triangular and Gauss-Seidel sweeps run in tiles that keep the order of every sum, face loops run cell by cell, and sparse products are shared out by their terms. One thread is not slower. The acceptance at 16 threads, at most 0.5, has not run: it needs a quiet machine with 16 logical processors and one command, python scripts/threads_bench_f1185.py.

> Gap: The acceptance at 16 threads (median run time at most 0.5 of 1 thread on L1 to L3) has not been measured. It needs a quiet machine with 16 logical processors: python scripts/threads_bench_f1185.py, about 7 minutes and a build.

> Follow-ups: none; question 2 would be one.

## Addendum 2 (2026-12-24): amendment 1, small meshes, registered before its code and its runs

Branch `f1185-small-meshes` from e80dda4e8 (lead-batch20-1223), scratch folder `E:/projects/cfd/w49i-work/f1185s-scratch`. "Before" is a55a05f15, "after" is e80dda4e8, "tip" is the end of this branch. No file of `crates/rcfd-linalg/src` changed between the merge of F-1185 and e80dda4e8.

**Why.** Rows V4, V4M and V1 timed meshes of 57 000 cells and more only. That was an omission of this registration: most shipped cases and tests are smaller. While F-1386 was measured, step 2 of ADR 1482's wedge venturi (6900 cells, no AMG) took 1.8 to 2.5 s with 4 threads on hosted runners, where ADR 1482 had measured 0.76 to 1.22 s before F-1185. On this machine the code after it takes 0.86 s with 1 thread and 1.13 s with 2. The lead holds batch 20 until this is settled. These times are from different runs; the direct comparison is C1.

**Suspected cause.** Three limits below which a kernel stays on the calling thread are too low: sweeps in tiles from 20 000 entries, loops over faces from 8192 faces, sparse products and rows from 100 000 terms (before: 32 768 rows). Handing work to the pool from a thread outside it wakes sleeping threads and then the caller again. The limits came from grids of 10 000 cells and more in loops of sweeps alone, which keep the pool awake; a solver does short serial work in between.

**Design.** The limits rise; nothing else changes, so no result can. They are set from C2 by this rule, for each kernel alone: take the smallest measured size from which, there and at every larger size, the time at 2 and at 4 threads is at most 0.95 of the time at 1 (medians of the jobs); the limit is 1.5 times that size, rounded up to two digits. A kernel in 2D and in 3D takes the larger of the two. If A1 or A2 is then missed the miss stays on record, and a second setting needs its own amendment.

**The ladder**, an example of rcfd-api that also builds in "before": 2D boxes of 45², 84², 141², 224² and 316² cells and 3D boxes of 13³, 19³, 27³, 37³ and 46³ (about 2000, 7000, 20 000, 50 000 and 100 000). On each: a pressure solve (Laplacian, CG with `Ic0`), the same with AMG and its set-up, and a momentum step (gradient, linear upwind convection, diffusion, relaxation, one component solved). And whole runs: S1 the shipped `cylinder-re100` (3072 cells), S2 the shipped `step-re800` (8000 cells), S3 step 2 of the wedge venturi without AMG (6900 cells). The calling thread is not a thread of the pool, as in the shipped programs.

| Id | Check | Limit | Source | Estimate | Kind |
| --- | --- | --- | --- | --- | --- |
| C1 | before and after F-1185 in turns on the same runner, the ladder and S1 to S3 at 1, 2 and 4 threads; 2 jobs | given | the lead | after/before up to 2 at 7000 cells | unchanged default output |
| C2 | each kernel alone, after F-1185, with short serial work between calls: `LduMatrix` and CSR product, `Ic0` and `Ilu0` sweeps, gradient, convection, conversion to CSR, by size, at 1, 2 and 4 threads; the time to hand empty work to the pool in microseconds, from outside it and from inside; 2 jobs | given | the lead | some 10 microseconds | unchanged default output |
| A1 | ladder, S1 to S3: tip at N threads over before at N threads, N = 2 and 4 | `<= 1.05` each | the lead | 1.00 | unchanged default output |
| A2 | same: tip at N threads over tip at 1 | `<= 1.05` each | the lead | 1.00 or less | unchanged default output |
| A3 | V4, V4M and V1 again | `0.70`, `0.75`, `1.05` as above | the lead | as addendum 1 | unchanged default output |
| A4 | digests of the ladder and S1 to S3: before at 1 thread against tip at 1, 2, 3, 4 and 16; B2 again | equal | the lead | equal | unchanged default output |
| N2 | with 4 threads no tiles and no list of faces by cell on the grids of 84² and 19³; N1 unedited | as stated | the lead | as stated | code verification |
| A16 | in the quiet run of V16: ladder and S1, S2, tip at 16 threads over tip at 1 | `<= 1.05` each | the lead, for N = 16 | 1.00 or less | unchanged default output |
| R1, Q | as above | as above | the lead | as above | as above |

A1, A2 and A3 come from one workflow on the final code: 4 jobs, at most 2 at a time, at least 5 rounds in turns; in each job the ratio of the medians, then the median of the jobs. Recorded, not judged: before at N threads over before at 1, since that code already used the pool in places, and tip at 1 over before at 1, which shows the noise.

If a limit rises above the size of a grid in L1, L2 or G1, those tests would compare one thread with itself; then a new test does the same on larger grids. No existing test is edited.

**Mutations.** MH the limit of the sweeps as before this amendment: N2. MI the limit of the faces as before: N2. And MB, MD and ME, committed, must still be caught as they are.

**Decision.** If A1 to A4, N2, R1 and Q are met, the small-mesh loss is repaired and F-1185 is again partial for V16 alone, now with A16. If not, the numbers are given and the lead decides whether F-1185 stays in the batch.

## Addendum 3 (2026-12-24): amendment 2, where C1 and C2 run, before their runs

The gate branch for the hosted runs could not be pushed: the tool's permission check refused to publish the source, and only the user can allow it. So:

- C1 and C2 run on this machine, before and after in turns in one script, at 1 and 2 threads only, since the agents' limit here is 2. Other programs use the processors, so each value is the median of 7 rounds.
- The limits of the kernels are set by the rule of addendum 2 from the times at 2 threads alone. That says nothing about 4 threads.
- A1 and A2 are run on the tip here in the same way, 7 rounds, N = 2, as an indication. **They do not decide A1, A2 or A3**: those rows stay open until the hosted run, whose limits do not change.

Seen before this amendment, on the code after F-1185 and one round, 2 threads over 1: pressure solve at about 7000 cells 1.37 and 1.45, momentum step in 2D 1.20, `step-re800` 1.12. In that round the 2D boxes also had a fixed value on their front and back, which made the solves too easy; corrected in the example since. Empty work handed to the pool from outside took 13 to 19 microseconds, from inside 1 to 3.

## Addendum 4 (2026-12-24): amendment 3, C1 and C2 on hosted runners after all, before their results

The maintainer has allowed the upload of work branches to the public repository. C1 and C2 run hosted as addendum 2 says, 2 jobs, 5 rounds, at 1, 2 and 4 threads, and the limits of the kernels are set from them by the rule of addendum 2. No result of the local run of addendum 3 was seen before this; it is reported beside them, with the minimum, the median and the load of the machine, and sets nothing.

## Addendum 5 (2026-12-24): C1 and C2, and amendment 4, before the code and before any run of the tip

C1 and C2 ran hosted (Actions run 51578615887; 4 logical processors on an EPYC 9V74 and an EPYC 7763). The code after F-1185 over the code before it, at the same number of threads, median of the two jobs; every digest is equal in both and at 1, 2 and 4 threads:

| Case | 1 thread | 2 | 4 |
| --- | --- | --- | --- |
| Pressure, 2D 2025, 7056, 19 881 cells | 1.07, 1.05, 1.04 | 1.06, 1.30, 1.08 | 1.07, **1.56**, 1.37 |
| Pressure, 2D 50 176, 99 856 | 1.04, 1.03 | 0.76, 0.72 | 0.71, 0.61 |
| Pressure, 3D 2197, 6859, 19 683 | 1.10, 1.08, 1.06 | 1.09, 1.83, 1.09 | 1.10, **2.39**, 1.31 |
| Pressure, 3D 50 653, 97 336 | 1.05, 1.04 | 0.79, 0.75 | 0.77, 0.67 |
| Pressure with AMG, all ten | 0.99 to 1.04 | 0.84 to 1.07 | 0.79 to 1.11 |
| Momentum, 7000 cells, 2D and 3D | 0.97, 1.03 | 1.16, 1.18 | 1.14, **1.33** |
| S1 `cylinder-re100` | 1.01 | 1.01 | 1.00 |
| S2 `step-re800` | 1.02 | 1.42 | **1.66** |
| S3 venturi | 1.01 | 1.51 | **1.72** |

So F-1185 as merged makes a shipped case of 8000 cells 1.7 times slower with 4 threads. From 50 000 cells it gains.

**Why.** Handing empty work to the pool from outside it takes 25 microseconds at 2 threads and 36 to 43 at 4, if the threads have slept for 200 microseconds; without a pause 0.4 to 0.8. A sweep pair of `Ic0` on 6859 cells takes 56 microseconds on one thread, a product 35. From inside the pool it takes 5 at 2 threads, but 20 to 50 at 4, so running the whole solve inside the pool would not help at 4 threads.

**The rule of addendum 2 is withdrawn: it was a wrong guess.** For `Ic0`, timed alone with a pause after each call, the smallest paying size is 166 375 cells in 3D, and with the factor of 1.5 the limit would be 1.7 million entries. The 400 x 400 grid (800 000) would go back to one thread, against N1 and A3, although the same table shows that pressure solves gain from 50 000 cells. Inside a solve the pool does not go to sleep between the kernels, so a kernel alone is the wrong measure.

**New rule.** Kernels that a ladder solve uses together get their limit from that solve: just below the smallest size of the ladder at which, there and above, the solve gains at 2 and at 4 threads. Kernels the ladder does not separate keep the measure of C2, without the factor.

| Kernel | Limit before | Now | From |
| --- | --- | --- | --- |
| `Ic0`, and loops by cell over the faces of an `LduMatrix` (product, `H`, sums) | 20 000 entries; 8192 faces | 99 000 faces | pressure solve: gains from 99 904 faces (2D, 50 176 cells) |
| Sweeps of CSR matrices (`Ilu0`, Gauss-Seidel) | 20 000 entries | 220 000 entries | C2: `Ilu0` from 161 280 (2D) and 223 232 (3D) |
| CSR product | 100 000 terms | 240 000 terms | AMG solve gains from 249 984; alone from 346 357 at the latest |
| LDU to CSR | 8192 faces | unchanged | C2: 0.4 to 0.6 of the time from 8064 faces |
| Sparse matrix products, strength, filter | 100 000 terms | unchanged | not measured alone; no loss seen in the AMG rows that they explain |

**Also: pressure solves are 4 to 10 % slower at 1 thread**, where neither the pool nor the tiles are used. V1 did not show it, since it is 2 % on L1. A guess: the new branch in the product and in the `Ic0` sweeps makes the compiler's loop for one thread worse. The loops for one thread go into functions of their own. This is a second change besides the limits; it moves no operation. If A1 at 2000 cells is still missed, the guess was wrong and that is reported.

**More sizes, recorded, not judged**, since the ladder jumps over the new limits: 2D 200² (40 000 cells, products on one thread, vector loops on the pool since ADR 0943) and 3D 34³ (39 304 cells, just above the limit).

Known before the run: "before" itself is 13 to 18 % slower at 4 threads than at 1 in pressure solves of 50 000 cells, from the vector loops above 32 768 rows. Where the tip has its kernels on one thread above that size, A2 could not be met. `SERIAL_LEN` is not changed: G1 rests on it.

A development run comes before the registered one: one hosted job, 3 rounds, to see whether the guess about 1 thread holds. It is reported and decides nothing.

## Addendum 6 (2026-12-24): amendment 5, one thread on small meshes as a row of its own, before any result of the tip

| Id | Check | Limit | Source | Estimate | Kind |
| --- | --- | --- | --- | --- | --- |
| A5 | ladder and S1 to S3: tip at 1 thread over before at 1 thread | `<= 1.05` each | V1 | 1.00 to 1.03, if the guess of addendum 5 holds | unchanged default output |

Most users run small cases on few threads, so this is judged and no longer only recorded. It enters the decision like A1 to A4. The code after F-1185 would miss it with 1.07 (2D, 2025 cells), 1.10 (3D, 2197), 1.08 (3D, 6859) and 1.06 (3D, 19 683). The registered run may use 3 jobs at a time.

## Addendum 7 (2026-12-24): the development run, and what it changed, before the registered run

Actions run 51585487220, one job on an EPYC 9V45, 3 rounds, on 6180fef40. Tip over before at 4 threads: `step-re800` 1.04, venturi 1.02, pressure solves at 2000 to 20 000 cells 1.03 to 1.08, momentum 0.92 to 1.02; from 50 000 cells 0.55 to 0.85. Digests equal, at 3 and 16 threads too.

**The guess of addendum 5 about one thread was wrong.** With the loops in functions of their own the pressure solves still take 1.01 to 1.10. Timed alone at one thread, the product takes 0.93 to 1.06 of its time before, but the sweeps of `Ic0` 1.04 to 1.19 on small meshes. Their loop has the same text as before. What differs is the type: since F-1185 an `Ic0` holds a lock for the vector of its tiles. Through a reference to such a type the compiler may not assume that the lists stay where they are, and reads their places and lengths again after every write to `z`. The sweeps now get the lists as slices, those of `Ilu0` too. Gauss-Seidel got its matrix so before. This is a reading of the language's rules, not of the machine code; A5 of the registered run decides.

Also seen: on this processor pressure solves of 40 000 and 50 000 cells with **2** threads take 1.08 to 1.45 times the time of 1 thread. "Before" does as badly there (1.21 to 1.25), from its vector loops. No limit of this amendment can repair that. A2 may be missed for 2 threads at 50 000 cells, depending on the processors the jobs get. The limits stay as registered.

## Addendum 8 (2026-12-24): results of the amendment on small meshes

Code of f29bedf42; later commits change only documents. Registered run: Actions 51591616406, 4 jobs (three EPYC 7763, one Xeon Platinum 8370C, 4 logical processors each), 7 rounds in turns, ratio of the medians in each job, then the median of the jobs.

| Row | Limit | Measured | Met |
| --- | --- | --- | --- |
| A1, over the code before F-1185 at 2 and 4 threads | `<= 1.05` each | worst 1.043 (`pressure-amg-3d-2197`, 4 threads) | yes |
| A2, over itself at 1 thread | `<= 1.05` each | 65 of 66 within; **`momentum-2d-2025` at 4 threads 1.058**, the next worst 1.036 | **no** |
| A3, V4 | `<= 0.70`, M `<= 0.75` | L1 0.647, L2 0.693, L3 0.591, M 0.664 | yes |
| A3, V1 | `<= 1.05` | 0.996, 0.981, 0.982, 1.006 | yes |
| A4, digests | equal | ladder and S1 to S3 equal in "before" and tip at 1, 2 and 4 threads, tip also at 3 and 16; L1 to L3 those of ADR 1096, M that of addendum 1 | yes |
| A5, over the code before at 1 thread | `<= 1.05` each | worst 1.025 (`pressure-amg-3d-2197`) | yes |
| N2 | as stated | as stated; N1 unedited passes | yes |
| R1 | 0 failed | all binaries on f29bedf42 (run 51607584980), `baseline_hashes` at 1 and 4 threads (51593042084) | yes |
| Q | clean | rustfmt, clippy of the three crates, `docs_site`, 635 mutation patches apply, `process_report.py --check` | yes |
| A16, V16 | `<= 1.05`, `<= 0.5` | **not run** | open |

**The miss.** The four jobs gave 1.070, 1.113, 1.047 and 0.923. At this size every kernel stays on the calling thread, and the step is faster than before F-1185 at every number of threads (0.91, 0.94, 0.96): it gained more at 1 thread than at 4. Why is not known. The step takes about 1 ms and allocates its matrices anew, so memory is a suspect, not a finding.

L2 is close to its limit: single jobs gave 0.676 to 0.703.

### All sizes

Names give the solve, the dimension and the cells. Two sizes near the new limits are recorded, not judged.

| Case | Tip over before, 1 thread | 2 | 4 | Tip over itself at 1, 2 threads | 4 | Before over itself at 1, 4 threads |
| --- | --- | --- | --- | --- | --- | --- |
| pressure-2d-2025 | 1.000 | 0.996 | 0.998 | 0.997 | 0.997 | 0.999 |
| pressure-amg-2d-2025 | 1.006 | 1.002 | 0.995 | 0.998 | 0.991 | 0.998 |
| momentum-2d-2025 | 0.912 | 0.937 | 0.962 | 1.036 | 1.058 | 0.997 |
| pressure-2d-7056 | 0.986 | 0.988 | 0.986 | 1.005 | 1.002 | 1.000 |
| pressure-amg-2d-7056 | 0.992 | 0.992 | 0.994 | 1.007 | 0.995 | 1.001 |
| momentum-2d-7056 | 0.887 | 0.908 | 0.874 | 0.982 | 1.001 | 1.016 |
| pressure-2d-19881 | 1.002 | 1.001 | 0.998 | 0.999 | 0.999 | 1.003 |
| pressure-amg-2d-19881 | 1.006 | 0.985 | 0.973 | 0.983 | 0.964 | 1.000 |
| momentum-2d-19881 | 1.001 | 0.969 | 0.963 | 0.972 | 0.977 | 1.006 |
| pressure-2d-40000 (recorded) | 1.003 | 0.936 | 0.907 | 1.173 | 1.194 | 1.322 |
| pressure-amg-2d-40000 (recorded) | 0.996 | 0.990 | 0.979 | 1.040 | 1.028 | 1.050 |
| momentum-2d-40000 (recorded) | 0.993 | 0.862 | 0.838 | 0.861 | 0.849 | 1.012 |
| pressure-2d-50176 | 1.004 | 0.826 | 0.757 | 0.995 | 0.931 | 1.233 |
| pressure-amg-2d-50176 | 1.017 | 0.974 | 0.945 | 0.972 | 0.948 | 1.021 |
| momentum-2d-50176 | 1.000 | 0.735 | 0.688 | 0.736 | 0.687 | 0.982 |
| pressure-2d-99856 | 1.006 | 0.788 | 0.672 | 0.839 | 0.709 | 1.042 |
| pressure-amg-2d-99856 | 1.014 | 0.933 | 0.873 | 0.888 | 0.821 | 0.945 |
| momentum-2d-99856 | 0.999 | 0.701 | 0.655 | 0.662 | 0.606 | 0.922 |
| pressure-3d-2197 | 0.997 | 1.004 | 0.993 | 1.003 | 0.998 | 1.001 |
| pressure-amg-3d-2197 | 1.025 | 1.037 | 1.043 | 1.008 | 1.015 | 0.998 |
| momentum-3d-2197 | 0.996 | 0.998 | 1.004 | 1.003 | 1.008 | 0.997 |
| pressure-3d-6859 | 1.003 | 0.997 | 0.993 | 0.998 | 0.998 | 1.006 |
| pressure-amg-3d-6859 | 1.013 | 0.932 | 0.910 | 0.922 | 0.897 | 0.995 |
| momentum-3d-6859 | 0.999 | 0.941 | 0.961 | 0.944 | 0.963 | 1.005 |
| pressure-3d-19683 | 0.998 | 1.001 | 1.000 | 1.000 | 0.999 | 1.001 |
| pressure-amg-3d-19683 | 1.018 | 0.906 | 0.850 | 0.888 | 0.837 | 1.002 |
| momentum-3d-19683 | 0.997 | 0.939 | 0.935 | 0.922 | 0.928 | 0.996 |
| pressure-3d-39304 (recorded) | 0.994 | 0.882 | 0.911 | 1.109 | 1.192 | 1.298 |
| pressure-amg-3d-39304 (recorded) | 1.014 | 0.932 | 0.890 | 0.893 | 0.848 | 0.976 |
| momentum-3d-39304 (recorded) | 1.000 | 0.770 | 0.749 | 0.760 | 0.754 | 0.998 |
| pressure-3d-50653 | 0.999 | 0.855 | 0.832 | 0.999 | 1.007 | 1.209 |
| pressure-amg-3d-50653 | 1.004 | 0.916 | 0.857 | 0.878 | 0.813 | 0.950 |
| momentum-3d-50653 | 1.000 | 0.774 | 0.736 | 0.745 | 0.709 | 0.957 |
| pressure-3d-97336 | 1.001 | 0.852 | 0.724 | 0.885 | 0.755 | 1.052 |
| pressure-amg-3d-97336 | 1.006 | 0.853 | 0.796 | 0.801 | 0.728 | 0.921 |
| momentum-3d-97336 | 1.002 | 0.727 | 0.650 | 0.669 | 0.587 | 0.904 |
| cylinder-re100 | 0.987 | 0.988 | 0.984 | 0.990 | 0.987 | 0.991 |
| step-re800 | 0.999 | 0.996 | 0.993 | 0.999 | 0.999 | 1.004 |
| venturi | 0.992 | 0.999 | 0.997 | 1.009 | 1.006 | 1.001 |

Near the new limits (40 000 and 39 304 cells) a pressure solve without AMG takes 1.11 to 1.19 times the time of 1 thread on several, against 1.30 to 1.32 before F-1185 at 4. The vector loops of ADR 0943, which use the pool from 32 768 rows, are the likely reason.

### Mutations

MH: N2 (`Ilu0`, 19³). MI: N2 (loops by cell, 84²). MB, MD and ME, unedited, are still caught by L1 and L2. All five patches are committed and ran in 51593042084.

### Deviations

- Two guesses of this amendment were wrong and are kept above: the rule for the limits (addendum 5) and the first cause of the loss at one thread (addendum 7). The second explanation, the lock, agrees with A5: small pressure solves went from 1.04 to 1.10 to 0.99 to 1.01.
- The local comparison of addendum 3 was stopped before its first round, when the maintainer moved all runs to hosted runners. It gave no numbers.
- The first try of the 16-thread script failed, because the snapshot lacked `scripts/`. The second ran to its end with 4 threads and wide limits (51608782107).

Size (actual): partial; 1; 2; 0; not measured

Decision: A2 is missed at one size of 33, so by addendum 2 the numbers are given and the lead decides whether F-1185 stays in the batch. **Recommended: it stays.** No measured case takes more than 1.05 of the time before F-1185 at 1, 2 or 4 threads, and the large cases keep their gains. F-1185 is **partial**: V16 and A16 are open.

### Not shown

- Anything with more than 4 threads, except the bits. Waking 16 threads costs more, so the limits may be too low there; A16 tells.
- Sizes between the rungs of the ladder, but for the two recorded.
- Processors other than the four kinds seen. On an EPYC 9V45 (development run) pressure solves of 50 000 cells were slower with 2 threads than with 1.

## Open questions for the maintainer, small meshes

1. Should the limit of the vector loops (`SERIAL_LEN`, ADR 0943) rise, so that solves of 33 000 to 50 000 cells stop losing 10 to 20 % on several threads? It needs an edit of test G1, which rests on it. **Recommended: yes, as an item of its own.**
