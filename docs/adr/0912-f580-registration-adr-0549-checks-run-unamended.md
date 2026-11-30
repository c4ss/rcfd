# ADR 0912: F-580 registration: ADR 0549's checks of creep on the B-bar Hex8 run again on main with no amendment, with the bore-zone witness of ADR 0563 as the catcher of MU3 and MU4

Status: **REGISTERED 2026-11-30, written before any code of F-580 under this registration and before any run of its
checks.** Before this text nothing of this registration was written, compiled or run: the files under "What was read"
were read and the numbers below are taken from the addenda of ADR 0549 and ADR 0563, not measured again. Results go in
the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f580-creep-bbar-unamended.md` ([the brief](briefs/f580-creep-bbar-unamended.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f580-creep-bbar-unamended`, at
the brief's commit 8c1ff2d9 (equal to `origin/main` as seen in the worktree when this was written). Scratch folder
`E:/projects/cfd/w49i-work/f580-creep-bbar-unamended-scratch`. This is a further registration of roadmap item F-580; its
parent is [ADR 0549](0549-f580-registration-creep-on-the-b-bar-hex8-against-a-finite-strain-reference.md), whose checks it
runs again, and the witness of the two mutations it missed is that of
[ADR 0563](0563-f636-registration-bore-zone-witness-for-the-finite-strain-growth-of-the-b-bar-creep-cylinder.md) (F-636,
done). The file name and form follow [ADR 0896](0896-f581-registration-adr-0558-checks-run-unamended.md) and
[ADR 0874](0874-f528-registration-adr-0543-checks-run-unamended.md).

## The item and the lead's decision

The acceptance of F-580 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. The B-bar Hex8 takes the creep material on the Newton driver and solve_in_time. The plane-strain cylinder of ADR 0489 (b/a = 2, n = 4) reaches the stationary field point-wise within 2 percent of p after the registered redistribution time, and the point-wise error does not grow between 5 t* and 20 t* by more than the registered bound. The fully integrated elements keep their bits.

Its gap: "Two of four mutations are not caught (linear strain in the BBar arm, creep rate halved) because the growth of a
maximum over points does not see bore-side changes of a few 1e-3. Checks were met only after amendment 1. Follow-ups F-636
(bore-zone witness) and F-637."

The lead's decision of 2026-11-29 (in the brief): ADR 0549's checks are run again on main, with the checks on amendment
1's set-up from the start, limits unchanged, and F-636's bore-zone witness registered from the start as the catcher of the
two mutations; F-637 is not this work's; no amendment, as ADRs 0855, 0856 and 0874 did for F-683, F-633 and F-528, on the
maintainer's standing instruction of 2026-11-26 (go with the recommended option always). Scope ADR 0549 names as not
covered is not this work's.

