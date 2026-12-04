# ADR 0975: F-653 registration: ADR 0580's checks run again on main, with the pair residual as the normwise backward error of F-664

Status: **REGISTERED 2026-12-01, written before any code of F-653 under this registration and before any run of its
checks.** Before this text nothing of this registration was written, compiled or run: the files under "What was read" were
read, and the numbers below are taken from the addenda of ADR 0580 and ADR 0587, not measured again. Results go in the
addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f653-beck-flutter-unamended.md` ([the brief](briefs/f653-beck-flutter-unamended.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f653-beck-flutter-unamended`, at
the brief's commit 07831470. Scratch folder `E:/projects/cfd/w49i-work/f653-beck-flutter-unamended-scratch`. This is a
further registration of roadmap item F-653 under rule 13; its parent is
[ADR 0580](0580-f653-registration-flutter-of-follower-loads-the-unsymmetric-eigenproblem.md), whose checks it runs again,
and the measure of the pair residual is that of [ADR 0587](0587-f664-registration-backward-error-residual-of-the-pencil-eigensolver.md)
(F-664).

Size (agent): done; 0; 0; 0; 170000

## The item and the lead's decision

The acceptance of F-653 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. tangent_modes and the buckling path take the full (unsymmetric) load stiffness as an option and return complex eigenvalues; Beck's column (a cantilever under a tangential follower tip force) has its flutter load 20.05 E I/L^2 within 1 percent (the coefficient to be checked against a reference held in docs/reference-data.md before registration; cited from memory); the symmetric paths keep their bits.

Its gap: "The registered pair residual limit 1e-8 was missed (measured 2.0e-8 and 7.3e-6), though later normwise backward
errors are at most 3.8e-14 and 4.1e-13 (F-664). The flutter load is within 1.87e-3, inside its limit. Done is not stated;
the miss is kept as known-miss records."

