# ADR 1129: F-1185 registration: level-scheduled Ic0 and Ilu0 set-up and sweeps, bit-preserving

Status: **REGISTERED 2026-12-16, written before any code of F-1185 and before any run of its checks.** Before this text
nothing of this part was written in the repository, compiled or run, except: a scratch program in the scratch folder
(`levels/`, no library code) that counted the levels of L1 to L3 and timed the unchanged `Ic0` and an empty rayon
fork-join (the brief: "Measure the levels of L1 to L3 first"); the download of the base run's artifacts; and a release
build of the two bench examples at the base from a `git archive` copy, for R0 below. No check was run. Results go in
addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1185-parallel-precond-sweeps.md` ([the brief](briefs/f1185-parallel-precond-sweeps.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1185-parallel-precond-sweeps`
at 770763878 (`perf-scaling-base`, the base of this work), worktree
`E:/projects/cfd/rcfd/.claude/worktrees/f1185-parallel-precond-sweeps`, scratch folder
`E:/projects/cfd/w49i-work/f1185-parallel-precond-sweeps-scratch`, target directories in that folder.

Size (agent): partial; 0; 4; 1; 110000

(Expected partial: the bit-identity rows are expected to hold, but the item's ratio K1 is estimated at 0.75 to 1.0 with
this part alone, and this part's kernel ratio K2 at 0.57, both against 0.5. No further registration of this part. Heavy
runs: the digest passes R0 and R1 (base and head, 1, 4 and 16 threads), `baseline_hashes` at three thread counts, the
gate run. One question for the maintainer (the thin levels of the 2D cases). About 110 000 bytes read.)

## The item and this part

F-1185, "Parallel scaling of the default pressure and momentum kernels on the large-mesh set", acceptance read from
`docs/roadmap.json` with a script: "Every limit not stated here is registered in the ADR before the run. L1 to L3 of ADR
1096 at 16 threads with a median run time at most 0.5 of the same commit's 1-thread median, digests unchanged or the
change an opt-in; further limits handed to its registration." L1 to L3 are the cases of
[ADR 1096](1096-f1129-registration-large-mesh-benchmark-set.md) (its table "The set"). The lead's decision in the brief
splits the item into five parts; this part is the incomplete factorisations `Ic0` (DIC on LDU, the CG pressure solve of
L1 and L3) and `Ilu0` (ILU(0) on CSR, the BiCGStab momentum solves of `FvMatrix::solve`) of
`crates/rcfd-linalg/src/precond.rs`: their set-up and their triangular sweeps. The rule of every part: the digests of L1
to L3 and of C1 to C11 and `baseline_hashes` are the same at 1, 4 and 16 threads and the same as at the base.

## What was read

AGENTS.md, the rules (version 6) and the brief, each in full. The F-1185 entry of `docs/roadmap.json` (by a script). ADR
1096: its table of the set, its digests (L1 `55395195cb5a7303`, L2 `007cc333ed9869d3`, L3 `7d5336325385940c`) and its
commands (lines 1 to 280 searched, the parts named read). The head of ADR 1099 (style). `docs/process/tolerances.md`
rows "Bit-identity of default output" and "Run time or memory, as a budget". Code: `precond.rs` in full;
`crates/rcfd-fv/src/fvmatrix.rs` lines 1 to 80 (`solve`: CG with `Ic0`, BiCGStab with `Ilu0` on `to_csr`);
`crates/rcfd-fv/src/geometry.rs` lines 95 to 125 (the addressing: `lower` the owner, `upper` the neighbour, internal
faces in mesh order); `LduMatrix::to_csr` in `matrix.rs` (rows sorted by column, one diagonal per row);
`crates/rcfd-api/examples/large_mesh_bench.rs` in full; `scripts/speed_bench.py` (its interface); the use of rayon
(`git grep -n -i rayon`: the global pool, sized by `RAYON_NUM_THREADS`, which the CLI's `--threads` and
`speed_bench.py --threads` set; tests build `rayon::ThreadPoolBuilder` pools and `install` into them);
`.github/workflows/gate.yml` (inputs, steps); `scripts/gate_test.py` (release profile).

