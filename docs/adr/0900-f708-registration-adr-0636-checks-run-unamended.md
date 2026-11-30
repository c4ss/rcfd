# ADR 0900: F-708 registration: ADR 0636's checks of the linear-stress coefficient of the stabilised incompatible-modes Hex8 under load, run as registered with no amendment

Status: **REGISTERED 2026-11-30, written before any code of F-708 under this registration and before any run of its
checks.** Before this text nothing of this registration was written, compiled or run: the files under "What was read"
were read and the numbers below are taken from the Addendum 1 of ADR 0636 and ADR 0649, not measured again. Results go in
the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f708-incompatible-hex8-load-unamended.md`
([the brief](briefs/f708-incompatible-hex8-load-unamended.md)) and follows `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 6. Branch `f708-incompatible-hex8-load-unamended`, at the brief's
commit b89125d0 (an ancestor of `origin/main` 493a5136 when this was written, which adds no file under `crates/`). Scratch
folder `E:/projects/cfd/w49i-work/f708-incompatible-hex8-load-unamended-scratch`. This is a further registration of
roadmap item F-708; its parent is
[ADR 0636](0636-f708-registration-the-linear-stress-coefficient-of-the-stabilised-incompatible-hex8-under-load.md),
whose checks it runs again. The file name follows rule 1 and the form of
[ADR 0896](0896-f581-registration-adr-0558-checks-run-unamended.md) and
[ADR 0874](0874-f528-registration-adr-0543-checks-run-unamended.md).

## The item and the lead's decision

The acceptance of F-708 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. The LinearStress rule of ADR 0630 measured under a load against the F-bar Hex8 of ADR 0506: a nearly incompressible (nu = 0.49) block in confined compression and a bending cantilever, displacement and reaction within a registered tolerance of the F-bar result on the same and on a refined mesh; the lowest eigenvalue of the ADR 0628 sweep kept above a registered positive limit in all six cases; the ADR 0608 checks within their limits; the default bits unchanged.

Its gap: "One of four mutations (F-bar ratio zeroed in the reference) was missed here, caught by the ADR 0506 tests and
later by F-719. Not covered: distorted meshes under load (F-719), other materials and Poisson ratios, tension and shear
loads, a contact punch."

The lead's decision of 2026-11-29 (in the brief): ADR 0636's checks are run again on main, with the ADR 0506 or ADR 0649
check that catches mutation MU24 registered from the start as its catcher; distorted meshes, other materials and loads
are not this work's, and there is no amendment, as ADRs 0855, 0856 and 0874 did for F-683, F-633 and F-528, on the
maintainer's standing instruction of 2026-11-26 (go with the recommended option always). Scope ADR 0636 names as not
covered is not this work's.

ADR 0636's clauses are kept: **c0** every limit registered (ADR 0636's, taken here unchanged, and this document); **c1** rule
L under a load against F-bar: a nearly incompressible (`nu = 0.49`) block in confined compression; **c2** a bending
cantilever; **c3** displacement and reaction within a registered tolerance of the F-bar result on the same mesh; **c4** and
on a refined mesh; **c5** the lowest eigenvalue of the ADR 0628 sweep (rule L) above a registered positive limit in all six
cases; **c6** the ADR 0608 checks within their limits (rule L); **c7** the default bits unchanged. ADR 0636's readings of the
clauses are kept as written there (c1 as the confined block loaded by a rigid frictionless punch on a quarter of its top, c2
as the displacement-controlled cantilever, c3 and c4 as the element-against-element comparison on `4^3` and `8^3`, `10 x 2 x
2` and `20 x 4 x 4`, c5 as G5 with HF3 as fast companion, c6 as `si_eas_hg3_rl.rs`, c7 as B5, B6, S5).

## What was read

