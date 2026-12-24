# ADR 1467: F-1376 registration: a fan sector's steady iteration costs less, with the same bits

Status: **REGISTERED 2026-12-24, written before any code of F-1376 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on [the brief](briefs/f1376-fan-sector-iteration.md) (`docs/adr/briefs/f1376-fan-sector-iteration.md`) and under `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1376-fan-sector-iteration` at c1a7d72ca (lead-batch20-1223 with F-1225 merged), called the base, scratch folder `E:/projects/cfd/w49i-work/f1376-scratch`.

Size (agent): done; 0; 1; 0; 300000

## What was measured beforehand

Both cases are fan passages with rotational periodic faces, k-omega SST, SIMPLEC in the rotating frame, first-order upwind:

- **small**: the shipped `example-projects/axial-fan/cases/fan01-passage-upwind.toml`, 4920 cells, 7 reports.
- **M**: the 120 mm fan of [ADR 1412](1412-f1338-registration-the-small-fan-with-an-outlet-in-radial-equilibrium.md), run `design/M` of `fan_radial_outlet_f1338.rs`, 121 572 cells, 8 reports, 3 of them moments. **M2** is M with `solver.convection = "tvd_minmod"`.

A copy of the base with clock reads only, on a gate branch deleted since (Actions run 51505598411, two `windows-latest` jobs, 4 logical processors, 2 cores), and once on this machine. This is no check of this item. Iterations 11 to 60 (small), 11 to 30 (M with 4 and 1 threads), 11 to 20 (the rest). Share of an iteration in %, the two jobs beside each other:

| Part | small, 4 threads | M, 4 threads | M, 1 thread | M2, 4 threads |
| --- | --- | --- | --- | --- |
| Assembly and field updates | 5.8, 6.0 | 4.8, 4.7 | 4.6, 4.5 | 5.4, 5.2 |
| Momentum solve, 3 components: CSR, ILU(0), BiCGStab | 6.6, 6.0 | 5.8, 5.5 | 5.5, 5.3 | 6.0, 5.7 |
| Pressure matrix, its CSR, residual | 1.7, 2.1 | 1.7, 1.8 | 1.5, 1.6 | 1.6, 1.7 |
| **AMG hierarchy, one an iteration** | **46.9, 45.8** | **55.1, 48.5** | **58.0, 53.4** | **53.6, 47.6** |
| CG and AMG cycles | 13.7, 13.8 | 16.0, 21.2 | 15.4, 18.6 | 15.2, 20.0 |
| Gradients of the flow solver | 0.4, 0.4 | 0.3, 0.4 | 0.3, 0.4 | 2.6, 2.9 |
| Turbulence | 13.8, 15.0 | 8.1, 8.6 | 7.4, 8.0 | 7.6, 7.9 |
| Monitors: the reports | 9.7, 9.5 | 7.5, 8.6 | 6.6, 7.6 | 7.2, 8.2 |
| Frame force, eddy viscosity, step control | 1.2, 1.3 | 0.7, 0.7 | 0.6, 0.7 | 0.7, 0.7 |
| Wall distance (once, at the start: 7.7 to 13.6 s for M) | 0 | 0 | 0 | 0 |
| **Seconds an iteration** | 0.061, 0.037 | 1.97, 1.19 | 2.27, 1.32 | 2.01, 1.20 |

There is no block solve in the steady momentum equation: the rotational seam is lagged there, and each component is solved alone. The pressure matrix and hierarchy are built once an iteration already, so what F-1225 shared is not repeated here.

Inside, for M with 4 threads (in % of the iteration):

- The two sparse products of the hierarchy, `A P` and `R (A P)`, take **39.6 and 33.2**; the smoothed prolongator, by a sort of each row, 4.8 and 5.6; the rest of the set-up (copies of the matrix, strength, pivots) 5.8 and 5.1; the spectral radius 3.2 and 2.8.
- On this machine with 1 thread the products cost by level (rows 121 572, 34 451, 6767): 5.8, 16.5, 15.9 of 38.5. The two products of the third level form 81 and 59 million terms with rows that fill up to 60 % of 499 columns.
- The reports: **6.5 and 7.7** is a least-squares gradient in **every** cell, made 9 times (3 components for each of 3 moment reports), of which only the wall cells of the patch are read.
- Momentum: 3 conversions to CSR (1.4, 1.4) and 3 factorisations (1.6, 1.0), of a matrix that depends on the component only where a boundary condition does.

