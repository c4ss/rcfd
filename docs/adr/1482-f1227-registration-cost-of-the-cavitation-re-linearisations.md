# ADR 1482: F-1227 registration: the cost of the cavitation pressure re-linearisations on the wedge venturi

Status: **REGISTERED 2026-12-24, written before any code of F-1227 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on [the brief](briefs/f1227-cavitation-cost.md) (`docs/adr/briefs/f1227-cavitation-cost.md`) and under `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1227-cavitation-cost` at 9d6fb50ff (lead-batch20-1223), called the base, scratch folder `E:/projects/cfd/w49i-work/f1227-scratch`.

Size (agent): done; 0; 0; 1; 187000

## What was read

The reading list of the brief. Nothing was run or measured for this item before this text.

**The numbers to explain** (ADR 1193 row C3c, 4 threads, a shared machine): step 1 took 0.44 s with 48 re-linearisations and 6.4 CG iterations each; step 2 took 310.37 s with 180 re-linearisations (the cap, 60 in each of 3 correctors) and 3.4 iterations each. Later single probes of the same mesh with other options gave 24.6 s (ADR 1194) and 15.9 s (ADR 1196) for 77 re-linearisations of step 2, so 0.2 to 0.3 s each.

**Dependency.** F-127 is partial. Two of its open points touch this item: the cost of a venturi step, which is this item, and the oblique symmetry planes of the wedge, whose spurious flow feeds the pressure that the source sees. The second can change how many re-linearisations a step needs, and so is a limit on what this item says about their number. Its other points (the bubble column, Euler-Euler, N3 to N5, tree equality) do not touch it.

**What batch 20 changes here.** The hierarchy store of ADR 1098 needs equal bits. Each re-linearisation puts a new slope on the diagonal, so it builds a new hierarchy every time. ADR 1462's store is for periodic faces, which the venturi does not have. ADR 1467 makes the sparse part of the build cheaper, not the dense factorisation of the coarsest level.

## The hypothesis

`CavIter::linearise` puts `-K >= 0` on the diagonal of each cell with an active source. Where `-K` is many times the cell's own coefficients, every connection of that cell falls below the strength threshold (`theta = 0.08`, against `sqrt(a_ii a_jj)`). `aggregate` then leaves the cell alone in an aggregate. When more than 0.85 of a level's nodes stay, `build_level` returns `None` and coarsening stops there, whatever the size. The coarsest level is factorised dense, in `(2/3) n^3` operations, where the set limit of 150 nodes was to keep it small. At `n = 1000` to `1700` this is 0.7e9 to 3.3e9 operations, about 0.3 to 1.7 s on one thread. This has the size of the observed cost, and it does not depend on the CG iterations.

At step 1 few cells cavitate, coarsening reaches 150 nodes and the factorisation costs about 1 ms.

The hypothesis can fail: the coarsest level can stay small at step 2, and the time then lies elsewhere. The split decides.

## Design

