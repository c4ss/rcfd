# ADR 0879: F-537 registration: ADR 0457's checks of the orthotropic and tabulated materials on the modal, pre-stressed modal and transformation paths, run as registered with no amendment

Status: **REGISTERED 2026-11-29, written before any code of F-537 under this registration and before any run of its
checks.** Before this text nothing of this registration was written, compiled or run: the files under "What was read"
were read, the numbers below are taken from ADR 0457's Addendum 1 and not measured again, and the Euler-Bernoulli values
were recomputed in arithmetic (below). Results go in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f537-orthotropic-modal-unamended.md`
([the brief](briefs/f537-orthotropic-modal-unamended.md)) and follows `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 6. Branch `f537-orthotropic-modal-unamended`, at the brief's commit
519cfb3c (equal to `origin/main` when this was written). Scratch folder
`E:/projects/cfd/w49i-work/f537-orthotropic-modal-unamended-scratch`. This is a further registration of roadmap item
F-537; its parent is
[ADR 0457](0457-f537-registration-orthotropic-and-tabulated-materials-on-modal-paths.md), whose checks it runs again.

## The item and the lead's decision

The acceptance of F-537 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. Modal analysis, prestressed modes and the transformation path (linear constraints, elastic supports) take the orthotropic and tabulated materials of ADR 0452 through the per-point stiffness; the first bending frequencies of an orthotropic Hex20 cantilever match the beam values with E1 within 1 percent; isotropic constants in an orthotropic material give the frequencies of the isotropic material within 1e-12; the paths still not opened refuse the variants by name; default paths bit-identical.

Its gap: "No acceptance clause is reported unmet. Partial only because the equivalent mutant Mu7 was not caught; that
mutant no longer exists after F-542, and the cyclic cylindrical-axes question was answered by F-544. The maintainer
decides done."

The lead's decision of 2026-11-29 (in the brief): ADR 0457's checks are run again on main, with Mu7 declared before any
run as gone with its reason, and every other mutation registered with its catcher and no amendment, as ADRs 0855, 0856
and [ADR 0874](0874-f528-registration-adr-0543-checks-run-unamended.md) did for F-683, F-633 and F-528, on the
maintainer's standing instruction of 2026-11-26 (go with the recommended option always). ADR 0457's clauses are kept:
**a0** every limit registered; **a1** the modal analysis, the pre-stressed modes and the transformation path (linear
constraints, elastic supports) take both variants through the per-point stiffness; **a2** the first bending frequencies
of an orthotropic Hex20 cantilever against the beam values with `E1` within 1 percent; **a3** isotropic constants in an
orthotropic material give the isotropic frequencies within `1e-12`; **a4** the paths not opened refuse both variants by
name; **a5** default paths bit-identical; and the lead's additions of ADR 0457, **b1** (a registered estimate of the
discretisation error behind the 1 percent) and **b2** (the temperature of a tabulated material on the pre-stressed
modes). Scope ADR 0457 names as not covered is not this work's.

## What was read

AGENTS.md; the rules (version 6, in full); the brief (in full); ADR 0457 in full (the clauses, findings 1 to 5, the
arithmetic and probes, D1 to D8, the checks, the controls N1 to N3, the mutations Mu1 to Mu8, the decision rule, the
limits, Addendum 1 with its diagnosis of Mu7, its remaining questions and roadmap entries);
[ADR 0874](0874-f528-registration-adr-0543-checks-run-unamended.md) for the form; the test file on main
`crates/rcfd-fem/tests/sa_ortho_modal.rs` in full (692 lines); the head and the test of
`crates/rcfd-fem/tests/sa_ortho_modal_default_bits.rs` (lines 1 to 40, 206 to 223); in
`crates/rcfd-fem/tests/sa_ortho_rotating.rs` the head (lines 1 to 30), `r1_r2_paths_after_f542` (lines 1019 to 1110)
and `r3_paths_not_opened_after_f544` (lines 1283 to 1446), with the `#[ignore]` lines of the file; the commit c911ca5c
(F-542, [ADR 0459](0459-f542-registration-orthotropic-and-tabulated-materials-on-rotating-buckling-transient.md)) at its
change of `sa_ortho_modal.rs` (the two `#[ignore]` lines that made `r1_r2_paths_after_f537` and `r3_paths_not_opened`
records, continued in `sa_ortho_rotating.rs`); the `#[ignore]` line of `r3_paths_not_opened_after_f542` (F-544,
[ADR 0462](0462-f544-registration-cyclic-symmetry-with-cylindrical-material-axes.md), continued in
`r3_paths_not_opened_after_f544`); the sources at the mutation sites on main: `crates/rcfd-fem/src/modal.rs` lines 198 to
235, `geometric.rs` lines 290 to 460, `mpc.rs` lines 1355 to 1372, 1470 to 1480 and 1770 to 1782, `assemble.rs` lines 185
to 210 and the line of the private `assemble_stiffness` (231), `mat_ortho.rs` lines 270 to 372 and 450 to 560, and
`buckling.rs` lines 16, 167, 201, 287; `verify_patch` of `scripts/push_main.py`; the list of committed
`*.mutation.patch` files under `crates/rcfd-fem/tests/` (none for `sa_ortho_modal`); the rows of
[the tolerance table](../process/tolerances.md); the roadmap entries of F-537, F-542 and F-544 (by a script).

