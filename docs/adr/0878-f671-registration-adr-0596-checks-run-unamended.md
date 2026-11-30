# ADR 0878: F-671 registration: ADR 0596's checks of the contributions about a nonlinear state on the buckling and direct harmonic paths, run as registered with no amendment

Status: **REGISTERED 2026-11-29, written before any code of F-671 under this registration and before any run of its
checks.** Before this text nothing of this registration was written, compiled or run: the files under "What was read"
were read and the numbers below are taken from ADR 0596's Addendum 1, not measured again. Results go in the addenda at the
end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f671-nonlinear-state-contributions-unamended.md`
([the brief](briefs/f671-nonlinear-state-contributions-unamended.md)) and follows `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 6. Branch `f671-nonlinear-state-contributions-unamended`, at the brief's
commit 519cfb3c (equal to `origin/main` when this was written). Scratch folder
`E:/projects/cfd/w49i-work/f671-nonlinear-state-contributions-unamended-scratch`. This is a further registration of roadmap
item F-671; its parent is
[ADR 0596](0596-f671-registration-contributions-about-a-nonlinear-state-on-the-buckling-and-direct-harmonic-paths.md),
whose checks it runs again.

## The item and the lead's decision

The acceptance of F-671 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. tangent_buckling_factors and DirectHarmonic::about_state take the tangents of the driver's contributions (a follower pressure) at the state; their factors and responses agree with central differences of the nonlinear residual including the follower force within 1e-6, and with no contribution given they equal the paths of ADR 0590 in every bit.

Its gap: "Every numeric limit is met; what remains is the maintainer's call to close it, because the mutation evaluating
the load-factor derivative at u = 0 was caught only by a check added in a post-run amendment (later checked blind by
F-677, done recommended)."

The lead's decision of 2026-11-29 (in the brief): ADR 0596's checks are run again on main, with the check that caught that
mutation (RNq2, ADR 0596 amendment 1) registered from the start as its catcher and no amendment, as ADRs 0855, 0856 and 0874
did for F-683, F-633 and F-528, on the maintainer's standing instruction of 2026-11-26 (go with the recommended option
always). ADR 0596's clauses are kept: **a0** every limit registered; **a1** the buckling path about a state takes the
contributions' tangents at the state; **a2** the same for the direct harmonic path; **a3** the buckling factors agree with
central differences of the nonlinear residual including the follower force within `1e-6`; **a4** the harmonic responses
likewise within `1e-6`; **a5** with no contribution both equal the paths of ADR 0590 in every bit. What ADR 0596 lists as
not covered is not this work's (the brief).

Disclosed: this run is not blind. ADR 0596's Addendum 1 gives the value of every check below on the same code, and the
value of RNq2 under mutation MC (`8.3e-5`). The point of this registration is that RNq2 is named as MC's catcher before
the run, which ADR 0596 could not do.

## What was read

AGENTS.md; the rules (version 6, in full); the brief (in full); ADR 0596 in full (the acceptance and clauses a0 to a5, D1 to
D5, the arithmetic, the checks, the mutations MA to MF, the decision rule, amendment 1 with RNq2, Addendum 1 with its
diagnosis of MC, its remaining questions and roadmap entries); the test file on main
`crates/rcfd-fem/tests/sa_state_contributions_f671.rs` in full (747 lines);
[ADR 0874](0874-f528-registration-adr-0543-checks-run-unamended.md) for the form; the rows of ADR 0599's mutation table
and Addendum 1 (F-677, the blind check, its MC caught by BFD at `1.69e-4`) and the head and test names of
`crates/rcfd-fem/tests/sa_state_contributions_f677.rs`; `crates/rcfd-fem/src/follower.rs` at the sites of the mutations
(`symmetric_negative`, lines 330 to 344; `tangent_buckling_factors`, `contribution_triplets` and
`tangent_buckling_factors_with`, lines 601 to 673); `crates/rcfd-fem/src/harmonic_direct.rs` at `about_state_with`, lines
905 to 935; `add_triplets` of `crates/rcfd-fem/src/nonlinear.rs` (lines 1645 to 1669: it adds in place where the pattern
holds the entry); [the tolerance table](../process/tolerances.md); `verify_patch` of `scripts/push_main.py`; the list of
committed `*.mutation.patch` files under `crates/rcfd-fem/tests/` (none for this test file); the roadmap entries of F-671
and F-677 (by a script).

