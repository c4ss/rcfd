# ADR 0892: F-513 registration: ADR 0426's checks of beams on the transformation path, run as registered with no amendment, its eighth mutation declared equivalent for its own tests and ADR 0429's check registered from the start as its catcher

Status: **REGISTERED 2026-11-30, written before any code of F-513 under this registration and before any run of its
checks.** Before this text nothing of this registration was written, compiled or run: the files under "What was read"
were read, and the estimates below are ADR 0426's and ADR 0429's measured numbers from their Addenda 1, not measured
again. Results go in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f513-beams-transformation-unamended.md` ([the brief](briefs/f513-beams-transformation-unamended.md)) and
follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch
`f513-beams-transformation-unamended`, at the brief's commit 6c5afecb (equal to `origin/main` when this was written).
Scratch folder `E:/projects/cfd/w49i-work/f513-beams-transformation-unamended-scratch`. This is a further registration of
roadmap item F-513; its parent is [ADR 0426](0426-f513-registration-beams-on-the-transformation.md), whose checks it runs
again, and it registers the check of [ADR 0429](0429-f518-registration-beam-entry-refusal.md) (F-518) as the catcher of
ADR 0426's mutation MU7.

## The item and the lead's decision

The acceptance of F-513 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. A cantilever beam joined to a solid block by a rigid set on a face of the block gives the beam's tip deflection plus the block's compliance within the registered limit; a nodal spring on a rotation gives k_theta theta = M within 1e-10; the modal analysis of a beam held by a rigid set has the frequencies of the equivalent clamped beam within the registered limit; the free rigid motions count takes rotational unknowns.

Its gap: "The acceptance clauses are met. The eighth mutation (the beam check left out of the transformation entry) is not
observable because assembly repeats the check; mutation MU7 was caught by ADR 0429 (F-518). Only the maintainer's decision
that the item is done remains."

The lead's decision of 2026-11-29 (in the brief): ADR 0426's checks are run again on main, with the eighth mutation (MU7
of ADR 0426, the beam check left out of the transformation entry; the eighth in the roadmap note's count, which lists it
last) declared equivalent before any run with its reason, outside the decision rule, as
[ADR 0877](0877-f622-registration-adr-0557-checks-run-unamended.md) did, and ADR 0429's check registered from the start as
MU7's catcher, with no amendment, as [ADR 0855](0855-f683-registration-adr-0611-checks-run-unamended.md),
[ADR 0856](0856-f633-registration-adr-0567-checks-run-unamended.md) and
[ADR 0874](0874-f528-registration-adr-0543-checks-run-unamended.md) did for F-683, F-633 and F-528, on the maintainer's
standing instruction of 2026-11-26 (go with the recommended option always). What ADR 0426 lists as not covered is not
this work's (the brief).

ADR 0426's clauses and readings are kept: **a1** a cantilever joined to a Hex8 block by a rigid set on its `xmax` face, tip
= the cantilever closed form plus the rigid face motion of an independent solid-only solve (reading (a1) and arithmetic 2
and 3 of ADR 0426); **a2** a nodal spring on `theta_z`, `k_theta theta = M` within `1e-10`; **a3** a beam held by a rigid
set on a fixed block, frequencies of the clamped beam on the elimination path; **a4** `free_rigid_motions` counts with
rotational unknowns; and the brief's **b1** (solid-only models give the same bits), **b2** (the `BeamSolidNode` refusal of
a node shared directly stays) and **b3** (linear constraints on rotations).

Disclosed: this run is not blind. ADR 0426's Addendum 1 gives the value of every check below, and ADR 0429's Addendum 1
the result of E1 to E8 and of MU7 against them. The library has changed since at sites beside these (among others ADR 0457
and ADR 0462, the materials and cyclic axes in the entry check; ADR 0556, ADR 0595 and ADR 0744, shells and beams in the
cyclic constraint; ADR 0473, F-420, the centrifugal load on beams), and the `si_beam.rs` copy of ADR 0426's retired row was
carried forward by F-420. The point of this registration is that every row runs once on main with its limit as registered,
and that MU7 is registered from the start with the check that observes it.

## What was read

AGENTS.md; the rules (version 6, in full); the brief (in full); ADR 0426 in full (the acceptance and its readings,
arithmetic 1 to 7, the design D1 to D5, the checks J1 to J4, K1, K2, L1 to L3, M1 to M3, Z1 to Z6, S2, R1, B1 to B3, the
controls N1, N3, N4, the mutations MU1 to MU8, the decision rule, amendment 1, Addendum 1 with the diagnosis of MU7 and its
remaining questions); ADR 0429 in full (E1 to E8, MU7 and its variants, Addendum 1); ADR 0888 and ADR 0877 for the form;
on main: `crates/rcfd-fem/tests/si_beam_transformation.rs` in full (698 lines), `crates/rcfd-fem/tests/si_beam_entry_refusal.rs`
in full (156 lines), `crates/rcfd-fem/tests/si_beam.rs` lines 1085 to 1176 (`n2_n3_other_paths_and_invalid_data_after_f420`)
and the names and `#[ignore]` lines of its tests; `crates/rcfd-fem/src/mpc.rs` lines 640 to 690 (the rigid-set rows of
`transformation`, D1), 1354 to 1398 (`check_transformation_model`, D2), 1425 to 1480 (`solve_static_mpc` to its
assembly) and 1748 to 1780 (`modal_analysis_mpc` to its assembly); `crates/rcfd-fem/src/free_motions.rs` lines 70 to 110
(`field_at`, `rigid_field`) and 240 to 290 (the rigid-set rows, D3); `crates/rcfd-fem/src/model.rs` lines 1376 to 1381
(`check_elements_supported_with_materials`, which calls `beam::check_beam_model`), 1408 to 1450 (`check_elements`) and 1539
to 1555; `crates/rcfd-fem/src/assemble.rs` lines 187 to 199 (`stiffness_with_materials` repeats the element check); the
tolerance table [tolerances.md](../process/tolerances.md); the list of committed `*.mutation.patch` files under
`crates/rcfd-fem/tests/` (none for `si_beam_transformation`, `si_beam_entry_refusal` or `si_beam`); the F-513 and F-518
entries of the roadmap (by a script).