What has changed on main since ADR 0457's run, as read:

1. ADR 0457's R1 and R3 tests (`r1_r2_paths_after_f537`, `r3_paths_not_opened` of `sa_ortho_modal.rs`) are ignored
   records since F-542, which opened buckling, the transient integrator and the rotating part. Their rows of F-537 run on
   main as `r1_r2_paths_after_f542` and `r3_paths_not_opened_after_f544` of `sa_ortho_rotating.rs` (ADR 0291 pattern).
   These are F-537's R1 and R3 in this run; they carry in addition the rows of F-542 and F-544 that turned a refusal into
   a solve, which this registration records with the rest of the test and does not claim.
2. **Mu7 is gone.** Mu7 was "`buckling::factors` checks `check_supported_with_materials`". On main `buckling.rs` line 167
   is that call (F-542, commit c911ca5c), and the stiffness after it is `point_stiffness` (lines 201, 287): the mutant is
   the code on main, so there is nothing to mutate and nothing to catch. Mu7 is not run; it is declared here, before any
   run, as not applicable for that reason, and the decision rule does not count it.
3. D3's cyclic refusal is on main `mat_ortho::check_cyclic_axes` (ADR 0462), called from `mpc::check_transformation_model`
   line 1365 and `geometric.rs` line 441; with `Fixed` axes it still refuses with D3's error (`r3_paths_not_opened_after_f544`,
   the cyclic row). Mu6 is written against that call.
4. The pre-stressed modes enter by `check_supported_with_materials` (`geometric.rs` line 352), the private
   `assemble_geometric` (line 297) and `point_stiffness` (lines 373, 446), as D1 and D2 of ADR 0457 describe.

Arithmetic before this registration (`eb.py` in the scratch folder, Python, run once): the first root of
`cos x cosh x = -1` by bisection, `beta_1 L = 1.8751040687119613`; with `E_1 = 1.4e11`, `rho = 1600`, `h = 0.1`,
`f_EB = (beta_1 L)^2 sqrt(E_1 I / (rho A L^4)) / (2 pi)` = 9.444181 Hz at `L = 4` and 37.776724 Hz at `L = 2`, the values
of ADR 0457 arithmetic 1 and of the test (`f_eb`, line 255). The Timoshenko values 9.415729 Hz and 37.327353 Hz are ADR
0457's arithmetic 1 (first principles, the shooting of the Timoshenko system written out there), taken from the
repository and not recomputed. No other arithmetic beyond the margins below.

## Design

No design of its own. The design is ADR 0457 D1 to D8; the code is the library on main and the test files on main, none
changed. No new test is written: every clause of the acceptance has a test on main (the table below gives the
assertion of each). The only file under `crates/` this work adds is the committed mutation patch.

### The tests of the run

- T-C1 `c1_n1_orthotropic_cantilever_frequencies` (`sa_ortho_modal.rs` line 262): C1, C1b, C1c, N1.
- T-C2 `c2_n3_isotropic_constants` (line 303): C2, C2p, C2t, C2tp, N3.
- T-Q1 `q1_z1_per_point_stiffness` (line 386): Q1, Z1, Q1t, Z1t.
- T-P1 `p1_n2_tabulated_temperature` (line 417): P1, P1t, N2.
- T-T1 `t1_t3_transformation_against_elimination` (line 449): T1, T3.
- T-R1 `r1_r2_paths_after_f542` (`sa_ortho_rotating.rs` line 1021): R1.
- T-R3 `r3_paths_not_opened_after_f544` (`sa_ortho_rotating.rs` line 1287): R3.
- T-B1 `b1_default_paths_bits` (`sa_ortho_modal_default_bits.rs` line 207): B1.