The lead's decision of 2026-11-30 (in the brief): ADR 0580's checks are run again on main, registered from the start, the
pair residual (ADR 0580 F3 and F8) measured as the normwise backward error of F-664 with ADR 0580's limit `1e-8`, the other
checks and the mutations as ADR 0580 registered them, limits unchanged, ADR 0580's known-miss records left ignored and
unedited, no library change and no amendment, as ADRs 0855, 0856 and 0874 did for F-683, F-633 and F-528, on the
maintainer's standing instruction of 2026-11-26 (go with the recommended option always). ADR 0580's clauses are kept:
**a0** every limit registered; **a1** `tangent_modes` takes the full load stiffness as an option and returns complex
eigenvalues (`follower::tangent_modes_full`); **a2** the buckling path likewise (`follower::buckling_factors_full`); **a3**
Beck's column has its flutter load within 1 percent of the coefficient, checked against the derived `20.0509536` held in
[the reference-data page](../reference-data.md) (section "F-653 flutter of follower loads, Beck's column (ADR 0580)");
**a4** the symmetric paths keep their bits. Scope that ADR 0580 names as not covered (no flutter-search API, the scaled
linear state, the solver's limits, shells and Beam2, no case-file key) is not this work's.

## What was read

AGENTS.md; the rules (version 6, in full); the brief (in full); ADR 0580 in full (the acceptance, readings, arithmetic 1 to
5, D1 to D7, the check table, the mutations MU1 to MU6, the decision rule, amendments 1 and 2, Addendum 1); ADR 0587 in full
(arithmetic 1 to 5, D1 to D5, B1 to B4, K4 to K7, Addendum 1); [ADR 0972](0972-f573-registration-adr-0487-checks-run-unamended.md)
for the form; the F-653 entry of `docs/roadmap.json` (by a script); the tests `crates/rcfd-fem/tests/sa_f653.rs` (whole),
`crates/rcfd-fem/tests/sa_f664.rs` (whole), `crates/rcfd-fem/tests/f664_beck/mod.rs` (whole), the head and assertions of
`sa_f653_default_bits.rs` and `crates/rcfd-linalg/tests/sa_eigen_pencil_f653.rs`; in
`crates/rcfd-linalg/src/eigen_pencil.rs` the struct `PencilEigen`, `frobenius`, `nearest_pencil_eigenpairs` and `finish`
(lines 150 to 465); in `crates/rcfd-fem/src/follower.rs` `ComplexModes`, `ComplexBuckling`, `tangent_modes_full` (the
`add_full` call, line 854) and `buckling_factors_full` (lines 905 to 987); ADR 0580's scratch script
`w49i-work/f653-scratch/mutate.py` (the six search texts); `verify_patch` of `scripts/push_main.py`;
[the tolerance table](../process/tolerances.md); the list of committed `*.mutation.patch` files (none for `sa_f653*`,
`sa_f664*` or `sa_eigen_pencil_f6*`).

No arithmetic was done for this registration beyond the margins of the check table (limit over the measured number of ADR
0580 or 0587).

## The measure of the pair residual

F3 and F8 read the field `backward_errors` of `follower::ComplexModes` (`crates/rcfd-fem/src/follower.rs`, line 741, set at
line 892 in `tangent_modes_full`) and `follower::ComplexBuckling` (line 768, set at line 981 in `buckling_factors_full`).
Both copy `rcfd_linalg::eigen_pencil::PencilEigen::backward_errors` (`eigen_pencil.rs` line 165), computed by
`nearest_pencil_eigenpairs` in its private function `finish` (lines 413, 447 and 448):
`eta = norm(A x - lambda B x) / ((normF(A) + abs(lambda) normF(B)) norm(x))`, Frobenius norms of the stored reduced
matrices (`frobenius`, lines 291 to 299), 2-norms of the vectors, the normwise backward error of F-664 (ADR 0587 D1,
arithmetic 1). The limit is ADR 0580's `1e-8`, unchanged.

## Main's code at the checks' paths against what ADR 0580 measured

ADR 0580 made its registered run at 70d27737 and its mutations and the release tests after amendment 2 at 7f496190; between
the two, `follower.rs` and `eigen_pencil.rs` differ by `rustfmt` line breaks only. On main (07831470), by `git diff
7f496190`:

1. `crates/rcfd-linalg/src/eigen_pencil.rs`: the additions of F-664 only (ADR 0587 D1): module and function documentation,
   the field `backward_errors`, the function `frobenius`, and in `finish` the norms (line 413), `eta` after the residual
   (lines 447, 448) and its collection (line 463); a fifth tuple element. No line of the Arnoldi loop, the convergence
   test, or the computation of `values`, `vectors`, `residuals`, `estimates` and `steps` changed (ADR 0587 N5 recorded their
   bits).
2. `crates/rcfd-fem/src/follower.rs`: the bodies of `tangent_modes_full` and `buckling_factors_full` are unchanged except the
   line `backward_errors: eig.backward_errors` in each (ADR 0587 D2); one import line differs; new functions of ADRs 0589,
   0590, 0596, 0600 were added beside them. `FollowerPressure` (`add`, `add_full`, `load_stiffness`, `symmetric_negative`)
   is unchanged in its bodies (ADR 0972 found the same for its paths).
3. `skyline_lu.rs`, `eigen_general.rs`, `complex.rs` (rcfd-linalg) and `geometric.rs`, `mass.rs`, `constraint.rs`,
   `modal.rs`, `hex20.rs` (rcfd-fem) are unchanged since 7f496190. Changed since, on the checks' paths: `nonlinear.rs`
   (1161 lines in, opt-in features of later items; `tangent` builds `K_T` of F1 to F5), `matrix.rs` (ADR 0943 D2b: the row
   sort of `LduMatrix::to_csr` and a serial option of `matmul`), `assemble.rs` (19 lines added), `buckling.rs` (a
   constructor `from_parts` added), `model.rs`, `mpc.rs`, `loads.rs`. These differences are why the run is made, not a reason
   to change any limit; N1 and the existing default-bit records guard the symmetric paths.
4. The test files `sa_f653.rs`, `sa_f653_default_bits.rs` (rcfd-fem) and `sa_eigen_pencil_f653.rs` (rcfd-linalg) are
   unchanged since 7f496190.

## Design

No design of its own. The design is ADR 0580 D1 to D7; the library is main's, unchanged. The existing tests are run as they
are on main; ADR 0580's ignored records `f1_f2_f3_beck_flutter_known_miss` and `f6_f7_f8_buckling_known_miss` are not run and
not edited.

**The one new test (F3 and F8 as backward errors).** F3 and F8 have no test on main with ADR 0580's limit and the backward
error (ADR 0587's B1 and B2 check the same pairs against `2e-10`, F-664's limit, a different row). So they are written in a
new file, `crates/rcfd-fem/tests/sa_f653_backward_f975.rs` (header naming ADR 0975 and F-653), after this commit and before
any run, one test `f3_f8_pair_backward_error`:

- The Beck model, the state and the bisection of ADR 0580 D5 from the module `crates/rcfd-fem/tests/f664_beck/mod.rs` (ADR
  0587's copy of `sa_f653.rs` lines 75 to 157, used as it is, not edited): `tangent_modes_full` with the follower pressure,
  `ModalOptions::new(6)`, at `p = 16`, `24` and 30 midpoints. **F3n**: the bisection gives 32 evaluations (the bracket of F1e
  holds and 30 halvings are made, so the evaluations are those of F1) and every evaluation has as many backward errors as
  eigenvalues. **F3**: the largest `backward_errors` over every pair of every evaluation, `<= 1e-8`. Recorded beside it:
  the largest registered relative residual (`residuals`) of the same pairs and the final bracket's midpoint.
- **F8**: `buckling_factors_full` on the dead-load model with its pre-stress, no pressure, 2 factors (F6), and with the
  follower pressure on `xmax` of the dead model, 4 factors (F7), as `sa_f653.rs` lines 291 to 308; lengths equal; the largest
  `backward_errors` of the six pairs `<= 1e-8`. Recorded: the largest relative residual of the same pairs.
- Each row prints its number and `met` or `MISSED` before the test's single assertion.

## Checks

The registered run is, once, in the worktree with `CARGO_TARGET_DIR` set to the scratch folder's `target`:

1. `cargo test -p rcfd-fem --release --test sa_f653 --test sa_f653_default_bits --test sa_f653_backward_f975 --test sa_follower_default_bits --test sa_shell_follower_default_bits --test sa_f572_default_bits -- --test-threads=1 --nocapture`
2. `cargo test -p rcfd-linalg --release --test sa_eigen_pencil_f653 -- --test-threads=1 --nocapture`

(ignored tests not included), then once each `cargo test -p rcfd-fem --release --lib` and `cargo test -p rcfd-api --release
--test baseline_hashes`.

Every limit is ADR 0580's, unchanged. Estimates are the measured numbers of ADR 0580 Addendum 1, and for F3 and F8 those of
ADR 0587 Addendum 1 (B1 and B2, the same pairs). Margins are limit over estimate. "Line" is the line of the call that records
the row in `crates/rcfd-fem/tests/sa_f653.rs` unless another file is named; each row of that file fails its test through the
assertion of line 54.

| Id | Clause | Check (test, line) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| F1 | a3 | Beck's column by `tangent_modes_full` and bisection: abs(p_meas/20.0509536 - 1) (`f1_f2_beck_flutter`, line 160) | `<= 1e-2` | the acceptance of F-653 (1 percent); the derived coefficient of the reference-data page | `1.87e-3` | 5.3 | solution verification |
| F1e | a3 | the bracket: flutter(16) false, flutter(24) true (line 144) | holds | ADR 0580 F1e | holds | none | solution verification |
| F2 | a3 | the coalescence: abs(Omega^2/121.34251 - 1) (line 176) | `<= 2e-2` | ADR 0580 F2 | `3.22e-3` | 6.2 | solution verification |
| F3n | a1 | the bisection of the new test gives 32 evaluations, each with one backward error per eigenvalue (`sa_f653_backward_f975.rs`, `f3_f8_pair_backward_error`) | holds | ADR 0580 F3 ("every evaluation of F1") | 32 | none | code verification |
| F3 | a1 | every returned pair of every evaluation of F1: the normwise backward error `ComplexModes::backward_errors`, largest (same test) | `<= 1e-8` | ADR 0580 F3 | `3.84e-14` (ADR 0587 B1) | 2.6e5 | code verification |
| F4 | a1 (control) | the symmetric part in the full solver at 1.01 p_cr: max abs(Im)/abs(lambda) (`f4_symmetric_part_control`, line 247); the lowest Re lambda below 0 (line 248) | `<= 1e-8`; holds | ADR 0580 F4 | `0`; `-54.64` | none; none | code verification |
| F5 | a1, a4 | no follower, p = 1: 4 eigenvalues of `tangent_modes_full` against `tangent_modes`, max abs(lambda_f/lambda_s - 1) (`f5_symmetric_tangent`, line 282); max abs(Im)/abs(lambda) (line 283); four returned (line 281) | `<= 1e-8`; `<= 1e-8`; holds | ADR 0580 F5; tolerance table, "Same discrete problem by two routes" | `1.28e-9`; `0` | 7.8; none | code verification |
| F6 | a2, a4 | dead load: 2 factors of `buckling_factors_full` against `buckling::factors`, relative (`f6_f7_buckling`, line 302); abs(Im)/abs(mu) (line 303); two returned (line 301) | `<= 1e-8`; `<= 1e-8`; holds | ADR 0580 F6; tolerance table, "Same discrete problem by two routes" | `2.55e-10`; `0` | 39; none | code verification |
| F6r | record | 20 mu_1/(pi^2/4) - 1 (line 304) | recorded | ADR 0580 F6r | `-2.39e-4` | none | solution verification |
| F7 | a2 | Beck's column, `buckling_factors_full` with the follower, 4 factors: no factor real with 0 < Re mu <= 2.005 (line 323) | holds | ADR 0580 F7 | none such | none | code verification |
| F7c | a2 (control) | `follower::buckling_factors` (symmetric part): its factor in (0, 2.005] (line 330) | holds | ADR 0580 F7c | `0.49301` | none | code verification |
| F8 | a2 | the pairs of F6 (2) and F7 (4): the normwise backward error `ComplexBuckling::backward_errors`, largest (`sa_f653_backward_f975.rs`, `f3_f8_pair_backward_error`) | `<= 1e-8` | ADR 0580 F8 | `4.08e-13` (ADR 0587 B2) | 2.4e4 | code verification |
| F9 | D3, D4 | refusals: rigid-free with shift None, key "shift" (`f9_refusals`, line 383); `Shift::Auto`, key "shift" (line 399); the transformation path, key "load stiffness" (line 420) | hold | ADR 0580 F9 | hold | none | code verification |
| K1 | D1 | a pencil of known spectrum, order 120, 8 nearest 0.3: max relative eigenvalue error; residuals (`sa_eigen_pencil_f653.rs`, `k1_known_complex_spectrum`, lines 122, 123) | `<= 1e-10`; `<= 1e-10` | ADR 0580 K1; tolerance table, "Linear and eigenvalue solver residual" | `3.0e-12`; `9.3e-11` | 33; 1.08 | code verification |
| K2 | D1 | the 1-D Laplacian of order 200, 5 nearest 0, against 2 - 2 cos(k pi/201); abs(Im)/abs(lambda) (`k2_laplacian_closed_form`, lines 152, 153) | `<= 1e-10`; `<= 1e-12` | ADR 0580 K2; tolerance table, "Agreement with a closed form" | `5.0e-14`; `0` | 2.0e3; none | code verification |
| K3 | D1 | refusals: count 0 and n, sizes, NaN, singular A - sigma B (`k3_refusals`, lines 161 to 181) | hold | ADR 0580 K3 | hold | none | code verification |
| N1 | a4 | the 3 digests of e348eb34: `follower::tangent_modes`, `follower::buckling_factors`, `buckling::factors` on Beck's model (`sa_f653_default_bits.rs`, `n1_default_bits`, line 116) | exact | the acceptance of F-653 (the symmetric paths keep their bits); tolerance table, "Bit-identity of default output" | equal | 1 | unchanged default output |
| N2 | a4 | the existing default-bit records named by ADR 0580: `sa_follower_default_bits`, `sa_shell_follower_default_bits`, `sa_f572_default_bits` | pass | ADR 0580 N2; rule 3 | pass | 1 | unchanged default output |
| N3 | a4 | `cargo test -p rcfd-api --release --test baseline_hashes`; `cargo test -p rcfd-fem --release --lib`; `git diff 07831470 --stat -- crates` lists only the new test file and the committed mutation patch | pass; pass; as stated | ADR 0580 N3; rule 3 (no library change) | pass | 1 | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case (Beck's coefficient is derived, ADR 0580
arithmetic 1 and 2). Not rows: ADR 0580's F3 and F8 with the relative measure (their known-miss records stay ignored and
unedited) and its diagnostic test `diag_f3_f8_backward_error`, which prints only and checks nothing; it runs in command 1
as a test of `sa_f653.rs` and its output is recorded, not judged.

Beside these, by rule 7: `python scripts/fmt_check.py rcfd-fem` and `cargo clippy -p rcfd-fem --release --all-targets --
-D warnings` (the crate whose `tests/` gets the new file; no source of it changes), both before the registered run;
`cargo test -p rcfd-cli --release --test docs_site` (this ADR is under `docs/`), `python scripts/roadmap_proposals.py
check` on the proposal file, and `python scripts/process_report.py --check`. Each is made once; an output already shown is
not made again.

## Negative controls and planned mutations

The controls are ADR 0580's and are rows above: F4 (the symmetric part of the follower gives a real spectrum and a spurious
divergence, so the complex pair of F1e is the full load stiffness's), F7c (the symmetric buckling path has a positive real
factor that F7 asks the full path not to have), K3 and F9 (refusals).

