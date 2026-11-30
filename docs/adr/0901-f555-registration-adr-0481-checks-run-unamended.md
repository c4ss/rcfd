# ADR 0901: F-555 registration: ADR 0481's checks of the split Campbell table of a cyclic sector on the modal subspace, run as registered with no amendment

Status: **REGISTERED 2026-11-30, written before any code of F-555 under this registration and before any run of its
checks.** Before this text nothing of this registration was written, compiled or run: the files under "What was read"
were read and the numbers below are taken from ADR 0481's Addendum 1, not measured again. Results go in the addenda at the
end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f555-split-campbell-unamended.md` ([the brief](briefs/f555-split-campbell-unamended.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f555-split-campbell-unamended`,
at the brief's commit b89125d0 (equal to `origin/main` when this was written). Scratch folder
`E:/projects/cfd/w49i-work/f555-split-campbell-unamended-scratch`. This is a further registration of roadmap item F-555;
its parent is [ADR 0481](0481-f555-registration-split-campbell-of-a-cyclic-sector-on-the-modal-subspace.md), whose checks
it runs again. The file name follows rule 1 and the form of
[ADR 0896](0896-f581-registration-adr-0558-checks-run-unamended.md) and
[ADR 0874](0874-f528-registration-adr-0543-checks-run-unamended.md).

## The item and the lead's decision

The acceptance of F-555 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. The gyroscopic problem of ADR 0472 on the harmonic modes of each index of a cyclic sector (a cos/sin basis and the doubled Coriolis matrix of ADR 0411 D5): on the disc sector of ADR 0411 at 0.4 and 0.8 of its reference speed the split frequencies of every index equal those of RotatingSector::whirl_modes within 1e-6 for the modes whose coupling stays inside the basis; the refusal of ADR 0472 is lifted only for sectors whose material axes pass the check of ADR 0462; without the option every result bit-identical.

Its gap: "No measured clause is missing (223 to 233 of 246 modes inside the basis within 8.3e-8 and 9.9e-8). One of seven
mutations (removing the axes check of RotatingSector::new) is not caught because other checks repeat it. Static correction
vectors are a follow-up (F-569). The maintainer decides done."

The lead's decision of 2026-11-29 (in the brief): ADR 0481's checks are run again on main, with that mutation (ADR 0481's
MU6) declared equivalent before any run with its reason, outside the decision rule, unless a registered check on main tells
it apart; static correction vectors (F-569) are not this work's; no amendment, as ADRs 0855, 0856 and 0874 did for F-683,
F-633 and F-528, on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always). Scope ADR
0481 names as not covered is not this work's.

ADR 0481's clauses are kept: **a1** the gyroscopic problem of ADR 0472 on the harmonic modes of each index (cos/sin
basis, doubled Coriolis matrix); **a2** on the disc sector DS of ADR 0411 at `0.4` and `0.8 omega_ref`, every index, the
split frequencies equal those of `RotatingSector::whirl_modes` within `1e-6` for the modes whose coupling stays inside the
basis (the rule of ADR 0481 D5: `eta <= 1e-7` and stored residual `<= 1e-9`); **a3** the refusal of ADR 0472 lifted only for
sectors whose material axes pass the check of ADR 0462; **a4** without the option every result bit-identical. ADR 0481's
readings of the clauses (its table of checks S1 to X1, N1, N2) are kept as written there.

## What was read

