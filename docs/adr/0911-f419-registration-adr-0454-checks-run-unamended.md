# ADR 0911: F-419 registration: ADR 0454's checks of the three-node flat shell Shell3, run as registered with no amendment

Status: **REGISTERED 2026-11-30, written before any code of F-419 under this registration and before any run of its
checks.** Before this text nothing of this registration was written, compiled or run: the files under "What was read"
were read, and the estimates below are the measured numbers of ADR 0454's Addendum 1 and, for the one-diagonal cylinder,
of ADR 0461's Addendum 1, not measured again. Results go in the addenda at the end; nothing above them is changed after a
run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f419-shell3-unamended.md` ([the brief](briefs/f419-shell3-unamended.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f419-shell3-unamended`, at the
brief's commit 06fe2c50 (equal to `origin/main` when this was written). Scratch folder
`E:/projects/cfd/w49i-work/f419-shell3-unamended-scratch`. This is a further registration of roadmap item F-419; its
parent is [ADR 0454](0454-f419-registration-three-node-flat-shell.md), whose checks it runs again. The one-diagonal
cylinder runs on the opt-in of [ADR 0461](0461-f540-registration-angle-weighted-shell-pressure.md) (F-540). The form
follows [ADR 0884](0884-f408-registration-adr-0440-checks-run-unamended.md).

## The item and the lead's decision

The acceptance of F-419 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. Membrane patch test and constant-curvature bending patch test on an irregular flat mesh, and on a mesh mixing Shell3 and Shell4, within 1e-8. Simply supported square plate under uniform load, 32 x 32 squares each cut in two, nu = 0.3: centre deflection within 2 percent of the Navier series at thickness/side 0.01 and within 3 percent at 0.001, and within 1 percent of each other for the two diagonal directions. Cantilever strip, nu = 0: tip deflection within 1 percent. Pinched ring strip, 32 elements per quarter: loaded diameter within 3 percent of (pi/4 - 2/pi) P R^3/(E I). Cylinder under internal pressure: radial displacement p R^2/(E t) within 1 percent. First frequency of the simply supported plate within 2 percent. A free plate has six zero frequencies below 1e-6 of the seventh; a single element has exactly six zero eigenvalues; a triangle with an angle below the registered limit is refused with the element.

Its gap: "The .vtu check was met only after amendment 1 added the triangle cell to rcfd_io::vtk. The one-diagonal
cylinder case is met only by the opt-in angle-weighted pressure of F-540. Follow-ups F-539 and F-541 are open."

The lead's decision of 2026-11-29 (in the brief): ADR 0454's checks are run again on main, with the .vtu check registered
from the start on main's writer, which has the triangle cell (the test `po1b_shell3_in_the_shell_output`), and the
one-diagonal cylinder registered from the start on F-540's opt-in `Load::shell_pressure_angle_weighted`, its limit (1
percent) unchanged; no amendment, on the maintainer's standing instruction of 2026-11-26 (go with the recommended option
always). Follow-ups F-539 and F-541 are not this work's, and neither is the scope ADR 0454 names as not covered (its L1 to
L4).

ADR 0454's clauses a1 to a14 and b1 to b8 are kept as it numbered them (its section "What F-419 asks"), with its
registered readings.

## What was read

AGENTS.md; the rules (version 6, in full); the brief (in full); ADR 0454 in full (clauses, readings, arithmetic 1 to 18,
D1 to D3, the checks, the stronger checks, the controls, MU1 to MU15, the decision rule, amendment 1, Addendum 1 and its
questions); ADR 0884 in full, for the form; the check table, the mutation table and the A1 row of the addendum of ADR
0461. The roadmap entries of F-419, F-539, F-540 and F-541 (by a script). The test files on main:
`crates/rcfd-fem/tests/sa_shell3.rs` (1393 lines, in full), `crates/rcfd-fem/tests/sa_shell3_bits.rs` (174 lines, the head,
`EXPECTED` and the test), `crates/rcfd-fem/tests/sa_shell_pressure_angle.rs` (lines 1 to 220: the helpers and
`cy_angle_weighted_cylinder`), `crates/rcfd-post/tests/sa_shell3_output.rs` (136 lines, in full), and the test list of
`crates/rcfd-fem/tests/sa_scaffold.rs`. The mutation sites on main (lines of 06fe2c50): `crates/rcfd-fem/src/shell3.rs`
`SHEAR_STABILISATION` (48), `facet` (178 to 245, the angle test at 224), `bending_rows` (285 to 294), `tying_coefficients`
(459 to 484, the rotation average at 471), `stabilised_shear` (532 to 540, `h` at 534), `local_stiffness_section` (575 to
651, the drilling factor at 611, the membrane rotation of the penalty at 621 and 622), `local_mass` (654 to 668, at 656),
`pressure_load_vector` (927 to 934, at 931), `body_load_vector_at` (959 to 981, at 977); `crates/rcfd-fem/src/model.rs`
`check_elements`, the Shell3 refusal at 1457; `crates/rcfd-fem/src/shell.rs` `check_shell_model` (1629 to 1709, the block
test at 1633) and `stresses` (1776 onward, the Shell3 arm at 1795 to 1798); `crates/rcfd-fem/src/thermal.rs`, the shell
thermal load at 206 to 224 (the Shell3 call at 212); `crates/rcfd-post/src/solid_output.rs` `vtk_from_fem` (48 to 63, the
Shell3 arm at 57). `verify_patch` of `scripts/push_main.py`; the rows of [the tolerance table](../process/tolerances.md);
the list of committed `*.mutation.patch` files (none for `sa_shell3.rs`).