No arithmetic was done for this registration beyond the margins of the check table (limit over ADR 0596's measured
number, or for a lower bound the measured number over the limit).

## Design

No design of its own. The design is ADR 0596 D1 to D4 (the buckling pencil with the contributions' tangents and their
load-factor derivative, the harmonic operator with the contributions' tangents in the undamped part and the Rayleigh
stiffness, the central-difference measures, the set-ups); the code is the library on main and the test files on main,
none changed. No new test is written: every clause of the acceptance has a test on main (the table below gives the
assertion of each), and RNq2, which ADR 0596 added by amendment, is on main as `free_edged_bar_rayleigh_check` (line 702)
and is registered here from the start.

### The models (named before the run)

As the test file builds them: the ring `ring_model()` (line 89; ADR 0480's quarter ring, `R = 1`, `T = BW = 0.1` m,
1 x 24 x 1 Hex20, SVK steel, symmetry planes and the plane held) under `FollowerPressure::new(&ring, "xmax", P_R)`,
`P_R = 2.5e6` Pa (line 80), its state from `follower_state` (line 210, `NewtonOptions::new(4)`), its pre-stress
`dead_prestress` (line 104, the dead pressure); the harmonic load `node_load(&ring, "ymin", 0, 1e3)` (line 448) at
`0.5 w_1` undamped and `1.5 w_1` with `rayleigh(1.0, 1e-5)`; ADR 0590's bars `bar(Some(-250.0))` (Bar C NH, line 562) and
`bar(Some(4e3))` (Bar S NH, line 586); Bar F `bar(None)` with `FollowerPressure::new(&model, "xmax", 9e3)` and
`NewtonOptions::new(10).unsymmetric(true)` (lines 704 to 714). The measures are `State::d4`, `State::d4g` (lines 141 to
159, `a = 1e-4`), `buckling_measures` (line 265), `harmonic_error` (line 374) and `response_difference` (line 409).

### The tests of the run

All tests of `sa_state_contributions_f671.rs` (none is ignored):

- T-B `ring_buckling_about_the_pressurised_state` (line 291): S0r, BT0r, BFD, B0c, P1c, NBc, NB2c, the record BFVr.
- T-H `ring_harmonic_about_the_pressurised_state` (line 420): S0r, HT0r, HFD, H0c, NHc, NH2c.
- T-E `no_contribution_equals_the_adr_0590_paths` (line 558): E0, and it prints the E1 hash (line 611).
- T-R `free_edged_bar_records` (line 618): the records S0b, RNq, RNv, RNa, RNh (it fails only if a record's call fails
  in a way its code does not print; records are not checks).
- T-Q `free_edged_bar_rayleigh_check` (line 702): S0b, the set-up of RNq2 (line 730), RNq2.

Each row prints its number and `met` or `MISSED` (`Checks::at_most`, `at_least`, `holds`, lines 38 to 66) before the test's
one assertion (`Checks::finish`, line 67), so a miss of one row does not hide the others of its test. Every measure is
tested finite before its limit (`value.is_finite() && ...`, lines 39 and 49): row F1.

## Checks

The registered run is, once, in the worktree with `CARGO_TARGET_DIR` set to the scratch folder's `target`:

`cargo test -p rcfd-fem --release --test sa_state_contributions_f671 -- --test-threads=1 --nocapture`

then once, together, the existing files of B2:

`cargo test -p rcfd-fem --release --test sa_state_contributions_f677 --test sa_hyper_state_paths_f669 --test sa_follower --test sa_follower_default_bits --test sa_harmonic_direct --test sa_harmonic_direct_bm --test sa_harmonic_direct_bm_default_bits --test sa_harmonic_direct_tp --test sa_harmonic_direct_tp_default_bits -- --test-threads=1`

and once each `cargo test -p rcfd-fem --release --lib` (B2) and `cargo test -p rcfd-api --release --test baseline_hashes`
(B1). Ignored tests of those files are not run (rule 2 holds them).

Every limit is ADR 0596's, unchanged. Estimates are ADR 0596's measured numbers of its registered runs (largest over the
rows of the check; for a lower bound the smallest); margins are limit over estimate, or estimate over limit for a lower
bound. The line is that of the call that records the row in the test file.