Each row prints its number and `met` or `MISSED` (`Checks::at_most`, `above`, `below`, `holds`, `sa_ortho_modal.rs`
lines 36 to 71) before the test's one assertion (`Checks::finish`, line 72), so a miss of one row does not hide the
others of its test. The two ignored records of `sa_ortho_modal.rs` (lines 533, 621) are not run (rule 2).

## Checks

The registered run is, once each, in the worktree with `CARGO_TARGET_DIR` set to the scratch folder's `target`:

1. `cargo test -p rcfd-fem --release --test sa_ortho_modal --test sa_ortho_modal_default_bits --test sa_ortho_default_bits --test sa_ortho --test sa_mat_table --test sa_scaffold --test sa_scaffold_bits -- --test-threads=1 --nocapture`
2. `cargo test -p rcfd-fem --release --test sa_ortho_rotating -- r1_r2_paths_after_f542 r3_paths_not_opened_after_f544 --test-threads=1 --nocapture`
3. `cargo test -p rcfd-fem --release --lib` (B2)
4. `cargo test -p rcfd-api --release --test baseline_hashes` (B3)

Every limit is ADR 0457's, unchanged. Estimates are ADR 0457's measured numbers of its registered run (largest over the
rows of the check; for a lower bound the smallest); margins are limit over estimate, or for a lower bound estimate over
limit. The line is that of the call that records the row.