The mutations are ADR 0580's six, with the search texts of its script `mutate.py`, applied to main's files (lines of
07831470), run one at a time in one `git archive` copy of the tip in the scratch folder, with `--target-dir
target/mutation` and `--no-fail-fast`: command 2 above and `cargo test -p rcfd-fem --release --test sa_f653 --test
sa_f653_backward_f975 -- --test-threads=1 --nocapture`. Before each run `git diff --stat` in the copy (a git repository made
of the archive) must show one changed file, and the log must show the mutated crate compiled; that the mutated code is
reached is shown by the line's function being on the path of the checks named (stated per row). The file is restored after
each run.

| Id | Mutation (site) | Reached by | Must be caught by (at least one) |
|---|---|---|---|
| MU1 (committed, rule 16) | `tangent_modes_full` calls `add` in place of `add_full` (`follower.rs` line 854) | every evaluation of F1, F3, F4, F5 | F1e; F3n (2 evaluations, not 32) |
| MU2 | the pencil returns `sigma + theta` in place of `sigma + 1/theta` (`eigen_pencil.rs` line 417) | every row through `nearest_pencil_eigenpairs` | K1, K2, F5, F6 (ADR 0580 also saw F2) |
| MU3 | the pencil drops the imaginary part of the Ritz values: `let theta = values[k];` becomes `C64::from_real(values[k].re)` (line 416) | the same | F1e; F3n (ADR 0580: not K1, whose nearest eigenvalues are real) |
| MU4 | the convergence test accepts at m = count + 2 whatever the estimate: `worst <= options.tolerance` becomes `worst <= f64::INFINITY` (line 386) | the same | K1, K2, F5, F6; F3 and F8 may also catch it |
| MU5 | `buckling_factors_full` uses the symmetric part of K_p: the loop of `follower.rs` lines 940 to 942 becomes `p.symmetric_negative(&zero, 1.0, &mut extra)?;` | F7, F8 | F7 |
| MU6 | `buckling_factors_full` with B = +(K_sigma - sum K_p): `*v = -*v;` at `follower.rs` line 973 becomes `*v = 1.0 * *v;` | F6, F7, F8 | F6 |

