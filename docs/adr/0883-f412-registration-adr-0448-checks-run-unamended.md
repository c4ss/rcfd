# ADR 0883: F-412 registration: ADR 0448's checks of the direct harmonic solve with the complex symmetric factorisation, run as registered with no amendment

Status: **REGISTERED 2026-11-30, written before any code of F-412 under this registration and before any run of its
checks.** Before this text nothing of this registration was written, compiled or run: the files under "What was read"
were read and the estimates below are ADR 0448's measured numbers (its Addendum 1), not measured again. Results go in the
addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f412-direct-harmonic-ldlt-unamended.md` ([the brief](briefs/f412-direct-harmonic-ldlt-unamended.md)) and
follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch
`f412-direct-harmonic-ldlt-unamended`, at the brief's commit dc65b63b (equal to `origin/main` when this was written).
Scratch folder `E:/projects/cfd/w49i-work/f412-direct-harmonic-ldlt-unamended-scratch`. This is a further registration of
roadmap item F-412; its parent is [ADR 0448](0448-f412-registration-direct-harmonic-complex-ldlt.md), whose checks it runs
again.

## The item and the lead's decision

The acceptance of F-412 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. rcfd-linalg: a random complex symmetric diagonally dominant matrix of order 200 is solved to a residual of 1e-12 relative; a real matrix gives the real factorisation's solution within 1e-13; a pivot below the registered threshold is refused with the equation. Fixed-free bar, nu = 0, loss factor 0.02, tip force: tip response F tan(k L)/(E* A k) with E* = E (1 + i eta) and k = w sqrt(rho/E*), amplitude and phase within 0.5 percent at 0.5, 1.0 and 1.5 times the first frequency. With Rayleigh damping the direct solve equals the mode superposition of F-399 with all modes within 1e-8 on a small model. Tip dashpot c on the same bar: response F/(E A k cot(k L) + i w c) within 0.5 percent, and with c = A sqrt(E rho) the amplitude is F |sin(k L)|/(E A k) (no resonance) within 0.5 percent at five frequencies. Base motion of the clamped end, undamped: tip amplitude 1/cos(k L) of the base within 0.5 percent at half the first frequency. A table of modulus against frequency reproduces the constant-modulus result when constant (1e-12). An undamped solve at a resonance is refused with the frequency; results are bit-identical for 1 and 8 threads.

Its gap: "Stress check S1 missed (2.0e-2): HarmonicResponse::stress omits the loss part. DirectHarmonic::stress was added
(7.2e-6), and refusal R8 was met only after a set-up amendment. Follow-up F-528 is open." (F-528 is since done, ADR
[0874](0874-f528-registration-adr-0543-checks-run-unamended.md).)

The lead's decision of 2026-11-29 (in the brief): ADR 0448's checks are run again on main, with S1 registered from the
start against `DirectHarmonic::stress`, the corrected R8 registered from the start, and ADR 0448's mutations each with a
registered catcher and no amendment, as ADRs 0855, 0856 and 0874 did for F-683, F-633 and F-528, on the maintainer's
standing instruction of 2026-11-26 (go with the recommended option always). ADR 0448's clauses are kept: **a1** random
complex order 200; **a2** real matrix; **a3** small pivot; **a4** loss-factor bar; **a5** Rayleigh against F-399; **a6** tip
dashpot; **a7** matched dashpot; **a8** base motion; **a9** modulus table; **a10** resonance refused; **a11** threads. Scope
ADR 0448 names as not covered is not this work's.

## What was read

AGENTS.md; the rules (version 6, in full); the brief (in full); ADR 0448 in full (the acceptance and its clauses a1 to
a11, the closed forms, the arithmetic, D1 to D3, the checks L1 to X1, the mutations M1 to M10, the decision rule, the
limits, amendment 1 (S1 at element centres), amendment 2 (R8b, S1b, S1c, M11, SW1 kept live) and Addendum 1);
[ADR 0874](0874-f528-registration-adr-0543-checks-run-unamended.md) for the form; the head and the refusal test
`r1_to_r11_refusals_f528` of `crates/rcfd-fem/tests/sa_harmonic_direct_tp.rs` (lines 1 to 30 and 730 to 858; ADR 0543 D7
copies ADR 0448 amendment 2's rows R1 to R11 there, with R8b and with R9 superseded by R9'); the head and the assertion of
`crates/rcfd-fem/tests/sa_harmonic_direct_tp_default_bits.rs` (B0 of ADR 0543: the digests of ADR 0448's plain path); the
test files on main `crates/rcfd-fem/tests/sa_harmonic_direct.rs` (838 lines) and `crates/rcfd-linalg/tests/sa_cskyline.rs`
(295 lines) in full; the X1 tests of `crates/rcfd-fem/tests/sa_scaffold.rs` (the names and `#[ignore]` lines; the live copy
at line 3710 with the rows `harmonic_direct` and `cskyline` at lines 3717 and 3739); `crates/rcfd-linalg/src/cskyline.rs`
(the dot product `cdot4`, lines 268 to 287; `factor_with`, lines 389 to 496; `solve_into`, lines 532 to 557);
`crates/rcfd-fem/src/harmonic_direct.rs` at the mutation sites (`ModulusTable::at`, lines 136 to 152; `coefficients`,
lines 1119 to 1148; `value`, lines 1150 to 1173; `stress`, lines 1194 to 1229; `solve`, lines 1302 to 1420); the
[tolerance table](../process/tolerances.md); `verify_patch` of `scripts/push_main.py`; the list of committed
`*.mutation.patch` files (none beside `sa_harmonic_direct.rs` or `sa_cskyline.rs`); the roadmap entry of F-412 (by a
script).