| Id | Clause | Check (test, line) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| C1 | a2, b1 | cantilever `L/h = 40`, modes 1 and 2 against `f_EB = 9.444181` Hz (T-C1, line 268) | `<= 0.01` | the acceptance of F-537 (1 percent) | `2.666e-3` | 3.75 | code verification |
| C1b | a2, b1 | the same against Timoshenko 9.415729 Hz (T-C1, line 273) | `<= 3e-3` | ADR 0457 C1b (its b1 estimate) | `3.48e-4` | 8.6 | code verification |
| C1c | a2, b1 | cantilever `L/h = 20`, modes 1 and 2 against Timoshenko 37.327353 Hz (T-C1, line 283); against `f_EB` recorded without a limit (line 288) | `<= 5e-3` | ADR 0457 C1c | `1.28e-3` | 3.9 | code verification |
| C2 | a3 | block, modal, `ISO_O` with axes I and rotated against `ISO` (T-C2, line 319) | `<= 1e-12` | the acceptance of F-537 | `4.0e-14` | 25 | code verification |
| C2p | a3, a1 | block, pre-stressed modes, both axes (T-C2, line 324) | `<= 1e-12` | the acceptance of F-537 | `5.9e-14` | 17 | code verification |
| C2t | a3, a1 | transformation block, modal, both axes (T-C2, line 333) | `<= 1e-12` | the acceptance of F-537 | `9.0e-15` | 111 | code verification |
| C2tp | a3, a1 | transformation block, pre-stressed, both axes (T-C2, line 338) | `<= 1e-12` | the acceptance of F-537 | `1.4e-14` | 71 | code verification |
| Q1 | a1 | block, `TAB` and `CYL`: inverse-iteration identity of D8, modes 1 to 3 (T-Q1, line 393) | `<= 1e-9` | ADR 0457 Q1; tolerance table, "Same discrete problem by two routes" | `1.3e-15` | 7.7e5 | code verification |
| Q1t | a1 | the same on the transformation block (T-Q1, line 403) | `<= 1e-9` | ADR 0457 Q1t; tolerance table, "Same discrete problem by two routes" | `1.3e-15` | 7.7e5 | code verification |
| Z1 | a1 | block, `TAB` and `CYL`: zero pre-stress has the bits of the modal analysis (T-Q1, line 395) | `==` (bits) | ADR 0457 Z1 (ADR 0390 D4) | `==` | 1 | code verification |
| Z1t | a1 | the same on the transformation block, max relative eigenvalue difference (T-Q1, line 405) | `<= 1e-12` | ADR 0457 Z1t; tolerance table, "Same discrete problem by two routes" | 0 | unbounded | code verification |
| P1 | a1, b2 | block, `TAB_U` at 443 K, modal and pre-stressed, against `ISO` at `E(443)` (T-P1, lines 427, 430) | `<= 1e-12` | ADR 0457 P1 | 0 | unbounded | code verification |
| P1t | a1, b2 | transformation block, `TAB_U`, pre-stressed, against `ISO` at `E(443)` (T-P1, line 435) | `<= 1e-12` | ADR 0457 P1t | 0 | unbounded | code verification |
| T1 | a1 | `ORTHO` rotated axes: modal with root `u_z` by linear constraints against elimination (T-T1, line 458) | `<= 1e-10` | ADR 0457 T1; tolerance table, "Same discrete problem by two routes" | 0 | unbounded | code verification |
| T3 | a1 | the same two models, static solve (T-T1, line 470) | `<= 1e-10` | ADR 0457 T3; tolerance table, "Same discrete problem by two routes" | 0 | unbounded | code verification |
| R1 | a1, a4 | `r1_r2_paths_after_f542`, both variants: E1, E2, E3, E8, E9, E10 solve (line 1072; E6, E7 of F-542 in the same rows); E4, E5 refused naming the variant, `"material 0, element set 'all'"` and `FOLLOW_UP` (line 1086); R2 Shell4 static refused (line 1099) | every row as stated | ADR 0457 R1 (D6), as continued by ADR 0459 | as stated (20 of 20 rows in ADR 0457) | 1 | code verification |
| R3 | a4 | `r3_paths_not_opened_after_f544`: both variants refused by `stiffness`, `geometric_stiffness`, `nonlinear::solve`, `damped_modes` (and `DirectHarmonic::new`) (line 1312); Shell4 modal refused (line 1351); a block with `ORTHO` `Fixed` axes and a cyclic constraint refused by `modal_analysis_with` with D3's location (line 1385); `TAB` without a field refused by `modal_analysis`, key `temperature` (line 1435); the rows of F-542 and F-544 in the same test as they state | every row as stated | ADR 0457 R3, as continued by ADR 0459 and ADR 0462 | as stated (17 of 17 rows in ADR 0457) | 1 | code verification |
| B1 | a5 | `b1_default_paths_bits`: 17 digests of main dab660ed (line 214, 222) | 0 digests differ | the acceptance of F-537; tolerance table, "Bit-identity of default output" | 0 | 1 | unchanged default output |
| B2 | a5 | existing tests unedited and passing: `sa_ortho_default_bits`, `sa_ortho`, `sa_mat_table`, `sa_scaffold`, `sa_scaffold_bits` (their ignored records not run), `rcfd-fem --lib` | pass | rule 3; ADR 0457 B1 | pass | 1 | unchanged default output |
| B3 | a5 | `cargo test -p rcfd-api --release --test baseline_hashes` | pass | rule 3; tolerance table, "Bit-identity of default output" | pass | 1 | unchanged default output |
| B4 | a5 | `git diff 519cfb3c --stat -- crates` lists only `crates/rcfd-fem/tests/sa_ortho_modal.mutation.patch` | as stated | rule 3 | as stated | 1 | unchanged default output |

Clause a0 is this table. No row is of kind validation: the item claims no agreement with a measured case (the beam values
are a closed form and a derived Timoshenko value).

Beside these, by rule 7: `python scripts/fmt_check.py rcfd-fem` and `cargo clippy -p rcfd-fem --release --all-targets --
-D warnings` (the crate whose `tests/` gets the patch file; no source of it changes), `cargo test -p rcfd-cli --release
--test docs_site` (this ADR is under `docs/`), `python scripts/roadmap_proposals.py check` on the proposal file, and
`python scripts/process_report.py --check`. Each is made once; an output already shown is not made again.

## Negative controls and planned mutations

Controls, ADR 0457's, each must show the difference it names:

| Id | Set-up (test, line) | Limit | Source | Estimate | Margin |
|---|---|---|---|---|---|
| N1 | C1 with the axes turned 90 degrees about z: `f_1/f_EB` (T-C1, line 296) | `< 0.5` | ADR 0457 N1 | `0.3161` | 1.58 |
| N2 | P1 pre-stressed against `ISO` at `E(T_ref = 293)` (T-P1, line 442) | `> 1e-3` | ADR 0457 N2 | `4.01e-2` | 40 |
| N3 | C2 (axes I) with `G_12` times `(1 + 1e-6)` (T-C2, line 348) | `> 1e-9` | ADR 0457 N3 | `3.05e-7` | 305 |