ADR 0549's clauses are kept: **a0** every limit registered (ADR 0549's and ADR 0563's, taken here unchanged, and this
document); **a1** the B-bar Hex8 takes the creep material on the Newton driver and `solve_in_time`; **a2** the cylinder
point-wise within `2e-2` of `p` of the stationary field after the redistribution time `5 t*`; **a3** the point-wise error
does not grow between `5 t*` and `20 t*` by more than the registered bound (ADR 0549's reading: `e_F` against the
finite-strain reference, its growth F3 within ADR 0506's `2e-3`); **a4** the fully integrated elements keep their bits.
ADR 0549's readings of the clauses are kept as written there.

## What was read

AGENTS.md; the rules (version 6, in full); the brief (in full); ADR 0549 in full (the acceptance and its clauses, the
readings, arithmetic 1 to 7, the design, the checks A1 to S1, the planned mutations MU1 to MU4, the decision rule, the
limits, amendment 1, Addendum 1 with its numbers, the diagnosis of MU3 and MU4, the open questions and the roadmap
entries); ADR 0563 in full (the readings b1 to b3, arithmetic 1 to 7, the checks A0 to S1, the mutations and their
results, the decision); ADR 0896 in full for the form; the roadmap entries of F-580, F-636 and F-637 (by a script); the
test files on main: in `crates/rcfd-fem/tests/si_fbar.rs` the header (lines 1 to 75), the creep helpers (lines 964 to 1019)
and the F-580 section (lines 1550 to 1898); in `crates/rcfd-fem/tests/si_fbar_bore.rs` the header and the section from
`bore_error` to the end (lines 1 to 12 and 436 to 581); the mutation sites on main: `crates/rcfd-fem/src/nonlinear.rs`
`fbar_kinematics` (lines 427 to 488: `a2m1` at line 473, `green_lagrange(&h)` at line 474; the BBar arm reaches it at line
690), `crates/rcfd-fem/src/mat_creep.rs` `time_factor` (lines 84 to 93, the `m == 0` return at line 89, reached through
`point_time_factor` at line 115 from `update` at line 328) and `return_map` (from line 197, the residual and its derivative
at lines 248 and 249, reached from `update` at lines 330 to 342); the mutation scripts of ADR 0549 and ADR 0563
(`w49i-work/f580-scratch/mutate.py`, `w49i-work/f636-scratch/mutate.py`, for the texts of the mutations; read, not run);
the classes of [the tolerance table](../process/tolerances.md); the check of registrations in `scripts/process_report.py`
(`sec_r`); the list of committed `*.mutation.patch` files under `crates/rcfd-fem/tests/` (none for `si_fbar.rs` or
`si_fbar_bore.rs`).

The closed forms (the Lame field and the stationary creep field) and the finite-strain reference are those ADR 0549
derived (arithmetic 1 and 2) and that `si_fbar.rs` and `si_fbar_bore.rs` code (`lame`, `stationary`, `reference_with`); no
new reference value is used. No arithmetic was done for this registration beyond the margins of the check table (limit
over the measured number of the earlier run).

## Design

No design of its own. The design is ADR 0549's (and, for the witness, ADR 0563's); the code is the library on main and the
test files on main, none changed. No new test is written: every clause has a test on main (the table gives each). The
changes from ADR 0549, all fixed here before any run:

1. **Amendment 1's set-up from the start.** The registered run of ADR 0549's checks is the test
   `f580_amendment_1_creep_bbar_against_the_finite_strain_reference` (`si_fbar.rs` line 1778, the reference stopped at
   `1e-9`), as the lead decided. The ignored record of ADR 0549's run 1 (`f580_creep_bbar_against_the_finite_strain_reference`,
   line 1772, the stop `1e-13`) stays ignored and is not run.
2. **The catcher of MU3 and MU4 is D of ADR 0563** (`si_fbar_bore.rs` line 564, the finite-strain part of the bore
   displacement against the reference's, limit `5e-2`), registered from the start, as the lead decided. The other checks of
   the same test (A0, B1, B2, G, R1B, R4, R5 of ADR 0563) come out in the same run and are registered here with ADR 0563's
   limits; a miss of any of them counts as a miss of this registration.
3. **S1 narrowed by rule 7.** ADR 0549's S1 was `cargo test -p rcfd-fem --release` (every test binary); rule 7 of version 6
   forbids a whole crate's integration tests to an agent. S1 here runs the two named test files in full (`si_fbar.rs`,
   `si_fbar_bore.rs`), the bit files ADR 0549's reading of a4 names, `rcfd-fem --lib` and `baseline_hashes`.
4. **The mutation runs are split by catcher.** Each mutant runs once against the test that holds its registered catcher:
   MU1 and MU2 against the F-580 test of `si_fbar.rs` (as in ADR 0549), MU3 and MU4 against the F-636 test of
   `si_fbar_bore.rs` (as in ADR 0563). MU2 is the heavy run (ADR 0549: 232 halvings, 1915 s for one test); running it also
   against `si_fbar_bore.rs` (two such solves) would add about an hour for a check that is not its catcher.

### The tests of the run

- T-F580 `f580_amendment_1_creep_bbar_against_the_finite_strain_reference` (`si_fbar.rs` line 1778, body `f580_checks`
  from line 1783): A1 (line 1800), C1 (line 1817), C2 (line 1818), C3 (line 1823), F1 (line 1836), F2 (line 1837), F3 (line
  1838), R1 (line 1859), R2 (lines 1861, 1866), R3 (lines 1875, 1876), CL (line 1881); F4 and the closed-form growth printed.
- T-F636 `f636_bore_zone_witness_of_the_b_bar_creep_cylinder` (`si_fbar_bore.rs` line 465): A0 (line 482), B1 (line 507),
  B2 (line 508), G (line 509), R1B (line 530), D (line 564), R4 (line 570), R5 (line 575).
- T-BITS: `si_fbar_default_bits.rs`, `sa_creep_default_bits.rs`, `si_hex8x_bits.rs`, `si_hex8x_linear_bits.rs` (in full)
  and `crates/rcfd-api/tests/baseline_hashes.rs`.