No arithmetic was done for this registration beyond the margins of the check table.

## What main holds of ADR 0454's checks

- **PT1 to PT6, SS1 to SS4, P1, N4, N5, CT1, CT2, P2, RG1, P3, CY1, P4, FQ1, P5, FR1 to FR3, P6, N1, SE1, SE2, ISO1, AN1
  to AN3, LD1 to LD3, M1**: in `sa_shell3.rs`, in tests that are not ignored, as registered by ADR 0454 (each test records
  its rows and asserts that none missed at its end).
- **S1, N2, N3**: the record `s1_n2_n3_refusals` (line 920) is ignored since ADR 0490 (F-578) let
  `nonlinear::initial_states` take shells; its copy `s1_n2_n3_refusals_after_f578` (line 1053) keeps every other row and
  states that row as taken (ADR 0490 D3). The copy is run; its one changed row is the landing of F-578, not a row of
  F-419's acceptance.
- **O1** (the one-diagonal cylinder under the default pressure): printed by `cy_cylinder_under_internal_pressure`, no
  limit, as registered.
- **The one-diagonal cylinder on the opt-in**: row A1 of `cy_angle_weighted_cylinder` in `sa_shell_pressure_angle.rs`
  (line 172), the O1 mesh with `Load::shell_pressure_angle_weighted` against `max abs(u_r / (p R^2 / (E t)) - 1) <= 1e-2`, the
  limit of clause a10. Registered here as CY1b. The same test holds the other rows of ADR 0461 (DE1, DE2, CY2 to CY4, P1,
  NC1, NC2), which are run with it and reported; only A1 is a row of F-419.
- **PO1**: the record `po1_shell3_in_the_shell_output_known_miss` (line 70, ignored, not run, rule 2) and the corrected
  `po1b_shell3_in_the_shell_output` (line 105), registered from the start.
- **B1**: `sa_shell3_bits.rs`, `EXPECTED` the 13 digests of 8c1a4db2.
- **B2** asked for every `rcfd-fem` and `rcfd-post` test; rule 7 leaves whole crates' integration suites to the lead's push
  script and the full run. Here it is the named files above, `sa_scaffold.rs` (the rows of clause b6: K1 and R2 to R4 in
  their copies on main, `k1_shell3_kind_after_f419` line 887 and `r2b_to_r4b_refusals_after_f428` line 3219), the
  `rcfd-fem` unit tests, and B9 (no library or test line changes).
- **B3**: `baseline_hashes`.

## Design

No design of its own. The design is ADR 0454 D1 to D3 and ADR 0461's opt-in; the code is the library on main and the test
files on main, none changed. The only file added under `crates/` is the committed mutation patch.

## Checks

The registered runs, each once, in the worktree with `CARGO_TARGET_DIR` set to the scratch folder's `target` and
`CARGO_BUILD_JOBS=8`, by one script started once in the background (log `run1.log`):

1. T-S: `cargo test -p rcfd-fem --release --test sa_shell3 -- --test-threads=1 --nocapture` (the 11 tests that are not
   ignored).
2. T-B: `cargo test -p rcfd-fem --release --test sa_shell3_bits -- --nocapture`.
3. T-A: `cargo test -p rcfd-fem --release --test sa_shell_pressure_angle cy_angle_weighted_cylinder -- --exact
   --nocapture`.
4. T-P: `cargo test -p rcfd-post --release --test sa_shell3_output -- --nocapture` (`po1b`; the record is ignored).
5. T-K: `cargo test -p rcfd-fem --release --test sa_scaffold -- --test-threads=1 --nocapture` (the tests that are not
   ignored).
6. G1: `cargo test -p rcfd-api --release --test baseline_hashes`; L: `cargo test -p rcfd-fem --release --lib`.

