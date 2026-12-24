# ADR 1492: F-1386 registration: the pressure hierarchy leaves out cells whose diagonal outweighs their connections

Status: **REGISTERED 2026-12-24, written before any code of F-1386 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on [the brief](briefs/f1386-amg-dominant-rows.md) (`docs/adr/briefs/f1386-amg-dominant-rows.md`) and under `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1386-amg-dominant-rows` at 22fd4976f (lead-batch20-1223 with F-1185), called the base, scratch folder `E:/projects/cfd/w49i-work/f1386-scratch`.

Size (agent): done; 0; 1; 1; 62582

## What was read

The reading list of the brief. Nothing was run or tried for this item before this text.

ADR 1482: on the wedge venturi (6900 cells, `sigma = 0.40`) step 2 has about 810 cells whose cavitation slope `-K` is above ten times the rest of their diagonal. The hierarchy then has nine levels, `[6900, 2111, 1164, 821, 573, 445, 336, 233, 128]`, whose entries are 42 times those of the first level (1 400 083 over 33 770); from the fourth level on they are nearly dense. Step 2 takes 81 to 147 s, and 0.8 to 1.2 s without AMG. That the dominant cells cause this is a reading there, not shown by a run without them. **This item tests that reading.** If it is wrong, V2 or V1 is missed and that is recorded.

## Design

**D1, the option.** `AmgSettings::dominant_rows_out: bool`, `false` by default, and `LinearOptions::amg_dominant_rows_out: bool`, `false` by default, which `LinearOptions::amg_settings` passes on. A flow solver gets it through its `linear` settings (`VofSettings::linear` here), so no file of the VOF part changes. It is not a key of the case schema.

**D2, the test.** On each level row `i` is dominant when `a_ii >= 2 * sum_(j != i) |a_ij|`. Such a row needs no coarse correction: with the other values held, one Gauss-Seidel step leaves in it at most half of the largest error of its neighbours, and one cycle makes two steps. A dominant row therefore cannot carry a smooth error, which is all that a coarse level is for.

Why the factor is 2 and not the 10 of ADR 1482's count. In a row with `m` equal connections to rows like itself, a connection is strong when `a_ii <= |a_ij| / theta`, so when the diagonal is at most `1 / (theta m)` times the sum: 3.1 for `m = 4`, 2.1 for `m = 6`, with `theta = 0.08`. Above that the row has no strong connection at all and becomes an aggregate of its own. With a factor of 2 none of those rows stays in the coarsening. The factor is a constant, not a setting, and is not searched for.

**D3, what leaving out means.** A dominant row gets no aggregate and its row of the prolongator is empty. A connection to it is not strong, and it is dropped from the filtered matrix without being added to the diagonal: seen from the neighbour, a dominant cell acts like a cell with a fixed value, so the constant is not a smooth error there. The Galerkin product and the smoother use the full matrix as before. With a symmetric positive definite matrix and a prolongator of full column rank the coarse matrix and the cycle stay symmetric positive definite, whatever rows are empty. The limit of 0.85 at which coarsening stops compares the aggregates with the rows that are left, not with all rows.

**D4, a level of dominant rows alone** ends the hierarchy and is solved by sweeps (the 20 pairs already used above 2000 unknowns), not by a dense factorisation: they reduce the error at least by `2^-40`.

**D5, threads.** The test and the sums run by rows on the pool, each row by itself, so F-1185's equal bits hold. The smoother is not touched, so its tiles stay.

With the option off, no operation changes. With it on and no dominant row in any level, the hierarchy has the bits of the option off.

The theory of smoothed aggregation is that of Vanek, Mandel and Brezina (1996), which `amg.rs` cites. That codes leave out rows by the size of their row sum is known to me from memory only, and no source was read; the test above is derived here.

## Estimate

Step 2 has 180 re-linearisations. A hierarchy with entries like those of step 1 costs about 5 ms to build and 0.5 ms for a CG iteration (ADR 1482: 0.241 s for 48 and 0.149 s for 308), so `180 * 5 + 614 * 0.5` ms, 1.2 s, with the rest about 1.4 s. Without AMG 0.8 to 1.2 s. Ratio about 1.3.

## Checks