**The published source, read here.** R. Li, "On parallel solution of sparse triangular linear systems in CUDA",
arXiv:1710.04985v1 (2017), fetched and read as text: section 4.1 "Level-scheduling algorithms", pages 4 to 6. The DAG of a
triangular matrix has an edge from `j` to `i` where `L_ij` is non-zero; "the first level consists of the nodes in the graph
with zero in-degree and nodes in any level should only depend on those in the lower levels. Therefore, the system can be
solved level by level and the unknowns within the same level can be computed simultaneously" (p. 4); the levels by rows,
`lev(i) = 1 + max lev(j)` over the non-zeros `L_ij`, and by columns, `lev(i) = max(lev(j) + 1, lev(i))` (pp. 4 to 5);
Algorithm 1, LEVR, the row-wise forward substitution over the level lists `jlev` and pointers `ilev`, the inner loop "in
parallel" (p. 5); "the degree of parallelism is n/nlev on average", and for a 5-point operator on an `nx x ny` grid
`nlev = nx + ny - 1`, for a 7-point operator on `nx x ny x nz` `nlev = nx + ny + nz - 2` (pp. 5 to 6); section 4.2:
the drawback of level scheduling is "a global synchronization point between two levels" (p. 6). Li credits the method
to Anderson and Saad (his reference [25]) and Saad's book (his [43]); those two were not read here (the book's host
refused the connection), and nothing is taken from them.

## Arithmetic beforehand (the levels of L1 to L3)

The scratch program built each case with `Simulation::new`, took the solver's `geom.addressing`, and computed the levels
by Li's column formula over the faces. Measured (not checks):

| Case | rows | faces | faces owner-sorted, the face-order conditions (D1) | levels | rows per level: median, mean, max | rows in levels of at least 2048 rows |
|------|------|-------|------|------|------|------|
| L1 | 160 000 | 319 200 | yes, both hold | 799 | 200, 200, 400 | 0 |
| L2 | 196 608 | 392 704 | yes, both hold | 895 | 224, 220, 384 | 0 |
| L3 | 1 000 000 | 2 970 000 | yes, both hold | 298 | 2850, 3356, 7500 | 0.913 |

L1's 799 is Li's `nx + ny - 1` for 400 x 400, L3's 298 his `nx + ny + nz - 2` for 100^3. On the same run (the machine
shared): one serial `Ic0::apply` took 1.06 ms on L1 and 10.92 ms on L3 (5.5 ns per row and sweep on L3); an empty rayon
`par_iter` over 16 items, once per level and sweep, cost 6.3 to 8.6 microseconds each in the 16-thread pool, so 13.8 ms
per application on L1 for the synchronisation alone, 13 times the whole serial sweep. **Level scheduling cannot pay on
L1 or L2**: their levels are too many and too thin. That is this part's result for the 2D cases; they keep the serial
code (D3), and the options are the open question below.

## Design

**D1, the condition under which the face loops of `Ic0` are row sweeps.** `Ic0`'s forward sweep is the face loop
`z[u] -= fwd[f] z[l]` in face order, the backward sweep `z[l] -= bwd[f] z[u]` in reverse face order, and its set-up
`r_d[u] -= a_f a_f / r_d[l]` in face order. Written per row, the forward sweep of row `u` is `s = r_d[u] r[u]`, then
`s -= fwd[f] z[l]` for the faces with `upper[f] = u` in ascending `f`: the same operations in the same order, provided
`z[l]` is final when face `f` is reached, that is, every face `g` with `upper[g] = lower[f]` has `g < f`. Likewise the
backward sweep of row `l` subtracts over the faces with `lower[f] = l` in descending `f`, provided every face `g` with
`lower[g] = upper[f]` has `g > f`. Both conditions and `lower[f] < upper[f]` are checked when the preconditioner is built;
if one fails, the serial face loops of the base are used, unchanged. (They hold on every mesh whose faces are sorted by
owner then neighbour, as the doc comment of `Ic0` requires; the table above shows them on L1 to L3.)

