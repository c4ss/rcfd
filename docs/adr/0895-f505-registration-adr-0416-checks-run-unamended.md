# ADR 0895: F-505 registration: ADR 0416's checks of the whirl modes above the loss of stiffness, run as registered with the odd-index check on amendment 1's set-up from the start and no amendment

Status: **REGISTERED 2026-11-30, written before any code of F-505 under this registration and before any run of its
checks.** Before this text nothing of this registration was written, compiled or run: the files under "What was read"
were read and the numbers below are taken from ADR 0416's Addendum 1, not measured again. Results go in the addenda at the
end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f505-gyroscopic-stabilisation-unamended.md`
([the brief](briefs/f505-gyroscopic-stabilisation-unamended.md)) and follows `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 6. Branch `f505-gyroscopic-stabilisation-unamended`, at the brief's
commit e0a28835 (an ancestor of `origin/main` 40a78412 when this was written, which adds no file under `crates/`). Scratch
folder `E:/projects/cfd/w49i-work/f505-gyroscopic-stabilisation-unamended-scratch`. This is a further registration of
roadmap item F-505; its parent is [ADR 0416](0416-f505-registration-gyroscopic-stabilisation.md), whose checks it runs
again. The file name follows rule 1 and the form of
[ADR 0891](0891-f594-registration-adr-0509-checks-run-unamended.md) and
[ADR 0874](0874-f528-registration-adr-0543-checks-run-unamended.md).

## The item and the lead's decision

The acceptance of F-505 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. At a speed where K_eff is not positive definite the whirl problem is solved by a non-symmetric eigensolver of the state matrix written from first principles; each speed is flagged stable (all frequencies real within a registered tolerance) or unstable with the growth rate; the point mass on isotropic springs gives Omega - omega_0 and Omega + omega_0 above omega_0 within 1e-8 and is flagged stable; an anisotropic spring pair gives the closed-form unstable band between the two spring frequencies.

Its gap: "No measured clause is missing. The registered odd-index check on the cube rested on a wrong torsion estimate and
was met on a corrected set-up after the run (amendment 1), and one planned mutation (sign of G) is equivalent by the
symmetry of the spectrum. The maintainer decides done."

The lead's decision of 2026-11-29 (in the brief): ADR 0416's checks are run again on main, with the odd-index check on
amendment 1's corrected set-up registered from the start, and the sign-of-G mutation declared equivalent before any run
with its reason, outside the decision rule and no amendment, as ADRs 0855, 0856 and 0874 did for F-683, F-633 and F-528,
on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always). Scope ADR 0416 names as
not covered is not this work's.

ADR 0416's clauses are kept: **c1** every limit registered before the run (ADR 0416's, taken here unchanged, and this
document); **c2** at a speed with `K_eff` not positive definite the whirl problem solved by a non-symmetric eigensolver of
the state matrix written from first principles; **c3** each speed flagged stable (all frequencies real within a registered
tolerance) or unstable with the growth rate; **c4** the point mass on isotropic springs: `Omega - omega_0` and `Omega +
omega_0` above `omega_0` within 1e-8 relative to each value, flagged stable; **c5** an anisotropic spring pair: the
closed-form unstable band between the two spring frequencies. ADR 0416's readings of c4 (relative to each closed-form
value) and c5 (flags exactly inside the band, edges by bisection, growth and frequencies against the closed form) are kept.

## What was read