Every limit is ADR 0454's (or, for CY1b, clause a10's), unchanged; estimates are ADR 0454's measured numbers (Addendum 1)
and, for CY1b, ADR 0461's; margins are limit over estimate (estimate over limit for a lower bound), 1 for exact rows. The
line is that of the call that records the row in the file named.

| Id | Clause | Check (test, line) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| PT1 | a2 | Shell3 membrane patch in space, interior unknowns relative to the largest exact value (T-S, `sa_shell3.rs` 310); stresses of every element (312) | `<= 1e-8`; 18 of 18 | the acceptance ("within 1e-8"); ADR 0454 PT1 | `1.72e-14` | 5.8e5 | code verification |
| PT2 | a2 | its `N` against `A_m eps`; `m` and `Q` relative to `max abs(N)` (344, 345) | `<= 1e-8` each | the acceptance; ADR 0454 PT2 | `1.71e-15`; `2.68e-16` | 5.8e6 | code verification |
| PT3 | a3 | Shell3 bending patch, interior unknowns (310) | `<= 1e-8` | the acceptance; ADR 0454 PT3 | `8.35e-15` | 1.2e6 | code verification |
| PT4 | a3 | its `m` against `D_b kappa`; `Q` and `N` times the side (348, 349) | `<= 1e-8` each | the acceptance; ADR 0454 PT4 | `4.25e-15`; `8.69e-13` | 1.2e4 | code verification |
| PT5 | a4 | mixed Shell3 and Shell4 mesh, membrane: interior unknowns (310); `N` of every element (352) | `<= 1e-8` each | the acceptance; ADR 0454 PT5 | `9.34e-14`; `1.50e-15` | 1.1e5 | code verification |
| PT6 | a4 | mixed mesh, bending: interior unknowns (310); `m` of every element (356) | `<= 1e-8` each | the acceptance; ADR 0454 PT6 | `4.39e-14`; `1.32e-14` | 2.3e5 | code verification |
| SS1 | a5 | SS plate 32 x 32 cut, t/a = 0.01, diagonal (0): `abs(w_c / (c q a^4 / D) - 1)` (437) | `<= 2e-2` | the acceptance ("within 2 percent") | `1.84e-3` | 10.9 | solution verification |
| SS2 | a6 | the same at t/a = 0.001 (437) | `<= 3e-2` | the acceptance ("within 3 percent") | `2.56e-3` | 11.7 | solution verification |
| SS3 | a7 | `abs(w_c^(0) / w_c^(1) - 1)` at t/a = 0.01 and 0.001 (442) | `<= 1e-2` each | the acceptance ("within 1 percent of each other") | `3.35e-12`, `2.85e-12` | 3.0e9 | solution verification |
| SS4 | b5 | the Navier coefficient summed in the test against `0.004062` (426) | `<= 5e-7` | ADR 0454 SS4 | `3.53e-7` | 1.4 | code verification |
| CT1 | a8 | cantilever strip, nu = 0, mean tip deflection against `P L^3 / (3 E I)` (495) | `<= 1e-2` | the acceptance ("within 1 percent") | `1.40e-4` | 71 | solution verification |
| CT2 | b4 | the two triangles of the mid-span cell, top and bottom `sigma_xx` against `-+6 M / (b t^2)` (506, 511) | `<= 2e-2` each | ADR 0454 CT2 | `1.31e-6` | 1.5e4 | solution verification |
| RG1 | a9 | pinched ring strip, 32 cells per quarter cut: diameter change against `(pi/4 - 2/pi) P R^3 / (E I)` (560) | `<= 3e-2` | the acceptance ("within 3 percent") | `8.93e-4` | 34 | solution verification |
| CY1 | a10 | cylinder quarter 32 x 16, checkerboard, default pressure: `max_nodes abs(u_r / (p R^2 / (E t)) - 1)` (620) | `<= 1e-2` | the acceptance ("within 1 percent") | `1.76e-3` | 5.7 | solution verification |
| CY1b | a10 | the one-diagonal 32 x 16 mesh (O1) with `Load::shell_pressure_angle_weighted`: the same measure (T-A, `sa_shell_pressure_angle.rs` 172, row A1) | `<= 1e-2` | the acceptance ("within 1 percent"); ADR 0461 A1 | `3.0118e-4` | 33 | solution verification |
| FQ1 | a11 | SS plate t/a = 0.01: lowest frequency against `omega_11`, both diagonals (647) | `<= 2e-2` each | the acceptance ("within 2 percent") | `1.71e-3` | 11.7 | solution verification |
| FR1 | a12 | free plate 4 x 4, t = 0.1: `max_(i <= 6) abs(f_i) / f_7` (688); `f_7 > 0` (689) | `<= 1e-6`; `> 0` | the acceptance ("below 1e-6 of the seventh") | `1.85e-7`; 395.41 Hz | 5.4 | code verification |
| FR2 | a12 | free plate 8 x 8, t = 0.01: the same (688, 689) | `<= 1e-4`; `> 0` | ADR 0454 FR2 | `2.23e-6`; 40.82 Hz | 45 | code verification |
| FR3 | a12 | Sturm count below `lambda_7 / 4`, both plates (696) | `= 6` | ADR 0454 FR3 | 6 and 6 | 1 | code verification |
| SE1 | a13 | one element in space, t = 0.01 and 0.1: count of `abs(lambda) <= 1e-10 lambda_max` (781); `lambda_7 / lambda_max` (786) | `= 6`; `> 1e-7` | the acceptance ("exactly six zero eigenvalues"); ADR 0454 SE1 | 6; `3.78e-6`, `7.06e-6` | 38 | code verification |
| SE2 | a13 | its rigid motions `abs(K r) / (max abs(K) max abs(r))` (803); `K` symmetric bit for bit (805) | `<= 1e-12`; exact | ADR 0454 SE2 | `2.10e-16`, `1.67e-16`; exact | 4.8e3 | code verification |
| ISO1 | b2 | the element with its nodes relabelled `[1, 2, 0]` and `[2, 0, 1]`, against `K` (820) | `<= 1e-12` | ADR 0454 ISO1 | `8.40e-16` | 1.2e3 | code verification |
| AN1 | a14 | element 1 with a 0.9 deg angle: `solve_static_with`, `modal_analysis_with`, `stiffness` refused as `Element { element: 1, InvalidValue { key: "angle" } }`, the message naming `0.9000 deg` and `limit 1 deg` (874, 876, 878) | as stated | the acceptance ("refused with the element"); ADR 0454 AN1 | as stated | 1 | code verification |
| AN2 | a14 | the same model at 1.1 deg solves (881) | solves | ADR 0454 AN2 | solves | 1 | code verification |
| AN3 | a14 | a collinear triangle refused with key `geometry` naming element 1 (890) | as stated | ADR 0454 AN3 | as stated | 1 | code verification |
| S1 | b7 | a Shell3 element on three nodes of a Hex8 box: static, modal, stiffness refused naming the first shared node (`s1_n2_n3_refusals_after_f578`, 1086 to 1090) | as stated | ADR 0454 S1 | as stated | 1 | code verification |
| N2 | b7 | the base model solves; the nodal spring taken; `nonlinear::initial_states` taken (the row as ADR 0490 states it); smoothed-aggregation CG and `check_supported()` refused naming Shell3 and `shell3::FOLLOW_UP`; the cyclic constraint refused naming Shell3 (1094 to 1146) | as stated | ADR 0454 N2; its copy after ADR 0490 | as stated | 1 | code verification |
| N3 | b7 | Shell3 block without property refused; shell pressure on Hex8 refused; on Shell3 taken (1158, 1166, 1179) | as stated | ADR 0454 N3 | as stated | 1 | code verification |
| LD1 | b4 | gravity, centrifugal, nodal body force: every nodal force against `t A_e / 12 (2 b_i + b_j + b_k)` summed (1280) | `<= 1e-12` each | ADR 0454 LD1 | `2.61e-16` largest | 3.8e3 | code verification |
| LD2 | b4 | pressure: `abs(sum F - p A n) / (p A)`; nodal moments (1307, 1308) | `<= 1e-12` each | ADR 0454 LD2 | `2.17e-16`; 0 | 4.6e3 | code verification |
| LD3 | b4 | free thermal expansion: translations against `alpha dT (x - x_0)`; membrane forces over `E alpha dT t` (1326, 1333) | `<= 1e-8` each | ADR 0454 LD3 | `5.63e-12`; `4.01e-15` | 1.8e3 | code verification |
| M1 | b4 | `mass_properties` of one element in space: mass, centre, inertia (1350, 1361, 1391) | `<= 1e-12` each | ADR 0454 M1 | `5.07e-16` largest | 2.0e3 | code verification |
| PO1 | b8 | `po1b_shell3_in_the_shell_output`: the cell arrays of `shell_fields` equal `shell::stresses` bit for bit, cell types `[9, 5, 5]` (mixed) and `[5, 5, 5, 5]` (T-P, `sa_shell3_output.rs` 135) | as stated | ADR 0454 PO1, amendment 1 | as stated | 1 | code verification |
| P1 | b5 | SS plate ratios at 0.01 and 0.001 against the prototype (447); N4 and N5 against theirs (457, 469) | `<= 1e-5` each | ADR 0454 P1 | `2.24e-9` largest (N4) | 4.5e3 | code verification |
| P2 to P6 | b5 | cantilever (496), ring (561), cylinder min and max (625, 626), SS plate `f_1` to `f_4` (655), free plates `f_7`, `f_8` (690, 691) against the prototype | `<= 1e-5` each | ADR 0454 P2 to P6 | `8.2e-11` largest | 1.2e5 | code verification |
| B1 | b1 | the 13 digests of a Shell4 plate, a beam cantilever and a Hex8 box against `EXPECTED` of 8c1a4db2 (T-B, `sa_shell3_bits.rs` 172) | all equal | [the tolerance table](../process/tolerances.md), "Bit-identity of default output"; ADR 0454 B1 | 13 of 13 | 1 | unchanged default output |
| K1R | b6 | T-K: the copies of the retired scaffold rows, `k1_shell3_kind_after_f419` and `r2b_to_r4b_refusals_after_f428`, and the other tests of `sa_scaffold.rs` that are not ignored | pass | ADR 0454 B2 (b6); ADR 0884 K1, R2c | pass | 1 | code verification |
| G1 | b1 | `baseline_hashes` passes; the file unchanged | passes | rule 3; ADR 0454 B3 | 3 passed, 1 ignored | 1 | unchanged default output |
| L | b1 | `cargo test -p rcfd-fem --release --lib` | passes | rule 7 | passes | 1 | unchanged default output |
| B9 | b1 | `git diff 06fe2c50 --stat -- crates` at the end lists only `crates/rcfd-fem/tests/sa_shell3.mutation.patch` | as stated | rule 3 (no library or test line changes) | as stated | 1 | unchanged default output |