The pair residual measured as the backward error changes no catcher ADR 0580 recorded: its six catches were by F1e, K1, K2,
F2, F5, F6 and F7, none by F3 or F8. MU6's search text `*v = -*v;` occurs twice on main (line 973 in
`buckling_factors_full`, line 1059 in a later function of ADR 0600); the mutation is made at line 973, the registered
site, and the script asserts that the replaced occurrence is inside `buckling_factors_full`.

MU1 is committed as `crates/rcfd-fem/tests/sa_f653_backward_f975.mutation.patch` (made with `git diff`), first line
`# expect-fail: cargo test --release -p rcfd-fem --target-dir target/mutation --test sa_f653_backward_f975`: the test that
must fail is the new one (F3n), which exists and runs. No patch is committed for ADR 0580 or 0587 tests, so none is reused.
Its own command is also run once in the mutation copy.

## Decision rule

- **done** for F-653: every clause (a1 by F3, F4, F5; a2 by F6, F7, F8; a3 by F1, F1e, F2; a4 by N1, N2, N3) and every other
  row of the table holds in its registered run with no amendment, the defaults are bit-identical (N1, N2, N3), and each of
  MU1 to MU6 is caught by at least one registered check.
- **partial** otherwise; a miss is recorded with its number and cause, held as rule 2 holds a known miss, and not re-run.