Both tests print each row with "met" or "MISSED" and assert once at the end (`Checks::finish`), so every row of a test is
decided by one run unless the computation panics (an `unwrap` of a solve, an `assert_eq!` of the step times in `creep_run`,
or the reference's convergence asserts), in which case the rows after it are recorded as not decided.

## Checks

The registered runs are, once each, in the worktree with `CARGO_TARGET_DIR` set to the scratch folder's `target` and
`CARGO_BUILD_JOBS=8`:

- R1: `cargo test --release -p rcfd-fem --test si_fbar --test si_fbar_bore -- --test-threads=1 --nocapture` (both named
  test files in full; T-F580 and T-F636 are in them).
- R2: `cargo test --release -p rcfd-fem --test si_fbar_default_bits --test sa_creep_default_bits --test si_hex8x_bits --test si_hex8x_linear_bits`,
  `cargo test --release -p rcfd-fem --lib`, `cargo test -p rcfd-api --release --test baseline_hashes`.

Every limit is ADR 0549's or ADR 0563's, unchanged. Estimates are the measured numbers of their registered runs (ADR 0549
Addendum 1 for the F-580 rows, ADR 0563 Addendum 1 for the F-636 rows); margins are limit over estimate (for a lower
bound, estimate over limit).

| Id | Clause | Check (test, line) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| A1 | a1 | T-F580 line 1800: BBar `solve_in_time`, 71 step ends, `t = 5` at step 40, `t = 20` at step 70, equivalent creep strain `> 0` at every point at `20 t*` | holds | ADR 0549 A1 (the acceptance's a1) | holds, smallest `2.37e-3` | 1 | code verification |
| C1 | a2 | T-F580 line 1817: BBar `t = 0`, point-wise against Lame over `p` | `<= 1e-2` | ADR 0549 C1 (ADR 0506 C1) | `5.373e-3` | 1.9 | solution verification |
| C2 | a2 | T-F580 line 1818: BBar `5 t*`, point-wise against the stationary field over `p` | `<= 2e-2` | the acceptance of F-580 (2 percent of p); ADR 0549 C2 | `9.540e-3` | 2.1 | solution verification |
| C3 | a2 | T-F580 line 1823: BBar `20 t*`, the same | `<= 2e-2` | the acceptance of F-580; ADR 0549 C3 | `1.556e-2` | 1.29 | solution verification |
| F1 | a3 | T-F580 line 1836: BBar `5 t*`, `e_F` against the finite-strain reference (`N = 400`) | `<= 2e-2` | ADR 0549 F1 (the acceptance's 2 percent) | `9.549e-3` | 2.1 | solution verification |
| F2 | a3 | T-F580 line 1837: BBar `20 t*`, `e_F` | `<= 2e-2` | ADR 0549 F2 | `1.106e-2` | 1.81 | solution verification |
| F3 | a3 | T-F580 line 1838: growth of `e_F` from `5 t*` to `20 t*` | `<= 2e-3` | the acceptance's registered bound: ADR 0506 C4, kept by ADR 0549 F3 | `1.506e-3` | 1.33 | solution verification |
| R1 | a3 | T-F580 line 1859: reference `N = 400` against `N = 800` at every FE point, steps 0, 40, 70, over `p` | `<= 1e-4` | ADR 0549 R1 (arithmetic 6) | `2.20e-6` | 45 | solution verification |
| R2 | a3 | T-F580 lines 1861, 1866: reference at `p/1000` against Lame at `t = 0`; against the stationary field at `20 t*` | `<= 1e-5`; `<= 1e-4` | ADR 0549 R2; tolerance table, "Agreement with a closed form" | `2.92e-6`; `8.54e-6` | 3.4; 11.7 | code verification |
| R3 | a3 (control) | T-F580 lines 1875, 1876: reference at `p` against the stationary field at `20 t*`; its growth from `5 t*` | `>= 4e-3`; `>= 3e-3` | ADR 0549 R3 | `8.62e-3`; `6.30e-3` | 2.2; 2.1 | solution verification |
| CL | a3 (control) | T-F580 line 1881: Full solve, growth of `e_F` | `>= 0.1` | ADR 0549 CL | `0.2605` | 2.6 | solution verification |
| A0 | a1 | T-F636 line 482: both BBar runs (`p`, `p/100`) 71 step ends, at least 16 points with `r < 1.1 a` | holds | ADR 0563 A0 | holds, 2304 points | 1 | code verification |
| B1 | a3 | T-F636 line 507: bore-zone error `e_B(5 t*)` against the reference | `<= 2e-2` | ADR 0563 B1 | `5.965e-3` | 3.4 | solution verification |
| B2 | a3 | T-F636 line 508: `e_B(20 t*)` | `<= 2e-2` | ADR 0563 B2 | `1.030e-2` | 1.94 | solution verification |
| G | a3 | T-F636 line 509: growth of `e_B` | `<= 6e-3` | ADR 0563 G (arithmetic 2) | `4.335e-3` | 1.38 | solution verification |
| D | a3 (the witness of MU3, MU4) | T-F636 line 564: `abs(delta_FE / delta_ref - 1)`, `delta = Du(p)/p - Du(q)/q` | `<= 5e-2` | ADR 0563 D (arithmetic 3) | `7.88e-4` | 63 | solution verification |
| R1B | a3 | T-F636 line 530: reference `N = 400` against `N = 800` at the bore-zone points | `<= 1e-4` | ADR 0563 R1B | `7.70e-7` | 130 | solution verification |
| R4 | a3 | T-F636 line 570: `abs(delta_ref(400) / delta_ref(800) - 1)` | `<= 1e-2` | ADR 0563 R4 | `9.3e-7` | 1.1e4 | solution verification |
| R5 | a3 (control) | T-F636 line 575: `abs(delta_ref) / abs(Du_ref(q)/q)` | `>= 1e-3` | ADR 0563 R5 | `3.34e-3` | 3.3 | solution verification |
| B | a4 | R2: the bit files `si_fbar_default_bits`, `sa_creep_default_bits`, `si_hex8x_bits`, `si_hex8x_linear_bits` | pass | rule 3; ADR 0549 B; tolerance table, "Bit-identity of default output" | pass | 1 | unchanged default output |
| BH | a4 | R2: `baseline_hashes` | pass | rule 3; ADR 0549 B | 3 passed, 1 ignored | 1 | unchanged default output |
| S0 | a4 | `git diff 8c1ff2d9 --stat -- crates` lists only the committed mutation patch `crates/rcfd-fem/tests/si_fbar_bore.mutation.patch` | as stated | rule 3 (no library or test line changes); ADR 0549 S0 | as stated | 1 | unchanged default output |
| S1 | a0 | R1 (both files in full, every non-ignored test passes), R2 `--lib` | 0 failed | ADR 0549 S1 (narrowed by rule 7, design item 3) | 0 failed | 1 | code verification |

Reported without a limit, as in ADR 0549 and ADR 0563: halvings, the largest creep increment, `e_F` and `e_B` at `10 t*`
and `15 t*`, the worst radii, F4 (`4.396e-3` at `r = 1.0545` in ADR 0549), the closed-form growth `abs(C3 - C2)` (ADR 0506
C4's known miss, `6.02e-3`, which stays its ignored record and is not run), the reference's largest equivalent creep strain,
the bore displacements.

No row is of kind validation: the item claims no agreement with a measured case (the references are closed forms and a
finite-strain solve of the same continuum problem).

Beside these, by rule 7: `python scripts/fmt_check.py rcfd-fem` and
`cargo clippy -p rcfd-fem --release --all-targets -- -D warnings` (the crate whose tests the run uses and whose `tests/`
gets the patch file; no source of it changes), `cargo test -p rcfd-cli --release --test docs_site` (this ADR is under
`docs/`), `python scripts/roadmap_proposals.py check` on the proposal file, and `python scripts/process_report.py --check`.
Each is made once; an output already shown is not made again.

## Negative controls and planned mutations

The negative controls are ADR 0549's R3 and CL and ADR 0563's R5, rows of the table above.

The mutations are ADR 0549's MU1 to MU4, with the texts of its `mutate.py` (the same texts ADR 0563's `mutate.py` used),
written against main (lines of 8c1ff2d9). Each site is reached by both registered tests: the BBar arm calls
`fbar_kinematics` (`nonlinear.rs` line 690), and every creep point update calls `point_time_factor` and `return_map`
(`mat_creep.rs` lines 328 to 342).

| Id | Mutation (site on main) | Run against | Must be caught by | Earlier result |
|---|---|---|---|---|
| MU1 | `nonlinear.rs` line 473: `let a2m1 = 0.0 * (...)` (the BBar arm becomes the fully integrated total Lagrangian element) | T-F580 | at least one of C2, F1, F3 | ADR 0549: C1, C2, C3, F1 to F3 |
| MU2 | `mat_creep.rs` lines 248, 249: the residual `q_tr - q - c q^(n - 0.5)` and its derivative accordingly | T-F580 | at least one of C2, F1, F2 | ADR 0549: C2, C3, F1 to F3 |
| MU3 | `nonlinear.rs` line 474: `green_lagrange(&h)` replaced by the linear strain `[h00, h11, h22, h01 + h10, h12 + h21, h20 + h02]` | T-F636 | D | ADR 0549: not caught by F3; ADR 0563: D `0.190` |
| MU4 (committed, rule 16) | `mat_creep.rs` line 89: `return dt;` replaced by `return 0.5 * dt;` | T-F636 | D | ADR 0549: not caught by F3; ADR 0563: D `0.730` |

MU4 is committed as `crates/rcfd-fem/tests/si_fbar_bore.mutation.patch` (made with `git diff`), first line
`# expect-fail: cargo test --release -p rcfd-fem --target-dir target/mutation --test si_fbar_bore f636_bore_zone_witness_of_the_b_bar_creep_cylinder`.
None of the four is declared equivalent.

The mutations are applied by a script, one at a time, to a single `git archive` copy of the branch head (after the patch
commit) in the scratch folder, made a git repository, by exact text replacement (each old text checked to occur once,
files written with `open(p, "w", newline="")`), the source restored before the next, all built in the copy's
`target/mutation`. Before each run `git diff --stat` in the copy shows the changed source; a mutant that does not compile is
not a run and is reported. MU0, the copy without a mutation, runs first, both tests, and must pass. Each mutant runs once:
`cargo test --release -p rcfd-fem --target-dir target/mutation --test <file> <test name> -- --nocapture`. MU4 is applied by
`git apply` of the committed patch and its first line's command is the run. A mutation is caught by a check if the check's
row prints MISSED, or if the computation of the test panics before the row (a failed solve counts as caught, as ADR 0549
and ADR 0563 registered). The order is MU0, MU1, MU3, MU4, MU2 (the heavy one last, in the background). The copy's
`target/mutation` is deleted afterwards. Separately, every committed `crates/*/tests/*.mutation.patch` is checked to still
apply to the branch head (`git apply --check`).

## Size

Size (agent): done; 0; 1; 0; 140000

(Expected done: the library and the test files are those whose runs met every check in ADR 0549 (after its amendment 1,
whose set-up is taken here from the start) and ADR 0563, where D caught MU3 and MU4; the library has changed since, but the
bit files and ADR 0563's runs pin the BBar creep path. One heavy run: MU2, about half an hour. No question for the
maintainer is expected. Bytes to read: the brief's reading list 48597, ADR 0563 and ADR 0896 about 50000, the test files
and sites about 40000.)

## Decision rule

- **done** for F-580: every row of the table (A1 to S1) holds in its single registered run, with no amendment of this
  registration; the defaults are bit-identical (B, BH, S0); and each of MU1 to MU4 is caught by a check it must be caught
  by (MU3 and MU4 by D).
- **partial**: otherwise, with the test files built and the default bits unchanged: a check missed (recorded as a miss with
  its number and cause; by rule 2 it would be held as a `*_known_miss` record with its limit intact, which needs an
  amendment, and the item stays partial), a check met only after an amendment, a check not run or not decided, or a
  mutation not caught by a check it must be caught by.
- **todo**: the test files do not build, A1 or C2 misses (ADR 0549's todo rule), or a default bit (B, BH, S0) changes.

## What is not covered

- What ADR 0549 lists under "Limits (what is not covered)": whether the small-strain law on `E` and `S` is the right
  finite-strain creep model; time discretisation error (the steps are common to the element and the reference); only
  `m = 0`, `n = 4`, `b/a = 2`, `nu = 0.3` and the one registered mesh; no case-file key; the incompatible-modes Hex8.
- The pressure drift of the F-bar element (ADR 0549 F4, its open question 2): F-637, not this work's.
- ADR 0549's open question 1 (the witness of the growth bound) is what F-636 answered and the lead's decision takes here.
- The rest of `rcfd-fem`'s integration tests (rule 7; the lead's run).
