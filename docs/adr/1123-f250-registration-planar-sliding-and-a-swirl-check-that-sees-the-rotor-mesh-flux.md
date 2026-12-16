# ADR 1123: F-250 registration: planar sliding, and a swirl check that sees the rotor mesh flux

Status: **REGISTERED 2026-12-16, written before any code of F-250 and before any run of its checks.** What was done before
this text: reading (below), and the download of the base gate run's artifacts (run 49646095945) to the scratch folder, to
see the form of its test logs. No code is written in the worktree and no check of this registration was run. Results go
in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f250-planar-sliding-flux-check.md` ([the brief](briefs/f250-planar-sliding-flux-check.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f250-planar-sliding-flux-check`,
at the brief's commit cc9044dcd, the base B of every comparison below. Scratch folder
`E:/projects/cfd/w49i-work/f250-planar-sliding-flux-check-scratch`.

Size (agent): done; 0; 0; 2; 150000

## The item and this part

The acceptance of F-250 (read from `docs/roadmap.json` by a script), unchanged:

> A rotor-stator case with a sliding interface, the mesh sliding by at least one full cell pitch, conserves mass across the interface to 1e-10 relative per step summed over all interface faces; rigid rotation of a fluid across the interface differs from the same case on a conforming mesh by no more than 1.5 times the conforming-mesh velocity error; a Taylor-Couette torque across the interface is within 2 percent of the closed form; a case without the interface is bit-identical (baseline hashes unchanged)

F-250 is partial. The brief gives this work two pieces of its gap: **p1** planar sliding (ADR 0216 question 3), the
interface between zones in relative translation, opt-in, with a mass check as the cylindrical one has; **p2** a flow
check that sees the rotor mesh flux (ADR 0216 question 7), as a new function and new tests, on which a dropped rotor mesh
flux is caught by a margin registered beforehand. The acceptance clauses this part bears on: **a1** (mass across the
interface, the mesh sliding by at least one cell pitch, `1e-10` relative per step) for p1 and as a companion of p2, and
**a4** (a case without the interface bit-identical). a2 and a3 are met since ADR 0216 and are not touched.

## What was read

