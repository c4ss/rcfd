# ADR 0984: F-732 registration: ADR 0655's checks run again on main in their amended form, with a catcher for each mutation of the backtracking of the incompatible-mode update

Status: **REGISTERED 2026-12-01, written before any code of F-732 under this registration and before any run of its
checks.** Before this text nothing of this registration was compiled or run: the files under "What was read" were read,
`df -h /e` gave 460 GB free on E:, free physical memory was 15.3 GB with no cargo or rustc process running, and every number
below that is not a limit is taken from ADR 0655's Addendum 1, not measured again. Results go in the addenda at the end;
nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f732-backtracking-catchers.md` ([the brief](briefs/f732-backtracking-catchers.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f732-backtracking-catchers`, at
the brief's commit 094bc854 (equal to `origin/main` when this was written). Scratch folder
`E:/projects/cfd/w49i-work/f732-backtracking-catchers-scratch`, with `CARGO_TARGET_DIR` its `target` and
`CARGO_BUILD_JOBS=8`. This is a further registration of roadmap item F-732 under rule 13; its parent is
[ADR 0655](0655-f732-registration-the-inverted-iterate-of-the-incompatible-hex8-at-the-punch-edge.md), whose checks it runs
again.

## The item and the lead's decision

The acceptance of F-732 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. The punch block of ADR 0649 on the 8^3 mesh at 0.25 h (seed 0xF719_0008) with rule L: the cause of the inverted point at 67.5 per cent of the load located (the incompatible-mode field of the element against the compatible one along the path); the driver's line search, and an opt-in backtracking of the mode update when a point inverts, each measured on the same set-up; if one passes the load, reaction and displacement within the ADR 0636 tolerance (10 per cent) of the F-bar Hex8 and the loaded state positive definite; the plain element on the 4^3 mesh at 0.25 h reported; the default bits unchanged.

Its gap: "Only one of five mutations of the backtracking was caught by registered checks. The line search alone fails and
the backtracking alone fails at 0.89; only both together pass. Not covered: a sufficient-decrease test, other meshes and
seeds, other materials (F-739)."

The lead's decision of 2026-11-30 (in the brief): ADR 0655's checks are run again on main, registered from the start in
the form its amendments 1 and 2 gave them, limits unchanged; for each of the five mutations of the backtracking a catcher
among the registered checks, or a new fast check in a new test file through the library's public API, named with the
reason its data reaches the mutated line, all before any run; no library change; no amendment, as ADRs 0855, 0856 and 0874
did for F-683, F-633 and F-528, on the maintainer's standing instruction of 2026-11-26 (go with the recommended option
always). Scope that ADR 0655 names as not covered is not this work's.