| Id | Clause | Check (test, line) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| S0r | a0 (set-up) | the ring's nonlinear solve under the follower pressure converges (T-B and T-H, `follower_state` line 225) | `Ok` | ADR 0596 S0r | 4 steps, max `u` `1.316e-4` m | 1 | code verification |
| BT0r | a1 (set-up) | `tangent_buckling_factors_with` at `u*` with `[&fp]`, at `u = 0` with `[&fp]`, `tangent_buckling_factors` at `u*`, `follower::buckling_factors`: `Ok`, 2 positive factors, residuals `<= 1e-10`, not exhausted (T-B, lines 328 to 331) | `Ok` | ADR 0596 BT0r; tolerance table, "Linear and eigenvalue solver residual" | worst residual `4.1e-11` | 2.4 | code verification |
| BFD | a1, a3 | `max_i` relative difference of the Rayleigh measure `mu_FD,i` from the factor `mu_i` at `u*` (T-B, line 349) | `<= 1e-6` | the acceptance of F-671 | `2.04e-11` | 4.9e4 | code verification |
| B0c | a1 | at zero load with `[&fp]` against `follower::buckling_factors` (T-B, line 350) | `<= 1e-6` | ADR 0596 B0c; tolerance table, "Same discrete problem by two routes" | 0 | unbounded | code verification |
| P1c | a1 | `(1 + mu_1,state)` against `mu_1,lin` of `follower::buckling_factors` (T-B, line 351) | `<= 1e-2` | ADR 0596 P1c (its arithmetic 5) | `1.43e-5` | 700 | code verification |
| HT0r | a2 (set-up) | the seven solvers and responses `Ok` (T-H, line 478) | `Ok` | ADR 0596 HT0r | `Ok` | 1 | code verification |
| HFD | a2, a4 | `e_H` of `about_state_with`'s response at `u*`, at `0.5 w_1` undamped and `1.5 w_1` with Rayleigh (T-H, lines 501 and 506) | `<= 1e-6` | the acceptance of F-671 | `1.67e-11` | 6.0e4 | code verification |
| H0c | a2 | at zero load with `[&fp]` against `DirectHarmonic::new`, both frequencies (T-H, lines 511 and 512) | `<= 1e-7` | ADR 0596 H0c; tolerance table, "Same discrete problem by two routes" | 0 | unbounded | code verification |
| RNq2 | a1, a3 | Bar F (free-edged follower end load, hyperelastic): the Rayleigh measure as BFD, after its set-up S0b and `buckling_ok` (T-Q, lines 708, 730, 745); MC's registered catcher | `<= 1e-6` | ADR 0596 amendment 1 RNq2; the acceptance of F-671 | `2.6e-12` | 3.8e5 | code verification |
| E0 | a5 | Bar C NH: `tangent_buckling_factors_with(.., 0.0, &[], ..)` against `tangent_buckling_factors` (factors, residuals, modes, iterations); Bar S NH: `about_state_with(.., 0.0, &[], ..)` against `about_state` at both frequencies: bit differences (T-E, lines 575 and 603) | 0 | the acceptance of F-671 ("in every bit"); tolerance table, "Bit-identity of default output" | 0 | 1 | unchanged default output |
| E1 | a5 | the hash of the bits of the ADR 0590 results printed by T-E (line 611) equals ADR 0596's `702f6a27cd075b15` (recorded on its registration commit, before its library change, and on its code commit) | equal | ADR 0596 E1; tolerance table, "Bit-identity of default output" | equal | 1 | unchanged default output |
| F1 | a0 | every measure above finite (lines 39, 49) | finite | ADR 0596 "Checks" (every measure required finite) | finite | 1 | code verification |
| B1 | a5 | `cargo test -p rcfd-api --release --test baseline_hashes` | pass | rule 3; tolerance table, "Bit-identity of default output" | pass | 1 | unchanged default output |
| B2 | a5 | the existing tests unedited and passing: ADR 0596 B1's eight files, `sa_state_contributions_f677` (ADR 0599, the same code paths) and `rcfd-fem --lib` | pass | rule 3; ADR 0596 B1 | pass | 1 | unchanged default output |
| B3 | a5 | `git diff 519cfb3c --stat -- crates` lists only the committed mutation patch `crates/rcfd-fem/tests/sa_state_contributions_f671.mutation.patch` | as stated | rule 3 | as stated | 1 | unchanged default output |

The records of T-R (S0b, RNq, RNv, RNa, RNh) and BFVr are printed and recorded, not checked, as ADR 0596 registered them.
No row is of kind validation: the item claims no agreement with a measured case.