Clause a1 is this document with ADR 0454. No row is of kind validation: the item claims no agreement with a measured
case.

Beside these, by rule 7: `python scripts/fmt_check.py rcfd-fem` and `cargo clippy -p rcfd-fem --release --all-targets --
-D warnings` (the crate whose `tests/` gets the patch file; no source of it changes), `cargo test -p rcfd-cli --release
--test docs_site`, `python scripts/roadmap_proposals.py check` on the proposal file, and `python scripts/process_report.py
--check`. Each is made once; an output already shown is not made again.

## Negative controls and planned mutations

Controls, ADR 0454's, with its expectations, in T-S:

| Id | Check (test, line) | Expected | Estimate |
|---|---|---|---|
| N1 | the 4 x 4 free plate with `drilling = 0`: Sturm count below `lambda_7 / 4` (709) | `> 6` | 31 |
| N4 | SS plate t/a = 0.001 with `stabilisation = 0` (plain MITC3) (456) | `< 0.95` | 0.8988341458 |
| N5 | the same with the displacement shear and `stabilisation = 0` (468) | `< 0.2` | `2.863e-3` |
| O1 | the one-diagonal cylinder under the default pressure (628), printed | no limit | 0.9027895620 .. 1.0950504406 |

The mutations are ADR 0454's MU1 to MU15, written now against main (lines of 06fe2c50), each by exact text replacement of
text that occurs once in its file (MU6 with the head of `local_mass`, since its line occurs three times). Each site is in a
function that the test of its catcher calls. The catching rows are ADR 0454's registered ones; a mutation is caught if at
least one of them misses. ADR 0454's run found that ISO1 cannot see MU2 (both relabellings are cyclic and keep the
direction of every edge) and that MU3 stops the modal solve before FR1 and FR3; those two rows are therefore not listed
for them, and their other registered catchers stand.