`AGENTS.md`, the rules (version 6) and the brief, each in full, before any other work. The F-250, F-303, F-304, F-704,
F-711, F-1031 and F-1092 entries of `docs/roadmap.json` (by a script). [ADR 0216](0216-f250-registration-sliding-interface-on-a-cylinder.md):
the model M1 to M8, the settings S1 to S4, the set-ups, the checks S, the mutations, amendment 2, the results of addendum 1
(SF's printed error, MU4 and its diagnostic), questions Q1 to Q7 and the gate section. [ADR 0629](0629-f304-registration-planar-and-sector-sliding-interfaces.md)
(F-304): the set-ups, the checks P and the roadmap entries. [ADR 0637](0637-f303-registration-sliding-interface-in-the-case-tree.md)
(F-303): the non-axisymmetric check N1 to N4, the set-ups, the checks N, amendments 1 and 2 (NA2c). In the code at B:
`crates/rcfd-fv/tests/sliding_interface_f250.rs` lines 1 to 460 (the loop SL and SF), `crates/rcfd-api/tests/sliding_case_f303.rs`
lines 225 to 270 (NAN's `drop_rotor_flux`), `crates/rcfd-mesh/src/sliding.rs` `rotor_swept_volumes` (lines 265 to 285),
the public items of `crates/rcfd-fv/src/sliding.rs`, the module list of `crates/rcfd-fv/src/lib.rs`, the test names of
`sliding_periodic_f304.rs` and `sliding_reimaging_f704.rs`, `crates/rcfd-core/src/vec3.rs`'s functions, the rows of
[the tolerance table](../process/tolerances.md), `.github/workflows/gate.yml` (outline) and `scripts/process_report.py`
(the registration lint). Bytes read: about 150 000.

What the reading shows, before any code:

1. **p1 is in the library already.** F-304 (done, ADR 0629, 2026-11-16) built planar and sector sliding with periodic
   seams: `rcfd_mesh::sliding_periodic::PeriodicSlidingInterface::planar`, `rcfd_fv::sliding_periodic` and
   `PimpleSolver::step_sliding_periodic`, opt-in. Its planar through-flow PF (a slider of 20 cells against a stator of 16,
   sliding 0.49 of the period, 7.8 stator pitches) has P1c, `abs(Q_I - Q_in) / Q_in` every step, `<= 1e-10`: the mass check
   that ADR 0216's S1 is for the cylinder, measured `4.4e-14`. F-704 (ADR 0634) carries the planar slide over three periods
   (`pf_planar_through_flow_over_three_periods_conserves_mass`); F-711 puts the planar form in the case tree. F-250's gap
   ("nor are planar and sector sliding") was written on 2026-11-07, before F-304, and was not updated. A translation without
   a period needs patches that do not cover each other (partly overlapping), which no join of the repository supports (the
   note of F-114); that would be a new capability (question 1 below).
2. **Why the flow checks are blind to the rotor mesh flux** (ADR 0637 N2, ADR 0216 Q7). With the rotor faces' mesh flux
   dropped, a rotor cell's momentum lacks `sum_f m_f u_f`, which for the rigid mesh velocity `w = Omega a x (x - o)`
   (divergence-free) is `V (w . grad) u` to the order of the scheme: the cell value then evolves as a laboratory point value
   while the cell moves, so the field is carried rigidly with the rotor. A uniform field is unchanged by that; an
   axisymmetric swirl is changed by a radial vector field, which the pressure projection removes. F-303's NA field
   (azimuthal wave number 2) is moved, but decays from `0.84` to `0.33` over the run, which left NA2c at `3.2e-2` against
   its threshold `5e-2`.
3. **A radial flow is not blind, and its error has a component the exact solution lacks.** ADR 0216's SF (radial source
   flow `u = U_in (r_i / r) r_hat` through the turning rotor) printed `max |u - U_in r_i / r| = 6.19e-3 U_in` with 2 and 6
   correctors, and `2.19e-1` with MU4 (`rotor_swept_volumes` all zero; ADR 0216 addendum 1, the MU4 diagnostic): the
   separation Q7 option (a) names. The swirl about the axis of the exact SF field is zero.

## Design (derived)

**D1. The swirl check (p2).** A new module `crates/rcfd-fv/src/sliding_check.rs` with one function,

    pub fn swirl_max(centres: &[Vec3], u: &[Vec3], cells: &[usize], origin: Vec3, axis: Vec3) -> f64

the largest `abs(u_c . e_theta(c))` over the given cells, with `e_theta = a x (x_c - o) / |a x (x_c - o)|`, `a` the
axis made a unit vector; a cell whose centre lies on the axis (`|a x (x_c - o)| = 0`) has no azimuth and is passed over.
It is a measure for a flow whose exact solution has no swirl about the rotor axis, such as a radial source or sink flow
through a turning rotor or any flow with every wall at rest and no swirl at the inflow. One line in `lib.rs` makes the
module public (`pub mod sliding_check;`). Nothing else in the library changes.

**D2. Why the swirl sees the rotor mesh flux (derivation).** By read 2, a dropped rotor mesh flux adds to a rotor cell
the rate `-(w . grad) u` (up to sign, which does not matter for the size) relative to the correct ALE step. For
`u = U_in (r_i / r) r_hat`, `(w . grad) u = Omega d u / d theta = Omega U_in (r_i / r) theta_hat`, because `d r_hat / d theta =
theta_hat`. So the error is a pure swirl at the rate `Omega U_in r_i / r`. That swirl, `C / r` in `theta_hat`, is
divergence-free and curl-free in the plane: the pressure projection keeps it (it is the circulation field that ADR 0637
amendment 1 found to be the only harmonic field the projection keeps in the annulus). It grows in the rotor, is held at
zero on the inlet wall (fixed `U_in r_hat`), diffuses with `nu = 0.1` and is carried out through the interface. Its size
after 0.5 rad: at most `Omega t U_in r_i / r <= 0.5`; ADR 0216's MU4 measured a total error of `0.219`, of which the
radial part is bounded by the outlet's zero-gradient error of the correct run (`<= 6.19e-3`) and the second-order radial
change of a vector turned by the swirl angle (`u_r (1 - cos beta) <= 0.75 (1 - cos 0.3) = 0.033`); so the swirl of the
dropped run is at least `0.219 - 0.04 = 0.18`. Estimate `0.2`.

**D3. The swirl of the correct run (derivation).** The exact field has `u_theta = 0`, so for every cell `|u_c . e_theta| =
|(u_c - u_exact(x_c)) . e_theta| <= |u_c - u_exact(x_c)|`: the swirl is bounded by the velocity error, which ADR 0216
measured on the same set-up as `6.19e-3 U_in` (SF and SF6). Estimate `<= 6.19e-3`; the code of `sliding_step` has changed
since ADR 0216 (F-710, ADR 0638: coinciding nodes, which SF meets only at angle 0), so the bound is carried over, not
re-measured.

**D4. p1.** No new code. The planar mass check is F-304's P1c on PF and F-704's planar through-flow over three periods;
this registration takes them as the checks of p1, read in the registered gate run's test log (rows P below). The
planar form is periodic: a translational slide with partly overlapping patches is question 1.

## Set-ups

PS6: ADR 0216's solver settings with six non-orthogonal correctors (`PimpleSettings::piso(nu)`, central convection,
implicit Euler, `ddt_correction` on, momentum and pressure solvers `tol_abs = 1e-16`, `tol_rel = 1e-13`, 5000 iterations;
ADR 0216 amendment 2). Pair P: rotor `cylinder_ogrid(144, 8, 1, 1.5, Uniform, 0.1)` (interface `farfield`), stator
`cylinder_ogrid(120, 8, 1.5, 2, Uniform, 0.1)` (interface `cylinder`), `SlidingInterface::cylindrical(.., 0, z, 1e-8)`.