**What the two neighbour items could reach.** F-1133 (pressure solve on the GPU): the rows pressure matrix, hierarchy and cycles, 72.8 % and 71.5 %; the cycles alone, with the hierarchy still built on the CPU, 16.0 and 21.2 %. F-1185 (parallel scaling): 4 threads take 0.87 and 0.90 of the time of 1. The products gain only 13 to 25 %, because `run_serial` looks at the number of rows and the third level's 6767 rows with 140 million terms run on one thread. That is left to F-1185.

## Design

Every change gives the same bits by one argument: each stored number comes from the same operations on the same numbers in the same order.

**D1, the sparse product** (`CsrMatrix::matmul`). The terms of an entry are added in the order they are added now, starting at +0. New: column numbers of the right factor in 32 bits; the two work lists of a thread are used again by its next block of rows and not made anew for each 512 rows; and for a right factor with few columns (at most 2048) the pattern of a row is collected as a bit set from bit sets of the right factor's rows, which replaces the test of each term and the sort of the row. Where the right factor's row is also filled well, its row is added as a dense row. That adds `a * 0`, which changes nothing: a sum that starts at +0 is never -0, and a row whose factor `a` is not finite takes the other route. A matrix with columns beyond 32 bits takes the route of now. The split over threads, `run_serial` and the looks at a cancel stay.

**D2, the set-up of the hierarchy** (`build_level`). A prolongator row is summed in place, by the order of its terms, without the sort of (column, value) pairs, in blocks of rows by the rule that `matmul` uses. The filtered matrix is made once and not copied.

**D3, wall gradients** (rcfd-fv `gradient.rs`, rcfd-post `integrals.rs`). `least_squares_at(geom, cells, bvals, at)` gives the gradient in the listed cells only, from their faces in ascending order, which is the order in which the whole-field loop adds them. `force_and_moment` and `second_order` read it for the wall cells of their patch.

**D4, the momentum matrix** (`simple.rs`). Inside one iteration the CSR and its ILU(0) of a component are used for the next component when its matrix has the same bits; the right-hand sides stay their own. Nothing is kept beyond the iteration. `SimpleSolver::momentum_builds` counts the builds.

Not changed: the assembly, the AMG cycle, CG, BiCGStab, aggregation, the number of threads of any loop, the solver of transient runs.

**Estimate**, from the parts of M with 4 threads: products 39.6 and 33.2 at 0.6 of their time (the third level at about 0.4, the others at about 0.7), 14.5; prolongator and copies 3.5; reports 7; momentum 1.7: together 27, so a ratio of **0.75**. The limit is set at **0.85**, for the products' share of memory access, which no count of operations shows.