Changes on main since ADR 0426 that bear on its rows, none by this work:

1. The entry check of D2 is now `check_transformation_model` (mpc.rs line 1360), whose first line (1362) is
   `model.check_supported_with_materials()?;` (ADR 0457 D2), in place of `check_supported_with_beams`; it reaches
   `beam::check_beam_model` through `check_elements_supported_with_materials` (model.rs line 1378). The Cyclic refusal of
   D2 is now the branch `if has(Beam2) && !shells` of line 1372 (ADR 0556, 0595, 0744: with the shells option of the cyclic
   constraint Beam2 is taken); a cyclic constraint without that option, as N3 builds it, is still refused naming
   `beam::FOLLOW_UP`. These are the sites of MU7 and MU8 below.
2. The `si_beam.rs` copy of ADR 0426 (`n2_n3_other_paths_and_invalid_data_after_transformation_landed`) is an ignored
   record since ADR 0473 (F-420); R1 lives on main in `n2_n3_other_paths_and_invalid_data_after_f420` (line 1099), with its
   limit `1e-10` unchanged. That copy is run here (test T6); its other rows (ADR 0417's, 0422's and 0473's) are recorded with
   B2, not as checks of F-513. The ignored records of `si_beam.rs` are not run.

No clause lacks a test on main, so no new test is written.

## Design

No library change and no test change. The design is ADR 0426's (D1 the rows `theta_c - w_c = 0` at a six-unknown node of a
rigid set; D2 the entry check of `solve_static_mpc` and `modal_analysis_mpc`; D3 the rotations of the rigid fields in
`free_motions`; D4 nothing else needed; D5 the bits), derived there from the kinematics of a rigid body under a small
rotation (its arithmetic 1) and the Euler-Bernoulli clamped-free frequency equation (its arithmetic 6), both from first
principles. The code is the library on main and the test files on main, none changed.

### The eighth mutation, declared equivalent for ADR 0426's tests now, before any run