The expected outcome is **done**: every row met in ADR 0580 or 0587 on code that is unchanged at the eigensolver and the two
follower functions, and the backward errors of F3 and F8 were measured by ADR 0587 at least `2.4e4` below `1e-8`.

## Not covered

- What ADR 0580 lists as not covered: no flutter-search API (the bisection is in the test), the scaled linear state in place
  of a Newton equilibrium, the solver's limits (real shifts, no restart, no pivoting, a coalescence to `sqrt(residual)`),
  shells and Beam2 (F-665 is Beam2), no case-file key.
- ADR 0587's own checks (F-664: B1 to B4, K4 to K7, N4, N5) are F-664's; this work uses the field it added, not its rows.
- The relative measure `residuals` is still reported by the library and is recorded beside F3 and F8, not judged.

## Open questions taken on the maintainer's standing instruction of 2026-11-11 (take the recommendation)

1. **The Beck bisection of the new test.** Options: (a) use ADR 0587's module `tests/f664_beck/mod.rs` (a copy of ADR 0580 D5
   made for F-664), unedited; (b) copy the set-up a third time into the new file. Taken (a): one copy fewer, and F3n checks
   that its evaluations are those of F1 (32 of them).

## Addendum 1 (2026-12-01): results

Runs, each once, `CARGO_TARGET_DIR` in the scratch folder, at 24c43702 (the registration 3b322d7b, then the new test and
the patch): before them `python scripts/fmt_check.py rcfd-fem` (397 files in 10 batches, exit 0) and `cargo clippy -p
rcfd-fem --release --all-targets -- -D warnings` (exit 0). Command 1 (`run.log`): `sa_f572_default_bits` 1 passed,
`sa_f653` 6 passed with the 2 known-miss records ignored and not run, `sa_f653_backward_f975` 1 passed,
`sa_f653_default_bits` 1 passed, `sa_follower_default_bits` 1 passed, `sa_shell_follower_default_bits` 1 passed; command 2
(`run-pencil.log`): 3 passed; `cargo test -p rcfd-fem --release --lib` (`lib.log`): 17 passed, 1 ignored (its own);
`cargo test -p rcfd-api --release --test baseline_hashes` (`baseline.log`): 3 passed, 1 ignored (its own). No limit was
changed, no test ignored, skipped or run again, and there was no amendment.