## Checks

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| T0 | by part | the table above, and the same table for the tip on hosted runners | given | acceptance | given | none | unchanged default output |
| L1 | D1 | `matmul` against a copy of the present loop in the test: 300 random pairs, right factors of 1 to 5000 columns, sparse and filled rows, empty rows, stored zeros of both signs, sums that cancel, infinite and NaN factors; on 1 and 2 threads | pattern equal, every value the same bits (a NaN is a NaN) | tolerance table, bit-identity | equal | exact | code verification |
| L2 | D2 | every level's operator and prolongator against a copy of the present set-up in the test: 7-point Laplacians, a stretched one, one with rows of zero sum, a random one | same bits | tolerance table, bit-identity | equal | exact | code verification |
| G1 | D3 | `least_squares_at` against `least_squares` in all cells and in a list, on a skewed 3D mesh, a fan sector and a 2D mesh with empty faces | same bits | tolerance table, bit-identity | equal | exact | code verification |
| N1 | built once | builds of the momentum CSR and ILU an iteration: the shipped small sector; a box with a symmetry plane, where the components differ | 1; at least 2 | acceptance | 1; 2 | exact | code verification |
| B2 | same bits | digests of all fields, the flux and every monitor value: small, 100 iterations; `cases/axial_fan_sector`, 100; `cases/axial_fan_cgrid`, 100; M and M2, 14 each; the symmetry box of N1, 30; base against tip | equal | acceptance | equal | exact | unchanged default output |
| V1 | iteration cost | hosted timing of M, below | `<= 0.85` | acceptance: chosen from the parts | 0.75 | 1.13 | unchanged default output |
| R1 | unchanged | unedited: `baseline_hashes`; rcfd-api `fan_sector`, `fan_cgrid_case`, `mrf_cyclic_seams_w44c`, `rotor_interface`, `gradient_schemes_sector_f1322`, `fan_convection_scheme_f1324`, `first_fan_flow_f1312`, `fan_radial_outlet_f1338`, `f1145_wall_force_report_component`, `force_effective_w49a`, `moments_w49g`, `cancel_inside_lag_f1303`; rcfd-turb `sst_true_seams_f1252`; rcfd-post `f966_second_order_wall_force`; all of rcfd-linalg; `--lib` of rcfd-fv and rcfd-post; rcfd-fem `si_amg`; rcfd-cli `serve_cancel_f1281` | 0 failed; a failure is shown on the base too | acceptance; rule 3 | 0 | exact | unchanged default output |
| Q | rules | rustfmt, clippy of the four crates, `process_report.py --check`, `docs_site`, `git apply --check` of all mutation patches | clean, but for generated pages | rules 7, 9 | clean | exact | code verification |

### V1, the timing

As V1 of [ADR 1462](1462-f1225-registration-one-pressure-matrix-per-step-with-periodic-faces.md): a workflow on a gate branch of this item alone, deleted afterwards; 6 jobs on `windows-latest`, processor recorded; base and tip built in release in each job with the same added example, `RAYON_NUM_THREADS=4`; 6 rounds, base first and tip first in turns. A run makes 14 iterations of M; its value is the mean of iterations 5 to 14. A job's ratio is the median of the tip's 6 values over the median of the base's 6. **V1's value is the median of the jobs' ratios.** Every job that ends with all its runs counts; one that breaks off for a cause outside the code is started again once, recorded. The base's first three runs over its last three are recorded as the noise.

Recorded, not judged: the same for small (60 iterations, mean of 11 to 60) and M2 (one round of base and tip), and M with 1 thread (one round).

### Mutations

MA the sum starts from the first term and the dense row takes a factor that is not finite: L1. MB the bit set of a row leaves out its last word: L1. MC the prolongator adds its terms in the reverse order: L2. MD `least_squares_at` takes the faces in the order of `cell_faces`, unsorted: G1. ME D4 always says equal (a stale momentum matrix): B2's symmetry box, and a unit check against separate solves. MF D4 never says equal: N1. **MD and ME are committed beside the tests.**

## Decision rule

**done** when every row is met in its registered run and every mutation is caught. If V1 alone is missed the change stays, since it gives the same bits, V1 is recorded with its number, and the item is **partial**. A bit that differs in L1, L2, G1 or B2 stops the change.

## Not covered

Runners other than Windows; more than 4 threads; meshes above 121 572 cells, though the maintainer's fine meshes are larger; the number of iterations a run needs; the start of a run (20 to 34 s for M, 8 to 14 s of it the wall distance); the maintainer's own fan, which no agent has.

## Amendment 1 (2026-12-24): D1 as it is built, and its two mutations

Written after the code and after a first run of L1 and L2, and before G1, N1, B2, R1, V1 and every mutation. No limit and no check changes.

D1 is built in another way than the text above says, still with each entry's terms added in the order of before. Loops tried on the matrices of M showed that the set of bits for every term and the dense rows save little; what costs is the test of each term for a new column, the sort, and lists that grow.