ADR 0426's MU7 ("`check_beam_model` not called on the transformation entry") is declared **equivalent for
`si_beam_transformation.rs`**: the transformation path's assembly `assemble::stiffness_with_materials` (assemble.rs line
197, called by `solve_static_mpc` at mpc.rs line 1477 and by `modal_analysis_mpc` at line 1778) calls
`check_elements_supported_with_materials`, which calls `beam::check_beam_model` (model.rs line 1378), so a beam node shared
with a solid is refused with the same `BeamSolidNode` whatever the entry check does, on every model of S2, whose
constraints build a valid transformation. This is ADR 0426's own diagnosis, and the code on main still has it. MU7 is run
once against S2 as a record (expected: not caught) and that record is outside the decision rule. Its catcher is
registered now: ADR 0429's E1, E2, E3, E7, E8 (`si_beam_entry_refusal.rs`), whose models carry a constraint set that fails
in or before `transformation`, so the error that replaces `BeamSolidNode` under the mutant is raised before assembly (ADR
0429's derivation, read again against mpc.rs lines 1425 to 1480 and 1748 to 1780: the order validate, entry check, the
zero-values loops (modal), `transformation`, assembly is unchanged). MU7 enters the decision rule through these rows.

## Checks

The registered run is made once, in the worktree with `CARGO_TARGET_DIR` set to the scratch folder's `target`, after the
commit of the mutation patch:

`cargo test -p rcfd-fem --release --no-fail-fast --test si_beam_transformation --test si_beam_entry_refusal --test si_beam --test si_scaffold_bits -- --test-threads=1 --nocapture`

then once each `cargo test -p rcfd-fem --release --lib` (B2) and `cargo test -p rcfd-api --release --test
baseline_hashes` (B3). Ignored tests are not run (rule 2 holds them): the four records of retired rows in `si_beam.rs`.

ADR 0426's B2 ran every `rcfd-fem` test; rule 7 of version 6 does not let an agent run a whole crate's integration tests,
so B2 is registered here as the named files that exercise this code (`si_beam.rs` with every F-391 test and the R1 copy,
`si_beam_entry_refusal.rs`) and `--lib`; the rest is the lead's push script and the full run.

Every limit is ADR 0426's (or ADR 0429's for E1 to E8), unchanged. Estimates are their measured numbers; margins are limit
over estimate, or estimate over limit for a lower bound. Tests: T1 `j1_to_j4_n1_beam_joined_to_a_block_by_a_rigid_set`,
T2 `k1_k2_l1_to_l3_springs_and_linear_constraints_on_rotations`, T3 `m1_m2_m3_modes_of_a_beam_held_by_a_rigid_set`, T4
`z1_to_z6_free_rigid_motions_with_rotations`, T5 `s2_n3_n4_refusals` (all `si_beam_transformation.rs`); T6
`si_beam.rs::n2_n3_other_paths_and_invalid_data_after_f420`; T7 `si_beam_entry_refusal.rs::e1_to_e8_entry_refusal_before_the_transformation`.
Each row is printed by the line given with `met` or `MISSED`, and each test asserts at its end that none missed.