The mutations are ADR 0457's, written now against the sources on main (line numbers of 519cfb3c). The catchers are the
rows of ADR 0457's plan together with those its Addendum 1 found; ADR 0457's diagnosis that `Fixed` axes give the same
matrix under an element-constant `D` (so C2t, C2p cannot see Mu2, Mu3) is taken, and those rows are not named for them.
"Caught" means the row prints `MISSED` or its test fails at the model's solve (an `unwrap` of a refusal).

| Id | Mutation (site) | Must be caught by (at least one) |
|---|---|---|
| Mu1 | `modal_analysis_with` with the element-constant `D`: `modal.rs` line 229 `stiffness_with_materials(model, options.threads)` -> `crate::assemble::assemble_stiffness(model, options.threads, None)` (made `pub(crate)` for the mutant) | Q1, P1, R1 (E3) |
| Mu2 | `modal_analysis_mpc` with the element-constant `D`: `mpc.rs` line 1778 the same replacement | Q1t, R1 (E10) |
| Mu3 | pre-stressed modes (elimination) with the element-constant `D`: `geometric.rs` line 373 `point_stiffness(..)` -> `crate::assemble::assemble_stiffness(.., None)` | P1, Z1, R1 (E8) |
| Mu4 | the pre-stressed transformation without the supports: `geometric.rs` line 447 removed | Z1t, C2tp, P1t |
| Mu5 | the geometric stiffness left out for the variants: at `geometric.rs` lines 373 and 448 `K` alone in place of `K + K_sigma` when `mat_ortho::uses_point_materials(model)` | C2p, C2tp, P1, P1t |
| Mu6 | D3's cyclic refusal removed on the transformation: `mpc.rs` line 1365 `check_cyclic_axes(model)?;` removed | R3 (cyclic row) |
| Mu7 | not applicable: the code on main (`buckling.rs` line 167) is the mutant (F-542); declared before the run, not run, not counted | none |
| Mu8 (committed, rule 16) | the point temperature of the per-point stiffness replaced by the reference: in `mat_ortho::element_stiffness` (`mat_ortho.rs` line 345) the point context taken again at `points.reference()` | P1, P1t |

Mu8 is committed as `crates/rcfd-fem/tests/sa_ortho_modal.mutation.patch` (made with `git diff`), first line
`# expect-fail: cargo test --release -p rcfd-fem --target-dir target/mutation --test sa_ortho_modal p1_n2_tabulated_temperature`.
It is chosen because it is the one mutation of ADR 0457 that only the temperature checks of clause b2 can see (Q1 cannot:
the static solve shares the per-point stiffness).

The mutations are applied by a script, one at a time, to a single `git archive` copy of the branch head (after the patch
commit) in the scratch folder, the source restored before the next, all built in the copy's `target/mutation`. For each,
run 1's `sa_ortho_modal` and run 2 are made once in the copy with `--no-fail-fast -- --test-threads=1 --nocapture`, and
the rows that print `MISSED` or the tests that fail are recorded. Mu8 is applied in the copy by `git apply` of the
committed patch and its first line's command run there. Separately, every committed `crates/*/tests/*.mutation.patch` is
checked to still apply to the branch head (`git apply --check`).

## Size

Size (agent): done; 0; 0; 0; 140000

(Expected done: the library and the test files carry ADR 0457's run, which met every row, and the only mutation it did
not catch no longer exists. No further registration. No heavy run: ordinary release tests; the mutation builds rebuild
`rcfd-fem` in one copy, seven times. No question for the maintainer expected. Bytes to read: the brief, the rules, ADR
0457, the test files and the source sites.)

## Decision rule

- **done** for F-537: every row C1 to B4 holds in its registered run and N1 to N3 as expected, with no amendment of this
  registration; the defaults are bit-identical (B1 to B4); and each of Mu1 to Mu6 and Mu8 is caught by at least one of
  the rows it must be caught by (Mu7 not applicable, as declared above).
