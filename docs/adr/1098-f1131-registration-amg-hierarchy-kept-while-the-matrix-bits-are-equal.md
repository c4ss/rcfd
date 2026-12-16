# ADR 1098: F-1131 registration: the AMG hierarchy kept while the matrix and the settings are equal bit for bit

Status: **REGISTERED 2026-12-16, written before any code of F-1131 and before any run of its checks.** Results go in
addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1131-amg-hierarchy-reuse.md` ([the brief](briefs/f1131-amg-hierarchy-reuse.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1131-amg-hierarchy-reuse`,
at 2b3dff120 (`2b3dff120f7bd3f5b51092c941a99e1c56836205`, the brief's commit; called `<B>` below). Worktree
`E:/projects/cfd/rcfd/.claude/worktrees/f1131-amg-hierarchy-reuse`, scratch folder
`E:/projects/cfd/w49i-work/f1131-amg-hierarchy-reuse-scratch`, every `CARGO_TARGET_DIR` in that folder,
`CARGO_BUILD_JOBS=3`.

Size (agent): partial; 0; 3; 1; 180000

(Expected partial: the estimate of T1 below, 0.976, is above its limit 0.97. No further registration expected. Heavy
runs: the digest set B2 at `<B>` and at the head, the timing runs T1 and T2, and the check run R. One question for the
maintainer, of scope. Bytes read: about 180000.)

## What was read

AGENTS.md, the rules (version 6) and the brief, in full, in this conversation; ADR 0943
([ADR 0943](0943-speedup-registration-benchmark-set-bit-identity-checks-and-opt-in-limits.md)) in full; the entries
F-1128 and F-1131 of `docs/roadmap.json` (read with a script). Code: `crates/rcfd-linalg/src/amg.rs` lines 1 to 650
(the whole of `Amg`: `build_level`, `Amg::new`, the cycle, the diagnostics); `crates/rcfd-linalg/src/matrix.rs` lines 1
to 340 (`LduMatrix::to_csr`, `CsrMatrix`, `transpose`, `matmul`); `crates/rcfd-linalg/src/solvers.rs` line 80 (`cg`);
`crates/rcfd-fv/src/pressure.rs` lines 170 to 660 (`PressureControls`, `solve_pressure` and its variants,
`solve_pressure_inner`, `pressure_system_src`, `solve_pressure_implicit_non_orth`); `crates/rcfd-fv/src/fvmatrix.rs`
lines 55 to 85 (`solve_amg_with`); `crates/rcfd-fv/src/pimple.rs` lines 2460 to 2770 (the corrector loop);
`crates/rcfd-api/src/sim.rs` lines 2180 to 2250 (the transient engine's settings); `crates/rcfd-api/src/schema.rs` (the
defaults `n_correctors = 2`, `non_orthogonal_correctors = 0`, `pressure_lag_check` made only with one corrector);
`example-projects/wind-tunnel/cases/cylinder-re100.toml` (C8); the head of `scripts/speed_bench.py`; the headers of
`crates/rcfd-fv/tests/amg_default_fluid_adr0743.rs`, `warped_kernel_f285_diag.rs` (its pressure set-up),
`cylinder.rs`, `consistent_defaults_f301.rs`, `consistent_periodic_defaults_f367.rs`; the tolerance table rows
"Bit-identity of default output" and "Run time or memory, as a budget"; ADR 1092 (for form).

Facts found by reading, before any code:

- The AMG of the pressure solve is `rcfd_linalg::Amg` in `amg.rs` (smoothed aggregation, Vanek, Mandel and Brezina
  1996, as that file's header records; no new algorithm is used here). It is not in `precond.rs`, which the brief names;
  `precond.rs` is not edited by this work.
- `Amg::new(a, settings)` reads nothing but `a` and `settings`: the strength test, the greedy aggregation, the power
  iteration of `spectral_radius_dinv_a` (a fixed start vector, 15 iterations, `norm2` and `matvec`), the smoothed
  prolongator, `transpose`, `matmul` (each row accumulated in a fixed order, the blocks joined in order, ADR 0943 D2a)
  and the dense LU of the coarsest level. None of these depends on the thread count (ADR 0943 B5 for `norm2` and
  `matvec`; `matmul`'s comment and code for the product). Its first level stores `a.clone()`.
- `solve_pressure_inner` builds a fresh hierarchy at every pressure solve that takes the AMG: `pm.solve_amg_with` (line
  484, through `fvmatrix.rs` line 82: `Amg::new(&self.a.to_csr(), settings)` then `cg(&self.a, ...)`) and, with periodic
  coupling, `Amg::new(&csr, ...)` then `cg(&csr, ...)` (line 500).
- In the PISO corrector loop of `pimple.rs`, `gamma_p` is formed once per outer iteration (line 2503) from `r_au`, and
  each corrector passes `gamma_j`, a clone of `gamma_p` (changed only with a face jump), with the same `pbc` and
  `p_ref`. So the correctors of one outer iteration assemble the same pressure matrix; only the right-hand side differs.
  C8 (cylinder Re 100, PISO, 3072 cells, so `amg_pressure` is on) has 2 correctors, no non-orthogonal corrector and no
  pressure-lag estimate (made only with one corrector). Of its 2 hierarchies per step, 1 is a rebuild of the same
  matrix.

Arithmetic beforehand (an estimate, not a result). ADR 0943's profile of C8 at one thread put `Amg::new` at about 4.8 %
of the samples. Keeping the hierarchy for the second corrector removes about half of that, 2.4 %, less the cost of the
comparison (one pass over `row_ptr`, `col` and `val`, cheaper than the `to_csr` that precedes it). Estimate of the ratio
of the 1-thread CPU time of C8 at the head to that at ADR 0943's head: 0.976. ADR 0943's median there was 0.547 s, and
Windows reports process CPU time in ticks of 15.625 ms, about 2.9 % of it: the check below can be decided by one tick.

## Design

From first principles: a function that reads only its arguments and is evaluated by the same operations gives equal
bits for equal arguments. So a hierarchy built from `(a, settings)` may be used in place of a new build from `(a',
settings')` exactly when `a'` equals `a` and `settings'` equals `settings` bit for bit. That is the only condition under
which this work keeps a hierarchy; any other reuse (a hierarchy of the previous time step, whose matrix differs) changes
the result and is outside F-1131 (question 1).

- **K, `rcfd_linalg::AmgCache`** (new, in `amg.rs`, exported in `lib.rs`): holds at most one `Amg` and the number of
  builds made. `get(&mut self, a, settings) -> &Amg` returns the held hierarchy when its first-level matrix has the same
  `n`, `ncols`, `row_ptr`, `col` and the same `f64::to_bits` of every `val` as `a`, and its settings have the same value
  of every field (`theta` by `to_bits`); otherwise it builds `Amg::new(a, settings)`, holds it and counts the build. The
  comparison is by bits, not by `==`, so `0.0` and `-0.0` are different keys. `builds()` returns the count (diagnostic).
  `Amg::new` and the cycle are not changed.
- **P, the pressure solve** (`pressure.rs`): a per-thread `AmgCache` (`thread_local!` with a `RefCell`). The two AMG
  call sites of `solve_pressure_inner` take their hierarchy from it: line 484 becomes
  `cg(&pm.a, &pm.b, p, amg, &ctl.solver)` with `amg` from the cache for `pm.a.to_csr()` (the operations of
  `solve_amg_with`, which is not changed), and line 500 the same for `csr`. A per-thread cache needs no change of any
  public signature; since its key is the whole matrix, a hierarchy can only be used for the matrix it was built from,
  whichever solver or simulation calls next on that thread. Its limit: the last hierarchy stays in memory on the thread
  until the next AMG pressure solve there or the thread's end (recorded in the code as a shortcut).
- Not changed: `solve_pressure_implicit_non_orth` (line 620), the AMG users of `varden.rs`, `coupled.rs`, `overset.rs`,
  `potential.rs`, `fvmatrix.rs`, and the elastic AMG.

Everything a run computes is the same bits as before: the default path is not opt-in but bit-preserving, by the
argument above, and checked by B1, B2 and A1.

## Checks (rule 14)

`<H>` is the head of this work at the timing runs; `<E>` is 007abb47 (`007abb4717e70214607dc6eff36e96c17e54f460`), the
head of ADR 0943 as its addendum 1 names it. `speed_bench` is the example `crates/rcfd-api/examples/speed_bench.rs` and
its driver `scripts/speed_bench.py` (both the same at `<E>` and `<B>`: `git diff --stat` between them is empty), each
build made from a `git archive` of its commit extracted in the scratch folder (`<E>`, `<B>`) or from the worktree
(`<H>`), with `cargo build -p rcfd-api --release --example speed_bench` and its own target folder in the scratch folder.

| Id | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| T1 | acceptance, second clause: the median of five 1-thread process CPU times of C8 (`python scripts/speed_bench.py --exe <exe> --threads 1 --repeat 5 --out <file> c8`) at `<H>` divided by the same median at `<E>`, both measured in the timing session below | `<= 0.97` | the acceptance of F-1131 | 0.976 | 0.99 | unchanged default output |
| A1 | acceptance, first clause: the digest D of C8 printed by each of the ten runs of T1 | all ten equal | the acceptance of F-1131; tolerance table, "Bit-identity of default output" | equal | 1 | unchanged default output |
| B1 | `cargo test -p rcfd-api --release --test baseline_hashes` passes at `<H>`, and `git diff <B> <H> -- crates/rcfd-api/tests/baseline_hashes.rs` is empty | pass; empty | rule 3; tolerance table, "Bit-identity of default output" | pass | 1 | unchanged default output |
| B2 | the digest D of each flow benchmark C1 to C11 of ADR 0943, one run each at 1 and at 16 threads (`--repeat 1`, `--threads 1` and `--threads default`), at `<H>` against `<B>` | 0 differing of 22 | rule 3; tolerance table, "Bit-identity of default output" | 0 | 1 | unchanged default output |
| B3 | no golden file, hash table or existing file under `crates/*/tests` changed: `git diff --name-only --diff-filter=MDR <B> <H> -- crates/*/tests` and the goldens | empty | rule 3; the brief | empty | 1 | unchanged default output |
| K1 | new test `crates/rcfd-linalg/tests/amg_cache_adr1098.rs`, `k1_kept_equals_rebuilt`: a 2D five-point variable-coefficient matrix of 40 x 40 unknowns (several levels); `get` twice with equal inputs (the second a fresh clone) makes one build; the held hierarchy equals `Amg::new` of the same inputs in every level's operator and prolongator (dimensions, `row_ptr`, `col`, value bits) and in the output bits of `apply` on three vectors | 1 build; 0 differing bits | tolerance table, "Bit-identity of default output" | 0 | 1 | code verification |
| K2 | the same file, `k2_one_ulp_rebuilds`: one off-diagonal value and its transposed twin moved by one unit in the last place; `get` builds again (2 builds) and the held hierarchy equals `Amg::new` of the changed matrix bit for bit, as in K1 | 2 builds; 0 differing bits | as K1 | 0 | 1 | code verification |
| K3 | the same file, `k3_settings_rebuild`: the matrix of K1 with `theta` 0.08 then 0.25; a second build, equal to `Amg::new` with 0.25 bit for bit, as in K1 | 2 builds; 0 differing bits | as K1 | 0 | 1 | code verification |
| K4 | the same file, `k4_signed_zero_rebuilds`: the matrix of K1 with one stored off-diagonal value `0.0`, then `-0.0`; a second build, equal to `Amg::new` of the `-0.0` matrix bit for bit, as in K1 | 2 builds; 0 differing bits | as K1 | 0 | 1 | code verification |
| F1 | new test `crates/rcfd-fv/tests/amg_reuse_pressure_adr1098.rs`, `f1_cached_pressure_solves_equal_fresh_ones`: `solve_pressure` with `amg: true` on an 8 x 8 x 8 box with walls (512 cells), face coefficients `gamma_A = 1` and `gamma_B` varying by face, the same flux and start pressure; the references are each solve made alone in a new thread (an empty cache); on the test's thread the order A, A, B, A; each result's bits and iteration count equal its reference's | 0 differing bits | tolerance table, "Bit-identity of default output" | 0 | 1 | code verification |
| N1 | negative control of F1: the references of A and B differ in at least one bit | differs | F1's row (a check that cannot see a wrong hierarchy is not one) | differs | 1 | code verification |

T2, recorded and not a check: the same median of C8 at `<B>`, measured in the same session, so that the effect of this
work alone is stated beside T1 (`<E>` and `<B>` differ in files outside `amg.rs`, `pressure.rs` and `pimple.rs`, which
`git diff --stat` shows unchanged between them).

**The timing session** (heavy; it waits for the lead, the brief's task 3). The three executables are built beforehand.
After the lead's word, the machine's load is looked at (the processes `cargo`, `rustc` and `speed_bench` running, and
the processor load), and then, once each and in this order:

1. `python scripts/speed_bench.py --exe <E exe> --threads 1 --repeat 5 --out <scratch>/t1_e.json c8`
2. `python scripts/speed_bench.py --exe <H exe> --threads 1 --repeat 5 --out <scratch>/t1_h.json c8`
3. `python scripts/speed_bench.py --exe <B exe> --threads 1 --repeat 5 --out <scratch>/t2_b.json c8`

Statistic: the median of the five `cpu_s` values per file, as ADR 0943 took its times; the spread (minimum and maximum)
is stated beside it. T1 is the median of step 2 over that of step 1.

**The check run R** (rule 7, in release, each once, after the code and before the timing session):
`cargo test --release -p rcfd-linalg --test amg_cache_adr1098` (K1 to K4), `cargo test --release -p rcfd-fv --test
amg_reuse_pressure_adr1098` (F1, N1), `cargo test --release -p rcfd-linalg --lib`, `cargo test --release -p rcfd-fv
--lib`, the existing files `cargo test --release -p rcfd-fv --test amg_default_fluid_adr0743` and `--test cylinder`, B1,
`cargo fmt -p rcfd-linalg -p rcfd-fv --check` (or `scripts/fmt_check.py` where several `-p` fail on Windows, as ADR
0943 found), `cargo clippy -p rcfd-linalg -p rcfd-fv --all-targets -- -D warnings`, `cargo test -p rcfd-cli --release
--test docs_site`, `python scripts/roadmap_proposals.py check --start 1184` and `python scripts/process_report.py
--check`. B2 runs after R.

## Negative controls and planned mutations (rule 16)

N1 above. Mutations, applied one at a time to a `git archive` copy of the head in the scratch folder by exact text
replacement (each old text checked to occur once), each run once against the test that must catch it, after MU0 (the
copy without a mutation), which must pass:

| Id | Mutation | Must be caught by |
|---|---|---|
| MU1 (committed) | the key of `AmgCache` compares `n`, `ncols`, `row_ptr` and `col` but not the values | K2 (and F1) |
| MU2 | the key ignores the settings | K3 |
| MU3 | the values are compared with `==` instead of `to_bits` | K4 |

MU1 is committed as `crates/rcfd-linalg/tests/amg_cache_adr1098.mutation.patch` (made with `git diff`), first line
`# expect-fail: cargo test --release -p rcfd-linalg --target-dir target/mutation --test amg_cache_adr1098`. A mutant
that does not compile is not a run and is reported.

## Decision rule

**done** for F-1131 if every clause holds in its registered run with no amendment (T1 and A1), the defaults are
bit-identical (B1, B2, B3), and each mutation is caught by a registered check (with K1 to K4, F1 and N1 met);
**partial** otherwise, naming what missed. A missed T1 is recorded with its number and diagnosed cause (rule 2).

## Not covered

- Reuse of a hierarchy for a matrix that differs (across time steps or outer iterations): it changes the result, so it
  is not bit-preserving (question 1, which the results addendum states under "Open questions for the maintainer").
- The AMG users outside `solve_pressure_inner` listed under Design.
- Instruction counts (no kernel profiler on this machine, ADR 0943); the times are those of a shared machine.

## Addendum 1: results (2026-12-16)

Written by Claude Opus 5.5 (`claude-opus-5-5`) after the runs; nothing above is changed. Rules:
`docs/process/agent-rules.md`, version 6. Commits: 8d5ee7714 the registration (alone, before any code), cb9a21f58 the
code and tests, 770620346 the committed mutation MU1, 3acf1f213 `cargo fmt` of the new code (see Deviations), then this
addendum with `docs/roadmap/proposals/1098-F-1131.json`. `<H>` is 3acf1f213. Every check was run once, with no
amendment.

| Id | Limit | Measured | Met | Kind |
|---|---|---|---|---|
| T1 | `<= 0.97` | 0.958: median 1-thread CPU of C8 0.359 s [0.344, 0.359] at `<H>` over 0.375 s [0.375, 0.375] at `<E>` | met | unchanged default output |
| A1 | all ten equal | the digest of C8 is `997d603034d453ae` in all five runs at `<E>` and all five at `<H>` | met | unchanged default output |
| B1 | pass; empty | `baseline_hashes`: 3 passed, 0 failed, 1 ignored (the ignore already present at `<B>`); `git diff 2b3dff120 HEAD -- crates/rcfd-api/tests/baseline_hashes.rs` empty | met | unchanged default output |
| B2 | 0 of 22 | 0 differing of 22 (C1 to C11 at 1 and 16 threads, `<H>` against `<B>`); C8 `997d603034d453ae`, C1 `6a25e155711fa481` (the C1 digest of ADR 0943) | met | unchanged default output |
| B3 | empty | `git diff --name-only --diff-filter=MDR 2b3dff120 HEAD -- 'crates/*/tests'` empty; no golden file or hash table in the diff | met | unchanged default output |
| K1 | 1 build; 0 | 1 build; 0 differing; the matrix gives at least 3 levels | met | code verification |
| K2 | 2 builds; 0 | 2 builds; 0 differing | met | code verification |
| K3 | 2 builds; 0 | 2 builds; 0 differing | met | code verification |
| K4 | 2 builds; 0 | 2 builds; 0 differing | met | code verification |
| F1 | 0 | 0 differing values and iteration counts in the order A, A, B, A (10, 10, 11, 10 iterations) | met | code verification |
| N1 | differs | the references of A and B differ in 512 of 512 values | met | code verification |

T2 (recorded, not a check): C8 at `<B>` 0.375 s [0.375, 0.406]; `<H>` over `<B>` 0.958. The in-process run times the
example prints (not a check) agree in direction: medians 0.360 s at `<E>`, 0.337 s at `<H>`, 0.370 s at `<B>`.

Reading of T1. The process CPU times are whole ticks of 15.625 ms: `<E>` 24 ticks in all five runs, `<H>` 23 ticks in
four and 22 in one. The limit 0.97 of 24 ticks is 23.28, so T1 is met by one tick; the measured ratio is that of the
registered statistic, and no run was repeated. The machine at the timing session (14:46:09 to 14:46:15): the lead saw
no compiler running, one other agent's test process and about 19 % processor load; my one look before the runs showed
1 `cargo` process, no `rustc`, and an instantaneous load of 83 % (one sample of `Win32_Processor.LoadPercentage`).

**Mutations** (on a `git archive` copy of 770620346, script `mutate.py` of the scratch folder): MU0 passes (4 of 4).
MU1 caught by K2 and K4; MU2 caught by K3; MU3 caught by K4. 3 of 3 caught.

**Run R.** `cargo test --release -p rcfd-linalg --lib`: 20 passed, 1 ignored. `-p rcfd-fv --lib`: 116 passed, 6
ignored. `--test amg_default_fluid_adr0743`: 2 passed, 6 ignored. `--test cylinder`: 2 passed, 1 ignored. `cargo
clippy -p rcfd-linalg -p rcfd-fv --all-targets -- -D warnings`: passes. `cargo test -p rcfd-cli --release --test
docs_site`: 2 passed. `cargo fmt -p rcfd-linalg -p rcfd-fv --check`: see Deviations. `roadmap_proposals.py` and
`process_report.py --check`: in the report (run after this addendum).

### Deviations

- `cargo fmt --check`, first run: failed on layout only (line breaks in the two new test files and in one new line of
  `pressure.rs`). `cargo fmt` was applied and committed as 3acf1f213; the check then passes. No code changed meaning:
  the mutation copy (770620346) and the test run R predate or straddle that commit with the same code.
- The brief names `precond.rs` as the AMG's file; the AMG is `amg.rs`. `precond.rs`, `matrix.rs` and `solvers.rs` are
  not edited. Lines of `rcfd-linalg` changed: `amg.rs` (the new `AmgCache`, `same_bits`, `same_settings`, appended after
  `impl Preconditioner for Amg`) and `lib.rs` line 26 (the export).

Not run: nothing registered was left out. No process of this work is left running.

### Size

Size (actual): done; 0; 3; 1; 180000

### Decision

By the registered rule: **done**. T1 (0.958 against 0.97) and A1 are met in their one run with no amendment; the
defaults are bit-identical (B1, B2, B3); the three mutations are caught by registered checks. T1's margin is one tick of
the process CPU clock, as stated above.

### Open questions for the maintainer

1. Reuse of a hierarchy across time steps, whose matrix differs (an approximate preconditioner, opt-in): it changes the
   results, so it needs its own accuracy limit, and it would remove most of the remaining set-up cost on transient AMG
   cases. Options: (a) no item now; (b) a new opt-in item with an accuracy limit against the default route. Recommendation:
   (a), since F-1131's acceptance is met and ADR 0943 put the whole set-up at about 4.8 % of C8.

### For the lead: roadmap entries

> Status of F-1131: done.

> ADR 1098, 2026-12-16, done: the AMG hierarchy of the pressure solve is kept while the next matrix and settings are equal bit for bit (the PISO correctors of one outer iteration), so C8's digest is unchanged (all ten runs 997d603034d453ae, 22 of 22 digests of C1 to C11 equal) and its 1-thread CPU time is 0.958 of ADR 0943's head (limit 0.97, met by one 15.6 ms tick); four cache tests, a pressure-solve test and three mutations caught.

## Amendment 1 (2026-12-16): the committed mutation of the dam-break AMG test re-made on the cached path

Written by Claude Opus 5.5 (`claude-opus-5-5`), a background agent of the lead, after the merge of `origin/main` into
this branch (3d250abce) and before the new patch is committed or run. Nothing above is changed.

**The maintainer's word.** To the lead's question "May I have the comments at lines 11, 43 and 381 of
`apps/studio-web/tests/e2e/quiet-f995.spec.ts` edited, and the three `show_view` mutation patches plus
`crates/rcfd-fv/tests/vof_dambreak_amg.mutation.patch` re-made against the changed code with the same mutation?" the
maintainer said, 2026-12-16: "take your reccomendations" (the lead's recommendation was yes). This amendment covers the
dam-break patch only.

**What was found.** The lead's push script refused the merge because the existing patch
`crates/rcfd-fv/tests/vof_dambreak_amg.mutation.patch` (MA1 of ADR 0749, F-854, committed 69ce91146 on 2026-11-20)
passed with the mutation applied. Measured at 3d250abce: `git apply --check` of the patch succeeds; on a `git archive`
copy with the patch applied, `cargo test --release -p rcfd-fv --test vof_dambreak_amg` passes (1 passed; "wall 7.9 s
(CG 13.6 s)", every other printed field as without the mutation: mean iterations 12.4 against 157.9, front difference
0.00 dx).

What the old patch did, line by line: in `FvMatrix::solve_amg_with` (`crates/rcfd-fv/src/fvmatrix.rs`), before
`Amg::new` and the AMG-preconditioned `cg`, a loop of two passes, each copying the start vector (`x.to_vec()`) and
running the plain solve `self.solve` (CG with IC0 for the symmetric pressure matrix) on the copy, which is then dropped.
The solution and the iteration counts are unchanged; only the time grows, by two plain-CG solves per corrector. The test
caught it at one assertion, the timing bound `assert!(am.secs <= cg.secs, "A4 wall time")` of
`a4_dam_break_with_amg` (ADR 0749: AMG 40.6 s against CG 18.6 s), and at no other.

Why it is no longer caught: the dam-break's pressure solve (`VofSolver::step`, `crates/rcfd-fv/src/vof.rs` line 1850,
`solve_pressure_parts_src`, then `solve_pressure_parts_src_k` and `solve_pressure_inner` in `pressure.rs`) takes, since
cb9a21f58, the arm `None if ctl.amg => with_amg(..)` at `pressure.rs` line 500 (no extra coefficients on this mesh,
CPU device). That arm does the operations of `solve_amg_with` with the hierarchy from the cache; `solve_amg_with` is no
longer called on this path, so the mutated function is not run by the test.

**The re-made patch, the same mutation.** The same two discarded plain solves, at the place the tested path now passes:
inside the closure of that arm, before its `cg`. `p` is the start vector there, `pm.solve` the same plain solve and
`ctl.solver` the same `SolveControl` the old patch's `self.solve(.., ctl)` received. The one difference is the order
against the hierarchy's build (the old patch solved before `Amg::new`, the new one after `with_amg` has the
hierarchy); the discarded solves touch neither the hierarchy, the cache nor `p`, so the added work and its effect are the
same. The `# expect-fail:` line is unchanged. The test that must fail is the same, at the same assertion.

Old (69ce91146):

```
# expect-fail: cargo test --release -p rcfd-fv --test vof_dambreak_amg
--- a/crates/rcfd-fv/src/fvmatrix.rs
+++ b/crates/rcfd-fv/src/fvmatrix.rs
     pub fn solve_amg_with(&self, x: &mut [f64], ctl: &SolveControl, settings: AmgSettings) -> SolveStats {
+        for _ in 0..2 {
+            let mut discarded = x.to_vec();
+            self.solve(&mut discarded, ctl);
+        }
         let amg = Amg::new(&self.a.to_csr(), settings);
         cg(&self.a, &self.b, x, &amg, ctl)
```

New:

```
# expect-fail: cargo test --release -p rcfd-fv --test vof_dambreak_amg
--- a/crates/rcfd-fv/src/pressure.rs
+++ b/crates/rcfd-fv/src/pressure.rs
                 None if ctl.amg => with_amg(&pm.a.to_csr(), ctl.linear.amg_settings(), |amg| {
+                    for _ in 0..2 {
+                        let mut discarded = p.to_vec();
+                        pm.solve(&mut discarded, &ctl.solver);
+                    }
                     cg(&pm.a, &pm.b, p, amg, &ctl.solver)
                 }),
```

| Id | Check | Limit | Source | Kind |
|---|---|---|---|---|
| MA1' | at the head with the new patch applied (on a `git archive` copy), `cargo test --release -p rcfd-fv --test vof_dambreak_amg` | fails, at "A4 wall time" | ADR 0749 M-A4; rule 16 | code verification |
| MA0' | the same command at the head without the patch | passes | ADR 0749 C-A4 | code verification |

Each is run once. `solve_amg_with` itself is still called (through `solve_amg`) by `potential.rs`, `varden.rs` and the
tests `amg_default_fluid_adr0743`, `immersed_bounded_stop_f466` and `warped_kernel_f285_diag`; no other committed
mutation patch touches it, and none is added here.