No arithmetic was done for this registration beyond the margins of the check table (limit over ADR 0448's measured
number, or for a control its measured number over its limit).

## Design

No design of its own. The design is ADR 0448 D1 to D3 and its amendments; the code is the library on main and the test
files on main, none changed. No new test is written: every clause of the acceptance has a test on main (the table gives
the assertion of each). The rows ADR 0448 added or corrected by amendment are registered here from the start, each with
the test on main that carries it:

- **S1** is registered against `DirectHarmonic::stress` at the element centres, which is ADR 0448's S1b
  (`s1b_s1c_stress_with_the_loss_part`, line 807), with S1c (line 812). The ignored record
  `s1_sw1_stress_and_sweep_known_miss` (line 297; `HarmonicResponse::stress`) is not run (rule 2 holds it).
- **R8** is registered as ADR 0448's R8b (`Constraint::displacement("xmax", 0, 1e-3)`), together with R1 to R7, R10, R11,
  in `r1_to_r11_refusals_f528` of `sa_harmonic_direct_tp.rs` (line 735), the live copy on main of ADR 0448's refusals.
- **R9** of ADR 0448 (an elastic support refused as the transformation path) no longer describes main: ADR 0543 (F-528)
  made the direct solve take elastic supports, and R9 is superseded there by R9' (the sprung bar accepted and finite, line
  829). R9' is registered in its place; ADR 0448's R9 is a refusal of scope that F-528 removed, not a clause of F-412's
  acceptance.
- **SW1** is `sw1_sweep_bit_equal` (line 821).
- **X1** is the live copy `x1_modules_and_pending_after_f415_f420_f422_f416_f417_f432_f423_f424_f410_f411_f428_f427_f425_f429`
  of `sa_scaffold.rs` (line 3710), whose rows for `harmonic_direct` and `cskyline` expect `landed`.
- The two ignored records `r1_to_r11_refusals` (line 537) and `r1_to_r11_refusals_amended` (line 660) are not run.

### The models (named before the run)

As the test files build them: the bar `bar()` = `bar_with(80, E)` (line 89; `hex_box([0;3], [1, 0.04, 0.04], [80, 1, 1])`,
steel `E = 2e11`, `rho = 7850`, `nu = 0`, `y, z` held on `all`, `x` held on `xmin`), tip force 1 N as 0.25 N on each `xmax`
node (`tip_load`, line 103), tip quantity at the first `xmax` node; the 10-element bar `bar_with(10, E)` of H8 and the
refusals; the cantilever `cantilever()` (line 334; `[0.6, 0.1, 0.1]`, `[6, 2, 2]`, `nu = 0.3`) with `cantilever_load` (line
344); the reference `chain_tip` (line 139, complex Thomas algorithm on the 1-D chain); the random matrix `random_dominant`
of `sa_cskyline.rs` (line 84, seed `0xF412_0448`) and the Laplacian `laplacian(6)` (line 114).

