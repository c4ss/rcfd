# ADR 0927: F-486 registration: ADR 0384's checks of the modal analysis on the transformation, run as registered with no amendment and with ADR 0399's measure for the zero modes

Status: **REGISTERED 2026-11-30, written before any code of F-486 under this registration and before any run of its
checks.** Before this text nothing of this registration was written, compiled or run: the files under "What was read"
were read and the numbers below are taken from the Addendum 1 of ADR 0384 and of ADR 0399, not measured again. Results go
in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f486-modal-transformation-unamended.md`
([the brief](briefs/f486-modal-transformation-unamended.md)) and follows `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 6. Branch `f486-modal-transformation-unamended`, at the brief's commit
f6abff3f (equal to `origin/main` when this was written). Scratch folder
`E:/projects/cfd/w49i-work/f486-modal-transformation-unamended-scratch`. This is a further registration of roadmap item
F-486; its parent is [ADR 0384](0384-f486-registration-modal-analysis-on-the-transformation.md), whose checks it runs
again, and the zero-mode row is registered from the start in the measure and limit of
[ADR 0399](0399-f488-registration-zero-modes-on-the-transformation.md) (F-488, done).

## The item and the lead's decision

The acceptance of F-486 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. modal_analysis of a model with linear constraints, rigid sets or elastic supports reduces K and M by the transformation of ADR 0296 (T^T K T, T^T M T; zero right-hand sides only, a non-zero value refused naming the constraint) and expands the modes by T. A model with prescribed displacements only gives the bits of today's modal analysis. A bar (nu = 0) on an end spring k has its first axial frequency from the closed-form transcendental equation within 0.5 percent at 20 elements; the modes are M-orthonormal within 1e-10 and every constraint row holds on each expanded mode within 1e-12; a model held only by springs uses the automatic shift when a rigid motion is free.

Its gap: "Known miss: the three zero modes of a bar held only by axial springs are at 2.07e-6 of the first flexible
frequency against the registered 1e-6; F-488 measured them at 2.1e-13 sigma (limit 1e-9 sigma) and the A1 record stays as
it is. One mutation (all models on the transformation) survives as predicted. The maintainer decides done."

The lead's decision of 2026-11-29 (in the brief): ADR 0384's checks are run again on main, with the zero-mode row
registered from the start in ADR 0399's measure and limit, derived as ADR 0399 derived it, and ADR 0384's other rows and
mutations as it registered them, limits unchanged and no amendment, as ADRs 0855, 0856 and 0874 did for F-683, F-633 and
F-528, on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always). ADR 0384's clauses
are kept: **c1** `modal_analysis` reduces `K` and `M` by `T` and expands the modes by `T`, zero right-hand sides only, a
non-zero value refused naming the constraint; **c2** prescribed-only models keep the bits of today's modal analysis;
**c3** the bar on an end spring, first axial frequency within 0.5 percent at 20 elements; **c4** modes M-orthonormal
within `1e-10`; **c5** every constraint row on each expanded mode within `1e-12`; **c6** a model held only by springs uses
the automatic shift when a rigid motion is free. Scope ADR 0384 names as not covered (its "Limits (what is not covered)")
is not this work's.

"ADR 0384's rows as it registered them" is read here as the rows as they stood before ADR 0384's first run, that is with
its amendment 1 (written before any run: KE prescribes node 0 component 0), which is the model of the test on main. ADR
0384's "Expected to fail" list is closed on main: `si_scaffold.rs` holds the R11 record and its copy
`r11_modal_and_stiffness_refuse_after_modal_landed` (line 796), and `si_mpc.rs`'s `n4_modal_refuses_the_new_data` is an
ignored record of ADR 0296 (line 799). Both files are run here as existing tests (row S1); their records are not run.

## What was read