New tests: `crates/rcfd-linalg/tests/amg_dominant_rows_f1386.rs` (U) and `crates/rcfd-fv/tests/cavitation_dominant_rows_f1386.rs` (V, B). The venturi and its settings are those of ADR 1482: two steps of 1e-5 s, `amg_pressure = true`, and now `linear.amg_dominant_rows_out = true`.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| V1 | time | hosted, 4 jobs, 4 threads, 5 rounds in turns: wall time of step 2 with AMG and the option over that with `amg_pressure = false`, medians of the rounds | `<= 2` in every job | acceptance | 1.3 | 1.5 | code verification |
| V2 | entries | every re-linearisation of steps 1 and 2: entries of all levels over those of the first | `<= 3` | acceptance | 1.6 | 1.9 | code verification |
| V3 | pressure | after step 2: largest difference of p between the run with the option and the run without AMG, over the largest p | `<= 1e-8` | acceptance | 5e-11 | 200 | code verification |
| B1 | threads | the venturi with the option: digests after steps 1 and 2 at 1, 2, 3, 4 and 16 threads | equal | tolerance table, bit-identity | equal | exact | code verification |
| B2 | defaults | base against tip, option off, the same added file: digests after steps 1 and 2 | equal | acceptance; tolerance table, bit-identity | equal | exact | unchanged default output |
| U1 | works alone | 5-point matrix of a 120 x 120 grid, `1e3` added to the diagonal of every seventh cell and of a block of 30 x 30: entries over those of the first level; CG to a relative 1e-12 against a chosen solution, relative error in the largest norm | `<= 3`; `<= 1e-8` | acceptance; tolerance table, two routes | 1.6; 1e-11 | 1.9; 1000 | code verification |
| U2 | threads | a 400 x 400 grid with the same additions: every level, prolongator and one cycle at 1, 2, 3, 4 and 16 threads | 0 values with other bits | tolerance table, bit-identity | 0 | exact | code verification |
| U3 | no dominant row | 7-point matrix of a 20 x 20 x 20 grid with one side fixed by half a connection: option on against off, every level and one cycle | 0 values with other bits | tolerance table, bit-identity | 0 | exact | code verification |
| U4 | dominant rows alone | diagonal ten times the sum, 400 and 3000 rows: one level, no dense factor, and CG to a relative 1e-12 against a chosen solution | as stated; error `<= 1e-8` | D4; tolerance table, two routes | 1e-12 | exact; 1e4 | code verification |
| U5 | symmetric | `x . M y` against `y . M x` for the cycle `M` of U1's matrix, 5 pairs of vectors | relative difference `<= 1e-12` | tolerance table, rounding | 1e-14 | 100 | code verification |
| U6 | kept hierarchy | `AmgCache` asked for the same matrix with the option off, on, on | builds 1, 2, 2 | ADR 1098 | equal | exact | code verification |
| T1 | defaults | the hosted jobs: run time of L2 (`large_mesh_bench`), tip over base, 5 rounds in turns, the median of the jobs | `<= 1.10` | tolerance table, run time budget; ADR 1482 T1 | 1.00 | 1.10 | unchanged default output |
| R1 | unchanged | unedited: `baseline_hashes`; all of rcfd-linalg; `--lib` of rcfd-fv; of rcfd-fv `cavitation`, `cavitation_cost_f1227`, `cavitating_venturi`, `amg_reuse_pressure_adr1098`, `vof_dambreak_amg`, `pressure_matrix_shared_f1225`, `amg_definiteness_f474` | 0 failed; a failure is shown on the base too | rule 3 | 0 | exact | unchanged default output |
| Q | rules | rustfmt, clippy, `process_report.py --check`, `docs_site`, `git apply --check` of all mutation patches | clean, but for generated pages | rules 7, 9 | clean | exact | code verification |

**Recorded, not judged:** the levels, entries and CG iterations of step 2 with the option; the split of its time (`cavitation_cost`); how many rows each level leaves out; the same made matrix of U1 with the option off; step 2 with the option at 1 thread.

V1 and T1 come from one workflow on a gate branch of this item, at most 2 jobs at a time, deleted afterwards. The order of the arms is reversed every round. A job that breaks off for a cause outside the code is started again once, recorded.

### Mutations