**D2, one level schedule for both sweeps.** The graph has an edge `min(i, j) -> max(i, j)` for every face (for `Ic0`)
or every off-diagonal entry `(i, j)` (for `Ilu0`, both triangles, so a CSR pattern that is not symmetric is covered);
`lev(i) = 1 + max lev(j)` over its edges from below, by rows in ascending order (Li, p. 4). Rows of one level have no
edge between them. The forward sweep goes through the levels in ascending order (each row reads only rows of lower
levels, Li's Algorithm 1). The backward sweep goes through the same levels in descending order: a row `i` reads rows
`j > i` it has an edge with, and such a `j` has `lev(j) > lev(i)`. The rows are stored in level order (Li's `jlev`,
`ilev`); a work vector `y` holds the iterate in that order, so a level is one contiguous slice: `split_at_mut` gives the
slice of the level (written, in parallel by rayon) and the slices of the other levels (read only). No unsafe code. At
the end `z[i] = y[pos[i]]`. Each row does exactly the arithmetic of the serial code in the same order, so **the bits are
those of the serial code at every thread count**; nothing is reordered or coloured.

**D2b, the set-ups.** `Ic0::new`: `r_d` by rows over the same levels (D1's row form, `r_d[u] -= a_f a_f / r_d[l]`
ascending over the faces into `u`), then the elementwise inverse and the factors `fwd`, `bwd` by `par_iter` (each element
alone, same bits). `Ilu0::new`: row `i` of the factor reads the finished rows `k < i` of its lower part, which are in
lower levels; the factor is computed in level-ordered storage, one level in parallel, each row by the operations of the
serial loop in the same order, with the column lookup of row `i` done by a merge of the two sorted rows in place of the
scratch array `pos` (the same entries are found, in the same order; the parallel path is taken only when every row's
columns are strictly increasing, so the two lookups agree), and is then copied back to the CSR order.

**D3, when the schedule is used (fixed here from the numbers above).** A level pays when its serial work exceeds the
synchronisation it costs: `L c_row (1 - 1/s) > c_sync`, so `L > c_sync / (c_row (1 - 1/s))`. With `c_sync` = 8.6
microseconds (the largest measured), `c_row` = 5.5 ns (L3) and an assumed effective speed-up `s` = 8 within a level (half
of the 16 logical processors, the sweeps being bound by memory; an assumption, stated as such), `L > 1787`, rounded up to
**2048 rows**: a level of fewer rows is swept on the calling thread, in level order, with the same bits. The schedule is
used at all only when the pool has more than one thread when the preconditioner is built and at least **half** of the
rows are in levels of at least 2048 rows: with a fraction `phi` of the work parallel, the ratio is at least `1 - phi`
(Amdahl), so `phi >= 0.5` is the least that can reach the acceptance's 0.5. Otherwise the serial code of the base runs.
On L1 and L2 that is always the case (fraction 0); on L3 the schedule is used (0.913). `apply` also falls back to the
serial code in a one-thread pool. A public method `levels(&self) -> Option<usize>` on `Ic0` and `Ilu0` reports the number
of levels when the schedule is in use (additive; no signature changes).

**D4, a kernel bench.** A new example `crates/rcfd-linalg/examples/precond_sweep_bench.rs` with the interface of
`large_mesh_bench` (`list` prints `k1 k3`; `<id> [out_dir]` prints one JSON line with `id`, `options`, `steps`, `digest`,
`setup_s`, `run_s`), so that `scripts/speed_bench.py` runs it unchanged. `k1` is L1's shape (a 5-point operator on 400 x
400, natural order, faces by owner then neighbour), `k3` L3's (7-point, 100^3); coefficients by a fixed formula
(symmetric for `Ic0`, not symmetric for `Ilu0`, diagonally dominant). Set-up: the matrices and the CSR copy. Run:
`Ic0::new` and 50 applications, `Ilu0::new` and 50 applications. Digest: FNV-1a 64 over the bits of the last results.

## Checks