| Id | Clause | Check (test, line) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| J1 | a1 | joined tip translation and rotation against `t + w x (x_tip - x_R) + u_cant`, `w + theta_cant` from the solid-only solve, relative to the largest of each (T1, 224, 229) | `<= 1e-8` each | the acceptance ("the registered limit"), ADR 0426 J1; tolerance table, "Same discrete problem by two routes" | `3.9e-14` | 2.6e5 | code verification |
| J2 | a1 (stronger) | block nodes; reference translation; reference rotation, joined against solid-only (T1, 246, 248, 249) | `<= 1e-8` | ADR 0426 J2 | `4.3e-14` | 2.3e5 | code verification |
| J3 | a1 | the reference point at the face corner: tip translation and rotation against J1's (T1, 254, 259) | `<= 1e-8` | ADR 0426 J3 | `3.7e-14` | 2.7e5 | code verification |
| J4 | a1 | reaction forces and moments at `xmin` balance the tip loads (T1, 276, 277) | `<= 1e-10` | ADR 0426 J4 | `4.5e-14` | 2.2e3 | code verification |
| N1 | control (a1) | the joined tip against the cantilever alone (T1, 283) | `> 0.1` | ADR 0426 N1 | `0.376` | 3.8 | code verification |
| K1 | a2 | spring at the root, moment at the root: `abs(k_theta theta - M) / abs(M)`; spring force `abs(S + M) / abs(M)` (T2, 327, 346) | `<= 1e-10` each | the acceptance of F-513 | `1.9e-15` | 5.3e4 | code verification |
| K2 | a2 (stronger) | moment at the tip: `k_theta theta_root = M`, tip rotation, tip deflection against ADR 0426 arithmetic 4 (T2, 327, 334, 339) | `<= 1e-10` each | ADR 0426 K2 | `2.1e-15` | 4.8e4 | code verification |
| L1 | b3 | the root clamp as six `Linear` rows against `Constraint::displacement` (elimination path), translations and rotations (T2, 367) | `<= 1e-12` | ADR 0426 L1; tolerance table, "Same discrete problem by two routes" (rounding only) | `0` | unbounded | code verification |
| L2 | b3 | guided tip by `Linear theta_z(tip) = 0`: tip deflection, constraint moment (T2, 385, 393) | `<= 1e-10` each | ADR 0426 L2 | `6.7e-16` | 1.5e5 | code verification |
| L3 | b3 | `Linear theta_z(tip) = theta_0`: tip deflection, constraint moment (T2, 407, 412) | `<= 1e-10` each | ADR 0426 L3 | `1.7e-15` | 5.9e4 | code verification |
| M1 | a3 | the six lowest frequencies of the held beam against the clamped beam on the elimination path (T3, 539) | `<= 1e-8` each | the acceptance ("the registered limit"), ADR 0426 M1; tolerance table, "Same discrete problem by two routes" | `0` | unbounded | code verification |
| M2 | a3 (stronger) | the five lowest frequencies of the held beam against the Euler-Bernoulli cantilever, both planes (T3, 557) | `<= 5e-3` each | ADR 0426 M2 (its arithmetic 6: shear, rotary inertia, discretisation) | `2.2e-3` | 2.3 | code verification |
| M3 | a3 | `rigid_free == false`; `free_rigid_motions` count 0 of the held beam (T3, 564, 566) | exact | ADR 0426 M3 | false; 0 | 1 | code verification |
| Z1 | a4 | free beam: count 6 (T4, 582) | exact | ADR 0426 Z1 (arithmetic 7) | 6 | 1 | code verification |
| Z2 | a4 | root translations prescribed, spring on `theta_z`: count 2 (T4, 590) | exact | ADR 0426 Z2 | 2 | 1 | code verification |
| Z3 | a4 | root translations, `Linear theta_x`, prescribed `theta_y`: count 1 (T4, 596) | exact | ADR 0426 Z3 | 1 | 1 | code verification |
| Z4 | a4 | the joined model without the clamp: count 6 (T4, 602) | exact | ADR 0426 Z4 | 6 | 1 | code verification |
| Z5 | a4 | the joined model: count 0 (T4, 604) | exact | ADR 0426 Z5 | 0 | 1 | code verification |
| Z6 | a4 | the free fields of Z1 in the null space of the beam stiffness, `max abs(K X c) / (max abs(K) max abs(X c))` (T4, 615) | `<= 1e-12` | ADR 0426 Z6 | `3.7e-19` | 2.7e6 | code verification |
| S2 | b2 | the beam node shared with the block, rigid set on `xmax`: `solve_static`, `modal_analysis`, `solve_static_mpc`, `modal_analysis_mpc` refused with `BeamSolidNode` naming the node (T5, 656, 658, 661, 663) | exact | ADR 0426 S2 and amendment 1 | node 2 named by all four | 1 | code verification |
| N3 | control | a beam model with a `Constraint::Cyclic` (no shells option) on `solve_static` and `modal_analysis`: `NotYetSupported { variant: "Cyclic", package: beam::FOLLOW_UP }` (T5, 677, 679) | exact | ADR 0426 N3 | as stated | 1 | code verification |
| N4 | control | the joined model on `nonlinear::initial_states` (Beam2 refused naming `beam::FOLLOW_UP`) and with the preconditioned CG (`InvalidValue { key: "solver" }`) (T5, 685, 692) | exact | ADR 0426 N4 | as stated | 1 | code verification |
| R1 | (retired row) | the `si_beam` copy: the one-element model with the tip spring solves on the transformation; `abs(sum R_root + S_tip + F) / abs(F)` (T6, 1099) | `<= 1e-10` | ADR 0426 R1 | `6.5e-14` | 1.5e3 | code verification |
| E1 | MU7's catcher (b2) | `solve_static_mpc`, shared model, contradictory set A: `BeamSolidNode` naming the node (T7, 102) | exact | ADR 0429 E1 | node 2 | 1 | code verification |
| E2 | MU7's catcher | `modal_analysis_mpc`, shared, set A (T7, 108) | exact | ADR 0429 E2 | node 2 | 1 | code verification |
| E3 | MU7's catcher | `modal_analysis_mpc`, shared, cancelling set B (T7, 114) | exact | ADR 0429 E3 | node 2 | 1 | code verification |
| E4 | control | `solve_static_mpc`, control (no shared node), set A: "contradicts" (T7, 122) | exact | ADR 0429 E4 | as stated | 1 | code verification |
| E5 | control | `modal_analysis_mpc`, control, set A: "takes zero values only" (T7, 128) | exact | ADR 0429 E5 | as stated | 1 | code verification |
| E6 | control | `modal_analysis_mpc`, control, set B: "cancel to zero" (T7, 134) | exact | ADR 0429 E6 | as stated | 1 | code verification |
| E7 | MU7's catcher | `solve_static_mpc`, shared, set B (T7, 140) | exact | ADR 0429 E7 | node 2 | 1 | code verification |
| E8 | MU7's catcher | the fields of E1's error equal those of `beam::check_beam_model` (T7, 150) | exact | ADR 0429 E8 | (2, 2, 1) | 1 | code verification |
| B1 | b1 | `si_scaffold_bits.rs` passes unedited | pass | rule 3; ADR 0426 B1 | pass | 1 | unchanged default output |
| B2 | b1, b2 | every non-ignored test of `si_beam.rs` (every F-391 test, T6 with its rows of ADR 0417, 0422, 0426 and 0473) and of `si_beam_entry_refusal.rs`, and `rcfd-fem --lib` pass unedited | pass | rule 3; ADR 0426 B2 | pass | 1 | unchanged default output |
| B3 | b1 | `cargo test -p rcfd-api --release --test baseline_hashes` | pass | rule 3; ADR 0426 B3 | pass | 1 | unchanged default output |
| B4 | b1 | `git diff 6c5afecb --stat -- crates` lists only the committed mutation patch | as stated | rule 3 | as stated | 1 | unchanged default output |

