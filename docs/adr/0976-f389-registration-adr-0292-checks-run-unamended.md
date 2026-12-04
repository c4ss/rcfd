# ADR 0976: F-389 registration: ADR 0292's checks of the Hex20 element run again on main, the cantilever and the bore in the set-ups of ADR 0385, with no amendment

Status: **REGISTERED 2026-12-01, written before any code of F-389 under this registration and before any run of its
checks.** Before this text nothing of this registration was written, compiled or run: the files under "What was read"
were read and the estimates below are the measured numbers of ADR 0292's and ADR 0385's addenda, not measured again.
Results go in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f389-hex20-unamended.md` ([the brief](briefs/f389-hex20-unamended.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f389-hex20-unamended`, at the
brief's commit 1377d2c6 (equal to `origin/main` when this was written). Scratch folder
`E:/projects/cfd/w49i-work/f389-hex20-unamended-scratch`. This is a further registration of roadmap item F-389 under rule
13; its parent is [ADR 0292](0292-quadratic-hexahedron-hex20.md), whose checks it runs again, and the corrected set-ups of
the cantilever and the bore are those of [ADR 0385](0385-f485-registration-hex20-cantilever-beam-support-and-refined-bore.md)
(F-485).

## The item and the lead's decision

The acceptance of F-389 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. Hex20 on the reference element and on randomly distorted ones (registered seed): shape functions sum to 1 and derivatives to 0 within 1e-14, analytic derivatives agree with central differences within 1e-7, the 3 x 3 x 3 rule integrates every monomial of degree <= 5 per direction within 1e-13, the stiffness is symmetric within 1e-13, has rank 54 and gives no force for the six rigid motions within 1e-11. Patch test with all six strains on a box with displaced interior nodes: 1e-10. A uniform pressure on an 8-node face gives the nodal loads -1/12 (corners) and 1/3 (mid-edge) of p A within 1e-13, and uniaxial tension the closed form within 1e-10. Cantilever L/h = 20, nu = 0.3, ONE element through the thickness and 10 along: tip deflection within 1 percent of P L^3/(3 E I) (1 + 3 E I/(kappa G A L^2)). Thick cylinder b/a = 2 in plane strain on a curved mesh: bore displacement within 0.2 percent and bore hoop stress within 1 percent of Lame. Manufactured solution of F-378: observed L2 order >= 2.7. Mass: total mass and inertia tensor of a box within 1e-12; first axial frequency of a fixed-free bar (nu = 0) within 0.1 percent at 8 elements. The upgrade has (nodes + edges) nodes.

Its gap: the note lists two known misses (cantilever 1.8 percent, bore hoop stress 1.17 percent) and says both are met
under registered follow-up set-ups (0.04 and 0.37 percent), not under the acceptance's own set-ups; whether that settles
the acceptance was not stated.

The lead's decision of 2026-11-30 (in the brief): ADR 0292's checks are run again on main, registered from the start,
the cantilever and the bore in the set-ups of ADRs 0383 and 0385 with the acceptance's limits, the other checks and the
mutations as ADR 0292 registered them, limits unchanged; ADR 0292's known-miss records stay ignored and unedited; no code
change and no amendment, as ADRs 0855, 0856 and 0874 did for F-683, F-633 and F-528, on the maintainer's standing
instruction of 2026-11-26 (go with the recommended option always). If the acceptance's own words fix a set-up that the
corrected form changes, the registration says so and the work stops after it.

ADR 0292's clauses are kept: **a1** partition of unity of the functions and their derivatives, reference and distorted,
`1e-14`; **a2** analytic derivatives against central differences, `1e-7`; **a3** the 3 x 3 x 3 rule on every monomial of
degree <= 5 per direction, `1e-13`; **a4** stiffness symmetric, `1e-13`; **a5** rank 54; **a6** no force for the six
rigid motions, `1e-11`; **a7** patch test, six strains, displaced interior nodes, `1e-10`; **a8** pressure on an 8-node
face, -1/12 and 1/3 of p A, `1e-13`; **a9** uniaxial tension, closed form, `1e-10`; **a10** the cantilever, 1 percent;
**a11** the thick cylinder, bore displacement 0.2 percent and bore hoop stress 1 percent; **a12** the manufactured
solution, L2 order >= 2.7; **a13** box mass and inertia tensor, `1e-12`; **a14** the first axial bar frequency at 8
elements, 0.1 percent; **a15** the upgrade has nodes + edges nodes.

## Do the acceptance's words fix the set-ups that ADR 0385 changed?

