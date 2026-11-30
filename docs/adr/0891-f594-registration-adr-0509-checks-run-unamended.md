# ADR 0891: F-594 registration: ADR 0509's checks of the supernodal L D L^T in the modal, buckling and harmonic solves and on the transformation path, run as registered with no amendment

Status: **REGISTERED 2026-11-30, written before any code of F-594 under this registration and before any run of its
checks.** Before this text nothing of this registration was written, compiled or run: the files under "What was read"
were read and the numbers below are taken from ADR 0509's Addendum 1, not measured again. Results go in the addenda at the
end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f594-supernodal-in-solves-unamended.md`
([the brief](briefs/f594-supernodal-in-solves-unamended.md)) and follows `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 6. Branch `f594-supernodal-in-solves-unamended`, at the brief's commit
58e66d1c (an ancestor of `origin/main` f8852c91 when this was written, which adds no file under `crates/`). Scratch folder
`E:/projects/cfd/w49i-work/f594-supernodal-in-solves-unamended-scratch`. This is a further registration of roadmap item
F-594; its parent is
[ADR 0509](0509-f594-registration-supernodal-ldlt-in-modal-buckling-harmonic-and-transformation.md), whose checks it runs
again. The file name follows rule 1 and the form of
[ADR 0886](0886-f548-registration-adr-0467-checks-run-unamended.md) and
[ADR 0874](0874-f528-registration-adr-0543-checks-run-unamended.md).

## The item and the lead's decision

The acceptance of F-594 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. The supernodal factor after nested dissection is selectable in the subspace and buckling eigensolvers, the direct harmonic solve and the transformation path: on the clamped Hex8 cube of 4 752 unknowns the modal frequencies and buckling factors agree with the envelope's within 1e-9 and the harmonic response within 1e-8; a model with a rigid set solved on the transformation path equals the envelope solve within 1e-10; a modal analysis of a clamped cube of about 1e5 unknowns completes with time and memory recorded; results bit-identical for 1 and 8 threads; the default solver's results keep their bits.

Its gap: "No unmet clause is recorded: every acceptance check is met. Mutation M5 is caught by L4 (b) but not also by E4
(a). Done depends on the maintainer accepting L4 (b)."

The lead's decision of 2026-11-29 (in the brief): ADR 0509's checks are run again on main, with L4 (b) registered from the
start as M5's catcher and no amendment, as ADRs 0855, 0856 and 0874 did for F-683, F-633 and F-528, on the maintainer's
standing instruction of 2026-11-26 (go with the recommended option always). Scope ADR 0509 names as not covered is not this
work's.

ADR 0509's clauses are kept: **c1** limits registered before the run (ADR 0509's, taken here unchanged, and this
document); **c2** the supernodal factor after nested dissection selectable in the subspace eigensolver; **c3** in the
buckling eigensolver; **c4** in the direct harmonic solve; **c5** on the transformation path; **c6** on the clamped Hex8
cube of 4 752 unknowns the modal frequencies agree with the envelope's within 1e-9; **c7** its buckling factors within
1e-9; **c8** its harmonic response within 1e-8; **c9** a model with a rigid set solved on the transformation path equals
the envelope solve within 1e-10; **c10** a modal analysis of a clamped cube of about 1e5 unknowns completes, time and memory
recorded; **c11** results bit-identical for 1 and 8 threads; **c12** the default solver's results keep their bits.

## What was read