- **A product whose rows have 512 terms or more on average**: a sum for every column. An unused one is -0, and each term is added as `a * b + 0`. Such a term is never -0, nor is a sum of such terms, so a sum that is still -0 has had no term; and the sum has the bits of one that starts at +0. The columns are then read off in order, only in the groups of 8 or more columns that the right factor's rows fill. No test of a term, no sort.
- **Any other product**: the sums stand in the order in which their columns are met, and the columns are sorted.
- There is no limit of 2048 columns, no dense row and no other route for a factor that is not finite. A right factor of more columns than 32 bits number is refused with a message; such a matrix would need more than 32 GB for one list of the old loop.
- On one thread the rows are written to the result directly and not joined from blocks.

D2: the prolongator's row takes its sums in the order its columns are met and sorts these; the filtered values use the pattern of the matrix itself, so no copy of the pattern is made.

**Mutations MA and MB** are therefore: MA the term is added without the `+ 0` (a product that is -0 leaves its column unused): L1. MB the groups of a row leave out its last word: L1. The others stay.

## Addendum 1 (2026-12-24): results

Code: 0852afc82. Every registered check ran on it once.

| Row | Limit | Measured | Met |
| --- | --- | --- | --- |
| T0 | given | below | yes |
| L1 | same bits | 300 pairs (196 of few terms, 104 of many, 51 with values that are not finite, 204 597 stored zeros) and two larger products on 1 and 2 threads: equal | yes |
| L2 | same bits | all levels of 4 hierarchies (3 to 5 levels, up to 34 000 rows) on 1 and 2 threads: equal | yes |
| G1 | same bits | skewed box (240 cells), fan sector (4920), 2D channel (56), in all cells and in a list: equal | yes |
| N1 | 1; at least 2 | fan sector 1 in each of 6 iterations; duct with a symmetry plane 3 from the second iteration on (x, y, z: only the last matrix is kept) | yes |
| B2 | equal | the 6 digests are equal in base and tip | yes |
| V1 | `<= 0.85` | **0.694**, the median of 6 jobs: 0.659, 0.660, 0.694, 0.695, 0.715, 0.728 | yes |
| R1 | 0 failed | rcfd-linalg 154, rcfd-fv and rcfd-post units 151, `f966` 4, `sst_true_seams_f1252` 4, `si_amg` 4, `baseline_hashes` 3, rcfd-api 44, rcfd-cli 4 passed; 0 failed. Tests marked `ignore` did not run | yes |
| Q | clean | rustfmt, clippy with `-D warnings`, `docs_site` clean; all 582 mutation patches apply; `process_report.py --check` names `docs/adr/index.md` only, which the lead generates | yes |

### V1 by job

Actions run 51517739452, `windows-latest`, 4 logical processors, all jobs ended in the first attempt; base and tip gave the same digest in every run. Seconds an iteration, medians of 6 runs.

| Processor | M base | M tip | **M** | Base, first 3 to last 3 | small | M2 | M, 1 thread |
| --- | --- | --- | --- | --- | --- | --- | --- |
| AMD EPYC 7763 | 1.969 | 1.299 | 0.660 | 1.002 | 0.747 | 0.670 | 0.669 |
| AMD EPYC 7763 | 1.977 | 1.304 | 0.659 | 1.014 | 0.754 | 0.671 | 0.674 |
| AMD EPYC 9V74 | 1.580 | 1.096 | 0.694 | 0.982 | 0.770 | 0.696 | 0.708 |
| AMD EPYC 9V74 | 1.634 | 1.135 | 0.695 | 0.978 | 0.764 | 0.695 | 0.727 |
| AMD EPYC 9V45 | 1.209 | 0.864 | 0.715 | 0.991 | 0.767 | 0.697 | 0.731 |
| AMD EPYC 9V45 | 1.173 | 0.853 | 0.728 | 1.029 | 0.780 | 0.717 | 0.739 |
| **Median** | | | **0.694** | | 0.765 | 0.695 | 0.717 |

### T0, base and tip by part

