# ADR 0914: F-1017 registration: checks that see the loss count of a pair family and the zero-speed shortcut of a rotating cyclic sector

Status: **REGISTERED 2026-11-30, written before any code of F-1017 and before any run of its checks.** Before this text
nothing of this item was written, compiled or run: the files under "What was read" were read and the arithmetic below was
done by hand from them. Results go in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1017-cyclic-loss-count-rest.md` ([the brief](briefs/f1017-cyclic-loss-count-rest.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1017-cyclic-loss-count-rest`,
at the brief's commit 8c1ff2d9 (equal to `origin/main` when this was written). Scratch folder
`E:/projects/cfd/w49i-work/f1017-cyclic-loss-count-rest-scratch`. F-1017 is a new item (it has an acceptance of its own);
its dependency is F-500, whose registrations are [ADR 0407](0407-f500-registration-rotating-modes-of-a-cyclic-sector.md)
and [ADR 0905](0905-f500-registration-adr-0407-checks-run-unamended.md).

## The item

The acceptance of F-1017, read from `docs/roadmap.json` by a script, unchanged:

> Every limit not stated here is registered in the ADR before the run. A sector on which a pair family (k not 0 or N/2) loses stiffness gives the full rotor's count of lost modes; a check at rest with a non-zero shift tells the zero-speed route from the general path; ADR 0407's M3 and M4 are each caught by one of them; no library change; every default unchanged.

Its clauses, as numbered here: **a0** every limit registered before the run; **a1** a sector on which a pair family loses
stiffness gives the full rotor's count of lost modes; **a2** a check at rest with a non-zero shift tells the zero-speed
route from the general path; **a3** ADR 0407's M3 and M4 each caught by one of the checks of a1 and a2; **a4** no library
change; **a5** every default unchanged.

The lead's decision (the brief, 2026-11-30): F-1017 is the answer (a) to ADR 0905's question, taken on the maintainer's
standing instruction of 2026-11-26 (go with the recommended option always).

## What was read

AGENTS.md, the rules (version 6) and the brief, each in full, first. ADR 0905 in full. ADR 0407: D2 (lines 98 to 105, the
inertia identity), "Derived speeds" (lines 162 to 175, the loss speed by the min-max principle), the check rows L1 to L3
(lines 209 to 211) and its mutation results for M3 and M4 (lines 338 and 339). ADR 0606 lines 1 to 30 (the two index-0
rigid motions of a free sector). `crates/rcfd-fem/tests/si_rotating_cyclic.rs` lines 1 to 440 (the disc D, its helpers,
T1, T2, T3). `crates/rcfd-fem/src/rotating.rs`: `RotatingOptions` (lines 167 to 260), `RotatingPart::new`,
`with_unit_prestress` and `operator` (lines 383 to 472), `RotatingSector::new` (1247 to 1265) and `RotatingSector::modes`
(1310 to 1456). `crates/rcfd-fem/src/cyclic.rs` lines 848 to 1000 (`check_cyclic_model`, `modal_analysis_harmonic`).
`crates/rcfd-fem/src/mpc.rs`: the shift and `rigid_free` of `modal_analysis_mpc` (lines 1806 and 1818 to 1820) and
`zero_shift_refused` (1711 to 1722). `crates/rcfd-linalg/src/eigen.rs`: `Shift` (lines 571 to 578), `AUTO_PIVOT_RATIO`
(line 28), `combine` (715 to 730) and the automatic shift (781 to 818). ADR 0905's scratch scripts `run_mutations.py` and
`mutate_0407.py` (in `w49i-work/f500-rotating-cyclic-sector-unamended-scratch`), for the exact texts of M3 and M4. The
roadmap entry of F-1017 (by a script). The tolerance table [tolerances.md](../process/tolerances.md), rows "Bit-identity of
default output" and "Same discrete problem by two routes".

