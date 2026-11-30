# ADR 0898: F-582 registration: ADR 0495's checks of the viscoelastic material in the damped modes, run as registered with no amendment

Status: **REGISTERED 2026-11-30, written before any code of F-582 under this registration and before any run of its
checks.** Before this text nothing of this registration was written, compiled or run: the files under "What was read"
were read, and the estimates below are the measured numbers of ADR 0495's Addendum 1, not measured again. Results go in
the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f582-viscoelastic-damped-modes-unamended.md` ([the brief](briefs/f582-viscoelastic-damped-modes-unamended.md))
and follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch
`f582-viscoelastic-damped-modes-unamended`, at the brief's commit a6577eba (equal to `origin/main` when this was
written). Scratch folder `E:/projects/cfd/w49i-work/f582-viscoelastic-damped-modes-unamended-scratch`. This is a further
registration of roadmap item F-582; its parent is
[ADR 0495](0495-f582-registration-viscoelastic-material-in-the-damped-modes-at-a-reference-frequency.md), whose checks it
runs again. The file name follows the form of [ADR 0893](0893-f384-registration-adr-0436-checks-run-unamended.md).

## The item and the lead's decision

The acceptance of F-582 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. The damped modes take a viscoelastic material at a reference frequency given in the options: the undamped basis from the storage shear and bulk moduli at that frequency and the loss stiffness of their loss moduli projected on it. On the 40-element rod of ADR 0491 (rod A) with the reference frequency at its first resonance, the first damped root equals the root of the discrete chain with the complex modulus at that frequency within 1e-8 relative, and its loss factor 2 |Re lambda|/Im lambda equals E''/E' at that frequency within 1e-2 relative (first order in the loss). Models without the material keep their bits.

Its gap: "Mutation MU7 (J2 refusal on the clone) is uncaught and proposed equivalent to the refusal in modal_analysis.
Per-mode reference frequency and the truncated-basis error of a general 3-D model were left as follow-ups (F-586)."

The lead's decision of 2026-11-29 (in the brief): ADR 0495's checks are run again on main, with MU7 declared equivalent
before any run, with its reason (the J2 refusal it removes is repeated in `modal_analysis`), outside the decision rule
unless a registered check tells it apart, and with no amendment, as ADRs 0855, 0856 and 0874 did for F-683, F-633 and
F-528, on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always). The scope ADR 0495
names as not covered (the per-mode reference frequency, the truncated-basis error of a general model: F-586,
[ADR 0520](0520-f586-registration-viscoelastic-damped-modes-at-each-roots-own-frequency.md)) is not this work's.

ADR 0495's clauses are kept as it numbered them (its section "What F-582 asks"): a0 every limit registered; a1 the damped
modes take the material at a reference frequency given in the options; a2 the basis from the storage moduli and the loss
stiffness from the loss moduli projected on it; a3 rod A at its first resonance, the first root against the discrete
chain with `E*(omega_ref)` within `1e-8`; a4 its loss factor against `E''/E'` within `1e-2`; a5 models without the
material keep their bits.

## What was read

AGENTS.md; the rules (version 6, in full); the brief (in full); ADR 0495 in full (clauses and readings, arithmetic 1 to
6, D1 to D5, the check table, MU1 to MU7, the decision rule, the limits, Addendum 1 and its remaining questions); ADR
0893 in full, for the form; ADR 0798's X3 row, its mutation table and its amendment 2 (for the corrected X3 test). On
main (a6577eba): `crates/rcfd-fem/tests/sa_damped_visco.rs` (614 lines, in full; last changed by 48da159c, ADR 0495),
`crates/rcfd-fem/tests/sa_damped_visco_default_bits.rs` (153 lines, in full; last changed by db105e2d, ADR 0495 B0),
`crates/rcfd-fem/src/damped.rs` lines 480 to 800 (`shear_matrix`, `bulk_matrix`, `viscoelastic_reference`, the entry of
`damped_modes` to the quadratic solve; last changed by 6c2e3cf9, F-630), `model.rs` `check_elements` (the material
refusals) and the `check_supported*` family, `modal.rs` `modal_analysis_with` (line 203: it calls
`check_supported_with_materials`), `hex8x.rs` `element_stiffness_for`, and
`crates/rcfd-fem/tests/sa_shells_linear_dynamics_f630.rs` lines 1455 to 1470 and 1545 to 1670 (the X3 rows). ADR 0495's
mutation script `w49i-work/f582-scratch/mutate.py` (the exact texts of MU1 to MU7, reused below). The tolerance table
[tolerances.md](../process/tolerances.md); `verify_patch` of `scripts/push_main.py`; the committed `*.mutation.patch`
files of `crates/rcfd-fem/tests/` (none beside `sa_damped_visco.rs`); the roadmap entry of F-582 (by a script).