One job of the same run (EPYC 9V74, 4 threads), clock reads added to both. Milliseconds an iteration:

| Part | small, base | small, tip | M, base | M, tip | M2, base | M2, tip |
| --- | --- | --- | --- | --- | --- | --- |
| Assembly and field updates | 2.6 | 2.8 | 79 | 77 | 90 | 89 |
| Momentum solve (3 components) | 3.0 | 2.3 | 89 | 60 | 95 | 68 |
| Pressure matrix, its CSR and residual | 0.8 | 0.9 | 26 | 25 | 26 | 26 |
| Hierarchy | 21.3 | 14.3 | 819 | 478 | 825 | 479 |
| CG and AMG cycles | 7.0 | 7.1 | 282 | 280 | 281 | 283 |
| Gradients of the flow solver | 0.2 | 0.2 | 6 | 6 | 43 | 43 |
| Turbulence (k-omega SST) | 6.7 | 6.9 | 128 | 126 | 124 | 123 |
| Monitors: reports | 4.5 | 1.4 | 124 | 13 | 123 | 14 |
| Frame force, eddy viscosity, step control | 0.6 | 0.6 | 11 | 11 | 11 | 11 |
| **Sum** | 46.7 | 36.6 | 1564 | 1076 | 1619 | 1137 |

The wall distance is made once, at the start, and is in no iteration. Of the hierarchy of M, the two products fell from 561 to 317 ms and the prolongator from 83 to 30. **What the neighbours could reach now**: F-1133, the pressure matrix, hierarchy and cycles, 72.8 % of the tip's iteration of M (cycles alone 26.1 %); F-1185, 4 threads take 0.89 of the time of 1 (median of the 6 jobs, M), so nearly all of the iteration is open to it.

### Mutations

MA: L1 and L2. MB: L1 and L2. MC: L2. MD: G1. ME: N1's duct (1 build in place of 3) and B2's symmetry box (another digest). MF: N1. MD and ME are committed beside `fan_iteration_f1376.rs`, MC beside `hierarchy_bits_f1376.rs`.

### Deviations

- D1 and two mutations changed by amendment 1. L1 and L2 had run once before it; the code did not change after that run.
- ME's "unit check against separate solves" was not written. N1's count on the duct and the digest catch it.

Size (actual): done; 0; 1; 0; about 400000, an estimate

Decision: every row is met and every mutation is caught: **done**.

### Not shown

- Meshes above 121 572 cells, more than 4 threads, runners other than Windows, and the maintainer's own fan.
- The time of a whole run: the start is not faster, and the number of iterations is the same because the bits are.
- Memory was not measured. A product with many terms holds one sum for each column in each thread.
- Very small cases gain nothing: a duct of 240 cells took 0.190 to 0.194 ms an iteration against 0.185 to 0.188 on this machine, 2 to 3 % more. The cause was not looked for.
- The heavy fan runs marked `ignore` in the files of R1.

## Open questions for the maintainer

1. The hierarchy is still 44 % of the iteration of M. Keeping one for several iterations while the pressure matrix changes a little would save part of that, but gives other bits and perhaps more CG iterations. Should an option for it, off by default, be tried? **Recommended: yes, as its own item, after F-1133's result is known**, since a pressure solve on the GPU may change where the time goes.

## For the lead: roadmap entries

> Proposed status of F-1376: done.

> ADR 1467, 2026-12-24, done: a steady iteration of a fan sector with rotational periodic faces, k-omega SST and SIMPLEC costs less and keeps every bit. On a sector of 121 572 cells it takes 0.69 of the time of before (median of 6 hosted jobs with 4 threads, 0.66 to 0.73; limit 0.85), on the shipped sector of 4920 cells 0.77. Half of the iteration was the AMG hierarchy: its sparse products no longer test every term for a new column nor sort filled rows, and the prolongator is summed in place. Wall-force reports compute gradients only in the wall cells, where they built them in every cell nine times. The momentum matrix is factorised once for components that share it. The hierarchy is still 44 percent of the iteration, the cycles 26.

> Follow-ups: none; the question above would be one.