The two mutation sites are still there exactly once at 8c1ff2d9: M3 at `rotating.rs` line 1381 (`Ok(negative) => return
Ok(lost(Some(negative))),`), M4 at line 1330 (`if omega == 0.0 {` followed by `return crate::cyclic::modal_analysis_harmonic`;
the other `if omega == 0.0 {` at line 496 returns `modal_analysis` and is not M4's text).

## Why D did not see M3 and M4 (from the code read)

- **M3** (`negative / multiplicity`). ADR 0905 ran L1 and L2 at `Omega_L`, where only the single family `k = 0` loses
  stiffness (one negative eigenvalue): dividing by the multiplicity 1 changes nothing. On a pair family (multiplicity 2) the
  count of the doubled real problem is even and at least 2 (ADR 0407 D2), so halving it changes the sum over the indices
  and, for a count of 2 (or any count `2 mod 4`), its evenness.
- **M4** (the shortcut `omega == 0` removed). At rest the general path reduces `operator(0)` and calls
  `lowest_eigenpairs` with `options.shift.unwrap_or(Shift::Value(0.0))` (`rotating.rs` line 1391); the zero-speed route,
  `modal_analysis_harmonic`, uses `options.shift.unwrap_or(Shift::Auto)` (`cyclic.rs` line 968; `mpc.rs` line 1806 for
  `k = 0`), and sets `rigid_free` to `eig.shift != 0.0` where the options give no shift (`cyclic.rs` line 981, `mpc.rs` line
  1819) and the general path to `false` (`rotating.rs`, `rigid_free` after the eigensolution). C3 found every bit equal on
  D, so on D the two routes reduce to the same matrices; then an **explicit** shift reaches both routes unchanged and cannot
  tell them apart. They differ only where the options give no shift and `Shift::Auto` does not choose 0, that is where the
  factor of `K_r` at shift 0 has a pivot ratio `d_i / a_ii < 1e-8` (`eigen.rs` lines 572 and 28): the automatic shift is
  then one of `1e-4 rho .. 10 rho > 0`, applied as `K + s M` (`combine`, line 715). That happens on a sector with rigid
  motions. So the check of a2 is made at the automatic shift on a **free** sector, where that shift is non-zero.

## Design

No library change (a4). One new test file, `crates/rcfd-fem/tests/si_rotating_cyclic_loss_rest_f1017.rs` (header `ADR
0914`, `F-1017`, rule 12), with the disc sector D of `si_rotating_cyclic.rs` (ADR 0395's disc, 12 sectors, Hex20, 3 x 2 x
1 elements, steel `E = 2e11`, `nu = 0.3`, `rho = 7850`) and its options (`ModalOptions::new(4)`, tolerance `1e-9`, 400
iterations), the helpers copied (the existing file is not changed).

### T-Q: a pair family in loss (a1, M3)

The clamped sector D (`xmin` clamped, as `d_sector()`), `RotatingOptions` with `stress_stiffening(false)` (spin softening
on). Stress stiffening is off because ADR 0905 Addendum 1 measured that no rest mode of D has `d_ki > 0` with both effects
on, so with stiffening on D never loses stiffness; this is ADR 0407's registered fallback, not a choice made after a run.

Speed, by ADR 0407's rule ("Derived speeds") restricted to the pair families: for every rest mode `(k, i)` of
`k = 1 .. 5` (the indices with `0 < 2k < N`), with cosine and sine parts, `p_ki = (c^T M_perp c + s^T M_perp s) / (c^T M c +
s^T M s)`; for each such `k`, `Omega_k^2 = 2 min over p_ki > 0 of lambda_ki / p_ki`; `Omega_P = min over k = 1 .. 5 of
Omega_k`, and `k_P` the index attaining it. Derivation (min-max, as ADR 0407): the expanded rest mode `x = T q` of index
`k_P` satisfies `x^T blockdiag(K, K) x = lambda x^T blockdiag(M, M) x`, and at `Omega_P` the reduced `K_eff = K - Omega^2
M_perp` (doubled, `operator` line 464) gives the quotient `lambda - 2 lambda = -lambda < 0`, so the reduced `K_eff` of
index `k_P` has a negative eigenvalue; every eigenvalue of the doubled problem is double (ADR 0407 D2), so its count is
even and at least 2. A guaranteed loss of a pair family, not a searched one. Its value is computed by the run and printed.

At `Omega_P`: `RotatingSector::modes(k, Omega_P)` for `k = 0 .. 6`, each index's negative count (0 for an index with
modes); the full rotor of D (`full_rotor`, `xmin` clamped, as `full_of`) by `RotatingPart::new` with the same options and
its `modes(Omega_P)`, whose loss gives the full rotor's negative count. The inertia identity (ADR 0407 D2, Sylvester's law):
the full count equals the sum over `k = 0 .. 6` of the index counts, a pair's count of its doubled problem standing for
both its families `k` and `N - k`.

