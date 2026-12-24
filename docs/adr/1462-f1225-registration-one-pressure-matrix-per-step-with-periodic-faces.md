# ADR 1462: F-1225 registration: one pressure matrix and hierarchy per step with periodic faces

Status: **REGISTERED 2026-12-24, written before any code of F-1225 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on [the brief](briefs/f1225-shared-pressure-hierarchy.md) (`docs/adr/briefs/f1225-shared-pressure-hierarchy.md`) and under `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1225-shared-pressure-hierarchy` at 70366b5d5 (lead-batch20-1223), called the base, scratch folder `E:/projects/cfd/w49i-work/f1225-scratch`.

Size (agent): done; 0; 1; 0; 260000

## What was read and measured beforehand

[ADR 1184](1184-f207-diagnosis-channel-les-step-time.md) and [ADR 1098](1098-f1131-registration-amg-hierarchy-kept-while-the-matrix-bits-are-equal.md); in rcfd-fv `solve_pressure_inner` (`pressure.rs`), the momentum loop and `PeriodicLinks` (`pimple.rs`); in rcfd-linalg `matrix.rs`, `AmgCache` and `build_level` (`amg.rs`).

**The base is not the code ADR 1184 measured.** ADR 1184 measured fa2007c33, which built a hierarchy for each corrector. F-1131 (ADR 1098, merged since) keeps the hierarchy while the matrix has the same bits, so the correctors of the base share it already. The expected 0.73 to 0.79 counted that saving. What is left to save on the base is the CSR.

A copy of the base in the scratch folder, with clock reads only, was run on ADR 1184's R3 case (128 x 64 x 32 cells, 6 steps, the mean of steps 2 to 6) with 2 threads on this busy machine. This is no check of this item. Three runs gave 3.19, 3.08 and 3.07 s a step. The parts of the last:

| Part | Builds a step | Time | Share |
| --- | --- | --- | --- |
| pressure CSR (`from_triplets`, a sort of 1.8 million entries): initial residual and solve, for 2 correctors | 4 | 0.378 s | 12.3 % |
| AMG hierarchy | 1 | 0.734 s | 23.9 % |
| pressure CG | | 1.282 s | 41.7 % |
| momentum CSR with the periodic links: initial residual and solve, for 3 components | 6 | about 0.274 s | 8.9 % |
| of it `to_csr` | 6 | 0.079 s | 2.6 % |

**Arithmetic.** One pressure CSR a step in place of four, by the same sort: (3.07 - 0.28)/3.07 = 0.91. That is the first clause of the acceptance, and it does not reach 0.85. With each CSR built from the face lists by row (the cost of `to_csr`, 0.013 s) and one CSR for each momentum component: pressure 0.378 to 0.02 s, momentum 0.274 to 0.04 s, so (3.07 - 0.59)/3.07 = **0.81**. So the momentum part is taken in as well.

## Design

All of it gives the same bits by one argument: the same operations on the same numbers in the same order.

**D1, the CSR by row** (`LduMatrix::to_csr_with(extras)`, rcfd-linalg): the entries of a row are placed in the order diagonal, faces, extras; each row is sorted by column with a stable sort, and entries of one column are added in that order. `from_triplets` does the same on the list diagonal, faces, extras, with one stable sort of the whole list. A row's order and its sums are therefore equal. `to_csr` keeps its result.

**D2, the pressure matrix of the coupled branch**: a store for each thread, beside ADR 1098's, holds the LDU matrix and the periodic entries of the last matrix, and its CSR. The next solve compares its own with these, bit for bit (dimension, face addressing, diagonal, both face coefficients, entries). When all are equal the CSR is used again, for the initial residual and the solve; otherwise it is built. The hierarchy stays ADR 1098's, whose key is the whole CSR. A change of mesh, time step, relaxation, reference cell, seam or case changes the key, so nothing has to be told to forget. The matrix is still assembled in each corrector, since the right-hand side comes with it (0.5 % of the step).

**D3, the momentum matrix with periodic links**: a component's CSR is built once by D1 and used by its initial residual and its solve. Nothing is kept beyond the component.

**D4, a count** for the tests: `coupled_pressure_builds()` gives the CSR and hierarchy builds of the calling thread.

Not changed: the assembly, CG, the AMG, the branch without coupled faces, the block solve of turned seams, the steady solver's own solves other than through D2.