Beside these, by rule 7: `python scripts/fmt_check.py rcfd-fem` and `cargo clippy -p rcfd-fem --release --all-targets --
-D warnings` (the crate whose `tests/` gets the patch file; no source of it changes), `cargo test -p rcfd-cli --release
--test docs_site` (this ADR is under `docs/`), `python scripts/roadmap_proposals.py check` on the proposal file, and
`python scripts/process_report.py --check`. Each is made once; an output already shown is not made again.

## Negative controls and planned mutations

Controls, ADR 0596's, each must show a difference so that the agreement checks are not vacuous:

| Id | Set-up (test, line) | Limit | Source | Estimate | Margin |
|---|---|---|---|---|---|
| NBc | the factors at `u*` without contributions against with (T-B, line 356) | `>= 1e-2` | ADR 0596 NBc | `0.220` | 22 |
| NB2c | BFD's measure without `D4_g` in the denominator (T-B, line 357) | `>= 1e-2` | ADR 0596 NB2c | `0.209` | 21 |
| NHc | `about_state` without the contribution at `u*` against `about_state_with`, `0.5 w_1` (T-H, line 513) | `>= 1e-2` | ADR 0596 NHc | `1.16e-2` | 1.2 |
| NH2c | `e_H` of that response against the residual with the follower (T-H, line 514) | `>= 1e-2` | ADR 0596 NH2c | `1.28e-2` | 1.3 |

The margins of NHc and NH2c are small; the code and the set-ups are those that gave ADR 0596's numbers, and a miss would be
recorded as a miss.

The mutations are ADR 0596's six, written now against main (line numbers of 519cfb3c). The catchers are the registered rows
that must fail. ADR 0596 Addendum 1 diagnosed that the ring's follower tangent between free unknowns does not depend on the
state, so no ring row can catch MC; RNq2 is named for MC from the start, and also for MA, MB and MF, which change Bar F's
buckling too.

| Id | Mutation (site) | Must be caught by (at least one) |
|---|---|---|
| MA | the contributions' tangents at the state not added to `K_T`: `follower.rs` line 666 `add_triplets(&mut k, &at_state);` removed | BFD, P1c, BT0r, NBc, RNq2 |
| MB | `K_c'` not added to `K_sigma`: `follower.rs` line 672 `add_triplets(&mut kg, &increment);` removed | BFD, B0c, P1c, BT0r, NBc, RNq2 |
| MC (committed, rule 16) | `K_c'` evaluated at `u = 0` in place of `u*`: `follower.rs` lines 668 and 670, `u` in the two `contribution_triplets` calls replaced by a zero vector of its length | RNq2 |
| MD | the contributions' tangents not added on the harmonic path: `harmonic_direct.rs` line 921 `crate::nonlinear::add_triplets(&mut k_total_m, &triplets);` removed | HFD, NHc, HT0r |
| ME | the Rayleigh stiffness without the contribution: `harmonic_direct.rs`, the values of `k_total_m` copied after line 912 (before the contribution block) and used as `k_total` at line 930 | HFD at `1.5 w_1` |
| MF | `follower.rs` line 339 `-0.5 *` to `-0.25 *` (the driver and both paths) | S0r, BFD, HFD, B0c, H0c, P1c, BT0r, HT0r, RNq2 |

MC is committed as `crates/rcfd-fem/tests/sa_state_contributions_f671.mutation.patch` (made with `git diff`), first line
`# expect-fail: cargo test --release -p rcfd-fem --target-dir target/mutation --test sa_state_contributions_f671
free_edged_bar_rayleigh_check`. It is the mutation that ADR 0596's registered checks missed; committing it keeps the push
script watching that RNq2 still sees it.

The mutations are applied by a script, one at a time, to a single `git archive` copy of the branch head (after the patch
commit) in the scratch folder, the source restored before the next, all built in the copy's `target/mutation` (separate
from the worktree's target, so no mutant binary meets an unpatched run). For each, `sa_state_contributions_f671` is run once
with `--no-fail-fast -- --test-threads=1 --nocapture`, and the rows that print `MISSED` are recorded. MC is applied in the
copy by `git apply` of the committed patch and its first line's command run there as well; for MC alone
`sa_state_contributions_f677` is also run once in the copy as a record (ADR 0599's BFD caught it there; it is not a
registered catcher here). Separately, every committed `crates/*/tests/*.mutation.patch` is checked to still apply to the
branch head (`git apply --check`), as the lead asked.

## Size

Size (agent): done; 0; 0; 0; 110000