**R0 (before any code of this part is run; untimed):** the base executables (770763878, built in the scratch folder):
`python scripts/speed_bench.py --exe $S/tbase/release/examples/large_mesh_bench.exe --threads t --repeat 1 --out
$S/r0/l_t<t>.json` and the same with `speed_bench.exe` (C1 to C11), for `t` = 1, 4 and 16.
**R1 (the head, untimed):** the same with the head's executables (`$S/thead`).
**R-tests:** `cargo test -p rcfd-linalg --release --test precond_levels_adr1129`; `cargo test -p rcfd-linalg --release
--lib`; `cargo test -p rcfd-api --release --test baseline_hashes` with `RAYON_NUM_THREADS` = 1, 4 and 16.
**R-gate, the registered run:** one full gate on GitHub on the final head, as the brief says (push to
`gate/f1185-parallel-precond-sweeps`, `gh workflow run gate.yml --ref gate/f1185-parallel-precond-sweeps -f
os=windows-latest -f shards=4`). Rule: met when every test this work added is in its test log as `ok` and its set of
failed tests holds no test that is not failed in the base run 49646095945 at c7260ba40 (whose failed tests, read from its
`gate-*` artifacts, are `b_m_the_record_of_main`, `view::pictures::tests::u2_f1006_a_mesh_picture_is_drawn` and
`z3c_solid_files_accepted_and_no_violation`); a failed test outside the base's is this work's miss until shown otherwise.
**R-time, after the lead's word (READY FOR TIMING), made once:** build the head's `large_mesh_bench` (`cargo build -p
rcfd-api --release --example large_mesh_bench`) and `precond_sweep_bench` (`cargo build -p rcfd-linalg --release
--example precond_sweep_bench`); then for `t` = 1 and 16: `python scripts/speed_bench.py --exe
$S/thead/release/examples/large_mesh_bench.exe --threads t --repeat 5 --out $S/rt/l_t<t>.json` and `python
scripts/speed_bench.py --exe $S/thead/release/examples/precond_sweep_bench.exe --threads t --repeat 5 --out
$S/rt/k_t<t>.json`. Statistic: the median of five `run_s` per case and thread count. About 15 minutes.

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|----|-------|-------|---------------------|----------|--------|------|
| K1 | Acceptance of F-1185, with this part alone (R-time): per case L1, L2, L3 the 16-thread median `run_s` at the head over the 1-thread median at the head | each at most 0.5 | the acceptance of F-1185; tolerance table, "Run time or memory, as a budget" (`<= 0.5` where a speed-up is the claim) | L1 0.95, L2 0.95, L3 0.75 | 0.53 (L1, L2) | unchanged default output |
| K2 | This part's kernel (R-time): `precond_sweep_bench` `k3`, 16-thread median `run_s` over 1-thread median | at most 0.5 | the brief (a kernel-level limit of this part); tolerance table, "Run time or memory, as a budget" | 0.57 | 0.88 | unchanged default output |
| K3 | The thin case keeps its time (R-time): `k1`, 16-thread median over 1-thread median (the schedule is not used, D3) | at most 1.10 | tolerance table, "Run time or memory, as a budget" (a stated budget with the estimate beside it) | 1.0 | 1.1 | unchanged default output |
| K4 | Digests of L1 to L3 (R0, R1): at the head at 1, 4 and 16 threads equal to the base's at the same count, and the base's equal across the counts | 0 differing of 9 | rule 3; tolerance table, "Bit-identity of default output"; the brief (the rule of every part) | 0 | 1 | unchanged default output |
| K5 | Digests of C1 to C11 (R0, R1): as K4 | 0 differing of 33 | as K4 | 0 | 1 | unchanged default output |
| K6 | `baseline_hashes` at `RAYON_NUM_THREADS` 1, 4 and 16 at the head (R-tests), and in R-gate | pass, 4 of 4 | rule 3 (a shared solver file touched); the brief | pass | 1 | unchanged default output |
| K7 | The new test file `crates/rcfd-linalg/tests/precond_levels_adr1129.rs` (R-tests and R-gate): T1 `ic0_level_schedule_keeps_bits` (`Ic0::new` and `apply` in pools of 1, 4 and 16 threads against the code of `Ic0` at 770763878 written out in the test, every bit, on M1 to M4 below); T2 `ilu0_level_schedule_keeps_bits` (the same for `Ilu0` on M1, M2, M5); T3 `schedule_is_used_where_levels_are_wide` (`levels()` is `Some` for M1 at 16 threads, `None` at 1 thread, `None` for M2 (L1's shape) at 16 threads, `None` for M4); N1 `bit_comparison_sees_one_ulp` | all pass, 0 differing bits | tolerance table, "Bit-identity of default output"; D1 to D3 | pass | 1 | code verification |
| K8 | R-gate by its rule above | met | the brief | met | 1 | unchanged default output |

Test matrices: M1, a random graph of 60 000 rows, each row `i > 0` joined to up to three rows drawn from `[0, i)` by a
fixed linear congruential generator, faces sorted by owner then neighbour without repeats (few, wide levels: the schedule
is used); M2, the 5-point operator on 400 x 400 (L1's shape); M3, the 7-point operator on 40 x 40 x 40; M4, M3 with its
face list reversed (D1's conditions fail: the serial loops); M5, M1's CSR with every third entry of the upper triangle
dropped (a pattern that is not symmetric). Coefficients by a fixed formula, diagonally dominant.

**Negative control.** N1: the test's comparison of two results differs when one entry of the right-hand side moves by one
unit in the last place (a bit comparison that cannot see one bit is not a check).

**Mutations** (on a scratch copy; each run against the one test that should catch it):

| Id | Mutation | Expected to be caught by |
|----|----------|--------------------------|
| MU1 (committed, rule 16) | the forward row sweep of the scheduled `Ic0` takes its faces in descending order | T1 |
| MU2 | the backward sweep of the scheduled `Ic0` goes through the levels in ascending order | T1 |
| MU3 | D1's face-order check is skipped (the schedule built for any face order) | T1 (M4 at 16 threads) |
| MU4 | the fraction of D3 is 0 in place of 0.5 | T3 (M2) |
| MU5 | the merge lookup of the scheduled `Ilu0::new` skips the first entry of row `k`'s upper part | T2 |

MU1 is committed as `crates/rcfd-linalg/tests/precond_levels_adr1129.mutation.patch` (made with `git diff`), first line
`# expect-fail: cargo test --release -p rcfd-linalg --target-dir target/mutation --test precond_levels_adr1129`.

## Decision rule

- **done (this part)**: K1 to K8 met in the registered runs with no amendment, the defaults bit-identical (K4 to K6) and
  every mutation caught.
- **partial**: otherwise, the defaults bit-identical. F-1185 itself is done only when its whole acceptance (K1, with all
  parts) is met; the proposal file says what it lacks after this part.
- **todo**: a default digest or `baseline_hashes` changed and not corrected by an amendment before the run.

## Not covered

The other four parts' files (`matrix.rs`, `solvers.rs`, `amg.rs`, rcfd-fv). The other users of `Ilu0` and `Ic0`
(rcfd-dist, the coupled solver, overset, PIMPLE's momentum) get the same code and the same bits; they are not timed. No
reordering or colouring (they change the preconditioner and the bits). No self-scheduling with point-to-point waits
(Li section 4.2): it needs atomics and spin waits on a shared machine and is an option below. The schedule is rebuilt by
every `Ic0::new` and `Ilu0::new` (serial, linear in the faces); caching it per addressing is not done.

## Open questions for the maintainer

1. **The 2D cases (L1, L2) cannot gain from this part.** Their 799 and 895 levels of about 200 rows each cost more in
   synchronisation than the whole serial sweep. Options: (a) leave `Ic0` and `Ilu0` serial on such meshes (this
   registration's default); (b) an opt-in multicolour or red-black ordering of the incomplete factorisation, which has
   few levels but changes the preconditioner, the iteration counts and the bits; (c) self-scheduling with point-to-point
   waits (Li section 4.2), which keeps the bits but waits on single rows across threads, at a cost not measured here.
   Recommendation: (a) now, and (b) as an opt-in follow-up only if the profile of f1185-scaling-profile shows the
   preconditioner as the largest serial share of L1 and L2 after the other parts.

## Addendum 1: results (2026-12-16)

Commits after the registration (a1740669c): 44f2ab36b (the code of `precond.rs`, the test file, the kernel bench),
d598501ad (the committed mutation MU1), and this addendum with the proposal file. The code was compiled and checked
before its first test run; the registered tests were run once.

### Measured

| Id | Measured | Limit | Met |
|----|----------|-------|-----|
| K1 | not run: R-time waits for the lead's word (READY FOR TIMING) | each at most 0.5 | not run |
| K2 | not run: as K1 | at most 0.5 | not run |
| K3 | not run: as K1 | at most 1.10 | not run |
| K4 | R0 (base, 770763878) and R1 (head, 44f2ab36b code): L1 `55395195cb5a7303`, L2 `007cc333ed9869d3`, L3 `7d5336325385940c` at 1, 4 and 16 threads in both, equal to ADR 1096's; 0 of 9 differ | 0 differing of 9 | yes |
| K5 | R0 and R1: C1 to C11 at 1, 4 and 16 threads, 0 of 33 differ (C2 `4b2a0072b51edd75`, as ADR 1099 records) | 0 differing of 33 | yes |
| K6 | `baseline_hashes` at `RAYON_NUM_THREADS` 1, 4 and 16: `ok. 3 passed; 0 failed; 1 ignored` each; the gate's run: see the next addendum | pass, 4 of 4 | 3 of 4 so far, the fourth in R-gate |
| K7 | `precond_levels_adr1129`: 4 passed. T1: 0 differing entries on M1 to M4 at 1, 4 and 16 threads (two applications each); T2: 0 on M1, M2, M5; T3: at 16 threads `[Some(15), Some(15), Some(15), None, None, None]`, at 1 thread `[None, None]`; N1: 7 entries differ | all pass, 0 differing bits | yes |
| K8 | see the next addendum | met | pending |

Also run (rule 7): `cargo test -p rcfd-linalg --release --lib`: 23 passed, 1 ignored (as at the base).
`cargo fmt -p rcfd-linalg --check` and `cargo clippy -p rcfd-linalg --all-targets -- -D warnings`: clean.

Not checks, recorded: the solid cases S1 to S5 of the same `speed_bench` runs give other digests at the head than at the
base, at every thread count, and S6 the same. Cause, shown on S1: the report file the case writes holds the absolute
output folder (`.../s1b/s1/...` against `.../s1h/s1/...`), which differed between the two runs; its `.vtu` result is equal
byte for byte. The solid path uses `IncompleteCholesky` and `BlockJacobi`, which this work does not change. The kernel
bench's digests (untimed): `k1` `5762a172646a902f`, `k3` `83b99e91b57a6cd1`, equal at 1 and 16 threads.

### Mutations

| Id | Caught by | Result |
|----|-----------|--------|
| MU1 (committed) | T1 | caught: 0 passed, 1 failed (bits differ) |
| MU2 | T1 | caught: the test panics (an index out of range in the backward sweep) |
| MU3 | T1 | **not caught**: 1 passed. Diagnosis: M4 (40^3) has no level of 2048 rows, so D3 refuses the schedule before D1's check matters; no matrix of the test has wide levels and a face order that breaks D1. |
| MU4 | T3 | caught |
| MU5 | T2 | caught |

### Decision so far

The defaults are bit-identical (K4 to K6 met so far). MU3 was not caught, so by the registered rule this part is
**partial** whatever R-gate and R-time give; a test that would catch MU3 (wide levels with a broken face order) needs an
amendment registered before it is run.

### Size (actual, so far)

Size (agent, actual): partial; 0; 4; 1; 120000 (heavy runs: R0, R1, `baseline_hashes` at three counts, and R-gate to
come; R-time is the lead's).

### Deviations

None from the registered commands. The bench examples of the head were built from the code commit 44f2ab36b; the later
commits change no code.

### For the lead: roadmap entries

> Status of F-1185: partial (this part of five; the item's ratio waits for the timing and the other parts).

> ADR 1129, 2026-12-16, partial: Ic0 and Ilu0 set-up and sweeps level-scheduled where at least half the rows lie in levels of 2048 rows or more (L3: 298 levels, 91 %), bit-identical at 1, 4 and 16 threads; L1 and L2 (799 and 895 levels of about 200 rows) keep the serial code, and one of five mutations was not caught.

> Gap of F-1185: The item's ratio (L1 to L3 at 16 threads at most 0.5 of 1 thread) is not shown: the timing of ADR 1129 waits for the lead, and the other four parts are separate. The 2D cases L1 and L2 get nothing from the preconditioner part: their levels are too thin to pay, so an opt-in reordering or self-scheduled sweep would be needed (ADR 1129 question 1).

The same entries are in `docs/roadmap/proposals/1129-F-1185.json`; `python scripts/roadmap_proposals.py check
docs/roadmap/proposals/1129-F-1185.json --start 1186` gave "F-1185: todo -> partial; gap set; note + 317 characters".
No follow-up item is proposed; question 1 of the registration stays open for the maintainer.