AGENTS.md; the rules (version 6, in full); the brief (in full); ADR 0509 in full (the acceptance and its clauses c1 to c12,
findings 1 to 5, the arithmetic, the design D1 to D6, the checks L1 to L5, E1 to E8, H1 and B, the negative controls N1 to
N4, the mutations M1 to M11, the decision rule, the limits not covered, the open questions, Addendum 1 with its numbers,
its diagnosis of M5, its remaining questions and roadmap entries); ADR 0886 in full and the head of ADR 0874 for the form;
the test files on main, in full: `crates/rcfd-linalg/tests/sa_supernodal_complex.rs` (373 lines),
`crates/rcfd-fem/tests/sa_supernodal_modes.rs` (423 lines), `crates/rcfd-fem/tests/sa_f594_bits.rs` (239 lines); the
ignored record `f3_refusals` of `crates/rcfd-fem/tests/sa_supernodal_solve.rs` (line 113, its attribute at line 112); the
mutation sites on main: `factor_by` in `crates/rcfd-linalg/src/eigen.rs` (lines 537 to 567, the `Envelope` arm at line
544, the `Supernodal` arm at lines 554 to 565, which since ADR 0509 also takes optional points, ADR 0531), in
`crates/rcfd-linalg/src/sparse_chol.rs` `dot4` (its combination at line 985), `partial_factor` (the panel width at line
1085, the in-panel update at line 1113), the backward loop of the supernodal solve (line 1393), the complex
`factor_with` (the assembly at line 1713, the pivot test with `tau` at line 1716), in `crates/rcfd-fem/src/harmonic_direct.rs`
the factor choice (line 1068) and in `crates/rcfd-fem/src/mpc.rs` the transformation path's supernodal arm (line 1492); ADR
0509's mutation script `w49i-work/f594-scratch/mutate.py` and heavy script `w49i-work/f594-scratch/heavy.ps1` (for the
texts of the mutations and the memory poll; both read, not run); the classes of
[the tolerance table](../process/tolerances.md); the check of registrations in `scripts/process_report.py` (`sec_r`); the
list of committed `*.mutation.patch` files under `crates/` (none for the three test files above); the roadmap entry of
F-594 (by a script).

No arithmetic was done for this registration beyond the margins of the check table (limit over ADR 0509's measured
number).

## Design