| Id | Limit | Measured | Met |
|---|---|---|---|
| F1 abs(p_meas/20.0509536 - 1) | `<= 1e-2` | `1.872612e-3` (`p_meas = 20.0134059377`) | yes |
| F1e bracket | holds | p = 16 six real omega^2 (`49.53, 65.85, 244.5, 1700.9, 3042.9, 12834.7` in E I/(m L^4)); p = 24 a complex pair | yes |
| F2 abs(Omega^2/121.34251 - 1) | `<= 2e-2` | `3.224268e-3` (`Omega^2 = 120.95127`) | yes |
| F3n evaluations; lengths | holds | 32 evaluations; lengths equal | yes |
| F3 largest backward error, every pair of every evaluation | `<= 1e-8` | `3.836188e-14` (the relative residual of the same pairs, recorded: `1.958737e-8`; the bracket's midpoint `20.01340594`, equal to F1's) | yes |
| F4 max abs(Im)/abs(lambda); lowest Re lambda | `<= 1e-8`; below 0 | `0`; `-54.6406` | yes |
| F5 relative; abs(Im)/abs(lambda); four returned | `<= 1e-8`; `<= 1e-8`; holds | `1.278946e-9`; `0`; 4 | yes |
| F6 relative; abs(Im)/abs(mu); two returned | `<= 1e-8`; `<= 1e-8`; holds | `2.554715e-10`; `0`; 2 | yes |
| F6r 20 mu_1/(pi^2/4) - 1 | recorded | `-2.391916e-4` | recorded |
| F7 no real factor in (0, 2.005] | holds | none of 4 (20 mu = `-534.01 +/- 81.58 i`, `-493.60 +/- 244.83 i`) | yes |
| F7c symmetric path factor in (0, 2.005] | holds | `0.49300851` | yes |
| F8 largest backward error of the F6 and F7 pairs; lengths | `<= 1e-8`; holds | `4.078582e-13` (F6 `1.35e-17`, `2.05e-13`; the relative residuals, recorded: up to `7.316e-6`); 2 and 4 | yes |
| F9 refusals | hold | rigid-free and `Shift::Auto` refused (key "shift"); the transformation path refused (key "load stiffness") | yes |
| K1 eigenvalue error; residuals | `<= 1e-10`; `<= 1e-10` | `3.028e-12`; `9.313e-11` (36 steps) | yes |
| K2 relative error; abs(Im)/abs(lambda) | `<= 1e-10`; `<= 1e-12` | `5.038e-14`; `0` (18 steps) | yes |
| K3 refusals | hold | count 0 and n, sizes, NaN, singular A - sigma B (a `Factor` pivot error) | yes |
| N1 the 3 digests | exact | equal (`n1_default_bits` passed) | yes |
| N2 existing default-bit records | pass | the three pass | yes |
| N3 `baseline_hashes`; `--lib`; the diff | pass; pass; as stated | 3 passed, 1 ignored; 17 passed; `git diff 07831470 --stat -- crates`: the new test file and its mutation patch only | yes |