## Checks

The registered run is made once, in the worktree, with `CARGO_TARGET_DIR` set to the scratch folder's `target`, at the
commit that adds the mutation patch (no library or test change before it):

1. `cargo test -p rcfd-linalg --release --test sa_cskyline -- --test-threads=1 --nocapture`
2. `cargo test -p rcfd-fem --release --test sa_harmonic_direct --test sa_harmonic_direct_tp_default_bits -- --test-threads=1 --nocapture`
3. `cargo test -p rcfd-fem --release --test sa_harmonic_direct_tp r1_to_r11_refusals_f528 -- --test-threads=1 --nocapture`
4. `cargo test -p rcfd-fem --release --test sa_scaffold -- --exact x1_modules_and_pending_after_f415_f420_f422_f416_f417_f432_f423_f424_f410_f411_f428_f427_f425_f429 --nocapture`
5. `cargo test -p rcfd-fem --release --lib` and `cargo test -p rcfd-api --release --test baseline_hashes` (B1, B2).

Every limit is ADR 0448's, unchanged. Estimates are ADR 0448's measured numbers (Addendum 1; largest over the rows of a
check); margin is limit over estimate. Lines are those of the call that records the row (`sa_harmonic_direct.rs` unless
another file is named). Each row prints its number and `met` or `MISSED` before the test's one assertion, so a miss of one
row does not hide the others of its test; a non-finite number fails its row (`value <= limit` is false for NaN).

