# ADR 1787: F-1722 registration: the solve of the mesh displacement does not lose with threads

Status: **PARTIAL 2026-12-31: every limit is met, `baseline_hashes` has still to run in the pull request** (results of step 3 at the end). **REGISTERED 2026-12-31: the measurement of step 1 only, before any run of it.** The limits of steps 2 and 3 are not known yet. They are registered here by amendment after step 1 has been read, and before any run that judges them. Results go in addenda at the end; nothing above them is changed after a run.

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

## Results of step 1 (2026-12-31)

Runs 53016007735 (Ubuntu 24.04) and 53016039911 (Windows), both on an AMD EPYC 9V45 with 2 cores and 4 logical processors, so only one kind of processor was seen. Two earlier runs (53014666426, 53014699843) measured nothing: the script of the first stopped before the program started, and the second was cancelled for the same fault. Milliseconds a step, medians of three rounds:

| Cells | Threads | Assembly | `Ic0` | Lists | Product | Sweeps | Other vectors | Gradient | All |
|---|---|---|---|---|---|---|---|---|---|
| **Linux** 48,000 | 1 | 6.6 | 2.6 | 0 | 97.7 | 107.8 | 72.8 | 15.0 | 304 |
| | 2 | 4.7 | 2.7 | 0 | 114.3 | 125.8 | 95.0 | 7.4 | 352 |
| | 4 | 3.9 | 2.6 | 0 | 113.6 | 124.7 | 75.2 | 5.5 | 325 |
| 105,456 | 1 | 15.4 | 6.1 | 0 | 287.6 | 319.8 | 209.7 | 33.8 | 877 |
| | 2 | 9.2 | 6.0 | 1.6 | 147.6 | 312.4 | 168.3 | 15.1 | 662 |
| | 4 | 8.5 | 7.3 | 1.6 | 141.0 | **812.3** | 108.6 | 13.5 | 1097 |
| 235,824 | 1 | 58.7 | 21.1 | 0 | 1149 | 1182 | 671 | 123 | 3249 |
| | 2 | 21.6 | 14.3 | 4.2 | 628 | 1135 | 450 | 34.0 | 2296 |
| | 4 | 21.4 | 17.9 | 3.8 | 472 | **2184** | 300 | 34.2 | 3047 |
| **Windows** 48,000 | 1 | 12.4 | 5.2 | 0 | 111.5 | 121.1 | 84.2 | 25.8 | 367 |
| | 2 | 11.6 | 5.2 | 0 | 120.1 | 132.4 | 138.7 | 9.2 | 428 |
| | 4 | 10.3 | 5.4 | 0 | 121.6 | 132.5 | 121.6 | 7.7 | 410 |
| 105,456 | 1 | 28.2 | 12.4 | 0 | 320.5 | 350.3 | 239.3 | 55.5 | 1016 |
| | 2 | 23.2 | 12.1 | 3.4 | 283.5 | 353.3 | 269.6 | 20.4 | 979 |
| | 4 | 20.5 | 12.1 | 3.1 | 185.8 | **853.3** | 193.0 | 17.0 | 1289 |
| 235,824 | 1 | 62.3 | 27.7 | 0 | 1190 | 1306 | 749 | 124 | 3480 |
| | 2 | 47.1 | 28.6 | 6.7 | 781 | 1330 | 632 | 47.2 | 2896 |
| | 4 | 41.0 | 24.8 | 5.5 | 518 | **2499** | 423 | 39.3 | 3582 |

S1 is met: 0.956 to 1.071 (Linux) and 0.981 to 1.029 (Windows). S2 is met: equal digests at every size.

- **The loss at 4 threads is the sweeps in tiles**: 2.4 and 2.5 times the time of one thread at 105,456 cells, 1.8 and 1.9 at 235,824. Everything else gains.
- **At 48,000 cells the loss is another**: product and sweeps stay on one thread there, the short vector loops use the pool, and all three take longer, 7 to 17 percent more for the whole solve.
- **Step 2 is dropped.** Assembly, factor and lists take 4.8 percent of the solve at most (Windows, 48,000 cells, one thread), and 1.4 to 4.0 percent elsewhere.
- **One solve per motion** costs what one step costs and nothing after it: five steps take 0.19 to 0.21 of their time with `laplacian`, `inverse_volume` 1 and `inverse_distance` 2, at each number of threads. This is the displacement alone, for a motion in one direction. T4 of [ADR 1685](1685-f1600-registration-one-smoothing-solve-per-direction-of-motion.md) asks for a whole run with the flow at 105,456 cells and stays open.

## Amendment 1 (2026-12-31): step 3 in two parts, and one more measurement before its limits

One choice for a whole solve would give away what the product and the vector loops gain at 105,456 cells. So step 3 becomes:

- **3a. The sweeps run in tiles only where that pays.** The rule in `wave.rs` takes tiles from an expected gain of 1.5. For these tetrahedra it expects 1.79 with bands of one level; for the grids on which [ADR 1473](1473-f1185-registration-parallel-kernels-with-the-bits-of-one-thread.md) measured a profit the same calculation gives 2.0 and more with bands of 4 levels and more. Which of the two decides is not known.
- **3b. Where the product of a displacement solve runs on one thread, its vector loops do too.** Other solves stay as they are.

**Measurement 1b**, with the part `sweeps` of the same program: 100 iterations with all on one thread, with only the sweeps on one thread, and as the solver does today, on a sheet of 316², boxes of 46³ and 60³ and the tetrahedra of 105,456 and 235,824 cells, each with its cells as made, in Cuthill-McKee order and scattered, at 2 and 4 threads. Two jobs on each system, so that other processors may be seen.

**How the limit of 3a will be chosen, fixed now.** "Tiles pay" means: today's solve takes at most 0.95 of the one with the sweeps on one thread, in the median of the jobs; "tiles lose" means at least 1.05. First a limit on the expected gain is sought, then one on the width of the bands, that keeps tiles wherever they pay and refuses them wherever they lose, midway between the nearest two patterns. If neither does, no fixed rule is used: the solver then times both ways at the start of a solve and keeps the faster one, which the equal bits allow. The limits of the checks of 3a and 3b are registered after 1b and before their run.

## Results of 1b (2026-12-31)

Runs 53021558317 (Ubuntu 24.04) and 53021601362 (Windows), two jobs each, on four kinds of processor: AMD EPYC 7763 and 9V45, Intel Xeon 6975P-C and 6973P-C. All bits are equal. Time of 100 iterations with the sweeps in tiles over the time with the sweeps on one thread, for the patterns that take tiles today:

| Pattern | Threads | Levels in a band | Expected gain | Median of the jobs | Range |
|---|---|---|---|---|---|
| tetrahedra 34, Cuthill-McKee | 2 | 1 | 1.56 | 1.56 | 1.29 to 1.93 |
| tetrahedra 34, as made | 4 | 1 | 1.78 | 1.50 | 1.41 to 1.70 |
| tetrahedra 26, as made | 4 | 1 | 1.79 | 1.59 | 1.54 to 1.70 |
| tetrahedra 26, scattered | 2 | 1 | 2.00 | 1.42 | 1.37 to 1.60 |
| tetrahedra 34, scattered | 2 | 1 | 2.08 | 1.24 | 1.18 to 1.32 |
| tetrahedra 26, scattered | 4 | 1 | 2.29 | 1.60 | 1.55 to 1.62 |
| boxes 60, scattered | 4 | 1 | 2.67 | 1.49 | 1.41 to 1.73 |
| tetrahedra 34, scattered | 4 | 1 | 2.67 | 1.42 | 1.27 to 1.68 |
| tetrahedra 26, Cuthill-McKee | 4 | 2 | 1.88 | 1.67 | 1.57 to 1.78 |
| tetrahedra 34, Cuthill-McKee | 4 | 2 | 1.91 | 1.68 | 1.50 to 1.87 |
| boxes 60, scattered | 2 | 2 | 2.00 | 1.27 | 1.16 to 1.34 |
| boxes 46, as made | 4 | 4 | 4.57 | 0.89 | 0.81 to 1.03 |
| boxes 60, as made | 4 | 8 | 4.13 | 0.86 | 0.79 to 0.97 |
| boxes 46, as made | 2 | 16 | 2.15 | 0.99 | 0.87 to 1.10 |
| sheet 316, as made | 4 | 16 | 3.83 | 0.74 | 0.69 to 0.93 |
| boxes 60, as made | 2 | 32 | 2.15 | 0.91 | 0.85 to 0.98 |
| sheet 316, as made | 2 | 64 | 2.00 | 0.86 | 0.79 to 1.03 |

- **The expected gain does not separate them**: tiles lose at 2.67 and pay at 2.00.
- **The width of the bands does**: every pattern with 1 or 2 levels loses, 1.24 to 1.68 in the median; none with 4 or more does. By the rule of amendment 1 the limit is midway: **tiles from 3 levels in a band on**.
- By the same calculation (not measured) the sheets and boxes as made keep bands of 4 levels and more with 8, 16 and 32 threads, so they keep their tiles there.

## Amendment 2 (2026-12-31): the code of step 3 and the limits of its checks, before any run of them