AGENTS.md; the rules (version 6, in full); the brief (in full); ADR 0481 in full (the acceptance and its clauses, D1 to D5,
the set-ups DS, DSO, DSF, DSL, DSS, CB, CBA, arithmetic 1 to 4, the checks S1 to X1, N1, N2, the mutations MU1 to MU7, the
decision rule, the limits not covered, Addendum 1 with its numbers, the mutations table and the MU6 diagnosis (MU6b, MU6c),
its remaining questions and roadmap entries); ADR 0896 in full for the form; the test files on main, in full:
`crates/rcfd-fem/tests/sa_gyro_sector.rs` (721 lines) and `crates/rcfd-fem/tests/sa_gyro_sector_default_bits.rs` (198
lines); the mutation sites on main: in `crates/rcfd-fem/src/gyro.rs` `sector_basis` (line 811), `RotatingSector::split_modes`
(lines 826 to 836, the option-off return at line 832), `sector_split_without` (838), `sector_split_at` (lines 898 to 1042:
the rest basis at line 901, `keff` at line 921, the doubled projection at lines 922 to 932, the doubled Coriolis matrix at
line 927, the speed at lines 928 and 931), `project_and_solve_with` (470); in `crates/rcfd-fem/src/rotating.rs`
`RotatingSector::new` (its call of `check_cyclic_axes` at line 1249), `check_model` (its call at line 625), and in
`crates/rcfd-fem/src/mpc.rs` `check_transformation_model` (its call at line 1365); the defaults `split_correction: false` and
`free_sector_prestress: false` of `RotatingOptions` (rotating.rs lines 219, 224); ADR 0481's mutation script
`w49i-work/f555-scratch/mutate.py` (for the texts of the mutations; read, not run); the classes of
[the tolerance table](../process/tolerances.md); the check of registrations in `scripts/process_report.py` (`sec_r`); the
list of committed `*.mutation.patch` files under `crates/rcfd-fem/tests/` (none for the test files above); the roadmap
entry of F-555 (by a script).

No arithmetic was done for this registration beyond the margins of the check table (limit over ADR 0481's measured number,
or the measured number over the limit for a lower bound).

## Design

No design of its own. The design is ADR 0481's (D1 to D5); the code is the library on main and the test files on main,
none changed. No new test is written: every clause has a test on main (the table gives each). Since ADR 0481, `gyro.rs`
gained the opt-in correction basis (F-569), the Schur error and the corrected frequency (later items), all behind options
that are off in every set-up of `sa_gyro_sector.rs`; the sector path with them off is the one ADR 0481 ran. Changes from ADR
0481, all fixed here before any run:

1. **MU6 declared equivalent (the lead's decision).** On main, `RotatingSector::new` calls
   `mat_ortho::check_cyclic_axes` at rotating.rs line 1249, then builds its part by `RotatingPart::new`, whose `check_model`
   calls it again (line 625), and the pre-stress solve on the transformation reaches it a third time in
   `mpc::check_transformation_model` (mpc.rs line 1365); `with_unit_prestress` and the free-sector pre-stress path (off by
   default) reach `RotatingPart::with_unit_prestress` and the same `check_model`. Removing line 1249 alone therefore leaves
   every refusal in place with the same error (`NotYetSupported`, item `"material"`): the mutant is equivalent in behaviour,
   as ADR 0481's Addendum 1 found (MU6 and MU6b not caught, MU6c caught by A1). MU6 is run again as a record outside the
   decision rule, with its expected outcome written now: not caught; if a registered check catches it, that is recorded and
   counted as caught. MU6c (the three calls removed) is run as a second record, expected caught by A1 (DSF and DSL then
   build), to show that A1 sees the path.
2. **MU3's catchers widened to what ADR 0481 measured.** ADR 0481 expected S1, S2, K1; its run found B1 (pair indices) and a
   stop of S1, S2 and C1 (the reduced mass not positive definite). Registered here: at least one of S1, S2, K1, B1, where
   a panic in the computation of a row (an `unwrap` of `split_modes`) counts as caught by that row's test.
3. **B2's whole-crate run narrowed by rule 7.** ADR 0481's B2 included `cargo test -p rcfd-fem --release` (every test
   binary); rule 7 of version 6 forbids a whole crate's integration tests to an agent. B2 here runs
   `sa_gyro_sector_default_bits.rs`, the F-415 default-bits file `sa_gyro_default_bits.rs` (the non-cyclic split path ADR
   0481 factored into `project_and_solve`), `rcfd-fem --lib` and `baseline_hashes`; the rest is the lead's run.

### The tests of the run

All in `crates/rcfd-fem/tests/sa_gyro_sector.rs` unless named otherwise. Every test there prints each row with "met",
"holds", "as expected" or their negations and asserts once at its end (`Checks::finish`, line 53), so every row of a test
is decided by one run unless the computation itself panics, in which case the rows after it in that test are recorded as
not decided.

- T-S1 `s1_k1_g3_v1_n1_n2_disc_sector` (line 423): S1, K1, G3, V1 per index and speed through `compare` (K1 line 285, G3
  line 302, S matches line 361, S error line 369, V1 line 375) on B4, B12, B41; N2 (lines 434, 439); N1 (line 465).
- T-S2 `s2_k1_g3_v1_orthotropic_sector` (line 484): S2, K1, G3, V1 on DSO B41 through `compare`.
- T-C1 `c1_sector_split_campbell` (line 497): C1 (lines 505, 541, 546, 547).
- T-L1 `l1_loss_of_stiffness_takes_the_rest_basis` (line 558): L1 (lines 576, 587).
- T-B1 `b1_option_off_is_f396` (line 606): B1 (lines 626, 651).
- T-A1 `a1_x1_axes_and_refusals` (line 673): A1 (lines 677, 682, 689), X1 (lines 695 to 715).
- T-B2 `b2_default_paths_unchanged` (`sa_gyro_sector_default_bits.rs` line 170): the 13 digests `BASE` of 4c422025
  (assertion line 197).

## Checks

The registered runs are, once each, in the worktree with `CARGO_TARGET_DIR` set to the scratch folder's `target` and
`CARGO_BUILD_JOBS=8`:

- R1: `cargo test --release -p rcfd-fem --test sa_gyro_sector --test sa_gyro_sector_default_bits -- --test-threads=1 --nocapture`
  (ADR 0481's registered run).
- R2: `cargo test --release -p rcfd-fem --test sa_gyro_default_bits`, `cargo test --release -p rcfd-fem --lib`,
  `cargo test -p rcfd-api --release --test baseline_hashes`.

Every limit is ADR 0481's, unchanged. Estimates are ADR 0481's measured numbers of its registered run (Addendum 1).

| Id | Clause | Check (test, line) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| S1 | a1, a2 | T-S1 lines 361, 369: DS, bases B4, B12, B41, `k = 0 .. 3`, `0.4` and `0.8 omega_ref`: every reference mode inside the basis by ADR 0481 D5 matched (MAC `>= 0.99`, distinct) and `max abs(theta/omega - 1)` over them | MAC, distinct; `<= 1e-6` | the acceptance of F-555 (1e-6); ADR 0481 S1 and D5 | 8.28e-8 (B41; B4, B12 no mode inside) | 12 | code verification |
| S2 | a2, a3 | T-S2 lines 361, 369: the same on DSO (B41) at `0.4` and `0.8 omega_ref,o` | as S1 | the acceptance of F-555; ADR 0481 S2 | 9.88e-8 | 10 | code verification |
| V1 | a2 | T-S1, T-S2 line 375: B41 on DS and DSO, at each index and speed at least one reference mode inside | `>= 1` each | ADR 0481 V1 | 35 (smallest) | 35 | code verification |
| K1 | a1 | T-S1, T-S2 line 285: basis `Speed`, no loss, `Stable`, `m_b x multiplicity` split modes, no real roots, every run | each | ADR 0481 K1 (D1) | holds | 1 | code verification |
| G3 | a1 | T-S1, T-S2 line 302: raw skew defect of the projected doubled `C` | `<= 1e-11` | ADR 0481 G3; tolerance table, "Same discrete problem by two routes" | 1.47e-15 | 6.8e3 | code verification |
| C1 | a1 | T-C1 lines 505, 541, 546, 547: DS B4 `split_campbell(&[0, 1, 2, 3], {0, .2, .4, .6, .8} omega_ref)`: families `1 2 2 1`, tracks `4 8 8 4`, stored frequencies equal to `split_modes` frequencies by bits, distinct, stable | each | ADR 0481 C1 (D2) | holds | 1 | code verification |
| L1 | a1 | T-L1 lines 576, 587: DSS at `10 omega_ref`: rest basis exactly at the F-396 losses, finite roots, at least one loss | each | ADR 0481 L1 (D1) | holds (4 losses) | 1 | code verification |
| B1 | a4 | T-B1 lines 626, 651: option off: `split_modes` equals `modes(k, 0.4 omega_ref)` by bits; `split_campbell` equals `campbell` by bits | identical | the acceptance of F-555; ADR 0481 B1; tolerance table, "Bit-identity of default output" | identical | 1 | unchanged default output |
| B2 | a4 | T-B2 line 197: the 13 digests of 4c422025; R2 `sa_gyro_default_bits`, `rcfd-fem --lib` | `==`; pass | rule 3; ADR 0481 B2 (narrowed by rule 7, design item 3); tolerance table, "Bit-identity of default output" | 13 of 13; pass | 1 | unchanged default output |
| N4 | a4 | R2 `baseline_hashes` | pass | rule 3; ADR 0481 B2 | 3 passed, 1 ignored | 1 | unchanged default output |
| A1 | a3 | T-A1 lines 677, 682, 689: DSF and DSL refused by `RotatingSector::new` (`NotYetSupported`, `material`); `RotatingPart::split_modes` of DS refused with `"cyclic"` | each | ADR 0481 A1 (D3) | holds | 1 | code verification |
| X1 | a1 | T-A1 lines 695 to 715: refusals `harmonic`, `speed` (twice), `harmonics`, `speeds` | each refused with its key | ADR 0481 X1 (D4) | holds | 1 | code verification |
| N1 | a1 | T-S1 line 465: B41, `k = 1`, `0.8 omega_ref`: option-off frequencies against the reference, lowest 8, largest relative difference | `> 1e-3` | ADR 0481 N1 (the split of ADR 0411 S4) | 0.211 | 211 | code verification |
| N2 | a2 | T-S1 lines 434, 439: B4 at `0.8 omega_ref`: excluded modes; worst excluded error | `>= 1`; `> 1e-6` | ADR 0481 N2 (D5) | 24; 3.54e-3 | 24; 3.5e3 | code verification |
| B0 | a4 | `git diff b89125d0 --stat -- crates` lists only the committed mutation patch `crates/rcfd-fem/tests/sa_gyro_sector.mutation.patch` | as stated | rule 3 (no library line changes) | as stated | 1 | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case (the reference is the whole-sector whirl
solve of the same model). ADR 0481's records (the counts of inside modes, `err/eta`, whirl and wave deviations, the
asymmetry, the zero-speed comparison, the smallest stored MAC of C1) are printed by the same run and reported, not in the
decision rule.

Beside these, by rule 7: `python scripts/fmt_check.py rcfd-fem` and
`cargo clippy -p rcfd-fem --release --all-targets -- -D warnings` (the crate whose tests the run uses and whose `tests/`
gets the patch file; no source of it changes), `cargo test -p rcfd-cli --release --test docs_site` (this ADR is under
`docs/`), `python scripts/roadmap_proposals.py check` on the proposal file, and `python scripts/process_report.py --check`.
Each is made once; an output already shown is not made again.

## Negative controls and planned mutations

The negative controls are ADR 0481's N1 and N2, rows of the table above.

The mutations are ADR 0481's MU1 to MU7, with the texts of its `mutate.py` written now against main (lines of b89125d0):

| Id | Mutation (site on main) | Must be caught by |
|---|---|---|
| MU1 | `gyro.rs` line 927: the doubled Coriolis matrix of a pair replaced by `blockdiag(C, 0)` (the rows `n .. 2n` of `doubled_matrix(c)` zeroed) | S1 or S2 |
| MU2 | `gyro.rs` lines 928 and 931: the speed of the reduced solve halved (`0.5 * omega`) for pairs and single indices | S1 or S2 |
| MU3 | `gyro.rs` line 811: the sine parts of a pair's basis set to zero | at least one of S1, S2, K1, B1 (design item 2) |
| MU4 | `gyro.rs` line 832: the option-off path through `sector_split_at` with a zero Coriolis matrix | B1 |
| MU5 (committed, rule 16) | `gyro.rs` line 901: no rest basis (the rest modes taken at `omega` instead of `0.0`, so a loss speed returns an error) | L1 |
| MU7 | `gyro.rs` line 921: `K_eff` from `operator(0.0)` instead of `operator(omega)` | S1 or S2 |
| MU6 (record, not in the rule) | `rotating.rs` line 1249: `check_cyclic_axes` removed from `RotatingSector::new` | expected not caught (design item 1) |
| MU6c (record, not in the rule) | MU6 with rotating.rs line 625 and mpc.rs line 1365 removed as well | expected A1 |

MU5 is committed as `crates/rcfd-fem/tests/sa_gyro_sector.mutation.patch` (made with `git diff`), first line
`# expect-fail: cargo test --release -p rcfd-fem --target-dir target/mutation --test sa_gyro_sector l1_loss_of_stiffness_takes_the_rest_basis`.

The mutations are applied by a script, one at a time, to a single `git archive` copy of the branch head (after the patch
commit) in the scratch folder, made a git repository, by exact text replacement (each old text checked to occur once),
the source restored before the next, all built in the copy's `target/mutation`. Before each run `git diff --stat` in the
copy shows the changed source; a mutant that does not compile is not a run and is reported. Each mutant runs once
`cargo test --release -p rcfd-fem --target-dir target/mutation --test sa_gyro_sector --no-fail-fast -- --test-threads=1 --nocapture`
(every catching check is in that file). MU5 is applied by `git apply` of the committed patch and its first line's command
is run in the copy as well. A mutation is caught by a check if the check's row prints a negation (MISSED, FAILS, NOT AS
EXPECTED), or if the computation of the row panics (the row's test fails there). The mutant binaries are deleted before
any unpatched run in that target. MU0, the copy without a mutation, is run first in the same way and must pass.
Separately, every committed `crates/*/tests/*.mutation.patch` is checked to still apply to the branch head
(`git apply --check`).

## Size

Size (agent): done; 0; 0; 1; 110000

(Expected done: the library and the test files are those of ADR 0481's runs, which met every check, and the only
mutation not caught there is declared equivalent and kept outside the rule; the later options in `gyro.rs` are off in
every set-up. No further registration, no heavy run (the mutation builds rebuild `rcfd-fem` nine times in one copy). One
question for the maintainer: the case-file key, carried as out of scope. Bytes to read: the brief's reading list 48774, the
test files and sites about 60000.)

## Decision rule

- **done** for F-555: every row of the table (S1 to B0) holds in its single registered run, with no amendment of this
  registration; the defaults are bit-identical (B1, B2, N4, B0); and each of MU1 to MU5 and MU7 is caught by the check or
  one of the checks it must be caught by. MU6 and MU6c are records and do not enter the rule (MU6 is declared equivalent;
  if a registered check catches it, that is reported).
- **partial**: otherwise, with the test files built and the default bits unchanged: a check missed (recorded as a miss with
  its number and cause; by rule 2 it would be held as a `*_known_miss` record with its limit intact, which needs an
  amendment, and the item stays partial), a check met only after an amendment, a check not run or not decided, or a
  mutation not caught by a check it must be caught by. V1 missed while S1 and S2 hold counts as partial (ADR 0481).
- **todo**: the test files do not build or a default bit (B1, B2, N4, B0) changes.

## What is not covered

- What ADR 0481 lists under "Limits (not covered)": the basis is the user's (no static correction vectors: F-569); the rule
  of D5 is a first-order estimate validated by the record, not a bound; the rest basis at a loss is checked as a path only;
  no stationary-frame frequencies, no damping, no case-file key, no CLI output; one disc geometry and its orthotropic
  variant.
- ADR 0481's remaining questions 2 (static correction vectors, now F-569) and 3 (the case-file key) are not this work's.
  Its question 1 (MU6) is what the lead decided and this registration answers.
- The rest of `rcfd-fem`'s integration tests (rule 7; the lead's run).