MA dominant rows are given aggregates of their own again: V2, U1. MB `amg_settings` does not pass the option on: V2. MC the comparison of the settings leaves the option out: U6. MD the test takes the sum without magnitudes, so that every row with a negative sum passes: U3. **MA and MC are committed beside the tests.**

## Decision rule

**done** when every row is met in its registered run and every mutation is caught. If V1 or V2 is missed, the item is **partial** with the numbers and the split of the time that is left. A differing bit in B2, U3 or R1 stops the change.

## Not covered

Other `sigma`, later steps and other meshes; the elastic AMG (`amg_elastic.rs`); device solvers; a case key; the option as a default; why the coupling needs so many re-linearisations (F-1387, F-1392).

## Sources read (2026-12-24)

Written before any code. Y. Notay, "An aggregation-based algebraic multigrid method", Electronic Transactions on Numerical Analysis 37 (2010), pages 123 to 146, read in the publisher's open copy. Its Algorithm 2.1 (page 126) starts from the rows that are not marked by `a_ii > 5 sum_(j != i) |a_ij|`; the nodes of the marked rows "are not associated to any aggregate", since "a fast reduction of the error at the corresponding node can be obtained without multilevel enhancement". So leaving such rows out is a published step. It replaces what "Design" says from memory.

Two things differ here, and stay as registered. The factor is 2, for the reason in D2: with this code's strength test rows between 2 and 5 would have no strong connection and stay alone. And the test is made on every level, where the paper makes it on the first alone: this code smooths its prolongators, so a coarse row can be dominant although no fine row that makes it up was left out.

## Amendment 1 (2026-12-24): when coarsening stops, and U7

Written after the first run of U1 to U6, all met, and before any run on the venturi. No limit moves.

U1 showed a fault of D3 that its limits do not catch. With the option the hierarchy had two levels, 14 400 and **1978** unknowns, the second factorised dense at about 5e9 operations. On that level most rows are dominant and the few that are left do not aggregate, so "0.85 of the rows that are left" stops the coarsening, and D4 does not help because not every row is dominant. That is the cost ADR 1482 first suspected, made by this option.

**The limit of 0.85 now compares the aggregates with all rows of the level**, as with the option off. That is the question it is there to answer: is the next level enough smaller to be worth it. Rows that are left out do make it smaller.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| U7 | works alone | U1's matrix with the option: unknowns of the coarsest level | `<= 150` | `max_coarse`, below which the dense solve is meant to be used | 60 | 2.5 | code verification |

U1 to U6 run again on the changed code.

## Addendum 1 (2026-12-24): results

Measured on the code of 6b18192a8. Hosted run 51566909439, `windows-latest`, 2 cores with 4 logical processors, 4 threads, 4 jobs, at most 2 at a time.

| Row | Limit | Measured | Met |
| --- | --- | --- | --- |
| V1 | `<= 2` in every job | 0.440, 0.432, 0.440, 0.434 | yes, but see below |
| V2 | `<= 3` | 1.352 in step 1, 1.339 in step 2 | yes |
| V3 | `<= 1e-8` | 4.97e-11 (7.8e-4 Pa) | yes |
| B1 | equal | `9f1348fb33dcad9c`, `6aa0c4be1d5e4d6d` at 1, 2, 3, 4 and 16 threads | yes |
| B2 | equal | `98affcedc07096ec`, `4cc59218330af15e`: base and tip in all 4 jobs, and those of ADR 1482 | yes |
| U1 | `<= 3`; `<= 1e-8` | 1.161; 2.5e-9 | yes |
| U2 | 0 | 0 | yes |
| U3 | 0 | 0 | yes |
| U4 | one level, no dense factor; `<= 1e-8` | as stated; 4e-16 for both sizes | yes |
| U5 | `<= 1e-12` | at most 1.1e-14 | yes |
| U6 | 1, 2, 2 | 1, 2, 2 | yes |
| U7 | `<= 150` | 34 | yes |
| T1 | `<= 1.10` | 0.993 (0.990 to 1.000) | yes |
| R1 | 0 failed | all of rcfd-linalg, rcfd-fv `--lib` and the seven named files, `baseline_hashes` at 1 and 4 threads: 0 failed | yes |
| Q | clean | rustfmt, clippy, `docs_site` clean; all mutation patches apply; `process_report.py --check` names only `docs/adr/index.md` | yes |