ADR 0655's clauses are kept: **c0** every limit registered; **c1** the set-up (the punch block of ADR 0649 on `8^3` at `a =
0.25`, seed `0xF719_0008`, rule L); **c2** the cause of the inverted point located; **c3** the driver's line search measured
on c1; **c4** the opt-in backtracking measured on c1; **c5** if one of c3, c4 passes the load, `e_R`, `e_w` against F-bar
`<= 0.10` and the loaded state positive definite; **c6** the plain element (`Off`) on `4^3` at `a = 0.25` reported; **c7**
the default bits unchanged.

## What was read

AGENTS.md; the rules (version 6, in full); the brief (in full); ADR 0655 in full (the readings c1 to c7, the arithmetic,
D1 and D2, the checks, the hypotheses of CA, the controls NC1 to NC3 and BA, the mutations MB1 to MB5, the decision rule,
amendments 1 and 2, Addendum 1 and its roadmap entries); the decisions of ADR 0658 and ADR 0660 (their Addendum 1
"Decision" paragraphs only); [ADR 0980](0980-f624-registration-adr-0566-checks-run-unamended.md) for the form of a
registration that runs a parent's checks again; the test file on main `crates/rcfd-fem/tests/si_eas_hg6.rs` (lines 1 to
550 and 700 to 1066 in full; the replica of the local iteration and the diagnosis by their signatures); the library at
the paths of the checks: `crates/rcfd-fem/src/nl_incompatible.rs` (`IncompatibleModeUpdate` and its `From<bool>`, lines
111 to 140; `converged`, lines 596 to 712; `backtracked` and `MODE_HALVINGS`, lines 919 to 983; `evaluate`, lines 985 to
1060), `crates/rcfd-fem/src/nonlinear.rs` (`hex8_evaluate`, lines 605 to 625; the driver's two evaluations of an
Incompatible Hex8 in `internal_force_field` and `force_and_tangent`, lines 1036 to 1056 and 1136 to 1154),
`crates/rcfd-fem/src/model.rs` (the flags and `incompatible_mode_update`, lines 1060 to 1115); ADR 0655's diff of commit
5ae69e54 for those files; ADR 0655's mutation script `w49i-work/f732-scratch/mutate.py` (its exact texts of MB1 to MB5);
the head of an existing committed patch (`crates/rcfd-fem/tests/si_eas_hg5.mutation.patch`) for the form; the rows of
[the tolerance table](../process/tolerances.md); the roadmap entry of F-732 (by a script). No source outside the
repository; no vendor's.

**Main against what ADR 0655 measured.** ADR 0655's registered run was on its test commit 5ae69e54 and its met rows on
9191c72f (amendment 1); both are ancestors of main. `git diff --stat` from them to 094bc854 gives:

- unchanged (empty diff from 9191c72f): `crates/rcfd-fem/tests/si_eas_hg6.rs` and the four bit records of B6
  (`si_eas_hg3_bits.rs`, `si_eas_hg_default_bits.rs`, `si_eas_default_bits.rs`, `si_fbar_default_bits.rs`);
- changed (from 5ae69e54): `nl_incompatible.rs` (775 insertions), `nonlinear.rs` (763), `model.rs` (138), `nl_transient.rs`
  (111), `rotating.rs` (11), by later opt-in items (F-739 ADR 0658, F-740 ADR 0660, F-742 ADR 0666, F-748 ADR 0668, F-767
  ADR 0688, F-774 ADR 0694, F-780 ADR 0719, F-797 ADR 0726, F-847 ADR 0729 among them). At the paths of the checks:
  - the driver no longer passes `model.incompatible_mode_backtracking()` but `model.incompatible_mode_update()` (an
    `IncompatibleModeUpdate`), and a further argument `model.incompatible_mode_warm_start()` (`nonlinear.rs` lines 1050,
    1051 and 1149, 1150). With only the backtracking flag set, `incompatible_mode_update()` is `Backtracking` (the decrease
    and trust-region flags are off by default), and with the warm start off `evaluate` calls `converged` with no start, as
    5ae69e54 did;
  - `converged` takes the update, a start and a record: with `Backtracking`, no start and no record its arithmetic is
    5ae69e54's (`alpha` from 0, the same step, `step` now carries a third entry that is NaN without the decrease test);
  - `backtracked` takes `decrease` and returns the halvings: with `decrease` false an `Ok` returns at once and the inverted
    branch halves `alpha = alpha_j - 2^-m delta` exactly as 5ae69e54 did (lines 966 to 975);
  - `hex8_evaluate` passes `false` and the warm state of ADR 0729 (it is not on the paths of the checks).

So the checks run ADR 0655's backtracking behind default-off branches; that the set-up gives ADR 0655's numbers is checked
by NC3 (F-bar against ADR 0649's eight digits) and NC1 (the default fails at element 476 in `[0.67, 0.68]`). The mutation
texts of ADR 0655 are applied to main as below; three of them had to be placed by their indentation or adapted, which the
mutation table states.

## Arithmetic done before the code (disclosed)

None beyond the margins of the check table (limit over the estimate) and the two reasons below.

1. **Why ADR 0655's registered checks did not catch MB1, MB2, MB4, MB5.** Each of these makes the backtracking fail where it
   was needed. The registered checks that use the backtracking (BT and its rows DB4b, SLb, T-FD, BA, P) already missed on
   the unmutated library, because the backtracking alone fails at load factor `0.89` on c1; so a mutation that also makes
   it fail changes no met row (amendment 2's reading of "caught"). The rows that changed under them were reported rows: the
   two remedies together on c1, and the backtracking alone on the `4^3` plain element (c6), both of which pass unmutated
   (ADR 0655 Addendum 1). A catcher is therefore a check with a limit on one of those two passing runs.
2. **Why their data reaches the mutated lines.** On c1 with rule L the default fails at element 476 with an inverted point at
   load factor `0.675` (NC1; `det F = -8.05e-2`), and CA shows the cause is an inverted local iterate of the modes from a
   state with `dc > 0` (ADR 0655 Addendum 1). With the backtracking on, `converged` calls `backtracked` at every iterate of
   every Incompatible element (MB1's call sites route every evaluation of the driver there; MB4 replaces that call), and at
   element 476 from load factor `0.675` an iterate after a step inverts, so the inverted branch with a last step is entered
   (MB2's and MB5's lines, `nl_incompatible.rs` lines 970 and 971). On `4^3` with `Off` the default fails in the same way at
   element 53 at `0.675` (`det F = -7.13e-2`, the first iterate overshooting: `d1 = -0.059` at `u_T`), so the same branch
   is entered there. That run of the backtracking alone passing on `4^3`, and of the two together passing on c1, needs the
   branch to halve from `alpha_j` and continue: each of the four mutations breaks that.

## Design

No library change and no edit of an existing test. ADR 0655's checks are the tests on main in `si_eas_hg6.rs`, registered
here in the form amendment 1 gave them: `ca_cause_of_the_inverted_point` (CA, line 806), `db4_met_rows` (NC1, NC3 and the
line-search measurement, line 1040), `nc2_backtracking_changes_no_bit_where_not_needed` (NC2, line 986),
`plain_element_4_cubed_reported` (c6, line 1016), and the ignored record `db4_line_search_and_backtracking_known_miss`
(line 829), which holds P, BT, DB4b, SLb, T-FD and BA with their limits intact and is run once with `--ignored` as their
measurement (it is not edited, and its expected outcome is a failure). The diagnosis `a1_diagnosis_bt_element_475` has no
limit and is not run.

### D1. The new test file `crates/rcfd-fem/tests/si_eas_hg6_backtracking_f732.rs` (the catchers)

Through the library's public API only: `SolidModel::set_incompatible_mode_backtracking`,
`SolidModel::set_incompatible_stabilisation`, `rcfd_fem::nonlinear::{solve, tangent, NewtonOptions}` (with
`line_search`), `rcfd_fem::builders::hex_box` and the mesh and eigenvalue functions `si_eas_hg6.rs` uses. The code the
mutations change (`backtracked` and `converged` in `nl_incompatible.rs`, the driver's two call sites in `nonlinear.rs`) is
library code that `solve` reaches for every Incompatible Hex8 of the model (arithmetic 2); none of it is private to a test
crate. The helpers that build the set-up are copied from `si_eas_hg6.rs` (the SplitMix64 generator, `distort`,
`block_mesh`, `material`, `model_of`, `constrain`, `run_block`, `free_tangent`, `stability`, `Checks`), as ADR 0655 copied
them from `si_eas_hg5.rs`; the helpers are not what a mutation changes. Its leading comment names ADR 0984 and F-732 (rule
12). Two tests, each a default (not ignored) test:

- `k1_line_search_with_backtracking_8_cubed_rule_l`: on c1 (`8^3`, `a = 0.25`, seed `0xF719_0008`, rule L, punch `0.1`,
  `NewtonOptions::new(10).threads(4)`): F-bar (`K1f`), the line search alone (`K1n`), the line search with the backtracking
  (`K1`, its rows `K1c`, `K1r`, `K1w`, `K1s`, `K1l`).
- `k2_backtracking_alone_plain_element_4_cubed`: on `4^3`, `a = 0.25`, seed `0xF719_0004`, `Off`, punch `0.1`, the same
  options: F-bar (`K2f`), the default (`K2n`), the backtracking alone (`K2`, its rows `K2c`, `K2r`, `K2w`, `K2s`, `K2l`).

`K1` is ADR 0655's reported "both together" on c1 and `K2` its reported c6 backtracking, now with limits (ADR 0655's own
limits of c5); `K1n` and `K2n` show that the passing run needs the backtracking (its data reach the inverted branch).

### D2. The committed mutation (rule 16)

No mutation patch is committed for `si_eas_hg6.rs`. MB2 is committed as
`crates/rcfd-fem/tests/si_eas_hg6_backtracking_f732.mutation.patch`, made with `git diff`, its first line `# expect-fail:
cargo test --release -p rcfd-fem --target-dir target/mutation --test si_eas_hg6_backtracking_f732
k2_backtracking_alone_plain_element_4_cubed`.

### The registered run

Made once, in the worktree, at the commit that adds D1 and D2, in this order, each command once:

1. `cargo test -p rcfd-fem --release --lib --test si_eas_hg6 --test si_eas_hg6_backtracking_f732 --test si_eas_hg3_bits
   --test si_eas_hg_default_bits --test si_eas_default_bits --test si_fbar_default_bits --test si_eas_hg5 --test
   si_eas_hg3 --test si_hex8x --test si_eas --test si_eas_hg --test si_eas_hg2 -- --test-threads=1 --nocapture`
2. `cargo test -p rcfd-fem --release --test si_eas_hg6 -- --ignored --exact db4_line_search_and_backtracking_known_miss
   --test-threads=1 --nocapture` (expected to fail: P, DB4b, SLb, T-FD, BA missed as in ADR 0655)
3. `cargo test -p rcfd-api --release --test baseline_hashes`

Ignored tests other than step 2's are not run. Before the run, by rule 7: `python scripts/fmt_check.py rcfd-fem` and
`cargo clippy -p rcfd-fem --release --all-targets -- -D warnings`.

## Checks

Every limit of ADR 0655's rows is ADR 0655's, unchanged. The rows of D1 take ADR 0655's limits of c5 and of NC1, NC3.
Estimates are ADR 0655's measured or reported numbers (Addendum 1); margins are limit over estimate, 1 for an exact
equality or a count, "none" where the limit is 0 and the estimate positive. Lines are those of 094bc854 of the assertion
or of the call that records the row (`Checks` prints `met` or `MISSED`; `Checks::finish` asserts, `si_eas_hg6.rs` line 73);
the lines of D1's rows are given in the addendum (the file is written after this registration).

| Id | Clause | Check (test, line) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| CA | c2 | `ca_cause_of_the_inverted_point` (`si_eas_hg6.rs` line 810): exactly one of H1, H2, H3 holds by ADR 0655's criteria, element 476 | one holds | ADR 0655 CA | H1 alone | 1 | code verification |
| LS | c3 | `db4_met_rows` (line 1059) and the known-miss record (lines 855 to 866): the line search on c1, converged or the error | measured; DB4l, SLl if it converges | the acceptance of F-732 (c3); ADR 0655 LS | fails at element 476, load factor `0.675` | 1 | code verification |
| BT | c4 | the known-miss record (lines 868 to 878): the backtracking alone on c1, converged or the error | measured; DB4b, SLb if it converges | the acceptance of F-732 (c4); ADR 0655 BT | fails at element 475, load factor `0.890625` | 1 | code verification |
| DB4b | c5 | the known-miss record (lines 818, 819 by `remedy_rows`): `e_R`, `e_w` of BT against F-bar | `<= 0.10` each | the acceptance of F-732 (ADR 0636, 10 per cent); ADR 0655 DB4b | NaN (no state): misses | none | solution verification |
| SLb | c5 | the known-miss record (lines 821, 822): negative eigenvalues of `K_ff`; lowest over largest diagonal | `0`; `> 0` | the acceptance of F-732 (positive definite); ADR 0655 SLb | NaN: misses | none | code verification |
| P | c5 | the known-miss record (line 879): one of LS, BT converges with its DB4 and SL rows met | holds | ADR 0655 P | neither: misses | 1 | solution verification |
| T-FD | c4 | the known-miss record (line 933): element 476 at the BT state, `max abs(K - K_fd) / max abs(K)`, step `1e-7` | `<= 1e-6` | ADR 0655 T-FD (ADR 0506 T1) | NaN (no BT state): misses | none | code verification |
| BA | c4 | the known-miss record (line 934): element 476 at the BT state without the backtracking returns the inversion error | holds | ADR 0655 BA | no BT state: misses | 1 | code verification |
| NC1 | c1, c7 | `db4_met_rows` (lines 1050 to 1057): the default on c1 fails, the error names element 476, failing load factor in `[0.67, 0.68]` | as stated | ADR 0655 NC1 | element 476, `0.675` | 1 | code verification |
| NC2 | c7 | `nc2_backtracking_changes_no_bit_where_not_needed` (lines 991, 1005): rule L, `8^3` at `0.1 h` and the `10 x 2 x 2` cantilever at `0.25 h`, with and without the backtracking | 0 values differ in bits, each | ADR 0655 NC2; tolerance table, "Bit-identity of default output" | 0, 0 | 1 | unchanged default output |
| NC3 | c5 | `db4_met_rows` (lines 1045, 1046): F-bar on c1 against `R = 0.34220247`, `w_c = 0.06389947` | `<= 1e-6` each | ADR 0655 NC3 | `8.9e-9`, `7.3e-8` | 112, 13.7 | unchanged default output |
| C6 | c6 | `plain_element_4_cubed_reported` (line 1016): the default, the line search, the backtracking, both, on `4^3` `Off`, and the cause measures of element 53; reported | reported (the test passes) | the acceptance of F-732 (c6); ADR 0655 c6 | runs and passes | 1 | code verification |
| K1f | c5 | `k1_...`: F-bar on c1 against `R = 0.34220247`, `w_c = 0.06389947` | `<= 1e-6` each | ADR 0655 NC3 | `8.9e-9`, `7.3e-8` | 112, 13.7 | unchanged default output |
| K1n | c3 | `k1_...`: the line search alone on c1 fails and its error names element 476 | both hold | ADR 0655 Addendum 1, LS | fails at element 476 | 1 | code verification |
| K1c | c5 | `k1_...`: the line search with the backtracking on c1 converges | holds | ADR 0655 Addendum 1 (both together) | converges, 11 increments | 1 | code verification |
| K1r | c5 | `k1_...`: `e_R = abs(R / R_Fbar - 1)` of K1 | `<= 0.10` | the acceptance of F-732 (ADR 0636, 10 per cent); ADR 0655 c5 | `0.0750` | 1.33 | solution verification |
| K1w | c5 | `k1_...`: `e_w = abs(w_c / w_Fbar - 1)` of K1 | `<= 0.10` | the acceptance of F-732; ADR 0655 c5 | `0.0287` | 3.48 | solution verification |
| K1s | c5 | `k1_...`: negative eigenvalues of `K_ff` at K1's state (`count_below`, shift 0) | `0` | the acceptance of F-732 (positive definite); ADR 0655 SLb | 0 | 1 | code verification |
| K1l | c5 | `k1_...`: lowest eigenvalue of `K_ff` over its largest diagonal at K1's state | `> 0` | the acceptance of F-732; ADR 0655 SLb | `1.81e-3` | none | code verification |
| K2f | c6 | `k2_...`: F-bar on `4^3` against `R = 0.38316202`, `w_c = 0.07044819` | `<= 1e-6` each | ADR 0655 NC3's limit, on ADR 0655 Addendum 1's F-bar values of c6 | `1.3e-8`, `7.1e-8` (the rounding of eight digits) | 77, 14.1 | unchanged default output |
| K2n | c6 | `k2_...`: the default (`Off`, no backtracking) on `4^3` fails and its error names element 53 | both hold | ADR 0655 Addendum 1, c6 | fails at element 53, `0.675` | 1 | code verification |
| K2c | c6 | `k2_...`: the backtracking alone on `4^3` `Off` converges | holds | ADR 0655 Addendum 1, c6 | converges, 11 increments | 1 | code verification |
| K2r | c6 | `k2_...`: `e_R` of K2 against F-bar on `4^3` | `<= 0.10` | the acceptance of F-732 (ADR 0636, 10 per cent); ADR 0655 c5 | `0.0687` | 1.46 | solution verification |
| K2w | c6 | `k2_...`: `e_w` of K2 | `<= 0.10` | the acceptance of F-732; ADR 0655 c5 | `0.0376` | 2.66 | solution verification |
| K2s | c6 | `k2_...`: negative eigenvalues of `K_ff` at K2's state | `0` | the acceptance of F-732; ADR 0655 SLb | 0 | 1 | code verification |
| K2l | c6 | `k2_...`: lowest eigenvalue over largest diagonal at K2's state | `> 0` | the acceptance of F-732; ADR 0655 SLb | `7.35e-3` | none | code verification |
| B6 | c7 | `si_eas_hg3_bits`, `si_eas_hg_default_bits`, `si_eas_default_bits`, `si_fbar_default_bits` | pass | ADR 0655 B6; rule 3 | pass | 1 | unchanged default output |
| S5 | c7 | `cargo test -p rcfd-api --release --test baseline_hashes` | pass | ADR 0655 S5; rule 3 | pass | 1 | unchanged default output |
| S6 | | `python scripts/fmt_check.py rcfd-fem`; `cargo clippy -p rcfd-fem --release --all-targets -- -D warnings` | clean | ADR 0655 S6; rule 7 | clean | 1 | code verification |
| S7 | c7 | `cargo test -p rcfd-fem --release --lib`; `si_eas_hg5`, `si_eas_hg3`, `si_hex8x`, `si_eas`, `si_eas_hg`, `si_eas_hg2` | pass | ADR 0655 S7; rule 7 | pass | 1 | unchanged default output |
| BC | c7 | no library change: `git diff 094bc854 --stat -- crates/rcfd-fem/src crates/rcfd-api` empty at the branch head | empty | the brief; rule 3 | empty | 1 | unchanged default output |

DB4l and SLl (ADR 0655) apply only if LS converges; the estimate is that it does not. No row is of kind validation: the
item claims agreement with the F-bar Hex8, another discretisation, not with a measured case.

Expected outcome, fixed now: every row met except P, DB4b, SLb, T-FD and BA, which miss in step 2 as in ADR 0655
(no library change, so the backtracking alone still fails at `0.89` on c1). A miss is recorded as a miss with its number
and its cause and is not run again; P and its rows are already held by the record `db4_line_search_and_backtracking_known_miss`
with their limits intact (rule 2), so no new record is needed for them. A miss of any other row would need an amendment
for its record, and the item stays partial.

## Negative controls and planned mutations

Controls, each must hold so that the checks are not vacuous:

| Id | Control | Must hold |
|---|---|---|
| NC1 | the default on c1 fails as in ADR 0649 (row above) | the set-up reproduces the miss; the opt-in is off by default |
| NC2 | the opt-in where nothing inverts (row above) | bitwise equal |
| NC3, K1f, K2f | F-bar against ADR 0655's values (rows above) | the reference is ADR 0655's |
| K1n | the line search alone on c1 fails at element 476 (row above) | K1's pass needs the backtracking |
| K2n | the default on `4^3` fails at element 53 (row above) | K2's pass needs the backtracking |

The mutations are ADR 0655's five, by the texts of its `mutate.py`, placed on main (line of 094bc854):

| Id | Mutation (site) | Must be caught by |
|---|---|---|
| MB1 | the driver ignores the opt-in: `model.incompatible_mode_update(),` replaced by `false,` at both call sites (`nonlinear.rs` lines 1050, 1149; ADR 0655's text replaced `model.incompatible_mode_backtracking(),`, the argument that stood there) | K1c (with K1r, K1w, K1s, K1l), K2c (with its rows) |
| MB2 (committed, rule 16) | the halved step not halved: in the inverted branch of `backtracked`, `let t = 0.5f64.powi(m as i32);` replaced by `let t = 1.0f64 + 0.0 * m as f64;` (`nl_incompatible.rs` line 970, the occurrence with 24 spaces of indentation; lines 947 and 961 are the decrease test's, added by ADR 0658, and are not changed) | K1c, K2c (and their rows) |
| MB3 | the backtracking always on: `model.incompatible_mode_update(),` replaced by `true,` at both call sites | NC1 (the default no longer fails at element 476 in `[0.67, 0.68]`), K1n, K2n; not NC2 |
| MB4 | at the first inverted iterate the previous iterate is returned as converged: the call `backtracked(...)?` of `converged` (lines 667 to 677) replaced by ADR 0655's text adapted to the pair the branch now yields: `match extended(points, material, &v, state, context, pen) { Ok(e) => (e, 0), Err(e) => match step { Some((base, _, _)) => { v[NODES..].copy_from_slice(&base); return Ok((base, extended(points, material, &v, state, context, pen)?)); } None => return Err(e), }, }` | K1c, K2c (and their rows) |
| MB5 | the halved step taken from the inverted iterate: `*alpha = std::array::from_fn(... base[k] - t * delta[k]);` replaced by ADR 0655's `*alpha = std::array::from_fn(... alpha[k] - t * delta[k] + 0.0 * base[k]);` (line 971, the occurrence with 24 spaces of indentation; line 962 is the decrease test's) | K1c, K2c (and their rows) |

(The closures are written `...` in the table only because a table cell cannot hold the bar of a Rust closure; the scripts
use the full texts, with `|k|`.)

"Caught", in amendment 2's form: a test that passes in the registered run (step 1) fails under the mutation, by a row its
line names printing `MISSED`. The known-miss record is not run under the mutations (it misses unmutated).

How. One `git archive` copy of the branch head after D1 and D2 in the scratch folder, made a git repository of one commit
so that `git diff --stat` shows each change; each mutation alone, by a script, by exact text replacement with the count
of occurrences asserted (MB2 by `git apply` of the committed patch), `git diff --stat` shown before each run, the copy
reset after each; built with `--target-dir target/mutation` inside the copy. For each mutation, once: `cargo test -p
rcfd-fem --release --target-dir target/mutation --no-fail-fast --test si_eas_hg6 --test si_eas_hg6_backtracking_f732 --
--test-threads=1 --nocapture`. For MB2 the committed patch's own command is that run's
`k2_backtracking_alone_plain_element_4_cubed`. The copy is deleted at the end.

## Size

Size (agent): partial; 0; 0; 1; 150000

(Expected partial: no library change, so P, DB4b, SLb, T-FD and BA miss again in step 2, as in ADR 0655; every other row
met and every mutation caught. No further registration expected from this work. No heavy run: the slowest test is ADR
0655's `ca_cause_of_the_inverted_point`, under two minutes. One question for the maintainer: the reading of c5. Bytes to
read: the brief's 57109 plus `si_eas_hg6.rs` and the library sites.)

## Decision rule

- **done** for F-732: every row of the table met in its single registered run with no amendment of this registration
  (P, DB4b, SLb, T-FD and BA included, ADR 0655's limits); the defaults bit-identical (NC2, B6, S5, S7, BC); the controls
  hold; and each of MB1 to MB5 caught by a check its row names.
- **partial**: otherwise: a row missed (recorded as a miss with its number and its cause), a row met only after an
  amendment, a row not run, a control that does not hold, or a mutation not caught by a check its row names.
- **todo**: NC2, B6 or S5 fails (a default bit changed), or the test files could not be built or run.

## What is not covered

- What ADR 0655 lists under "Limits (not covered)": one mesh, seed, material and load case; the backtracking tests only the
  domain; no warm start; `u_T` stands in for the driver's failing trial; `hex8_force_and_tangent_at` without the
  backtracking; the default stays without it.
- The diagnosis `a1_diagnosis_bt_element_475` (no limit) is not run again.
- The remedies of F-739 (ADR 0658, the decrease test) and F-740 (ADR 0660, the warm start) are other items.
- The whole `rcfd-fem` integration suite: left to the lead's push and full run (rule 7); the named files are run.

## A question of scope, registered before the run

1. **The reading of c5.** The acceptance says "if one passes the load" the limits apply; ADR 0655 made P ("one of LS, BT
   passes with its rows") a row its done requires, and this registration keeps P with that limit, as the brief asks. With
   no library change P misses again, so F-732 stays partial by this rule whatever the catchers show. Options: (a) keep P as
   ADR 0655 registered it: F-732 stays partial until the line search alone or the backtracking alone passes c1, which is
   the subject of F-739 and F-740; (b) read c5 as the acceptance words it, a condition: the line search and the
   backtracking each measured (c3, c4) and neither passing the load leaves c5 with nothing to check, so F-732 is done if
   every other row is met and every mutation caught; (c) close F-732 as partial and move its remaining clause to F-739.
   Recommendation: (b), since the acceptance asks for each remedy to be measured and states its limits only for one that
   passes, and the combination that passes is now guarded by K1 with c5's limits. It changes the status of an item, so it
   is not taken here (rule 6).

## Addendum 1: results (2026-12-04)

Commits: the registration ec48ca36 (alone); 37424da5 the catchers `crates/rcfd-fem/tests/si_eas_hg6_backtracking_f732.rs`
(D1) and the committed mutation `crates/rcfd-fem/tests/si_eas_hg6_backtracking_f732.mutation.patch` (MB2, D2); this
addendum with the proposal file. No library file and no existing test changed; nothing was amended. Logs and the mutation
script are in `E:/projects/cfd/w49i-work/f732-backtracking-catchers-scratch` (`fmt.log`, `clippy.log`, `run1.log`,
`run2.log`, `run3.log`, `mutations.log`, `mut-MB1.log` to `mut-MB5.log`). The work was interrupted once by a usage limit
after step 3 of the registered run; it resumed with the mutations, and no step was run twice.

Before the registration's commit `cargo test -p rcfd-cli --release --test docs_site` was run once as the brief's link check
(2 passed). Before the registered run, at 37424da5: `python scripts/fmt_check.py rcfd-fem` exit 0 (398 target files);
`cargo clippy -p rcfd-fem --release --all-targets -- -D warnings` exit 0, no warning. The registered run, each command once,
at 37424da5:

- step 1 (`run1.log`, exit 0): `rcfd-fem --lib` 17 passed, 1 ignored (its own); `si_eas` 8 passed, 1 ignored;
  `si_eas_default_bits` 1; `si_eas_hg` 8 passed, 1 ignored; `si_eas_hg2` 3 passed, 5 ignored; `si_eas_hg3` 4 passed, 6
  ignored; `si_eas_hg3_bits` 1; `si_eas_hg5` 3 passed, 3 ignored; `si_eas_hg6` 4 passed, 2 ignored (the known-miss record
  and the diagnosis); `si_eas_hg6_backtracking_f732` 2 passed; `si_eas_hg_default_bits` 1; `si_fbar_default_bits` 1;
  `si_hex8x` 8 passed, 1 ignored;
- step 2 (`run2.log`, exit 101, as registered): `db4_line_search_and_backtracking_known_miss` failed with P, T-FD and BA
  missed;
- step 3 (`run3.log`, exit 0): `baseline_hashes` 3 passed, 1 ignored (its own).

The lines of D1's rows in `si_eas_hg6_backtracking_f732.rs`: K1f 285, 286; K1n 288, 289; K2f 314, 315; K2n 317, 318; the
remedy rows by `remedy_rows` (lines 258 to 263, called at 298 for K1 and 327 for K2); `Checks::finish` line 53.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| CA | exactly one of H1, H2, H3 | H1 only (element 476: `dc` 0.907, 0.892, 0.886, 0.883; `de` 0.984, 0.981, 0.980, 0.980 along the path) | yes |
| LS | measured | fails: element 476 inverted (`det F = -8.05e-2`), load factor `0.675` | measured |
| BT | measured | fails: element 475, load factor `0.890625` to `0.89375`, the modes not converged in 25 local iterations (relative residual `1.066e-1`) | measured |
| DB4b | `<= 0.10` each | NaN (no BT state) | **no** |
| SLb | `0`; `> 0` | NaN (no BT state); the row is not printed by the test when BT fails | **no** |
| P | holds | neither LS nor BT passes | **no** |
| T-FD | `<= 1e-6` | NaN (no BT state) | **no** |
| BA | holds | no BT state (0) | **no** |
| NC1 | fails, element 476, `[0.67, 0.68]` | fails, element 476, `0.675` | yes |
| NC2 | 0, 0 | 0, 0 | yes |
| NC3 | `<= 1e-6` each | `8.9075e-9`, `7.3134e-8` | yes |
| C6 | reported | passes; the default and the line search fail at element 53, `0.675`; the backtracking alone `e_R 6.8664e-2`, `e_w 3.7561e-2`, 0 negative, `7.3539e-3`; cause H1 | yes |
| K1f | `<= 1e-6` each | `8.9075e-9`, `7.3134e-8` | yes |
| K1n | both hold | fails, element 476 | yes |
| K1c | holds | converges, 11 increments | yes |
| K1r | `<= 0.10` | `7.5010e-2` | yes |
| K1w | `<= 0.10` | `2.8707e-2` | yes |
| K1s | `0` | 0 | yes |
| K1l | `> 0` | `1.8133e-3` | yes |
| K2f | `<= 1e-6` each | `5.6544e-9`, `6.3953e-8` | yes |
| K2n | both hold | fails, element 53 | yes |
| K2c | holds | converges, 11 increments | yes |
| K2r | `<= 0.10` | `6.8664e-2` | yes |
| K2w | `<= 0.10` | `3.7561e-2` | yes |
| K2s | `0` | 0 | yes |
| K2l | `> 0` | `7.3539e-3` | yes |
| B6 | pass | the four bit records pass | yes |
| S5 | pass | 3 passed, 1 ignored | yes |
| S6 | clean | fmt and clippy clean | yes |
| S7 | pass | as listed in step 1 | yes |
| BC | empty | `git diff 094bc854 --stat -- crates/rcfd-fem/src crates/rcfd-api` empty | yes |

Controls: NC1, NC2, NC3, K1f, K2f, K1n and K2n hold. The misses of P, DB4b, SLb, T-FD and BA are those registered as
expected, with ADR 0655's cause (the backtracking alone does not converge the modes of element 475 within 25 local
iterations at `0.89` of the load); they are already held by the ignored record `db4_line_search_and_backtracking_known_miss`
with their limits intact, which was not edited.

**Mutations** (one `git archive` copy of 37424da5 made a git repository of one commit, `mutate.py`, `--target-dir
target/mutation` in the copy; `git diff --stat` showed the change before each run and each log has the `Compiling rcfd-fem`
line; the copy was reset after each and deleted at the end):

| Id | Must be caught by | Caught by | As registered |
| --- | --- | --- | --- |
| MB1 the driver ignores the opt-in | K1c, K2c | K1c, K1r, K1w, K1s, K1l (K1 fails at element 476, `0.675`, as the default); K2c and its rows (element 53, `0.675`) | yes |
| MB2 (committed) the step not halved | K1c, K2c | the same rows, the same failures as MB1 (`git apply` of the committed patch; its command's test `k2_backtracking_alone_plain_element_4_cubed` failed) | yes |
| MB3 the backtracking always on | NC1, K1n, K2n; not NC2 | NC1 (the default fails at element 475, load factor `0.8906`), K1n (the line search alone now passes), K2n (the default now passes); NC2 held | yes |
| MB4 the previous iterate returned as converged | K1c, K2c | K1c and its rows (singular tangent, pivot `-3.11e5`, at `0.675`), K2c and its rows (singular tangent, pivot `-2.28e5`) | yes |
| MB5 the halving from the inverted iterate | K1c, K2c | K1c and its rows (element 476, `det F = -3.53`), K2c and its rows (element 53, `det F = -3.18`) | yes |

Five of five caught, each by a check its row names. ADR 0655's `si_eas_hg6.rs` default tests passed under MB1, MB2, MB4
and MB5, as in ADR 0655.

**Deviations.** None from the registration: no amendment, no limit changed, no test edited, ignored or run again; each
registered command made once. The SLb row (ADR 0655's) prints nothing when BT fails, since `remedy_rows` is called only for a
converged run; it is counted missed through P, as ADR 0655 counted it. On the tree of this addendum, before its commit:
`cargo test -p rcfd-cli --release --test docs_site`, `python scripts/roadmap_proposals.py check
docs/roadmap/proposals/0984-F-732.json --start 1143` and `python scripts/process_report.py --check`, whose outputs are in
the report.

What was not run: the diagnosis `a1_diagnosis_bt_element_475` (no limit, as registered), the other ignored records of the
named files, and the whole `rcfd-fem` integration suite (rule 7).

Size (actual): partial; 0; 0; 1; 160000

**Decision by the registered rule: partial.** Every row met in its single registered run with no amendment except P, DB4b,
SLb, T-FD and BA, which missed as expected (the backtracking alone fails at `0.89` of the load on c1, element 475, the
modes not converged in 25 local iterations); the defaults are bit-identical (NC2, B6, S5, S7, BC); the controls hold; and
each of MB1 to MB5 is caught by a check its row names. The gap of ADR 0655 about the mutations is closed: the combination
that passes and the backtracking alone on the plain element are now guarded by K1 and K2 with c5's limits.

### Open questions for the maintainer

1. **The reading of c5** (registered before the run). With P kept as ADR 0655 registered it, F-732 stays partial on the
   backtracking alone, which is not this item's to change (no library change). Options: (a) keep P: F-732 stays partial
   until the line search alone or the backtracking alone passes c1, the subject of F-739 (ADR 0658) and F-740 (ADR 0660);
   (b) read c5 as the acceptance words it, a condition: c3 and c4 are measured, neither passes, so c5 has nothing to check,
   and F-732 is done on this run (every other row met, five of five mutations caught); (c) close F-732 as partial and move
   the remaining clause to F-739. Recommendation: (b), since the acceptance asks that each remedy be measured and gives
   limits only for one that passes, and the combination that passes is now guarded by K1 with those limits.

## For the lead: roadmap entries

> Proposed status of F-732: partial.

> ADR 0984, 2026-12-04, partial: ADR 0655's checks run again on main with no amendment and no library change, with new catchers K1 (the line search with the backtracking on the 8^3 block at 0.25 h, rule L: e_R 0.0750, e_w 0.0287, positive definite) and K2 (the backtracking alone on the plain element on 4^3: e_R 0.0687, e_w 0.0376, positive definite); five of five mutations of the backtracking caught (ADR 0655: one); CA (H1), NC1 to NC3 and the bit records met; P, T-FD and BA missed again as registered, the backtracking alone failing at 0.89 of the load (element 475).

> Gap: The line search alone and the backtracking alone each fail on the 8^3 block at 0.25 h (0.675; 0.89, element 475), so ADR 0655's row P and its rows T-FD and BA stay missed (ADR 0984). Whether c5 is a condition that leaves nothing to check when neither passes is open for the maintainer (ADR 0984 question 1). Not covered: a sufficient-decrease test, other meshes and seeds, other materials (F-739, F-740).

## Answers of the maintainer (2026-12-04), written by the lead

Question 1 (how to read clause c5): left to the maintainer, since option (b) would make the item done by a reading of its acceptance, as with F-426 and F-427; until then F-732 is recorded partial. Merged at 34939f95e.

## Answer of the maintainer (2026-12-04)

Question 1 (how to read clause c5): option (b), c5 read as the acceptance words it, a condition; F-732 is done on this record, the maintainer's answer of 2026-12-04 ("approve all recommendations", to the lead's decision brief of that day).