- **partial**: otherwise: a row or control missed (recorded as a miss with its number and its cause; by rule 2 held as a
  `*_known_miss` record with its limit intact, which needs an amendment, and the item stays partial), a row met only after
  an amendment, a row not run, or a mutation not caught by a row it must be caught by.
- **todo**: the test files could not be run.

## What is not covered

- What ADR 0457 lists under "Limits (what is not covered)", less what F-542 (ADR 0459) and F-544 (ADR 0462) have since
  opened (buckling, the transient integrator, the rotating part, and cyclic constraints with cylindrical axes about their
  axis). Those rows in T-R1 and T-R3 are recorded, not claimed for F-537.
- The two ignored records of `sa_ortho_modal.rs` and the ignored records of the other named files are not run (rule 2).

## Addendum 1: results (2026-11-30)

Commits: the registration db2c29bd (alone); the committed mutation Mu8, 4cbb049e (the patch file only); this addendum
with the proposal file. No library or test file changed, and nothing was amended. The registered runs, each made once at
4cbb049e, release profile, `CARGO_TARGET_DIR` in the scratch folder (logs `run1.log` to `run4.log` there): run 1
`sa_ortho_modal` 5 passed, 2 ignored (ADR 0457's records, not run); `sa_ortho_modal_default_bits` 1 passed;
`sa_ortho_default_bits` 1 passed; `sa_ortho` 7 passed, 1 ignored; `sa_mat_table` 4 passed; `sa_scaffold` 9 passed, 32
ignored; `sa_scaffold_bits` 2 passed; run 2 `sa_ortho_rotating` 2 passed, 9 filtered out; run 3 `rcfd-fem --lib` 17
passed, 1 ignored; run 4 `baseline_hashes` 3 passed, 1 ignored (its own, unchanged). Every number below is the one the
run printed; each equals ADR 0457's Addendum 1 to its printed digits.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| C1 | `<= 0.01` | `2.6655e-3`, modes 1 and 2 (`f = 9.4190072` Hz) | yes |
| C1b | `<= 3e-3` | `3.4816e-4`, both | yes |
| C1c | `<= 5e-3` | `1.2770e-3`, both (`f = 37.375019` Hz); against `f_EB` `-1.0634e-2` (recorded) | yes |
| C2 | `<= 1e-12` | axes I `3.1863e-14`; rotated `3.9524e-14` | yes |
| C2p | `<= 1e-12` | `3.7970e-14`; `5.9064e-14` | yes |
| C2t | `<= 1e-12` | `1.7764e-15`; `8.9928e-15` | yes |
| C2tp | `<= 1e-12` | `1.9984e-15`; `1.3767e-14` | yes |
| Q1 | `<= 1e-9` | `TAB` `6.6613e-16`; `CYL` `1.3323e-15` | yes |
| Q1t | `<= 1e-9` | `TAB` `5.5511e-16`; `CYL` `1.3323e-15` | yes |
| Z1 | `==` (bits) | bit-equal, `TAB` and `CYL` | yes |
| Z1t | `<= 1e-12` | 0, both | yes |
| P1 | `<= 1e-12` | modal 0; pre-stressed 0 | yes |
| P1t | `<= 1e-12` | 0 | yes |
| T1 | `<= 1e-10` | 0 | yes |
| T3 | `<= 1e-10` | 0 | yes |
| R1 | every row as stated | 21 of 21 rows met (E1, E2, E3, E6, E7, E8, E9, E10 solve and E4, E5 refused for both variants; R2) | yes |
| R3 | every row as stated | 31 of 31 rows met (the refusals of clause a4, the Shell4 modal, D3's cyclic row, `TAB` without a field; the rows of F-542 and F-544) | yes |
| B1 | 0 digests differ | 0 of 17 differ | yes |
| B2 | pass | the five files and `--lib` pass, as above | yes |
| B3 | pass | 3 passed, 1 ignored | yes |
| B4 | as stated | `git diff 519cfb3c --stat -- crates`: the patch file only (16 lines) | yes |
| N1 | `< 0.5` | `0.3161` | as expected |
| N2 | `> 1e-3` | `4.0091e-2` | as expected |
| N3 | `> 1e-9` | `3.0538e-7` | as expected |

`python scripts/fmt_check.py rcfd-fem`: 385 target files in 10 batches, exit 0. `cargo clippy -p rcfd-fem --release
--all-targets -- -D warnings`: clean. All 96 committed `crates/*/tests/*.mutation.patch` files apply to 4cbb049e (`git
apply --check`).

**Mutations** (one `git archive` copy of 4cbb049e, `mutate.py`, target `target/mutation` in the copy, two `Compiling
rcfd-fem` lines per mutation in each log, the source restored after each; logs `mut_Mu*.log` in the scratch folder; each
run once with `--no-fail-fast`):

| Id | Must be caught by | Caught by | As registered |
| --- | --- | --- | --- |
| Mu1 modal, element-constant `D` | Q1, P1, R1 (E3) | Q1 and P1 (the `TAB` model refused by the element-constant matrix at the solve, lines 391, 425), R1 Tabulated E3 | yes |
| Mu2 `modal_analysis_mpc`, element-constant `D` | Q1t, R1 (E10) | Q1t (refused at line 401), R1 Tabulated E10 | yes |
| Mu3 pre-stressed (elimination), element-constant `D` | P1, Z1, R1 (E8) | Z1 (refused at line 394), P1 (line 428), R1 Tabulated E8 | yes |
| Mu4 pre-stressed transformation without the supports | Z1t, C2tp, P1t | Z1t (`0.418` `TAB`, `0.730` `CYL`); C2tp and P1t not (see below) | yes |
| Mu5 the geometric stiffness left out for the variants | C2p, C2tp, P1, P1t | C2p (`3.35e-2`), C2tp (`1.42e-2`), P1 (`3.79e-2`), P1t (`1.51e-2`) | yes |
| Mu6 D3's cyclic refusal removed | R3 (cyclic row) | R3 cyclic row: the model reaches the transformation and is refused for its geometry (key `cyclic`) instead of by name | yes |
| Mu7 | not applicable (declared) | not run | not counted |
| Mu8 the point temperature at the reference | P1, P1t | P1 (`4.18e-2` modal, `4.18e-2` pre-stressed), P1t (`4.18e-2`), N2 (0); and the committed patch's own command in the copy (exit 101) | yes |

Mu4 was written as the removal of the call for every model, so C2tp and P1t, which compare the variant with its isotropic
twin on the same mutated path, see the same change on both sides; ADR 0457's run found them catching, and the
registration asks for at least one of the three. Z1t, which compares with the modal analysis on the unmutated path,
caught it.

**Deviations.** None: no amendment, no limit changed, no test edited, ignored or run again. `cargo test -p rcfd-cli
--release --test docs_site`, `python scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check` are
run after this addendum is committed, and their results are in the report to the lead (an ADR is not edited after its
commit).

What was not run: the ignored records of the named files (rule 2, as registered); Mu7 (as declared).

Size (actual): done; 0; 0; 0; 150000

**Decision by the registered rule: done.** Every row C1 to B4 holds in its one registered run and N1 to N3 as expected,
with no amendment of this registration; the defaults are bit-identical (B1 17 of 17 digests, B2, `baseline_hashes`, B4);
each of Mu1 to Mu6 and Mu8 is caught by a row it had to be caught by, and Mu7, the equivalent mutant of ADR 0457, is the
code on main since F-542. F-537's acceptance is met clause by clause: the first bending pair of the orthotropic Hex20
cantilever is `2.67e-3` from the beam value with `E1` (limit 1 percent), isotropic constants in an orthotropic material
give the isotropic frequencies within `5.9e-14` (limit `1e-12`), the paths not opened refuse both variants by name, and
the defaults are bit-identical.

### Open questions for the maintainer

None. No question of scope came up: the paths ADR 0457 left closed and that F-542 and F-544 have since opened are theirs.

## For the lead: roadmap entries

> Proposed status: done.

> ADR 0879, 2026-11-30, done: ADR 0457's checks run again on main as registered, with Mu7 declared before the run as gone (buckling's entry check is the mutant since F-542), no amendment and no change of library or test; the orthotropic Hex20 cantilever's first bending pair 2.67e-3 below Euler-Bernoulli with E1 (limit 1 percent; 3.5e-4 against Timoshenko), isotropic constants in an orthotropic material within 5.9e-14 of the isotropic frequencies (limit 1e-12, modal and pre-stressed, both paths), the inverse-iteration identity 1.3e-15, the paths not opened refused by name, the defaults bit-identical (17 digests, baseline_hashes pass), seven of seven mutations caught (Mu8 committed as a patch).
