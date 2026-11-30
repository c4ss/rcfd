# ADR 0889: F-560 registration: ADR 0515's checks of the Newton order reading for an active-set change, run again on main with the catcher of MR4 registered from the start and no amendment

Status: **REGISTERED 2026-11-30, written before any code of F-560 under this registration and before any run of its
checks.** Before this text nothing of this registration was written, compiled or run: the files under "What was read" were
read and the numbers below are taken from the addenda of ADR 0515 and ADR 0521, not measured again. Results go in the
addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f560-newton-order-active-set-unamended.md`
([the brief](briefs/f560-newton-order-active-set-unamended.md)) and follows `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 6. Branch `f560-newton-order-active-set-unamended`, at the brief's commit
4a77d6a9 (equal to `origin/main` when this was written). Scratch folder
`E:/projects/cfd/w49i-work/f560-newton-order-active-set-unamended-scratch`. This is a further registration of roadmap item
F-560; its parent is [ADR 0515](0515-f560-registration-newton-order-reading-for-an-active-set-change.md), whose checks it
runs again, and the catcher of its mutation MR4 is the check A1 of
[ADR 0521](0521-f606-registration-active-set-record-on-a-load-and-unload-solve.md) (F-606).

## The item and the lead's decision

The acceptance of F-560 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. On the sphere and beam solves of ADR 0475 (S1, S2, S3, P1), a reading of the convergence order fit for an active-set change, registered before the run (for example the order of the last three residuals counted from the first correction that does not change the set of yielded points, with a floor of 1e-14, or r_{k+1} <= C r_k^2 over the last two corrections with C registered), gives an order >= 1.8 or the bound on every increment, and the continuum tangent (mutation MU1 of ADR 0475) fails it.

Its gap: "No unmet clause is recorded: the registered bound reading is met on all solves and the earlier uncaught mutation
MR4 is now caught by F-606. Only the maintainer's decision to call it done remains."

The lead's decision of 2026-11-29 (in the brief): ADR 0515's checks are run again on main, with the F-606 check that catches
MR4 registered from the start as its catcher and no amendment, as ADRs 0855, 0856 and 0874 did for F-683, F-633 and F-528, on
the maintainer's standing instruction of 2026-11-26 (go with the recommended option always). The clauses, as ADR 0515 read
them:

- **c0** every limit not stated in the acceptance is registered before the run (this file; ADR 0515's limits unchanged);
- **c1** on S1, S2, S3 and P1 of ADR 0475, a reading fit for an active-set change, registered before the run: ADR 0515 D1,
  the bound `Q(C, F)`, `r_{k+1} <= max(C r_k^2, F)` on every pair `k >= 1` whose correction did not change the yielded set,
  `C = 10`, `F = 1e-13`, with an informative pair (`r_k >= 1e-6`) in every increment; the item's second example (the
  bound), not the order;
- **c2** the bound on every increment (rows Q1, Q2, Q3);
- **c3** the continuum tangent (MU1 of ADR 0475) fails it (row N1);
- and, by rule 3 and ADR 0515's decision rule, the defaults bit-identical (rows B0, B1, B2, B3).

## What was read

AGENTS.md; the rules (version 6, in full); the brief (in full); ADR 0515 in full (what F-560 asks, the arithmetic, D1 to D3,
the checks B0, B1, D1, Q1 to Q3, N1 to N4, the mutations MU1 and MR1 to MR4, the decision rule, Addendum 1 with the
diagnosis of MR4, the remaining questions and the roadmap entries); ADR 0521 in full (D1, D2, the checks A0 to A5, D1, D2,
B1, F1, the mutations MR4, MR1, MR2, MR5, Addendum 1, in which MR4 is caught by A1 and A2); ADR 0874 for the form; the test
files on main `crates/rcfd-fem/tests/sa_j2_order.rs` (446 lines, in full), `crates/rcfd-fem/tests/sa_j2_unload.rs` (458
lines, in full) and `crates/rcfd-fem/tests/sa_j2_order_default_bits.rs` (its head, lines 1 to 40, and its body, lines 180
to 225); `crates/rcfd-fem/src/nonlinear.rs` at the sites of the mutations (`NewtonOptions::record_active_set`, lines 1204,
1264, 1276 to 1278; `yielded_points`, lines 1520 to 1548; the record in `attempt_with`, lines 1907 and 1987 to 1993);
`crates/rcfd-fem/src/mat_j2.rs` at the tangent (line 131); [the tolerance table](../process/tolerances.md);
`verify_patch` of `scripts/push_main.py`; the list of committed `*.mutation.patch` files under `crates/rcfd-fem/tests/`
(none for `sa_j2_order.rs` or `sa_j2_unload.rs`); the roadmap entry of F-560 (by a script).

