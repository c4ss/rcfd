# ADR 0970: F-578 registration: ADR 0490's checks of the corotated shells in the Newton driver, run again on main with no amendment

Status: **REGISTERED 2026-12-01, written before any code of F-578 under this registration and before any run of its
checks.** Before this text nothing of this registration was written, compiled or run: the files under "What was read"
were read and the estimates below are ADR 0490's Addendum 1 numbers, not measured again. Results go in the addenda at the
end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f578-corotated-shells-unamended.md` ([the brief](briefs/f578-corotated-shells-unamended.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch
`f578-corotated-shells-unamended`, at the brief's commit b7185266 (equal to `origin/main` when this was written). Scratch
folder `E:/projects/cfd/w49i-work/f578-corotated-shells-unamended-scratch`. This is a further registration of roadmap item
F-578 under rule 13; its parent is
[ADR 0490](0490-f578-registration-corotational-shells-newton-driver.md), whose checks it runs again.

## The item and the lead's decision

The acceptance of F-578 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. Shell4 and Shell3 gain an internal force and a consistent tangent at finite displacements and rotations (a corotational facet formulation, its rotation update registered), taken by nonlinear::solve and solve_with with every default bit-identical; the tangent against central differences of the internal force within 1e-6; a cantilever strip of shells under a tip moment rolls up to a full circle within 1 percent of the closed-form tip position; a thin cylinder of shells under the follower internal pressure of ADR 0487 follows p = E t (lambda^2 - 1)/(2 R) within 1 percent to the stretch 1.5 (the clause of F-573).

Its gap: "No unmet clause: every acceptance clause is met. Partial because amendment 2 of ADR 0490 fixed a defect of the
library (absolute coordinates) after run 1, which the status rule of 2026-11-18 does not cover. Arc length, solve_from
and the nonlinear transient take shells since F-585 (ADR 0522); the energy-momentum step, solve_in_time and
buckling_factors still refuse them."

The lead's decision of 2026-11-30 (in the brief): ADR 0490's checks are run again on main, the roll-ups RU4 to RU4f
registered from the start in the corrected form of run 2 (after ADR 0490 amendment 2), the other checks and the mutations
as ADR 0490 registered them, limits unchanged; ADR 0490's known-miss records stay ignored and unedited; no code change
and no amendment, as ADRs 0855, 0856 and 0874 did for F-683, F-633 and F-528, on the maintainer's standing instruction of
2026-11-26 (go with the recommended option always). ADR 0490's clauses are kept: **a0** every limit registered; **a1**
internal force and consistent tangent of Shell4 and Shell3 at finite displacements and rotations, the corotational facet
formulation with its additive rotation-vector update (ADR 0490 D1, D2); **a2** taken by `nonlinear::solve` and
`solve_with`, every default bit-identical; **a3** the tangent against central differences within `1e-6`; **a4** the
tip-moment roll-up of a cantilever strip to a full circle within 1 percent of the closed-form tip position; **a5** the
thin cylinder under the follower internal pressure of ADR 0487 within 1 percent of `p = E t (lambda^2 - 1)/(2 R)` to the
stretch 1.5.

## What was read

AGENTS.md; the rules (version 6, in full); the brief (in full); ADR 0490 in full (the acceptance and clauses, D0 to D7, the
arithmetic 1 to 7, the checks, the mutations MU1 to MU9, the decision rule, amendments 1 to 4, Addendum 1 with its
deviations, remaining questions and roadmap entries); the test file on main `crates/rcfd-fem/tests/sa_corot_shell.rs` in
full (857 lines); the heads, names and `#[ignore]` lines of `crates/rcfd-fem/tests/sa_corot_shell_default_bits.rs` (the
digest test `n1_default_bits`, line 108, its assertion line 201) and of `crates/rcfd-fem/tests/sa_shell_follower.rs` (the
ignored `c1r_the_newton_driver_refuses_shells`, line 459, and `c1_cylinder_follower_internal_pressure_known_miss`, line
481); the `#[ignore]` lines of the four tests that ADR 0490 amendments 3 and 4 superseded and their `_after_f578` copies
in `sa_scaffold.rs` (lines 1524, 1576), `sa_shell3.rs` (919, 1053), `si_shell.rs` (1016, 1169) and
`si_shell_transformation.rs` (1003, 1173); [ADR 0522](0522-f585-registration-corotated-shells-in-arc-length-and-nonlinear-transient.md)
at its rows that touch ADR 0490 (its X1 supersedes ADR 0490's R1, D4 adds the energy of the element); the diff of
`crates/rcfd-fem/src/shell_corot.rs` and of the two test files from 584b282a (ADR 0490 amendment 2, the code of run 2) to
b7185266; the sites of ADR 0490's mutation script `w49i-work/f578-scratch/mutate.py` (copied unchanged to the scratch
folder as `mutate_adr0490.py`; each of its 13 search strings occurs exactly once in `shell_corot.rs` at b7185266); the
form of [ADR 0874](0874-f528-registration-adr-0543-checks-run-unamended.md); [the tolerance table](../process/tolerances.md);
the list of committed `*.mutation.patch` files under `crates/rcfd-fem/tests/` (none for `sa_corot_shell`); the roadmap
entry of F-578 (by a script).