Compared word by word before anything else (the brief's stop condition).

- **Cantilever (a10).** The acceptance fixes `L/h = 20`, `nu = 0.3`, one element through the thickness and ten along,
  and the closed form `P L^3/(3 E I) (1 + 3 E I/(kappa G A L^2))`. It names no root condition. ADR 0292 C1 chose the full
  clamp (all three components on the root face); ADR 0385 C2 keeps the mesh `hex_box([0, 0, 0], [2, 0.1, 0.1], [10, 1,
  1])` upgraded (L/h = 20, one element through thickness and width, ten along), `nu = 0.3`, the load, the deflection
  measure of ADR 0292 amendment 1 and the closed form with `kappa = 5/6`, and changes only the root condition to the
  support of beam theory (ADR 0385 D1: `u_x = 0` on the 8 root-face nodes, `u_z = 0` at the two neutral-line mid-edge
  nodes, `u_y = 0` at the first), derived there from first principles as the condition under which the Timoshenko
  cantilever gives the closed form. Every quantity the acceptance names is the same in C2 as in C1. **Not fixed by the
  words; C2 is allowed.**
- **Thick cylinder (a11).** The acceptance fixes `b/a = 2`, plane strain and "a curved mesh", and the limits against Lame.
  It names no element count. ADR 0385 T2 keeps ADR 0292 T1's quarter model, map, constraints, load, material and measures
  and changes the radial element count from 4 to 8 (derived in ADR 0385 D2 from the second-order rate), still mapped by
  `upgrade_to_hex20_mapped` (a curved mesh). **Not fixed by the words; T2 is allowed.**
- **ADR 0383.** The brief names the set-ups of ADRs 0383 and 0385. ADR 0383 (F-484) changed no cantilever or bore
  set-up: it retired the refusal of `Load::Pressure` and `Load::Traction` on Hex20 faces through the model path, which
  ADR 0292 asserted as its row L3 (from ADR 0292's finding 1, not an acceptance clause). On main L3 is held by the ignored
  record `l1_to_l3_face_loads_and_uniaxial_tension` (ADR 0383's reason) and L1 and L2 continue in
  `l1_to_l2_face_loads_and_uniaxial_tension_after_landed`. That is the one form of ADR 0383 used here: L1 and L2 are run
  in the copy; L3 is not run (rule 2). ADR 0292's L1 and L2 set-ups are not changed by it (they use `hex20::pressure_loads`
  and `traction_loads`, as before).

So the work goes on past the registration.

## What was read

AGENTS.md; the rules (version 6, in full); the brief (in full); ADR 0292 in full (the acceptance and clauses a1 to a15,
D1 to D7, arithmetic 1 to 6, the checks E0 to G1, the negative controls N1 to N4, the mutations M1 to M9, the decision
rule, amendment 1, Addendum 1 with the diagnosis of the two misses and the remaining questions); ADR 0385 in full (D1,
D2, the checks C2, R1, T2a, T2b, K1 to K3, S2, R2, N1 to N3, S1, its mutations and Addendum 1); ADR 0383 (the acceptance,
D1, D2, the checks, the paragraph "Existing tests" and Addendum 1); the form of
[ADR 0970](0970-f578-registration-adr-0490-checks-run-unamended.md); [the tolerance table](../process/tolerances.md);
the test files on main `crates/rcfd-fem/tests/si_hex20.rs` (1429 lines: the test functions, the `Checks` helper and
every line that records a row) and `crates/rcfd-fem/tests/si_hex20_support_bore.rs` (364 lines); the diff of
`crates/rcfd-fem/src/hex20.rs` from 6b886605 to 1377d2c6; the shortstats of the shared files of the check paths; ADR
0292's mutation script `w49i-work/f389-scratch/mutate.py` (each of its nine search strings occurs exactly once in
`hex20.rs` at 1377d2c6, counted by a script); the committed patch `crates/rcfd-fem/tests/si_hex20.mutation.patch` (F-508,
ADR 0902, commit d7ef21cb: ADR 0292's M6, `hex20::volume` with `gauss_2`, first line `# expect-fail: cargo test --release
-p rcfd-fem --target-dir target/mutation --test si_hex20 e7_e8_volume_and_mass`; `git apply --check` on 1377d2c6:
applies); the roadmap entry of F-389 (by a script).

No arithmetic was done for this registration beyond the margins of the check table (limit over the earlier measured
number, or for a lower bound the measured number over the limit).

## The code on main against what ADRs 0292 and 0385 measured (recorded before the run)

ADR 0292 measured at d1ef9d74 (run 1), abcc7d61 (the amendment tests) and 6b886605 (fmt; mutations); ADR 0385 at
70529d34. At 1377d2c6:

- `crates/rcfd-fem/src/hex20.rs` differs from 6b886605 (and from 70529d34) by one commit, d368145e (F-395, ADR 0390): an
  import of `ElementMatrix` and the method `Element::geometric_stiffness` of `Hex20`, which calls
  `geometric::element_geometric_stiffness`. No registered check calls it (the stiffness, mass, volume, face loads and the
  upgrade are unchanged lines).
- `crates/rcfd-fem/tests/si_hex20.rs` differs from 6b886605 only by the 61 lines of
  `l1_to_l2_face_loads_and_uniaxial_tension_after_landed` and the ignore attribute of `l1_to_l3_...` (af880f52, F-484).
  `crates/rcfd-fem/tests/si_hex20_support_bore.rs` is the file of 70529d34, unchanged.
- The shared files on the check paths were changed by later items (shortstat from 6b886605): `loads.rs` +405 -16 (from
  ADR 0383 on: the `8 =>` arms and later loads; `body_force_loads` is used by M1), `solve.rs` +308 -7, `mesh.rs` +176 -7,
  `recover.rs` +69 -6, `modal.rs` +97 -5, `mass.rs` +18 -2, `builders.rs` +134 -1, `element.rs` +16 -7, `model.rs` +1010
  -9, `material.rs` +458 -7, `constraint.rs` +2, `quadrature.rs` unchanged. This registration measures main's code;
  where a number differs from the earlier one, the difference is recorded, not diagnosed away.

## Design

No design of its own. The design is ADR 0292 D1 to D7 and, for the cantilever support and the bore count, ADR 0385 D1
and D2; the code is the library on main and the two test files on main, none changed. No new test is written: every
clause has a test on main in the form registered here (rule 2 and the brief: a new test only for a clause with none).

### The tests of the run

All non-ignored tests of `si_hex20.rs`:

- T-E0 `e0_node_order_and_faces` (line 319): E0.
- T-E1 `e1_to_e6_functions_derivatives_rule_stiffness` (line 387): E1, E1b, E1c, E2, E2b, E3, E4, E5, E6, N4.
- T-E7 `e7_e8_volume_and_mass` (line 522): E7, E8.
- T-P `p1_p2_n1_patch_test` (line 648): P1, P2, N1.
- T-L `l1_to_l2_face_loads_and_uniaxial_tension_after_landed` (line 818): L1, L2.
- T-M `m1_m2_n3_manufactured_solution_orders` (line 1178): M1, M2, N3.
- T-B `b1_b2_box_mass_properties_and_bar_frequency` (line 1202): B1, B2.
- T-U `u1_upgrade_counts_positions_sets_and_refusal` (line 1271): U1.
- T-N2 `n2_amended_hex8_cantilever_locks` (line 1380): N2.
- T-T1 `t1_amended_met_clauses` (line 1388): T1a, T1c (T1b printed, not asserted, as ADR 0292 amendment 1 made it).

All tests of `si_hex20_support_bore.rs`:

- T-C2 `c2_k1_to_k3_s2_r2_beam_support` (line 194): C2, K1, K2, K3, S2, R2.
- T-R1 `r1_n2_full_clamp_beside` (line 266): R1, SN2.
- T-SN1 `n1_incomplete_support_refused` (line 283): SN1.
- T-T2 `t2_refined_bore` (line 349): T2a, T2b.
- T-SN3 `n3_coarse_bore_misses` (line 359): SN3.

ADR 0385's negative controls N1 to N3 are named SN1 to SN3 here, apart from ADR 0292's N1 to N4. Each row prints its
number and `met` or `MISSED` (`Checks::at_most`, `at_least`, `below`, `holds` in each file) before the test's one assertion
(`Checks::finish`), so a miss of one row does not hide the others of its test.

The ignored records are not run (rule 2): ADR 0292's `l1_to_l3_face_loads_and_uniaxial_tension` (line 744, L3 retired
by ADR 0383), `c1_n2_cantilever_one_element_through_the_thickness` (932, the defective first run),
`t1_thick_cylinder_plane_strain_known_miss` (946) and `c1_amended_hex20_cantilever_known_miss` (1372). The full clamp of
C1 is still measured, by R1, beside C2, and the 4 x 8 bore by SN3 and by T-T1's printed T1b.

## Checks

The registered run is, once, in the worktree with `CARGO_TARGET_DIR` set to the scratch folder's `target`:

`cargo test -p rcfd-fem --release --test si_hex20 --test si_hex20_support_bore -- --test-threads=1 --nocapture`

then once each `cargo test -p rcfd-fem --release --lib` (S1) and `cargo test -p rcfd-api --release --test
baseline_hashes` (G1).

Every limit is ADR 0292's (or, for the rows of ADR 0385, ADR 0385's), unchanged. Estimates are the measured numbers of
ADR 0292 Addendum 1 (and ADR 0385 Addendum 1 for its rows); margins are limit over estimate, or estimate over limit for
a lower bound. The line is that of the call that records the row. In the table `abs` is the absolute value, `delta_T`
the acceptance's closed form, `s_L(a) = 5 p/3` and `u_r(a)` Lame's bore values (ADR 0292 arithmetic 5).

| Id | Clause | Check (test, line) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| E0 | D1 | `PENDING` none, node order of VTK type 25, faces as ADR 0292 D1, face mid-edge nodes the means of their corners (T-E0, lines 321 to 378) | holds | ADR 0292 E0 | holds | 1 | code verification |
| E1 | a1 | reference: abs(sum N - 1), abs(sum dN/dxi) at nodes, Gauss points, 100 random points (T-E1, lines 406, 407) | `<= 1e-14` | the acceptance of F-389 | `8.9e-16` | 11 | code verification |
| E1b | a1 | the same on 20 distorted elements, physical gradients (T-E1, lines 430, 431) | `<= 1e-14` | the acceptance of F-389 | `1.2e-15` | 8.3 | code verification |
| E1c | D2 | Kronecker at the 20 nodes (T-E1, line 415) | `<= 1e-15` | ADR 0292 E1c | `0` | n/a | code verification |
| E2 | a2 | reference derivatives against central differences, `h = 1e-5` (T-E1, line 447) | `<= 1e-7` | the acceptance of F-389 | `2.6e-11` | 3.8e3 | code verification |
| E2b | a2 | distorted: `J` against central differences of `x(xi)` (T-E1, line 475) | `<= 1e-7` | the acceptance of F-389 | `4.3e-11` | 2.3e3 | code verification |
| E3 | a3 | `gauss_3` on the 216 monomials (T-E1, line 493) | `<= 1e-13` | the acceptance of F-389 | `1.8e-15` | 56 | code verification |
| E4 | a4 | max abs(K - K^T) / max abs(K), reference and 20 distorted (T-E1 by `stiffness_checks`, line 284) | `<= 1e-13` each | the acceptance of F-389 | `8.2e-17` (reference) | 1.2e3 | code verification |
| E5 | a5 | rank of K, 21 elements (line 287) | `= 54` each | the acceptance of F-389 | 54 | 1 | code verification |
| E6 | a6 | six rigid motions, 21 elements (line 315) | `<= 1e-11` each | the acceptance of F-389 | `5.4e-16` (reference) | 1.9e4 | code verification |
| E7 | D3 | volume against 125-point Gauss, reference and distorted (T-E7, lines 527, 538) | `<= 1e-13` | ADR 0292 E7 | `6.7e-16` | 150 | code verification |
| E8 | D3 | affine element mass against 125-point Gauss (T-E7, line 560) | `<= 1e-13` | ADR 0292 E8 | `7.3e-16` | 137 | code verification |
| P1 | a7 | patch, six strains, displaced interior nodes: interior nodal error (T-P, line 658) | `<= 1e-10` | the acceptance of F-389 | `4.4e-15` | 2.3e4 | code verification |
| P2 | a7 | the same: strain at the points, nodal-average stress (T-P, lines 675, 685) | `<= 1e-10` | ADR 0292 P2 (the acceptance's patch limit) | `9.6e-14` | 1.0e3 | code verification |
| L1 | a8 | uniform pressure on each face of the box and the affine element: -1/12, 1/3 of p A; area vectors outward (T-L by `l1_element`, lines 734, 735) | `<= 1e-13` | the acceptance of F-389 | `1.6e-16` | 625 | code verification |
| L2 | a9 | uniaxial tension: elongation, lateral y, lateral z (T-L, lines 870 to 872) | `<= 1e-10` | the acceptance of F-389 | `1.6e-12` | 62 | code verification |
| C2 | a10 | the cantilever of the acceptance (10 x 1 x 1 Hex20, `L/h = 20`, `nu = 0.3`) with the support of beam theory (ADR 0385 D1): abs(delta / delta_T - 1) (T-C2, line 219) | `<= 1e-2` | the acceptance of F-389 | `3.92e-4` | 25 | solution verification |
| K1 | a10 | root face 8 nodes, neutral line 2 nodes at `y = 0` and `y = h` (T-C2, line 202) | holds | ADR 0385 K1 | holds | 1 | code verification |
| K2 | a10 | the support accepted by the rigid-motion check (T-C2, line 212) | holds | ADR 0385 K2 | holds | 1 | code verification |
| K3 | a10 | reactions: sum R_z = P, R_z(n0) = R_z(n1) = P/2, R_y(n0) = 0, sum R_x = 0, moment P L (T-C2, lines 238 to 243) | `<= 1e-8` each | ADR 0385 K3 | `2.9e-10` | 34 | code verification |
| S2 | a10 | the Poisson width change of the root section against beam theory, top and bottom (T-C2, lines 254, 255) | `<= 0.1` each | ADR 0385 S2 | `2.7e-6` | 3.7e4 | solution verification |
| R2 | a10 | `u_y` at both neutral nodes: abs(ratio_both - ratio) (T-C2, line 261) | `<= 1e-3` | ADR 0385 R2 | `1.4e-15` | 7e11 | code verification |
| R1 | a10 (record) | the full clamp of ADR 0292 C1 beside C2: abs(ratio_clamp - 0.981949), and abs(ratio_clamp - 1) (T-R1, lines 271, 272) | `<= 1e-6`; `> 1e-2` | ADR 0385 R1 | `2.8e-7`; `1.805e-2` | 3.6; 1.8 | solution verification |
| T2a | a11 | thick cylinder, 8 x 8 curved Hex20 mesh (ADR 0385 D2): max abs(u_r / u_r(a) - 1) at the bore (T-T2, line 353) | `<= 2e-3` | the acceptance of F-389 | `6.07e-6` | 330 | solution verification |
| T2b | a11 | the same: max abs(s / s_L(a) - 1), hoop stress of `nodal_average` at the bore (T-T2, line 354) | `<= 1e-2` | the acceptance of F-389 | `3.75e-3` | 2.7 | solution verification |
| T1a | a11 | ADR 0292's 4 x 8 mesh: bore displacement (T-T1, line 1426) | `<= 2e-3` | the acceptance of F-389 | `7.3e-5` | 27 | solution verification |
| T1c | D6 | bore mid-edge nodes on the circle, 4 x 8 (T-T1, line 1401) | `<= 1e-15` | ADR 0292 T1c | `1.1e-16` | 9.1 | code verification |
| M1 | a12 | manufactured solution of F-378, cases D and T, L2 order of the finest pair (T-M, lines 1181, 1184) | `>= 2.7` | the acceptance of F-389 | 3.049 | 1.13 | solution verification |
| M2 | a12 | the same: energy order, monotone fall (T-M, lines 1182, 1185, 1172) | `>= 1.8`; monotone | ADR 0292 M2 | 2.012 | 1.12 | solution verification |
| B1 | a13 | box mass, centre, inertia tensor (T-B, lines 1214, 1216, 1222) | `<= 1e-12` | the acceptance of F-389 | `2.9e-15` | 345 | code verification |
| B2 | a14 | fixed-free bar, 8 elements, `nu = 0`: abs(f_1 / f_exact - 1), mode 0 axial, upper bound (T-B, lines 1255, 1262, 1263) | `<= 1e-3`; holds; `>= -1e-12` | the acceptance of F-389; ADR 0292 B2 | `1.03e-6` | 970 | solution verification |
| U1 | a15 | upgrade of a 3 x 2 x 2 box: 111 = 36 + 75 nodes, midpoints bit for bit, sets, Tet4 refused (T-U, lines 1283 to 1315) | holds | the acceptance of F-389; ADR 0292 U1 | holds | 1 | code verification |
| S1 | brief | `cargo test -p rcfd-fem --release --lib` passes, and `git diff 1377d2c6 --stat -- crates` is empty | pass; empty | rule 2, rule 7 | pass | 1 | unchanged default output |
| G1 | brief | `cargo test -p rcfd-api --release --test baseline_hashes` | pass | rule 3; tolerance table, "Bit-identity of default output" | pass | 1 | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case (the cantilever and Lame are closed
forms of the continuum).

Beside these, by rule 7: `python scripts/fmt_check.py rcfd-fem` and `cargo clippy -p rcfd-fem --release --all-targets
-- -D warnings` before the registered run (no source of the crate changes), `cargo test -p rcfd-cli --release --test
docs_site` (this ADR is under `docs/`), `python scripts/roadmap_proposals.py check` on the proposal file, and `python
scripts/process_report.py --check`. Each is made once; an output already shown is not made again.

## Negative controls and planned mutations (rule 16)

Negative controls (each must hold, else its check is not sensitive):

| Id | Control (test, line) | Expected |
|---|---|---|
| N1 | P1 with the cubic field `1e-3 (x^3, y^3, z^3)` (T-P, line 687) | interior error `> 1e-6` (ADR 0292: 0.2226) |
| N2 | the clamped cantilever with Hex8 on the same mesh (T-N2, line 1383) | ratio `< 0.9` (ADR 0292: 0.369197) |
| N3 | M1 case D with the lambda term reversed (T-M, lines 1187, 1188) | orders `< 0.5` (ADR 0292: 0.001, -0.003) |
| N4 | rank with `gauss_2` (T-E1, line 507) | `< 54` (ADR 0292: 48) |
| SN1 | the support with `u_z` at `n0` only (T-SN1, line 288) | refused with `RigidBodyMotionFree` |
| SN2 | the full clamp's root width changes (T-R1, line 274) | exactly 0 |
| SN3 | the bore on ADR 0292's 4 x 8 mesh in ADR 0385's code (T-SN3, line 362) | T2b measure `> 1e-2` (ADR 0385: 1.1681e-2) |

The mutations are ADR 0292's nine (named MU1 to MU9 here, ADR 0292's M1 to M9, apart from the manufactured-solution row
M1), applied by exact text replacement in `crates/rcfd-fem/src/hex20.rs` with the search and replacement strings of ADR
0292's script, copied unchanged to the scratch folder as `mutate_adr0292.py` with only the paths and the command changed.
A mutation is caught when at least one of its catchers prints `MISSED` or its test fails. Each mutation's data reaches
the catcher's line through `hex20.rs` alone (the element functions, rules, faces, volume and the upgrade are the code the
row measures), as ADR 0292 registered.

| Id | Mutation | Must be caught by (at least one) |
|---|---|---|
| MU1 | corner function: `s - 2` becomes `s - 1.9` (values only) | E1 |
| MU2 | corner derivative: the `- 1` becomes `- 0.9` (derivatives only) | E2 |
| MU3 | stiffness rule `gauss_2` | E5 |
| MU4 | face 1 lists mid-edge node 17 in place of 13 | E0, L1 |
| MU5 | upgrade: the mid-edge node at `p_a` instead of the midpoint | U1 |
| MU6 (committed) | `volume` with `gauss_2` | E7 |
| MU7 | mass rule `gauss_2` | E8 |
| MU8 | upgrade: node sets not extended by the mid-edge nodes | U1 |
| MU9 | face functions: the mid-edge factor `/ 2` becomes `/ 4` | L1 |

MU6 is already committed as `crates/rcfd-fem/tests/si_hex20.mutation.patch` (F-508, ADR 0902); it applies to 1377d2c6,
and its first line names `e7_e8_volume_and_mass`, which exists and runs. It is reused, not edited, and no further patch
is committed (rule 2).

The mutations are applied one at a time to a single `git archive` copy of the branch head (this commit) in the scratch
folder, `hex20.rs` restored from an unmutated copy before the next and compared byte for byte at the end, all built in
the copy's `target/mutation`. Before each run `git diff --no-index --stat` of the unmutated and the mutated file shows the
change. For each, both test files are run once with `--no-fail-fast -- --test-threads=1 --nocapture`
(`cargo test -p rcfd-fem --release --target-dir target/mutation --test si_hex20 --test si_hex20_support_bore`), and the
rows that print `MISSED` and the failing tests are recorded. The committed patch is then applied in the same copy by
`git apply` (after the restore) and its first line's command run there once; the copy is deleted afterwards.

## Size

Size (agent): done; 0; 0; 0; 210000

(Expected done: every row met at the earlier code, the two corrected set-ups met by ADR 0385 on unchanged lines of
`hex20.rs`; no amendment is expected. No further registration. No heavy run: both test files run in seconds in release;
the mutation copy rebuilds `rcfd-fem` ten times. No question for the maintainer expected beyond the scope of C2 and T2,
recorded below. Bytes to read: the brief's 64184 plus the two test files (about 75000), ADRs 0383 and 0385 (41000) and
ADR 0970 (31000).)

## Decision rule

- **done** for F-389: every row of the check table (E0 to G1) and every negative control holds in its registered run,
  with no amendment of this registration; the defaults are bit-identical (S1, G1); and each of MU1 to MU9 is caught by
  at least one of the rows it must be caught by.
- **partial**: otherwise: a row missed (recorded as a miss with its number and its cause; by rule 2 it would be held as a
  `*_known_miss` record with its limit intact, which needs an amendment, and the item stays partial), a row met only
  after an amendment, a row not run, or a mutation not caught by a row it must be caught by.
- **todo**: the test files could not be run, or a default bit changed.

## What is not covered

- What ADR 0292 lists under "Limits (what is not covered)", less what F-484 (ADR 0383) has since added (the model path
  of Hex20 face loads and `face_area` of an 8-node face): the mass rule exact on affine Hex20 only; no reduced
  integration; no transition elements; no stress check of the cantilever.
- ADR 0292's four ignored records (L3, the first cantilever run, the T1 and C1 known misses) are not run (rule 2).
- ADR 0385's own mutations (Mu1 to Mu5, on the test file) are not run: the brief asks for ADR 0292's.
- The whole `rcfd-fem`, `rcfd-post` and `rcfd-io` integration suites (ADR 0292 S1 as first registered) are not run: no
  file under `crates/` changes, and rule 7 leaves the whole suites to the lead's full run.

## Open questions for the maintainer

1. **Does C2 (the support of beam theory) and T2 (8 radial elements) answer clauses a10 and a11?** Options: (a) yes:
   the acceptance fixes `L/h`, `nu`, one element through the thickness and ten along, and "a curved mesh", and C2 and T2
   keep every one of them, changing only what the acceptance leaves open (the root condition, derived in ADR 0385 D1 as
   the one the closed form assumes; the radial count); (b) no: "cantilever" means the full clamp and the 4 x 8 mesh of
   ADR 0292 is the acceptance's, so the item stays partial whatever this run gives. Taken (a) on the maintainer's
   standing instruction of 2026-11-11 (take the recommendation), restated on 2026-11-26, as the brief's decision of
   2026-11-30 directs; it changes no default, golden or scope.

## Addendum 1: results (2026-12-01)

Commits: the registration b65ee60c (alone); this addendum with the proposal file. No library or test file changed, no
patch was committed (the committed MU6 patch was reused), and nothing was amended. Before the run, once each: `python
scripts/fmt_check.py rcfd-fem` (397 target files in 10 batches, exit 0) and `cargo clippy -p rcfd-fem --release
--all-targets -- -D warnings` (clean). The registered run, made once, at b65ee60c (log
`f389-hex20-unamended-scratch/run1.log`): `si_hex20` 10 passed, 0 failed, 4 ignored (ADR 0292's four records, not run);
`si_hex20_support_bore` 5 passed, 0 failed. Then once each `rcfd-fem --lib` (`lib.log`) and `baseline_hashes`
(`g1.log`). Every number below is the one those runs printed.

| Id | Limit | Measured | Met |
| --- | --- | --- | --- |
| E0 | holds | `PENDING` none; node order of VTK type 25; faces as ADR 0292 D1; face mid-edge nodes between consecutive corners | yes |
| E1 | `<= 1e-14` | `4.44e-16`; `8.88e-16` | yes |
| E1b | `<= 1e-14` | `4.44e-16`; `1.22e-15` | yes |
| E1c | `<= 1e-15` | `0` | yes |
| E2 | `<= 1e-7` | `2.62e-11` | yes |
| E2b | `<= 1e-7` | `4.28e-11` | yes |
| E3 | `<= 1e-13` | `1.78e-15` | yes |
| E4, 21 elements | `<= 1e-13` each | `7.0e-17` to `1.59e-16` (reference `8.16e-17`) | yes |
| E5, 21 elements | `= 54` each | 54 on all 21 (null eigenvalues `<= 1.02e-16`; smallest non-zero `8.9e-3` to `1.19e-2` of lambda_max) | yes |
| E6, 21 elements | `<= 1e-11` each | `4.99e-16` to `1.23e-15` (reference `5.41e-16`) | yes |
| E7 | `<= 1e-13` | reference `0`; distorted `6.66e-16` | yes |
| E8 | `<= 1e-13` | `7.27e-16` | yes |
| P1 | `<= 1e-10` | `4.37e-15` (208 nodes, 44 interior, 132 unknowns) | yes |
| P2 | `<= 1e-10` | strain `9.63e-14`; nodal stress `3.52e-14` | yes |
| L1 | `<= 1e-13`; outward | box `1.11e-16`, affine `1.55e-16`; outward on all 12 faces | yes |
| L2 | `<= 1e-10` | elongation `5.01e-14`; lateral y `9.02e-13`; lateral z `1.63e-12` | yes |
| C2 | `<= 1e-2` | `3.92e-4` (ratio 0.999608; `delta = 1.602491e-3` m, `delta_T = 1.603120e-3` m) | yes |
| K1 | holds | 8 root nodes; neutral nodes `(0, 0, 0.05)`, `(0, 0.1, 0.05)` | yes |
| K2 | holds | accepted | yes |
| K3 | `<= 1e-8` each | `1.81e-10`, `2.92e-10`, `6.92e-11`, `1.34e-11`, `1.98e-11`, moment `1.28e-10` | yes |
| S2 | `<= 0.1` each | top and bottom `2.65e-6` | yes |
| R2 | `<= 1e-3` | `1.44e-15` | yes |
| R1 | `<= 1e-6`; `> 1e-2` | `2.79e-7`; `1.805e-2` (the full clamp, ratio 0.981949) | yes |
| T2a | `<= 2e-3` | `6.07e-6` (8 x 8) | yes |
| T2b | `<= 1e-2` | `3.7485e-3` (8 x 8) | yes |
| T1a | `<= 2e-3` | `7.31e-5` (4 x 8) | yes |
| T1c | `<= 1e-15` | `1.11e-16` | yes |
| M1 | `>= 2.7` | case D 3.0492; case T 3.0527 | yes |
| M2 | `>= 1.8`; monotone | case D 2.0237; case T 2.0124; both monotone | yes |
| B1 | `<= 1e-12` | mass `2.89e-15`; centre `2.15e-15`; inertia `1.04e-15` | yes |
| B2 | `<= 1e-3`; mode 0 axial; `>= -1e-12` | `1.03e-6` (1261.887 Hz); mode 0 axial; positive | yes |
| U1 | holds | 111 = 36 + 75, 75 mids, midpoints bit for bit, node sets 21, 21, 29, 29, 29, 29, other sets equal, Tet4 refused naming block 0 | yes |
| S1 | pass; empty | `rcfd-fem --lib` 17 passed, 1 ignored (its own); `git diff 1377d2c6 --stat -- crates` empty | yes |
| G1 | pass | `baseline_hashes` 3 passed, 1 ignored (its own, unchanged) | yes |

Printed, not asserted (as registered): T1b on 4 x 8 `1.1681e-2`, ADR 0292's known miss, unchanged.

Negative controls: N1 `0.2226` (above `1e-6`); N2 Hex8 ratio `0.369197` (below 0.9); N3 orders `0.0010` and `-0.0032`
(below 0.5); N4 rank 48 (below 54); SN1 refused with `RigidBodyMotionFree` (one free rotation about the x axis); SN2
width changes exactly `0`, `0`; SN3 `1.1681e-2` (above `1e-2`). All hold.

Against the earlier runs: every number equals ADR 0292's Addendum 1 or ADR 0385's Addendum 1 to its printed digits. The
later changes of the shared files recorded before the run changed no registered number.

**Mutations** (one `git archive` copy of b65ee60c, `mutate_adr0292.py` with ADR 0292's strings unchanged, `target/mutation`
in the copy; each log shows the one-file diff and a `Compiling rcfd-fem` line; `mut_MU*.log`; each run once with
`--no-fail-fast`; `hex20.rs` restored byte for byte at the end):

| Id | Must be caught by | Caught by (rows that printed `MISSED`, or a failed test) | As registered |
| --- | --- | --- | --- |
| MU1 | E1 | E1 (`0.1`), E1b, E1c, E2, E2b; also B1, B2, M1, M2 | yes |
| MU2 | E2 | E2 (`4.77e-2`), E2b; also E7, L2, B1, B2, M1, M2, C2 (`0.249`), S2, R1, T1a, T2a, T2b (`0.248`) | yes |
| MU3 | E5 | E5 (rank 48 on all 21 elements); also P1, P2, K2 (singular stiffness), and the tests of R1, T2 and SN3 | yes |
| MU4 | E0, L1 | E0 (faces table, face mid-edge nodes), L1 (`0.311`); also M1 and M2 case T | yes |
| MU5 | U1 | U1 (the upgrade refused by `add_block` with `InvertedElement` before the position check, as in ADR 0292), and every test that upgrades a mesh in both files | yes |
| MU6 (committed) | E7 | E7 (`1.34e-4`) only; also by the committed patch's own command (below) | yes |
| MU7 | E8 | E8 (`0.1667`) only, as in ADR 0292 | yes |
| MU8 | U1 | U1 (node sets 9, 9, 12, 12, 12, 12; other sets); also P1, P2, M1, M2, B2, R1, T1a, T2a, T2b, and the tests of C2 and SN1 | yes |
| MU9 | L1 | L1 (`0.1667`); also L2, M1, M2 case T, C2 (`0.556`), K3, S2, R1, T1a, T2a, T2b (`0.481`) | yes |

Nine of nine caught, each by the row it had to be caught by. The corrected rows C2 and T2b are reached by every mutation
of the element functions or the face loads (MU2, MU3, MU5, MU8, MU9).

The committed patch `crates/rcfd-fem/tests/si_hex20.mutation.patch`, applied with `git apply` to the restored copy (diff:
`hex20.rs`, one line), and its first line's command run once there: `Compiling rcfd-fem`, E7 distorted `1.3446e-4`
MISSED, 1 failed, exit 101, as the patch expects (`patch.log`). The mutation copy was deleted after the runs.

**Deviations.** None: no amendment, no limit changed, no test edited, ignored or run again. The form of a10 and a11
(C2, T2) was registered before the run (open question 1). `cargo test -p rcfd-cli --release --test docs_site` was run
once on the registration before its commit (2 passed); it, `python scripts/roadmap_proposals.py check` and `python
scripts/process_report.py --check` are run after this addendum is committed, and their results are in the report to the
lead (an ADR is not edited after its commit).

What was not run: ADR 0292's four ignored records (rule 2, as registered); ADR 0385's own mutations; the whole
`rcfd-fem`, `rcfd-post` and `rcfd-io` suites (the lead's full run).

Size (actual): done; 0; 0; 0; 220000

**Decision by the registered rule: done.** Every row E0 to G1 and every negative control holds in the one registered run
with no amendment of this registration; the defaults are bit-identical (S1, G1); each of MU1 to MU9 is caught by a row it
had to be caught by. F-389's acceptance is met clause by clause on main, the cantilever (one Hex20 through the thickness,
ten along, `nu = 0.3`) with the support of beam theory at `3.9e-4` against 1 percent and the thick cylinder on the curved
8 x 8 mesh at `6.1e-6` (displacement) and `3.75e-3` (hoop stress) against 0.2 and 1 percent; that reading of a10 and a11
is open question 1, taken by the standing instruction.

### Open questions for the maintainer

Question 1 (C2 and T2 as the form of a10 and a11) was taken as recorded above; no other question of scope came up.

### For the lead: roadmap entries

> Proposed status: done.

> ADR 0976, 2026-12-01, done: ADR 0292's checks run again on main with the cantilever and the bore in the set-ups of ADR 0385 from the start (one Hex20 through the thickness and ten along, nu = 0.3, with the support of beam theory; the curved 8 x 8 bore), no amendment and no change of library or test; every clause met: cantilever 3.9e-4 (limit 1 percent), bore displacement 6.1e-6 and hoop stress 3.75e-3 (limits 0.2 and 1 percent), the element, patch, face-load, uniaxial, manufactured-solution, mass, bar and upgrade rows at ADR 0292's numbers; default bits unchanged (baseline_hashes); nine of nine mutations caught (MU6 by its committed patch).

## Answers of the maintainer (2026-12-01), written by the lead

Question 1 (do C2, the beam-theory support, and T2, the 8 x 8 bore mesh, satisfy the acceptance's cantilever and thick-cylinder clauses): option (a), yes, both keep every quantity the acceptance names and it names no root condition or element count, on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always); the full clamp (0.981949) is recorded beside C2, and the maintainer was told this reading can be reversed. Merged at 1ad5a368; F-389 recorded done.

## Answer of the maintainer (2026-12-04)

The lead's answer to question 1 (C2 and T2 satisfy the cantilever and thick-cylinder clauses) stands, the maintainer's answer of 2026-12-04 ("approve all recommendations", to the lead's decision brief of that day).