### T-Z: rest at a non-zero shift (a2, M4)

The free sector F: D without the clamp (only its cyclic constraint), `RotatingOptions` with `stress_stiffening(false)` so
that `RotatingSector::new` makes no static solve (`RotatingPart::new` line 386; a free sector's static solve is refused
without the opt-in of ADR 0606), the same modal options with no shift. At index 0, F has the two rigid motions of ADR 0606
D1 (the axial translation and the rotation about the axis), so `K_r` is singular and the automatic shift is non-zero; at
index 1 it has, from first principles, the rigid motions that vary as `cos theta` and `sin theta` about the axis (the
translations across the axis and the rotations about the axes across it), reported, not asserted. For `k = 0 .. 6`,
`RotatingSector::modes(k, 0)` is compared with `modal_analysis_harmonic(&F, &[], k, options)` field by field by `to_bits`,
as C3 of `si_rotating_cyclic.rs` (lines 323 to 345) with `rigid_free` added. Under M4, index 0 of F goes through the general
path: a zero pivot of `count_below` (a loss), a refusal at shift 0, or a result at shift 0; each differs from the automatic
result, whose shift is non-zero.

## Checks

The registered runs, each once, in the worktree with `CARGO_TARGET_DIR` set to the scratch folder's `target` and
`CARGO_BUILD_JOBS=8`, at the commit that adds the mutation patch, by one script:

1. R-1: `cargo test -p rcfd-fem --release --test si_rotating_cyclic_loss_rest_f1017 -- --nocapture --test-threads=2`.
2. R-2: `cargo test -p rcfd-fem --release --test si_rotating_cyclic -- --test-threads=2` (the named existing file of the code
   the checks exercise; nothing of it changes).
3. L: `cargo test -p rcfd-fem --release --lib`; G1: `cargo test -p rcfd-api --release --test baseline_hashes`.

Each test collects its rows and ends in one assertion, as `si_rotating_cyclic.rs` does, so a row that prints `MISSED` or
`FAILS` fails its test. Estimates are made before any run; for the counts no number is known in advance, so the estimate is
the rule's guarantee.