No arithmetic was done for this registration beyond the margins of the check table (limit over ADR 0515's or ADR 0521's
measured number, or for a lower bound the measured number over the limit).

## Design

No design of its own. The design is ADR 0515 D1 to D3 (the reading, the opt-in diagnostic, the solves); the code is the
library on main and the test files on main, none changed. No new test is written: every clause has a test on main (the table
below gives the assertion of each), and the catcher of MR4, which ADR 0515's registered checks missed, is on main as A1 of
`a_d_f_the_record_against_the_independent_count_on_s4` in `sa_j2_unload.rs` (line 340), registered here from the start.

### The solves (named before the run)

As the test files build them: S1 (`c = 1.25 a`, 8 steps), S2 (`c = 1.5 a`, 10 steps), S3 (`0.98 p_lim`, 20 steps) on the
Hex20 octant of the sphere (`sphere`, `sa_j2_order.rs` line 45), and the six beams P1 at `kappa/kappa_y = 1.25, 1.5, 2, 3,
4, 5` with `ceil(4 kappa/kappa_y)` steps (`beam`, line 125), all in `nine` (line 271), perfectly plastic J2, driver defaults
with `record_active_set` set as the row says. For the catcher of MR4: S4 of ADR 0475 with 16 and 2 steps (`s4`,
`sa_j2_unload.rs` line 192).

### The tests of the run

- T-Q `d1_q1_q2_q3_n2_n3_n4_consistent_tangent` (`sa_j2_order.rs` line 305): D1, Q1, Q2, Q3, N2, N3, N4.
- T-B1 `b1_the_record_is_opt_in_and_changes_no_bit` (line 392): B1.
- T-N1 `n1_continuum_tangent_fails_the_reading` (line 429, `#[ignore]` on main by ADR 0515: it passes only with MU1): N1,
  run in the MU1 copy only.
- T-B0 `b0_j2_sphere_and_beam_default_bits` (`sa_j2_order_default_bits.rs` line 214): B0.
- T-U `a_d_f_the_record_against_the_independent_count_on_s4` (`sa_j2_unload.rs` line 315): U-F1, U-A0 to U-A5, U-D1, U-D2.
- T-UB `b1_the_record_is_opt_in_on_the_contribution_path` (`sa_j2_unload.rs` line 423): U-B1.

Each row prints `met` or `MISSED` with its number (`Checks::holds`, `sa_j2_order.rs` line 197, `sa_j2_unload.rs` line 153)
before the test's one assertion (`Checks::finish`), so a miss of one row does not hide the others of its test.

## Checks

The registered run is, once, in the worktree with `CARGO_TARGET_DIR` set to the scratch folder's `target`:

`cargo test -p rcfd-fem --release --test sa_j2_order --test sa_j2_order_default_bits --test sa_j2_unload -- --test-threads=1 --nocapture`

then once each `cargo test -p rcfd-fem --release --lib` (B2) and `cargo test -p rcfd-api --release --test baseline_hashes`
(B1h). The ignored T-N1 is not run on the unmutated tree (it fails there by design, ADR 0515 deviation 3); it runs in the MU1
copy, below.

Every limit is ADR 0515's (rows of ADR 0515) or ADR 0521's (rows `U-`), unchanged. Estimates are the measured numbers of
their Addendum 1; margins are limit over estimate, or estimate over limit for a lower bound; a count limit of 0 has margin 1.