No arithmetic was done for this registration beyond the margins of the check table (limit over ADR 0490's measured number
at the corrected code, or for a lower bound the measured number over the limit).

## The code on main against run 2 (recorded before the run)

ADR 0490's run 2 measured `shell_corot.rs` at 584b282a; its Addendum 1 regression numbers were measured at 6734b73c (a
format-only commit after it). On main (b7185266) three later commits changed `shell_corot.rs`: 60d15dbc (F-428, ADR
0496) adds a refusal of a `Layup` block in `check_model`; 0273f25f and 9983e884 (F-585, ADR 0522) split `evaluate` into
`evaluate_in` with a `Want` of force, tangent or energy, the energy path carrying no derivatives, and add
`model_strain_energy`, plus formatting. For the force and the tangent the arithmetic of `evaluate_in` is that of run 2's
`evaluate` (the derivative dimension `nd` equals `m` there, and the membrane energy enters `acc` as before). The linear
element that supplies `K_r` and the reference facet (`shell.rs`, 927 changed lines since 584b282a; `shell3.rs`, 266) and
the driver (`nonlinear.rs`, 2750 changed lines in 45 commits) were changed by later items (F-428, F-585, F-709, F-1038 and
the driver's opt-in options); their dispatch of shells to `shell_corot` (`nonlinear.rs` lines 864, 1038, 1131) is the
call of run 2. The test file `sa_corot_shell.rs` differs from run 2's only by formatting and by ADR 0522 X1: ADR 0490's
`r1_refusals_kept` (line 775) is an ignored record since F-585 and is continued by `r1_refusals_kept_after_f585` (line
814). This registration measures main's code; where a number differs from run 2's, the difference is recorded, not
diagnosed away.

## Design

No design of its own. The design is ADR 0490 D1 to D7 (the additive rotation vector, the corotated element with the
Green-strain membrane of the default membranes, the dispatch of the driver, the tangent check, the roll-up, the cylinder,
the bit record) with amendment 2's positions relative to the element; the code is the library on main and the test files
on main, none changed. No new test is written: every check of ADR 0490 has a test on main in its corrected form (the
roll-ups as `ru4_ru4b_corrected`, `ru3_corrected`, `ru4a_corrected`, `ru4f_corrected`), and the condition of amendment 1
(the run of `solve` gives the final state of the recorder run) is asserted in the same function `roll_up` (line 507) and is
registered here from the start as row RS.

**R1.** ADR 0490 registered R1 as four refusals: `arclength::trace`, `nl_transient::Integrator::new` and `solve_from`
refuse the Shell4 strip, and `solve` refuses a Shell4 block with a J2 material. F-585 (ADR 0522) removed the first three
by its acceptance; the test of that form, `r1_refusals_kept`, is held ignored as ADR 0522's record. ADR 0490 listed those
three refusals under "Limits (not covered)", not as an acceptance clause of F-578. R1 is registered here in the form on
main, `r1_refusals_kept_after_f585`: the J2 refusal of ADR 0490 (key `"nonlinear"`) and the three paths taking the strip
(no `NotYetSupported`), ADR 0522's rows. `r1_refusals_kept` is not run (rule 2). This is open question 1.

### The tests of the run

All non-ignored tests of `sa_corot_shell.rs`:

- T-T `t1_t1r_s1_tangent_against_central_differences` (line 247): T1, T1r, S1.
- T-L `l1_l1f_l2_linear_limit_and_rigid_motions` (line 331): L1, L1f, L2.
- T-RU4 `ru4_ru4b_corrected` (line 575), T-RU3 `ru3_corrected` (590), T-RU4a `ru4a_corrected` (605), T-RU4f
  `ru4f_corrected` (620): RU4, RU4b, RU3, RU4a, RU4f, RS, P2 (by `roll_up`, line 480).
- T-CY `cy4_cy3_cylinder_under_follower_internal_pressure` (line 740): CY4, CY3, P2.
- T-CY4a `cy4a_andes_cylinder_record` (line 748): CY4a.
- T-R1 `r1_refusals_kept_after_f585` (line 814): R1.

and `n1_default_bits` of `sa_corot_shell_default_bits.rs` (line 108): N1; and the whole of `sa_shell_follower.rs` (ADR
0487's tests, X2: `c1r_the_newton_driver_refuses_shells` stays ignored). Each row prints its number and `met` or `MISSED`
(`Checks::at_most`, `at_least`, `holds`, lines 29 to 54) before the test's one assertion (`Checks::finish`, line 59), so a
miss of one row does not hide the others of its test. Every aggregated error is formed with the NaN-propagating `nmax`
(line 64) and a NaN fails its `<=` comparison (line 30): row F1.

The ignored records of ADR 0490 (`ru4_ru4b_shell4_strip_rolls_up_to_a_full_circle_known_miss`, line 568;
`ru3_shell3_strip_rolls_up_to_a_full_circle_known_miss`, 583; `ru4a_shell4_andes_strip_rolls_up_known_miss`, 598;
`ru4f_shell4_strip_without_the_planar_holds_known_miss`, 613) and ADR 0522's `r1_refusals_kept` (775) are not run.

## Checks

The registered run is, once, in the worktree with `CARGO_TARGET_DIR` set to the scratch folder's `target`:

`cargo test -p rcfd-fem --release --test sa_corot_shell --test sa_corot_shell_default_bits --test sa_shell_follower -- --test-threads=1 --nocapture`

then once X1, ADR 0487's ignored record as ADR 0490 ran it, unchanged:
`cargo test -p rcfd-fem --release --test sa_shell_follower -- --ignored --exact c1_cylinder_follower_internal_pressure_known_miss --nocapture`,
then once each `cargo test -p rcfd-fem --release --lib` (B2) and `cargo test -p rcfd-api --release --test
baseline_hashes` (N2).

Every limit is ADR 0490's, unchanged. Estimates are ADR 0490's measured numbers at the corrected code (run 2 for the
roll-ups; the regression run at 6734b73c for T1, L1, L1f, L2; run 1 for the rows that did not change with amendment 2),
the largest over the rows of the check; margins are limit over estimate, or estimate over limit for a lower bound. The
line is that of the call that records the row in `sa_corot_shell.rs` unless another file is named. In the table `abs`
is the absolute value and `e` the tip error of ADR 0490 D5 (the larger distance of the two tip nodes from the
closed-form arc, over `L`).

| Id | Clause | Check (test, line) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| T1 | a1, a3 | max abs(K - K_cd) / max abs(K), `h = 1e-6`, 6 configurations x 2 states of ADR 0490 D4 (T-T, line 315) | `<= 1e-6` each | the acceptance of F-578 | `2.00e-10` | 5.0e3 | code verification |
| T1r | a3 | the rotational block of T1 relative to its own largest entry (T-T, line 320) | recorded | ADR 0490 T1r | `3.1e-10` | n/a | code verification |
| S1 | a1 | `K == K^T` bit for bit at the 12 states of T1 (T-T, line 324) | holds | ADR 0490 S1 (D2 step 5, the mirrored upper triangle) | holds | 1 | code verification |
| L1 | a1 | max abs(K(0) - K_lin) / max abs(K_lin), six single elements (warped Shell4, Shell3, flat Shell4, Shell4 ANDES, Shell3 ANDES, Shell3 Allman) (T-L, line 357) | `<= 1e-10` each | ADR 0490 L1 (arithmetic 2); tolerance table, "Same discrete problem by two routes" (`1e-12` class loosened by ADR 0490 for sums of about 600 products) | `5.8e-16` | 1.7e5 | code verification |
| L1f | a1 | max abs(f(0)) / (max abs(K_lin) L), the six elements (T-L, line 364) | `<= 1e-11` each | ADR 0490 L1f (arithmetic 2) | `6.3e-17` | 1.6e5 | code verification |
| L2 | a1 | rigid motions (Rodrigues `(0.6, -1.0, 1.4)` and `0.01` of it, translation `(0.2, -0.1, 0.3)`): max abs(f) / (max abs(K_lin) L), the six elements (T-L, line 372) | `<= 1e-11` each | ADR 0490 L2 (arithmetic 3) | `4.0e-16` | 2.5e4 | code verification |
| RU4 | a2, a4 | Shell4 strip (`L = 12`, 16 x 1, `nu = 0`, planar holds), dead tip moment `2 pi E I/L`, `solve_with` 40 steps: `e` at every converged step (T-RU4, line 545); last load factor 1 (line 546) | `<= 1e-2` each; `= 1` | the acceptance of F-578 (1 percent of the closed-form tip position) | `1.1868e-3`; 1 | 8.4; 1 | code verification |
| RU4b | a4 | the same: max abs(theta_y,tip / (-2 pi lambda) - 1) over the steps (T-RU4, line 553) | `<= 1e-6` | ADR 0490 RU4b; tolerance table, "Agreement with a closed form" (exact for the discrete problem, P1) | `4.7e-15` | 2.1e8 | code verification |
| RU3 | a4 | RU4 and RU4b on the strip cut into 32 Shell3 (T-RU3, lines 545, 546, 553) | `<= 1e-2`; `= 1`; `<= 1e-6` | as RU4, RU4b | `1.1868e-3`; 1; `6.6e-15` | 8.4; 1; 1.5e8 | code verification |
| RU4a | a4 | RU4 and RU4b with the Shell4 ANDES membrane (T-RU4a, lines 545, 546, 553) | `<= 1e-2`; `= 1`; `<= 1e-6` | as RU4, RU4b | `1.1868e-3`; 1; `5.2e-15` | 8.4; 1; 1.9e8 | code verification |
| RU4f | a4 | RU4 without the planar holds, `0.9` of the moment in 36 steps: `e` (T-RU4f, line 545), last load factor 1 (546), out-of-plane max of abs(u_y)/L, abs(theta_x), abs(theta_z) (558); the tip-rotation error recorded (555) | `<= 1e-2`; `= 1`; `<= 1e-6` | ADR 0490 RU4f | `1.1868e-3`; 1; `4.2e-15` | 8.4; 1; 2.4e8 | code verification |
| RS | a2 | in each of the four roll-ups the run of `nonlinear::solve` gives the final displacement of the `solve_with` recorder run, value for value (line 507) | holds | ADR 0490 amendment 1 (a condition of the set-up) | holds | 1 | code verification |
| CY4 | a2, a5 | quarter ring of 24 x 1 Shell4 (`R = 1`, `t = 0.01`, `nu = 0`), `FollowerPressure::on_shells`, `solve_with` 20 steps: max abs(p/p_thin(lambda) - 1) over the steps (T-CY, line 734); last mean stretch (735) | `<= 1e-2`; `>= 1.5` | the acceptance of F-578 | `5.3570e-4`; `1.5098` | 18.7; 1.0065 | code verification |
| CY3 | a5 | CY4 on the ring cut into Shell3 (T-CY, lines 734, 735) | `<= 1e-2`; `>= 1.5` | the acceptance of F-578 | `5.3953e-4`; `1.5098` | 18.5; 1.0065 | code verification |
| CY4a | record | CY4 with the Shell4 ANDES membrane: last p/p_thin, or the error of the step sequence (T-CY4a, lines 701, 731) | recorded | ADR 0490 CY4a | the sequence failed at the load factor `0.597` | n/a | code verification |
| X1 | a5 (record) | ADR 0487's ignored `c1_cylinder_follower_internal_pressure_known_miss` (`sa_shell_follower.rs`, line 481), run once unchanged | recorded | ADR 0490 X1 | passes, `5.3570e-4` | n/a | code verification |
| X2 | a2 | `c1r_the_newton_driver_refuses_shells` (`sa_shell_follower.rs`, line 459) ignored with ADR 0490's reason, not run; the rest of `sa_shell_follower.rs` passes | as stated | ADR 0490 X2 | as stated | 1 | unchanged default output |
| R1 | a2 | `r1_refusals_kept_after_f585` (T-R1, lines 825 to 855): `solve` refuses a Shell4 block with a J2 material (key `"nonlinear"`); `trace`, `Integrator::new`, `solve_from` take the strip | holds each | ADR 0490 R1 (the J2 row); ADR 0522 X1 (the other three) | holds | 1 | code verification |
| F1 | a0 | every aggregated error above finite (`nmax`, line 64; a NaN misses at line 30) | finite | ADR 0490 (b7) | finite | 1 | code verification |
| P2 | record | wall time of RU4, RU3, RU4a, RU4f, CY4, CY3 in release (line 499, 712) | recorded | ADR 0490 P2 | `0.57` to `1.52` s | n/a | unchanged default output |
| N1 | a2 | the 9 digests of ADR 0490 D7 (solid Newton, Tet10 and Hex20 force and tangent, follower `solve_with`, J2 bar, arc length, linear Shell4 and Shell3 plates): `sa_corot_shell_default_bits.rs`, assertion line 201 | 0 digests differ | the acceptance of F-578 (every default bit-identical); tolerance table, "Bit-identity of default output" | 0 | 1 | unchanged default output |
| N2 | a2 | `cargo test -p rcfd-api --release --test baseline_hashes` | pass | rule 3; tolerance table, "Bit-identity of default output" | pass | 1 | unchanged default output |
| B2 | a2 | `cargo test -p rcfd-fem --release --lib` passes | pass | rule 7 | pass | 1 | unchanged default output |
| B3 | a2 | `git diff b7185266 --stat -- crates` lists only the committed mutation patch `crates/rcfd-fem/tests/sa_corot_shell.mutation.patch` | as stated | rule 2, rule 3 | as stated | 1 | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case.

Beside these, by rule 7: `python scripts/fmt_check.py rcfd-fem` and `cargo clippy -p rcfd-fem --release --all-targets --
-D warnings` (the crate whose `tests/` gets the patch file; no source of it changes), `cargo test -p rcfd-cli --release
--test docs_site` (this ADR is under `docs/`), `python scripts/roadmap_proposals.py check` on the proposal file, and
`python scripts/process_report.py --check`. Each is made once; an output already shown is not made again.

## Negative controls and planned mutations (rule 16)

ADR 0490 registered no negative control beside its mutations; the mutations are its controls, and none is added here.

The mutations are ADR 0490's nine, applied by ADR 0490's own script (`mutate_adr0490.py` in the scratch folder, a copy of
`w49i-work/f578-scratch/mutate.py`, unchanged: MU6 in the form re-targeted by amendment 2), each against
`crates/rcfd-fem/src/shell_corot.rs` on main. The catchers are ADR 0490's planned ones; a mutation is caught when at
least one of them prints `MISSED` or its test fails. RU4 is the corrected test `ru4_ru4b_corrected`.

| Id | Mutation | Must be caught by (at least one) |
|---|---|---|
| MU1 (committed) | the tangent without the term `sum_i s_i Hess d_i` (the products of `s` and `d` keep only value and gradient) | T1 |
| MU2 | the default membranes take the corotated linear membrane (`green` false for Bilinear and ConstantStrain) | CY4, CY3 |
| MU3 | `phi = v` (the axial vector without `t/sin t`) | RU4b, RU3 |
| MU4 | `phi_a = log(Lambda R(theta_a))` (the reference axes `Lambda_0` replaced by the identity) | L1, L2, RU4 |
| MU5 | the Rodrigues `b` term with the wrong sign | L2, RU4 |
| MU6 | the rigid link dropped (the reference offsets `r_a - r_0` and the turned offsets; amendment 2's form) | L1, L2 |
| MU7 | the Taylor branch of `a`, `b` used at every rotation | L2, RU4b |
| MU8 | the Hessian not mirrored (the lower triangle left zero) | T1, S1 |
| MU9 | the dispatch gives shells the linear response (`K = K(0)`, `f = K(0) u`) | RU4, CY4 |

MU1 is committed as `crates/rcfd-fem/tests/sa_corot_shell.mutation.patch` (made with `git diff` of the script's change),
first line `# expect-fail: cargo test --release -p rcfd-fem --target-dir target/mutation --test sa_corot_shell
t1_t1r_s1_tangent_against_central_differences`, in a commit of its own after this one. MU1 is chosen because its catcher
is the acceptance's own tangent clause and the test is a fast one.

The mutations are applied one at a time to a single `git archive` copy of the branch head (after the patch commit) in the
scratch folder, `shell_corot.rs` restored from an unmutated copy before the next, all built in the copy's
`target/mutation`. Before each run `git diff --no-index --stat` of the unmutated and the mutated file shows the change;
each log is checked for a `Compiling rcfd-fem` line (the mutated library rebuilt). For each, `sa_corot_shell` is run once
with `--no-fail-fast -- --test-threads=1 --nocapture`, and the rows that print `MISSED` and the failing tests are
recorded. MU1 is also applied in a second copy by `git apply` of the committed patch, and its first line's command run
there.

## Size

Size (agent): done; 0; 0; 0; 150000

(Expected done: the library on main is the corrected code of run 2 for the force and tangent, and every check met at that
code; no amendment is expected. No further registration. No heavy run: the test files run in seconds in release; the
mutation builds rebuild `rcfd-fem` nine times in one copy. No question for the maintainer expected beyond the form of R1.
Bytes to read: the brief's 64797 plus the test file (30500), ADR 0874 (27000), the diffs and the rules.)

## Decision rule

- **done** for F-578: every row of the check table (T1 to B3, records recorded) holds in its registered run, with no
  amendment of this registration; the defaults are bit-identical (N1, N2, B2, B3); and each of MU1 to MU9 is caught by at
  least one of the rows it must be caught by.
- **partial**: otherwise: a row missed (recorded as a miss with its number and its cause; by rule 2 it would be held as a
  `*_known_miss` record with its limit intact, which needs an amendment, and the item stays partial), a row met only after
  an amendment, a row not run, or a mutation not caught by a row it must be caught by.
- **todo**: the test files could not be run, or a default bit changed.

## What is not covered

- What ADR 0490 lists under "Limits (not covered)", less what F-585 (ADR 0522) has since added: the additive rotation
  vector is singular at `2 pi k`; bending, transverse shear and drilling are small-strain; the drilling membranes are
  corotated linear (CY4a); layups are refused (now also by ADR 0496's `Layup` check); a dead moment only; the
  energy-momentum step, `solve_in_time` and `buckling_factors` still refuse shells (the gap).
- ADR 0490's four run-1 roll-up records and ADR 0522's `r1_refusals_kept` are not run (rule 2).
- The superseded tests of ADR 0490 amendments 3 and 4 and their `_after_f578` copies are existing tests of other files;
  they are not rows here and run in the lead's full run.

## Open questions for the maintainer

1. **The form of R1.** ADR 0490's R1 asserted three refusals that F-585 removed by its acceptance. Options: (a) register
   R1 as `r1_refusals_kept_after_f585` (the J2 refusal of ADR 0490 plus ADR 0522's three takings), the old test kept as
   ADR 0522's ignored record; (b) run the ignored `r1_refusals_kept` and record its predicted miss; (c) drop R1. Taken (a)
   on the maintainer's standing instruction of 2026-11-11 (take the recommendation), restated on 2026-11-26: the three refusals were a statement
   of scope of ADR 0490, not an acceptance clause, and (b) would run an ignored record against rule 2.

## Addendum 1: results (2026-12-01)

Commits: the registration 21b0b91d (alone); the committed mutation MU1, 8220eab3 (the patch file only); this addendum
with the proposal file. No library or test file changed, and nothing was amended. The registered run, made once, at
8220eab3 (log `f578-corotated-shells-unamended-scratch/run1.log`): `sa_corot_shell` 9 passed, 0 failed, 5 ignored (ADR
0490's four run-1 records and ADR 0522's `r1_refusals_kept`, not run); `sa_corot_shell_default_bits` 1 passed;
`sa_shell_follower` 4 passed, 4 ignored (ADR 0487's records and X2's `c1r_the_newton_driver_refuses_shells`, not run).
Then once each: X1 (`x1.log`), `rcfd-fem --lib` (`lib.log`), `baseline_hashes` (`n2.log`). Every number below is the one
those runs printed.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| T1, 6 configurations x 2 states | `<= 1e-6` each | largest `2.0039e-10` (Shell3 ANDES, state b); smallest `3.73e-12` | yes |
| T1r | recorded | `1.75e-11` to `2.86e-10` | recorded |
| S1, 12 states | holds | holds at all 12 | yes |
| L1, six elements | `<= 1e-10` each | `1.91e-16` to `5.84e-16` | yes |
| L1f, six elements | `<= 1e-11` each | `0` to `6.26e-17` | yes |
| L2, six elements x two rotations | `<= 1e-11` each | `9.48e-17` to `3.97e-16` | yes |
| RU4 | `<= 1e-2`; `= 1` | `e` `1.1868e-3`; last load factor 1 (40 increments, 240 iterations) | yes |
| RU4b | `<= 1e-6` | `4.66e-15` | yes |
| RU3 | `<= 1e-2`; `= 1`; `<= 1e-6` | `1.1868e-3`; 1; `6.55e-15` (40 increments) | yes |
| RU4a | `<= 1e-2`; `= 1`; `<= 1e-6` | `1.1868e-3`; 1; `5.22e-15` (40 increments, 200 iterations) | yes |
| RU4f | `<= 1e-2`; `= 1`; `<= 1e-6` | `1.1868e-3`; 1; out-of-plane `4.18e-15` (37 increments; tip rotation `8.63e-14`, recorded) | yes |
| RS, four roll-ups | holds | holds in each | yes |
| CY4 | `<= 1e-2`; `>= 1.5` | `5.3570e-4`; `1.5098` | yes |
| CY3 | `<= 1e-2`; `>= 1.5` | `5.3953e-4`; `1.5098` | yes |
| CY4a | recorded | the step sequence failed at load step 12 of 20 (load factor `0.597`) after 5 halvings, a negative pivot `-4.15e5` against the diagonal `6.25e8`, as in ADR 0490 | recorded |
| X1 | recorded | passes: `5.3570e-4` at every step, last stretch `1.5098` | recorded |
| X2 | as stated | `c1r_the_newton_driver_refuses_shells` ignored with ADR 0490's reason; the other 4 tests of `sa_shell_follower.rs` pass | yes |
| R1 | holds each | `trace`, `Integrator::new`, `solve_from` take the strip (`Ok`); `solve` refuses the J2 Shell4 block, key `"nonlinear"` | yes |
| F1 | finite | every aggregated error finite | yes |
| P2 | recorded | RU4 `0.34` s, RU3 `0.41` s, RU4a `0.26` s, RU4f `0.38` s, CY4 `0.29` s, CY3 `0.23` s | recorded |
| N1 | 0 digests differ | 0 of 9 differ | yes |
| N2 | pass | `baseline_hashes`: 3 passed, 1 ignored (its own, unchanged) | yes |
| B2 | pass | `rcfd-fem --lib`: 17 passed, 1 ignored (its own) | yes |
| B3 | as stated | `git diff b7185266 --stat -- crates`: the patch file only (17 lines) | yes |

Against run 2: every roll-up and cylinder number equals ADR 0490's Addendum 1 to its printed digits; T1 (`2.00e-10`), L1,
L1f and L2 are within the ranges of ADR 0490's regression run; the wall times are about half of ADR 0490's. The later
changes of `shell.rs`, `shell3.rs`, `nonlinear.rs` and `shell_corot.rs` recorded before the run changed no registered
number beyond rounding.

`python scripts/fmt_check.py rcfd-fem`: 395 target files in 10 batches, exit 0. `cargo clippy -p rcfd-fem --release
--all-targets -- -D warnings`: clean. All committed `crates/rcfd-fem/tests/*.mutation.patch` files apply to 8220eab3
(`git apply --check`).

**Mutations** (one `git archive` copy of 8220eab3, ADR 0490's `mutate.py` unchanged, `target/mutation` in the copy; each
log shows the one-file diff and one `Compiling rcfd-fem`; `mut-MU*.log`; each run once with `--no-fail-fast`):

| Id | Must be caught by | Caught by (rows that printed `MISSED`, or a failed solve) | As registered |
| --- | --- | --- | --- |
| MU1 (committed) | T1 | T1 at all 12 states (`3.29e-6` to `6.03e-2`); RU4f (Newton fails at step 15); also by the committed patch's own command in a second copy (exit 101, T1 alone) | yes |
| MU2 | CY4, CY3 | CY4 (`0.809`), CY3 (`0.881`); RU4f (step 1) | yes |
| MU3 | RU4b, RU3 | RU4, RU4b, RU3, RU3b, RU4a, RU4ab (`e` `2.71e-2`, rotation `2.77e-2`); RU4f (step 33) | yes |
| MU4 | L1, L2, RU4 | L1, L1f, L2 at all six elements (`1.7e-5` to `3.3e-2`); RU3 (`0.277`); CY4, CY3 (step 1); not RU4 | yes |
| MU5 | L2, RU4 | RU4, RU3, RU4a (Newton fails at step 10), RU4f (step 9); not L2, as in ADR 0490 | yes |
| MU6 | L1, L2 | L1, L1f, L2 on the warped Shell4 and its ANDES twin (`8.8e-3` to `3.6e-2`) | yes |
| MU7 | L2, RU4b | L2 large rotation on all six elements (`1.16e-11` to `2.04e-8`); RU4, RU3, RU4a, RU4f (Newton fails at step 31) | yes |
| MU8 | T1, S1 | T1 and S1 at all 12 states; L1; every roll-up and cylinder (step 1) | yes |
| MU9 | RU4, CY4 | RU4, RU3, RU4a, RU4f (`e` up to `3.30`), CY4, CY3 (`0.809`), L2 | yes |

Nine of nine caught, each by a row it had to be caught by. Two planned catchers did not catch: L2 did not catch MU5, as in
ADR 0490, and RU4 did not catch MU4 (the planar Shell4 strip lies in the global axes, so its reference axes `Lambda_0` are
the identity); each was caught by another of its planned rows. The mutation copies were deleted after the run.

**Deviations.** None: no amendment, no limit changed, no test edited, ignored or run again. R1 was registered in its form
on main before the run (open question 1). `cargo test -p rcfd-cli --release --test docs_site`, `python
scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check` are run after this addendum is
committed; their results are in the report to the lead (an ADR is not edited after its commit).

What was not run: ADR 0490's four run-1 roll-up records and ADR 0522's `r1_refusals_kept` (rule 2, as registered); the
whole `rcfd-fem` suite (the lead's full run).

Size (actual): done; 0; 0; 0; 160000

**Decision by the registered rule: done.** Every row T1 to B3 holds in the one registered run with no amendment of this
registration; the defaults are bit-identical (N1 9 of 9 digests, N2, B2, B3); each of MU1 to MU9 is caught by a row it had
to be caught by. F-578's acceptance is met clause by clause on main: the corotated Shell4 and Shell3 with the additive
rotation vector are taken by `nonlinear::solve` and `solve_with` (RU, RS, CY) with every default bit-identical; the tangent
agrees with central differences within `2.0e-10` (limit `1e-6`); the strip rolls up to the full circle within `1.19e-3` of
the closed-form tip position (limit 1 percent) on Shell4, Shell3 and the ANDES Shell4; the quarter cylinder follows the
thin law within `5.4e-4` to the stretch `1.51` (limit 1 percent, 1.5).

### Open questions for the maintainer

Question 1 (the form of R1) was taken as recorded above; no other question of scope came up.

### For the lead: roadmap entries

> Proposed status: done.

> ADR 0970, 2026-12-01, done: ADR 0490's checks run again on main with the roll-ups in their corrected form from the start, no amendment and no change of library or test; tangent against central differences within 2.0e-10 (limit 1e-6), the strip rolls up to the full circle within 1.19e-3 L of the closed form (limit 1 percent) on Shell4, Shell3 and ANDES Shell4, the quarter cylinder follows p = E t (lambda^2 - 1)/(2 R) within 5.4e-4 to the stretch 1.51, default bits unchanged (9 digests, baseline_hashes), nine of nine mutations caught (MU1 committed as a patch).

## Answers of the maintainer (2026-11-30), written by the lead

Question 1 (the form of R1, whose three refusals F-585 removed): option (a), R1 in its form on main after F-585 (r1_refusals_kept_after_f585), registered before the run, on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always). Merged at 5fccf193; F-578 recorded done.