| Id | Clause | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| Q0 | a1 | `q1_q3_pair_family_loss_count`: `Omega_P` and `k_P` by the rule above, `1 <= k_P <= 5`; index `k_P` at `Omega_P` returns `LossOfStiffness` with `harmonic == k_P`, `multiplicity == 2`, the speed's bits and a count `Some(n)` | each | the acceptance ("a pair family (k not 0 or N/2) loses stiffness"); ADR 0407 "Derived speeds" (min-max) | each | exact | code verification |
| Q1 | a1 | same test: the count `n` of index `k_P` is even and `>= 2` | each | ADR 0407 D2 (every eigenvalue of a pair twice) | `n >= 2`, even | exact | code verification |
| Q2 | a1 | same test: the full rotor's negative count at `Omega_P` equals the sum over `k = 0 .. 6` of the index counts | equal | the acceptance ("gives the full rotor's count of lost modes"); ADR 0407 D2 (Sylvester) and L2 | equal | exact | code verification |
| Q3 | a1 | same test: every pair count (`k = 1 .. 5`) at `Omega_P` is even | each | ADR 0407 D2 and L2 | even | exact | code verification |
| Z0 | a2 | `z0_z1_free_sector_rest_bits_at_automatic_shift`: `modal_analysis_harmonic` of F at `k = 0` succeeds with `shift != 0` (the shift of a2 is non-zero) | `!= 0` | the acceptance ("with a non-zero shift"); `eigen.rs` lines 572 and 28 with ADR 0606 D1 (two rigid motions at index 0) | non-zero | exact | code verification |
| Z1 | a2, a5 | same test: for `k = 0 .. 6`, `RotatingSector::modes(k, 0)` of F has the bits of `modal_analysis_harmonic` (eigenvalues, values, frequencies, pair splits, residuals, mode vectors, iterations, shift, unknowns, multiplicity, `rigid_free`, and `==`) | identical | ADR 0407 C3; tolerance table, "Bit-identity of default output" | identical | exact | unchanged default output |
| A3 | a3 | the mutations M3 and M4 below, each on a scratch copy | M3 caught by Q1, Q2 or Q3; M4 by Z1 | the acceptance ("each caught by one of them") | caught | exact | code verification |
| A4 | a4 | `git diff 8c1ff2d9 --stat -- crates` at the end lists only the new test file and its mutation patch | as stated | the acceptance ("no library change") | as stated | exact | unchanged default output |
| B1 | a5 | G1: `baseline_hashes` passes; the file unchanged | passes | rule 3; tolerance table, "Bit-identity of default output" | passes | exact | unchanged default output |
| B2 | a5 | R-2: every test of `si_rotating_cyclic` that is not ignored passes; L: `rcfd-fem --lib` passes | passes | rule 7; ADR 0905 (B2) | passes | exact | unchanged default output |

a0 is this table. No row is of kind validation: the item claims no agreement with a measured case.

Set-up assertions (a defective set-up, not a row; recorded and amended before any corrected run, rule 2): `Omega_P` finite
and positive (some pair mode has `p > 0`); no index count and not the full count is `None` (a zero pivot at `Omega_P`);
`modal_analysis_harmonic` of F does not fail at any index (if it does, Z1 does not decide).

Beside these, by rule 7: `python scripts/fmt_check.py rcfd-fem` and `cargo clippy -p rcfd-fem --release --all-targets --
-D warnings`, `cargo test -p rcfd-cli --release --test docs_site`, `python scripts/roadmap_proposals.py check` on the
proposal file, and `python scripts/process_report.py --check`. Each is made once; an output already shown is not made
again.

## Negative controls and planned mutations

| Id | Control (test) | Expected |
|---|---|---|
| NQ | T-Q: the sum of the index counts with each pair count halved (the count M3 would give) against the full count | differs (asserted; it follows from Q1 and Q2) |
| NZ | T-Z: `modal_analysis_harmonic` of F at `k = 0` with the explicit `Shift::Value(0.0)`, the general path's shift: an error, or a result not bit-identical to the automatic one | differs (asserted); what it gives is printed |

The mutations, each an exact replacement of a single occurrence in `crates/rcfd-fem/src/rotating.rs` with the texts of ADR
0407's `mutate.py` (as ADR 0905 ran them):

| Id | Mutation (site, line of 8c1ff2d9) | Must be caught by | ADR 0905 found |
|---|---|---|---|
| M3 (committed, rule 16) | line 1381: `Some(negative)` becomes `Some(negative / multiplicity)` | Q1, Q2 or Q3 | not caught |
| M4 | line 1330: `if omega == 0.0 {` becomes `if omega == 0.0 && false {` | Z1 | not caught |

