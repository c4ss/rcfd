# ADR 0924: F-493 registration: ADR 0398's checks of pre-stressed modes and buckling on the transformation path, run as registered with no amendment and with ADR 0401's refusal for the mechanism case

Status: **REGISTERED 2026-11-30, written before any code of F-493 under this registration and before any run of its
checks.** Before this text nothing of this registration was written, compiled or run: the files under "What was read"
were read and the numbers below are taken from the Addendum 1 of ADR 0398 and of ADR 0401, not measured again. Results go
in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f493-prestress-transformation-unamended.md`
([the brief](briefs/f493-prestress-transformation-unamended.md)) and follows `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 6. Branch `f493-prestress-transformation-unamended`, at the brief's
commit d34a29c9 (equal to `origin/main` when this was written). Scratch folder
`E:/projects/cfd/w49i-work/f493-prestress-transformation-unamended-scratch`. This is a further registration of roadmap
item F-493; its parent is
[ADR 0398](0398-f493-registration-prestressed-modes-and-buckling-on-the-transformation.md), whose checks it runs again,
and the refusal it registers from the start for the mechanism case is that of
[ADR 0401](0401-f495-registration-buckling-mechanism-refusal.md) (F-495, done).

## The item and the lead's decision

The acceptance of F-493 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. prestressed_modes and buckling::factors accept a model with linear constraints, rigid sets and elastic supports through T^T K T and T^T K_sigma T; the knife-edge beam of ADR 0390 with its knife edges written as linear constraints gives the factors and frequencies of the prescribed-displacement model within 1e-10; a nodal spring at the roller raises the first factor by the closed form of a spring-supported column within 1 percent.

Its gap: "The acceptance clauses are met. The known miss, a mechanism on the transformation path not refused by
buckling::factors (rounding factor 1.8e-8 from a rounding-level positive pivot), was handed to F-495, whose note reports
the refusal built."