No row is of kind validation: F-513 claims no agreement with a measured case.

Beside these, by rule 7: `python scripts/fmt_check.py rcfd-fem` and `cargo clippy -p rcfd-fem --release --all-targets --
-D warnings` (the crate whose `tests/` gets the patch file; no source of it changes), `cargo test -p rcfd-cli --release
--test docs_site` (this ADR is under `docs/`), `python scripts/roadmap_proposals.py check` on the proposal file, and
`python scripts/process_report.py --check`. Each is made once; an output already shown is not made again.

## Negative controls and planned mutations

Controls inside the tests: ADR 0426's N1, N3, N4 and ADR 0429's E4 to E6 (rows above).

The mutations are ADR 0426's eight, written now against main (line numbers of 6c5afecb). "Caught" means that a row it
must be caught by prints `MISSED`, or that a test holding such a row fails at an `unwrap` of the mutated call before the
row prints (recorded as such).

| Id | Mutation (site) | Must be caught by (at least one) |
|---|---|---|
| MU1 | the rotation rows of D1 left out: `mpc.rs` line 665 `if dofs.components(node) == 6 {` to `if false && dofs.components(node) == 6 {` | J1, M1 |
| MU2 (committed, rule 16) | rotation rows `theta + w = 0`: `mpc.rs` line 674 `(w0 + comp, -1.0)` to `(w0 + comp, 1.0)` | J1, J2 |
| MU3 | rotation row of component `c` tied to `w_(c+1)`: line 674 `(w0 + comp, -1.0)` to `(w0 + (comp + 1) % 3, -1.0)` | J1 |
| MU4 | `free_motions`: rotation components of the fields read as 0: `free_motions.rs` line 81 `return if j == comp { 1.0 / length } else { 0.0 };` to `return 0.0;` | Z2, Z3, Z6 |
| MU5 | `free_motions`: the rigid-set rotation row with `+ w_ref`: line 282 `(-1.0, w_ref[comp])` to `(1.0, w_ref[comp])` | Z4 |
| MU6 | `free_motions`: rotation value `l` for `1 / l`: line 81 `1.0 / length` to `length` | Z6 |
| MU7 | the beam check left out of the transformation entry: `mpc.rs` line 1362 `model.check_supported_with_materials()?;` removed (the line through which `check_transformation_model` reaches `check_beam_model`; ADR 0429's MU7 at today's site) | E1, E2, E3, E7, E8 (registered from the start; S2 is a record, see the design) |
| MU8 | the Cyclic refusal of D2 removed: line 1372 `if has(crate::mesh::ElementKind::Beam2) && !shells {` to `if false && has(crate::mesh::ElementKind::Beam2) && !shells {` | N3 |