### Step 2

| Runner | With AMG, before | With AMG and the option | Without AMG |
| --- | --- | --- | --- |
| AMD EPYC 9V74 | 89.7 s | 0.784 s | 1.784 s |
| AMD EPYC 9V74 | 90.8 s | 0.818 s | 1.888 s |
| AMD EPYC 7763 | 113.3 s | 1.066 s | 2.466 s |
| AMD EPYC 7763 | 116.4 s | 1.086 s | 2.469 s |

The step takes about a hundredth of the time. Its last hierarchies have 6900, 1176, 154 and 17 unknowns with 33 770, 9964, 1410 and 85 entries, against nine levels and 42 times the entries. The 180 re-linearisations take 622 CG iterations (614 before). On one runner: assembly 0.08, set-up 0.31, iterations 0.33, source 0.16 s of 0.89.

**ADR 1482's reading of the cause is confirmed**: with the dominant cells out, and nothing else changed, the slow coarsening, the filling and the time are gone.

**V1 is met, but its divisor is too large.** ADR 1482 measured 0.76 to 1.22 s for the step without AMG. Here it takes 1.8 to 2.5 s with 4 threads. On this machine the same code takes 0.86 s with 1 thread and 1.13 s with 2. The likely cause is F-1185, whose tiled sweeps start at a size where waking the threads costs more than the sweep; the lead was told, and an amendment of ADR 1473 settles it. Against a run without AMG as fast as in ADR 1482 the ratio would be near 1, still within 2, but that is an estimate from different runs. V1 should be read again on the repaired code.

### U1's matrix without the option

Levels of 14 400, 4806, 3338 and 2768 unknowns with 30 times the first entries, the last factorised dense; 11 CG iterations. With the option 14 400, 1978 and 34, and 10 iterations.

### Mutations

MA U1 (its new row U7: 3228 unknowns) and V2 (8.9). MB V2 (41.5). MC U6. MD U3. All caught. MA and MC are committed beside the tests.

### Deviations

- Amendment 1: when coarsening stops, after the first run of U1.
- `LinearOptions::amg_settings` was split in two, because two committed mutation patches name its lines.
- Not recorded, though announced: how many rows each level of the venturi leaves out, and the time of step 2 with the option at 1 thread.
- The estimate of V1 was 1.3. The hierarchy costs about a third of what I assumed, and the divisor is larger, as said.
- The hosted run used snapshots of the crates on top of the public main, without the history of the lead's branch.

Size (actual): done; 0; 0 on this machine; 1; 62582 and the paper

Decision: every row is met and every mutation is caught: **done**.

### Not shown

- Other `sigma`, later steps, 3D meshes, other flows with a dominant diagonal (small time steps, immersed solids).
- Whether the option costs iterations where the dominance is close to 2.
- Device solvers and the elastic AMG do not know the option. Overset pressure solves take the same settings, but were not run with it.

## Open questions for the maintainer

1. Should cases reach the option, by a key of the case schema? (a) Yes, beside the key of F-1393, which switches the AMG of the VOF pressure off. (b) No, Rust only. **Recommended: (a)**, as its own item after F-1393 has landed; until then F-1393's key is the way for cases.
2. Should it become the default for the VOF pressure with cavitation? It changes default results there in the last digits. **Recommended: not yet**: first the key and a longer venturi run.

## For the lead: roadmap entries

> Proposed status of F-1386: done.

> ADR 1492, 2026-12-24, done: an opt-in of the scalar AMG (LinearOptions::amg_dominant_rows_out, AmgSettings::dominant_rows_out) leaves rows whose diagonal is at least twice the sum of their connections out of the coarser levels. On ADR 1482's wedge venturi step 2 takes 0.78 to 1.09 s with AMG on hosted runners, where it took 88 to 116 s, and 0.43 to 0.44 of the time without AMG (limit 2). The levels are again four, 1.35 times the entries of the first (before: 42; limit 3), and the pressure agrees with the run without AMG to 5e-11. This shows that the cells with a dominant source slope were the cause. The results have the same bits at 1, 2, 3, 4 and 16 threads, and the defaults keep their bits. The run without AMG was slowed at 4 threads by F-1185 on this small mesh; the ratio is to be read again after that repair.

> Follow-ups: none; question 1 would be one.