- **SW** (ADR 0216's SF6, unchanged): P; `Omega = 1`; inlet `cylinder` (rotor) `u_b = U_in x_hat_f` at the new face
  centres every step, `U_in = 1`; outlet `farfield` `p = 0`, zero-gradient velocity; `nu = 0.1`; start `u = U_in (r_i /
  r) x_hat`, `p = 0`; PS6; the loop SL (`mesh_at`, `sliding_step`, the inlet values, `step_sliding`); `dt = 0.005`, 100
  steps (0.5 rad, 9.5 stator pitches).
- **SWN** (negative control): SW with, after every `sliding_step`, the mesh flux of every rotor face set to zero and the
  interface closure solved again on the step's volumes (`interface_balance`), as F-303's NAN (`drop_rotor_flux` of
  `sliding_case_f303.rs`, written again in the new test file).
- **FC** (closed-form fields for the function): the cell centres of `mesh_at(0.0123)` of P; `u_r(x) = (r_i / r) x_hat`
  and `u_w(x) = Omega a x x` with `Omega = 1`.

## Checks (rule 14)

All in release, in the new file `crates/rcfd-fv/tests/sliding_flux_check_f250.rs` (header `ADR 1123`, `F-250`) unless
the row says otherwise. "Every step" is the largest value over the steps; `W` is `swirl_max` over all cells, divided by
`U_in`, after the last step.

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| W0a | p2 | FC: `swirl_max` of `u_r` over all cells | `<= 1e-12` | tolerance table, "same discrete problem by two routes", `1e-12` where only rounding separates (the swirl of a radial field is zero up to rounding) | `1e-16` | 1e4 | code verification |
| W0b | p2 | FC: `abs(swirl_max(u_w) - Omega max_c r_c) / (Omega max_c r_c)`, `r_c` the centre's distance from the axis | `<= 1e-12` | tolerance table, as W0a (the swirl of a rigid rotation is `Omega r` exactly) | `1e-16` | 1e4 | code verification |
| W1 | p2 | SW: `W` | `<= 1e-2` | ADR 0216 addendum 1: SF's measured `max abs(u - U_in r_i / r) = 6.19e-3 U_in`, which bounds the swirl (D3); ADR 0216 Q7 (a) | `6.19e-3` | 1.6 | code verification |
| W2 | p2 (negative control) | SWN: `W` | `>= 1e-1` | ADR 0216 addendum 1: MU4's measured error `2.19e-1`, less the bound of its radial part (D2) | `0.2` | 2.0 (estimate over the limit) | code verification |
| W3 | p2 (the margin) | `W(SWN) / W(SW)` | `>= 10` | the brief (caught by a margin registered beforehand): W2's limit over W1's | `32` (`0.2 / 6.19e-3`) | 3.2 | code verification |
| M1 | a1 | SW: every step `abs(Q_I - Q_in) / Q_in`, `Q_I` the sum of `phi` over the interface faces, `Q_in = -sum phi` over `cylinder` | `<= 1e-10` | the acceptance of F-250 | `3.0e-15` (ADR 0216 SF6) | 3e4 | code verification |
| M2 | a1 | SW: every step `continuity` and the GCL residual `max_c abs(V1 - V0 - dt sum sigma m) / mean(V)` | `<= 1e-9`, `<= 1e-12` | ADR 0101 (as ADR 0216 S3, S4) | `4e-14`, `1.2e-14` (ADR 0216 SF6) | 2.5e4, 83 | code verification |
| X0 | set-up | SW, SWN: the rotor angle at the end against the stator pitch `2 pi / 120`; worst interface non-orthogonality | `>= 1` pitch (the acceptance: at least one full cell pitch); `<= 70 deg` (ADR 0112) | the acceptance of F-250; ADR 0112 | 9.5 pitches; 49 deg (ADR 0216 X0) | 9.5; 1.4 | code verification |
| P1 | p1, a1 | in the registered gate run's test log, `pf_planar_through_flow_conserves_mass_across_the_sliding_interface` (`sliding_periodic_f304`, P1c: `<= 1e-10` every step) is `ok` | ok | the acceptance of F-250 (`1e-10`), as registered in ADR 0629 | ok (`4.4e-14` in ADR 0629) | 2e3 | code verification |
| P2 | p1, a1 | in the same log, `pf_planar_through_flow_over_three_periods_conserves_mass` and `pu_uniform_flow_over_three_periods_of_the_planar_slide` (`sliding_reimaging_f704`) and `pu_uniform_flow_stays_uniform_across_the_planar_slide` (`sliding_periodic_f304`) are `ok` | ok | ADR 0634 and ADR 0629 as registered | ok | 1 | code verification |
| D1 | a4 | in the same log, every test of `baseline_hashes` is `ok` | ok | rule 3; the acceptance of F-250 | ok | 1 | unchanged default output |
| D2 | a4 | `git diff --stat cc9044dcd..<head>` over files that exist at B: only `crates/rcfd-fv/src/lib.rs`, one added line | exactly that | rule 3 (new behaviour opt-in; no existing function edited) | as stated | 1 | unchanged default output |
| G1 | the run | the registered gate run (below): every test of the new file `ok` in its test log, and its failed tests a subset of base run 49646095945's | as stated | the brief | as stated | 1 | code verification |

Printed, no limit: `W` over the rotor cells and over the stator cells for SW and SWN; `max abs(u - U_in r_i / r)` for SW and
SWN (ADR 0216's measure); M1 for SWN (expected met: the mass check does not see the rotor mesh flux).

### The registered run (G1)

One full gate on GitHub, made once, on the final head: `git push origin HEAD:refs/heads/gate/f250-planar-sliding-flux-check`,
`gh workflow run gate.yml --ref gate/f250-planar-sliding-flux-check -f os=windows-latest -f shards=4`, waited for in the
background. The base is run 49646095945 at c7260ba40 (three of four shards failed). Its failed tests, read from its
artifacts before this registration: `b_m_the_record_of_main`, `view::pictures::tests::u2_f1006_a_mesh_picture_is_drawn`,
`z3c_solid_files_accepted_and_no_violation` and one more test in a binary that reports `8 passed; 1 failed`; the full list
is taken by a script from the four `test.log` files after the run, with the same script on both runs. Rule: met when every
test of `sliding_flux_check_f250` is in the run's test logs as `ok`, and the set of failed tests holds no test that is not
failed in the base run; a failed test outside the base's is this work's miss until shown otherwise, with the evidence. The
local checks before the push: `cargo check`, `cargo fmt -p rcfd-fv --check`, `cargo clippy -p rcfd-fv --all-targets -- -D
warnings`, the new test file (once, release), `python scripts/roadmap_proposals.py check --start 1185` and `python
scripts/process_report.py --check`; `CARGO_BUILD_JOBS=2` and the target dir `E:/projects/cfd/w49i-work/target-f250-flux`.
Locally, W1 to W3, M1, M2 and X0 run once in that run of the new file, before the gate; the gate's run is the registered
one, and a local miss is recorded as a miss and not run again.

### Negative controls and mutations (rule 16)

The negative control is SWN (W2, W3). Mutations, each alone on the final code: the mutation is a patch in
the scratch folder, applied with `git apply`, the named test run once, the patch reverted with `git apply -R` and the
tree checked by `git status --short`:

| Id | Mutation | Must be caught by |
| --- | --- | --- |
| MW1 | `rcfd_mesh::sliding::SlidingMesh::rotor_swept_volumes` returns zeros (ADR 0216's MU4) | W1, W3 (`w_swirl_check_sees_the_rotor_mesh_flux`) |
| MW2 | the same, with the swept volumes negated | W1 |
| MW3 | `swirl_max` takes the radial unit vector `(x_c - o) - a (a . (x_c - o))`, normalised, in place of `e_theta` | W0a, W0b (`w0_swirl_of_closed_form_fields`) |
| MW4 | `swirl_max` returns the swirl of the first cell of the list instead of the largest | W0b |

MW1 is committed as `crates/rcfd-fv/tests/sliding_flux_check_f250.mutation.patch`, made with `git diff`, first line
`# expect-fail: cargo test -p rcfd-fv --release --target-dir target/mutation --test sliding_flux_check_f250 w_swirl_check_sees_the_rotor_mesh_flux`.

## Decision rule

**Done for this part** if W0a, W0b, W1, W2, W3, M1, M2, X0, P1, P2, D1, D2 and G1 hold in the registered run with no
amendment and each of MW1 to MW4 is caught; **partial** otherwise. F-250 itself stays partial whatever this part gives:
its gap keeps the case-tree, CLI and Studio wiring (ADR 0216 Q1; F-303, F-1031 own the tree), sector sliding on a named
pair (F-1092) and the known misses of the sibling brief `f250-sliding-known-misses`.

## Not covered

- The case tree, the CLI and Studio: no key, report or schema entry. What they would need is in question 2.
- A translational slide without a period (partly overlapping patches): question 1.
- The swirl check on other flows than SW: a flow with a swirling inflow or a turning wall has swirl in its exact solution;
  there the measure is not zero and needs its own reference.
- Sector sliding (F-1092), the pressure-corrector and continuity misses and R1b (the sibling brief).

## Open questions for the maintainer

- **Q1. Planar sliding as F-250's piece.** The planar sliding the gap names is in the library since F-304 (ADR 0629) and
  F-704 (ADR 0634), periodic, and in the tree since F-711. Options: (a) take F-304, F-704 and F-711 as F-250's planar
  sliding and correct the gap; (b) ask for a translational slide without a period (partly overlapping patches, the
  uncovered part a wall), a new capability of the join, as a new item. Recommendation (a); (b) only if a case needs it.
  Not taken here: it is a question of scope (rule 6).
- **Q2. The wiring of the swirl check.** Options: (a) a follow-up in the tree (F-303's or F-1031's line): a report
  `swirl_max` over a named cell zone (the rotor zone `rotor` that F-303 adds), and a radial through-flow case on the
  annulus generator (inlet on the rotor's inner wall, outlet on the stator's outer wall) with W1 and W2 as tree checks,
  replacing NA2c as the control that sees the rotor mesh flux; the CLI needs nothing more than the report key, Studio a
  line in its report list; (b) keep it in the library. Recommendation (a), as a new item proposed below.

## Amendment 1: eight shards in the registered run (2026-12-16, written before any run of a check)

The lead's message of 2026-12-16, on the maintainer's instruction of that day ("use more shards to speed up the gates"):
the registered gate run G1 is dispatched with `-f shards=8` in place of `-f shards=4`. Nothing else changes: the run is
still made once on the final head, the base is still run 49646095945 (four shards), and the rule of G1 compares sets of
failed test names, which do not depend on the number of shards. Written and committed before any code of this work is
committed and before any check ran.

## Addendum 1: results (2026-12-16)

Order of work (`git log --reverse --stat cc9044dcd..HEAD`): the registration alone (4e3a81e90); amendment 1 alone
(b12a25ee8); the code and the tests (459674e64); the committed
mutation MW1 (fe0fbf33c). The new test file ran once locally in release after the code commit (two threads, 6.0 s),
then the mutations, then the registered gate run on fe0fbf33c. Nothing was run again.

### Checks

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| W0a | `<= 1e-12` | `1.61e-16` | met |
| W0b | `<= 1e-12` | `0` | met |
| W1 | `<= 1e-2` | `6.175e-4` (rotor `6.175e-4`, stator `8.88e-5`) | met |
| W2 (negative control) | `>= 1e-1` | `2.185e-1` (rotor `2.185e-1`, stator `1.755e-1`) | met |
| W3 | `>= 10` | `353.8` | met |
| M1 | `<= 1e-10` | `3.00e-15` | met |
| M2 | `<= 1e-9`, `<= 1e-12` | continuity `3.99e-14`, GCL `1.16e-14` | met |
| X0 | `>= 1` pitch, `<= 70 deg` | 9.55 pitches, `49.19 deg` (SW and SWN) | met |
| P1 | ok in the gate's log | `pf_planar_through_flow_conserves_mass_across_the_sliding_interface ... ok` | met |
| P2 | ok in the gate's log | the three tests `... ok` | met |
| D1 | every test of `baseline_hashes` ok | 3 ok; `rotating_channel_matches_pre_adr0005_hash` ignored, by its `#[ignore]` attribute at B (line 169, unchanged) | met for every test that runs; the ignored one is ignored at B as well |
| D2 | only `crates/rcfd-fv/src/lib.rs`, one added line | exactly that (`+pub mod sliding_check;`) | met |
| G1 | the new tests ok; failed tests within the base's | both new tests ok; 4 failed, the same 4 as base run 49646095945, none outside | met |

Printed, no limit: ADR 0216's measure `max abs(u - U_in r_i / r)` is `6.186e-3` on SW (as ADR 0216's `6.19e-3`) and
`2.185e-1` on SWN; on SWN the mass check M1 reads `3.53e-15`: the mass check does not see the rotor mesh flux, the swirl
does. The correct run's swirl is ten times below its bound (D3): the bound held the outlet's radial error, which the swirl
leaves out, so the separation is 354 where 32 was estimated.

### The registered run

Run 49815222353 of `gate.yml` on fe0fbf33c, dispatched once with `-f shards=8` (amendment 1). The lead's later message of
the same day withdrew the eight shards ("keep four shards for the pending runs"); it arrived after the run was
dispatched (its jobs were queued), and the run was left as it was: a second dispatch is not allowed by the brief, and the
lead's first message said a dispatched run stays. Shards 1, 3, 4 and 8 passed; 2, 5, 6 and 7 failed in the step `tests`,
`complete` (every test ran in exactly one shard) passed. Its failed tests, by the same script on both runs' `test.log`
files: `z3c_solid_files_accepted_and_no_violation` (`feature_registry_f1112`, `feature_registry_f1113`),
`b_m_the_record_of_main` (`sa_beam_opt_ins_default_f672_bits`) and `view::pictures::tests::u2_f1006_a_mesh_picture_is_drawn`:
the base run's four. The lines of this work's tests: `test w0_swirl_of_closed_form_fields ... ok`, `test
w_swirl_check_sees_the_rotor_mesh_flux ... ok`. The branch `gate/f250-planar-sliding-flux-check` was deleted from
origin after the run was read.

### Mutations

| Id | Caught by |
| --- | --- |
| MW1 rotor swept volumes zero | `w_swirl_check_sees_the_rotor_mesh_flux`: W1 `2.185e-1`, W3 `1.00` |
| MW2 rotor swept volumes negated | `w_swirl_check_sees_the_rotor_mesh_flux`: W1 `4.365e-1`, W3 `0.50` |
| MW3 radial unit vector for `e_theta` | `w0_swirl_of_closed_form_fields`: W0a `9.70e-1`, W0b `1.00` |
| MW4 the first cell only | `w0_swirl_of_closed_form_fields`: W0b `4.76e-1` |

Each was applied with `git apply`, its test run once (exit 101), reverted with `git apply -R`; `git status --short` was
empty after each. MW1 is committed as `crates/rcfd-fv/tests/sliding_flux_check_f250.mutation.patch`.

### Local checks

`cargo fmt -p rcfd-fv --check`: clean. `cargo clippy -p rcfd-fv --all-targets -- -D warnings`: exit 0. `python
scripts/process_report.py --check`: one failure, the generated `docs/adr/index.md` not current (left to the lead, rule
9). Not run locally: any existing test (the gate ran them).

Size (actual): partial; 0; 0; 3; 150000.

### Decision

Every check holds in the registered run and every mutation is caught. The rule says done "with no amendment";
amendment 1 exists. It changed no check, limit or set-up, only the shard count of the run, at the lead's word. By the
letter of the rule the decision is **partial**; the lead may read amendment 1 as outside the rule's sense (Q3). F-250
stays partial in either case.

### Open questions for the maintainer

- Q1 and Q2 as registered above.
- **Q3. Does amendment 1 count under the decision rule?** It changed the shard count only, at the lead's message.
  Options: (a) no, the part is done (no check, limit or set-up changed); (b) yes, partial by the letter.
  Recommendation (a), the lead's call.

### For the lead: roadmap entries

> Status: partial (F-250's case-tree, CLI and Studio wiring, sector sliding on a named pair and the known misses remain).

> ADR 1123, 2026-12-16, partial: rcfd_fv::sliding_check::swirl_max, a flow check that sees the rotor mesh flux: on ADR 0216's radial source flow through the turning rotor the swirl is 6.2e-4 U_in (limit 1e-2) and 2.2e-1 with the rotor mesh flux dropped (limit >= 1e-1), a factor 354 (>= 10), where the mass check reads 3e-15 either way; planar sliding is in the library since F-304 and F-704 (their planar tests ok in gate 49815222353); four of four mutations caught.

> Gap: The case-tree, CLI and Studio wiring (ADR 0216 Q1; F-303, F-1031), sector sliding on a named pair (F-1092), and the swirl check in the tree. Known misses: interface mass 1.51e-10 vs 1e-10 with two non-orthogonal correctors (met with six), continuity 1.8e-9 to 1.7e-8 vs 1e-9, and R1b against rotating conforming controls. Planar sliding is periodic only (F-304, F-704, F-711); a slide without a period is not built (ADR 1123 Q1).

> Follow-up: The swirl check of the sliding interface in the case tree. Deps F-250, F-303. Acceptance: Every limit not stated here is registered in the ADR before the run. A report swirl_max over a named cell zone, and a radial through-flow case on the annulus rotor-stator generator (inlet on the rotor's inner wall), give through the tree the swirl of ADR 1123's SW within 1e-12 relative of the library run, at most 1e-2 U_in, and at least 1e-1 U_in with the rotor mesh flux dropped; a case without the report keeps its bits and its case hash.