**D1, the opt-in.** `VofSettings::cavitation_cost: bool`, `false` in `VofSettings::new`. When it is `true`, each re-linearisation prints one line to standard error and leaves one record in `VofSolver::cav_costs` (the last step's). With `false` no clock is read and nothing is kept.

**D2, the record** (`CavCost`): the corrector and the number of the re-linearisation; `total`, the wall time of the whole re-linearisation by one outer clock; `source`, the linearisation before the solve and the exact source and its difference after it; the pressure part (`PressureCost`): `assembly` (divergence, matrix, initial residual), `setup` (the CSR and the hierarchy, or its comparison with the kept one), `iterate` (CG with its cycles), the CG iterations, the sizes of the levels, whether a hierarchy was built, and the number of cells whose slope is larger than ten times the rest of their diagonal; and `disc`, the convergence measure of the coupling. Each part has its own clock reads, none is a difference from `total`. Without AMG the set-up is inside `FvMatrix::solve` and counts under `iterate`; the levels are then empty.

**D3.** The clocks are in `solve_pressure_inner` (`pressure.rs`), given an optional place to write to, and in `CavIter::solve` (`vof.rs`). Nothing in rcfd-linalg is changed (F-1185 works there).

No repair is part of this item. What the numbers suggest goes to a question or a follow-up.

## Checks

The venturi is ADR 1192's as in ADR 1193 C3c: 345 x 20 cells, `sigma = 0.40`, 2 steps of 1e-5 s, 3 correctors, `amg_pressure = true`, everything else default. New test file: `crates/rcfd-fv/tests/cavitation_cost_f1227.rs`.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| N1 | each re-linearisation | step 1 of the venturi: number of records against `cav_iters`; sum of the CG iterations against `p_iters`; first level's size against the cells | equal | acceptance | equal | exact | code verification |
| S1 | split | steps 1 and 2: the sum of the parts over the sum of `total` | 0.95 to 1.00 in each step | acceptance (the time is split) | 0.99 | 1.04 | code verification |
| K1 | split | one pressure system solved twice from the same start: the second set-up, which only compares, against the first, which builds; the hierarchy flag | flag true, then false; second `setup` at most 0.5 of the first; equal bits of p | tolerance table, run time ratio 0.5; bit-identity | 0.1 | 5 | code verification |
| D1 | defaults | step 1 with the opt-in against without: p, p_rgh, u, flux, alpha, mdot and the step's diagnostics | 0 differing bits; no record without it | tolerance table, bit-identity | 0 | exact | unchanged default output |
| B2 | defaults | base against tip: digest of the state after each of the 2 steps, the same added file in both | equal | tolerance table, bit-identity | equal | exact | unchanged default output |
| V1 | located | step 2: the part (assembly, set-up, iterations, source) with the largest share of the time, and its share of the growth of the mean time per re-linearisation from step 1 to step 2 | both at least 0.5, for the same part in every job | acceptance (the part is located); half is the least that makes one part the cause | set-up, 0.95 and 0.95 | 1.9 | code verification |
| T1 | defaults | hosted wall time of step 2, tip with the opt-in off over base | `<= 1.10` | tolerance table, run time budget | 1.00 | 1.10 | unchanged default output |
| R1 | unchanged | unedited: `baseline_hashes`; `--lib` of rcfd-fv; of rcfd-fv `cavitation`, `cavitating_venturi`, `cavitation_venturi_sheet_f127`, `amg_reuse_pressure_adr1098`, `vof_dambreak_amg`, `pressure_matrix_shared_f1225` | 0 failed; a failure is shown on the base too | rule 3 | 0 | exact | unchanged default output |
| Q | rules | rustfmt, clippy, `process_report.py --check`, `docs_site`, `git apply --check` of all mutation patches | clean, but for generated pages | rules 7, 9 | clean | exact | code verification |

**The hypothesis has its own rows.** They decide what the cause is called, not whether the item is done.

| Id | Check | Holds when |
| --- | --- | --- |
| H1 | size of the coarsest level | every record of step 1 has at most 150; the records of step 2 above 150 carry at least 0.5 of step 2's time |
| H2 | the dense factorisation alone: `Amg::new` with `max_coarse = n` on a tridiagonal matrix of the median coarsest size of step 2, median of 3; scaled by `n^3` to each record and summed | at least 0.5 of step 2's set-up time |
| H3 | the slope as the cause | cells with a slope above ten times the rest of their diagonal: the mean count at step 2 is larger than at step 1, and at least half the median coarsest size of step 2 |

**Recorded, not judged:** the convergence measure `disc` at the 60th re-linearisation of each corrector of step 2, which says whether the cap or the tolerance ends them; the times of the 2 steps with `amg_pressure = false` (no hierarchy), and the largest difference of p from the AMG run relative to the largest p; the split with ADR 1196's `per_component_rau` on.

N1, K1, D1 and S1 at step 1 are fast tests. The 2-step runs are one ignored heavy test.

### The hosted run

A workflow file on a gate branch of this item alone, deleted afterwards, runs 4 jobs on `windows-latest`, `RAYON_NUM_THREADS=4`, in release. Each job records its processor, builds base and tip with the same added file (2 steps, wall times, digests), and takes 3 rounds in turns: base, tip; tip, base; base, tip. Then it runs the heavy test on the tip once. V1, S1 at step 2, H1 to H3 and the recorded values come from the heavy test, each job by itself. T1's job value is the median of 3 tips over the median of 3 bases, and **its verdict is the median of the jobs**. A job that breaks off for a cause outside the code is started again once, and this is recorded.

### Mutations

MA the clock of the set-up starts after the hierarchy is there, whose build then counts as iterations: K1. MB the opt-in starts each solve from the old pressure in place of the estimate: D1. MC no record for the first re-linearisation of a corrector: N1. **MA is committed beside the test.**

## Decision rule

**done** when every row of the first table is met in its registered run and MA to MC are caught, whatever H1 to H3 say: a part located with its numbers is the acceptance. If the hypothesis fails, the ADR says so and names the located part alone. If V1 is missed, the item is **partial**. A differing bit in D1 or B2 stops the change.

## Not covered

A repair; the later steps of the venturi and other `sigma`; why the coupling needs so many re-linearisations, beyond `disc`; machines other than the hosted Windows runners; the device path.

## Amendment 1 (2026-12-24): the commit the hosted run starts from

Written after the fast tests ran (N1, S1 at step 1, K1, D1, all met) and before the hosted run. Nothing above is changed; no limit moves.

The base 9d6fb50ff is not on the public remote, and neither are the nine commits of F-1358 that it merges. A timing branch from it would publish them, which is not this item's to do. The hosted run therefore uses its first parent, 4d2d2e795, which is public already, as the base, and the same commit with this item's changes under `crates/rcfd-fv` as the tip. Between the two commits rcfd-fv differs by ten added lines in `fsi.rs`, `motion_coupling.rs` and `pimple.rs` and a test, none of which the VOF solver runs on this case; rcfd-linalg, rcfd-core, rcfd-mesh, rcfd-gpu and `Cargo.lock` are equal. In addition the added file is run once on the base 9d6fb50ff and once on the branch on the local machine, and the digests are compared with the hosted ones (B2).

## Amendment 2 (2026-12-24): K1 also asks for a set-up time above zero

Written after the first run of the mutations, before their second run and before any result of the hosted run was read. Nothing above is changed; no limit moves.

Mutation MA was **not caught** by K1. Without its clock read the set-up time is 0 in both solves, and `0 <= 0.5 * 0` holds. MB (D1) and MC (N1) were caught. The code was right; the check was too weak. K1 now also asks that the second set-up take more than 0 s, which with the registered ratio makes the first positive too. The hosted run has the test file from before this line; its heavy test does not contain K1. All three mutations are run again.

## Amendment 3 (2026-12-24): a second reading of the cause (H4, H5)

Written after the hosted run was read and before the code and the run of the rows below. Nothing above is changed. V1 is met by that run whatever these rows give; they decide only how the cause is described.

The hosted run **refutes H1 and H2**: the coarsest level of step 2 has 17 to 131 unknowns and its factorisation is under 0.2 % of the set-up. What it shows instead are nine levels in place of four, `[6900, 2111, 1164, 821, 573, 445, 336, 233, 128]` against `[6900, 1179, 156, 20]`. From the third level on, each level keeps 0.70 to 0.78 of the one before, just under the 0.85 at which coarsening would stop. The second reading: these middle levels fill up through the Galerkin products, and the W-cycle visits level `l` up to `2^l` times. Both the products of the set-up and the cycles then cost far more than their unknowns suggest.

The record gets one more field, `nonzeros`, the stored entries of each level's operator (`Amg::level_operator`, public; rcfd-linalg is not changed). A new ignored test takes the two steps once, locally, with 2 threads. The cycle work of a record is the sum of `2^l` times the entries over its levels.

| Id | Check | Holds when |
| --- | --- | --- |
| H4 | the last re-linearisation of step 2 that built a hierarchy: the largest filling (entries over unknowns squared) of a level with more than 150 unknowns | at least 0.5; at step 1 the same record stays under 0.1 |
| H5 | cycle work per CG iteration, step 2 over step 1, against the ratio of the measured iteration time per CG iteration, each over all records of the step | the two ratios agree within a factor of 2 |

Recorded, not judged: the re-linearisations of step 2 whose solve took 0 CG iterations, and their time; the settings of the pressure solver.

## Amendment 4 (2026-12-24): the set-up clock moves, and the measured rows run again

Written before any run of the hosted repeat. Nothing above is changed; no limit moves.

My clock lines inside `solve_pressure_inner` split the context of the existing patch `vof_dambreak_amg.mutation.patch`, which no longer applied. That patch may not be edited, so the end of the set-up is now taken in `with_amg`, right after the hierarchy is there, and the lines the patch needs are as in the base. The same moment is measured, but the measured code is not the code of the hosted run. So the hosted run is repeated once on the final code, with the same workflow. **Both runs are recorded, and V1, S1, T1 and B2 must be met in both.** R1, D1, N1, K1 and the mutations are run again on the final code. MA now takes the ready time before the hierarchy is fetched, the same fault as registered.

## Addendum 1 (2026-12-24): results

The measured code is the commit of amendment 4. Hosted runs on GitHub Actions, `windows-latest`, 4 logical processors, 4 threads: run A 51539586546 (before amendment 4), run B 51547483064 (final code), 4 jobs each.

| Row | Limit | Measured | Met |
| --- | --- | --- | --- |
| N1 | equal | 48 records and 48 re-linearisations, 308 and 308 iterations, first level 6900 | yes |
| S1 | 0.95 to 1.00 | step 1 0.992 to 0.999, step 2 0.9999 to 1.0000 | yes |
| K1 | true, false; `<= 0.5`; equal bits | true, false; 0.04 (5.1 ms, then 0.2 ms); equal | yes |
| D1 | 0 bits, no record | digests and diagnostics equal, 0 records without the opt-in | yes |
| B2 | equal | after step 1 `98affcedc07096ec`, after step 2 `4cc59218330af15e`: base and tip in all 48 hosted runs, base 9d6fb50ff and the branch locally | yes |
| V1 | both `>= 0.5`, the same part | **the iterations** in all 8 jobs: share of step 2 0.532 to 0.557 (A), 0.506 to 0.541 (B); share of the growth 0.535 to 0.560 (A), 0.508 to 0.544 (B) | yes |
| T1 | `<= 1.10` | A 0.9995 (0.985 to 1.016), B 0.992 (0.981 to 1.017) | yes |
| R1 | 0 failed | rcfd-fv `--lib` 119, the six named files 13, `baseline_hashes` 3 passed; 0 failed | yes |
| Q | clean | rustfmt, clippy with `-D warnings`, `docs_site` clean; all 598 mutation patches apply; `process_report.py --check` names only generated pages | yes |

**V1's margin is thin, and the name of the winning part says less than the table.** The set-up is close behind with 0.44 to 0.49. Both are the same thing, the AMG hierarchy, once built and once used.

### Where step 2 goes

| Seconds, over the step | Step 1 (run A, job 1) | Step 2 (run A, job 1) | Step 2, all 8 jobs |
| --- | --- | --- | --- |
| number of re-linearisations | 48 | 180 | 180 |
| assembly | 0.029 | 0.083 | 0.05 to 0.09 |
| set-up | 0.241 | 65.8 | 37.6 to 66.8 |
| iterations (308 and 614 CG) | 0.149 | 75.2 | 43.3 to 80.0 |
| source | 0.038 | 0.125 | 0.08 to 0.13 |
| mean per re-linearisation | 0.0096 | 0.784 | 0.450 to 0.817 |

Assembly and source together are under 0.2 %. ADR 1193's 310 s and 1.7 s each came from a shared machine and older code; how the difference divides between the two was not measured.

### The cause

| Id | Measured | Holds |
| --- | --- | --- |
| H1 | the coarsest level has at most 131 unknowns; records above 150 carry 0 of step 2 | **no** |
| H2 | the dense factorisation is 0.06 to 0.18 % of the set-up | **no** |
| H3 | cells with a dominant slope: 2.0 at step 1, 811.6 at step 2; half the median coarsest size is 64 | yes, as registered |
| H4 | largest filling 1.00 at step 2, 0.065 at step 1 | yes |
| H5 | cycle work per CG iteration 476 times that of step 1, time 336 times (first local run), 278 times (final code) | yes |

**The registered hypothesis was wrong**: the cost is not a large dense factorisation. The levels of the last hierarchy of step 2:

| Level | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 |
| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Unknowns | 6900 | 2111 | 1164 | 821 | 573 | 445 | 336 | 233 | 128 |
| Entries | 33770 | 34591 | 147380 | 478437 | 325215 | 198025 | 112896 | 54289 | 16384 |
| Filling | 0.001 | 0.008 | 0.109 | 0.710 | 0.991 | 1 | 1 | 1 | 1 |

Step 1 has 6900, 1179, 156 and 20 unknowns. At step 2 the levels shrink slowly and turn dense from the fourth on. The set-up multiplies these dense matrices, and the W-cycle visits level `l` up to `2^l` times. That the dominant cells cause the slow coarsening is a reading: their number (about 812 to 835) and the sizes fit it, and it follows from the strength test, but no run with those cells taken out was made.

**That the hierarchy is the cost is shown by a run without it.** With `amg_pressure = false`, an existing setting, step 2 takes 0.76 to 1.22 s with the same 180 re-linearisations and 8035 CG iterations in place of 614. The pressure differs by at most 7.5e-4 Pa, 4.8e-11 of its largest value.

ADR 1196's `per_component_rau` changes nothing here: 122 to 150 s for step 2 (run A), with the same split.

**The number of re-linearisations.** All three correctors of step 2 stop at the cap of 60. The difference between the linearised and the exact source stays at 2.56e-7 against a tolerance of 1e-9. In 93 of the 180 the CG took no iteration, so the pressure no longer moved; these cost only 1.8 to 2.7 s. The cap therefore adds little to the time, but step 2 ends without having met the coupling's tolerance. Why the difference stays is not known.

### Mutations

MA K1, MB D1, MC N1: each caught on the final code. In their first run MA was not caught (amendment 2). MA is committed beside the test.

### Deviations and what was not run

Amendments 1 to 4: the hosted base commit, the stronger K1, the rows H4 and H5, the repeat after the clock moved. The first start of run B (51545324905) broke off in all 4 jobs before any measurement, because the checkout was too shallow for the base commit; it was started again once. The two hosted runs used 4d2d2e795, not 9d6fb50ff, as amendment 1 says. Only 2 steps at one `sigma` were run.

Size (agent), actual: done; 0; 4 (two steps each, 2 min); 2; 187000

**Decision by the rule: done.** Every row of the first table is met in its registered runs, and MA to MC are caught.

## Open questions for the maintainer

1. Should venturi runs with cavitation use `amg_pressure = false` until the hierarchy is repaired? (a) Yes, set it in those runs: step 2 is about 100 times faster and the pressure is the same to 5e-11. (b) Wait for the repair. **Recommendation: (a)**, as a setting of the runs; no default changes. It was measured on this mesh and these 2 steps only.
2. Is the repair of the hierarchy a new item? (a) Yes, after F-1185, which works on the same file: rows whose diagonal outweighs their connections are left out of the coarsening. (b) No repair, with 1(a) as the lasting answer. **Recommendation: (a)**, as the follow-up below.

## For the lead: roadmap entries

Status proposed: done.

> Note: "ADR 1482, 2026-12-24, done: an opt-in (VofSettings::cavitation_cost) prints where the time of each pressure re-linearisation of the cavitation coupling goes; the defaults keep their bits and their time. On the wedge venturi step 2 now takes 81 to 147 s on hosted runners (ADR 1193: 310 s on a busy machine). 99.8 percent of it is the AMG hierarchy: its cycles in the iterations 51 to 56 percent, its set-up 44 to 49; assembly and source together 0.2 percent. About 810 cells whose source slope outweighs their other coefficients slow the coarsening from four levels to nine, and the middle levels fill up to dense matrices, so one CG iteration costs about 300 times that of step 1. The registered guess, a large dense coarsest level, was wrong. With amg_pressure = false step 2 takes 0.8 to 1.2 s and the pressure agrees to 5e-11. All three correctors of step 2 stop at the cap of 60 with the source difference stuck at 2.6e-7 against a tolerance of 1e-9; why is not known."

> Follow-up: "The pressure hierarchy leaves out cells whose diagonal outweighs their connections", deps F-1227, F-1185. Acceptance: "On ADR 1482's wedge venturi with amg_pressure = true, step 2 takes at most twice the time of the same step with amg_pressure = false, both on the same hosted runner, and the stored entries of all levels together are at most 3 times those of the first level; the pressure agrees with the run without AMG to a relative 1e-8; it is an opt-in, or every default result keeps its bits (baseline_hashes unedited); every limit not stated here is registered in the ADR before the run."

> Follow-up: "Why the cavitation coupling stops at its cap on the wedge venturi", deps F-1227. Acceptance: "On ADR 1482's wedge venturi, step 2, the cells that hold the difference between the linearised and the exact source at 2.6e-7 are named with their pressure, source and bounds, and the cause is shown by a run in which each corrector ends below the tolerance of 1e-9 in fewer than 60 re-linearisations, or by a proof that the present linearisation cannot; the defaults keep their bits; every limit not stated here is registered in the ADR before the run."

## Amendment 5 (2026-12-24): K1 also asks that the set-up holds the time the second solve saves

Written before the assertion and before any run of it. Nothing above is changed; no limit moves; the present assertions of K1 stay.

In run 51606583816 (pull request 60, shard 5, windows-latest) mutation MA was **not caught**: K1 passed with it. MA stops the set-up clock before
the hierarchy is fetched, so both set-up times leave out the build. K1 asks only that the second is above 0 and at most half of the
first; two times that both lack the build can meet that by chance. The passing run printed no times, so this is a reading.

Both solves start from the same field and give the same bits, so the second saves only the build of the hierarchy, and a right clock books
that in `setup`. With `saved = (setup1 + iterate1) - (setup2 + iterate2)`:

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- |
| K1b | `setup1 - setup2` against `saved` in K1 | at least 0.5 of it | halfway between the right clock (1) and MA (0) | 1 | 2 | code verification |
| K1c | one job on windows-latest, K1 run 10 times without MA and 10 times with it, all 20 counted | without MA: K1 passes 10 of 10; with MA: K1b's condition is missed 10 of 10 | this amendment | 10 and 10 | exact | solution verification |

K1 prints both set-up times, both iteration times and the share, before any assertion. K1b stands before the older ratio, so that
a failure names it. If K1c is missed, 0.5 is not moved: K1b is replaced by a check that measures no time, by a further amendment.

## Addendum 2 (2026-12-24): K1b and K1c

Hosted run 51634468067, one job on windows-latest, once.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| K1b | at least 0.5 | without MA 0.964 to 1.051 in 10 runs | yes |
| K1c | 10 of 10 pass; 10 of 10 miss K1b | without MA 10 of 10 pass; with MA 10 of 10 fail at K1b, share 0.097 to 0.130 | yes |

With MA the set-up took 0.85 to 1.08 ms, then 0.19 to 0.28 ms: a ratio of 0.20 to 0.32. The older assertion, at most 0.5, holds in all ten, so on
these runners K1 without K1b misses MA every time and not by chance, as amendment 5 supposed. A right clock gave 6.4 to 6.8 ms, then 0.16 to 0.29 ms. The
share under MA is not 0, because the first conversion of the matrix is slower than the second.

The mutation table of addendum 1 stands as measured on the machine it names. The decision, done, does not change.