The lead's decision of 2026-11-29 (in the brief): ADR 0398's checks are run again on main, with ADR 0401's refusal check
registered from the start for the mechanism case and ADR 0398's other rows as it registered them, limits unchanged and no
amendment, as ADRs 0855, 0856 and 0874 did for F-683, F-633 and F-528, on the maintainer's standing instruction of
2026-11-26 (go with the recommended option always). ADR 0398's clauses are kept: **a1** `prestressed_modes` and
`buckling::factors` accept linear constraints, rigid sets and elastic supports, reducing by `T^T K T` and `T^T K_sigma T`
(and `T^T M T` for the modes); **a2** ADR 0390's knife-edge beam with the knife edges as `Linear` rows gives the factors and
frequencies of the prescribed model within `1e-10`; **a3** the roller replaced by a lateral nodal spring raises the first
factor to the closed form `k L` of the spring-supported column within 1 percent (ADR 0398's registered reading of "a nodal
spring at the roller", taken there on the maintainer's standing instruction of 2026-11-11). Scope ADR 0398 names as not
covered (its "Limits of this registration") is not this work's.

"ADR 0398's rows as it registered them" is read here as the rows as they stood before ADR 0398's first run, that is with
its amendment 1 (written before any run: N2 replaced, BR31 not run): those are the rows its registered run measured. The
rotated model of C1 and C10 is BR2 (ADR 0398 amendment 2, a defective set-up corrected: BR's second pin row closed a chain
and the static solve refused it before any value of C1 was computed); BR2 is the model of the active test on main and is
registered here from the start, as ADR 0874 registered RY2 from the start. BR's record stays ignored (rule 2) and is not run.

## What was read

AGENTS.md; the rules (version 6, in full); the brief (in full); ADR 0398 in full (the acceptance and its clauses a1 to a3,
D1 to D6, the set-ups D5, the arithmetic, the checks A1 to A3, C1 to C13, N1 to N3, S1 to S3, the mutations Mu1 to Mu7, the
decision rule, amendments 1 and 2, Addendum 1 with its diagnosis of the C13 miss, its remaining questions and roadmap
entries); ADR 0401 in full (the rule, D1 to D4, the checks A1 to A4, C1 to C5, N1, N2, O1, O2, the mutations Mu1 to Mu5,
amendment 1, Addendum 1, whose O2 records that ADR 0398's known-miss record passes after F-495); ADR 0874 for the form; the
test file on main `crates/rcfd-fem/tests/si_prestress_mpc.rs` in full (798 lines); in
`crates/rcfd-fem/tests/si_buckling_mechanism.rs` the header, the list of tests and `mechanisms_of_the_beam` (lines 1 to 12,
335 to 388); the headers and the ignored lines of `si_geometric.rs` (ADR 0390; `c7_refusals` ignored at line 706 as ADR
0398 D6 permitted, its copy `c7_refusals_after_transformation_landed` at line 745) and `si_knife_edge_closed_form.rs` (ADR
0394); the library at the sites of the mutations on main: `crates/rcfd-fem/src/geometric.rs`
(`prestressed_modes_on_transformation`, lines 434 to 506, with `NEGATIVE_EIGENVALUE_RATIO` at line 430),
`crates/rcfd-fem/src/buckling.rs` (`factors` dispatch, lines 160 to 180; `factors_on_transformation`, lines 278 to 330),
`crates/rcfd-fem/src/mpc.rs` (`refuse_nonzero_values`, lines 1837 to 1859; the signatures of `Transformation::independent`,
`n_mesh`, `expand`); `CsrMatrix` in `crates/rcfd-linalg/src/matrix.rs` (public `n`, `row_ptr`, `col`, `val`; `Clone`);
`verify_patch` of `scripts/push_main.py`; the list of committed `*.mutation.patch` files (none beside `si_prestress_mpc.rs`
or `si_buckling_mechanism.rs`); the registration lint of `scripts/process_report.py` (`checks_table`, `sec_r`); the roadmap
entries of F-493 and F-495 (by a script).

No arithmetic was done for this registration beyond the margins of the check table (limit over ADR 0398's measured number,
or for a lower bound the measured number over the limit).

## Design

No design of its own. The design is ADR 0398 D1 to D6 (the reduction by `T`, the knife edges as linear rows, the spring at
the roller and its closed form `P_1 = min(k L, P_b)`, the rigid end face, the library steps, the set-ups) and, for the
mechanism case, ADR 0401 D1 and D2 (the zero-shift pivot-ratio guard in `factors_on_transformation`). The code is the
library on main and the test files on main, none changed. No new test is written: every clause of the acceptance has a
test on main (the table below gives the assertion of each). The mechanism row of ADR 0398's C13 is held on main in two
places, both registered: the ignored record `c9_c13_zero_prestress_and_refusals_known_miss` of `si_prestress_mpc.rs` (line
720; its BM row at line 791 asserts `Err(FemError::Solver { .. })`), run once with `--ignored --exact` without an edit, and
ADR 0401's refusal check A1 in `a1_a2_c2_c4_mechanisms_of_the_beam_corrected` of `si_buckling_mechanism.rs` (line 342; the
BM row at line 351, refused as ADR 0401 registered: the `Solver` variant, "pivot ratio" and the name of an unknown that is
equal to the one computed in the test and moves in the free rotation).

### The tests of the run

All active tests of `si_prestress_mpc.rs` (two ignored records of ADR 0398 are not run as tests of the file, rule 2):

- T-A1 `a1_c12_reduction_by_the_transformation` (line 405): A1, C12.
- T-LK `a2_c1_c8_c10_c12_n2_n3_linear_knife_edges_corrected` (line 454, body `linear_knife_edges(Kind::Br2)` at line 458):
  A2, C1, C8 (BL), C10, C12, N2, N3.
- T-SR `a3_c2_c3_c4_c5_c8_c11_c12_n1_spring_at_the_roller` (line 549): A3, C2, C3, C4, C5, C8 (BS), C11 (BS), C12, N1.
- T-RE `c6_c7_c8_c9_c11_c12_rigid_end` (line 650): C6, C7, C8 (R), C9 (R), C11 (R), C12.
- T-MR `c9_c13_zero_prestress_and_refusals_met_rows` (line 725): C9 (BS), C13 (the two non-zero-value refusals, the
  refusal beyond the buckling stress).

and the mechanism rows: T-KM, the record `c9_c13_zero_prestress_and_refusals_known_miss` (line 720, run alone with
`--ignored --exact`), and T-0401, `a1_a2_c2_c4_mechanisms_of_the_beam_corrected` of `si_buckling_mechanism.rs` (line 342).
Each row of T-A1 to T-MR prints its number and `met`, `MISSED`, `as expected` or `NOT AS EXPECTED` (`Checks::at_most`,
`at_least`, `above`, `holds`, lines 28 to 63) before the test's one assertion (`Checks::finish`, line 64), so the miss of a
row does not hide the others of its test; a row whose solve panics fails its test at that row.

## Checks

The registered run is, once, in the worktree with `CARGO_TARGET_DIR` set to the scratch folder's `target` and
`CARGO_BUILD_JOBS=8`:

1. `cargo test -p rcfd-fem --release --test si_prestress_mpc --test si_buckling_mechanism --test si_geometric --test
   si_knife_edge_closed_form -- --test-threads=1 --nocapture` (the rows A, C, N; S1),
2. `cargo test -p rcfd-fem --release --test si_prestress_mpc -- c9_c13_zero_prestress_and_refusals_known_miss --exact
   --ignored --nocapture` (C13m),
3. `cargo test -p rcfd-fem --release --lib` (S1), `cargo test -p rcfd-api --release --test baseline_hashes` (B1),
   `cargo check -p rcfd-post --tests` (S2), `git diff d34a29c9 --stat -- crates` (S3).

Every limit is ADR 0398's (C13m's is ADR 0398's C13 for the BM row and ADR 0401's A1 for its form), unchanged. Estimates
are the measured numbers of ADR 0398's registered run (Addendum 1; for C13m, ADR 0401's Addendum 1); margins are limit
over estimate, or estimate over limit for a lower bound, and 1 for a check that holds or not. A bar written `abs(...)`
below is the absolute value. The line is that of the call that records the row.