## Addendum 1: results (2026-11-30)

Commits: the registration 4127bf37 (alone); the committed mutation MU5, b3b39336 (the patch file only); this addendum with
the proposal file. No library or test file changed, and nothing was amended. The registered runs, made once each, at
b3b39336 (logs in `f555-split-campbell-unamended-scratch`): R1 (`run_r1.log`) `sa_gyro_sector` 6 passed,
`sa_gyro_sector_default_bits` 1 passed, 1 ignored (its own printer); R2 (`run_r2.log`) passed. No row printed a negation.
`omega_ref = 1655.322604` rad/s, `omega_ref,o = 1361.292030` rad/s, as in ADR 0481.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| S1 (a1, a2) | MAC `>= 0.99`, distinct; `<= 1e-6` | B41: 232 of 246 inside at 0.4, 223 of 246 at 0.8 `omega_ref`, matched, worst 8.28e-8 and 7.54e-8; B4 and B12: no mode inside (24 and 72 reference modes per speed), the row holds vacuously as in ADR 0481 | yes |
| S2 (a2, a3) | as S1 | DSO B41: 233 and 219 of 246 inside, matched, worst 9.88e-8 and 9.54e-8 | yes |
| V1 (a2) | `>= 1` each | 16 of 16 index and speed pairs; smallest 35 (DSO, `k = 3`, 0.8) | yes |
| K1 | each | 32 of 32 runs: basis `Speed`, no loss, stable, `m_b x multiplicity` modes, no real roots | yes |
| G3 | `<= 1e-11` | 1.466e-15 (largest of 32) | yes |
| C1 | each | families 4, multiplicities `1 2 2 1`, tracks `4 8 8 4`; frequencies by bits, distinct, stable; smallest stored MAC 0.673921 (record) | yes |
| L1 | each | all four indices lose stiffness at 16553.226 rad/s (3, 6, 6, 3 negative), basis `Rest`, roots finite | yes |
| B1 (a4) | identical | `split_modes` off equal by bits for `k = 0 .. 3`; `split_campbell` off equal by bits to `campbell` | yes |
| B2 (a4) | `==`; pass | 13 of 13 digests equal to `BASE` of 4c422025; `sa_gyro_default_bits` 1 passed, 1 ignored; `rcfd-fem --lib` 17 passed, 1 ignored | yes |
| N4 (a4) | pass | `baseline_hashes` 3 passed, 1 ignored | yes |
| A1 (a3) | each | DSF, DSL refused (`NotYetSupported`, `material`); `RotatingPart::split_modes` of DS refused with `"cyclic"` | yes |
| X1 | each | `harmonic`, `speed` twice, `harmonics`, `speeds` | yes |
| N1 | `> 1e-3` | 0.2111 | as expected |
| N2 | `>= 1`; `> 1e-6` | 24; 3.544e-3 | as expected |
| B0 | as stated | `git diff b89125d0 --stat -- crates`: the patch file only (14 lines) | yes |