| Id | Clause | Check (test, line) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| L1 | a1 | random complex symmetric dominant, order 200: relative residual (`sa_cskyline.rs`, `l1_l5_random_complex_dominant`, line 172) | `<= 1e-12` | the acceptance of F-412 | `4.06e-16` | 2.5e3 | code verification |
| L5 | a1 | two factorisations: solution and pivots bit-equal (`sa_cskyline.rs`, line 175) | 0 bits | ADR 0448 L5; tolerance table, "Bit-identity of default output" | 0 | 1 | code verification |
| L2 | a2 | 7-point Laplacian 6^3 against `SkylineLdlt`: largest difference over largest real solution (line 197); largest imaginary part (line 198) (`sa_cskyline.rs`, `l2_real_matrix_equals_real_factor`) | `<= 1e-13`; `== 0` | the acceptance of F-412; ADR 0448 L2 | 0; 0 | unbounded | code verification |
| L3 | a3 | `[[i, 1], [1, -i]]` and `[[1, 0, 1], [0, 2i, 0], [1, 0, 1]]` (natural order) refused `Pivot` at row 1 and row 2, the message naming the row (`sa_cskyline.rs`, lines 217, 227) | refused, rows as stated | the acceptance of F-412 | as stated | 1 | code verification |
| L3n | a3 control | `[[i, 1], [1, -i + 1e-6]]` accepted, residual (`sa_cskyline.rs`, line 237) | `<= 1e-10` | ADR 0448 L3n; tolerance table, "Linear and eigenvalue solver residual" | 0 | unbounded | code verification |
| L3t | a3 | `[[1, 0.9], [0.9, 1]]`: `tau = 0.2` refused at row 1, `tau = 0.05` accepted (`sa_cskyline.rs`, line 252) | as stated | ADR 0448 L3t | as stated | 1 | code verification |
| L4 | a1 | non-finite entry refused `NonFinite (0, 1)`, Hermitian refused `Unsymmetric (0, 1)`, unsorted CSR refused `Malformed` (`sa_cskyline.rs`, lines 268, 283, 289) | as stated | ADR 0448 L4 | as stated | 1 | code verification |
| H1a..c | a4 | loss factor 0.02, 0.5, 1.0, 1.5 `w1`: tip amplitude error against `F tan(k* L)/(E* A k*)` (`h1_h2_h7_loss_factor_bar`, line 227) | `<= 5e-3` | the acceptance of F-412 | `2.06e-4` (`3.88e-5` at 1.0) | 24 | code verification |
| H1d..f | a4 | same: phase error over the modulus of the exact phase (line 228) | `<= 5e-3` | the acceptance of F-412 | `1.03e-3` | 4.9 | code verification |
| H1g..i | a4 | same: relative complex error (line 233) | `<= 5e-3` | the acceptance of F-412 | `1.61e-3` | 3.1 | code verification |
| H2 | a4, a6, a7, a8 (set-up) | every bar response of H1, H4, H5, H6 against the 1-D chain (11 cases; lines 236, 408, 431, 450) | `<= 1e-8` | ADR 0448 H2; tolerance table, "Same discrete problem by two routes" | `1.31e-11` | 760 | code verification |
| H3 | a5 | cantilever, Rayleigh `0.02 w_1`, `0.02/w_1`: direct against `HarmonicSolver` with all 162 modes, no static correction, 0.5, 1.0, 1.7, 2.5, 4.0 `w_1` (`h3_rayleigh_against_mode_superposition`, line 385) | `<= 1e-8` | the acceptance of F-412 | `2.60e-10` | 38 | code verification |
| H4a..c | a6 | undamped bar, tip dashpot `0.1 A sqrt(E rho)`, 0.5, 1.0, 1.5 `w1`: relative complex error against `F/(E A k cot(kL) + i w c)` (`h4_h5_h6_dashpots_and_base`, line 407) | `<= 5e-3` | the acceptance of F-412 | `2.52e-4` | 20 | code verification |
| H5a..e | a7 | `c = A sqrt(E rho)`, 0.5, 1.0, 1.5, 2.5, 3.0 `w1`: amplitude error against `F abs(sin kL)/(E A k)` (line 421) | `<= 5e-3` | the acceptance of F-412 | `3.44e-4` | 15 | code verification |
| H6 | a8 | undamped bar, base motion 1 m on `xmin` component 0, no load, 0.5 `w1`: tip amplitude error against `1/cos(pi/4)` (line 445) | `<= 5e-3` | the acceptance of F-412 | `3.15e-6` | 1.6e3 | code verification |
| H7 | a9 | `Table([(0, E, 0.02), (1e5 Hz, E, 0.02)])` against `Constant(0.02)`, 0.5, 1.0, 1.5 `w1`: largest difference over largest amplitude (line 250) | `<= 1e-12` | the acceptance of F-412 | 0 | unbounded | code verification |
| H7b | a9 | table `[(0, E, 0), (2 f_q, 2 E, 0.04)]` at `f_q = 0.5 f1` against a bar of `1.5 E` with `Constant(0.02)` (`h7b_table_interpolation`, line 286) | `<= 1e-10` | ADR 0448 H7b; tolerance table, "Same discrete problem by two routes" | `9.2e-14` | 1.1e3 | code verification |
| H8 | a10 | undamped 10-element bar at `w = sqrt(lambda_1)` of all modes: refused, key `"frequency"`, message containing `{w:e}` (`h8_undamped_resonance_refused`, line 468) | refused, as stated | the acceptance of F-412 | refused | 1 | code verification |
| H8n | a10 control | same at `1.001 sqrt(lambda_1)`: accepted, finite (lines 475 to 481) | accepted | ADR 0448 H8n | accepted | 1 | code verification |
| H9 | a11 | H1 (1.0 `w1`), H3 (1.0 `w_1`), H4 (1.0 `w1`), H6 with 1 and 8 assembly threads: bits (`h9_threads_bit_identical`, line 529) | 0 bits differ | the acceptance of F-412; tolerance table, "Bit-identity of default output" | 0 | 1 | code verification |
| S1 | extension (stress) | H1 at 0.5 `w1`: `DirectHarmonic::stress` `sigma_xx` at each integration point against `F cos(k* x_c)/(A cos(k* L))` at its element centre, largest difference over largest exact (`s1b_s1c_stress_with_the_loss_part`, line 807; ADR 0448 S1b) | `<= 1e-3` | ADR 0448 S1 (amendment 1, limit unchanged); tolerance table, "Agreement with a closed form" | `7.17e-6` | 140 | code verification |
| S1c | extension (stress) | without a loss factor `DirectHarmonic::stress` equals `HarmonicResponse::stress`, every component (line 812) | equal | ADR 0448 S1c | equal | 1 | code verification |
| SW1 | extension | `sweep` over H1's three frequencies bit-equal to `response` at each (`sw1_sweep_bit_equal`, line 836) | 0 bits | ADR 0448 SW1 | 0 | 1 | code verification |
| R1..R11 | refusals | `sa_harmonic_direct_tp.rs`, `r1_to_r11_refusals_f528` (lines 739 to 853): R1 loss factor `-0.1` (`"loss factor"`, `'all'`); R2 a set without material (`"loss factor"`, `nosuch`); R3 table not ascending, R4 frequency outside the table (`"modulus table"`, the frequency); R5 dashpot on a missing node, R6 negative `c` (`"dashpot"`, `dashpot 0`); R7 base motion on a free equation (`"base motion"`, node and component); R8 (ADR 0448's R8b) `Constraint::displacement("xmax", 0, 1e-3)` (`"constraint"`, `prescribed value`); R9' the sprung bar accepted and finite; R10 negative and non-finite `w` (`"frequency"`); R11 load of length 3 (`"harmonic load"`, `length 3`) | as stated | ADR 0448 R1..R11 and amendment 2; ADR 0543 D7 (R9') | as stated | 1 | code verification |
| X1 | D3 | the live X1 of `sa_scaffold.rs` (line 3710) passes, rows `harmonic_direct` and `cskyline` `landed` | passes | ADR 0448 D3 | passes | 1 | code verification |
| B0 | defaults | `sa_harmonic_direct_tp_default_bits.rs`, `b0_default_bits_of_the_base` (assertion line 226): the 9 digests of ADR 0448's plain path (bar with constant loss, bar with a table, two-material bar, cantilever with Rayleigh and dashpots, its stress, base motion, viscoelastic bar, supernodal factor, refusal message) | 0 digests differ | rule 3; tolerance table, "Bit-identity of default output" | 0 | 1 | unchanged default output |
| B1 | defaults | `cargo test -p rcfd-api --release --test baseline_hashes` | pass | rule 3; tolerance table, "Bit-identity of default output" | pass | 1 | unchanged default output |
| B2 | defaults | `cargo test -p rcfd-fem --release --lib` | pass | rule 7 | pass | 1 | unchanged default output |
| B3 | defaults | `git diff dc65b63b --stat -- crates` lists only the committed patch `crates/rcfd-fem/tests/sa_harmonic_direct.mutation.patch` | as stated | rule 3 | as stated | 1 | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case.

Beside these, by rule 7: `python scripts/fmt_check.py rcfd-fem` and `cargo clippy -p rcfd-fem --release --all-targets --
-D warnings` (the crate whose `tests/` gets the patch file; no source of it changes), `cargo test -p rcfd-cli --release
--test docs_site` (this ADR is under `docs/`), `python scripts/roadmap_proposals.py check` on the proposal file, and
`python scripts/process_report.py --check`. Each is made once; an output already shown is not made again.

## Negative controls and planned mutations

Controls: L3n and H8n above (a near-singular matrix and a near-resonant frequency accepted, so that the refusals L3 and
H8 are not vacuous); S1c (the stress coefficient is exactly 1 without damping).

The mutations are ADR 0448's eleven (M1 to M10 and amendment 2's M11), written now against the source on main (line
numbers of dc65b63b). The catchers are the registered rows that must fail; ADR 0448 Addendum 1 found that H6 cannot see
M6 (the sign of the free response flips, its amplitude does not), so H6 is not named for M6, and H2 is.

| Id | Mutation (site) | Must be caught by (at least one) |
|---|---|---|
| M1 | the factor's update sum conjugates `l_jk`: `cskyline.rs` line 457 `cdot4(&row[..], lj)` with `lj` replaced by its conjugates | L1, H1, H3 |
| M2 | the pivot test removed: `cskyline.rs` line 478, the condition `di.abs() <= theta` dropped (only a non-finite pivot refused) | L3, H8 |
| M3 | the solve's diagonal step multiplies by `d`: `cskyline.rs` line 544 `*yi /= *di` -> `*yi *= *di` | L1, L2, L3n, H1 |
| M4 | loss term `K (1 - i eta)`: `harmonic_direct.rs` line 1126 `C64::new(1.0, *eta)` -> `C64::new(1.0, -*eta)` | H1d..i, H2 |
| M5 | dashpot term `i c` without `w`: line 1170 `omega * e.cd` -> `e.cd` | H4, H5, H2 |
| M6 (committed, rule 16) | base right-hand side `+ A_FP G`: line 1364 `b -= ...` -> `b += ...` | H2 |
| M7 | Rayleigh term times `w^2`: line 1167 `omega * (alpha ...)` -> `w2 * (alpha ...)` | H3 |
| M8 | table interpolation takes the lower point: line 150 `v[k] + t * (v[k + 1] - v[k])` -> `v[k]` | H7b |
| M9 | resonance threshold not passed: line 1371 `if damped { 0.0 } else { self.resonance_pivot }` -> `0.0` | H8 |
| M10 | loss factor on the mass too: line 1166 `C64::from_real(-w2 * self.mass[p])` -> `coef[0].scale(-w2 * self.mass[p])` | H1, H2 |
| M11 | stress coefficient conjugated: line 1223 `* k` -> `* k.conj()` | S1 |

M6 is committed as `crates/rcfd-fem/tests/sa_harmonic_direct.mutation.patch` (made with `git diff`), first line
`# expect-fail: cargo test --release -p rcfd-fem --target-dir target/mutation --test sa_harmonic_direct
h4_h5_h6_dashpots_and_base`. It is the mutation that only one registered row (H2) sees; committing it keeps the push script
watching that the chain comparison of the base bar still sees it.

The mutations are applied by a script, one at a time, to a single `git archive` copy of the branch head (after the patch
commit) in the scratch folder, the source restored before the next, all built in the copy's `target/mutation` (separate
from the worktree's target, so no mutant binary meets an unpatched run). For M1 to M3, `sa_cskyline` and
`sa_harmonic_direct` are run; for M4 to M11, `sa_harmonic_direct`; each once with `--no-fail-fast -- --test-threads=1
--nocapture`, and the rows that print `MISSED` are recorded. A mutant that does not compile is not a run and is reported
as such. M6 is applied in the copy by `git apply` of the committed patch, and its first line's command is run there as
well. Separately, every committed `crates/*/tests/*.mutation.patch` is checked to still apply to the branch head (`git
apply --check`).

## Size

Size (agent): done; 0; 0; 0; 140000

(Expected done: the library and the test files are those of ADR 0448's run with its amendments and ADR 0543's copy of
the refusals, which met every row; no amendment is expected. No further registration. No heavy run: ordinary release
tests, the largest a dense eigensolution of order 162; the mutation builds rebuild `rcfd-linalg` and `rcfd-fem` in one
copy. No question for the maintainer expected. Bytes to read: the brief's 48396 plus the three test files, the sites of
the two sources and ADR 0874.)

## Decision rule

- **done** for F-412: every clause (a1 to a11: every row L1 to X1 and B0 to B3, with the controls L3n, H8n, S1c) holds
  in its registered run, with no amendment of this registration; the defaults are bit-identical (B0 to B3, H9, SW1, L2,
  L5); and each of M1 to M11 is caught by at least one of the rows it must be caught by.
- **partial**: otherwise: a row or control missed (recorded as a miss with its number and cause; by rule 2 it would be
  held as a `*_known_miss` record with its limit intact, which needs an amendment, and the item stays partial), a row met
  only after an amendment, a row not run, or a mutation not caught by a row it must be caught by.
- **todo**: the test files could not be run.

## What is not covered

- What ADR 0448 lists under "Limits (what is not covered)", less what F-528 (ADR 0543, ADR 0874) has since added: the
  transformation path and pre-stress are F-528's and are not checked here beyond R9'; non-zero static prescribed values,
  a table for non-isotropic materials, a frequency-dependent dashpot and pivoting stay out.
- ADR 0448's ignored records in `sa_harmonic_direct.rs` (lines 297, 537, 660) and the retired X1 copies of `sa_scaffold.rs`
  are not run, as rule 2 holds them.

## Addendum 1: results (2026-11-30)

Commits: the registration 29da7e57 (alone); the committed mutation M6, 307f81ae (the patch file only); this addendum with
the proposal file. No library or test file changed, and nothing was amended. The registered run, made once, at 307f81ae
(log `f412-direct-harmonic-ldlt-unamended-scratch/run1.log`): `sa_cskyline` 4 passed; `sa_harmonic_direct` 8 passed, 3
ignored (ADR 0448's records, not run); `sa_harmonic_direct_tp_default_bits` 1 passed; `sa_harmonic_direct_tp`
`r1_to_r11_refusals_f528` 1 passed; the live X1 of `sa_scaffold` 1 passed; `rcfd-fem --lib` 17 passed, 1 ignored (its
own); `baseline_hashes` 3 passed, 1 ignored (its own). Every number below is the one that run printed; each equals ADR
0448's Addendum 1 to its printed digits.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| L1 | `<= 1e-12` | `4.06e-16` (2240 stored entries) | yes |
| L5 | 0 bits | solution and pivots bit-equal | yes |
| L2 | `<= 1e-13`; `== 0` | 0; 0 | yes |
| L3 | refused at rows 1 and 2 | `Pivot` row 1 (pivot 0, threshold `8.9e-16`), row 2 (pivot 0, threshold `1.3e-15`), each message naming the row | yes |
| L3n | `<= 1e-10` | 0 | yes |
| L3t | as stated | `tau = 0.2` refused at row 1, `tau = 0.05` accepted | yes |
| L4 | as stated | `NonFinite (0, 1)`, `Unsymmetric (0, 1)`, `Malformed` | yes |
| H1a..c | `<= 5e-3` | `2.29e-6`, `3.88e-5`, `2.06e-4` | yes |
| H1d..f | `<= 5e-3` | `4.23e-6`, `1.03e-3`, `1.87e-6` | yes |
| H1g..i | `<= 5e-3` | `2.29e-6`, `1.61e-3`, `2.06e-4` | yes |
| H2 (11 cases) | `<= 1e-8` | `5.6e-14` to `1.31e-11` | yes |
| H3 (162 modes) | `<= 1e-8` | `1.45e-11`, `2.60e-10`, `6.0e-12`, `2.87e-12`, `1.12e-12` | yes |
| H4a..c | `<= 5e-3` | `2.28e-6`, `2.52e-4`, `2.05e-4` | yes |
| H5a..e | `<= 5e-3` | `1.15e-6`, `3.2e-10`, `1.03e-4`, `3.44e-4`, `2.3e-7` | yes |
| H6 | `<= 5e-3` | `3.15e-6` | yes |
| H7 | `<= 1e-12` | 0, 0, 0 | yes |
| H7b | `<= 1e-10` | `9.25e-14` | yes |
| H8 | refused, key, `{w:e}` | refused, key `frequency`, `omega 7.936818423772328e3 rad/s`, relative pivot `7.9e-15` | yes |
| H8n | accepted | accepted, finite (tip `1.27e-6` m) | yes |
| H9 | 0 bits differ | 0 (H1, H3, H4, H6) | yes |
| S1 (`DirectHarmonic::stress`) | `<= 1e-3` | `7.17e-6` | yes |
| S1c | equal | equal | yes |
| SW1 | 0 bits | 0 | yes |
| R1..R11 | as stated | every row as stated; R8 refused with key `constraint`, `prescribed value 1e-3 at node 10 component 0`; R9' accepted and finite | yes |
| X1 | passes | passes | yes |
| B0 | 0 digests differ | 0 of 9 differ | yes |
| B1 | pass | 3 passed, 1 ignored (its own) | yes |
| B2 | pass | 17 passed, 1 ignored (its own) | yes |
| B3 | as stated | `git diff dc65b63b --stat -- crates`: the patch file only (14 lines) | yes |

`python scripts/fmt_check.py rcfd-fem`: 385 target files in 10 batches, exit 0. `cargo clippy -p rcfd-fem --release
--all-targets -- -D warnings`: clean. All 98 committed `crates/*/tests/*.mutation.patch` files apply to 307f81ae (`git
apply --check`).

**Mutations** (one `git archive` copy of 307f81ae, `mutate.py`, target `target/mutation` in the copy; every mutant
compiled, at least one `Compiling rcfd-` line in each log; `mut_M*.log` in the scratch folder; each run once with
`--no-fail-fast`):

| Id | Must be caught by | Caught by (rows that printed `MISSED`) | As registered |
| --- | --- | --- | --- |
| M1 conjugated update | L1, H1, H3 | L1, H1, H2, H3, H4, H5, S1 | yes |
| M2 pivot test removed | L3, H8 | L3 (both), L3t, H8 | yes |
| M3 diagonal multiplies | L1, L2, L3n, H1 | L1, L2, L3n, H1, H2, H3, H4, H5, H6, S1 | yes |
| M4 `K (1 - i eta)` | H1d..i, H2 | H1d..i, H2, H7, H7b, S1 | yes |
| M5 dashpot without `w` | H4, H5, H2 | H2, H4, H5 | yes |
| M6 base right-hand side sign | H2 | H2 (base bar) alone; also by the committed patch's own command in the copy (exit 101) | yes |
| M7 Rayleigh times `w^2` | H3 | H3 | yes |
| M8 table takes the lower point | H7b | H7b | yes |
| M9 resonance threshold 0 | H8 | H8 | yes |
| M10 loss factor on the mass | H1, H2 | H1 (phase, complex, H1b), H2, H7b, S1 | yes |
| M11 stress coefficient conjugated | S1 | S1 | yes |

**Deviations.** None: no amendment, no limit changed, no test edited, ignored or run again. `cargo test -p rcfd-cli
--release --test docs_site`, `python scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check` are
run after this addendum is committed, and their results are in the report to the lead (an ADR is not edited after its
commit).

What was not run: ADR 0448's three ignored records in `sa_harmonic_direct.rs` and the retired X1 copies (rule 2, as
registered).

Size (actual): done; 0; 0; 0; 150000

**Decision by the registered rule: done.** Every row L1 to X1 and B0 to B3, with the controls L3n, H8n and S1c, holds in
the one registered run, with no amendment of this registration; the defaults are bit-identical (B0 to B3, H9, SW1, L2,
L5); each of M1 to M11 is caught by a row it had to be caught by. S1 met against `DirectHarmonic::stress` (`7.17e-6`,
limit `1e-3`) and R8 met as registered from the start.

### Open questions for the maintainer

None. No question of scope came up: the transformation path and pre-stress are F-528's (done, ADR 0874), and the other
limits of ADR 0448 stay out of scope as the brief says.

## For the lead: roadmap entries

> Proposed status: done.

> ADR 0883, 2026-11-30, done: ADR 0448's checks run again on main as registered, with S1 against DirectHarmonic::stress and the corrected R8 registered from the start, no amendment and no change of library or test; random complex order 200 residual 4.06e-16 (limit 1e-12), real Laplacian bit-equal to the real factor, zero pivots refused at rows 1 and 2; loss-factor bar tip within 2.06e-4 amplitude and 1.61e-3 complex (limit 5e-3); Rayleigh direct against F-399 with all 162 modes within 2.60e-10 (limit 1e-8); dashpots within 3.44e-4, base motion within 3.15e-6; constant table bit-equal; resonance refused with omega; threads bit-identical; stress 7.17e-6 (limit 1e-3); defaults bit-identical (B0 9 digests, baseline_hashes pass); eleven of eleven mutations caught (M6 by H2, committed as a patch).