| Id | Mutation (site) | Must be caught by (at least one) |
|---|---|---|
| MU1 (committed, rule 16) | `shell3.rs` 48: `SHEAR_STABILISATION = 0.0` | SS2, P1 |
| MU2 | `shell3.rs` 471: `for q in [i, j]` becomes `for q in [i, i]` (the tying with `beta_i` in place of the average) | PT3 |
| MU3 | `shell3.rs` 611: the drilling factor of Shell3 times `0.0` | SE1 |
| MU4 | `shell3.rs` 621, 622: the membrane rotation removed from the drilling penalty | PT1, SE2 |
| MU5 | `shell3.rs` 289, 291: `beta_y = +theta_x` in the bending rows (`-ny`, `-nx` become `ny`, `nx`) | PT3, SS1 |
| MU6 | `shell3.rs` 656 in `local_mass`: rotary inertia `t^3 / 24` in place of `t^3 / 12` | M1, P5 |
| MU7 | `shell3.rs` 931: pressure `p A / 2` per node | LD2, SS1 |
| MU8 | `shell3.rs` 224: the angle test `if false` | AN1 |
| MU9 | `model.rs` 1457: `check_elements` takes Shell3 on the other paths (`if false && ...`) | N2 |
| MU10 | `shell3.rs` 534: `h` the shortest edge in place of the longest | P1 |
| MU11 | `shell.rs` 1796: `stresses` pushes nothing for a Shell3 element | PT1, PT2, CT2, PO1 |
| MU12 | `shell3.rs` 977: the body load `t A / 4` per node times the mean of the three mid-edge values (lumped) | LD1 |
| MU13 | `thermal.rs` 212: the Shell3 thermal load replaced by zeros | LD3 |
| MU14 | `solid_output.rs` 57: Shell3 mapped to `VTK_QUAD` | PO1 |
| MU15 | `shell.rs` 1633: the block test of `check_shell_model` takes Shell4 only | S1, N3 |