(Expected done: the library and the test file are those of ADR 0596's runs with RNq2, which met every row; no amendment is
expected. No further registration. No heavy run: ADR 0596's whole test file ran in under a second in release; the mutation
builds rebuild `rcfd-fem` in one copy. No question for the maintainer expected. Bytes to read: the brief's 54325 plus the
test file (about 26000), the sites of the library, ADR 0874 and parts of ADR 0599.)

## Decision rule

- **done** for F-671: every clause (a0 to a5: every row S0r to B3 and every control NBc to NH2c) holds in its registered
  run, with no amendment of this registration; the defaults are bit-identical (E0, E1, B1 to B3); and each of MA to MF is
  caught by at least one of the rows it must be caught by (MC by RNq2).
- **partial**: otherwise: a row or control missed (recorded as a miss with its number and its cause; by rule 2 it would be
  held as a `*_known_miss` record with its limit intact, which needs an amendment, and the item stays partial), a row met
  only after an amendment, a row not run, or a mutation not caught by a row it must be caught by.
- **todo**: the test file could not be run.

## What is not covered

- What ADR 0596 lists under "Limits (what is not covered)": contributions other than the follower pressure, hyperelastic
  materials outside Bar F, the symmetric part of the load stiffness only (flutter about a state is F-676, ADR 0600), the
  secant for contributions nonlinear in the load factor, shells and beams.
- The state dependence of the follower tangent on a conservative 3-D set-up, checked blind by F-677 (ADR 0599); its file
  is run here only as part of B2 and, for MC, as a record.

## Addendum 1: results (2026-11-30)

Commits: the registration 3033a6bc (alone); the committed mutation MC, 3913c766 (the patch file only); this addendum with
the proposal file. No library or test file changed, and nothing was amended. The registered run, made once, at 3913c766
(log `f671-nonlinear-state-contributions-unamended-scratch/run1.log`): `sa_state_contributions_f671` 5 passed, 0 failed,
0 ignored. Every number below is the one that run printed; each equals ADR 0596's Addendum 1 to its printed digits.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| S0r | `Ok` | converged, 4 steps, max `u` `1.315874e-4` m (both tests) | yes |
| BT0r | `Ok` | all four `Ok`, 2 positive factors, 7 iterations, worst residual `4.102e-11`, none exhausted; with the follower at the state `18.83242, 95.29145`; at zero load `19.83270, 96.29304`; without contributions `22.96669, 92.34965`; `follower::buckling_factors` `19.83270, 96.29304` | yes |
| BFD | `<= 1e-6` | `2.04e-11` | yes |
| B0c | `<= 1e-6` | 0 (equal in every bit) | yes |
| P1c | `<= 1e-2` | `1.43e-5` | yes |
| HT0r | `Ok` | all seven `Ok`; frequencies at the state `60.4387, 329.917` Hz, at rest `62.0226, 331.646` Hz | yes |
| HFD | `<= 1e-6` | `1.67e-11` (`0.5 w_1`, undamped), `8.14e-12` (`1.5 w_1`, Rayleigh) | yes |
| H0c | `<= 1e-7` | 0 at both frequencies | yes |
| RNq2 | `<= 1e-6` | `2.64e-12` (S0b converged in 10 steps; factors `18.50633` twice, 11 iterations, worst residual `5.48e-11`) | yes |
| E0 | 0 | Bar C NH factors, residuals, modes, iterations bit-equal; Bar S NH responses at both frequencies bit-equal | yes |
| E1 | equal | `702f6a27cd075b15` | yes |
| F1 | finite | finite in every row | yes |
| NBc | `>= 1e-2` | `0.220` | yes |
| NB2c | `>= 1e-2` | `0.209` | yes |
| NHc | `>= 1e-2` | `1.16e-2` | yes |
| NH2c | `>= 1e-2` | `1.28e-2` | yes |
| B1 | pass | `baseline_hashes`: 3 passed, 1 ignored (its own, unchanged) | yes |
| B2 | pass | `sa_follower` 5, `sa_follower_default_bits` 1, `sa_harmonic_direct` 8 (3 ignored records not run), `sa_harmonic_direct_bm` 4, `sa_harmonic_direct_bm_default_bits` 1, `sa_harmonic_direct_tp` 9, `sa_harmonic_direct_tp_default_bits` 1, `sa_hyper_state_paths_f669` 4, `sa_state_contributions_f677` 3 passed; `rcfd-fem --lib` 17 passed, 1 ignored (its own) | yes |
| B3 | as stated | `git diff 519cfb3c --stat -- crates`: the patch file only (18 lines) | yes |