- **3a**: `LEAST_WIDTH = 3` in `wave.rs`, asked by the sweeps of `Ic0` only. It holds for every solve with `Ic0`, the pressure included, since 1b measured the solver and not the displacement. The sweeps of `Ilu0` and of the multigrid have not been measured and stay as they are.
- **3b**: `vecops::alone` keeps the vector loops of a solve on the calling thread. `smooth` uses it where the products stay there too, below 99,000 faces. It is not a pool of one thread, since the signal that cancels a request belongs to the calling thread.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| K1 | 3a | 4 threads: `Ic0` on 105,456 tetrahedra has no tiles while the products use the pool; boxes of 46³ have both | exact | 1b | exact | exact | code verification |
| K2 | same bits | points of the displacement at 2 and 4 threads against 1, 48,000 and 105,456 tetrahedra, `laplacian` and `inverse_volume` 1 | 0 values differ | ADR 1473 | 0 | exact | code verification |
| K3 | 3b | `alone` holds for its thread only, also nested, and ends with its call, also by a panic | exact | the text above | exact | exact | code verification |
| K4 | bits of before | digests of `whole` against those of step 1 on the same system; `same_bits` of `sweeps` | equal | runs above | equal | exact | unchanged default output |
| T1 | never slower | `whole`: 2 and 4 threads over 1, each of the three sizes | `<= 1.05` | ADR 1473, A2 | 0.70 to 1.00 | 1.05 | unchanged default output |
| T2 | gain | `whole`: 4 threads over 1, 105,456 and 235,824 cells | `<= 0.90` | steps 1 and 1b: 0.71 to 0.80 | 0.80 | 1.12 | unchanged default output |
| T3 | every pattern | `sweeps`: as the solver does over sweeps on one thread, each pattern of 1b at 2 and 4 threads | `<= 1.05` | 1b | 1.00 | 1.05 | unchanged default output |
| R1 | unchanged | unedited: the tests of ADR 1473, ADR 0943, the moving step (F-1594) and the smoothing; `baseline_hashes` in the pull request's check | pass | rule 3 | pass | exact | unchanged default output |
| Q | rules | rustfmt, clippy, `process_report.py --check`, links, all mutation patches apply | clean | rules 7, 9 | clean | exact | code verification |

T1 to T3: two jobs on each system, three rounds of `whole` with the order of the threads reversed, two of `sweeps`; the median of a job's rounds, then the median of the four jobs. The range is given too.

Planted faults: tiles from 1 level on (caught by K1); an inner `alone` ends the outer one (caught by K3).

**Not covered**: tetrahedra with more than 4 threads. By the calculation they have bands of 1 or 2 levels at 8 threads and get 4 at 16 or 32, where they would take tiles again; whether those pay is not known.

## Results of step 3 (2026-12-31): every limit met, **done** when `baseline_hashes` is green in the pull request

Runs 53026950739 (Ubuntu 24.04; processors EPYC 9V74 and 9V45) and 53026980106 (Windows; EPYC 9V74 and Xeon 6973P-C). A figure is the time over that on one thread in the same process, the median of the four jobs, with their range.

| Cells | 2 threads | 4 threads |
| --- | --- | --- |
| 48,000 | 0.96 (0.93 to 0.97) | 0.96 (0.95 to 0.96) |
| 105,456 | 0.83 (0.75 to 0.98) | 0.72 (0.68 to 0.90) |
| 235,824 | 0.80 (0.74 to 0.85) | 0.66 (0.64 to 0.74) |

| Check | Result |
| --- | --- |
| K1, K2, K3 | met on both systems; 0 values differ |
| K4 | met: the six digests are those of step 1, and every line of `sweeps` has the bits of one thread |
| T1 `<= 1.05` | met: at most 0.96 |
| T2 `<= 0.90` | met: 0.72 and 0.66. One of the four jobs, on Windows, had 0.901 at 105,456 cells |
| T3 `<= 1.05` | met: the largest of the 30 medians is 1.013. The boxes of 60 cells a side as made, at 2 threads, had 1.15 in one job and 0.91 in the median; they keep their tiles |
| R1 | the named tests pass unedited on Windows. On Ubuntu one test outside them failed in the run of the whole of `rcfd-linalg`: `sa_supernodal_f624_bits`, whose bits were recorded on Windows and which is on the list of tests that hold there only (`docs/investigations/f1311-linux-gate/skip-list.tsv`). It printed the four numbers that [ADR 1618](1618-f1489-registration-a-linear-solve-with-an-infinite-residual-is-not-converged.md) has from the code of main at c9aa5a998. `baseline_hashes` is left to the pull request's check |
| Q | clippy is clean; the planted faults are caught, those of ADR 1473 and ADR 0943 too |

At 48,000 cells threads gain little: the products and the vector loops stay on one thread there. Step 2 was dropped after step 1, where the set-up cost at most 4.8 percent.

## For the lead: roadmap entries

> F-1722: The solve of the mesh displacement is not slower with more threads

> Acceptance: With 2 and 4 threads the solve of the displacement takes at most 1.05 times the time of one thread at 48,000, 105,456 and 235,824 tetrahedra, and at most 0.90 with 4 threads at the two larger ones, with the points of one thread to the bit; ADR 1787, rows K1 to K4 and T1 to T3.