MU1 is committed as `crates/rcfd-fem/tests/sa_shell3.mutation.patch` (made with `git diff`), first line `# expect-fail:
cargo test --release -p rcfd-fem --target-dir target/mutation --test sa_shell3
ss_simply_supported_plate_diagonals_and_locking_controls` (the test of SS2 and P1, which must fail under it: the plain
element locks at 0.8988 of Navier at t/a = 0.001).

The mutations are applied by a script, one at a time, to a single `git archive` copy of the branch head (after the patch
commit) in the scratch folder, the source restored before the next, all built in the copy's `target/mutation` (separate
from the worktree's target, so no mutant binary meets an unpatched run). Before each run the script records `git diff
--stat` of the copy (the copy is made a git repository for this) and stops if the mutated file did not change. For each
`rcfd-fem` mutation, once each: `cargo test -p rcfd-fem --release --target-dir target/mutation --no-fail-fast --test
sa_shell3 --test sa_shell3_bits --test sa_shell_pressure_angle -- --test-threads=1 --nocapture`, then `cargo test -p
rcfd-post --release --target-dir target/mutation --test sa_shell3_output -- --nocapture`; for MU14 the second command only.
The rows that print `MISSED`, the failed assertions and the tests that fail are recorded. A row is caught if it prints
`MISSED` or its test stops (an error or a panic) before printing it. MU1 is applied in the copy by `git apply` of the
committed patch, and its first line's command is run there as well. A mutant that does not compile is not a run and is
reported. Separately, every committed `crates/*/tests/*.mutation.patch` is checked to still apply to the branch head (`git
apply --check`).

## Size

Size (agent): done; 0; 2; 1; 160000

(Expected done: the library and the test files are those on main, where every row of these tests has held at each merge
since F-419 and F-540, and PO1 and the one-diagonal cylinder are registered from the start. Heavy runs: the registered run
and the mutation campaign, both in the background. One question for the maintainer, of scope. Bytes to read: the reading
list 60897, the test files about 75000, the sites and ADR 0884.)

## Decision rule

- **done** for F-419 (the brief's rule): every row of the check table holds in its single registered run with no
  amendment of this registration; the controls N1, N4, N5 as expected; the defaults bit-identical (B1, G1, L, B9); and
  each of MU1 to MU15 caught by a row it must be caught by.
- **partial**: otherwise: a row missed (recorded as a miss with its number and cause, held by rule 2 with its limit intact
  through an amendment), a row met only after an amendment, a row not run, or a mutation not caught.
- **todo**: the Shell3 tests do not compile on main.

A row of ADR 0461 in T-A other than A1 that misses is recorded and makes T-A fail, but it is a row of F-540, not of this
registration; CY1b is read from its own printed row.

## Open questions for the maintainer

1. **The two published devices of ADR 0454 whose papers were not read.** ADR 0454 derived the element from first
   principles except one number, the stabilisation factor `alpha = 0.1`, and named the papers of the edge tying and of the
   stabilisation without having read them (its "What was read", as rule 4 allows where no source could be read). This
   registration runs its checks and does not touch that. Options: (a) leave F-419's verdict to its checks, as the rule
   allows; (b) as (a), and a follow-up item that reads the two papers, locates `alpha` in them and writes a `Sources read`
   addendum for ADR 0454 with a fragment of the reference-data page; (c) hold F-419 partial until (b) is done.
   Recommendation: (b); (c) would hold a done element on a citation that does not change a result. Not taken by this
   agent, since it bears on the scope of the item (rule 6).

## What is not covered

- What ADR 0454 lists under "Limits (not covered)" (L1 to L4), F-539 and F-541.
- The ignored records `po1_shell3_in_the_shell_output_known_miss` and `s1_n2_n3_refusals`, and the other ignored records
  of the files run (rule 2).
- The whole `rcfd-fem`, `rcfd-io` and `rcfd-post` integration suites of ADR 0454's B2 (rule 7: the lead's push script and
  the full run).

## Addendum 1: results (2026-11-30)

Commits: the registration 84db0d41 (alone); the committed mutation MU1, aec18d05 (the patch file only); this addendum with
the proposal file. No library or test file changed, and nothing was amended. The registered run, made once, at aec18d05:
T-S, T-B, T-A, T-P, T-K, G1, L (log `f419-shell3-unamended-scratch/run1.log`); fmt and clippy (`run2.log`).

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| PT1 | `<= 1e-8`; 18 of 18 | `1.7217e-14`; 18 of 18 | yes |
| PT2 | `<= 1e-8` each | `1.7101e-15`; `2.6842e-16` | yes |
| PT3 | `<= 1e-8` | `8.3502e-15` (stresses 18 of 18) | yes |
| PT4 | `<= 1e-8` each | `4.2473e-15`; `8.6934e-13` | yes |
| PT5 | `<= 1e-8` each | `9.3393e-14`; `1.4964e-15` (15 of 15, 3 Shell4) | yes |
| PT6 | `<= 1e-8` each | `4.3862e-14`; `1.3177e-14` | yes |
| SS1 | `<= 2e-2` | `1.8423e-3` (ratio 0.9981577495) | yes |
| SS2 | `<= 3e-2` | `2.5570e-3` (ratio 0.9974430087) | yes |
| SS3 | `<= 1e-2` each | `3.3473e-12`, `2.8534e-12` | yes |
| SS4 | `<= 5e-7` | `3.5266e-7` (c = 0.004062352661) | yes |
| CT1 | `<= 1e-2` | `1.3950e-4` (ratio 0.9998605036) | yes |
| CT2 | `<= 2e-2` each | `1.3056e-6` (elements 14, 15, top and bottom) | yes |
| RG1 | `<= 3e-2` | `8.9346e-4` (ratio 0.9991065415) | yes |
| CY1 | `<= 1e-2` | `1.7586e-3` (range 0.9982414459 .. 1.0016208371) | yes |
| CY1b | `<= 1e-2` | `3.0118e-4` (row A1) | yes |
| FQ1 | `<= 2e-2` each | `1.7088e-3` both diagonals (f_1 48.0684613149 Hz) | yes |
| FR1 | `<= 1e-6`; `> 0` | `1.8545e-7`; f_7 395.4141 Hz | yes |
| FR2 | `<= 1e-4`; `> 0` | `2.2264e-6`; f_7 40.8196 Hz | yes |
| FR3 | `= 6` | 6 and 6 | yes |
| SE1 | `= 6`; `> 1e-7` | 6, `3.7847e-6` (t = 0.01); 6, `7.0566e-6` (t = 0.1) | yes |
| SE2 | `<= 1e-12`; exact | `2.1008e-16`, `1.6733e-16`; symmetric bit for bit | yes |
| ISO1 | `<= 1e-12` | `8.4030e-16` largest | yes |
| AN1 | as stated | three refusals of element 1, `0.9000 deg`, `limit 1 deg` | yes |
| AN2 | solves | solves | yes |
| AN3 | as stated | refused, key `geometry`, element 1 | yes |
| S1 | as stated | three refusals naming node 2 | yes |
| N2 | as stated | the eight rows as stated | yes |
| N3 | as stated | the three rows as stated | yes |
| LD1 | `<= 1e-12` each | `2.3067e-16`, `2.6085e-16`, `2.0549e-16` | yes |
| LD2 | `<= 1e-12` each | `2.1707e-16`; 0 | yes |
| LD3 | `<= 1e-8` each | `5.6298e-12`; `4.0112e-15` | yes |
| M1 | `<= 1e-12` each | `2.2204e-16`, `1.0344e-16`, `5.0674e-16` | yes |
| PO1 | as stated | arrays bit-equal on both models; types `[9, 5, 5]` and `[5, 5, 5, 5]` | yes |
| P1 | `<= 1e-5` each | `1.6497e-11`, `5.3491e-11`; N4 `2.2403e-9`, N5 `7.0391e-8` | yes |
| P2 to P6 | `<= 1e-5` each | largest `8.1733e-11` (P4 max) | yes |
| B1 | all equal | 13 of 13 digests equal `EXPECTED` | yes |
| K1R | pass | `sa_scaffold`: 9 passed, 32 ignored, 0 failed (K1 and R2c met) | yes |
| G1 | passes | 3 passed, 1 ignored (its own record); the file unchanged | yes |
| L | passes | 17 passed, 1 ignored (its own record) | yes |
| B9 | as stated | `git diff 06fe2c50 --stat -- crates`: the patch file only (14 lines) | yes |

| Control | Expected | Measured | As expected |
| --- | --- | --- | --- |
| N1 | `> 6` | 31 | yes |
| N4 | `< 0.95` | 0.8988341458 | yes |
| N5 | `< 0.2` | `2.8630787985e-3` | yes |
| O1 | printed | 0.9027895620 .. 1.0950504406 | observation |

T-S: 11 passed, 1 ignored. T-A: `cy_angle_weighted_cylinder` passed, every row of ADR 0461 in it met. T-P: 1 passed, 1
ignored. `python scripts/fmt_check.py rcfd-fem`: 386 target files in 10 batches, exit 0. `cargo clippy -p rcfd-fem
--release --all-targets -- -D warnings`: exit 0. All 126 committed `crates/*/tests/*.mutation.patch` files apply to the
branch head (`git apply --check`), the new one included, each with its `# expect-fail:` line.

**Mutations** (one `git archive` copy of aec18d05, `mutate.py` and `mutate_mu1.sh` in the scratch folder, target
`target/mutation` in the copy; `git diff --stat` of the copy showed the mutated file changed before each run; no mutant
failed to compile; each run once; logs `mut_MU*.log`; the copy's `target/mutation` deleted afterwards):

| Id | Must be caught by | Caught by (registered rows that missed) | As registered |
| --- | --- | --- | --- |
| MU1 (committed) | SS2, P1 | SS2 (`1.0117e-1`), P1, P2 to P6; the patch's own command failed (exit 101) | yes |
| MU2 | PT3 | PT3, PT4, PT6, SS1, SS2, CT1, CT2, RG1, CY1, FQ1, P1 to P5 | yes |
| MU3 | SE1 | SE1 (both thicknesses), AN2, N2 (singular stiffness); PO1 (singular stiffness) | yes |
| MU4 | PT1, SE2 | PT1, PT5, SE2 | yes |
| MU5 | PT3, SS1 | PT3, PT4, PT6, SS1 to SS3, CT1, CT2, RG1, FQ1, SE1, ISO1, N4, P1 to P6 | yes |
| MU6 | M1, P5 | M1 (inertia), P5, P6 | yes |
| MU7 | LD2, SS1 | LD2, SS1, SS2, CY1, N4, P1, P4 | yes |
| MU8 | AN1 | AN1 (three refusals) | yes |
| MU9 | N2 | N2 (`check_supported`) | yes |
| MU10 | P1 | P1 to P6 | yes |
| MU11 | PT1, PT2, CT2, PO1 | PT1 to PT6 (stresses of 0 elements), CT2 (panic, index out of bounds), PO1 | yes |
| MU12 | LD1 | LD1 (all three loads) | yes |
| MU13 | LD3 | LD3 (translations) | yes |
| MU14 | PO1 | PO1 (the writer refused 6 indices for a 4-node cell) | yes |
| MU15 | S1, N3 | S1 (three paths), N3 (block without property) | yes |

Rows of ADR 0461 in T-A (NC1, P1 of CY4, and others) also missed under several mutations; they are F-540's and not
counted.

**Deviations.** None in a registered check, limit or test. The mutation campaign ran at the same time as the end of the
registered run, in its own copy and target. What was not run: the ignored records (rule 2) and the whole integration
suites of ADR 0454's B2 (rule 7, the lead's). `cargo test -p rcfd-cli --release --test docs_site`, `python
scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check` are run after this addendum is
committed; their results are in the report to the lead.

Size (actual): done; 0; 2; 1; 170000

**Decision by the registered rule: done.** Every row of the check table holds in its single registered run with no
amendment (PO1 and CY1b registered from the start); N1, N4, N5 as expected; the defaults bit-identical (B1, G1, L, B9);
each of MU1 to MU15 caught by a row it had to be caught by, MU1 by SS2 and P1.

### Open questions for the maintainer

Question 1 of the registration stands as written there, with its recommendation (b). Nothing new came up in the runs.

## For the lead: roadmap entries

> Proposed status: done.

> ADR 0911, 2026-11-30, done: ADR 0454's checks run again on main as registered, the .vtu check (po1b) and the one-diagonal cylinder on the angle-weighted pressure of F-540 from the start, no amendment and no change of library or test; patch tests within 9.3e-14 (limit 1e-8), SS plate 1.84e-3 and 2.56e-3 of Navier (limits 2e-2, 3e-2), diagonals 3.3e-12, cantilever 1.40e-4, pinched ring 8.93e-4, cylinder 1.76e-3 checkerboard and 3.01e-4 one-diagonal opt-in (limit 1e-2), first frequency 1.71e-3, free plate 1.85e-7 (limit 1e-6), six zero eigenvalues, small angle refused; 13 default digests and baseline_hashes unchanged; MU1 to MU15 caught (MU1 committed).

## Answers of the maintainer (2026-11-30), written by the lead

Taken by the lead on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always): the open question: option (b). F-1019 reads the papers behind the MITC3 tying and the shear stabilisation and adds a Sources read addendum to ADR 0454.

Merged at 003cba28.