MU7 against S2 (T5) is a record, expected not caught, outside the decision rule (declared equivalent above). ADR 0429's
variants MU7a to MU7c are F-518's and are not run here.

MU2 is committed as `crates/rcfd-fem/tests/si_beam_transformation.mutation.patch` (made with `git diff`), first line
`# expect-fail: cargo test --release -p rcfd-fem --target-dir target/mutation --test si_beam_transformation j1_to_j4_n1_beam_joined_to_a_block_by_a_rigid_set`.

The mutations are applied by a script, one at a time, to a single `git archive` copy of the branch head (after the patch
commit) in the scratch folder, the source restored before the next and its change checked by `git diff --stat` in the
copy before each build, all built in the copy's `target/mutation`. For each, `si_beam_transformation`,
`si_beam_entry_refusal` and `si_beam` are run once with `--no-fail-fast -- --test-threads=1 --nocapture`, and the rows
that print `MISSED` and the tests that fail are recorded. MU2 is applied in the copy by `git apply` of the committed patch,
and its first line's command run there as well. A mutant that does not compile is reported as not run, not as caught.
Separately, every committed `crates/*/tests/*.mutation.patch` is checked to still apply to the branch head (`git apply
--check`).

## Size

Size (agent): done; 0; 0; 0; 90000

(Expected done: the library and the tests are those whose rows ADR 0426 and ADR 0429 met, and MU7 was caught by ADR 0429's
rows. No further registration. No heavy run: the files ran in under a second in release; the mutation builds rebuild
`rcfd-fem` in one copy eight times. No question for the maintainer expected beyond scope notes. Bytes to read: the brief's
51723, the three test files and the library sites.)

## Decision rule

- **done** for F-513: every clause (a1 to a4, b1 to b3: every row J1 to B4 above, E1 to E8 included) holds in its
  registered run with no amendment of this registration, the defaults are bit-identical (B1, B3, B4), and each of MU1 to
  MU8 is caught by at least one of the registered checks it must be caught by (MU7 by E1, E2, E3, E7 or E8).
- **partial**: otherwise: a row missed (recorded as a miss with its number and its cause; by rule 2 it would be held as a
  `*_known_miss` record with its limit intact, which needs an amendment, and the item stays partial), a row met only
  after an amendment, a row not run, or a mutation not caught by a row it must be caught by (a mutant that does not
  compile counts as not caught).
- **todo**: the test files could not be run.

The record of MU7 against S2 does not enter the rule.

## What is not covered

- What ADR 0426 lists under "Limits (not covered)": beams on the cyclic (other than by the shells option of later items),
  harmonic, transient, rotating, buckling, geometric-stiffness and nonlinear paths; pinned joints in a rigid set; a beam
  node shared directly with a solid (refused); foundations on beams; the preconditioned CG on the transformation.