Records (not checks): BFVr `8.53e-7`; S0b 10 steps, max `u` `5.84e-3` m; RNq `2.64e-12`; RNv `0.920`; RNa `2.0`; RNh `1.007`.

`python scripts/fmt_check.py rcfd-fem`: 385 target files in 10 batches, exit 0. `cargo clippy -p rcfd-fem --release
--all-targets -- -D warnings`: clean. All 96 committed `crates/*/tests/*.mutation.patch` files apply to 3913c766 (`git
apply --check`).

**Mutations** (one `git archive` copy of 3913c766, `mutate.py`, target `target/mutation` in the copy, one `Compiling
rcfd-fem` per mutation in each log; `mut_M*.log` in the scratch folder; each run once with `--no-fail-fast`; the copy's
source clean after the last):

| Id | Must be caught by | Caught by (rows that printed `MISSED`) | As registered |
| --- | --- | --- | --- |
| MA tangents at the state not added, buckling | BFD, P1c, BT0r, NBc, RNq2 | BFD `9.11e-3`, RNq2 `1.48e-3` | yes |
| MB `K_c'` not added | BFD, B0c, P1c, BT0r, NBc, RNq2 | BFD `0.172`, B0c `0.208`, P1c `0.198`, NBc `9.1e-3`, RNq2 `6.20`; also NB2c `2.0e-11` | yes |
| MC `K_c'` at `u = 0` | RNq2 | RNq2 `8.34e-5`, alone; also by the committed patch's own command in the copy (exit 101); record: `sa_state_contributions_f677` BFD `1.69e-4`, BFV `6.0e-4` | yes |
| MD tangents not added, harmonic | HFD, NHc, HT0r | HFD `1.28e-2`, `7.70e-3`; NHc 0 | yes |
| ME Rayleigh stiffness without the contribution | HFD at `1.5 w_1` | HFD at `1.5 w_1` `4.36e-5`, alone (`0.5 w_1` met) | yes |
| MF `symmetric_negative` halved | S0r, BFD, HFD, B0c, H0c, P1c, BT0r, HT0r, RNq2 | BFD `9.04e-2`, HFD `6.46e-3`, `3.81e-3`, RNq2 `42.7`; also NHc `5.8e-3`; S0r still converged | yes |

**Deviations.** None: no amendment, no limit changed, no test edited, ignored or run again. The date of this addendum is
the day after the registration (the run crossed midnight). `cargo test -p rcfd-cli --release --test docs_site`,
`python scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check` are run after this addendum
is committed, and their results are in the report to the lead (an ADR is not edited after its commit).

What was not run: the ignored records of the B2 files (rule 2, as registered).

Size (actual): done; 0; 0; 0; 120000

**Decision by the registered rule: done.** Every row S0r to B3 and every control NBc to NH2c holds in the one registered
run, with no amendment of this registration; the defaults are bit-identical (E0, E1 `702f6a27cd075b15`, B1 to B3); each of
MA to MF is caught by a row it had to be caught by, MC by RNq2, which this time was registered before the run. F-671's
acceptance is met clause by clause: the buckling factors about the state agree with the central differences of the
residual with the follower force within `2.04e-11` (limit `1e-6`; `2.64e-12` on the free-edged bar), the harmonic
responses within `1.67e-11` (limit `1e-6`), and with no contribution both paths equal those of ADR 0590 in every bit.

### Open questions for the maintainer

None. No question of scope came up: what ADR 0596 lists as not covered is not this work's (the brief), and the full
unsymmetric path about a state is F-676 (ADR 0600).

## For the lead: roadmap entries

> Proposed status: done.

> ADR 0878, 2026-11-30, done: ADR 0596's checks run again on main as registered, with RNq2 registered from the start as the catcher of mutation MC, no amendment and no change of library or test; the ring's buckling factors about the pressurised state agree with the fourth-order central difference of the residual with the follower force within 2.04e-11 (limit 1e-6), the free-edged bar's within 2.64e-12, the harmonic responses within 1.67e-11 undamped and 8.14e-12 with Rayleigh damping, at zero load both paths equal follower::buckling_factors and DirectHarmonic::new in every bit, with no contribution both equal the ADR 0590 paths in every bit (hash 702f6a27cd075b15, baseline_hashes pass), six of six mutations caught (MC by RNq2, committed as a patch).