M3 is committed as `crates/rcfd-fem/tests/si_rotating_cyclic_loss_rest_f1017.mutation.patch` (made with `git diff` on the
scratch copy), first line `# expect-fail: cargo test --release -p rcfd-fem --target-dir target/mutation --test
si_rotating_cyclic_loss_rest_f1017 q1_q3_pair_family_loss_count`, on one line in the file.

The mutations are applied by a script, one at a time, to a single `git archive` copy of the branch head (after the patch
commit) in the scratch folder, with a git repository made in it; the source is restored before the next, and the change is
checked with `git diff --stat` in the copy before each run; all are built in the copy's `target/mutation`. The unmutated copy
is run first. For each mutation, once: `cargo test -p rcfd-fem --release --target-dir target/mutation --no-fail-fast --test
si_rotating_cyclic_loss_rest_f1017 -- --nocapture --test-threads=2`. A mutation is caught by a row if that row prints
`MISSED` or `FAILS`, or if the test stops (a panic) inside the computation of that row's measure before the row prints. M3
is applied by `git apply` of the committed patch, and its first line's command is run there as well. Each log is checked for
a compile of `rcfd-fem`; a mutant that does not compile is not a run and is reported. Every committed
`crates/*/tests/*.mutation.patch` is checked to still apply to the branch head (`git apply --check`).

Both mutated lines are reached by the registered tests: line 1381 by T-Q (index `k_P` at `Omega_P` returns there), line 1330
by T-Z (every `modes(k, 0)`).

## Size

Size (agent): done; 0; 1; 0; 100000

(Expected done: both checks follow from a derivation, and both mutations are expected caught. No further registration
expected. One heavy run: the first release build of `rcfd-api` for G1 in a fresh target folder. No question expected.
Bytes to read: the reading list 42375, the test file's first 440 lines, the sites of `rotating.rs`, `cyclic.rs`, `mpc.rs`
and `eigen.rs`.)

## Decision rule

