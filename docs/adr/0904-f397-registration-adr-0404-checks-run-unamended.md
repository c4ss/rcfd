# ADR 0904: F-397 registration: ADR 0404's checks of the total Lagrangian solids and the Newton driver, run as registered with no amendment

Status: **REGISTERED 2026-11-30, written before any code of F-397 under this registration and before any run of its
checks.** Before this text nothing of this registration was written, compiled or run: the files under "What was read"
were read, and the estimates below are the measured numbers of ADR 0404's addendum (its run 2, on the corrected strain
now on main) and of ADR 0406's addendum, not measured again. Results go in the addenda at the end; nothing above them is
changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f397-total-lagrangian-newton-unamended.md` ([the brief](briefs/f397-total-lagrangian-newton-unamended.md))
and follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch
`f397-total-lagrangian-newton-unamended`, at the brief's commit 874569a4 (equal to `origin/main` when this was written).
Scratch folder `E:/projects/cfd/w49i-work/f397-total-lagrangian-newton-unamended-scratch`. This is a further registration
of roadmap item F-397; its parent is
[ADR 0404](0404-f397-registration-geometric-nonlinearity-total-lagrangian-newton.md), whose checks it runs again. The
roll-back check is that of [ADR 0406](0406-f497-registration-nonlinear-rollback-of-a-failed-attempt.md) (F-497, done).
The form follows [ADR 0897](0897-f687-registration-adr-0626-checks-run-unamended.md).

## The item and the lead's decision

The acceptance of F-397 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. The tangent agrees with central differences of the internal force within 1e-6 relative on distorted elements at displacements of 20 percent of the element size (registered seed). A rigid rotation by 90 degrees with a translation gives an internal force below 1e-10 E L^2. Uniform stretch lambda = 1.2 of a bar with nu = 0: nominal stress E lambda (lambda^2 - 1)/2 within 1e-9; under load control the last three residuals of each step show an order >= 1.8. A load factor of 1e-6 reproduces the linear solution within 1e-5 relative. Elastica: a cantilever of slenderness 50, nu = 0, with tip force P L^2/(E I) = 1 and 2 has the tip deflection and shortening within 2 percent of the elliptic-integral solution (recomputed in the registration by integrating the elastica equation; recalled 0.302 L, 0.056 L and 0.494 L, 0.161 L). An element inverted during the iteration and a step that does not converge after the registered halvings are errors with the element or the step.

Its gap: "The linear-limit clause (load factor 1e-6) missed in its registered run and was met only after amendment 1
(2e-7). A missing roll-back of a failed attempt is not caught by any registered check. The maintainer has to decide
whether A5 counts as met after the amendment (ADR 0404 question 1)."

The lead's decision of 2026-11-29 (in the brief): ADR 0404's checks are run again on main, with A5 registered from the
start on amendment 1's footing with its limit unchanged, and the roll-back mutation given a registered catcher from the
start (an existing check on main if one tells it apart), with no amendment, on the maintainer's standing instruction of
2026-11-26 (go with the recommended option always). Scope ADR 0404 names as not covered is not this work's.

**Reading of "A5 at amendment 1's load factor (2e-7)"**, taken on the maintainer's standing instruction of 2026-11-11
(take the recommendation): ADR 0404 amendment 1 did not change the load factor; it changed the strain evaluation (D1',
`E = (H + H^T + H^T H) / 2`), and `2.0e-7` is the deviation its corrected run measured. The acceptance fixes the load
factor at `1e-6`. So A5 is registered here on the test of amendment 1, `a5_linear_limit_corrected`, which runs the code of
D1' (on main since 12e0ed0c, `green_lagrange` in `crates/rcfd-fem/src/nonlinear.rs` line 120), at the load factor
`s = 1e-6` and the limit `1e-5` of ADR 0404, both unchanged. A load factor of `2e-7` would not be the acceptance's.

ADR 0404's clauses are kept as it numbered them: a1 tangent against central differences, a2 rigid rotation with
translation, a3 nominal stress of the uniform stretch, a4 the order of the last three residuals under load control, a5 the
linear limit, a6 the elastica (two loads, two quantities), a7 inversion and non-convergence as located errors. Its readings
of each clause (its section "What F-397 asks") are taken unchanged.

## What was read

AGENTS.md; the rules (version 6, in full); the brief (in full); ADR 0404 in full (clauses and readings, D1 to D8,
arithmetic 1 to 7, the checks A, C, N, M, S, the decision rule, amendment 1, Addendum 1 and its questions); ADR 0406
(head, D1, the mutation table, the results and the roadmap note); ADR 0897 in full, for the form. On main (874569a4):
`crates/rcfd-fem/tests/si_nonlinear.rs` (789 lines, in full; last changed by 6f53b6e5, ADR 0417);
`crates/rcfd-fem/tests/si_nonlinear_rollback.rs` (223 lines, in full; last changed by 3a72d26c, ADR 0406); the head of
`si_scaffold.rs`'s ignored record `x2_entry_points_refuse_by_default_after_geometric_landed` (line 909). In
`crates/rcfd-fem/src/nonlinear.rs` (3975 lines; changed since ADR 0404 by later items up to a07b039b, F-847): lines 100 to
130 (`green_lagrange`), 215 to 300 (the element evaluation: the inversion test, `b_nonlinear`, the geometric part), 425 to
445 (the F-bar inversion test), 1840 to 2120 (`Problem`, `attempt`, `iterate`: the start from `u_c`, the convergence and
non-convergence returns, the prescribed increment), 2925 to 3110 (`solve`: the load-step loop, the roll-back and the
halving), 3745 to 3775 (the creep loop's halving). ADR 0404's mutation script `w49i-work/f397-scratch/mutate.py` and
`runmut.sh`, and ADR 0406's `w49i-work/f497-scratch/mutate.py` (the texts of M1 to M7 and M7b). `verify_patch` of
`scripts/push_main.py`; the tolerance table [tolerances.md](../process/tolerances.md); the list of committed
`*.mutation.patch` files (116; none beside `si_nonlinear.rs` or `si_nonlinear_rollback.rs`); the roadmap entry of F-397 and
the items that name it (by a script).

Every mutation site of ADR 0404's `mutate.py` was looked for on main: M1 (`*v += g;`, line 282), M2 (`let b =
b_nonlinear(grad, &f);`, line 247), M3 (the `H^T H` term, line 121) and M6 (the prescribed increment, line 2060) are found
once each with their old text. M4 (`if halvings == options.max_halvings {`) and M5 (the `det F` test) occur twice each
(lines 3037 and 3763; 224 and 436); they are taken here at the static driver's loop (line 3037, by its two-line context
with `let at = format!(`) and at the element evaluation of the full formulation (line 224, by its context with the
multi-line `reason: format!(`), the sites ADR 0404 mutated. M7's old text (a field added to `Problem`) no longer fits: the
struct is now built in several places. M7 is therefore written anew with the same effect, by a thread-local cell (below).

No arithmetic was done for this registration beyond the margins of the check table. No reference value is new: the
elastica reference is ADR 0404 arithmetic 1, integrated again inside the test (C8); every other reference is a closed form
computed inside the test file.

## What main holds of ADR 0404's checks

All in `si_nonlinear.rs` unless named otherwise; the line is that of the call that records the row.

- **A1, C1, C2, N2** (a1): `a1_c1_c2_n2_tangent_against_central_differences` (line 173): A1 line 226, C1 line 237, C2
  line 200, N2 line 249.
- **A2, N1, C4** (a2): `a2_n1_c4_rigid_rotation_and_entry_points_after_beam_landed` (line 323, the copy of ADR 0417 that
  keeps every row of ADR 0404 but the Beam2 refusal's package name): A2 lines 341 and 370, N1 line 347, C4 lines 352 and
  360. The registered test of ADR 0404, `a2_n1_c4_rigid_rotation_and_entry_points` (line 270), is an ignored record of
  ADR 0417 and is not run.
- **A3, A4, C7** (a3, a4): `a3_a4_c7_uniform_stretch` (line 426): A3 lines 446 and 464, A4 lines 472 and 473, C7 line
  454.
- **A5** (a5): `a5_linear_limit_corrected` (line 582): lines 591 and 598, registered here from the start. Its record
  `a5_linear_limit_known_miss` (line 560) is not run.
- **A6, C8, N3** (a6): `a6_c8_n3_elastica` (line 603): A6 lines 628 and 633, C8 line 609, N3 line 643.
- **A7, C3** (a7): `a7_c3_inversion_halving_and_non_convergence` (line 655): A7 lines 678 and 684, C3 lines 689 and
  696.
- **C5, C6**: `c5_c6_refusals_and_threads` (line 723): C5 lines 729, 738, 745, 759; C6 lines 768 and 777.
- **R1 to R4, RN1, RN2** (the roll-back, catcher of M7): `si_nonlinear_rollback.rs`, `r1_to_r4_n1_n2_corrected` (line
  136): R1 line 149, R2 line 157, R3 line 189, R4 line 199, RN1 (its N1) line 211, RN2 (its N2) line 216. Its record
  `r1_to_r4_n1_n2_rollback_of_a_failed_attempt` (ADR 0406's defective R3) is not run.
- **The record of D3**: `si_scaffold.rs`, `x2_entry_points_refuse_by_default_after_geometric_landed` (line 909), ignored
  by ADR 0404 D3; the file is run (T-2), the record is not.

No new test is written: every clause has its test on main, and the roll-back has its existing catcher (R1 to R4).

## Design

No design of its own. The design is ADR 0404 D1 to D8 with amendment 1's D1', and ADR 0406 D1; the code is the library
on main and the test files on main, none changed. The only file added under `crates/` is the committed mutation patch.

## Checks

The registered runs, each once, in the worktree with `CARGO_TARGET_DIR` set to the scratch folder's `target` and
`CARGO_BUILD_JOBS=8`, at the commit that adds the mutation patch, by one script:

1. T-1: `cargo test -p rcfd-fem --release --test si_nonlinear --test si_nonlinear_rollback -- --nocapture
   --test-threads=1` (the seven tests of `si_nonlinear.rs` and the one of `si_nonlinear_rollback.rs` that are not ignored).
2. T-2: `cargo test -p rcfd-fem --release --test si_scaffold -- --test-threads=1` (the file with ADR 0404 D3's record).
3. L: `cargo test -p rcfd-fem --release --lib`; G1: `cargo test -p rcfd-api --release --test baseline_hashes`.

Every limit is ADR 0404's (or ADR 0406's for R1 to R4), unchanged; estimates are their measured numbers (ADR 0404 run 2,
ADR 0406 Addendum 1); margins are limit over estimate (for a lower limit, estimate over limit), "exact" where the row is
exact. Kinds by rule 14. Element kinds in the order Tet4 / Hex8 / Tet10 / Hex20; states 1 (no rotation) and 2 (with the
rotation by 90 degrees) of ADR 0404 D8.

| Id | Clause | Check (line) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| A1 | a1 | line 226: `max abs(K_fd - K_T) / max abs(K_T)`, four kinds, states 1 and 2 | each `<= 1e-6` | the acceptance ("within 1e-6 relative"); ADR 0404 A1 | `<= 7.6e-11` | `>= 1.3e4` | code verification |
| A2 | a2 | lines 341, 370: `max abs(f_int) / (E l^2)`, four distorted elements and the Hex8 box | each `<= 1e-10` | the acceptance ("below 1e-10 E L^2"); ADR 0404 A2 | `<= 2.0e-16` | `>= 5.0e5` | code verification |
| A3 disp. | a3 | line 446: four bars, displacement control, `abs(P / P_exact - 1)` | each `<= 1e-9` | the acceptance ("within 1e-9"); ADR 0404 A3 | `<= 3.3e-16` | `>= 3.0e6` | code verification |
| A3 load | a3 | line 464: four bars, load control, `abs(lambda / 1.2 - 1)` | each `<= 1e-9` | as A3 disp. | `2.2e-16` | `4.5e6` | code verification |
| A4 | a4 | lines 472, 473: four bars, load control in two steps, the order of the last three residuals above `1e-12`, each step | each `>= 1.8`, three residuals above `1e-12` | the acceptance ("order >= 1.8"); ADR 0404 A4 | 2.078 / 2.018 | 1.15 / 1.12 | code verification |
| A5 | a5 | lines 591, 598: `max abs(u_nl / s - u_lin) / max abs(u_lin)`, `s = 1e-6`, one step, cantilever (`alpha = 1`) and Tet10 block | each `<= 1e-5` | the acceptance ("within 1e-5 relative"); ADR 0404 A5 | `2.0e-7`; `2.5e-9` | 50; 4.0e3 | code verification |
| A6 | a6 | lines 628, 633: `alpha = 1, 2`, `abs(v / v_ref - 1)`, `abs(d / d_ref - 1)` | each `<= 0.02` | the acceptance ("within 2 percent"); ADR 0404 A6 | `2.4e-4`, `4.8e-4`; `3.0e-4`, `5.8e-4` | 83, 42; 67, 34 | solution verification |
| A7 inv. | a7 | line 678: `Err(FemError::Element { element: 1, source })`, `source` an `InvalidValue` with key `"deformation gradient"` naming `"load step 1 of 1"` | as stated | the acceptance; ADR 0404 A7 | as stated | exact | code verification |
| A7 conv. | a7 | line 684: `max_iterations = 1`: `Err(FemError::Solver { solver: "newton", reason })` naming `"load step 1 of 1"` and `"5 halvings"` | as stated | as A7 inv. | as stated | exact | code verification |
| C1 | a1 | line 237: `max abs(K_T - K_T^T) / max abs(K_T)` | each `<= 1e-13` | ADR 0404 C1; tolerance table, "Same discrete problem by two routes" (rounding only) | `<= 1.9e-16` | `>= 5.3e2` | code verification |
| C2 | a1 | line 200: `max abs(K_T(0) - K) / max abs(K)` | each `<= 1e-14` | ADR 0404 C2 | 0 | exact | code verification |
| C3 | a7 | lines 689, 696: one step with `max_iterations = 4`: halvings `== 1`; `max abs(u - u_2steps) / max abs(u_2steps)` | `== 1`; `<= 1e-12` | ADR 0404 C3 | 1; 0 | exact; exact | code verification |
| C4 | a2 | lines 352, 360: the trait entry points equal the module functions bit for bit (four kinds); Beam2 refuses naming `beam::SOLID_ROUTINES` | bitwise; as stated | ADR 0404 C4 (ADR 0417's Beam2 row); tolerance table, "Bit-identity of default output" | bitwise | exact | code verification |
| C5 | a7 | lines 729, 738, 745, 759: refusals (linear constraint, temperature load, `steps = 0`, a state of the wrong length) | as stated | ADR 0404 C5 | as stated | exact | code verification |
| C6 | a4 | lines 768, 777: Tet10 block, threads 1 and 4: displacements and tangent | bitwise | ADR 0404 C6; tolerance table, "Bit-identity of default output" | bitwise | exact | code verification |
| C7 | a3 | line 454: four bars, `max abs(u_y), abs(u_z)` over the nodes `/ L` | each `<= 1e-12` | ADR 0404 C7 | `<= 2.3e-17` | `>= 4.3e4` | code verification |
| C8 | a6 | line 609: the elastica integrated in the test against ADR 0404 arithmetic 1 | each `<= 1e-6` | ADR 0404 C8 | `3.8e-9`, `8.3e-10` | 2.6e2, 1.2e3 | code verification |
| R1 | a7 (roll-back) | `si_nonlinear_rollback.rs` line 149: one-halving solve against the two-step solve, displacement entries differing in bits | `== 0` | ADR 0406 R1 (F-497's acceptance, "bit for bit") | 0 | exact | code verification |
| R2 | a7 (roll-back) | line 157: reaction entries differing in bits | `== 0` | ADR 0406 R2 | 0 | exact | code verification |
| R3 | a7 (roll-back) | line 189: two records each, halvings 1, step numbers, load factors, residual and energy histories bitwise | as stated | ADR 0406 R3 as its amendment 1 corrected the test | as stated | exact | code verification |
| R4 | a7 (roll-back) | line 199: iteration counts equal, states equal | as stated | ADR 0406 R4 | as stated | exact | code verification |
| D1 | defaults | T-2: `si_scaffold.rs` passes (its ignored records not run) | pass | rule 3; ADR 0404 S1 (the file of its D3) | pass | 1 | unchanged default output |
| L | defaults | `cargo test -p rcfd-fem --release --lib` | passes | rule 7 | passes | 1 | unchanged default output |
| G1 | defaults | `cargo test -p rcfd-api --release --test baseline_hashes`, the file unchanged | passes | rule 3; the brief | passes | 1 | unchanged default output |
| S1 | defaults | `git diff 874569a4 --stat -- crates` at the end lists only `crates/rcfd-fem/tests/si_nonlinear_rollback.mutation.patch` | as stated | rule 3 | as stated | 1 | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case (the elastica is a solution of the
model equation, integrated in the test).

Beside these, by rule 7: `python scripts/fmt_check.py rcfd-fem` and `cargo clippy -p rcfd-fem --release --all-targets --
-D warnings` (the crate whose `tests/` gets the patch file; no source of it changes), `cargo test -p rcfd-cli --release
--test docs_site`, `python scripts/roadmap_proposals.py check` on the proposal file, and `python scripts/process_report.py
--check`. Each is made once; an output already shown is not made again. ADR 0404 S2 (`cargo check -p rcfd-post --tests`)
is not run: it checked that a library change still builds downstream, and no library line changes here. ADR 0404 S1, the
whole `rcfd-fem` suite, is not run (rule 7: the lead's push script and the full run do that); D1 and T-1 run the files of
F-397.

## Negative controls and planned mutations

Controls, ADR 0404's and ADR 0406's, all in T-1:

| Id | Check (line) | Expected | Estimate |
|---|---|---|---|
| N1 | line 347: A2's fields with the linear force `K u`, `max abs(K u) / (E l^2)` | each `>= 1e-2` | 0.33 / 0.56 / 0.27 / 0.73 (margin `>= 27`) |
| N2 | line 249: A1 state 2 with the material part only | each `>= 1e-3` | 0.26 / 0.17 / 0.27 / 0.14 (margin `>= 1.4e2`) |
| N3 | line 643: A6 with the linear solve, `abs(v_lin / v_ref - 1)` | each `>= 0.05` | 0.105, 0.351 (margin 2.1, 7.0) |
| RN1 | `si_nonlinear_rollback.rs` line 211: the first attempt of the one-step solve fails without halving | `Err(Solver { "newton" })` naming `"load step 1 of 1"` and `"0 halvings"` | as stated |
| RN2 | line 216: with 20 iterations there is no failed attempt | one record, no halving | as stated |

The mutations are ADR 0404's M1 to M7, M1 to M6 with the replacement texts of its `mutate.py`, each an exact replacement
of a single occurrence in `crates/rcfd-fem/src/nonlinear.rs` (lines of 874569a4):

| Id | Mutation (site) | Must be caught by (at least one of) |
|---|---|---|
| M1 | line 282: the tangent without `K_sigma` (`*v += g;` becomes `let _ = g;`) | A1, A4 |
| M2 | line 247: `B_NL` with `F = I` | A1, A2 |
| M3 | line 121: the linear strain (`H + H^T` without `H^T H`) | A2, A3 |
| M4 | line 3037: no halving (`if halvings == options.max_halvings {` becomes `if true {`) | C3 |
| M5 | line 224: no inversion test (`det F` refused only when NaN) | A7 inv. |
| M6 | line 2060: the prescribed increment dropped from the first iteration | A3 disp. |
| M7 (committed, rule 16) | a failed attempt not rolled back: the last iterate of an attempt that fails by non-convergence (line 2050) is kept in a thread-local cell, and the next attempt of `Problem::iterate` starts from it instead of from `u_c` (line 1904); the cell is emptied at the start of `solve` (line 2967) | R1, R2, R3, R4 |

M7 is written anew because ADR 0404's text (a field of `Problem`) no longer applies: `Problem` is now built in more than
one place. A thread-local cell (`std::thread_local!` with a `RefCell<Option<Vec<f64>>>`, declared at the head of the file)
has the same effect without a field. Like ADR 0404's M7 it changes only what an attempt after a non-converged one starts
from; `lambda`, the states and the halving count still roll back. ADR 0404 C3 is expected not to see it (`2.8e-16`
against `1e-12` in ADR 0404 and ADR 0406), and R1 to R4 to see it (ADR 0406: 19 displacement and 16 reaction entries
differ). M7 is the registered catcher's case: if R1 to R4 do not catch it, the result is partial.

M7 is committed as `crates/rcfd-fem/tests/si_nonlinear_rollback.mutation.patch` (made with `git diff`), first line `#
expect-fail: cargo test --release -p rcfd-fem --target-dir target/mutation --test si_nonlinear_rollback
r1_to_r4_n1_n2_corrected`, on one line in the file.

The mutations are applied by a script, one at a time, to a single `git archive` copy of the branch head (after the patch
commit) in the scratch folder, the source restored before the next and the change checked with `git diff --stat` in the
copy (a git repository made there for that), all built in the copy's `target/mutation`. The unmutated copy is run first.
For each mutation, once: `cargo test -p rcfd-fem --release --target-dir target/mutation --test si_nonlinear --test
si_nonlinear_rollback -- --nocapture --test-threads=1`. The rows that print `MISSED` and the tests that fail are recorded.
A mutation is caught by a row if that row prints `MISSED`, or if the test stops (a panic, an `unwrap` of a refused call)
inside the computation of that row's measure before the row prints. M7 is applied in the copy by `git apply` of the
committed patch, and its first line's command is run there as well. A mutant that does not compile is not a run and is
reported. Separately, every committed `crates/*/tests/*.mutation.patch` is checked to still apply to the branch head (`git
apply --check`).

## Size

Size (agent): done; 0; 1; 0; 160000

(Expected done: the library and the test files are those on main, A5 is registered on the corrected strain from the start
and M7 has its existing catcher. One heavy run: the first release build of `rcfd-fem`'s three test files and of `rcfd-api`
for G1 in a fresh target folder. No question for the maintainer expected. Bytes to read: the reading list 57258, the two
test files 45000, the parts of `nonlinear.rs` 40000, ADR 0897 and ADR 0406.)

## Decision rule

- **done** for F-397 (the brief's rule): every row A1 to A7, C1 to C8 and R1 to R4 holds in its single registered run with
  no amendment of this registration; the controls N1 to N3, RN1 and RN2 as expected; the defaults bit-identical (D1, L,
  G1, S1); and each of M1 to M7 caught by at least one registered check, M7 by at least one of R1 to R4.
- **partial**: otherwise: a row missed (recorded as a miss with its number and cause, held by rule 2 with its limit intact
  through an amendment), a row met only after an amendment, a row not run, or a mutation not caught as required.
- **todo**: the checks could not be run (the test files do not compile on main).

## Open questions for the maintainer

None at registration. The scope questions of ADR 0404 (follower loads, other materials, the transformation path, Beam2
and Shell4 in the nonlinear driver) are outside this work by the brief and are not reopened. ADR 0404's question 1 (does
A5 count after amendment 1) is answered by this run, whatever its result.

## What is not covered

- What ADR 0404 lists under "Limits (what is not covered)": dead loads only, St. Venant-Kirchhoff only, the transformation
  path and temperature loads refused, no line search, Tet4 on uniform states only, the elastica on Hex20 only, no stress
  output.
- The ignored records `a2_n1_c4_rigid_rotation_and_entry_points`, `a5_linear_limit_known_miss`,
  `r1_to_r4_n1_n2_rollback_of_a_failed_attempt` and the ignored tests of `si_scaffold.rs`: not run.
- ADR 0404 S1 (the whole crate) and S2 (`rcfd-post`): not run, as stated under "Checks".

## Addendum 1: results (2026-11-30)

Commits: the registration 0f80cb3b (alone); the committed mutation M7, 9d6baee1 (the patch file only); this addendum with
the proposal file. No library or test file changed, and nothing was amended. The registered runs T-1, T-2, L and G1, with
fmt, clippy, S1 and the patch check, were made once each at 9d6baee1 by one script (log
`f397-total-lagrangian-newton-unamended-scratch/run1.log`).

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| A1 state 1 | each `<= 1e-6` | `3.7513e-11` / `5.0841e-11` / `3.1134e-11` / `1.9782e-11` | yes |
| A1 state 2 | each `<= 1e-6` | `7.3660e-11` / `7.5557e-11` / `3.2925e-11` / `4.7758e-11` | yes |
| A2 | each `<= 1e-10` | `6.7222e-17` / `7.3981e-17` / `9.4010e-17` / `2.0473e-16`; Hex8 box `1.6484e-16` | yes |
| A3 disp. | each `<= 1e-9` | `2.2204e-16` / `1.1102e-16` / `3.3307e-16` / `2.2204e-16` | yes |
| A3 load | each `<= 1e-9` | `2.2204e-16` each | yes |
| A4 | each `>= 1.8`, three residuals above `1e-12` | step 1 `2.077886`, step 2 `2.018072`, every kind (the last residuals, `5.9e-13` and `6.3e-16` to `1.2e-15`, below the floor, left out as registered) | yes |
| A5 | each `<= 1e-5` | cantilever `2.0006e-7`; Tet10 block `2.4775e-9` | yes |
| A6 `alpha = 1` | each `<= 0.02` | `v`: `2.3627e-4`; `d`: `4.8012e-4` | yes |
| A6 `alpha = 2` | each `<= 0.02` | `v`: `2.9852e-4`; `d`: `5.7853e-4` | yes |
| A7 inv. | as stated | `Element { element: 1, InvalidValue { key: "deformation gradient" } }`, `det F = -3.127e-2` at point 0 of a Hex8, naming `"load step 1 of 1"` | yes |
| A7 conv. | as stated | `Solver { "newton" }`, `"load step 1 of 1 (load factor 0e0 to 3.125e-2) after 5 halvings: not converged in 1 iterations"` | yes |
| C1 | each `<= 1e-13` | `<= 1.9289e-16` | yes |
| C2 | each `<= 1e-14` | 0, bit-equal for every kind | yes |
| C3 | `== 1`; `<= 1e-12` | 1 halving, 2 increments; 0 (bit-equal) | yes |
| C4 | bitwise; as stated | four kinds bitwise; Beam2 `NotYetSupported` naming `beam::SOLID_ROUTINES` | yes |
| C5 | as stated | linear constraint and temperature load `InvalidValue { key: "nonlinear" }`; `steps = 0` `InvalidValue { key: "steps" }`; `FieldLength { key: "state", expected: 0, found: 3 }` | yes |
| C6 | bitwise | displacements and tangent bit-equal for 1 and 4 threads | yes |
| C7 | each `<= 1e-12` | `<= 2.2661e-17` | yes |
| C8 | each `<= 1e-6` | `3.7998e-9`, `8.2517e-10` | yes |
| R1 | `== 0` | 0 | yes |
| R2 | `== 0` | 0 | yes |
| R3 | as stated | two records each, halvings 1, load factors 0.5 and 1, histories bitwise | yes |
| R4 | as stated | iterations 8 and 8, states equal | yes |
| D1 | pass | `si_scaffold`: 8 passed, 0 failed, 23 ignored (records, not run) | yes |
| L | passes | `rcfd-fem --lib`: 17 passed, 1 ignored | yes |
| G1 | passes | `baseline_hashes`: 3 passed, 1 ignored (its own), the file unchanged | yes |
| S1 | the patch file only | `git diff 874569a4 --stat -- crates`: `crates/rcfd-fem/tests/si_nonlinear_rollback.mutation.patch`, 41 lines | yes |

| Control | Expected | Measured | As expected |
| --- | --- | --- | --- |
| N1 | each `>= 1e-2` | 0.3314 / 0.5583 / 0.2705 / 0.7329 | yes |
| N2 | each `>= 1e-3` | 0.2585 / 0.1712 / 0.2742 / 0.1357 | yes |
| N3 | each `>= 0.05` | 0.1050, 0.3513 | yes |
| RN1 | refused, `"0 halvings"` | `Solver { "newton" }`, `"load step 1 of 1 (load factor 0e0 to 1e0) after 0 halvings: not converged in 4 iterations"` | yes |
| RN2 | one record, no halving | 1 record against 2 | yes |

T-1: `si_nonlinear` 7 passed, 2 ignored (the records, not run); `si_nonlinear_rollback` 1 passed, 1 ignored (the record,
not run). The elastica took 5 to 6 iterations per load step with no halving. `python scripts/fmt_check.py rcfd-fem`: 386
target files in 10 batches, exit 0. `cargo clippy -p rcfd-fem --release --all-targets -- -D warnings`: exit 0. All 117
committed `*.mutation.patch` files apply to the branch head (`git apply --check`), the new one included.

**Mutations** (one `git archive` copy of 9d6baee1 with a git repository made in it, `mutate.py` and `mut.sh` in the
scratch folder, target `target/mutation` in the copy; `git diff --stat` showed the one changed file before each run; one
compile of `rcfd-fem` in each log `mut_*.log`, no mutant failed to compile; the unmutated copy passed first, 7 and 1
passed; each run once; the copy's `target/mutation` deleted afterwards):

| Id | Must be caught by (one of) | Caught by | As registered |
| --- | --- | --- | --- |
| M1 tangent without `K_sigma` | A1, A4 | A1 (`0.12` to `0.33`), A4 (order `1.00`), A6 and C3 (the solves stop at their `unwrap`) | yes |
| M2 `B_NL` with `F = I` | A1, A2 | A1 (up to `1.31`), A3 (`0.167`, `3.0e-2`), A4 (order `1.00`), A6, C3; A2 not (a rigid motion keeps `S = 0`, as in ADR 0404) | yes |
| M3 linear strain | A2, A3 | A1, A2 (`0.30` to `1.33`), A3 (`9.1e-2`, `1.4e-2`), A4, A6, C3 | yes |
| M4 no halving | C3 | C3 (the one-step solve fails at its `unwrap`, line 686), A7 conv. (refused after 0 halvings) | yes |
| M5 no inversion test | A7 inv. | A7 inv. (`Ok`) | yes |
| M6 prescribed increment dropped | A3 disp. | A3 disp. (the solve fails at its `unwrap`, line 435), A7 inv. (refused as a step, not by the element) | yes |
| M7 failed attempt not rolled back (committed) | R1, R2, R3, R4 | R1 (19 entries), R2 (16 entries), R3; `si_nonlinear` passed (7 passed: C3 does not see it, as ADR 0404 found); the patch's own command failed (exit 101) | yes |

**Deviations.** None in the runs. No check was run more than once; no limit, test or golden was changed. One wording
point of the registration: the cell of M7 is emptied at the start of `solve_with`, the function behind `solve`, at the line
the registration gives (2967 before the patch). The brief's "A5 at amendment 1's load factor (2e-7)" was read as the
registration states (load factor `1e-6`, the corrected strain); the measured `2.0006e-7` is the number the brief quotes.

What was not run: nothing registered was left out. The ignored records of T-1 and T-2 were not run (as registered); ADR
0404 S1 and S2, as stated under "Checks". `cargo test -p rcfd-cli --release --test docs_site`, `python
scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check` are run after this addendum is
committed, and their results are in the report to the lead.

Size (actual): done; 0; 1; 0; 170000

**Decision by the registered rule: done.** Every row A1 to A7, C1 to C8 and R1 to R4 holds in its single registered run
with no amendment (A5 on the corrected strain registered from the start: `2.0e-7` and `2.5e-9` against `1e-5`); N1 to N3,
RN1 and RN2 as expected; the defaults bit-identical (D1, L, G1, S1); each of M1 to M7 caught by a registered check, M7 by
R1 to R3.

### Open questions for the maintainer

None. Nothing came up in the runs. ADR 0404's question 1 is answered by this run: A5 holds in a registered run with no
amendment.

## For the lead: roadmap entries

> Proposed status: done.

> ADR 0904, 2026-11-30, done: ADR 0404's checks run again on main as registered, with A5 on the corrected strain of its amendment 1 registered from the start (load factor 1e-6, limit 1e-5) and the roll-back mutation caught by ADR 0406's bit-equality check, no amendment and no change of library or test; tangent against central differences within 7.6e-11 (limit 1e-6), rigid rotation 2.0e-16 E l^2, uniform stretch within 3.3e-16, order 2.02 to 2.08, linear limit 2.0e-7 and 2.5e-9, elastica within 5.8e-4 (limit 2e-2), inversion and non-convergence located; baseline hashes unchanged; 7 of 7 mutations caught.