| Id | Clause | Check (test, line) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| B0 | bits | 5 digests of the default solves S1, S2, S3, P1 1.25, P1 5 (T-B0, line 222) | equal to the digests written in the file | ADR 0515 B0; tolerance table, "Bit-identity of default output" | equal | 1 | unchanged default output |
| B1 | bits | the same five with the record off and on: digests of B0; vectors empty off, filled on (T-B1, lines 406, 412) | equal; empty / filled | ADR 0515 B1; tolerance table, "Bit-identity of default output" | all ten equal | 1 | unchanged default output |
| D1 | c1 | on every increment of the nine solves: vectors as long as `residuals`, `set_changed[0]` false, a change of `yielded` implies `set_changed`; S1, S2: last `yielded` equals the points with `alpha > 0` (T-Q, line 331) | all | ADR 0515 D1 | all (648 of 648, 1296 of 1296) | 1 | code verification |
| Q1 | c1, c2 | `Q(10, 1e-13)` on S1, S2, S3 and the six P1 solves, every residual finite (T-Q, line 342) | 0 violating pairs in every solve | the acceptance of F-560 (the bound on every increment), `C` and `F` of ADR 0515 D1 | 0 of 265 read pairs | 1 | code verification |
| Q2 | c1, c2 | every increment has an informative read pair, and some increment with a set change, in each of the nine (T-Q, line 347) | 0 uninformative; `> 0` with a change | ADR 0515 Q2 | 0 uninformative; 1 to 16 with a change | 1 | code verification |
| Q3 | c2 | the largest `r_{k+1} / r_k^2` over the read pairs above `F` of the nine solves, finite (T-Q, line 373) | finite and `<= 10` | ADR 0515 Q3 (`C` of D1) | 3.3206 | 3.0 | code verification |
| N2 | c1 | the reading without the exemption of set-change pairs fails (T-Q, line 378) | `> 0` violating pairs | ADR 0515 N2 | 3 | 3 | code verification |
| N3 | c1 | `Q(1, 1e-13)` fails on S2 and on S3 (T-Q, line 383) | `> 0` each | ADR 0515 N3 | S2 1, S3 11 | 1, 11 | code verification |
| N4 | (report) | the order of the last three residuals above `F` from the last set change (T-Q, line 364) | none (report) | ADR 0515 N4 | 1.274 .. 1.435 | n/a | code verification |
| N1 | c3 | in the MU1 copy, `Q(10, 1e-13)` fails on every one of the nine solves, a solve that does not converge counting as failing (T-N1, lines 433, 440, run with `--ignored`) | 9 of 9 fail | the acceptance of F-560 (the continuum tangent fails it) | 9 of 9 (S3 does not converge) | 1 | code verification |
| U-F1 | MR4 catcher | every residual of S4 (16 and 2 steps) finite (T-U, line 321) | all | ADR 0521 F1 | all | 1 | code verification |
| U-A0 | MR4 catcher | no halving, calls = iterations + 1, load factors of the calls (T-U, line 330) | all | ADR 0521 A0 | 71 for 70, 15 for 14 | 1 | code verification |
| U-A1 | MR4 catcher | the record `yielded[k]` equals the independent count in every iteration (T-U, lines 339, 340) | 0 mismatches of 70 and of 14 | ADR 0521 A1 (the acceptance of F-606) | 0, 0 | 1 | code verification |
| U-A2 | MR4 catcher | the record `set_changed[k]` equals the independent flag (T-U, line 346) | 0 mismatches | ADR 0521 A2 | 0, 0 | 1 | code verification |
| U-A3..A5 | MR4 catcher | flow set equals the state-difference set; chained states equal the result; last yielded 0 with plastic points (T-U, lines 351, 356, 368) | as stated | ADR 0521 A3, A4, A5 | 0; equal; 0 and 648 | 1 | code verification |
| U-D1, U-D2 | MR4 catcher | a decrease of the count within an increment, as ADR 0521 states them (T-U, lines 396, 401, 407, 412) | as stated | ADR 0521 D1, D2 (the acceptance of F-606) | 189 to 0; 195, 88, 4, 3, 0 | 1 | code verification |
| U-B1 | bits | S4 with 2 steps, record off and on: digests and iterates equal, vectors empty / filled (T-UB, lines 428, 438, 451) | equal; empty / filled | ADR 0521 B1; tolerance table, "Bit-identity of default output" | `0xa257e66efa0a5269` both | 1 | unchanged default output |
| B1h | bits | `cargo test -p rcfd-api --release --test baseline_hashes` | pass | rule 3; tolerance table, "Bit-identity of default output" | pass | 1 | unchanged default output |
| B2 | bits | `cargo test -p rcfd-fem --release --lib` passes, unedited | pass | rule 3 | pass | 1 | unchanged default output |
| B3 | bits | `git diff 4a77d6a9 --stat -- crates` lists only the committed mutation patch `crates/rcfd-fem/tests/sa_j2_unload.mutation.patch` | as stated | rule 3 | as stated | 1 | unchanged default output |

("bits" names the bit-identity of the defaults, which the acceptance does not state and ADR 0515's decision rule
requires.) No row is of kind validation: the item claims no agreement with a measured case.

Beside these, by rule 7: `python scripts/fmt_check.py rcfd-fem` and `cargo clippy -p rcfd-fem --release --all-targets -- -D
warnings` (the crate whose `tests/` gets the patch file; no source of it changes), `cargo test -p rcfd-cli --release --test
docs_site` (this ADR is under `docs/`), `python scripts/roadmap_proposals.py check` on the proposal file, and `python
scripts/process_report.py --check`. Each is made once; an output already shown is not made again.

## Negative controls and planned mutations

The controls are N1 (the continuum tangent, run as the mutation MU1), N2 and N3 (rows above).