AGENTS.md; the rules (version 6, in full); the brief (in full); ADR 0384 in full (the acceptance and its clauses c1 to c6,
the derivations, D1 to D3, the models, the checks P1 to T1, N1 to N4, the mutations MU1 to MU8, the decision rule, the
"Expected to fail" list, amendment 1, Addendum 1 with its diagnosis of the A1 miss and the MU8 survival, its remaining
questions and roadmap entries); ADR 0399 in full (the derivation of the measure `abs(lambda) <= 1e-9 sigma`, the counting
rule, the checks Z1 to E3, Addendum 1); ADR 0924 for the form; the test file on main
`crates/rcfd-fem/tests/si_modal_mpc.rs` in full (657 lines); in `crates/rcfd-fem/tests/si_zero_modes_mpc.rs` the header,
the constants (lines 1 to 29), `zero_modes`, `check_zero_modes` and `z1_r1_s1_springs_only_and_n3` (lines 420 to 487) and
the list of tests; `crates/rcfd-fem/tests/sa_coordinate_modes.rs` (ADR 0531) lines 1 to 224; the headers of `sb_modal.rs`,
`sb_modal_scale.rs`, `si_scaffold_bits.rs`, and the ignored lines of `si_scaffold.rs` and `si_mpc.rs`; the library at the
sites of the mutations on main: `crates/rcfd-fem/src/mpc.rs` (`uses_transformation`, lines 60 to 70; `Transformation`'s
`independent`, `n_mesh`, `n_unknowns`, `expand`, lines 236 to 275; `zero_shift_refused`, `modal_analysis_mpc` and
`refuse_in_modal`, lines 1700 to 1895) and `crates/rcfd-fem/src/modal.rs` (`check_coordinate_order` and
`modal_analysis_with`, lines 157 to 294); `verify_patch` of `scripts/push_main.py`; the list of committed
`*.mutation.patch` files (none beside `si_modal_mpc.rs`); the registration lint of `scripts/process_report.py`
(`checks_table`, `sec_r`); the roadmap entry of F-486 (by a script).

No arithmetic was done for this registration beyond the margins of the check table (limit over ADR 0384's or ADR 0399's
measured number, or for a lower bound the measured number over the limit) and the restatement of ADR 0399's bound below.

## Design

No design of its own. The design is ADR 0384 D1 to D3 (`mpc::modal_analysis_mpc`: the reduction `T^T K_ext T`, `T^T M_ext
T`, the zero-value refusals, the mass check on `M_r`, the default `Shift::Auto` and `rigid_free`, the expansion `x = T q`;
the dispatch in `modal_analysis_with`). The code is the library on main and the test files on main, none changed. No new
test is written: every clause of the acceptance has a test on main (the table below gives the assertion of each).

### The zero-mode row, derived as ADR 0399 derived it