Every number of F1 to F9 and K1 to K3 equals ADR 0580's to the digits it printed, and F3 and F8 equal ADR 0587's B1 and B2
(`3.84e-14`, `4.08e-13`), so the changes of main listed above changed none of these results. The diagnostic test
`diag_f3_f8_backward_error` of `sa_f653.rs` ran and printed its 1-norm measures, as in ADR 0580 amendment 2 (recorded, not
judged).

### Mutations

One `git archive` copy of 24c43702 in the scratch folder, made a git repository of its own (`mutate.py`; deleted after the
runs), one mutation at a time, the file restored after each, with `--target-dir target/mutation --no-fail-fast`. Each log
(`mut-MU*.log`) shows `git diff --stat` with one changed file, the hunk in the registered function, and the mutated crate
compiled.

| Id | Expected catcher | Caught by (rows that printed `MISSED` or failed) | As registered |
|---|---|---|---|
| MU1 `add` for `add_full` | F1e; F3n | F1e; F3n (2 evaluations) | yes |
| MU2 `sigma + theta` | K1, K2, F5, F6 | K1, K2, F2 (`1.0`), F5 (`1.0`), F6 (`15.4`), F3 (`9.8e-7`), F8 (`2.3e-7`) | yes |
| MU3 imaginary part dropped | F1e; F3n | F1e; F3n (2 evaluations), F3 (`1.01e-8`), F8 (`1.07e-7`); not K1, as ADR 0580 found | yes |
| MU4 convergence accepted at once | K1, K2, F5, F6 | K1, K2, F5 (`1.18e-2`), F6 (`1.76e-2`), F3 (`1.16e-4`), F8 (`1.79e-5`) | yes |
| MU5 symmetric K_p in the full buckling path | F7 | F7 (2 real positive factors below 2.005); F8 met | yes |
| MU6 B = +(K_sigma - sum K_p) | F6 | F6 (`2.0`); F8 met | yes |