Records: `err/eta` over every reference mode with `1e-10 <= eta <= 1e-3` in `[0.968, 1.013]` (all bases, both materials);
excluded modes on B41 reach 1.99e-6 (DS) and 1.42e-4 (DSO); inside modes' whirl numbers within 2.15e-5 of the reference's,
wave senses within 1.33e-15; `K_r`, `M_r` asymmetry `<= 1.46e-14`; zero speed with the option against F-396 at rest (B4)
1.39e-13. Every number equals ADR 0481's Addendum 1 to its printed digits.

`python scripts/fmt_check.py rcfd-fem` (386 files in 10 batches): exit 0. `cargo clippy -p rcfd-fem --release
--all-targets -- -D warnings`: exit 0. `cargo test -p rcfd-cli --release --test docs_site`: 2 passed (run before the
registration's commit; this addendum adds no link). All 114 committed `*.mutation.patch` files under `crates/` apply to the
branch head (`git apply --check`), the new one included.

**Mutations** (one `git archive` copy of b3b39336 made a git repository, `mutate.py` in the scratch folder, target
`target/mutation` in the copy, log `mutations.log`; each entry shows the `git diff --stat` of its mutant, the `Compiling`
of `rcfd-fem`, and an empty diff after the restore; every mutant compiled; each ran once; MU0 passed 6 of 6; the copy's
`target/mutation` deleted afterwards):

| Id | Must be caught by | Caught by | As registered |
| --- | --- | --- | --- |
| MU1 `blockdiag(C, 0)` for a pair | S1 or S2 | S1 and S2 at `k = 1, 2` (MAC fails; errors up to 9.7e-2 and 3.1e-2) | yes |
| MU2 speed halved | S1 or S2 | S1 and S2 at every index (up to 1.02e-1 and 3.1e-2) | yes |
| MU3 sine parts zeroed | one of S1, S2, K1, B1 | B1 at `k = 1, 2`; S1 and S2 stop (`split_modes` refused: mass not positive definite, key `"mass"`); C1 passed | yes |
| MU4 option off through the solve with `G = 0` | B1 | B1 at every index | yes |
| MU5 no rest basis (committed) | L1 | L1 (`"no rest basis of harmonic 0"`); the patch's own command failed in the copy (exit 101) | yes |
| MU7 `K_eff` from `operator(0)` | S1 or S2 | S1 and S2 at every index (up to 2.7e-1 and 1.9e-1) | yes |
| MU6 axes check of `RotatingSector::new` removed (record) | expected not caught | not caught (6 of 6 passed, exit 0): refused by `check_model` with the same error | as expected |
| MU6c the three axes checks removed (record) | expected A1 | A1 (DSF and DSL both build) | as expected |

**Deviations.** None from the registered runs. The three changes from ADR 0481 (MU6 declared equivalent, MU3's catchers,
B2's whole-crate run narrowed by rule 7) were registered before any run. One difference from ADR 0481's MU3 record: C1 did
not stop under MU3 here; it is not one of MU3's registered catchers.

What was not run: the rest of `rcfd-fem`'s integration tests (rule 7, as registered).

Size (actual): done; 0; 0; 1; 115000

**Decision by the registered rule: done.** Every row S1 to B0 holds in its single registered run, with no amendment of this
registration; the defaults are bit-identical (B1, B2, N4, B0); each of MU1 to MU5 and MU7 is caught by a check it must be
caught by (MU5 by L1). MU6 is equivalent as declared (not caught), and MU6c shows that A1 sees the path.

### Open questions for the maintainer

1. **The case-file key** for the sector split Campbell table (ADR 0481 remaining question 3), outside this work as the
   brief says. Options: (a) a new item that selects `RotatingSector::split_campbell` from the existing `[rotating]
   coriolis = true` with `campbell = "split"` on a cyclic model; (b) leave it to the library API. Recommendation: (a), as
   ADR 0481 recommended; it is the lead's to issue, not a condition of F-555.

## For the lead: roadmap entries

> Proposed status: done.

> ADR 0901, 2026-11-30, done: ADR 0481's checks run again on main as registered, with MU6 (the axes check of RotatingSector::new removed) declared equivalent before the run and no amendment, no change of library or test; on the disc sector of ADR 0411 with 41 modes per index 223 to 233 of 246 modes inside the basis equal RotatingSector::whirl_modes within 8.3e-8 (isotropic) and 9.9e-8 (orthotropic) at 0.4 and 0.8 omega_ref (limit 1e-6); other axes refused; option off and 13 default digests bit-identical, baseline_hashes unchanged; six of six mutations in the rule caught (MU5 by L1, committed as a patch), MU6 not caught as declared and MU6c caught by A1.

## Answers of the maintainer (2026-11-30), written by the lead

Taken by the lead on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always): the open question: option (a). F-1016 is the case-file key for the sector split Campbell table.

Merged at 75e8011e.