No design of its own. The design is ADR 0509's (D1 to D6); the code is the library on main and the test files on main,
none changed. No new test is written: every clause has a test on main (the table gives the assertion of each). The one
change from ADR 0509 is in the table of mutations: M5 (the `tau` term of the complex pivot test removed) must be caught by
L4 (b), the check that isolates `tau` (ADR 0509's diagnosis of M5), not also by E4 (a). E4 (a) stays a check of c4 as
registered there.

### The tests of the run

- T-L1 `l1_complex_residual_and_agreement_with_the_envelope_and_n4` (`sa_supernodal_complex.rs` line 136): L1, N4.
- T-L2 `l2_a_real_matrix_gives_the_real_factor` (line 166): L2.
- T-L3 `l3_bit_identical_for_1_and_8_threads` (line 201): L3.
- T-L4 `l4_refusals` (line 256): L4 (a) to (f).
- T-L5 `l5_the_eigensolvers_with_the_supernodal_factor` (line 337): L5.
- T-E1 to T-E8 in `sa_supernodal_modes.rs`: `e1_...` (line 82, E1 and N1), `e2_...` (line 113), `e3_...` (line 153, E3 and
  N2), `e4_...` (line 182), `e5_...` (line 221, E5 and N3), `e6_...` (line 267), `e7_...` (line 282), `e8_...` (line 338).
- T-H1 `h1_heavy_modal_analysis_by_the_supernodal_factor` (line 383, `#[ignore]`, heavy record): H1.
- T-B `b_default_paths_keep_their_bits` (`sa_f594_bits.rs` line 225): B (G1 to G8).

Each test prints its numbers before its assertions; the assertions are `assert!` in sequence, so within one test a failed
row ends the test and the rows after it are not decided by that run (they are recorded as not decided, not re-run).

## Checks

The registered runs are, once each, in the worktree with `CARGO_TARGET_DIR` set to the scratch folder's `target` and
`CARGO_BUILD_JOBS=8`:

- R1: `cargo test --release -p rcfd-linalg --test sa_supernodal_complex -- --test-threads=1 --nocapture`
- R2: `cargo test --release -p rcfd-fem --test sa_supernodal_modes --test sa_f594_bits -- --test-threads=1 --nocapture`
- R3 (H1, alone): the test binary of `sa_supernodal_modes` built by R2 started with
  `h1_heavy_modal_analysis_by_the_supernodal_factor --exact --ignored --nocapture --test-threads=1` by a PowerShell script
  in the scratch folder (ADR 0509's `heavy.ps1` with the paths changed) that waits until the free physical memory is at
  least 10 GB, then polls the process's `PeakWorkingSet64` once a second until it exits and records the largest value and
  the wall time. If the memory is not free on the day, H1 is recorded as not run.
- R4: `cargo test --release -p rcfd-fem --test sa_nd_bits --test sa_sparse_bits`, `cargo test -p rcfd-api --release --test
  baseline_hashes`, `cargo test --release -p rcfd-linalg --lib`, `cargo test --release -p rcfd-fem --lib`.

Every limit is ADR 0509's, unchanged. Estimates are ADR 0509's measured numbers of its registered run; margins are limit
over estimate (for a pair of limits, of the tighter one). The line is that of the assertion.

| Id | Clause | Check (test, line) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| L1 | c4 (kernel) | T-L1: 7-point 20^3, (a) `L7 + 0.5 i I`, (b) `L7 - 3 I + 0.5 i I`: relative residual (line 155) and difference to `ComplexSkylineLdlt` (line 156) | `< 1e-12`; `<= 1e-11` | ADR 0509 L1; tolerance table, "Same discrete problem by two routes" | `1.255e-15`; `2.090e-15` | 797 | code verification |
| L2 | c4 (D2 item 5) | T-L2: the real 7-point 20^3 grid as `ComplexCsr::from_real`: order, every `L` value, `D` and the solution's real parts `==` `SupernodalLdlt`'s (lines 170 to 191); every imaginary part zero (line 197) | as stated | ADR 0509 L2 | 591 826 values equal; imaginary 0 | 1 | code verification |
| L3 | c11 | T-L3: L1 (b) inside rayon pools of 1 and 8 threads: order, rows, values, `D`, `x` bit for bit (lines 235 to 239); `split_fronts() > 0` (line 244) | bit for bit; `> 0` | ADR 0509 L3; tolerance table, "Bit-identity of default output" | equal; 13 | 1 | code verification |
| L4 | c4 (D2) | T-L4: refusals (a) `Pivot { row: 0, position: 1 }` (line 265); (b) `min_relative_pivot = 1` on the 5-point 20^2 grid: `Pivot` at position 0, `row == order[0]`, `threshold == scale` (lines 276 to 287); (c) `NonFinite (3, 4)` (line 292); (d) `Unsymmetric (1, 2)` (line 300); (e) `BadOrdering` (line 307); (f) `Malformed` (line 312) | as stated | ADR 0509 L4 | each as stated | 1 | code verification |
| L5 | c2, c3 | T-L5: tridiagonal (2, -1), n = 200, `Factorisation::Supernodal`: (a) `lowest_eigenpairs` 5 values against `2 - 2 cos(j pi / 201)` (line 355), Sturm equal (line 356); (b) `lowest_buckling_factors` with `-I`, 3 values (line 362), the same closed form (line 372) | `<= 1e-9`; equal; 3; `<= 1e-9` | ADR 0509 L5; tolerance table, "Agreement with a closed form" | `6.192e-14` | 1.6e4 | code verification |
| E1 | c2, c6 | T-E1: S (`cube(11)`, 4 752 unknowns, line 99), 6 modes, supernodal against the default: `max_j abs(f_s - f_e) / f_e` (line 101); largest supernodal residual (line 102); Sturm `counted == expected` (line 103) | `<= 1e-9`; `<= 1e-10`; equal | the acceptance of F-594 (1e-9); ADR 0509 E1; tolerance table, "Linear and eigenvalue solver residual" | `1.472e-15`; `4.563e-11` | 2.2 | code verification |
| E2 | c3, c7 | T-E2: S, uniform pre-stress `[-1e8, 0, 0, 0, 0, 0]`, 2 factors, supernodal against the default: count (line 123), `max_j abs(l_s - l_e) / l_e` (line 129) | 2; `<= 1e-9` | the acceptance of F-594 (1e-9); ADR 0509 E2 | `1.779e-15` | 5.6e5 | code verification |
| E3 | c4, c8 | T-E3: S, `DirectHarmonic` supernodal against the envelope, (a) loss factor 0.02 at `omega_1`, (b) undamped at `0.5 omega_1`, (c) Rayleigh at `2 omega_1`: complex difference of the response, each (line 172) | `<= 1e-8` each | the acceptance of F-594 (1e-8); ADR 0509 E3 | `1.932e-13` | 5.2e4 | code verification |
| E4 | c4 | T-E4: S undamped, supernodal: (a) at `omega_1` refused, `InvalidValue` key `"frequency"`, message contains "resonance" (line 191); (b) at `1.001 omega_1` accepted and finite (lines 200 to 202); (c) `SparseMinimumDegree` refused in `new`, key `"solver"` (line 207) | as stated | ADR 0509 E4 | each as stated | 1 | code verification |
| E5 | c5, c9 | T-E5: R (S with the rigid set on `xmax`), `SupernodalDirect` against `Direct` on the transformation path: displacements, reference translations, rotations (lines 250 to 252); `report.factor` both (lines 253, 258); solver name (line 259); supernodal relative residual (line 260) | `<= 1e-10` (three); as stated; `<= 1e-12` | the acceptance of F-594 (1e-10); ADR 0509 E5; tolerance table, "Same discrete problem by two routes" | `4.082e-15`; `2.345e-14` | 43 | code verification |
| E6 | c2, c5 | T-E6: R, `modal_analysis` (transformation path), 6 modes, supernodal against the default (line 276) | `<= 1e-9` | ADR 0509 E6 (the acceptance's 1e-9 of c6) | `2.310e-15` | 4.3e5 | code verification |
| E7 | c11 | T-E7: pools and options of 1 and 8 threads: E1's frequencies and modes, E2's factors and modes, E3 (a)'s re and im, E5's displacements and reactions (lines 326 to 333) | bit for bit | the acceptance of F-594; ADR 0509 E7; tolerance table, "Bit-identity of default output" | equal | 1 | code verification |
| E8 | c5 (D5) | T-E8: `SupernodalDirect` with `refinement(1)` refused, `FemError::Solver` (line 340); the hinge mechanism `SingularStiffness` (line 374) | as stated | ADR 0509 E8 (ADR 0503 F3b, F3c) | as stated | 1 | code verification |
| H1 | c10 | T-H1 by R3: `cube(32)`, 104 544 unknowns (line 394), 6 modes, supernodal: 6 frequencies (line 395), finite and positive (line 396), ascending (line 400), every residual (line 401), Sturm (line 402); recorded: wall time, peak working set, iterations, nnz(L) by both orders | completes; `<= 1e-10`; equal; recorded | the acceptance of F-594 (completes, time and memory recorded); ADR 0509 H1; tolerance table, "Linear and eigenvalue solver residual" | `6.284e-11`; 78 s; 2.945e9 B | 1.6 | code verification |
| B | c12 | T-B: the 22 digests G1 to G8 equal to the constants `BASE` recorded at 624909b9 (line 238); R4: `sa_nd_bits.rs` and `sa_sparse_bits.rs` pass; `baseline_hashes` passes; `rcfd-linalg --lib` and `rcfd-fem --lib` pass | `==` (22 of 22); pass | rule 3; the acceptance of F-594; ADR 0509 B; tolerance table, "Bit-identity of default output" | 22 of 22; pass | 1 | unchanged default output |
| B0 | c12 | `git diff 58e66d1c --stat -- crates` lists only the committed mutation patch `crates/rcfd-linalg/tests/sa_supernodal_complex.mutation.patch` | as stated | rule 3 (no library line changes) | as stated | 1 | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case (the references are closed forms and the
code's own other factor).

Beside these, by rule 7: `python scripts/fmt_check.py rcfd-linalg` and `python scripts/fmt_check.py rcfd-fem` and
`cargo clippy -p rcfd-linalg -p rcfd-fem --release --all-targets -- -D warnings` (the crates whose tests the run uses and
whose `tests/` gets the patch file; no source of them changes), `cargo test -p rcfd-cli --release --test docs_site` (this ADR
is under `docs/`), `python scripts/roadmap_proposals.py check` on the proposal file, and
`python scripts/process_report.py --check`. Each is made once; an output already shown is not made again.

## Negative controls and planned mutations

The negative controls are ADR 0509's, unchanged:

| Id | Control (test, line) | Must hold |
|---|---|---|
| N1 | T-E1 line 109: the supernodal frequencies are bit-equal neither to the envelope's nor to `Factorisation::Sparse`'s | holds |
| N2 | T-E3 line 176: the supernodal response of E3 (a) is not bit-equal to the envelope's | holds |
| N3 | T-E5 line 263: the supernodal displacements of R are not bit-equal to `Direct`'s | holds |
| N4 | T-L1 line 160: the supernodal solution of L1 (b) is not bit-equal to the complex envelope's | holds |

The mutations are ADR 0509's M1 to M11, written now against main (lines of 58e66d1c). The catching checks are ADR 0509's,
with M5's changed as the lead decided:

| Id | Mutation (site) | Must be caught by |
|---|---|---|
| M1 | `eigen.rs` lines 554 to 565: the `Supernodal` arm builds `SparseLdlt` with `MinimumDegree` (`Factor::Sparse`) | N1 |
| M2 | `eigen.rs` line 561: the `Supernodal` arm's `pivots: PivotRule::Positive` whatever the caller asks | E1 and L5 (both) |
| M3 | `sparse_chol.rs` line 1713: the complex assembly takes the real part of each entry (`C64::from_real(z.re)`) | L1 |
| M4 | `sparse_chol.rs` line 1113: the in-panel update conjugates `l` (`lik.cj()`, `cj` the identity for `f64` and `conj` for `C64`, added to `FrontScalar`) | L1 |
| M5 (committed, rule 16) | `sparse_chol.rs` line 1716: the complex pivot test ignores `tau` (`.max(0.0 * tau * scale)`) | L4 (b) |
| M6 | `sparse_chol.rs` line 1085: the panel width `16 * rayon::current_num_threads()` in place of `NB` | L3 |
| M7 | `sparse_chol.rs` line 1393: the backward substitution of the solve skipped (`for s in (0..0).rev()`) | L1 |
| M8 | `harmonic_direct.rs` line 1068: `DirectHarmonic` ignores the `factor` option (`if false && ...`) | N2 |
| M9 | `mpc.rs` line 1492: the transformation path's supernodal arm calls the envelope `direct` | N3 |
| M10 | `eigen.rs` line 544: the `Envelope` arm builds the supernodal factor after nested dissection | B (G1) |
| M11 | `sparse_chol.rs` line 985: `dot4` combines `(s0 + s2) + (s1 + s3)` | B (G7 or G8) |

M5 is committed as `crates/rcfd-linalg/tests/sa_supernodal_complex.mutation.patch` (made with `git diff`), first line
`# expect-fail: cargo test --release -p rcfd-linalg --target-dir target/mutation --test sa_supernodal_complex l4_refusals`
(the test of L4 (b), which must fail under it).

The mutations are applied by a script, one at a time, to a single `git archive` copy of the branch head (after the patch
commit) in the scratch folder, by exact text replacement (each old text checked to occur once), the source restored before
the next, all built in the copy's `target/mutation`. Before each run `git diff --stat` in the copy (a git repository made
for the purpose) shows the changed source; a mutant that does not compile is not a run and is reported. Each mutant runs
once with `--no-fail-fast` the test files of its catching checks: `sa_supernodal_complex` for L1 to L5,
`sa_supernodal_modes` for E1 to E8 and N1 to N3, `sa_f594_bits` for B, `-- --test-threads=1 --nocapture` (H1 not run under
mutation). M5 is applied by `git apply` of the committed patch and its first line's command is run in the copy as well;
M2 and M5 also run `sa_supernodal_modes`, as ADR 0509 did, to record E1 and E4 (a). A mutation is caught by a check if the
check's assertion fails (or, for a check after a failed assertion in the same test, it is not counted as catching). The
mutant binaries are deleted before any unpatched run in that target. Separately, every committed
`crates/*/tests/*.mutation.patch` is checked to still apply to the branch head (`git apply --check`).

## Size

Size (agent): done; 0; 1; 0; 75000

(Expected done: the library and the test files are those of ADR 0509's runs, which met every check, and M5 is caught by
L4 (b) in ADR 0509's run. No further registration. One heavy run: H1, about 80 s at about 3 GB; the mutation builds rebuild
`rcfd-linalg` and `rcfd-fem` in one copy eleven times. No question for the maintainer expected. Bytes to read: the brief's
reading list 55243 and the three test files about 20000.)

## Decision rule

- **done** for F-594: L1 to L5, E1 to E8, H1, the negative controls N1 to N4 and B, B0 hold in their single registered run,
  with no amendment of this registration; and each of M1 to M11 is caught by the check or checks it must be caught by (M2 by
  both E1 and L5).
- **partial**: otherwise, with the modules built: a check missed (recorded as a miss with its number and cause; by rule 2 it
  would be held as a `*_known_miss` record with its limit intact, which needs an amendment, and the item stays partial), a
  check met only after an amendment, a check not run or not decided (H1 included), or a mutation not caught by a check it
  must be caught by.
- **todo**: the test files do not build or a default bit (B) changes.

## What is not covered

- What ADR 0509 lists under "Limits (not covered)": the eigensolvers and the transformation path order by level structures
  unless points are given; the mechanism checks of the transformation path and the other eigen calls stay envelope; the
  complex factor has no pivoting; `Factorisation` is not `#[non_exhaustive]`; no case-file key; H1's memory is the peak
  working set polled once a second.
- ADR 0509's remaining questions 2 to 5 (the case-file key, the `#[ignore]` of `f3_refusals`, a supernodal default above a
  size, the coordinate dissection in the eigensolvers, F-595) are not this work's. Its question 1 (M5) is what the lead
  decided and this registration answers.
- The ignored record `f3_refusals` of `sa_supernodal_solve.rs` is not run, as rule 2 holds it.

## Addendum 1: results (2026-11-30)

Commits: the registration a9583885 (alone); the committed mutation M5, 2fb3f74c (the patch file only); this addendum with
the proposal file. No library or test file changed, and nothing was amended. The registered runs, made once each, at
2fb3f74c (logs in `f594-supernodal-in-solves-unamended-scratch`): R1 (`run_r1.log`) 5 passed; R2 (`run_r2.log`)
`sa_f594_bits` 1 passed, `sa_supernodal_modes` 8 passed and 1 ignored (H1, run by R3); R3 (`run_h1.log`,
`run_h1_memory.log`; free memory at the start 26.1e9 bytes, the test alone) passed; R4 (`run_r4.log`) passed. Every number
below is the one those runs printed; each equals ADR 0509's Addendum 1 to its printed digits except H1's times.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| L1 (c4) | `< 1e-12`; `<= 1e-11` | (a) residual 7.659e-16, against the envelope 2.090e-15; (b) 1.255e-15, 2.015e-15; 5 510 supernodes, largest front 469, 13 fronts split | yes |
| L2 | `==`; imaginary 0 | 591 826 values of L, D and the solution equal; imaginary parts zero | yes |
| L3 (c11) | bit for bit; `> 0` | order, L, D, x equal for 1 and 8 threads; 13 fronts split | yes |
| L4 | as stated | (a) row 0 at position 1; (b) row 46 at position 0, threshold = scale = 4; (c) NonFinite (3, 4); (d) Unsymmetric (1, 2); (e) BadOrdering; (f) Malformed | yes |
| L5 (c2, c3) | `<= 1e-9`; Sturm; 3; `<= 1e-9` | (a) 6.125e-14, Sturm 5 = 5, 12 iterations; (b) 3 values, 6.192e-14 | yes |
| E1 (c2, c6) | `<= 1e-9`; `<= 1e-10`; Sturm | 4 752 unknowns; 1.472e-15; largest residual 4.563e-11; Sturm 6 = 6; 23 iterations each | yes |
| E2 (c3, c7) | 2; `<= 1e-9` | 2 factors; 1.779e-15 (239.61515575162, double) | yes |
| E3 (c4, c8) | `<= 1e-8` each | (a) 1.932e-13; (b) 1.086e-14; (c) 8.705e-15; supernodal 0.078 to 0.082 s per frequency, envelope 0.309 to 0.335 s | yes |
| E4 (c4) | as stated | (a) refused at omega_1 = 3 396.878 rad/s, key "frequency", "a resonance without damping", pivot modulus 1.772e-3 at scale 1.708e10; (b) accepted; (c) refused, key "solver" | yes |
| E5 (c5, c9) | `<= 1e-10` (three); factor, name; `<= 1e-12` | 4 326 reduced unknowns; displacements 4.082e-15, translation 2.857e-15, rotation 1.894e-15; Supernodal and Envelope, "sparse-ldlt-supernodal"; residual 2.345e-14 | yes |
| E6 (c2, c5) | `<= 1e-9` | 2.310e-15 | yes |
| E7 (c11) | bit for bit | modal, buckling, harmonic and transformation-path results equal for 1 and 8 threads | yes |
| E8 | as stated | refinement refused (`Solver`); hinge `SingularStiffness` at node 13 component 0 | yes |
| H1 (c10) | completes; residuals `<= 1e-10`; Sturm; recorded | 104 544 unknowns; `modal_analysis` 94.0 s (process 96.4 s), 22 iterations, peak working set 2.941e9 B; frequencies 537.05 (double), 729.96, 1 282.81, 1 420.87 (double) Hz; largest residual 6.284e-11; Sturm 6 = 6; nnz(K_FF) 7 960 014, nnz(L) 110 872 668 by level structures, 92 953 458 by coordinates (0.838) | yes |
| B (c12) | 22 of 22; pass | 22 of 22 digests equal to `BASE`; `sa_nd_bits` 1 passed, `sa_sparse_bits` 1 passed; `baseline_hashes` 3 passed, 1 ignored (its own); `rcfd-linalg --lib` 20 passed, 1 ignored; `rcfd-fem --lib` 17 passed, 1 ignored | yes |
| B0 | as stated | `git diff 58e66d1c --stat -- crates`: the patch file only (14 lines) | yes |
| N1 | holds | bit-equal to the envelope's false, to the minimum degree's false | holds |
| N2 | holds | false | holds |
| N3 | holds | false | holds |
| N4 | holds | false | holds |

H1 took 94 s against ADR 0509's 78 s (other agents ran on the machine; no time limit is registered), at the same memory
and the same numbers.

`python scripts/fmt_check.py rcfd-linalg` (26 files) and `rcfd-fem` (386 files in 10 batches): exit 0. `cargo clippy -p
rcfd-linalg -p rcfd-fem --release --all-targets -- -D warnings`: clean (exit 0). All 107 committed `*.mutation.patch` files
under `crates/` apply to the branch head (`git apply --check`), the new one included.

**Mutations** (one `git archive` copy of 2fb3f74c made a git repository, `mutate.py` in the scratch folder, target
`target/mutation` in the copy; each log `mut_M*.log` shows the `git diff --stat` of its mutant, the `Compiling` of the
changed crate, and an empty diff after the restore; every mutant compiled; each run once with `--no-fail-fast`; the copy's
`target/mutation` deleted afterwards):

| Id | Must be caught by | Caught by (failed assertion, file line) | As registered |
| --- | --- | --- | --- |
| M1 minimum degree in the `Supernodal` arm | N1 | N1 (`sa_supernodal_modes.rs` line 109) | yes |
| M2 `PivotRule::Positive` | E1 and L5 | L5 (`sa_supernodal_complex.rs` line 345: the Sturm count refused, `CountFailed`), E1 (line 85: the count refused), also E2, E6, E7 | yes |
| M3 real parts only | L1 | L1 (line 155, residual), also L3 (line 215) | yes |
| M4 conjugated `l` | L1 | L1 (line 155) | yes |
| M5 `tau` ignored (committed) | L4 (b) | L4 (b) (line 286: the factor accepted); the patch's own command failed in the copy (exit 101); `sa_supernodal_modes` passed (E4 (a) refuses the resonance by the rounding threshold, as ADR 0509 diagnosed) | yes |
| M6 panel width by threads | L3 | L3 (line 237, values) | yes |
| M7 backward substitution skipped | L1 | L1 (line 155), also L5 | yes |
| M8 harmonic `factor` ignored | N2 | N2 (line 176) | yes |
| M9 envelope `direct` on the transformation path | N3 | N3 (line 263) | yes |
| M10 envelope arm supernodal | B (G1) | B (line 238): G1, G3, G4, G6 digests differ | yes |
| M11 `dot4` order | B (G7 or G8) | B (line 238): G7 values, D, solve and G8 digests differ | yes |

M2's catch in L5 and E1 is the failure of the eigen call itself (the `unwrap` of the result, lines 345 and 85) before the
limit assertions: the Sturm count of the indefinite shifted matrix is refused under the positive rule, the mode ADR 0509
named for M2 (the Sturm count of the indefinite `K - s M` refused) and the one its run recorded. The lead may weigh whether
a refused call counts as the check's assertion failing; this addendum counts it, as ADR 0509 did.

**Deviations.** None from the registered runs. The mutation script ran each mutant's tests once; no registered run was
repeated.

What was not run: the ignored record `f3_refusals` (rule 2, as registered).

Size (actual): done; 0; 1; 0; 80000

**Decision by the registered rule: done.** L1 to L5, E1 to E8, H1, N1 to N4, B and B0 hold in their single registered
run, with no amendment of this registration; each of M1 to M11 is caught by the check or checks it must be caught by (M2 by
both E1 and L5, M5 by L4 (b)).

### Open questions for the maintainer

None. No question of scope came up: ADR 0509's remaining questions 2 to 5 (the case-file key, the `#[ignore]` of
`f3_refusals`, a supernodal default above a size, the coordinate dissection in the eigensolvers) and its limits not
covered are outside this work, as the brief says.

## For the lead: roadmap entries

> Proposed status: done.

> ADR 0891, 2026-11-30, done: ADR 0509's checks run again on main as registered, with L4 (b) registered from the start as the catcher of mutation M5 and no amendment, no change of library or test; on the clamped Hex8 cube of 4 752 unknowns the supernodal modal frequencies are 1.5e-15 and buckling factors 1.8e-15 from the envelope's (limit 1e-9), the harmonic response 1.9e-13 at most (limit 1e-8), the transformation-path solve with a rigid set 4.1e-15 (limit 1e-10); the 104 544-unknown modal analysis completes in 94 s at a peak working set of 2.9 GB; results bit-identical for 1 and 8 threads; 22 of 22 default digests equal and baseline_hashes passes; eleven of eleven mutations caught (M5 by L4 (b), committed as a patch).