AGENTS.md; the rules (version 6, in full); the brief (in full); ADR 0416 in full (the acceptance and its clauses c1 to c5,
the design D1 to D6, the set-up PMI, PMA, CBI, CBA, the arithmetic 1 to 5, the checks A1 to R2, the controls N1 and N2,
the mutations 1 to 8, the decision rule, the limits, amendment 1 with F2b and F3b, Addendum 1 with its numbers, its
diagnosis of mutation 2, its remaining questions and roadmap entries); ADR 0891 in full for the form; the test file on
main in full, `crates/rcfd-fem/tests/si_rotating_whirl_state.rs` (790 lines, 8 tests of which 1 ignored record); the
library on main `crates/rcfd-fem/src/rotating/whirl/state.rs` lines 160 to 908 (the Hessenberg reduction, `reflect`,
`francis`, `eig2`, `hessenberg_eigenvalues` with the fallback of ADR 0806, `schur_sweep`, the inverse iteration
`null_vector`, `state_solve`, `gyroscopic_state_eigen_dense`, `whirl_state_at`, the unit test A2 at line 868), which
since ADR 0416 also carries the widened deflation fallback of ADR 0806 (F-975), run only where the first QR sweep stalls;
the list of tests of `crates/rcfd-fem/tests/si_rotating_whirl.rs`; ADR 0416's mutation script
`w49i-work/f505-scratch/mutate.py` and its summary `mutations.log` (read, not run; the texts of the mutations are taken from
it); the classes of [the tolerance table](../process/tolerances.md); the check of registrations in
`scripts/process_report.py` (`sec_r`); the list of committed `*.mutation.patch` files under `crates/rcfd-fem/tests/`
(none for `si_rotating_whirl_state.rs`); the roadmap entry of F-505 (by a script).

No arithmetic was done for this registration beyond the margins of the check table (limit over ADR 0416's measured
number).

## Design

No design of its own. The design is ADR 0416's (D1 to D6); the code is the library on main and the test file on main,
none changed. No new test is written: every clause has a test on main (the table gives the assertion of each). The
changes from ADR 0416's text, all fixed here before any run:

1. **The odd-index check on amendment 1's set-up from the start.** F2 and F3 of ADR 0416 (the cube at `2.0 omega_0`
   with an assumed odd index) are not checks of this registration: their premise was diagnosed wrong in ADR 0416
   amendment 1 (the pre-stress cancels the spin softening on a rigid rotation about the axis, so the cube keeps an even
   index), and their test `b1_x1_f1_f2_f3_p3_n1_isotropic_cube_known_miss` stays the ignored record rule 2 holds; it is not
   run. In their place F2b (the three-unknown point mass at `1.5 omega_0` with one axial negative stiffness, three
   negative eigenvalues, odd) and F3b (the CSV of the stability table reproduces the results) are registered here as
   checks of c3 from the start, with amendment 1's limits.