## Checks

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| N1 | once per step | the channel case of F-207 with 16 x 16 x 8 cells: builds in each of 5 steps with 2 correctors | 1 CSR and 1 hierarchy in every step | acceptance | 1, 1 | exact | code verification |
| K1 | no stale matrix | `solve_pressure` with periodic faces, solves in the order A, A, B, A, for B that differs from A in one value each time: a face inside, a periodic face, the fixed pressure of a boundary, the reference cell, the mesh; each against the solve alone in a new thread | 0 differing bits and iterations; A and B differ | tolerance table, bit-identity | 0 | exact | code verification |
| T1 | changed time step | periodic channel, `dt` changed twice in 9 steps | 0 differing bits of u, p and flux between the run with every step in a new thread (empty stores) and the run in one thread, in which the four cases T1 to T4 take their steps in turn | tolerance table, bit-identity | 0 | exact | code verification |
| T2 | moving mesh | the same box with inner points that move, periodic faces, 6 steps | as T1 | as T1 | 0 | exact | code verification |
| T3 | relaxation | PIMPLE with 3 outer iterations, momentum factor 0.7, then 0.5 | as T1 | as T1 | 0 | exact | code verification |
| T4 | interface that turns | periodic sector pair that slides, 8 steps, non-orthogonal passes | as T1 | as T1 | 0 | exact | code verification |
| B2 | against the base | digests of u, p, flux after every step of T1 to T4, of 20 steps of F-207's 16 x 16 x 8 channel and of 6 steps of R3: base against tip, the same file in both | equal | brief; acceptance | equal | exact | unchanged default output |
| L1 | D1 | `to_csr_with` against `from_triplets` on matrices with repeated faces, repeated entries, entries on the diagonal, zeros of both signs, no entries | equal in every array and bit | tolerance table, bit-identity | equal | exact | code verification |
| V1 | 0.85 | hosted timing, below | `<= 0.85` | acceptance | 0.81 | 1.05 | unchanged default output |
| R1 | unchanged | unedited: `baseline_hashes`; `f207_channel_les`; `amg_reuse_pressure_adr1098`, `amg_cache_adr1098`; `--lib` of rcfd-linalg and rcfd-fv; of rcfd-fv `consistent_periodic_defaults_f367`, `sliding_periodic_f304`, `sliding_periodic_coincidence_f720`, `ale_flows`; of rcfd-api `f302_seam_diffusivity`, `fan_sector`, `mrf_cyclic_seams_w44c`, `sliding_planar_case_f729`, `cancel_inside_lag_f1303` | 0 failed; a failure is shown on the base too | rule 3 | 0 | exact | unchanged default output |
| Q | rules | rustfmt, clippy of both crates, `process_report.py --check`, `docs_site`, `git apply --check` of all mutation patches | clean, but for generated pages | rules 7, 9 | clean | exact | code verification |

### V1, the timing