AGENTS.md; the rules (version 6, in full); the brief (in full); ADR 0636 in full (the acceptance and its clauses, the
readings, arithmetic 1 to 6, the design D1 and D2, the checks, the negative controls N1 to N3, the mutations MU21 to MU24,
the decision rule, the limits not covered, the open questions, Addendum 1 with its numbers, deviations, mutation table and
diagnosis of MU24, its remaining questions and roadmap entries); ADR 0896 in full for the form; in
[ADR 0649](0649-f719-registration-the-stabilised-incompatible-hex8-under-load-on-distorted-meshes.md) (F-719) the reading
c6 (the negative control of the F-bar reference), arithmetic 5 and 7 (FR1, FR2), the checks FR1, FR2, NF1, the mutations
MU24, MU25 and its Addendum 1 rows for FR1, FR2 and MU24; the test files on main: `crates/rcfd-fem/tests/si_eas_hg4.rs` in
full (631 lines), in `crates/rcfd-fem/tests/si_eas_hg5.rs` the head and the test `fr_fbar_reference_controls` (lines 910 to
954), in `crates/rcfd-fem/tests/si_eas_hg3.rs` the test `hf3_fast_companion_on_a_4_cube_patch` (lines 719 to 765) and the
list of its tests, `crates/rcfd-fem/tests/si_eas_hg3_rl.rs` and the list of the tests of `f703/r_body.rs` it includes, the
heads and test names of the four bit records; the mutation sites on main: in `crates/rcfd-fem/src/nl_incompatible.rs`
`rule_coefficient` (line 163, rule L's coefficient at line 168), rule L's derivative factors (line 293), the `b` term of the
tangent (line 347); in `crates/rcfd-fem/src/nonlinear.rs` `fbar_kinematics` (line 427, the ratio `a2m1` at line 473);
ADR 0636's mutation script `w49i-work/f708-scratch/mutate.py` (for the texts of the mutations; read, not run) and its
`mutations.log`; the commits on `crates/rcfd-fem/src/nl_incompatible.rs` and `nonlinear.rs` since ADR 0636's test commit
00d3351e (ten, each an opt-in of F-732 to F-847, none on rule L's coefficient or `fbar_kinematics`) and on the test files
above (only `si_eas_hg5.rs`, added by F-719); the classes of [the tolerance table](../process/tolerances.md); the check of
registrations in `scripts/process_report.py` (`sec_r`); the list of committed `*.mutation.patch` files under
`crates/rcfd-fem/tests/` (none for the test files above); the roadmap entry of F-708 (by a script).

No arithmetic was done for this registration beyond the margins of the check table.

## Design

No design of its own. The design is ADR 0636's (D1, D2); the code is the library on main and the test files on main, none
changed. No new test is written: every clause has a test on main (the table gives each). Two changes from ADR 0636, both
fixed here before any run:

1. **MU24's catcher is FR2 of ADR 0649** (`fr_fbar_reference_controls` of `si_eas_hg5.rs`, line 913), registered from the
   start as the lead decided: the F-bar reference on the regular coarse block and cantilever of ADR 0636 against the values
   ADR 0636 recorded, on the same set-up as PB1 and PC1. Under MU24 ADR 0649 measured FR2 at `1.7e-2`, `3.0e-2`, `1.1e-3`,
   `1.7e-3` against `1e-5`, `1e-5`, `2e-5`, `2e-5`. FR1 of ADR 0649 (in its distorted-mesh tests) and the ADR 0506 tests
   (`si_fbar.rs`) also caught it there; they are not run here (they are the lead's run). FR2's test also runs NF1; both are
   rows of the table and the unmutated run must meet them.
2. **The other default tests of `si_eas_hg3.rs`** (`s2b_s3_coefficients_of_the_rules`, `h3c_equilibrium_of_the_rules`,
   `e_strain_energy_of_the_rules_at_a_large_strain`, ADR 0630's) are in ADR 0636's runs and its mutation runs; they are a
   row here (HG3o) so that the run decides them.

### The tests of the run

- T-PB `pb_punch_block_against_fbar` (`si_eas_hg4.rs` line 299): PB1 and PB2 `e_R` (line 307), `e_w` (line 308), N1 block
  (line 309), SL block (line 312), X1 block printed (line 333).
- T-PC `pc_cantilever_against_fbar` (line 389): PC1 and PC2 `e_P` (line 398), `e_d` (line 399), N1 cantilever (line 400), SL
  cantilever (line 406), X1 cantilever printed (line 425).
- T-G5 `g5_sweep_linear_stress_heavy` (line 604, ignored, the heavy record): G5 (line 628).
- T-HF3 `hf3_fast_companion_on_a_4_cube_patch` (`si_eas_hg3.rs` line 720), and the three other default tests of that file.
- T-RL `si_eas_hg3_rl.rs`: `r_ss1_ss2_ss3_small_strain_limit_stabilised`, `r_pt1_to_pt4_pm_ps_patch_at_finite_strain_stabilised`,
  `r_t1_t2_t3_t4_x1_consistency_stabilised`, `r_q1_newton_order_on_a_sheared_block_stabilised`,
  `r_cb1_to_cb3_ce_elastica_cantilever_stabilised`, `r_nt1_strain_energy_of_a_stabilised_bar` (`f703/r_body.rs`).
- T-FR `fr_fbar_reference_controls` (`si_eas_hg5.rs` line 913): FR2 (lines 918, 923, 930, 935), NF1 (line 948).
- T-B6: `b3_the_adr_0614_coefficient_keeps_its_bits` (`si_eas_hg3_bits.rs`), `b1_incompatible_paths_without_the_opt_in_keep_their_bits`
  (`si_eas_hg_default_bits.rs`), `b0_default_paths_keep_their_bits` (`si_eas_default_bits.rs`),
  `b0_full_nonlinear_paths_keep_their_bits` (`si_fbar_default_bits.rs`).

Every test of `si_eas_hg4.rs` and `si_eas_hg5.rs` prints each row with "met" or "MISSED" and asserts once at its end
(`Checks::finish`); a failed solve is a non-finite measure and misses its row, so every row is decided by one run unless the
computation panics, in which case the rows after it in that test are recorded as not decided.

## Checks

The registered runs are, once each, in the worktree with `CARGO_TARGET_DIR` set to the scratch folder's `target` and
`CARGO_BUILD_JOBS=8`, in one script in this order:

- R1: `cargo test --release -p rcfd-fem --test si_eas_hg4 --test si_eas_hg3 --test si_eas_hg3_rl --test si_eas_hg3_bits --test si_eas_hg_default_bits --test si_eas_default_bits --test si_fbar_default_bits -- --test-threads=2 --nocapture`
  (ADR 0636's default and B6 runs).
- R2: `cargo test --release -p rcfd-fem --test si_eas_hg5 fr_fbar_reference_controls -- --nocapture` (MU24's catcher,
  unmutated).
- R3: `cargo test --release -p rcfd-fem --test si_eas_hg4 g5_sweep_linear_stress_heavy -- --ignored --nocapture` (the heavy
  record, about five minutes).
- R4: `cargo test --release -p rcfd-fem --lib`, `cargo test -p rcfd-api --release --test baseline_hashes`.

Every limit is ADR 0636's (and, for FR2 and NF1, ADR 0649's), unchanged. Estimates are the measured numbers of the
registered runs of ADR 0636 and ADR 0649 (their Addendum 1). The margin is limit over estimate for an upper limit and
estimate over limit for a lower one.

| Id | Clause | Check (test, line) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| PB1 `e_R` | c1, c3 | T-PB line 307, block `4^3`, `nu = 0.49`, punch `delta = 0.1`: `abs(R_L / R_Fbar - 1)` | `<= 0.15` | ADR 0636 arithmetic 4 (the acceptance's registered tolerance) | `0.1214` | 1.24 | solution verification |
| PB1 `e_w` | c1, c3 | T-PB line 308, the same: `abs(w_L / w_Fbar - 1)` | `<= 0.15` | ADR 0636 arithmetic 4 | `0.0134` | 11 | solution verification |
| PB2 `e_R` | c1, c4 | T-PB line 307, block `8^3` | `<= 0.10` | ADR 0636 arithmetic 4 | `0.0656` | 1.52 | solution verification |
| PB2 `e_w` | c1, c4 | T-PB line 308, block `8^3` | `<= 0.10` | ADR 0636 arithmetic 4 | `0.0407` | 2.46 | solution verification |
| PC1 `e_P` | c2, c3 | T-PC line 398, cantilever `10 x 2 x 2`, tip `v = 0.3`: `abs(P_L / P_Fbar - 1)` | `<= 0.15` | ADR 0636 arithmetic 4 | `0.0567` | 2.65 | solution verification |
| PC1 `e_d` | c2, c3 | T-PC line 399, the same: `abs(d_L / d_Fbar - 1)` | `<= 0.15` | ADR 0636 arithmetic 4 | `0.0062` | 24 | solution verification |
| PC2 `e_P` | c2, c4 | T-PC line 398, cantilever `20 x 4 x 4` | `<= 0.10` | ADR 0636 arithmetic 4 | `0.0185` | 5.4 | solution verification |
| PC2 `e_d` | c2, c4 | T-PC line 399, cantilever `20 x 4 x 4` | `<= 0.10` | ADR 0636 arithmetic 4 | `0.0024` | 42 | solution verification |
| N1 | c3, c4 | T-PB line 309, T-PC line 400: the Full Hex8 reaction against F-bar, block `4^3`, `8^3`, cantilever `10 x 2 x 2`, `20 x 4 x 4` | `>= 0.15`, `0.10`, `0.15`, `0.10` | ADR 0636 N1 (the tolerances of arithmetic 4) | `0.790`, `0.398`, `0.732`, `0.342` | 5.3, 4.0, 4.9, 3.4 | solution verification |
| SL | (ADR 0636, added there) | T-PB line 312, T-PC line 406: lowest eigenvalue of the free tangent over its largest diagonal, rule L at the loaded state, block `4^3`, cantilever `10 x 2 x 2` | `> 0` each | ADR 0636 SL (first principles: a positive definite tangent) | `6.467e-3`, `1.601e-5` | not a ratio (zero limit) | code verification |
| G5 | c5 | T-G5 line 628: `m_L` at every grid stretch of each of the six cases (6^3 patch) | `>= 0.5` | ADR 0636 c5 (ADR 0614 S1, ADR 0628 S1, ADR 0630 S1L) | smallest `0.5590` (U30 at 0.50) | 1.12 | code verification |
| HF3 | c5 | T-HF3: every row of the test | passes | ADR 0636 HF3 (ADR 0630) | passes | 1 | code verification |
| HG3o | c5, c6 | the three other default tests of `si_eas_hg3.rs` | pass | ADR 0630 (its registered limits, unchanged) | pass (ADR 0636 run) | 1 | code verification |
| R-*L | c6 | T-RL, 6 tests | pass (ADR 0608 limits) | ADR 0636 R-*L (ADR 0608, ADR 0630) | 6 of 6 | 1 | code verification |
| FR2 | MU24's catcher | T-FR lines 918, 923, 930, 935: F-bar on the regular `4^3` block and `10 x 2 x 2` cantilever against `0.385977`, `0.072210`, `6.1658e-4`, `0.052429` | `<= 1e-5`, `1e-5`, `2e-5`, `2e-5` | ADR 0649 FR2 (arithmetic 7) | `9.8e-7`, `7.0e-7`, `5.5e-6`, `8.5e-6` | 10, 14, 3.6, 2.4 | code verification |
| NF1 | MU24's catcher (its control) | T-FR line 948: the Full tangent offered as the F-bar tangent at the F-bar state of the `4^3` block at `a = 0.25`, smallest element | `>= 0.1` | ADR 0649 NF1 | passes (ADR 0649) | 1 | code verification |
| B5 | c7 | `git diff b89125d0 --stat -- crates` lists only the committed mutation patch `crates/rcfd-fem/tests/si_eas_hg5.mutation.patch` | as stated | rule 3; ADR 0636 B5 (no library line changes) | as stated | 1 | unchanged default output |
| B6 | c7 | T-B6, the four bit records | pass | rule 3; ADR 0636 B6; tolerance table, "Bit-identity of default output" | pass | 1 | unchanged default output |
| S5 | c7 | R4: `baseline_hashes` | pass | rule 3; ADR 0636 S5 | 3 passed, 1 ignored | 1 | unchanged default output |
| L1 | c7 | R4: `rcfd-fem --lib` | pass | rule 7 | pass | 1 | unchanged default output |

Reported without a limit, as in ADR 0636: X1 (`R_L(4^3) / R_Fbar(8^3) - 1`, estimate `+0.258`; cantilever `+0.139`), N2
(`w_c` of the Full Hex8 against F-bar), N3 and the rows of rule R and the plain element (Inc); the plain element on the
`8^3` block failed in ADR 0636's run (a negative pivot), which is printed, not checked. No row is of kind validation: the
item claims no agreement with a measured case (the reference is the F-bar Hex8 on the same mesh).

Beside these, by rule 7: `python scripts/fmt_check.py rcfd-fem` and
`cargo clippy -p rcfd-fem --release --all-targets -- -D warnings` (the crate whose tests the run uses and whose `tests/`
gets the patch file; no source of it changes), `cargo test -p rcfd-cli --release --test docs_site` (this ADR is under
`docs/`), `python scripts/roadmap_proposals.py check` on the proposal file, and `python scripts/process_report.py --check`.
Each is made once; an output already shown is not made again.

## Negative controls and planned mutations

The negative controls are ADR 0636's N1 (a row above), N2 and N3 (printed), and ADR 0649's NF1 (a row above).

The mutations are ADR 0636's MU21 to MU24, with the texts of its `mutate.py`, each found once on main (lines of b89125d0).
The catching checks are ADR 0636's, with MU24's set by the lead:

| Id | Mutation (site on main) | Must be caught by |
|---|---|---|
| MU21 | `nl_incompatible.rs` line 168 `ss / (g0 + ss.sqrt())` to `0.0 * ss`, and line 293 `Some(((2.0 * g0 + r) / (gr * gr), b))` to `Some((0.0, 0.0))` (rule L made `Off`) | HF3 |
| MU22 | the same two sites times 4 (`4.0 * ss / (g0 + ss.sqrt())`, `Some((4.0 * (2.0 * g0 + r) / (gr * gr), 4.0 * b))`) | PB1 `e_R` |
| MU23 | `nl_incompatible.rs` line 347: `+ sb * inner(&s, &ds[a]) * inner(&s, &ds[b])` to `+ 0.0 * sb` (the `b` tangent term dropped) | R-*L (R-T1 L) |
| MU24 (committed, rule 16) | `nonlinear.rs` line 473: `let a2m1 = (2.0 * (ln_jbar - jm1.ln_1p()) / 3.0).exp_m1();` to `let a2m1 = 0.0 * (2.0 * (ln_jbar - jm1.ln_1p()) / 3.0).exp_m1();` (the F-bar ratio forced to 0) | FR2 |

MU24 is committed as `crates/rcfd-fem/tests/si_eas_hg5.mutation.patch` (made with `git diff`), first line
`# expect-fail: cargo test --release -p rcfd-fem --target-dir target/mutation --test si_eas_hg5 fr_fbar_reference_controls`.

The mutations are applied by a script, one at a time, to a single `git archive` copy of the branch head (after the patch
commit) in the scratch folder, made a git repository, by exact text replacement (each old text checked to occur once),
the source restored before the next, all built in the copy's `target/mutation`. Before each run `git diff --stat` in the
copy shows the changed source; a mutant that does not compile is not a run and is reported. Each mutant runs once, as two
commands: M-A `cargo test --release -p rcfd-fem --target-dir target/mutation --no-fail-fast --test si_eas_hg4 --test si_eas_hg3 --test si_eas_hg3_rl -- --test-threads=2 --nocapture`
(ADR 0636's mutation run) and M-B `cargo test --release -p rcfd-fem --target-dir target/mutation --test si_eas_hg5 fr_fbar_reference_controls -- --nocapture`.
MU24 is applied by `git apply` of the committed patch, and M-B is its first line's command. A mutation is caught by a check
if the check's row prints MISSED, or the test that holds the row fails by a panic in its computation. The mutant binaries
are deleted before any unpatched run in that target. MU0, the copy without a mutation, is run first in the same way and
must pass. Separately, every committed `crates/*/tests/*.mutation.patch` is checked to still apply to the branch head
(`git apply --check`).

## Size

Size (agent): done; 0; 1; 1; 95000

(Expected done: the library paths of rule L and F-bar and the test files are those of ADR 0636's and ADR 0649's runs, which
met every row here, and FR2 caught MU24 there; the ten later commits on the two library files are opt-ins. No further
registration. One heavy run: G5, about five minutes. One question for the maintainer: the default, carried as out of
scope. Bytes to read: the brief's reading list 46193, the test files and sites about 49000.)

## Decision rule

- **done** for F-708: every row of the table (PB1 to L1) holds in its single registered run, with no amendment of this
  registration; the defaults are bit-identical (B5, B6, S5, L1); and each of MU21 to MU24 is caught by the check it must be
  caught by (MU24 by FR2).
- **partial**: otherwise, with the test files built and the default bits unchanged: a check missed (recorded as a miss with
  its number and cause; by rule 2 it would be held as a `*_known_miss` record with its limit intact, which needs an
  amendment, and the item stays partial), a check met only after an amendment, a check not run or not decided, or a
  mutation not caught by the check it must be caught by.
- **todo**: the test files do not build or a default bit (B5, B6, S5, L1) changes.

## What is not covered

- What ADR 0636 lists under "Limits (not covered)": one material law (neo-Hookean), one Poisson ratio (`0.49`), one load
  level per case, regular meshes for the load cases, two mesh levels; no tension, shear load, contact punch or history
  material; the comparison is element against element, F-bar not a converged reference; the tip face constraint of the
  cantilever.
- Distorted meshes under load (F-719, ADR 0649), other materials and loads (the lead's decision).
- `si_fbar.rs`, the distorted-mesh tests of `si_eas_hg5.rs` (FR1 among them) and the rest of `rcfd-fem`'s integration tests
  (rule 7; the lead's run).
- ADR 0636's remaining question 1 (MU24) is what the lead decided and this registration answers; question 2 (rule L's own
  stiffness under load) and 3 (the default) are not this work's.

## Open questions for the maintainer

1. **The default** (ADR 0636 remaining question 3): every stabilisation rule of the incompatible Hex8 stays opt-in.
   Options: (a) keep opt-in; (b) a new item that makes rule L the default of `SolidFormulation::Incompatible`, which would
   change default results and hash tables. Recommendation: (a); a default change is the maintainer's and outside this work
   (rule 6), so it is listed, not taken.