- ADR 0429's variants MU7a to MU7c (F-518's, done).
- The rows of the whole `rcfd-fem` integration suite beyond the named files (rule 7; the lead's gate).

## Addendum 1: results (2026-11-30)

Commits: the registration b5d4ebce (alone); the committed mutation MU2, 03f06dff (the patch file only); this addendum
with the proposal file. No library file and no existing test changed, and nothing was amended. The registered run, made
once, at 03f06dff (log `f513-beams-transformation-unamended-scratch/run1.log`, exit 0, no row printed `MISSED`):
`si_beam` 9 passed, 4 ignored (the records, not run); `si_beam_entry_refusal` 1 passed; `si_beam_transformation` 5
passed; `si_scaffold_bits` 2 passed. Every number below is the one that run printed.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| J1 | `<= 1e-8` | translation `3.5969e-14`, rotation `3.9017e-14` | yes |
| J2 | `<= 1e-8` | block nodes `4.2573e-14`, reference translation `4.1513e-14`, reference rotation `4.2046e-14` | yes |
| J3 | `<= 1e-8` | translation `3.6934e-14`, rotation `3.5820e-14` | yes |
| J4 | `<= 1e-10` | forces `2.6358e-14`, moments `4.5186e-14` | yes |
| N1 | `> 0.1` | `0.37628` | yes |
| K1 | `<= 1e-10` | `k_theta theta = M` `1.8948e-15`; spring force `1.8948e-15` | yes |
| K2 | `<= 1e-10` | `k_theta theta_root = M` `2.0843e-15`; tip rotation `1.3281e-15`; tip deflection `1.6444e-15` | yes |
| L1 | `<= 1e-12` | translations `0`, rotations `0` (bit-equal) | yes |
| L2 | `<= 1e-10` | deflection `6.7276e-16`; constraint moment `3.6380e-16` | yes |
| L3 | `<= 1e-10` | deflection `2.1684e-16`; constraint moment `1.7324e-15` | yes |
| M1 | `<= 1e-8` | `0` for each of the six (bit-equal: 8.1532, 16.302, 51.071, 101.97, 142.89, 279.72 Hz) | yes |
| M2 | `<= 5e-3` | `7.9688e-5`, `3.1878e-4`, `5.5260e-4`, `2.2108e-3`, `1.2974e-3` | yes |
| M3 | exact | `rigid_free` false; count 0 | yes |
| Z1 to Z5 | 6, 2, 1, 6, 0 | 6, 2, 1, 6, 0 | yes |
| Z6 | `<= 1e-12` | `3.6957e-19` | yes |
| S2 | exact | `BeamSolidNode { node: 2, beam: 2, solid: 1 }` on all four entry points | yes |
| N3 | exact | `NotYetSupported { variant: "Cyclic", location: "constraint 0, a model with Beam2", package: beam::FOLLOW_UP }` on both | yes |
| N4 | exact | `NotYetSupported` Beam2 naming `beam::FOLLOW_UP`; `InvalidValue { key: "solver" }` | yes |
| R1 | `<= 1e-10` | `6.4681e-14` | yes |
| E1, E2, E3, E7 | exact | `BeamSolidNode { node: 2, beam: 2, solid: 1 }` each | yes |
| E4, E5, E6 | exact | "contradicts", "takes zero values only", "cancel to zero" | yes |
| E8 | exact | (2, 2, 1) both | yes |
| B1 | pass | 2 passed (26 digests equal) | yes |
| B2 | pass | `si_beam` 9 passed (ADR 0422's gravity row `1.9950e-13` and ADR 0473's D1 row `1.4199e-14` in T6, limit `1e-12`, met); `si_beam_entry_refusal` 1 passed; `rcfd-fem --lib` 17 passed, 1 ignored (its own) | yes |
| B3 | pass | `baseline_hashes` 3 passed, 1 ignored (its own) | yes |
| B4 | as stated | `git diff 6c5afecb --stat -- crates`: the patch file only (14 lines) | yes |

`python scripts/fmt_check.py rcfd-fem`: 386 target files in 10 batches, exit 0. `cargo clippy -p rcfd-fem --release
--all-targets -- -D warnings`: clean. All 107 committed `crates/*/tests/*.mutation.patch` files apply to 03f06dff (`git
apply --check`).

**Mutations** (one `git archive` copy of 03f06dff, `mutate.py`, target `target/mutation` in the copy; before each build
`git diff --stat` showed the one changed file, and one `Compiling rcfd-fem` appears in each log, so every mutant
compiled; the copy's source clean after each restore; `mut_MU*.log` in the scratch folder; each run once with
`--no-fail-fast`):

| Id | Must be caught by | Caught by | As registered |
| --- | --- | --- | --- |
| MU1 | J1, M1 | J1 (the joined solve fails at its `unwrap`: `SingularStiffness` at a root rotation, node 68 component 3), M1 (`1.0`, `1.0`, `1.0`, `0.649`, `0.500`, `0.586`), M2, M3 (`rigid_free` true) | yes |
| MU2 | J1, J2 | J1 `0.140` / `0.0509`, J2 (`1.81`, `1.62`, `1.82`), J4 `2.02`; the committed patch's own command in the copy exits 101 | yes |
| MU3 | J1 | J1 `0.113` / `0.0774`, J2, J4 | yes |
| MU4 | Z2, Z3, Z6 | Z2 (3), Z3 (3), Z4 (3), Z6 `1.61e-2` | yes |
| MU5 | Z4 | Z4 (3), alone | yes |
| MU6 | Z6 | Z4 (3), Z6 `1.21e-2` | yes |
| MU7 | E1, E2, E3, E7, E8 | E1 (the contradiction), E2 (the zero-values refusal), E3 and E7 (cancel to zero), E8 (no fields); S2's four rows met (the record, as declared, outside the rule) | yes |
| MU8 | N3 | N3 (both: a cyclic boundary error in place of the refusal) | yes |

**Deviations.** None: no amendment, no limit changed, no test edited, ignored or run again. `cargo test -p rcfd-cli
--release --test docs_site`, `python scripts/roadmap_proposals.py check` and `python scripts/process_report.py --check`
are run after this addendum is committed, and their results are in the report to the lead (an ADR is not edited after
its commit).

What was not run: the ignored records of `si_beam.rs` (rule 2, as registered); the rest of the `rcfd-fem` integration
suite (rule 7, as registered); ADR 0429's MU7a to MU7c (F-518's, as registered).