The mutations are ADR 0515's five, written now against main (line numbers of 4a77d6a9). The catchers are registered rows
that must print `MISSED` (or a test that panics on the solve it needs); MR4's catcher is U-A1 from the start.

| Id | Mutation (site) | Must be caught by (at least one) |
|---|---|---|
| MU1 | `mat_j2.rs` line 131: `theta_bar = 1.0 / (1.0 + h / (3.0 * mu)) - (1.0 - theta)` -> `1.0 / (1.0 + h / (3.0 * mu))` (the continuum tangent); in this copy N1 is run and must pass | Q1 (or T-Q panicking on S3, which does not converge), B1 |
| MR1 | `set_changed` always false: `nonlinear.rs` line 1991, `previous_set.as_ref().is_some_and(...)` -> `false` | D1, Q2, U-A2 |
| MR2 | `set_changed` true for every `k >= 1`: line 1991 -> `previous_set.is_some()` | Q2, U-A2 |
| MR3 | the record on although the option is off: line 1987 `if o.record_active_set` -> `if true` | B1 |
| MR4 (committed, rule 16) | the trial compared with the previous trial instead of the committed state: a local `previous_trial: Option<Vec<ElementState>>` beside `previous_set` (line 1929), the call of line 1989 takes `previous_trial.as_deref().unwrap_or(states_c)` for `states_c`, and `previous_trial = Some(trial.clone())` after it (at iteration 0 the previous trial is the committed state) | U-A1 |

MR4 is committed as `crates/rcfd-fem/tests/sa_j2_unload.mutation.patch` (made with `git diff`), first line
`# expect-fail: cargo test --release -p rcfd-fem --target-dir target/mutation --test sa_j2_unload a_d_f_the_record_against_the_independent_count_on_s4`.
It is the mutation that ADR 0515's registered checks missed; committing it keeps the push script watching that U-A1 still
sees it. If the patch as written does not compile, it is corrected before the mutation runs (a mutant that does not compile
is not a run) and the correction is reported.

The mutations are applied by a script, one at a time, to a single `git archive` copy of the branch head (after the patch
commit) in the scratch folder; before each run `git diff --stat` in the copy (a `git init` of the copy) shows the change, the
source is restored before the next, and all are built in the copy's `target/mutation`. For each, `sa_j2_order` and
`sa_j2_unload` are run once with `--no-fail-fast -- --test-threads=1 --nocapture` (for MU1, `sa_j2_order` with
`--include-ignored`, so that N1 runs), and the rows that print `MISSED` and the tests that panic are recorded. MR4 is applied
in the copy by `git apply` of the committed patch, and its first line's command is run there as well. Every committed
`crates/*/tests/*.mutation.patch` is checked to still apply to the branch head (`git apply --check`).

## Size

Size (agent): done; 0; 0; 0; 90000

(Expected done: the library and the test files are those of ADR 0515's and ADR 0521's runs, which met every row; MR4 was
caught by U-A1 in ADR 0521. No further registration. No heavy run: release tests of a few minutes each; the six mutant builds
rebuild `rcfd-fem` in one copy. No question for the maintainer expected. Bytes to read: the brief's reading list, 36454,
plus ADR 0521, the three test files and the sites of `nonlinear.rs`.)

## Decision rule

- **done** for F-560: every clause (c0 to c3 and the bits: every row B0, B1, D1, Q1, Q2, Q3, N1, N2, N3, U-F1 to U-B1,
  B1h, B2, B3) holds in its registered run, with no amendment of this registration; the defaults are bit-identical (B0, B1,
  U-B1, B1h, B2, B3); and each of MU1, MR1, MR2, MR3, MR4 is caught by at least one of the rows it must be caught by, MR4 by
  U-A1.
- **partial**: otherwise: a row or control missed (recorded as a miss with its number and its cause; by rule 2 it would be
  held as a `*_known_miss` record with its limit intact, which needs an amendment, and the item stays partial), a row met
  only after an amendment, a row not run, or a mutation not caught by a row it must be caught by.
- **todo**: the test files could not be run.

N4 is a report and does not decide.

## What is not covered

- What ADR 0515 lists under "Limits of this item": the reading is a bound, not an order (it does not say `p >= 1.8`); `C =
  10` is read off the solves, not derived; the set flag does not see a change that leaves the states equal; no case-file key
  or CLI; only the 2 x 2 octant and the 16-element beam; contact (F-600) is not this work's.
- ADR 0521's limits (the independent count shares the material routine and the iterates with the driver; the bar U4 with a
  reversal is not run).
- The order reading `>= 1.8` (the item's first alternative) is not attempted: ADR 0515 N4 shows it does not exist for 4 to 5
  increments of each P1 solve, and the brief keeps ADR 0515's scope.