2. **Mutation 2 declared equivalent before the run.** Reversing the sign of `G^` in the state matrix
   (`A = [[0, c I], [-K^/c, +G^]]`) gives `det(s I - A') = det(s^2 I - s G^ + K^) = det Q(-s) / det M`, and by D3 of ADR 0416
   (`Q(s)^T = Q(-s)`, so `det Q(-s) = det Q(s)`) this is the same set of eigenvalues; the mode vectors are computed from
   `Q(s)` with the true `G` at each value of that set, so they are the right ones, and the outputs differ only by rounding
   (ADR 0416's run: growth 99.58931373522 against 99.58931373283). No output check can catch it. It is run once and
   recorded, outside the decision rule.
3. **The catchers of mutations 6 and 8 as ADR 0416's run found them.** ADR 0416 planned A1, A2, P1 for mutation 6 and P1,
   X1 for mutation 8; its run caught 6 by A2, P1 (and others) and 8 by P1 (and others), not by A1 resp. X1 (X1 reads all
   eigenvalues with `Im s > 0`, not the reported set; A1's random problems ended in a refused QR call). They are registered
   here with A2 and P1 resp. P1. The other catchers are ADR 0416's plan.
4. **R2 narrowed by rule 7.** ADR 0416's R2 ran the whole `rcfd-fem` suite; rule 7 of version 6 forbids a whole crate's
   integration tests to an agent. R2 here is `rcfd-fem --lib`, the named existing file `si_rotating_whirl.rs` (with ADR
   0411's L1, which ADR 0416 named) and `baseline_hashes`; no library line changes (B0).

### The tests of the run

All in `crates/rcfd-fem/tests/si_rotating_whirl_state.rs` unless named otherwise. Each test collects its rows in a
`Checks` value (each row printed with "met", "holds", "as expected" or "MISSED", "FAILS", "NOT AS EXPECTED") and asserts
once at its end (line 50), so every row of a test is decided in its run, except where a set-up assertion
(`assert_eq!`/`assert!` of a "defective set-up") or an `unwrap` panics first; then the rows after it are recorded as not
decided.

- T-A1 `a1_state_solver_against_the_symmetric_solver` (line 111): A1.
- T-A2 `rotating::whirl::state::tests::a2_companion_matrix_roots` (`crates/rcfd-fem/src/rotating/whirl/state.rs` line 868,
  assertion line 906): A2.
- T-P `p1_p2_n2_isotropic_point_mass_above_omega_0` (line 166): P1, P2, Q1 (PMI), N2.
- T-AN `an1_an2_anisotropic_point_mass_band` (line 219): AN1, Q1 (PMA), AN2.
- T-AN3 `an3_anisotropic_cube_band` (line 517): AN3, Q1 (CBA).
- T-CB `b1_x1_f1_f3b_p3_n1_isotropic_cube_amended` (line 579): X1, B1, P3, F1, N1, F3b, Q1 (CBI).
- T-F2b `f2b_odd_index_point_mass` (line 708): F2b.
- T-R1 `r1_refusals` (line 754): R1.

## Checks

The registered runs are, once each, in the worktree with `CARGO_TARGET_DIR` set to the scratch folder's `target` and
`CARGO_BUILD_JOBS=8`:

- R1: `cargo test --release -p rcfd-fem --test si_rotating_whirl_state -- --test-threads=1 --nocapture`
- R2: `cargo test --release -p rcfd-fem --lib -- --test-threads=1 --nocapture` (A2 and the other unit tests of the crate)
- R3: `cargo test --release -p rcfd-fem --test si_rotating_whirl -- --test-threads=1` and
  `cargo test -p rcfd-api --release --test baseline_hashes`
- B0: `git diff e0a28835 --stat -- crates`

Every limit is ADR 0416's, unchanged (F2b's and F3b's are amendment 1's). Estimates are ADR 0416's measured numbers of its
registered runs (run 1, and run 2 for F2b and F3b); margins are limit over estimate (for several limits, of the tightest).
The line is that of the row's `ch.le`, `ch.gt` or `ch.holds`. The models: PMI, PMA (dense 2 x 2 point mass), the
three-unknown point mass of F2b, CBI, CBA (one Hex8 cube `h = 0.1 m` on nodal springs, 16 reduced unknowns), as ADR 0416's
set-up and amendment 1.

| Id | Clause | Check (test, line) | Model | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|---|
| A1 | c2 | T-A1: random SPD `K`, `M` and skew `G`, `n = 1, 2, 5, 12`: the `2 n` eigenvalues against `+/- i omega` of `gyroscopic_eigen_dense`, max over `s` of `abs(s - s_ref) / max abs(s)` (line 146); every one flagged `Stable` (line 151) | random dense | `<= 1e-10`; each | ADR 0416 A1; tolerance table, "Same discrete problem by two routes" | 1.8e-15 | 5.6e4 | code verification |
| A2 | c2 | T-A2: the real Schur iteration on the companion matrix of `(s - 1)(s - 2)(s - 3)(s^2 + 1)(s^2 + 2 s + 5)`, max `abs(s - s_exact) / 3` (state.rs line 906) | companion 7 x 7 | `<= 1e-9` | ADR 0416 A2; tolerance table, "Agreement with a closed form" | 3.0e-15 | 3.3e5 | code verification |
| B1 | c2 | T-CB line 617: CBI at `1.2 omega_0`: `loss.negative == Some(2)`, 32 finite eigenvalues, 16 reported | CBI | each | ADR 0416 B1 | holds | 1 | code verification |
| Q1 | c2 | the largest stored residual of the reported modes: PMI (T-P line 192), PMA (T-AN line 262), CBA (T-AN3 line 571), CBI (T-CB line 702) | PMI, PMA, CBA, CBI | `<= 1e-9` each | ADR 0416 Q1; tolerance table, "Linear and eigenvalue solver residual" | 1.8e-15, 1.1e-14, 8.8e-11, 3.2e-12 | 11 | code verification |
| X1 | c2 | T-CB: CBI at `0.5 omega_0` (`K_eff > 0`): as many positive frequencies as `frequencies_all` of `whirl_modes` (line 598), max relative difference (line 603), `loss == None` and `Stable` (line 604) | CBI | count; `<= 1e-9`; each | ADR 0416 X1; tolerance table, "Same discrete problem by two routes" | 16 = 16; 3.6e-12 | 280 | code verification |
| F1 | c3 | T-CB: CBI at `1.2 omega_0` with `coriolis(false)` flagged `Unstable` (line 663), `abs(growth - sqrt(Omega^2 - omega_0^2)) / omega_0` (line 656) | CBI | flag; `<= 1e-8` | ADR 0416 F1; tolerance table, "Agreement with a closed form" | 1.0e-12 | 1.0e4 | code verification |
| F2b | c3 | T-F2b: the three-unknown point mass at `1.5 omega_0` (`K = m diag(omega_0^2 - Omega^2, omega_0^2 - Omega^2, -omega_0^2)`, three negative eigenvalues) flagged `Unstable` (line 730), `abs(growth - omega_0) / omega_0` (line 729); the two in-plane frequencies against `Omega -/+ omega_0` relative to each value (line 740) | three-unknown point mass | flag; `<= 1e-8`; `<= 1e-8` | ADR 0416 amendment 1, F2b; tolerance table, "Agreement with a closed form" | 1.1e-16; 2.4e-15 | 4.2e6 | code verification |
| F3b | c3 | T-CB: `whirl_stability` of CBI over `0.5, 1.2, 1.5, 2.0 omega_0` equal to `whirl_state` of each speed (line 696); its CSV: 5 lines, `4 + modes` fields, the `stable` and `negative_stiffness` columns equal to each result, growth and frequencies parsing back to their bits (line 697) | CBI | each | ADR 0416 amendment 1, F3b; tolerance table, "Bit-identity of default output" (the round trip) | holds | 1 | code verification |
| P1 | c4 | T-P: PMI at `1.1, 1.5, 2, 3, 5 omega_0`: two reported modes, max of `abs(omega_0' / (Omega - omega_0) - 1)` and `abs(omega_1' / (Omega + omega_0) - 1)` (line 189); flagged `Stable` at all five (line 190) | PMI | `<= 1e-8`; each | the acceptance of F-505 (1e-8); ADR 0416 P1 | 3.3e-15 | 3.0e6 | code verification |
| P2 | c4 | T-P line 191: both PMI modes at each speed `kappa <= -1 + 1e-8` and `Whirl::Backward` | PMI | each | ADR 0416 P2 | `kappa = -1.0` (ten modes) | 1 | code verification |
| P3 | c4 | T-CB: CBI at `1.2`, `1.5 omega_0`: the translation pair against `Omega -/+ omega_0` relative to each value (line 646); `loss.negative == Some(2)`, `Stable`, both pair modes `kappa <= -1 + 1e-8` and `Whirl::Backward` (line 647) | CBI | `<= 1e-8`; each | the acceptance of F-505 (1e-8); ADR 0416 P3 | 1.9e-12 | 5.3e3 | code verification |
| AN1 | c5 | T-AN: PMA at its 11 speeds: `Unstable` exactly at `1.02, 1.05, 1.1, 1.15, 1.18 omega_0` and `Stable` at the other six (line 252); inside, growth against `sqrt(lambda_+)` and the frequency against `sqrt(-lambda_-)`, outside both frequencies against `sqrt(-lambda_+)`, `sqrt(-lambda_-)`, each `/ omega_0` (line 257) | PMA | flags exact; `<= 1e-8` | ADR 0416 AN1; tolerance table, "Agreement with a closed form" | 1.1e-14 | 9.1e5 | code verification |
| AN2 | c5 | T-AN: bisection of the flag, 60 halvings, on `[0.95, 1.1] omega_0` and `[1.1, 1.3] omega_0`: `abs(Omega_edge / omega_x - 1)` (line 296), `abs(Omega_edge / omega_y - 1)` (line 297) | PMA | `<= 1e-8` each | ADR 0416 AN2; tolerance table, "Agreement with a closed form" | 2.2e-15, 2.2e-15 | 4.5e6 | code verification |
| AN3 | c5 | T-AN3: CBA at `0.9, 1.05, 1.1, 1.18, 1.3 omega_0`: `Unstable` exactly at `1.05, 1.1, 1.18` and the translation modes found (line 564); growth and translation frequencies against the closed form `/ omega_0` (line 569); losses `None`, `Some(1)` x 3, `Some(2)` (line 570) | CBA | flags exact; `<= 1e-8`; exact | ADR 0416 AN3; tolerance table, "Agreement with a closed form" | 2.4e-12 | 4.2e3 | code verification |
| R1 | D6 | T-R1 lines 758 to 784: `whirl_state(-1.0)`, `whirl_state(NaN)` refused with `"speed"`; `whirl_stability(&[0, 2, 1])` with `"speeds"`; the dense solver with a matrix of the wrong length (`"matrix"`), `m` not positive definite (`"mass"`), `n = 1501` (`"unknowns"`) | dense, CBI | each its key | ADR 0416 R1 | each as stated | 1 | code verification |
| R2 | rule 3 | R2 and R3: `rcfd-fem --lib` passes; `si_rotating_whirl.rs` passes (ADR 0411's L1: `whirl_modes(1.2 omega_0)` still a `LossOfStiffness`); `baseline_hashes` passes | the existing tests | pass | rule 3; ADR 0416 R2 (narrowed by rule 7); tolerance table, "Bit-identity of default output" | pass | 1 | unchanged default output |
| B0 | rule 3 | B0: `git diff e0a28835 --stat -- crates` lists only the committed mutation patch `crates/rcfd-fem/tests/si_rotating_whirl_state.mutation.patch` | none | as stated | rule 3 (no library line changes) | as stated | 1 | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case (the references are closed forms and the
code's own other solver).

Beside these, by rule 7: `python scripts/fmt_check.py rcfd-fem` and
`cargo clippy -p rcfd-fem --release --all-targets -- -D warnings` (the crate whose tests the run uses and whose `tests/`
gets the patch file; no source of it changes), `cargo test -p rcfd-cli --release --test docs_site` (this ADR is under
`docs/`), `python scripts/roadmap_proposals.py check` on the proposal file, and `python scripts/process_report.py --check`.
Each is made once; an output already shown is not made again.

## Negative controls and planned mutations

The negative controls are ADR 0416's, unchanged:

| Id | Control (test, line) | Must hold |
|---|---|---|
| N1 | T-CB line 661: without Coriolis the cube at `1.2 omega_0` is unstable with growth `> 1e2` 1/s (ADR 0416: 663.3) | holds |
| N2 | T-P lines 200 and 201: PMI at `1.5 omega_0` with `G = 0` flagged `Unstable` (line 207 otherwise), growth `> 1e3` and within `1e-8 omega_0` of `sqrt(Omega^2 - omega_0^2) = 1118.0340` (ADR 0416: deviation 0) | holds |

The mutations are ADR 0416's 1 to 8, with the texts of its script (each old text occurs once in `state.rs` on main, to be
checked by the script):

| Id | Mutation (site in `crates/rcfd-fem/src/rotating/whirl/state.rs` on main) | Must be caught by |
|---|---|---|
| M1 | line 635: `G^` dropped from the state matrix (`0.0 * gh[i * n + j]`) | P1, P3 and AN1 |
| M2 | line 635: the sign of `G^` reversed (`gh[i * n + j]`) | none: equivalent (Design item 2), outside the decision rule |
| M3 | line 304: the imaginary part of a complex 2 x 2 block halved (`(-q).sqrt() / 2.0`) | A1, A2, P1 and AN1 |
| M4 (committed, rule 16) | line 31: `STABILITY_TOLERANCE = 1e-2` | AN2 |
| M5 | line 663: inverse iteration on `Q(conj s)` (`[s[0], -s[1]]`) | Q1 and P2 |
| M6 | line 250: the right-hand application of the reflections left out (`for i in (l..=r1).take(0)`) | A2 and P1 |
| M7 | line 805: `G = Omega C` in `whirl_state` (the factor 2 dropped) | P3 and AN3 |
| M8 | line 659: the reported set from `Im s < 0` | P1 |

M4 is committed as `crates/rcfd-fem/tests/si_rotating_whirl_state.mutation.patch` (made with `git diff`), first line
`# expect-fail: cargo test --release -p rcfd-fem --target-dir target/mutation --test si_rotating_whirl_state an1_an2_anisotropic_point_mass_band`
(the test of AN2, which must fail under it).

The mutations are applied by a script, one at a time, to a single `git archive` copy of the branch head (after the patch
commit) in the scratch folder, made a git repository, by exact text replacement (each old text checked to occur once),
the source restored before the next, all built in the copy's `target/mutation`. Before each run `git diff --stat` in the
copy shows the changed source; a mutant that does not compile is not a run and is reported. Each mutant runs once
`cargo test --release -p rcfd-fem --target-dir target/mutation --lib whirl::state` and `--test si_rotating_whirl_state`
with `--no-fail-fast -- --test-threads=1 --nocapture`. M4 is applied by `git apply` of the committed patch and its first
line's command is run in the copy as well. A mutation is caught by a check if the check's row prints a miss, or if the
test of the check panics in the call that computes the check's number (a refused or non-converged solve), recorded as
such; a row after a panic in its test is not counted as catching. The mutant binaries are deleted before any unpatched
run in that target. Separately, every committed `crates/*/tests/*.mutation.patch` is checked to still apply to the branch
head (`git apply --check`).

## Size

Size (agent): done; 0; 0; 0; 70000

(Expected done: the library and the test file are those of ADR 0416's runs on main, where every check registered here
was met, F2b and F3b in run 2, and each of M1, M3 to M8 was caught by the checks named above. No further registration.
No heavy run: the whole test file took 0.4 s; the mutation builds rebuild `rcfd-fem` in one copy eight times. No question
for the maintainer expected. Bytes to read: the brief's reading list 55995 and the test file and library about 75000, of
which the library's mutation sites in part.)

## Decision rule

- **done** for F-505: A1, A2, B1, Q1, X1, F1, F2b, F3b, P1, P2, P3, AN1, AN2, AN3, R1, R2 and B0 hold in their single
  registered run, with no amendment of this registration; N1 and N2 hold; and each of M1, M3, M4, M5, M6, M7 and M8 is
  caught by every check it must be caught by. M2 does not enter the rule.
- **partial**: otherwise, with the test file built: a check missed (recorded as a miss with its number and cause; by rule
  2 it would be held as a `*_known_miss` record with its limit intact, which needs an amendment, and the item stays
  partial), a check met only after an amendment, a check not run or not decided, a control not holding, or a mutation not
  caught by a check it must be caught by.
- **todo**: the test file does not build, A1, P1 or AN1 missed, a stable speed of PMI flagged unstable, or a default bit
  (R2, B0) changes.

## What is not covered

- What ADR 0416 lists under "Limits (what is not covered)": the cyclic sector, tracking of the supercritical branches in
  a Campbell table, damping, the flag at a defective double eigenvalue, large parts beyond the dense cap, frequencies in
  the stationary frame, output through case files and the CLI. Several of these were taken up by later items (ADRs 0420,
  0424, 0428, 0806); they are not this work's.
- ADR 0416's remaining questions 2 and 3 (the sector, the Campbell tracking) are not this work's. Its question 1 (promote
  to done) is what the lead decided and this registration answers.
- The ignored record `b1_x1_f1_f2_f3_p3_n1_isotropic_cube_known_miss` is not run, as rule 2 holds it; F2 and F3 are not
  checks of this registration (Design item 1).

## Addendum 1: results (2026-11-30)

Commits: the registration bb6284f4 (alone); the committed mutation M4, 7ba46d6d (the patch file only); this addendum with
the proposal file. No library or test file changed, and nothing was amended. The registered runs, made once each, at
7ba46d6d (logs in `f505-gyroscopic-stabilisation-unamended-scratch`): R1 (`run_r1.log`) 7 passed, 1 ignored (the record
`b1_x1_f1_f2_f3_p3_n1_isotropic_cube_known_miss`, not run); R2 (`run_r2.log`) 17 passed, 1 ignored; R3 (`run_r3a.log`
7 passed; `run_r3b.log` `baseline_hashes` 3 passed, 1 ignored, its own); B0 (`run_b0.log`). Every number below is the one
those runs printed; each equals ADR 0416's Addendum 1 to its printed digits.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| A1 (c2) | `<= 1e-10`; Stable | 1.773e-15 (n = 1, 2, 5, 12: 0, 5.5e-16, 1.5e-15, 1.8e-15); Stable at all four | yes |
| A2 (c2) | `<= 1e-9` | 2.961e-15 | yes |
| B1 (c2) | each | loss `Some(2)`, 32 finite eigenvalues, 16 reported | yes |
| Q1 (c2) | `<= 1e-9` each | PMI 1.847e-15, PMA 1.051e-14, CBA 8.798e-11, CBI 3.230e-12 | yes |
| X1 (c2) | count; `<= 1e-9`; each | 16 = 16; 3.554e-12; loss None, Stable | yes |
| F1 (c3) | flag; `<= 1e-8` | Unstable, growth 663.3250 1/s; 1.007e-12 | yes |
| F2b (c3) | flag; `<= 1e-8`; `<= 1e-8` | Unstable, growth 1000.0000000000001 1/s; 1.137e-16; in-plane 500.0000000000012, 2499.999999999996 rad/s, 2.442e-15 | yes |
| F3b (c3) | each | results equal; CSV 5 lines, rows `500,0,true,0,...`, `1200,2,true,0,...`, `1500,2,true,0,...`, `2000,2,true,0,...`, numbers round-trip | yes |
| P1 (c4) | `<= 1e-8`; Stable | 3.331e-15; Stable at all five (real defect at most 1.5e-16) | yes |
| P2 (c4) | each | `kappa = -1.0` for all ten modes | yes |
| P3 (c4) | `<= 1e-8`; each | 1.942e-12; `Some(2)`, Stable, both backward | yes |
| AN1 (c5) | flags exact; `<= 1e-8` | Unstable exactly at 1.02 to 1.18 (growth 59.7344, 86.2300, 99.5893, 86.2623, 59.7702 1/s); 1.091e-14 | yes |
| AN2 (c5) | `<= 1e-8` each | edges 1000.000000000002 and 1199.999999999997 rad/s: 2.220e-15, 2.220e-15 | yes |
| AN3 (c5) | flags exact; `<= 1e-8`; exact | Unstable exactly at 1.05, 1.1, 1.18; 2.442e-12; None, `Some(1)` x 3, `Some(2)` | yes |
| R1 | each its key | `speed` twice, `speeds`, `matrix`, `mass`, `unknowns` | yes |
| R2 | pass | `rcfd-fem --lib` 17 passed; `si_rotating_whirl` 7 passed (L1 included); `baseline_hashes` 3 passed | yes |
| B0 | as stated | `git diff e0a28835 --stat -- crates`: the patch file only (14 lines) | yes |
| N1 | holds | growth 663.3250 1/s `> 1e2` | holds |
| N2 | holds | Unstable, growth 1118.034 1/s `> 1e3`, deviation 0 | holds |

`python scripts/fmt_check.py rcfd-fem` (386 files in 10 batches): exit 0. `cargo clippy -p rcfd-fem --release
--all-targets -- -D warnings`: clean (exit 0). All 110 committed `*.mutation.patch` files under `crates/` apply to the
branch head (`git apply --check`), the new one included.

**Mutations** (one `git archive` copy of 7ba46d6d made a git repository, `mutate.py` in the scratch folder, target
`target/mutation` in the copy; each log `mut_M*.log` shows the `git diff --stat` of its mutant, the `Compiling` of
`rcfd-fem`, and an empty diff after the restore; every mutant compiled; each run once with `--no-fail-fast`; summary
`mutations.log`; the copy's `target/mutation` deleted afterwards):

| Id | Must be caught by | Caught by (rows that printed a miss) | As registered |
| --- | --- | --- | --- |
| M1 `G^` dropped | P1, P3 and AN1 | P1, P3, AN1, also A1, P2, X1, AN3, F2b, Q1 (AN2 not decided: its bracket assertion panicked) | yes |
| M2 sign of `G^` reversed | none (equivalent, outside the rule) | nothing; every test passed; CBA growth at 1.1 omega_0 99.58931373522208 against 99.58931373283329 unmutated (rounding), as the equivalence predicts | as declared |
| M3 imaginary part halved | A1, A2, P1 and AN1 | A1, A2 (3.33e-1), P1, AN1, also P2, P3, X1, AN3, F2b, Q1 | yes |
| M4 `STABILITY_TOLERANCE = 1e-2` (committed) | AN2 | AN2 (2.271e-3, 2.259e-3), also AN3, F1; the patch's own command failed in the copy (exit 101) | yes |
| M5 inverse iteration on `Q(conj s)` | Q1 and P2 | Q1 (residuals about 1), P2, also P3 | yes |
| M6 right-hand reflections left out | A2 and P1 | A2 (6.74e-1), P1, also P2, F2b, Q1 and the F-975 unit tests DG1 to DG3; the QR iteration refused on the cubes and on A1's problems | yes |
| M7 `G = Omega C` | P3 and AN3 | P3, AN3, also X1 | yes |
| M8 reported set from `Im s < 0` | P1 | P1, also P2, P3, AN1, AN3, F2b | yes |

**Deviations.** None from the registered runs. `cargo test -p rcfd-cli --release --test docs_site` was run once on the
registration's commit as the brief's check of its links (2 passed) and once after this addendum, as rule 7's run.

What was not run: the ignored record `b1_x1_f1_f2_f3_p3_n1_isotropic_cube_known_miss` (rule 2, as registered).

Size (actual): done; 0; 0; 0; 75000

**Decision by the registered rule: done.** A1, A2, B1, Q1, X1, F1, F2b, F3b, P1, P2, P3, AN1, AN2, AN3, R1, R2 and B0
hold in their single registered run, with no amendment of this registration; N1 and N2 hold; each of M1, M3, M4, M5, M6,
M7 and M8 is caught by every check it must be caught by. M2 is equivalent, as declared before the run.

### Open questions for the maintainer

None. No question of scope came up: ADR 0416's remaining questions 2 and 3 and its limits not covered are outside this
work, as the brief says.

## For the lead: roadmap entries

> Proposed status: done.

> ADR 0895, 2026-11-30, done: ADR 0416's checks run again on main as registered, with the odd-index check on amendment 1's three-unknown point mass (F2b) and the CSV self-consistency (F3b) registered from the start and the sign-of-G mutation declared equivalent before the run, no amendment and no change of library or test; isotropic point mass above omega_0 at Omega - omega_0 and Omega + omega_0 within 3.3e-15 relative, both backward, flagged stable; cube on springs gyroscopically stabilised, pair within 1.9e-12; odd index unstable with growth omega_0 within 1.1e-16; anisotropic band exact with growth within 1.1e-14 of omega_0, edges by bisection within 2.2e-15, on the cube within 2.4e-12; defaults unchanged and baseline_hashes passes; seven of seven non-equivalent mutations caught (M4 committed as a patch).