Six of six caught, each by the check it was registered for; with the pair residual measured as the backward error every
catch of ADR 0580 stands, and F3 or F8 also catch MU2, MU3 and MU4. The committed patch (MU1) applied in the copy failed its
own command, `cargo test --release -p rcfd-fem --target-dir target/mutation --test sa_f653_backward_f975`, exit 101 on F3n
(`mu1-own.log`); `git apply --check` of it passes on the branch.

### Deviations

- None; no amendment. The search text of MU6 occurs twice on main; the script replaced the occurrence inside
  `buckling_factors_full` (line 973), as registered.

### Not run

- The ignored records of `sa_f653.rs` (ADR 0580's two `*_known_miss`), as registered; the whole workspace suite (the lead's
  gate); `--lib` of rcfd-linalg (no file of that crate changed).

Size (actual): done; 0; 0; 0; 175000

### Decision

**done** by the registered rule: every clause holds in its registered run with no amendment (a1 by F3, F4, F5; a2 by F6, F7,
F8; a3 by F1, F1e, F2; a4 by N1, N2, N3), every other row is met, the defaults are bit-identical, and each of MU1 to MU6 is
caught by a registered check.

## Open questions for the maintainer

None. ADR 0580's known-miss records `f1_f2_f3_beck_flutter_known_miss` and `f6_f7_f8_buckling_known_miss` stay ignored with
their relative measure and limit; this registration does not change them (rule 2).

## For the lead: roadmap entries

> Proposed status of F-653: done.

> ADR 0975, 2026-12-01, done: ADR 0580's checks run again on main with no amendment and no library change, the pair residual registered from the start as the normwise backward error of F-664 with ADR 0580's limit 1e-8: largest 3.8e-14 over the 32 flutter evaluations and 4.1e-13 over the buckling pairs; Beck's flutter load within 1.87e-3 of 20.0509536 (limit 1 percent), coalescence within 3.2e-3; the symmetric part gives a real spectrum; the full solvers agree with the symmetric ones within 1.3e-9 and 2.6e-10; N1 digests, default-bit records and baseline hashes unchanged; six of six mutations caught (MU1 committed as a patch).

## Sources read (2026-12-01)

Written by the agent of this registration after the process report counted this ADR among those that cite from memory;
nothing above this heading was changed. The only such text is the roadmap acceptance of F-653, quoted word for word in "The
item and the lead's decision"; this ADR takes no value from memory.

| citation | status | where | finding |
| --- | --- | --- | --- |
| The acceptance of F-653 (quoted): the flutter coefficient 20.05 E I/L^2 of Beck's column, marked there as recalled without a source | not a source | the quoted acceptance names no paper; the value checked by F1 is the derived 20.0509536 of ADR 0580 arithmetic 1 and 2, held in docs/reference-data.md (section F-653, marked derived) | agrees: 20.05 is 20.0509536 to the digits printed |

## Answers of the maintainer (2026-12-01), written by the lead

No open questions. Merged at 10b1cba0; F-653 recorded done.