Size (actual): done; 0; 0; 0; 95000

**Decision by the registered rule: done.** Every row J1 to B4, E1 to E8 included, holds in the one registered run with no
amendment of this registration; the defaults are bit-identical (B1, B3, B4); each of MU1 to MU8 is caught by a registered
check it had to be caught by, MU7 by ADR 0429's E1, E2, E3, E7 and E8, registered from the start as its catcher, while its
record against S2 stayed met as declared. F-513's acceptance is met clause by clause: the joined tip within `3.9e-14` of
the cantilever plus the block's compliance from an independent solid-only solve (limit `1e-8`, the block's share 38
percent); `k_theta theta = M` within `1.9e-15` (limit `1e-10`); the held beam's six frequencies bit for bit those of the
clamped beam (limit `1e-8`); counts 6, 2, 1, 6, 0 with rotational unknowns.

### Open questions for the maintainer

- Q1 (scope). ADR 0426's remaining questions 2 and 3 (a pinned beam-solid joint as a rigid-set option; beams on the
  transient, harmonic, buckling, geometric and rotating transformation users) are outside F-513's acceptance. Options:
  (a) leave them out of F-513, as ADR 0426 recommended (linear rows for a pin; each path with the item that needs it);
  (b) follow-up items now. Recommended (a). Not taken here (rule 6: it changes scope).

## For the lead: roadmap entries

> Proposed status: done.

> ADR 0892, 2026-11-30, done: ADR 0426's checks run again on main as registered, no amendment and no library change, with its eighth mutation (the beam check left out of the transformation entry) declared equivalent for its own tests before the run and ADR 0429's check registered from the start as its catcher; joined tip within 3.9e-14 of the cantilever plus the block's compliance (limit 1e-8); k_theta theta = M within 1.9e-15; the held beam's six frequencies bit for bit the clamped beam's, Euler-Bernoulli within 2.2e-3; counts 6, 2, 1, 6, 0 with rotations; defaults bit-identical; eight of eight mutations caught (MU2 committed as a patch, MU7 by ADR 0429's E1 to E8).

## Answers of the maintainer (2026-11-30), written by the lead

Taken by the lead on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always): the question of scope: option (a). A pinned beam-to-solid joint and beams on the other transformation users stay outside F-513.

Merged at 61cab891.