No arithmetic was done for this registration beyond the margins of the check table.

## What main holds of ADR 0495's checks

`damped.rs` has changed since ADR 0495's run (48da159c): F-586 (ADR 0520) added the own-frequency set-up, ADR 0525 the
refusal of the Incompatible formulation with a viscoelastic material, F-620 (ADR 0555) the hyperelastic material on the
linear paths, F-630 (ADR 0798) the shells option, whose entry check now reads `if options.shells && visco.is_none() {
check_supported_shells } else { check_supported }`. The two test files are unchanged since ADR 0495. This run is
therefore the first run of ADR 0495's checks on the code as it stands.

- **SU, DA, DAm, LA, LAx, DB, LB, LBx, DC, LC, LCx, DE, DF, C0, P1, RV1, NC1 to NC3, RF (i) to (vii)**: the single test
  `f582_checks` of `sa_damped_visco.rs` (line 354), not ignored, as registered. Each row prints its value and `met` or
  `MISSED`, and the test fails at its end if any row missed.
- **N1** (B0): `n1_default_bits_of_the_base` of `sa_damped_visco_default_bits.rs` (line 99), not ignored.
- **N2**: `baseline_hashes`.
- **N3** of ADR 0495 (`cargo test -p rcfd-fem --release`, the whole crate) is a whole crate's integration tests, which
  rule 7 of version 6 says an agent does not run (the lead's push script and the full run do). It is registered here as
  the crate's `--lib` tests (L) and the named test files that exercise the paths ADR 0495 changed: the existing
  `sa_harmonic_visco.rs` (its DM1 refusal, which ADR 0495's N3 names) and `sa_damped.rs` (the damped modes of ADR 0450).
  No new test is written: every clause a1 to a5 has its test on main.

## Design

No design of its own. The design is ADR 0495 D1 to D5; the code is the library on main and the test files on main, none
changed. The only file added under `crates/` is the committed mutation patch.

## Checks

The registered runs, each once, in the worktree with `CARGO_TARGET_DIR` set to the scratch folder's `target` and
`CARGO_BUILD_JOBS=8`, at the commit that adds the mutation patch:

1. T-1: `cargo test -p rcfd-fem --release --test sa_damped_visco -- --nocapture`.
2. T-2: `cargo test -p rcfd-fem --release --test sa_damped_visco_default_bits -- --nocapture`.
3. T-3: `cargo test -p rcfd-fem --release --test sa_harmonic_visco --test sa_damped`.
4. T-X: `cargo test -p rcfd-fem --release --test sa_shells_linear_dynamics_f630 x3_refusals_with_the_option_corrected --
   --exact --nocapture` (the unmutated run of MU7's second catcher, below).
5. L: `cargo test -p rcfd-fem --release --lib`; G1: `cargo test -p rcfd-api --release --test baseline_hashes`.

Every limit is ADR 0495's, unchanged; estimates are its measured numbers; margins are limit over estimate (for a lower
limit, estimate over limit), 1 for exact rows. Lines are those of the call that records the row in `sa_damped_visco.rs`
unless another file is named. Every aggregated error is required finite (a NaN is a miss, as ADR 0495 registered).

| Id | Clause | Check (line) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| SU | a3 set-up | line 362: `mu_1` of the test's inverse iteration against the library's first undamped eigenvalue, relative | `<= 1e-9` | ADR 0495 SU; tolerance table, "Agreement with a closed form" (exact for the discrete problem) | `4.25e-14` | 2.4e4 | code verification |
| DA | a3 | line 379 (basis 6): rod A, first root against `lambda_ref`, relative | `<= 1e-8` | the acceptance ("within 1e-8 relative"); ADR 0495 DA | `2.54e-14` | 3.9e5 | code verification |
| DAm | a3 | line 379 (bases 2 and 39): the same | each `<= 1e-8` | as DA | `2.60e-14`, `2.24e-14` | 3.8e5, 4.5e5 | code verification |
| LA | a4 | line 386: rod A, `abs(2 abs(Re lambda)/Im lambda - eta)/eta` | `<= 1e-2` | the acceptance ("within 1e-2 relative"); ADR 0495 LA | `6.24e-4` | 16 | code verification |
| LAx | a4 | line 392: rod A, against `2 tan(atan(eta)/2)` | `<= 1e-8` | ADR 0495 LAx; tolerance table, "Same discrete problem by two routes" | `7.8e-14` | 1.3e5 | code verification |
| DB, LB, LBx | a1, a2 | lines 379, 386, 392: rod B (unequal weights) | `1e-8`, `1e-2`, `1e-8` | ADR 0495 DB, LB, LBx | `1.36e-14`, `5.30e-4`, `9.4e-14` | 7.4e5, 19, 1.1e5 | code verification |
| DC, LC, LCx | a1, a2 | lines 379, 386, 392: rod C (shear) | `1e-8`, `1e-2`, `1e-8` | ADR 0495 DC, LC, LCx | `1.21e-14`, `1.64e-3`, `6.9e-14` | 8.3e5, 6.1, 1.4e5 | code verification |
| DE | a2 | lines 426, 434: the 6x2x2 cantilever, six roots exist; the six lowest against the elastic model with `Constant(E''/E')` | six; `<= 1e-9` | ADR 0495 DE; tolerance table, "Same discrete problem by two routes" | six; `1.05e-13` | 1; 9.5e3 | code verification |
| DF | a1 | line 447: rod B with a WLF shift at 383 K against `tau a_T` unshifted | `<= 1e-12` | ADR 0495 DF; tolerance table, "Same discrete problem by two routes" (rounding only) | `1.19e-16` | 8.4e3 | code verification |
| C0 | a1 | line 458: a material without terms against the elastic base | `<= 1e-12` | ADR 0495 C0; as DF | 0 | exact | code verification |
| P1 | a1 | line 468: rod B, `threads(1)` and `threads(4)`, roots and shapes | bits equal | ADR 0495 P1; tolerance table, "Bit-identity of default output" | equal | 1 | code verification |
| RV1 | a2 (D4) | line 489: rod B with a ground dashpot and the residual vectors | runs, every root finite | ADR 0495 RV1 | runs, basis 5 | 1 | code verification |
| RF (i) to (vii) | a1 | lines 545, 550, 556 (three values), 564, 574, 594, 611 | each refused as ADR 0495 RF states | ADR 0495 RF, D1 | all as stated | 1 | code verification |
| N1 | a5 | `sa_damped_visco_default_bits.rs` line 151: the five B0 digests | equal | the acceptance ("keep their bits"); rule 3; ADR 0495 D5 | equal | 1 | unchanged default output |
| G1 | a5 | `baseline_hashes` passes; the file unchanged | passes | rule 3; ADR 0495 N2 | passes | 1 | unchanged default output |
| L | a5 | `cargo test -p rcfd-fem --release --lib` | passes | rule 7; ADR 0495 N3 | passes | 1 | unchanged default output |
| T-3 | a5 | `sa_harmonic_visco` and `sa_damped`, every test that is not ignored | passes | ADR 0495 N3 | passes | 1 | unchanged default output |
| S1 | a5 | `git diff a6577eba --stat -- crates` at the end lists only `crates/rcfd-fem/tests/sa_damped_visco.mutation.patch` | as stated | rule 3 | as stated | 1 | unchanged default output |

Clause a0 is this table. No row is of kind validation: the item claims no agreement with a measured case.

Beside these, by rule 7: `python scripts/fmt_check.py rcfd-fem` and `cargo clippy -p rcfd-fem --release --all-targets --
-D warnings` (the crate whose `tests/` gets the patch file; no source of it changes), `cargo test -p rcfd-cli --release
--test docs_site`, `python scripts/roadmap_proposals.py check` on the proposal file, and `python scripts/process_report.py
--check`. Each is made once; an output already shown is not made again.

## Negative controls and planned mutations

Controls, ADR 0495's, with their expectations (all in `f582_checks`):

| Id | Check (line) | Expected | Estimate |
|---|---|---|---|
| NC1 | line 505: rod A with `omega_ref = 0.5 omega_c` against `lambda_ref` of `omega_c` | `>= 5e-3` | `1.59e-2` |
| NC2 | line 519: the lossless elastic rod, its loss factor against `eta` | `>= 0.5` | 1.0 |
| NC3 | line 531: rod B, the one-part modulus `E*/E_0` against the right `lambda_ref` | `>= 5e-3` | `1.83e-2` |

The mutations are ADR 0495's MU1 to MU7, with the replacement texts of its `mutate.py`, each an exact text replacement of
a single occurrence in `crates/rcfd-fem/src/damped.rs` (lines of a6577eba). MU7's text is adapted to the entry check as
F-630 left it (the text of ADR 0495's script no longer occurs); its effect is the same: on the clone of a model with a
viscoelastic material, `check_supported` is not called.

| Id | Mutation (site) | Must be caught by |
|---|---|---|
| MU1 (committed, rule 16) | line 763: `h[i] += p[i];` becomes `h[i] += 0.0 * p[i];` (the loss stiffness `H_v` dropped) | at least one of LA, LB, LC, LAx, DA |
| MU2 | line 551: the clone keeps the instantaneous base (`base.as_ref().clone()` in place of the storage material) | at least one of DA, DB, DC, DE |
| MU3 | line 539: `omega/(2 pi)` passed to `complex_moduli` | at least one of DA, DB, DC, DE |
| MU4 | line 552: shear and bulk loss moduli swapped in `D''` | at least one of DB, DC |
| MU5 | line 539: the temperature not passed to `complex_moduli` (`None`) | DF (the solve is refused: the test stops at the `unwrap` inside DF) or RF (iv) |
| MU6 | line 552: `D''` from the storage moduli (`.re` for `.im`) | at least one of LA, LB, LC |
| MU7 | lines 585 to 587: `} else { model.check_supported()?; }` becomes `} else if visco.is_none() { model.check_supported()?; }` | declared equivalent (below); counted caught if RF (vii), or T-X's row `X3 <kind> viscoelastic: damped at a reference` (`sa_shells_linear_dynamics_f630.rs` line 1656), tells it apart |

**MU7 declared equivalent, before any run.** The refusal ADR 0495 named for it, a J2 material beside the viscoelastic
one (RF (vii)), is made again by `modal_analysis` (`modal.rs` line 203, `check_supported_with_materials`, which refuses J2
with the same variant, location and package), so RF (vii) is expected not to see MU7, as ADR 0495 found. The reading of
the code also shows that the mutant removes more than the J2 refusal: `check_supported` refuses what
`check_supported_with_materials` takes (Beam2, Shell4 and Shell3 blocks, the orthotropic and the tabulated material on
solids), so a model that has such a block or set beside the viscoelastic material reaches the solve under the mutant.
ADR 0798's X3 has a row of that kind (a viscoelastic shell model with the shells option and a reference frequency,
refused naming an element kind), and it is registered here as a second catcher of MU7: T-X is run once on the unmutated
code (expected to pass) and once on the MU7 mutant. If RF (vii) or that X3 row prints `MISSED` on the mutant (or the test
stops inside that row's call), MU7 is caught and counted as such; if neither does, MU7 is recorded as not caught and,
as the brief decides, stays outside the decision rule. That X3 row is not a check of F-582's acceptance; its other rows
are ADR 0798's and count for nothing here.

MU1 is committed as `crates/rcfd-fem/tests/sa_damped_visco.mutation.patch` (made with `git diff`), first line
`# expect-fail: cargo test --release -p rcfd-fem --target-dir target/mutation --test sa_damped_visco f582_checks`, on
one line in the file.

The mutations are applied by a script, one at a time, to a single `git archive` copy of the branch head (after the patch
commit) in the scratch folder, the source restored before the next and the change checked with `git diff --stat` in the
copy (a git repository made there for that), all built in the copy's `target/mutation`. The unmutated copy is run first.
For each mutation, once: `cargo test -p rcfd-fem --release --target-dir target/mutation --test sa_damped_visco --
--nocapture`; for MU7 and the unmutated copy also `cargo test -p rcfd-fem --release --target-dir target/mutation --test
sa_shells_linear_dynamics_f630 x3_refusals_with_the_option_corrected -- --exact --nocapture`. The rows that print
`MISSED`, the failed assertions and the panics are recorded. A mutation is caught by a row if that row prints `MISSED`,
or if the test stops (a panic, an `unwrap` of a refused call) inside the computation of that row's measure before the
row prints. MU1 is applied in the copy by `git apply` of the committed patch, and its first line's command is run there
as well. A mutant that does not compile is not a run and is reported. Separately, every committed
`crates/*/tests/*.mutation.patch` is checked to still apply to the branch head (`git apply --check`).

## Size

Size (agent): done; 0; 1; 0; 130000

(Expected done: the test files are those on main, unchanged since ADR 0495's run, and MU7 is outside the rule by the
brief; the risk is the library change since then, which this run is the first to check. One heavy run: the first
release build of `rcfd-fem` and `rcfd-api` in a fresh target folder, and the mutants' builds in the copy. No question for
the maintainer expected. Bytes to read: the reading list 41111, the two test files, the part of `damped.rs`, the X3 rows,
ADR 0893.)

## Decision rule

- **done** for F-582 (the brief's rule): every row of the check table holds in its single registered run with no
  amendment of this registration; NC1 to NC3 as expected; the defaults bit-identical (N1, G1, L, T-3, S1); and each of
  MU1 to MU6 caught as the mutation table requires. MU7 is outside the rule (declared equivalent above); caught or not, it
  is recorded as it came out.
- **partial**: otherwise: a row missed (recorded as a miss with its number and cause, held by rule 2 with its limit
  intact through an amendment), a row met only after an amendment, a row not run, or one of MU1 to MU6 not caught as
  required.
- **todo**: the checks could not be run (the test files do not compile on main).

## Open questions for the maintainer

1. **The refusals that MU7 removes beyond J2.** On the damped modes with a reference frequency, a Beam2 block, or an
   orthotropic or tabulated material on another set, beside the viscoelastic material, is refused by `check_supported`
   on the clone and by nothing else; no check of F-582 builds such a model (ADR 0798's X3 covers the shell case only).
   Options: (a) leave it, the refusal being correct on main and the scope ADR 0495 registered being J2 only; (b) a small
   follow-up under F-582 (rule 13) that registers refusal rows for those models, which would make a mutant like MU7
   caught; (c) the same rows folded into F-586's next registration. Recommended: (b), as it is a test of existing
   behaviour with no library change; it is not this work's (the brief allows a new test only for a clause without one).

The scope questions of ADR 0495 (its remaining questions 2 to 4: a case-file key, the per-mode reference frequency, the
truncated-basis error) are settled by the brief and F-586 and are not reopened.

## What is not covered

- What ADR 0495 lists under "Limits (not covered)", and F-586's scope.
- ADR 0495's N3 in its whole-crate form (rule 7); its parts are L and T-3.
- The other rows of ADR 0798's X3 (T-X is run only as the second catcher of MU7).

## Addendum 1: results (2026-11-30)

Commits: the registration 06600446 (alone); the committed mutation MU1, 23206ed5 (the patch file only); this addendum with
the proposal file. No library or test file changed, and nothing was amended. The registered runs T-1, T-2, T-3, T-X, L
and G1, with fmt and clippy, were made once each at 23206ed5 by one script (log
`f582-viscoelastic-damped-modes-unamended-scratch/run1.log`).

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| SU | `<= 1e-9` | `4.2470e-14` | yes |
| DA | `<= 1e-8` | `2.5392e-14` | yes |
| DAm (2; 39) | each `<= 1e-8` | `2.5964e-14`; `2.2434e-14` | yes |
| LA | `<= 1e-2` | `6.2422e-4` | yes |
| LAx | `<= 1e-8` | `7.8320e-14` | yes |
| DB, LB, LBx | `1e-8`, `1e-2`, `1e-8` | `1.3649e-14`, `5.3021e-4`, `9.4170e-14` | yes |
| DC, LC, LCx | `1e-8`, `1e-2`, `1e-8` | `1.2097e-14`, `1.6382e-3`, `6.8748e-14` | yes |
| DE | six; `<= 1e-9` | 6 and 6; `1.0465e-13` | yes |
| DF | `<= 1e-12` | `1.1940e-16` | yes |
| C0 | `<= 1e-12` | 0 | yes |
| P1 | bits equal | equal | yes |
| RV1 | runs, finite | `Ok(5)`, finite | yes |
| RF (i) to (vii) | as stated | each refused as stated (nine rows met; (vii): `material J2 (material 0, element set 'left') ...`, package of ADR 0475) | yes |
| N1 | five digests equal | equal (`0xd071d11aef346d4c`, `0x4424e4cefce5dd90`, `0x97eb302c1fe43396`, `0xa487b7bb9d5cb769`, `0x075f6394d355e482`) | yes |
| G1 | passes | 3 passed, 1 ignored (its own); the file unchanged | yes |
| L | passes | `rcfd-fem --lib` 17 passed, 1 ignored (its own known miss of ADR 0806) | yes |
| T-3 | passes | `sa_damped` 7 passed, `sa_harmonic_visco` 4 passed | yes |
| S1 | the patch file only | `git diff a6577eba --stat -- crates`: `crates/rcfd-fem/tests/sa_damped_visco.mutation.patch`, 14 lines | yes |

Rods: `eta` 0.05 (A), 0.046077 (B), 0.081081 (C); loss factors 0.049969, 0.046053, 0.080948; first roots
`-49.463 + 1979.763 i` (A), `-52.988 + 2301.192 i` (B), `-48.999 + 1210.633 i` (C), as ADR 0495's run.

| Control | Expected | Measured | As expected |
| --- | --- | --- | --- |
| NC1 | `>= 5e-3` | `1.5914e-2` | yes |
| NC2 | `>= 0.5` | 1.0 | yes |
| NC3 | `>= 5e-3` | `1.8269e-2` | yes |

T-1: 1 passed. T-X (unmutated): 1 passed, both rows `X3 <kind> viscoelastic: damped at a reference` met (`element kind
Shell4 (block 0)`, `Shell3 (block 0)`). `python scripts/fmt_check.py rcfd-fem`: 386 target files in 10 batches, exit 0.
`cargo clippy -p rcfd-fem --release --all-targets -- -D warnings`: exit 0. All 112 committed `*.mutation.patch` files
apply to the branch head (`git apply --check`), the new one included.

**Mutations** (one `git archive` copy of 23206ed5 with a git repository made in it, `mutate.py` in the scratch folder,
target `target/mutation` in the copy; `git diff --stat` showed one changed line of `damped.rs` before each run and an
empty diff after each restore; every mutant compiled; the unmutated copy passed T-1 and T-X first; each run once; logs
`mut_*.log`; the copy's `target/mutation` deleted afterwards):

| Id | Must be caught by | Caught by | As registered |
| --- | --- | --- | --- |
| MU1 `H_v` dropped (committed) | one of LA, LB, LC, LAx, DA | DA (2.50e-2), DAm, LA, LAx (1.0), DB, LB, LBx, DC, LC, LCx, DE (5.53e-2); the patch's own command failed (exit 101) | yes |
| MU2 basis from the instantaneous base | one of DA, DB, DC, DE | DA (2.47e-2), DAm, DB, DC, DE, every L row | yes |
| MU3 `omega/(2 pi)` | one of DA, DB, DC, DE | DA (2.97e-2), DAm, DB, DC, DE, every L row | yes |
| MU4 shear and bulk loss moduli swapped | one of DB, DC | DB (1.04e-3), DC (1.12e-2), also DA (1.39e-3), DE and every L row, as ADR 0495 found for DA | yes |
| MU5 temperature dropped | DF or RF (iv) | DF: the test stopped at the `unwrap` of DF's first call (key `temperature`), after DE printed met | yes |
| MU6 `D''` from the storage moduli | one of LA, LB, LC | LA (15.6), LB, LC, every D row, DE, C0 | yes |
| MU7 `check_supported` skipped on the clone | declared equivalent; RF (vii) or the X3 row | **not caught**: T-1 passed (RF (vii) met: `modal_analysis` makes the same J2 refusal); T-X passed: both X3 rows met, the shell model now refused by the element routines (`element 0: element kind Shell4 (element routines) ...`) instead of the entry check, which the row's test (item `element kind`) does not tell apart | outside the rule |

**Deviations.** None. No check was run more than once; no limit, test or golden was changed.

What was not run: nothing registered was left out. ADR 0495's N3 in its whole-crate form (rule 7; registered as L and
T-3). `cargo test -p rcfd-cli --release --test docs_site`, `python scripts/roadmap_proposals.py check` and `python
scripts/process_report.py --check` are run after this addendum is committed, and their results are in the report to the
lead.

Size (actual): done; 0; 1; 0; 140000

**Decision by the registered rule: done.** Every row of the check table holds in its single registered run with no
amendment; NC1 to NC3 as expected; the defaults bit-identical (N1, G1, L, T-3, S1); each of MU1 to MU6 caught as
required. MU7 was not caught by RF (vii) nor by the X3 row; it stays outside the rule as declared before the run.

### Open questions for the maintainer

1. As registered (question 1 above), now with the run's finding: under MU7 a shell model is still refused, later and by
   another message, and the Beam2 block or orthotropic second set beside a viscoelastic material is not tried by any
   check. Options (a), (b), (c) as above. Recommended: (b), a follow-up under F-582 by rule 13 that registers refusal rows
   for those models by their entry message; it adds no acceptance clause, so it does not hold F-582's status.

## For the lead: roadmap entries

> Proposed status: done.

> ADR 0898, 2026-11-30, done: ADR 0495's checks run again on main as registered, no amendment and no change of library or test, MU7 declared equivalent before the run; rod A's first root equals the discrete chain's with E*(omega_ref) within 2.5e-14 (limit 1e-8, bases 2, 6 and 39), its loss factor E''/E' within 6.2e-4 (limit 1e-2); rods B and C, the 3-D cantilever (1.0e-13), the shift and every refusal as registered; B0 digests and baseline hashes unchanged; MU1 to MU6 caught, MU7 not caught (the J2 refusal repeated in modal_analysis), outside the rule.

## Answers of the maintainer (2026-11-30), written by the lead

Taken by the lead on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always): the open question: option (b). F-1015 adds the refusal rows MU7 also unguards.

Merged at eeaa8025.
