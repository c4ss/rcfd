# ADR 0937: F-1038 registration: a material orientation reference for shell and layup blocks

Status: **REGISTERED 2026-11-30, written before any code of F-1038 and before any run of its checks.** Nothing of F-1038
was written, compiled or run before this text. Results go in the addenda at the end; nothing above them is changed after
a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1038-layup-orientation-reference.md` ([the brief](briefs/f1038-layup-orientation-reference.md)) and
follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch
`f1038-layup-orientation-reference`, at the brief's commit e2943556 (equal to `origin/main` when this was written).
Scratch folder `E:/projects/cfd/w49i-work/f1038-layup-orientation-reference-scratch`. The item was scoped by
[ADR 0931](0931-three-solver-gaps-of-a-rotating-turbine-on-an-imported-mesh-scoping-record.md) (key
`layup-orientation-reference`, gap 1); its deps are F-428
([ADR 0496](0496-f428-registration-laminated-shell-layup-ply-stresses-failure.md)) and F-591
([ADR 0502](0502-f591-registration-laminated-shell-body-loads-and-prestress.md)); F-709
([ADR 0635](0635-f709-registration-the-torque-free-centrifugal-load-of-a-layup-with-a-first-mass-moment.md)) is the
third layup item whose tests must keep their bits.

## The item

The acceptance of F-1038 (read from `docs/roadmap.json` by a script), unchanged:

> Every limit not stated here is registered in the ADR before the run. A Shell or Layup block takes an optional reference vector r; on each facet the material axis 1 is the projection of r onto the facet plane and the ply angle is measured from it about the normal; a facet whose normal is within a registered angle of r is refused naming the element. Checks: the layup plate of F-428 meshed again with each facet's node order permuted (every start node, both directions that keep the normal) gives the displacement within 1e-12 relative and the ply stresses within 1e-10 of the unpermuted mesh when the reference is given; on facets whose first edge lies along r the results equal those without the reference bit for bit; the off-axis coupon of F-428 with the reference turned by theta gives the ply stresses and the Tsai-Hill failure stress of the coupon at angle theta within 1e-10; without the reference every result keeps its bits.

Clauses: **c0** every limit registered here; **c1** a Shell or Layup block takes an optional reference `r`, the material
axis 1 of a facet is the projection of `r` onto its plane, the ply angle is measured from it about the normal; **c2** a
facet whose normal is within a registered angle of `r` is refused naming the element; **c3** the layup plate of F-428 with
every facet's node order permuted gives the displacement within `1e-12` relative and the ply stresses within `1e-10` of the
unpermuted mesh, the reference given; **c4** on facets whose first edge lies along `r` the results equal those without the
reference bit for bit; **c5** the off-axis coupon of F-428 with the reference turned by `theta` gives the ply stresses and
the Tsai-Hill failure stress of the coupon at `theta` within `1e-10`; **c6** without the reference every result keeps its
bits.

Readings, fixed now:

- **"both directions that keep the normal"** (c3). A cyclic shift of a facet's nodes keeps its normal; a reversal of the
  node order reverses the normal `e_3` and with it the side on which the first ply lies (plies are listed from the `-e_3`
  side, `laminate.rs` lines 4 to 6), so a reversed facet is a mirrored laminate, not the same model. Of the eight orders
  of a quadrilateral the four that keep the normal are the four cyclic shifts, one per start node. The check runs those
  four on every facet at once and one mesh with mixed shifts (facet `e` shifted by `e mod 4`). Reversed orders are not in
  c3 (see "What is not covered" and question 1).
- **"first edge lies along r"** (c4): the projected first edge and the projection of `r` point the same way; then the
  angle of D2 is exactly zero in floating point on the meshes of the check (arithmetic 2), and the code takes the plies as
  given.
- **"relative"** (c3): the displacement difference is `max abs(u_p - u_0) / max abs(u_0)` over every unknown; the ply
  stress difference is `max abs(s_p - s_0) / max abs(s_0)` over every element, ply, face (bottom, top) and component of
  `layup_response`, `s_0` of the unpermuted mesh. Elements keep their index under the permutation, so the comparison is
  element by element.
- **c5** is read as in F-428's CP1 and CP2 (ADR 0496 a7, a8; `sa_laminate.rs` `cp1_cp2_n5_off_axis_coupon`): ply stresses
  against `sigma (c^2, s^2, -s c)` divided by `sigma`, the Tsai-Hill failure stress `reserve * sigma` against
  `(c^4/X^2 + (1/S^2 - 1/X^2) s^2 c^2 + s^4/Y^2)^(-1/2)` relative, at 15, 30, 45 and 60 degrees, with the ply at angle 0
  and `r = (cos theta, sin theta, 0)`; also with an out-of-plane part, `r = (cos theta, sin theta, 0.5)`, whose
  projection is the same.
- **c1 on a Shell block.** A Shell block's section is isotropic (`homogeneous_section` takes `E`, `nu` of
  `structural_young_poisson`, `shell.rs` lines 300 to 304, 456 to 467), so no result of a Shell block depends on in-plane
  material axes. A Shell block (Shell4 or Shell3) takes the reference and is refused by c2 like a layup; its results are
  otherwise those without the reference, bit for bit (row SB). Whether its output should be given in the reference axes is
  question 2.

## What was read

AGENTS.md, the rules (version 6) and the brief, each in full, first. ADR 0931 lines 1 to 60 and 150 to 175 (the request,
gap 1 with its evidence, the item's acceptance text). ADR 0496: the acceptance (line 23), the readings of a7 and a8 (lines
37 to 57), D1 and D2 headings (lines 104, 138), arithmetic 6 (the coupon, lines 347 to 357), the check rows CP1, CP2 and
the mutation table (lines 382 to 426), the results of CP1 and CP2 (lines 503, 504). The library on main e2943556:
`crates/rcfd-fem/src/laminate.rs` in full (572 lines); `crates/rcfd-fem/src/shell.rs` lines 1 to 80 (module doc), 210 to
312 (`facet`, `moduli`), 425 to 485 (`SectionStiffness`, `homogeneous_section`, `section_of`), 1086 to 1100
(`model_section`), 1470 to 1560 (thermal loads of a model), 1604 to 1780 (`model_facet`, `check_shell_model`,
`model_element_stiffness`, `model_membrane`, `model_element_mass`), 1780 to 1830 and 1915 to 2095 (`stresses`,
`layup_centre`, `centre_strains`, `layup_stresses`), and the list of its functions; `crates/rcfd-fem/src/mesh.rs` lines 300
to 520 (`BlockProperty`, `Ply`, the constructors, `ElementBlock`) and 600 to 700 (`set_block_property`); in
`crates/rcfd-fem/src/shell3.rs` `model_facet` (line 1085) and `Facet3::axes` (line 157); the call sites of `plies`,
`section_of`, `model_section` and `laminate::laminate` in `crates/rcfd-fem/src` (a search); `solve.rs` lines 32 to 183
(`StaticSolver`, default `Direct`, envelope `L D L^T`). Tests: `crates/rcfd-fem/tests/sa_laminate.rs` lines 1 to 165 and
415 to 700 (helpers, PL1, ST, CP), `sa_laminate_default_bits.rs` in full (183 lines); the heads of
`sa_laminate_body.rs` and `sa_layup_centrifugal_first_moment_f709.rs`. The newest registration, ADR 0930, for the form;
`scripts/process_report.py` (`checks_table`, `sec_r`); one committed mutation patch for its form.

No external source is used: the design is first principles (a projection and a rotation about one axis), and the closed
forms and limits of c3 to c5 are those of the acceptance and of ADR 0496's coupon (arithmetic 6), which this record does
not re-derive.

### Arithmetic done beforehand

1. **The angle of the reference in the element axes.** The facet gives orthonormal `e_1`, `e_2` in its plane and the
   normal `e_3` (`shell.rs` lines 218 to 290). The projection of `r` onto the plane is `p = r - (r . e_3) e_3`, and
   `p . e_1 = r . e_1`, `p . e_2 = r . e_2` because `e_1`, `e_2` are orthogonal to `e_3`. So the material axis 1, `m_1 =
   p/|p|`, makes the angle `phi = atan2(r . e_2, r . e_1)` with `e_1` about `e_3`, and no normalisation is needed.
2. **Zero on a first edge along r.** On a facet in the plane `z = 0` with its first edge along `+x`, `e_3 = (0, 0, +-1)`
   exactly (the cross product of two in-plane diagonals has zero `x`, `y` parts and `sqrt(n_z^2) = abs(n_z)` in IEEE
   arithmetic), `e_1 = (1, 0, 0)` exactly, and `e_2 = e_3 x e_1 = (0, +-1, 0)` exactly. For `r = (a, 0, b)`, `a > 0`, `r .
   e_2` is an exact zero and `atan2(+-0, a) = +-0`, which compares equal to zero; the code then uses the plies as given
   (D2), so the bits are those without the reference whatever `b` is.
3. **Rotations about one axis add.** A ply at angle `theta_k` from `m_1` about `e_3` is at `theta_k + phi` from `e_1`
   about `e_3`; the existing transforms `T_s`, `T_e`, `Qbar`, `alphabar`, `Hbar` of ADR 0496 D1 take that angle. So the
   element sees the plies of its block with every angle increased by `phi`, and nothing else changes: the stacking
   (`-e_3` side first), the thicknesses and the mass moments do not depend on the angle.
4. **Invariance under a cyclic shift.** A shift by one maps `d_1 = x_2 - x_0`, `d_2 = x_3 - x_1` to `d_2`, `-d_1`, and
   `d_2 x (-d_1) = d_1 x d_2` exactly in floating point (negation is exact and each component is the same difference of
   the same products), so `e_3` and the side of the first ply are kept. `e_1` turns to the next projected edge; `phi`
   turns with it, so `theta_k + phi` is, up to rounding, the angle from the new `e_1` to the same fibre. The bilinear
   membrane, the MITC4 shear (tied at the four edge mid-points) and the drilling term of the element are the same
   isoparametric element under a cyclic relabelling, so the global matrices agree up to rounding.
5. **Size of the rounding in c3.** The element matrices of the shifted mesh differ from the unshifted ones by a few units
   of the last place of their entries. On the bending field of the plate the large transverse-shear entries (`kappa G t`)
   nearly cancel in `K u`; their rounding does not, so `abs(du)/abs(u)` is of order `1e-16 kappa G t / (D / a^2)`
   `= 1e-16 * 12 kappa G a^2 / (E t^2)`. With `kappa = 5/6`, `G/E` about `0.16` (`G12 / E1` of the ply), `a = 1`, `t =
   0.01`: about `1.6e-13`. The estimate for c3's displacement row is therefore `2e-13` (margin 5 against `1e-12`); the ply
   stresses take the same relative perturbation of a smooth field and the rounding of `phi` (`1e-16`), estimate `2e-13`
   (margin 500).
6. **The refusal angle.** With the normal tilted by a small angle `delta`, the projection `p` changes in the plane by
   `-delta' (r . e_3)` with `abs(delta') = delta`, while `abs(p) = abs(r) sin(beta)`, `beta` the angle between `r` and the
   normal line. So `m_1` turns by up to `delta cot(beta)`. Requiring an amplification `cot(beta) <= 10` gives `beta >=
   atan(0.1) = 5.71` degrees; registered: **6 degrees** (`cot 6 deg = 9.51`). A facet is refused when `abs(r x e_3) <
   sin(6 deg) abs(r)`, that is when `r` is within 6 degrees of `+e_3` or of `-e_3`.

## Design

- **D1. The reference on the block.** `SolidMesh::set_shell_orientation(block, r)` stores `r` on the block
  (`ElementBlock::shell_orientation() -> Option<Vec3>`, `None` by default). It refuses a block that does not exist, a block
  whose kind is not Shell4 or Shell3 (`FemError::UnsupportedKind`), and an `r` that is not finite or is zero
  (`InvalidValue { key: "orientation" }`). It does not touch `BlockProperty`, so every pattern on it, every constructor and
  every caller elsewhere is unchanged; a block without the call has `None` and takes no new code path.
- **D2. The ply angles of an element.** `shell::reference_angle(axes, r) -> Result<f64>` gives `phi` of arithmetic 1 or the
  refusal of D3. A crate function `oriented_plies(mesh, e, plies)` returns the block's plies unchanged (borrowed) when the
  block has no reference or `phi == 0.0`, and otherwise a copy with every angle increased by `phi`. It is called where a
  Shell4 layup's angles enter: the section (`model_section`, hence the stiffness on every path that assembles it), the
  thermal load and the through-thickness gradient load of a model, `shell::stresses` of a layup (hence the pre-stress of
  `geometric_struct`), and `laminate::layup_response`. The mass, the body loads, the spin-softening mass, the Coriolis
  matrix and the thickness take the plies as given: they do not depend on the angle (arithmetic 3).
- **D3. The refusal.** A facet whose normal is within `MIN_REFERENCE_ANGLE_DEGREES = 6.0` of `r` (arithmetic 6) is refused
  as `FemError::Element { element, source: InvalidValue { key: "orientation" } }`, the message giving the angle and the
  limit. `check_shell_model` checks every element of a block with a reference (Shell4 by its facet, Shell3 by its own
  facet's axes), so the static, modal and other solves that validate the model refuse before assembling; `oriented_plies`
  refuses the same way where it is reached without that check.
- **D4. Shell blocks.** A Shell block with a reference is checked by D3 and otherwise unchanged (the section is
  isotropic).

Everything is opt-in: no existing call stores a reference, so every model built without `set_shell_orientation` runs the
code it ran before. `BlockProperty`, `Ply`, the laminate functions and their signatures are unchanged.

## Checks

The registered run is made once, in release, with `CARGO_TARGET_DIR` under the scratch folder and `CARGO_BUILD_JOBS=8`:

1. `cargo test -p rcfd-fem --release --test sa_layup_orientation_f1038 --test sa_layup_orientation_f1038_bits --
   --test-threads=1 --nocapture` (every row below but DB2 and B1),
2. `cargo test -p rcfd-fem --release --lib` and the named existing test files of the layup and of the shell paths touched:
   `--test sa_laminate --test sa_laminate_default_bits --test sa_laminate_body --test sa_laminate_body_default_bits
   --test sa_laminate_body_default_bits_b --test sa_layup_centrifugal_first_moment_f709 --test si_shell_thermal
   --test si_shell_thermal_gradient_layup_bits` (DB2),
3. `cargo test -p rcfd-api --release --test baseline_hashes` (B1; `shell.rs` is a shared solver file).

New test files (owned): `crates/rcfd-fem/tests/sa_layup_orientation_f1038.rs` (tests named below) and
`crates/rcfd-fem/tests/sa_layup_orientation_f1038_bits.rs` (`db1_layup_defaults_keep_their_bits`). Each row prints its
number and `met` or `MISSED` before its test's one assertion, so the miss of a row does not hide the others. Margins are
limit over the figure in the estimate column (for a lower bound, that figure over the limit), 1 for a row that holds or not.

| Id | Clause | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| P1 | c3 | the simply supported `[0/90]s` plate of F-428's PL1 (16 x 16 Shell4, `t = 0.01`, the sinusoidal load, the prescribed unknowns of `ss_layup_plate`), `r = (1, 0, 0)`; meshes with every facet shifted by 1, 2, 3 and one with facet `e` shifted by `e mod 4`, each against the unshifted mesh with `r`: displacement `max abs(u_p - u_0) / max abs(u_0)`; ply stresses as read above (`p1_layup_plate_with_permuted_facets`) | `<= 1e-12`; `<= 1e-10` | the acceptance of F-1038 | `2e-13`; `2e-13` (arithmetic 5) | 5; 500 | code verification |
| P2 | c3 | the same plate and supports with the unsymmetric angle-ply layup `[45/-45/0/90]` of the same ply (each `t/4`) and `r = (cos 30 deg, sin 30 deg, 0.2)`, the same four permuted meshes, the same two measures (`p2_angle_ply_plate_with_permuted_facets`) | `<= 1e-12`; `<= 1e-10` | the acceptance of F-1038 (c3's limits on a layup whose `phi` is not a multiple of 90 degrees) | `2e-13`; `2e-13` (arithmetic 5) | 5; 500 | code verification |
| P3 | c3 | F-428's heated unsymmetric `[0/90]` strip (`strip([A1, A2])` of `sa_laminate.rs`, 20 x 4 Shell4, origin clamped, `dT = 10 K`) with `r = (1, 0, 0)`, the same four permutations against the unshifted strip with `r`, the same two measures (`p3_heated_strip_with_permuted_facets`) | `<= 1e-12`; `<= 1e-10` | the acceptance of F-1038 (c3's limits on the thermal load of D2) | `2e-13`; `2e-13` | 5; 500 | code verification |
| NP1 | c3 (negative control) | P1's shift by 1 without the reference against the unshifted mesh: ply stress difference (in P1's test) | `> 1e-2` | ADR 0496 a7 (`tau12 = -sigma s c` changes sign between a 0 and a 90 degree ply) | `0.5` (the `tau12` of the twist `kappa_xy` changes sign) | 50 | code verification |
| NP2 | c3 (negative control) | P2's shift by 1 without the reference against the unshifted mesh with the reference: displacement difference (in P2's test) | `> 1e-4` | ADR 0496 D1 (`Qbar` of `[-45/45/90/0]` differs from that of `[45/-45/0/90]`) | `1e-2` | 100 | code verification |
| BT | c4 | the PL1 plate (unshifted) with `r = (1, 0, 0)` and with `r = (2, 0, 0.7)` against no reference: bits of the displacement and reactions, of `layup_response` (strain, curvature, every ply's strain and stress), of `shell::stresses`, and of the first four frequencies of `modal_analysis_with`; the off-axis coupon at 30 degrees (ply at 30 degrees) with `r = (1, 0, 0)` against no reference: bits of `layup_response` (`bt_first_edge_along_the_reference_gives_the_bits`) | equal bits, each | the acceptance of F-1038 | equal (arithmetic 2) | 1 | unchanged default output |
| CO1 | c5 | F-428's off-axis coupon (one ply of `ortho()` at angle 0, `t = 2 mm`, 10 x 2 Shell4 on 0.1 x 0.02, `sigma = 1 MPa` along `x`) with `r = (cos theta, sin theta, 0)` and with `r = (cos theta, sin theta, 0.5)`, theta 15, 30, 45, 60 degrees: max over elements and faces of `abs(s_i - want_i) / sigma`, `want = sigma (c^2, s^2, -s c)` (`co_off_axis_coupon_with_the_reference_turned`) | `<= 1e-10` | the acceptance of F-1038; ADR 0496 a7 | `1e-13` (ADR 0496's CP1 measured `2.7e-14` to `5.7e-14`) | 1000 | code verification |
| CO2 | c5 | the same runs: Tsai-Hill failure stress `reserve * sigma` per element and face against `(c^4/X^2 + (1/S^2 - 1/X^2) s^2 c^2 + s^4/Y^2)^(-1/2)`, relative | `<= 1e-10` | the acceptance of F-1038; ADR 0496 a8 | `1e-13` (ADR 0496's CP2 measured `2.8e-14` to `7.5e-14`) | 1000 | code verification |
| CO3 | c5 | the same runs against the coupon with the ply at `theta` and no reference: `max abs(s_r - s_theta) / sigma` | `<= 1e-10` | the acceptance of F-1038 ("the coupon at angle theta") | `1e-13` | 1000 | code verification |
| RF1 | c2 | a two-facet Shell4 layup mesh (element 0 in the plane `x = 0`, element 1 in the plane `z = 0`, sharing an edge) with `r = (0, 0, 1)`: `solve_static` refused with `FemError::Element { element: 1 }` whose source is `InvalidValue { key: "orientation" }`; the same with `r = (1, 0, 0)` names element 0 (`rf_a_facet_near_the_reference_is_refused_naming_it`) | refused, naming the element, both | the acceptance of F-1038 | as stated | 1 | code verification |
| RF2 | c2 | one Shell4 facet in `z = 0`, `r` at 5 degrees from `+e_3` and at 5 degrees from `-e_3`: refused as RF1 for a Layup block, a Shell block of Shell4 and a Shell block of Shell3; `r` at 7 degrees from `+e_3`: accepted (`solve_static` returns `Ok`) for the same three (in RF1's test) | refused at 5; accepted at 7 | D3, arithmetic 6 (the registered angle 6 degrees) | as stated | 1 | code verification |
| OR | c1 | `set_shell_orientation`: accepted on a Shell4 Layup, a Shell4 Shell and a Shell3 Shell block and read back by `shell_orientation()`; refused on a Hex8 block (`UnsupportedKind`), on a block that does not exist, and for `r = (0, 0, 0)`, `(NaN, 0, 0)`, `(inf, 0, 0)` (`InvalidValue { key: "orientation" }`) (`or_the_reference_is_set_read_and_refused_when_invalid`) | as stated, each | the acceptance of F-1038 (c1); D1 | as stated | 1 | code verification |
| SB | c1, c6 | the warped 3 x 3 Shell4 plate and the Shell3 plate of `sa_laminate_default_bits.rs` (Shell block, pressure, moment, temperature) with `r = (0.3, 0.8, 0.1)` against no reference: bits of the displacement and reactions and of `shell::stresses` (`sb_shell_blocks_with_a_reference_keep_their_bits`) | equal bits, each | D4; rule 3 | equal | 1 | unchanged default output |
| DB1 | c6 | layup models without a reference, against digests printed by the same file on the base e2943556 (with this registration committed, before any library code): the warped 3 x 3 Shell4 plate with an unsymmetric `[30/-45/90]` layup under pressure, moment and temperature (static displacement and reactions, `shell::stresses`, `layup_response`), its first four frequencies free of loads, its buckling factors under an in-plane end load (pre-stress through `geometric_struct`), the PL1 plate (static and `layup_response`) and the coupon at 30 degrees (`layup_response`) (`db1_layup_defaults_keep_their_bits`) | equal digests, each | the acceptance of F-1038 (c6); rule 3 | equal | 1 | unchanged default output |
| DB2 | c6 | the existing tests named in step 2 of the run, unedited, and `rcfd-fem --lib` | 0 failed (ignored records stay ignored) | the acceptance of F-1038 (c6; the brief names the layup tests of F-428, F-591, F-709); rule 3 | 0 failed | 1 | unchanged default output |
| B1 | c6 | `cargo test -p rcfd-api --release --test baseline_hashes` | pass | rule 3 | pass | 1 | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case. c0 is this table.

The base digests of DB1 are printed once, by `cargo test -p rcfd-fem --release --test sa_layup_orientation_f1038_bits`
with `EXPECTED = None` on the base with this registration committed, and written into the file before any library code;
that print is a recording, not the registered run of DB1.

Beside these, by rule 7, before the registered run: `python scripts/fmt_check.py rcfd-fem` and `cargo clippy -p rcfd-fem
--release --all-targets -- -D warnings`; after it: `cargo test -p rcfd-cli --release --test docs_site`, `python
scripts/roadmap_proposals.py check docs/roadmap/proposals/0937-F-1038.json` and `python scripts/process_report.py --check`.
Each is made once; an output already shown is not made again.

## Negative controls and planned mutations

The controls are NP1 and NP2 (without the reference a permuted mesh is a different model, so P1 and P2 can see a wrong
angle), and RF2's accepted side at 7 degrees (the refusal is not on every tilted reference).

"Caught" means at least one of the rows named prints `MISSED` or its test panics at that row in the mutant's run.

| Id | Mutation (site) | Must be caught by (at least one) |
|---|---|---|
| MU1 (committed, rule 16) | the sign of `phi` reversed in `reference_angle`: `atan2(-(r . e_2), r . e_1)` | CO1 (`tau12` at `-theta`), P2 |
| MU2 | `layup_response` takes the block's plies, not `oriented_plies` | CO1, P1 |
| MU3 | `model_section` takes the block's plies, not `oriented_plies` (stiffness without the reference) | CO1, P2 |
| MU4 | the refusal angle 6 degrees replaced by 0.6 degrees | RF2 |
| MU5 | the refusal removed from `check_shell_model` (only `oriented_plies` refuses) | RF2 (its Shell blocks reach no `oriented_plies`) |
| MU6 | `e_1` and `e_2` swapped in `reference_angle`: `atan2(r . e_1, r . e_2)` | BT, CO1 |
| MU7 | the thermal load of a model takes the block's plies, not `oriented_plies` | P3 |

MU1 is committed as `crates/rcfd-fem/tests/sa_layup_orientation_f1038.mutation.patch` (made with `git diff`), first line
`# expect-fail: cargo test --release -p rcfd-fem --target-dir target/mutation --test sa_layup_orientation_f1038
co_off_axis_coupon_with_the_reference_turned`. That test exists, is not ignored, runs eight coupon solves of 20 elements,
and every one passes through `reference_angle` with a nonzero `phi`.

The mutations are applied by a script, one at a time, to one `git archive` copy of the branch head (after the patch
commit) in the scratch folder, made a git repository so that `git diff --stat` is shown before each mutant run, the
source restored before the next, all built in the copy's `target/mutation`. For each, `sa_layup_orientation_f1038` is run
once with `--no-fail-fast -- --test-threads=1 --nocapture`; the rows that print `MISSED` and the panics are recorded. MU1
is applied by `git apply` of the committed patch and its first line's command run. A mutant that does not compile is not
a run and is reported as such. Every committed `*.mutation.patch` under `crates/` is checked to still apply to the branch
head (`git apply --check`).

## Size

Size (agent): done; 0; 0; 0; 160000

(Expected done: the change is a projection and an angle sum on a path whose transforms F-428 verified; c3's displacement
row has the smallest margin, 5, by arithmetic 5. No further registration expected. No heavy run: every test solves at
most a 16 x 16 shell plate. No question for the maintainer that blocks the item; two questions of scope are listed
below. Bytes to read: the brief's 51174 and the library and test sites listed above, about 160000.)

## Decision rule

- **done** for F-1038: every row P1, P2, P3, NP1, NP2, BT, CO1, CO2, CO3, RF1, RF2, OR, SB, DB1, DB2, B1 holds in its
  registered run with no amendment of this registration; the defaults are bit-identical (SB, DB1, DB2, B1); each of MU1 to
  MU7 is caught by a row it must be caught by; fmt and clippy clean.
- **partial**: otherwise, with the default rows SB, DB1, DB2, B1 met: a row or control missed (recorded as a miss with its
  number and cause, held as a `*_known_miss` record with its limit intact by an amendment), a row met only after an
  amendment, a row not run, or a mutation not caught by a row it must be caught by.
- **todo**: a default row (SB, DB1, DB2, B1) missed, or the tests could not be built or run.

## What is not covered

- Reversed node orders (normal reversed): a mirrored laminate, outside c3 by the reading above (question 1).
- The case file, the Gmsh import and the MCP tools: F-1039 to F-1041 take the reference to the solid case file; nothing
  here is in the case schema, the CLI or the MCP tools list.
- A reference per element or a field of references (a curved blade whose fibre direction turns along the span); one
  vector per block is what the acceptance asks.
- Shell3 layups stay refused (F-541, F-1019, F-1020); the corotated Newton path still refuses a layup.
- The output axes of `shell::stresses` (element axes) and of `LayupResponse::strain` and `curvature` (element axes) are not
  changed; only the ply results are in material axes, as before (question 2).
- The through-thickness gradient load takes the oriented plies (D2) but no row checks it with a reference; the pre-stress
  and buckling of a layup with a reference are not checked beyond DB1's default.

## Open questions for the maintainer

1. **Reversed facets.** A facet whose nodes are given in the reverse order has the opposite normal, so its first ply is
   on the other side: (a) keep the present convention (the plies follow the facet's normal; the case file of F-1040
   orients its shell groups consistently or refuses mixed normals), (b) add an optional second vector that fixes the side
   of the first ply, so a mesh with mixed normals gives one laminate. Recommendation: (a), with the consistency check in
   F-1039 or F-1040; (b) only if an imported blade mesh with mixed normals is met.
2. **Output axes of a Shell block with a reference.** (a) Keep `shell::stresses` in element axes (as now), (b) give them
   also in the reference axes when a reference is set. Recommendation: (a) here, (b) as part of F-1041 (the ply results in
   the solid case output), which decides the output form.

## Amendment 1 (2026-11-30): the missed rows of P1, P2 and P3 held as known-miss records

Written after the registered run of step 1 (Addendum 1 gives every number) and before any edit of a test. In that run
the displacement rows of P1 (shift 2: `4.48e-12`; shift `e mod 4`: `3.17e-12`), of P2 (shift 3: `1.64e-12`; shift `e mod
4`: `1.08e-12`) and of P3 (every shift, `6.6e-11` to `1.06e-9`), and P3's ply-stress row at shift 3 (`1.80e-10`), missed
their limits (`1e-12`; `1e-10`). By rule 2 the three tests are kept with every limit and row unchanged and become ignored
records: `p1_layup_plate_with_permuted_facets` is renamed `p1_layup_plate_with_permuted_facets_known_miss`,
`p2_angle_ply_plate_with_permuted_facets` is renamed `p2_angle_ply_plate_with_permuted_facets_known_miss` and
`p3_heated_strip_with_permuted_facets` is renamed `p3_heated_strip_with_permuted_facets_known_miss`, each with an
`#[ignore]` naming this ADR and the measured numbers. They are not run again. No limit, row, model or other test changes;
the rows of these tests that were met (every ply-stress row of P1 and P2, NP1, NP2, and P3's other ply-stress rows) are
recorded as met in Addendum 1 from that one run. The diagnosis is in Addendum 1.