ADR 0384's A1 measured the zero modes of KF (the bar held only by its four axial springs) as `max abs(f_0..2) / f_3`
against `1e-6`; ADR 0384 diagnosed the miss (`2.07e-6`) as a limit taken from another model and not derived. The row is
registered here in ADR 0399's measure. `lowest_eigenpairs` iterates on `A = K_r + sigma M_r` and accepts a Ritz pair `(mu,
x)` when the relative residual `norm(A x - mu M_r x) / norm(A x)` is at most `tau = 1e-10`; the eigenvalue reported is
`lambda = mu - sigma`. For the symmetric definite pencil the residual bound of the standard problem `M^(-1/2) A M^(-1/2)`
gives an eigenvalue `mu*` with `abs(mu - mu*) <= tau mu sqrt(kappa(M_r))` to first order, with `kappa(M_r)` the condition
number of `M_r`. For a zero mode `mu* = sigma`, so `abs(lambda) <= tau sqrt(kappa(M_r)) sigma` plus a few `eps sigma` of
rounding in `mu - sigma`. The consistent Hex8 mass of one element has the eigenvalues of the tensor product of the 1-D
`[[2, 1], [1, 2]]/6` (`1/2` and `1/6`), condition number `3^3 = 27`; assembly and the congruence by `T` do not change its
order for KF. Bound: `1e-10 sqrt(27) sigma = 5.2e-10 sigma`, inside the limit `abs(lambda_i) <= 1e-9 sigma` (the limit of
F-488's acceptance, ADR 0399 Z1). The first flexible mode of KF lies at `lambda_3 = 4.95e-2 sigma` (ADR 0399), seven orders
above the measure, so the modes under the measure are exactly the zero modes. The row asserts on KF: `rigid_free` true and
`sigma > 0`; the number `n0` of modes with `abs(lambda_i) <= 1e-9 sigma` is 3 (the three free motions ADR 0384 names:
translations `y`, `z`, rotation about `x`) and equals the count of free rigid motions; they are the lowest three; `max
abs(lambda_i)/sigma <= 1e-9`. This is ADR 0399's test `z1_r1_s1_springs_only_and_n3` (KF first, at line 479), whose
assertions (lines 463 to 467) on KF are run before those on FB1. The rest of ADR 0384's A1 (N1, the shift, the axial mode
against KB) is the active test `a1_o1_h1_springs_only_and_n1_met_parts`. ADR 0384's record
`a1_o1_h1_springs_only_and_n1_known_miss` stays ignored and is not run (rule 2): its measure is the one replaced.

### The tests of the run

All active tests of `si_modal_mpc.rs` (its one ignored record, the A1 known miss, is not run):

- T-P1 `p1_prescribed_only_keeps_the_bits` (line 344): P1.
- T-L1 `l1_clamp_written_as_linear_constraints` (line 374): L1.
- T-D1 `d1_reduction_by_the_transformation` (line 410): D1.
- T-Z1 `z1_non_zero_values_refused` (line 435): Z1.
- T-KB `b1_b2_o1_h1_a2_bar_on_an_end_spring_and_n3` (line 458): B1, B2, O1 (KB), H1 (KB), A2 (KB), N3.
- T-RB `b3_o1_h1_a2_rigid_end` (line 523): B3, O1 (RB), H1 (RB), A2 (RB).
- T-N2 `n2_collinear_rigid_set_has_no_mass` (line 552): N2.
- T-G1 `g1_o1_h1_a2_skew_rollers_and_n4` (line 574): G1, O1 (SR), H1 (SR), A2 (SR), N4.
- T-T1 `t1_threads_do_not_change_the_bits` (line 623): T1.
- T-KF `a1_o1_h1_springs_only_and_n1_met_parts` (line 638): A1 (shift, axial mode), O1 (KF), H1 (KF), N1.

and T-ZM, `z1_r1_s1_springs_only_and_n3` of `si_zero_modes_mpc.rs` (line 477): A1z. Each test asserts its rows in order
and prints its numbers before the assertions (`println!` with `--nocapture`), so a missed row stops its test at that row;
the rows before it are recorded met, the rows after it as not reached.

## Checks

The registered run is, once, in the worktree with `CARGO_TARGET_DIR` set to the scratch folder's `target` and
`CARGO_BUILD_JOBS=8`:

1. `cargo test -p rcfd-fem --release --test si_modal_mpc --test si_zero_modes_mpc --test sb_modal --test sb_modal_scale
   --test si_scaffold_bits --test sa_coordinate_modes --test si_scaffold --test si_mpc -- --test-threads=1 --nocapture`
   (every row but the three below),
2. `cargo test -p rcfd-fem --release --lib` (S1), `cargo test -p rcfd-api --release --test baseline_hashes` (B0),
   `git diff f6abff3f --stat -- crates` (S3).

Every limit is ADR 0384's (A1z's is ADR 0399's Z1, as the lead decided), unchanged. Estimates are the measured numbers of
ADR 0384's registered run (Addendum 1; for A1z, ADR 0399's Addendum 1); margins are limit over estimate, or estimate over
limit for a lower bound, and 1 for a check that holds or not. A bar written `abs(...)` below is the absolute value. The
line is that of the assertion.

| Id | Clause | Check (test, line) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| P1 | c2 | CP: `uses_transformation` false; `modal_analysis` against the elimination in the test (`prescribed_equations`, `stiffness`, `consistent`, `reduce`, `lowest_eigenpairs` at `Shift::Value(0.0)`, modes expanded with zeros): eigenvalues, every mode value, shift, `unknowns` (T-P1, lines 346, 370) | bit-equal | the acceptance of F-486 (the bits of today's modal analysis); ADR 0384 P1 | bit-equal | 1 | unchanged default output |
| P2 | c2 | existing tests unedited and passing: `sb_modal` (ADR 0284), `sb_modal_scale` (ADR 0354), `si_scaffold_bits` (ADR 0291) | pass | ADR 0384 P2; rule 3 | pass | 1 | unchanged default output |
| P3 | c2 | the coordinate order of ADR 0531 on the prescribed-only cube S, a part of today's modal analysis: `sa_coordinate_modes` active tests E1 to E5 unedited and passing (E1 and E3 call `modal_analysis` on S with `coordinate_order(true)`, lines 106 to 109, 151 to 152) | pass (ADR 0531's limits) | ADR 0531 E1 to E5; rule 3 | pass | 1 | unchanged default output |
| L1 | c1, c2 | CL1 and CL2 against CP: `max abs(lambda_i - lambda_i^CP) / lambda_i^CP`; `rigid_free` false and shift 0 (T-L1, lines 387, 388) | `<= 1e-12`; as stated | ADR 0384 L1 | 0 | unbounded | code verification |
| D1 | c1 | KB, RB, SR: the result against the reduction in the test (`mpc::transformation`, `stiffness` + `add_supports`, `consistent`, `reduce` of both, `lowest_eigenpairs` with `Shift::Auto`, `expand`): eigenvalues, mode values, shift (T-D1, line 418) | bit-equal | the acceptance of F-486 (`T^T K T`, `T^T M T`, expanded by `T`); ADR 0384 D1 | bit-equal | 1 | code verification |
| Z1 | c1 | CN, KN, KE: `Err(InvalidValue { key: "constraint" })`, reason with "zero values only" and, for CN, "constraint 3 (Linear)", for KN and KE "the prescribed displacement of node" (T-Z1, line 454) | as stated | the acceptance of F-486 (a non-zero value refused naming the constraint); ADR 0384 Z1 | as stated | 1 | code verification |
| B1 | c3 | KB: mode 0 axial (share `>= 0.99`); `abs(f_0/f_1 - 1)`, `f_1` from `z tan z = kappa = 0.25` (T-KB, lines 479, 480) | `<= 5e-3` | the acceptance of F-486 (0.5 percent at 20 elements) | `2.401e-5` | 208 | solution verification |
| B2 | c3 | KB: `abs(f_0/f_d - 1)`, `f_d` from the discrete closed form (bisection) (T-KB, line 481) | `<= 1e-9` | ADR 0384 B2 | `5.5e-14` | 1.8e4 | code verification |
| B3 | c1 | RB: mode 0 axial (`>= 0.99`); `abs(f_0/(c/(4L)) - 1)`; `abs(f_0/f_bar_discrete - 1)` (T-RB, lines 543 to 545) | `<= 5e-3`; `<= 1e-9` | ADR 0384 B3 | `2.570e-4`; `9.8e-15` | 19; 1.0e5 | solution verification |
| O1 | c4 | KB, KF, RB, SR: `max abs(phi_i^T M phi_j - delta_ij)` with the full consistent mass (T-KB line 483, T-KF line 655, T-RB line 546, T-G1 line 616) | `<= 1e-10` | the acceptance of F-486 (M-orthonormal within 1e-10) | `8.9e-16` largest | 1.1e5 | code verification |
| H1 | c5 | KB, KF, RB, SR: every constraint row rebuilt from the model on every expanded mode, `abs(c . x)/(max_k abs(c_k) max abs(x))`; every prescribed equation exactly 0 (T-KB line 484, T-KF line 656, T-RB line 547, T-G1 line 617) | `<= 1e-12`; 0 | the acceptance of F-486 (every constraint row within 1e-12) | `1.5e-16` largest; 0 | 6.7e3; 1 | code verification |
| A1 | c6 | KF: `rigid_free` true and shift `> 0`; the lowest mode with an `x` share `>= 0.99` against KB's `f_0`, `abs(f/f_0^KB - 1)` (T-KF, lines 653, 654) | as stated; `<= 1e-9` | the acceptance of F-486 (the automatic shift when a rigid motion is free); ADR 0384 A1 | as stated; `1.5e-13` | 1; 6.7e3 | code verification |
| A1z | c6 | KF with the automatic shift: `n0` modes with `abs(lambda_i) <= 1e-9 sigma`, `n0` = 3 = the count of free rigid motions, the lowest three; `max abs(lambda_i)/sigma` (T-ZM, KF at line 479, lines 463, 465 to 467) | `n0 = 3`, lowest; `<= 1e-9` | ADR 0399 Z1 (the acceptance of F-488), derived above | 3, lowest; `2.12e-13` | 1; 4.7e3 | code verification |
| A2 | c6 | KB, RB, SR: `rigid_free` false and shift 0 (T-KB line 485, T-RB line 548, T-G1 line 618) | as stated | ADR 0384 A2 | as stated | 1 | code verification |
| G1 | c1 | SR against SA: `max abs(lambda_i^SR/lambda_i^SA - 1)`; for every mode with relative gap `>= 1e-3`, the rotated SA vector against the SR vector, `max abs` difference over `max abs(phi_i^SA)` (T-G1, lines 614, 615) | `<= 1e-10`; `<= 1e-6` | ADR 0384 G1 | `8.9e-16`; `2.2e-11` | 1.1e5; 4.5e4 | code verification |
| T1 | c1 | KB with `threads(1)` and `threads(8)`: eigenvalues and modes (T-T1, line 632) | bit-equal | ADR 0384 T1 | bit-equal | 1 | code verification |
| N1 | c6 | KF at `Shift::Value(0.0)` (T-KF, line 652) | `Err(FemError::Solver { .. })` | ADR 0384 N1 | as stated | 1 | code verification |
| N2 | c1 | RC (collinear rigid set): `Err(InvalidValue { key: "density" })`, reason with "rotation y" and "constraint" (T-N2, lines 553 to 562) | as stated | ADR 0384 N2 | as stated | 1 | code verification |
| N3 | c3 | KB's `f_0` against the closed form with `k` doubled (T-KB, line 482) | `> 1e-2` | ADR 0384 N3 | `0.265` | 26 | code verification |
| N4 | c1 | SR with the roller normals at 31 degrees against SA (T-G1, line 619) | `> 1e-6` | ADR 0384 N4 | `4.76e-3` | 4.8e3 | code verification |
| S1 | c2 | the named test files of this run (the eight of command 1) and `rcfd-fem --lib`, unedited: 0 failed, the ignored records not run | 0 failed | ADR 0384's other runs (its "Other runs"); rule 3 | 0 failed | 1 | unchanged default output |
| S3 | c2 | `git diff f6abff3f --stat -- crates` lists only the committed mutation patch `crates/rcfd-fem/tests/si_modal_mpc.mutation.patch` | as stated | rule 3 (no library change here); the brief | as stated | 1 | unchanged default output |
| B0 | c2 | `cargo test -p rcfd-api --release --test baseline_hashes` | pass | rule 3; the brief (the defaults' bits) | pass | 1 | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case.

Deviations from ADR 0384's table, recorded here before any run and not hidden: A1's zero-mode ratio is replaced by A1z
(the lead's decision); P3, S1's scope and B0 are added. S1 differs from ADR 0384's "Other runs" in scope, not in limit:
ADR 0384 ran every test file of `rcfd-fem`; rule 7 of version 6 forbids a whole crate's integration tests to an agent, so
S1 is the files ADR 0384 named or edited (its own, the P2 files, `si_scaffold`, `si_mpc`), ADR 0399's file (A1z), ADR
0531's file (P3) and `--lib`. P3 is added because ADR 0531 (after ADR 0384) gave today's modal analysis of a
prescribed-only model the coordinate order of the supernodal factor, which the transformation path refuses; it is the
existing test on main that sees a prescribed-only model sent down the transformation path (MU8 below). B0 is added (the
brief); ADR 0384 did not run it.

Beside these, by rule 7: `python scripts/fmt_check.py rcfd-fem` and `cargo clippy -p rcfd-fem --release --all-targets --
-D warnings` (the crate whose `tests/` gets the patch file; no source of it changes), both before the registered run;
`cargo test -p rcfd-cli --release --test docs_site` (this ADR is under `docs/`), `python scripts/roadmap_proposals.py check
docs/roadmap/proposals/0927-F-486.json` and `python scripts/process_report.py --check`. Each is made once; an output
already shown is not made again.

## Negative controls and planned mutations

The controls are N1 to N4 of the table above (ADR 0384's).

The mutations are ADR 0384's eight, written now against main (line numbers of f6abff3f). "Caught" means at least one of
the rows named fails in the mutant's run (its assertion fails or its solve panics, so that its test fails at that row).

| Id | Mutation (site) | Must be caught by (at least one) |
|---|---|---|
| MU1 | the supports not added to `K`: `add_supports(&mut k, model)?;` removed in `modal_analysis_mpc` (`mpc.rs` line 1779) | B1 |
| MU2 | the modes expanded as a selection (`q` at `tr.independent()`, 0 at every other unknown) instead of `tr.expand(q)` (`mpc.rs` line 1822) | H1 |
| MU3 | `M_r` replaced by its diagonal: after `tr.reduce(&m, &zero)` (`mpc.rs` line 1783) every off-diagonal value of `mr` set to 0 on its pattern | O1 |
| MU4 (committed, rule 16) | the check of the `Linear` values removed: the loop over `model.constraints()` in `modal_analysis_mpc` (`mpc.rs` lines 1766 to 1775) deleted | Z1 |
| MU5 | `rigid_free` always false on the transformation path: both arms of the match (`mpc.rs` lines 1818 to 1821) give `false` | A1 |
| MU6 | the default shift `Shift::Value(0.0)` instead of `Shift::Auto` on the transformation path (`mpc.rs` line 1806) | A1 |
| MU7 | the mass check on `M_r` removed (`mpc.rs` lines 1794 to 1804, the loop deleted) | N2 |
| MU8 | `modal_analysis_with` dispatches every model to the transformation: `if crate::mpc::uses_transformation(model) {` at `modal.rs` line 210 replaced by `if true {` | P1 (ADR 0384's target) or P3 |

For MU8 ADR 0384 registered that P1 may not catch it ("with prescribed rows only `K_r = K_FF` and Auto accepts zero, so
the bits may be the same") and recorded its survival. P1 is kept as its target; P3, a registered row of this registration
written before any run, is expected to catch it: `modal_analysis_mpc` refuses the coordinate order
(`check_coordinate_order(..., true)`, `mpc.rs` line 1754), so under MU8 E1, E3 and E4 of `sa_coordinate_modes` get
`Err(InvalidValue { key: "factorisation" })` where main gives modes. Under the brief's rule a mutation caught by any
registered check is caught; MU8 caught by P3 alone is recorded as such, with P1's survival beside it.

MU4 is committed as `crates/rcfd-fem/tests/si_modal_mpc.mutation.patch` (made with `git diff`), first line `#
expect-fail: cargo test --release -p rcfd-fem --target-dir target/mutation --test si_modal_mpc
z1_non_zero_values_refused`. That test exists, is not ignored, and runs Z1, whose CN model has a `Linear` value `1e-3`:
with the check removed CN is solved and `invalid_constraint` panics.

The mutations are applied by a script, one at a time, to a single `git archive` copy of the branch head (after the patch
commit) in the scratch folder, made a git repository so that `git diff --stat` is shown before each mutant run, the source
restored before the next, all built in the copy's `target/mutation`. For each, command 1 above is run once with
`--no-fail-fast` (the eight files, `--test-threads=1 --nocapture`); the failing tests and the assertion that failed in
each are recorded. Every mutated line is reached by a registered test: MU1 to MU7 lie in `modal_analysis_mpc`, called by
every test of `si_modal_mpc.rs` but T-P1 and by T-ZM; MU8's line is reached by every `modal_analysis` call. MU4 is applied
in the copy by `git apply` of the committed patch and its first line's command run there as well. A mutant that does not
compile is not a run and is reported as such. Separately, every committed `*.mutation.patch` file is checked to still
apply to the branch head (`git apply --check`).

## Size

Size (agent): done; 0; 0; 1; 195000

(Expected done: the library and the test files are those of ADR 0384's run, which met every row but A1's zero-mode
ratio, and ADR 0399 measured those zero modes at `2.12e-13 sigma` against `1e-9 sigma`; MU8 is expected caught by P3. No
further registration. No heavy run: the models have at most 4 752 unknowns; the mutation builds rebuild `rcfd-fem` and
eight test binaries in one copy. One question of scope expected (how MU8 is counted). Bytes to read: the brief's 50325
plus ADR 0399, ADR 0924, the test files and the library sites, about 195000.)

## Decision rule

- **done** for F-486: every clause (c1 to c6: every row P1 to P3, L1, D1, Z1, B1 to B3, O1, H1, A1, A1z, A2, G1, T1, S1,
  S3, B0, and every control N1 to N4 as expected) holds in its registered run, with no amendment of this registration; the
  defaults are bit-identical (P1 to P3, S1, S3, B0); and each of MU1 to MU8 is caught by a registered check (at least one
  of the rows it must be caught by).
- **partial**: otherwise: a row or control missed (recorded as a miss with its number and its cause; by rule 2 it would be
  held as a `*_known_miss` record with its limit intact, which needs an amendment, and the item stays partial), a row met
  only after an amendment, a row not run, or a mutation not caught.
- **todo**: the test files could not be run.

## What is not covered

- What ADR 0384 lists under "Limits (what is not covered)": zero constraint values only; the harmonic, transient and
  buckling analyses; `rigid_free` as the pivot test of the Auto shift, not a geometric count (the count is ADR 0399's,
  used here for KF only); cyclic constraints; reference points without mass of their own; Hex8 models only.
- ADR 0399's own rows (FB1, FB2, FR, FS, C1, E1 to E3) are run as part of its file under S1 but are F-488's checks, not
  F-486's; ADR 0384's record `a1_o1_h1_springs_only_and_n1_known_miss` and the ignored records of `si_scaffold.rs`,
  `si_mpc.rs`, `sb_modal.rs` and `sa_coordinate_modes.rs` (its heavy H1) are not run (rule 2).

## Addendum 1: results (2026-11-30)

Commits: the registration e306f994 (alone); the committed mutation MU4, 325e4019 (the patch file only); this addendum
with the proposal file. No library or test file changed, and nothing was amended. Before the run: `python
scripts/fmt_check.py rcfd-fem` (392 target files in 10 batches, no diff reported) and `cargo clippy -p rcfd-fem --release
--all-targets -- -D warnings` (exit 0). The registered run, made once, at 325e4019 (logs `run1.log`, `run2_lib.log`,
`run2_bh.log` in the scratch folder): `sa_coordinate_modes` 5 passed, 1 ignored; `sb_modal` 8 passed, 4 ignored;
`sb_modal_scale` 3 passed; `si_modal_mpc` 10 passed, 1 ignored (the A1 record, not run); `si_mpc` 18 passed, 2 ignored;
`si_scaffold` 8 passed, 23 ignored; `si_scaffold_bits` 2 passed; `si_zero_modes_mpc` 3 passed; exit 0. Every number
below is the one that run printed; each equals ADR 0384's Addendum 1 (and, for A1z, ADR 0399's) to its printed digits.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| P1 | bit-equal | CP: `uses_transformation` false; eigenvalues, modes, shift, `unknowns` bit-equal to the elimination in the test | yes |
| P2 | pass | `sb_modal` 8, `sb_modal_scale` 3, `si_scaffold_bits` 2 passed, files unedited | yes |
| P3 | pass | `sa_coordinate_modes` E1 to E5 passed (E1 coordinates against levels `1.051e-15`, limit 1e-9) | yes |
| L1 | `<= 1e-12`; as stated | CL1 0, CL2 0; `rigid_free` false, shift 0 | yes |
| D1 | bit-equal | KB, RB, SR bit-equal to the reduction in the test | yes |
| Z1 | as stated | CN "constraint 3 (Linear): value 1e-3; a modal analysis takes zero values only"; KN "the prescribed displacement of node 20 component 0: ..."; KE "the prescribed displacement of node 0 component 0: ..." | yes |
| B1 | `<= 5e-3` | KB mode 0 axial (share 1.0); `f_0 = 385.68913273 Hz` against `385.67987237 Hz`: `2.4010e-5` | yes |
| B2 | `<= 1e-9` | `5.4956e-14` | yes |
| B3 | `<= 5e-3`; `<= 1e-9` | RB mode 0 axial (1.0); `f_0 = 1262.2105190 Hz` against `c/(4L) = 1261.8861628 Hz`: `2.5704e-4`; discrete `9.770e-15`; 1 row dropped | yes |
| O1 | `<= 1e-10` | KB `4.4e-16`, KF `8.9e-16`, RB `6.7e-16`, SR `6.7e-16` | yes |
| H1 | `<= 1e-12`; 0 | KB 0 over 84 rows, KF 0 (no rows), RB `1.53e-16` over 100 rows, SR `1.23e-16` over 39 rows; prescribed exactly 0 | yes |
| A1 | as stated; `<= 1e-9` | KF `rigid_free` true, shift `> 0` (asserted; `sigma = 3.058e6` printed by T-ZM on the same model); axial mode against KB `1.527e-13` | yes |
| A1z | `n0 = 3`, lowest; `<= 1e-9` | KF: `n0 = 3` = count 3, the lowest three (eigenvalues `-3.75e-7`, `4.89e-8`, `6.50e-7`); `max abs(lambda_i)/sigma = 2.124e-13`; next `lambda_3/sigma = 4.95e-2` | yes |
| A2 | as stated | KB, RB, SR: `rigid_free` false, shift 0 | yes |
| G1 | `<= 1e-10`; `<= 1e-6` | eigenvalues `8.9e-16`; vectors `2.16e-11` over all six modes (gaps `5.0e-2` to 2.3) | yes |
| T1 | bit-equal | KB threads 1 and 8 bit-equal | yes |
| N1 | `Err(Solver)` | KF at `Shift::Value(0.0)` refused `Solver` (asserted, T-KF passed) | as expected |
| N2 | as stated | RC: key `density`, "the reference rotation y of constraint 3 (RigidSet) has no mass (diagonal 0e0)" | as expected |
| N3 | `> 1e-2` | `0.2651` | as expected |
| N4 | `> 1e-6` | `4.764e-3` | as expected |
| S1 | 0 failed | the eight files: 57 passed, 0 failed (31 ignored records not run); `rcfd-fem --lib` 17 passed, 1 ignored (its own) | yes |
| S3 | as stated | `git diff f6abff3f --stat -- crates`: the patch file only (22 lines) | yes |
| B0 | pass | `baseline_hashes`: 3 passed, 1 ignored (its own, unchanged) | yes |

All 172 committed `*.mutation.patch` files apply to 325e4019 (`git apply --check`).

**Mutations** (one `git archive` copy of 325e4019 made a git repository, `mutate.py`, target `target/mutation` in the
copy; `git diff --stat` shown before each run and after the restore, one `Compiling rcfd-fem` per mutant, every mutant
compiled; logs `mut_MU*.log` in the scratch folder; each run once):

| Id | Must be caught by | Caught by (the assertion that failed, or the solve that panicked) | As registered |
| --- | --- | --- | --- |
| MU1 supports not added | B1 | B1 (T-KB line 480), A1 axial (T-KF line 654, no axial mode), D1; A1z (KF count, `si_zero_modes_mpc` line 465) | yes |
| MU2 selection instead of `T q` | H1 | H1 measured `1.0` (RB) and `0.588` (SR), printed before the tests stop at O1 RB (line 546, `6.7e-2`) and G1 vectors (line 615, `0.866`), asserted first; D1 | yes (as in ADR 0384: H1 measured far over its limit, the test stops at an earlier assertion) |
| MU3 `M_r` diagonal | O1 | O1 KF (T-KF line 655); B1, B3, D1, G1, L1 | yes |
| MU4 Linear value accepted (committed) | Z1 | Z1 (T-Z1, CN solved, line 430); the committed patch's own command in the copy: exit 101 | yes |
| MU5 `rigid_free` false | A1 | A1 shift (T-KF line 653); A1z (line 463) | yes |
| MU6 default shift 0 | A1 | A1: KF's solve refused at zero shift, T-KF panics at its solve (line 55); A1z likewise (line 459) | yes |
| MU7 no mass check | N2 | N2 (T-N2 line 562: the eigensolver fails instead) | yes |
| MU8 every model on the transformation | P1 or P3 | P3: `sa_coordinate_modes` E1, E3, E4 refused `factorisation` (lines 87, 148, 189); P1 printed "bit-equal: true", survived, as ADR 0384 recorded | yes (by P3) |

**Deviations.** None: no amendment, no limit changed, no test edited, ignored or run again. The deviations from ADR
0384's table (A1z for A1's zero-mode ratio, P3, S1's scope, B0) were registered before the run. `cargo test -p rcfd-cli
--release --test docs_site`, `python scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check`
are run after this addendum is committed, and their results are in the report to the lead (an ADR is not edited after
its commit).

What was not run: the ignored records of the eight files, as rule 2 holds them (ADR 0384's A1 record among them).

Size (actual): done; 0; 0; 1; 200000

**Decision by the registered rule: done.** Every row P1 to P3, L1, D1, Z1, B1 to B3, O1, H1, A1, A1z, A2, G1, T1, S1, S3
and B0 holds in the one registered run, with no amendment of this registration, and the controls N1 to N4 came out as
expected; the defaults are bit-identical (P1 to P3, S1, S3, B0); each of MU1 to MU8 is caught by a registered check, MU8
by P3 (not by P1, its target in ADR 0384, which it survives again).

### Open questions for the maintainer

1. **MU8 is caught by P3, a row this registration added, and still survives P1.** Options: (a) count it caught, as the
   brief's rule reads ("each mutation is caught by a registered check"), and F-486 is done; (b) count only ADR 0384's
   target P1, so MU8 survives and F-486 stays partial. Recommendation (a): P3 was registered before any run, is an
   existing test on main of the prescribed-only modal path (clause c2), and fails for the reason the mutation is wrong
   (a prescribed-only model sent down the transformation path loses the coordinate order); P1's survival is the
   equivalence ADR 0384 explained (`K_r = K_FF` entry for entry). A question of scope; it changes no result.
2. **ADR 0384's record `a1_o1_h1_springs_only_and_n1_known_miss` stays ignored** with its old measure. Options: (a) leave
   it (rule 2; the zero modes are run on every merge by ADR 0399's `z1_r1_s1_springs_only_and_n3`); (b) a follow-up that
   retires it in favour of ADR 0399's measure. Recommendation (a): rule 2 keeps records unedited, and (b) adds no check.

## For the lead: roadmap entries

> Proposed status: done.

> ADR 0927, 2026-11-30, done: ADR 0384's checks run again on main as registered, with the zero modes of the springs-only bar registered from the start in ADR 0399's measure, no amendment and no change of library or test; the bar on an end spring 2.40e-5 from z tan z = kL/(EA) (limit 5e-3), 5.5e-14 from the discrete form; rigid end 2.57e-4 from c/(4L); M-orthonormality 8.9e-16 (limit 1e-10); constraint rows 1.5e-16 (limit 1e-12); skew rollers 8.9e-16; the springs-only bar shifted (rigid_free) with three zero modes at 2.1e-13 sigma (limit 1e-9 sigma); prescribed-only models bit-equal and baseline_hashes pass; eight of eight mutations caught, the dispatch of every model to the transformation by ADR 0531's coordinate-order test (not by P1); the Linear value check removal committed as a patch.

## Answers of the maintainer (2026-11-30), written by the lead

Taken by the lead on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always): question 1: option (a), MU8 counts as caught by P3, which was registered before the run. Question 2: ADR 0384's A1 known-miss record stays ignored.

Merged at 857bcba4.