A workflow file on a gate branch of this item alone, deleted afterwards, runs 6 jobs on `windows-latest`. Each job records the processor model and the number of processors, and builds in release: the base, the tip, and fa2007c33 (ADR 1184's code). Each gets the same added test: R3's case, 6 steps, `RAYON_NUM_THREADS=4`, which prints the time of each step and the digest of the end state. A job makes 6 rounds, the order in turns: base, tip; tip, base; and so on. After each second round fa2007c33 runs once.

A run's value is the mean of its steps 2 to 6, as in ADR 1184. A job's ratio is the median of the 6 values of the tip divided by the median of the 6 of the base. **V1's value is the median of the jobs' ratios.** Every job that ends with all its runs counts. A job that breaks off for a cause outside the code is started again once, and this is recorded. The ratio of the base's first three runs to its last three is recorded as the noise.

Recorded, not judged: the ratio of the tip to fa2007c33, for which ADR 1184 expected 0.73 to 0.79. **The verdict is against the base of this branch**, the harder of the two readings of the acceptance.

### Mutations

MA the comparison of D2 always says equal (a stale matrix, and with it a stale hierarchy): K1, T1 to T4. MB it leaves out the periodic entries: K1. MC it leaves out the diagonal: K1. MD it never says equal: N1. ME `to_csr_with` keeps the last of two entries of one column in place of the sum: L1. **MA and MD are committed beside the tests.** A stale hierarchy alone (ADR 1098's key ignored) is MF: K1.

## Decision rule

**done** when every row is met in its registered run and every mutation is caught. If V1 alone is missed, the change stays, since it gives the same bits, V1 is recorded with its number and the item is **partial**. A bit that differs in B2, K1 or T1 to T4 stops the change.

## Not covered

Runners other than Windows; the device (CUDA) path, which gets the same CSR; meshes larger than R3's; memory, beyond the arithmetic: the store holds one LDU matrix and one CSR of the last coupled solve on the thread, about 50 MB at 262 144 cells.

## Amendment 1 (2026-12-24): a seam that turns by whole cells (K2)

Written after the mutations ran and before K2 is written or run. Nothing above is changed.

Mutation MB (the comparison leaves out the periodic entries) was **not caught** by K1 or T1 to T4. The reason: a changed coefficient of a periodic face changes the diagonal of its two cells as well, and the comparison sees that. The entries differ alone when the seam's partners change and nothing else does: a seam of equal faces that has turned by a whole number of cells. No case above has this. The code does compare the entries; what is missing is a check of it.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| K2 | no stale matrix, an interface that turns | as K1, on the closed box with equal coefficients: B has each face of `zmin` coupled to the `zmax` face one cell further in x (the last to the first), and back | 0 differing bits and iterations; A and B differ; the LDU part of A and B is equal, shown by equal `gamma`, coefficients and mesh | tolerance table, bit-identity | 0 | exact | code verification |

MB is run again on K2 and must be caught. K2 is a new test in the same file; no line of the present tests changes.

## Addendum 1 (2026-12-24): results

The code is a1591a6e2; V1 and R1 ran on it. After it came type names for clippy, tests and patches.

| Row | Limit | Measured | Met |
| --- | --- | --- | --- |
| N1 | 1 and 1 in every step | 1 CSR and 1 hierarchy in each of 5 steps | yes |
| K1 | 0 differ | 0 in the 20 solves; A and B differ in 288 or 289 of 290 values | yes |
| K2 | 0 differ | 0 in the 4 solves; A and B differ in 289 of 290 | yes |
| T1 to T4 | 0 differ | 0 after each of the 29 steps | yes |
| B2 | equal | the digests of T1 to T4 (29), of 20 steps of the small channel and of 6 steps of R3 are equal in base and tip | yes |
| L1 | equal | 200 matrices, 2831 added entries: equal | yes |
| V1 | `<= 0.85` | **0.779**, the median of 6 jobs: 0.741, 0.747, 0.764, 0.794, 0.800, 0.802 | yes |
| R1 | 0 failed | rcfd-linalg 23 and 4, rcfd-fv 119 and 19, `f207_channel_les` 4, `baseline_hashes` 3, rcfd-api 29 passed; 0 failed | yes |
| Q | clean | rustfmt, clippy with `-D warnings`, `docs_site` clean; all 573 mutation patches apply; `process_report.py --check` names `docs/adr/index.md` only, which the lead generates | yes |

### V1 by job

GitHub Actions run 51497709898, `windows-latest`, 4 logical processors in each job. Seconds are medians of a run's mean over steps 2 to 6. All 6 jobs ended in the first attempt, and base and tip gave the same digests in each.

| Processor | Base | Tip | Ratio | Base, first 3 runs to last 3 | fa2007c33 | Tip to fa2007c33 |
| --- | --- | --- | --- | --- | --- | --- |
| Intel Xeon Platinum 8573C | 4.1845 | 3.1022 | 0.7413 | 1.002 | 5.5278 | 0.561 |
| Intel Xeon Platinum 8573C | 4.6917 | 3.5036 | 0.7468 | 1.012 | 6.0387 | 0.580 |
| Intel Xeon Platinum 8573C | 5.1455 | 3.9319 | 0.7641 | 0.992 | 6.4673 | 0.608 |
| AMD EPYC 9V74 | 3.7724 | 2.9956 | 0.7941 | 1.037 | 4.5447 | 0.659 |
| AMD EPYC 9V45 | 3.0118 | 2.4097 | 0.8001 | 0.986 | 3.7465 | 0.643 |
| AMD EPYC 7763 | 3.9655 | 3.1802 | 0.8020 | 1.019 | 5.2639 | 0.604 |

On this machine, once each with 2 threads and other work running: 2.957 s and 2.413 s, 0.816.

### Mutations

MA (a stale matrix): K1 and T1 to T4. MB (the periodic entries left out): not caught at first, caught by K2 of amendment 1. MC (the diagonal left out): K1. MD (never kept): N1. ME (last entry in place of the sum): L1. MF (a stale hierarchy, ADR 1098's key ignored): K1 and T1 to T4. MA is committed beside the rcfd-fv test, MD beside the rcfd-turb test.

### Deviations

- MB was not caught by the registered checks; amendment 1 added K2.
- R1 was started twice. The first start was stopped while it compiled, before any test ran, because its shell had a time limit.
- Clippy named two types, one in `pressure.rs` and one in the new test. They have names now; clippy, the new tests, `amg_cache_adr1098`, `amg_reuse_pressure_adr1098`, `f207_channel_les`, `baseline_hashes` and the unit tests of rcfd-linalg ran again after that of `pressure.rs`, all passed.

Size (actual): done; 0; 1; 0; about 280000

Decision: every row is met and, with K2, every mutation is caught: **done**.

### Not shown

- That fa2007c33 is slower only for the reason ADR 1184 gives: other changes lie between it and the base.
- Runners other than Windows, more than 4 threads, the CUDA device.
- The heavy checks of F-207 (H1, P1): not run. The 20 and 6 steps above have the bits of the base.
- The gain with turned (rotational) seams: their momentum block solve is unchanged and still sorts; not timed.
- Memory was not measured.

## Open questions for the maintainer

None.

## For the lead: roadmap entries

> Proposed status of F-1225: done.

> ADR 1462, 2026-12-24, done: the pressure matrix with periodic faces is built once per step and shared by the correctors and their initial residuals, and with it the one AMG hierarchy that F-1131 keeps; it is used again only when the matrix has the same bits. The matrix is now built row by row in place of a sort of all its entries, also for the momentum components with periodic links, which build it once each. Every result keeps its bits. The step of the channel case of ADR 1184 (262 144 cells, 4 threads) takes 0.78 of the time of the code before this item (median of 6 hosted jobs, 0.74 to 0.80; limit 0.85) and 0.61 of the time of the code that ADR 1184 measured.

> Follow-ups: none.