| Id | Clause | Check (test, line) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| A1 | a1 | BL, BS(1e6), R: `buckling::factors` at `s_ref` and `prestressed_modes` at `s = +1e8` against the reduction in the test (`mpc::transformation`, `stiffness` + `add_supports`, `geometric_stiffness`, `consistent`, `reduce`, the eigensolvers, `expand`): factors, eigenvalues and every mode value (T-A1, lines 410, 417) | bit-equal, 6 of 6 | the acceptance of F-493 (through `T^T K T` and `T^T K_sigma T`); ADR 0398 A1 | 6 of 6 bit-equal | 1 | code verification |
| A2 | a2 | BL against B, each with its own static pre-stress: the two factors at `s_ref`, the two eigenvalues at `s = +1e8` and at `s = -1e8`, `max abs(x_BL/x_B - 1)` (T-LK, lines 473, 474, 479) | `<= 1e-10` | the acceptance of F-493 | 0 | unbounded | code verification |
| A3 | a3 | BS(1e6): `abs(lambda_1 abs(s_ref) A/(k L) - 1)`, `k L = 2e6 N` (T-SR, line 555); BF refused `RigidBodyMotionFree` (line 562) | `<= 0.01`; as stated | the acceptance of F-493 (1 percent); ADR 0398 A3 | `1.179e-4`; refused | 85; 1 | solution verification |
| C1 | a2 | BR2 (30 degrees, skew rows) against B: the two factors and four eigenvalues of A2 (T-LK, line 507) | `<= 1e-9` | ADR 0398 C1; tolerance table, "Same discrete problem by two routes" | `1.19e-11` | 84 | code verification |
| C2 | a3 | BS(1.5e6): A3's measure with `k L = 3e6 N` (T-SR, line 571); `abs(lambda_1(1.5e6)/(1.5 lambda_1(1e6)) - 1)` (line 576) | `<= 0.01`; `<= 1e-3` | ADR 0398 C2 | `1.770e-4`; `5.91e-5` | 56; 17 | solution verification |
| C3 | a3 | BS(1e6), BS(1.5e6): the Rayleigh bound `lambda_1 <= (k L/(abs(s_ref) A)) (1 + 1e-9)` (T-SR, line 583) | holds | ADR 0398 C3 (D1, exact) | holds | 1 | code verification |
| C4 | a3 | BS(1e6) `abs(lambda_2/lambda_1(B) - 1)` and against ADR 0394's `P_1`; BS(1e11) `abs(lambda_n/lambda_n(B) - 1)`, `n = 1, 2`; `lambda_n(BS) <= lambda_n(B) (1 + 1e-9)` (T-SR, lines 589 to 619) | `<= 1e-3` each; holds | ADR 0398 C4 | `4.37e-5` largest; holds | 23; 1 | solution verification |
| C5 | a1 | BK (spring beside the roller) against B, B's pre-stress for both: the two factors (T-SR, line 624) | `<= 1e-12` | ADR 0398 C5 | 0 | unbounded | code verification |
| C6 | a1 | R: the shifts `abs((omega_n,t^2 - omega_n,0^2)/Delta_n,ref - 1)` and the factors against ADR 0394's roots, `n = 1, 2` (T-RE, lines 656, 682) | `<= 0.01` each | ADR 0398 C6 | `1.19e-3` largest | 8.4 | solution verification |
| C7 | a1 | R against B (min-max): `lambda_n(R) >= lambda_n(B) (1 - 1e-9)`, `omega_n^2(R) >= omega_n^2(B) (1 - 1e-9)` at `s = 0` and `+1e8` (T-RE, lines 661, 688) | holds | ADR 0398 C7 | holds | 1 | code verification |
| C8 | a2, a3 | identification against `sin(n pi x/L)` or `x/L`: BL buckling 2, BS(1e6) 2, R buckling 2 and modes 2 (T-LK line 485; T-SR lines 626, 631; T-RE lines 666, 694) | `>= 0.99` each | ADR 0398 C8 | 1.000000 | 1.01 | solution verification |
| C9 | a1 | zero pre-stress on the transformation path: `prestressed_modes` of BS(1e6) and R against `modal_analysis` (T-MR line 741; T-RE line 706) | bit-equal | ADR 0398 C9 | bit-equal | 1 | code verification |
| C10 | a2 | BL and BR2: every `Linear` row rebuilt on each buckling mode and each mode at `s = +1e8`, `abs(c . x)/(max_k abs(c_k) max abs(x))` (T-LK, lines 495, 515) | `<= 1e-12` | ADR 0398 C10 | `3.3e-30` | 3.0e17 | code verification |
| C11 | a1 | threads 1 and 8: BS(1e6) buckling, R pre-stressed modes (T-SR line 642; T-RE line 712) | bit-equal | ADR 0398 C11 | bit-equal | 1 | code verification |
| C12 | a1 | every buckling run two factors, Sturm counted = expected = 2; every modal run shift 0, `rigid_free` false (lines 327, 340, called in T-A1, T-LK, T-SR, T-RE) | as stated | ADR 0398 C12 | as stated | 1 | code verification |
| C13 | a1 | BL with a non-zero `Linear` value refused by both functions, key `"constraint"`, "(Linear)", "zero values only"; BL at five times `-1e8` refused `FemError::Solver` (T-MR, lines 768, 773, 782) | as stated | ADR 0398 C13 (its met rows) | as stated | 1 | code verification |
| C13m | a1 | the mechanism BM (pin rows only, no roller) in `buckling::factors`: (i) the record T-KM run once with `--ignored --exact`, its BM row `Err(FemError::Solver { .. })` (line 791) and every other row met, the test passing; (ii) T-0401, BM refused as ADR 0401 registered (identity and meaning), with that test's rows A2, C2, C4 (line 351 and following) | (i) as stated, pass; (ii) as stated, pass | ADR 0398 C13 (the BM row); ADR 0401 A1 (the form of the refusal) | (i) pass (ADR 0401 O2); (ii) pass, ratio `2.47e-11` | 1 | code verification |
| N1 | a3 | A3's measure with the spring counted per node, `(k/3) L` (T-SR, line 567) | `> 0.01` | ADR 0398 N1 | `2.000` | 200 | code verification |
| N2 | a2 | C1's factor measure for BR2 with tractions along the global `x` axis (T-LK, line 528) | `> 1e-6` | ADR 0398 N2 (amendment 1) | `0.1546` | 1.5e5 | code verification |
| N3 | a2 | A2's factor measure for BL with B's pre-stress scaled by `1 + 1e-8` (T-LK, line 537) | `> 1e-10` | ADR 0398 N3 | `1.000e-8` | 100 | code verification |
| S1 | a1 | the existing tests unedited and passing: `si_prestress_mpc` (5 active), `si_buckling_mechanism` (4 active), `si_geometric` (ADR 0390; 6 active, `c7_refusals` the record of ADR 0398 D6), `si_knife_edge_closed_form` (ADR 0394; 2), `rcfd-fem --lib` | 0 failed | ADR 0398 S1; rule 3 | 0 failed | 1 | unchanged default output |
| S2 | a1 | `cargo check -p rcfd-post --tests` | builds | ADR 0398 S2 | builds | 1 | unchanged default output |
| S3 | a1 | `git diff d34a29c9 --stat -- crates` lists only the committed mutation patch `crates/rcfd-fem/tests/si_prestress_mpc.mutation.patch` | as stated | ADR 0398 S3; rule 3 (no library change here) | as stated | 1 | unchanged default output |
| B1 | a1 | `cargo test -p rcfd-api --release --test baseline_hashes` | pass | rule 3; the brief (the defaults' bits) | pass | 1 | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case.

S1 differs from ADR 0398's S1 in scope, not in limit: ADR 0398 ran every test of `rcfd-fem`; rule 7 of version 6 forbids a
whole crate's integration tests to an agent, so S1 is the test files ADR 0398 named (its own, ADR 0390's, ADR 0394's) plus
ADR 0401's file and `--lib`. B1 is added (the brief); ADR 0398 did not run it. Recorded, not hidden.

Beside these, by rule 7: `python scripts/fmt_check.py rcfd-fem` and `cargo clippy -p rcfd-fem --release --all-targets -- -D
warnings` (the crate whose `tests/` gets the patch file; no source of it changes), both before the registered run;
`cargo test -p rcfd-cli --release --test docs_site` (this ADR is under `docs/`), `python scripts/roadmap_proposals.py
check docs/roadmap/proposals/0924-F-493.json` and `python scripts/process_report.py --check`. Each is made once; an output
already shown is not made again.

## Negative controls and planned mutations

The controls are N1 to N3 of the table above (ADR 0398's, N2 as its amendment 1).

The mutations are ADR 0398's seven, written now against main (line numbers of d34a29c9), and ADR 0401's Mu1 for the
mechanism case. "Caught" means at least one of the rows named fails in the mutant's run (prints `MISSED` or
`NOT AS EXPECTED`, or its solve panics so that its test fails at that row).

| Id | Mutation (site) | Must be caught by (at least one) |
|---|---|---|
| Mu1 | supports not added in buckling: `crate::mpc::add_supports(&mut k, model)?;` removed in `factors_on_transformation` (`buckling.rs` line 288) | A3, A1 (BS) |
| Mu2 | modes expanded as a selection (`q` at the independent mesh unknowns, 0 elsewhere) instead of `T q`, in both functions (`geometric.rs` line 504, `buckling.rs` line 319) | A1 (R), C10 (BR2) |
| Mu3 | `K_ext - K_sigma` in the pre-stressed modes: `add_on_pattern(&k, &kg)` with `kg` negated (`geometric.rs` line 449) | A2, C6 |
| Mu4 | the negative-eigenvalue guard removed (`geometric.rs` lines 488 to 500, the condition made false) | C13 (beyond the buckling stress) |
| Mu5 | the zero-value check removed from both functions (`geometric.rs` line 442, `buckling.rs` line 283) | C13 (non-zero `Linear` value) |
| Mu6 (committed, rule 16) | `G_r` reduced from `2 K_sigma`: after `tr.reduce(&kg, &zero)` in `factors_on_transformation` (`buckling.rs` line 292) every value of `gr` doubled | A1, A2, A3 |
| Mu7 | `M_r` replaced by its diagonal (off-diagonal values of `mr` set to 0 on its pattern, `geometric.rs` line 453) | A1, A2 |
| Mu8 | ADR 0401's Mu1: the pivot-ratio guard of `factors_on_transformation` removed (`buckling.rs` line 303, the condition replaced by `None`) | C13m |

Mu6 is committed as `crates/rcfd-fem/tests/si_prestress_mpc.mutation.patch` (made with `git diff`), first line
`# expect-fail: cargo test --release -p rcfd-fem --target-dir target/mutation --test si_prestress_mpc
a2_c1_c8_c10_c12_n2_n3_linear_knife_edges_corrected`. That test exists, is not ignored, and runs A2, which compares the
factors of BL (transformation path, mutated) with those of B (prescribed path, untouched): the factors halve.

The mutations are applied by a script, one at a time, to a single `git archive` copy of the branch head (after the patch
commit) in the scratch folder, made a git repository so that `git diff --stat` is shown before each mutant run, the source
restored before the next, all built in the copy's `target/mutation`. For each, `si_prestress_mpc` and
`si_buckling_mechanism` are run once with `--no-fail-fast -- --test-threads=1 --nocapture`, and T-KM once alone with
`--ignored --exact`; the rows that print `MISSED` or `NOT AS EXPECTED` and the panics are recorded. Mu6 is applied in the
copy by `git apply` of the committed patch and its first line's command run there as well. A mutant that does not compile
is not a run and is reported as such. Separately, every committed `*.mutation.patch` file is checked to still apply to the
branch head (`git apply --check`).

## Size

Size (agent): done; 0; 0; 0; 180000

(Expected done: the library and the test files are those of ADR 0398's run as corrected and of ADR 0401's, which met
every row; ADR 0401 O2 recorded that the record of the C13 miss passes. No further registration. No heavy run: the test
files are ordinary release tests of 2319 unknowns; the mutation builds rebuild `rcfd-fem` in one copy. No question for the
maintainer expected. Bytes to read: the brief's 63651 plus ADR 0401, ADR 0874 and the test file, about 180000.)

## Decision rule

- **done** for F-493: every clause (a1 to a3: every row A1 to A3, C1 to C13, C13m, S1 to S3, B1, and every control N1 to
  N3 as expected) holds in its registered run, with no amendment of this registration; the defaults are bit-identical (S1
  to S3, B1); and each of Mu1 to Mu8 is caught by at least one of the rows it must be caught by.
- **partial**: otherwise: a row or control missed (recorded as a miss with its number and its cause; by rule 2 it would be
  held as a `*_known_miss` record with its limit intact, which needs an amendment, and the item stays partial), a row met
  only after an amendment, a row not run, or a mutation not caught by a row it must be caught by.
- **todo**: the test files could not be run.

## What is not covered

- What ADR 0398 lists under "Limits of this registration": zero constraint values only, no pre-load; supports without
  initial stress; reference points of rigid sets without mass or geometric stiffness; cyclic constraints (the `k = 0`
  family) not checked; a free body under compression refused as beyond the buckling load; one beam, one mesh, `nu = 0`.
- What ADR 0401 lists under its limits (the resolution of the pivot rule, the one name of a free motion), except its
  refusal of BM, which is C13m.
- ADR 0398's record `a2_c1_c8_c10_c12_n2_n3_linear_knife_edges_defective_setup` (BR, a defective set-up) and ADR 0390's
  `c7_refusals` record are not run (rule 2); `si_buckling_mechanism.rs`'s own record is not run.