- **done** for F-1017 (the brief's rule): every row of the check table holds in its single registered run with no amendment;
  the defaults are bit-identical (Z1, A4, B1, B2); and M3 and M4 are each caught by a row the mutation table names for it.
- **partial**: otherwise: a row missed (recorded as a miss with its number and cause, held by rule 2 with its limit intact),
  a row met only after an amendment, a row not run, a set-up found defective, or a mutation not caught as required.
- **todo**: the new test file does not compile on main, or Q2 or Z1 missed with M3 and M4 both not caught.

## What is not covered

- A loss of stiffness of a pair family with stress stiffening on (D never loses stiffness with both effects on; ADR 0407's
  remaining question 2); Coriolis (F-499); other geometries, a pre-stress of an index other than 0, rigid sets.
- An explicit non-zero shift at rest: by the reading above it reaches both routes unchanged and cannot tell them apart where
  the reduced matrices are equal; it is not a row.
- The general path at a speed on a free sector (only rest is checked on F).

## Addendum 1: results (2026-11-30)

Commits: the registration 2d960349 (alone); the test file 9350cd02; the committed mutation M3, ac9b57bf (the patch file
only); this addendum with the proposal file. No library file changed, and nothing was amended. The registered runs R-1,
R-2, L and G1, with fmt and clippy, were made once each at ac9b57bf by one script (`run1.sh`, log `run1.log` in the scratch
folder). Before the run the test file was only compiled (`--no-run`) and formatted with `rustfmt`.

Derived set-up values, printed by the run: `Omega_P = 7518.3405` rad/s, `k_P = 1`. At `Omega_P` index 0 loses stiffness
with count 1, index 1 with count 2, indices 2 to 6 have modes. On the free sector F the automatic shift is `8.6365e5` at
`k = 0` and at `k = 1` (`rigid_free` true; two and four eigenvalues of order `-1e-7`, the rigid motions), and 0 at
`k = 2 .. 6`.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| Q0 | each | `k_P = 1`; `HarmonicLoss { harmonic: 1, multiplicity: 2, negative: Some(2) }` with the speed's bits | yes |
| Q1 | even, `>= 2` | 2 | yes |
| Q2 | equal | full rotor `Some(3)` = sum 3 (1 + 2) | yes |
| Q3 | each even | index 1: 2; indices 2 to 5: modes (0) | yes |
| Z0 | `!= 0` | `8.636525e5` | yes |
| Z1 | identical | `k = 0 .. 6`, every field by `to_bits`, `rigid_free` and `==` | yes |
| A3 | M3 by Q1, Q2 or Q3; M4 by Z1 | M3 by Q1, Q2, Q3; M4 by Z1 (below) | yes |
| A4 | the test file and its patch only | `git diff 8c1ff2d9 --stat -- crates`: `si_rotating_cyclic_loss_rest_f1017.rs` and `si_rotating_cyclic_loss_rest_f1017.mutation.patch` | yes |
| B1 | passes | `baseline_hashes` 3 passed, 1 ignored (its own); the file unchanged | yes |
| B2 | passes | `si_rotating_cyclic` 7 passed, 1 ignored (ADR 0407's record); `rcfd-fem --lib` 17 passed, 1 ignored | yes |
| NQ | differs | halved sum 2 against full count 3 | as expected |
| NZ | differs | `Shift::Value(0)` at `k = 0` on F refused: `lowest_eigenpairs`, "K + sigma M is not positive definite for sigma = 0", pivot `1.68e-4` of row 59 against `8.85e-4` | as expected |

`python scripts/fmt_check.py rcfd-fem`: 388 target files in 10 batches, exit 0. `cargo clippy -p rcfd-fem --release
--all-targets -- -D warnings`: exit 0. All 128 committed `*.mutation.patch` files apply to the branch head (`git apply
--check`), the new one included.

**Mutations** (one `git archive` copy of ac9b57bf with a git repository made in it, `run_mutations.py` in the scratch
folder, target `target/mutation` in the copy; `git diff --stat` showed `rotating.rs | 2 +-` before each run; one compile of
`rcfd-fem` in each mutant log; no mutant failed to compile; the unmutated copy passed first, 2 of 2; each run once; the copy
restored afterwards, status clean, and its `target/mutation` deleted):

| Id | Must be caught by | Caught by | As required |
| --- | --- | --- | --- |
| M3 loss count divided by the multiplicity (committed) | Q1, Q2 or Q3 | Q1 (count 1), Q2 (sum 2 against 3), Q3; the patch's own command failed (exit 101) | yes |
| M4 zero-speed shortcut removed | Z1 | Z1 at `k = 0` and `k = 1`: the general path reports `LossOfStiffness { speed: 0, negative: None }` (a zero pivot of `count_below` on the singular `K_r`); `k = 2 .. 6` hold | yes |

**Deviations.** None. No check was run more than once; no limit, test or golden was changed.

What was not run: nothing registered was left out. `cargo test -p rcfd-cli --release --test docs_site`, `python
scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check` are run after this addendum is
committed, and their results are in the report to the lead.

Size (actual): done; 0; 1; 0; 95000

**Decision by the registered rule: done.** Every row holds in its single registered run with no amendment; the defaults
are bit-identical (Z1, A4, B1, B2); M3 is caught by Q1, Q2 and Q3, and M4 by Z1.

## For the lead: roadmap entries

> Proposed status: done.

> ADR 0914, 2026-11-30, done: two new checks of RotatingSector on the disc D, no library change; at Omega_P = 7518.34 rad/s (the min-max loss speed of the pair families) the pair family k = 1 loses stiffness with count 2 and the full rotor's count 3 equals the sum over the indices; on the free sector the rest modes at the automatic shift 8.64e5 have the bits of modal_analysis_harmonic at every index; ADR 0407's M3 and M4 are caught (M3 committed), baseline_hashes pass.
