# ADR 1151: F-1194 registration: mode shapes mapped to a CFD wall from 6-node and 8-node faces by their quadratic shape functions

Status: **REGISTERED 2026-12-16, written before any code of F-1194 and before any run of its checks.** Before this text
nothing of F-1194 was written, compiled or run; the code and documents under "What was read" were read and the arithmetic
under "Arithmetic before this registration" was done with two scratch scripts (`arith.py`, `arith2.py` in the scratch
folder, plain Python, no solver). Results go in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1194-mode-wall-quadratic-faces.md` ([the brief](briefs/f1194-mode-wall-quadratic-faces.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1194-mode-wall-quadratic-faces`,
base `0f060bf39564766c0ab196215671c1075fe3beb2` (the brief's commit). Scratch folder
`E:/projects/cfd/w49i-work/f1194-mode-wall-quadratic-faces-scratch`, its `target` folder the cargo target of this work
alone. Parent: [ADR 1120](1120-f1051-registration-mode-shapes-to-wall.md) (F-1051, the module `rcfd_api::mode_wall`, its
twisted strip and its question Q1, option (a), which proposed this item).

Size (agent): done; 0; 0; 1; 420000

## The item

The acceptance of F-1194, read from `docs/roadmap.json` with a script (the item's record only):

> Every limit not stated here is registered in the ADR before the run. rcfd_api::mode_wall maps the faces of a Tet10, Wedge15 or Hex20 surface set by their quadratic shape functions at the nearest point of the curved face, as an opt-in, with rigid translation and rotation reproduced within 1e-12 and the generalised force conserved within 1e-12; on the twisted strip of ADR 1120 (Hex20) and on its Tet10 copy, the generalised force of a uniform pressure equals the FE consistent load within a registered limit that is below the piecewise-linear map's measured 7.0e-4; the default map keeps its bits.

Clauses: **b1** the faces of a Tet10, Wedge15 or Hex20 surface set are mapped by their quadratic shape functions at the
nearest point of the curved face, as an opt-in; **b2** rigid translation and rotation within 1e-12; **b3** the generalised
force conserved within 1e-12; **b4** on the twisted strip of ADR 1120 (Hex20) and on its Tet10 copy, the generalised force
of a uniform pressure equals the FE consistent load within a registered limit below 7.0e-4; **b5** the default map keeps
its bits. The entry's prerequisite F-1051 is partial (ADR 1120: its set-ups were amended, its code and checks hold); the
lead issued the item on the maintainer's instruction of 2026-12-16 (the brief). The code this work calls exists at the base.

## What was read

AGENTS.md, the rules (version 6) and the brief, in full, before any other work. The roadmap record of F-1194 (by a
script). ADR 1120 in full with its amendments and addendum. Code at the base: `crates/rcfd-api/src/mode_wall.rs` (all 356
lines); `crates/rcfd-api/tests/mode_wall_f1051.rs` (all 698 lines: the strip, its wall, `rigid_defect`, `conservation`,
C4); `crates/rcfd-fv/src/cosim.rs` lines 1 to 280 (`InterfaceMap::new`, which takes any rows that sum to 1 within 1e-12,
`build`, `displacement_to_points`, `forces_to_nodes`); `crates/rcfd-fv/src/cosim/mapping.rs` lines 1 to 520
(`MapMethod`, `Unmapped`, `MapSettings`, `MapReport`, `interface_rows`, the refusal message, `on_bilinear`, the offset
correction `correct` and `directions` of ADR 0263 D5 with its rank rule `sqrt(mu_k / mu_max) >= 1e-6`);
`crates/rcfd-fem/src/loads.rs` lines 1 to 31, 150 to 200, 330 to 380 and 640 to 735 (`face_shape_functions` for 3, 4, 6
and 8 node faces in the local face orders, `face_rule`, `add_face_load`: the consistent load `f_a = int N_a (-p x_u x
x_v) du dv`, `nodal_load_vector`); `crates/rcfd-fem/src/hex20.rs` lines 190 to 420 (`face_shape_functions`, `face_load`,
`pressure_loads`, `upgrade_to_hex20_mapped`); `crates/rcfd-fem/src/mesh.rs` lines 85 to 240 and 960 to 1075
(`TET10_FACES`: corners, then the mid-edge nodes of (c0 c1), (c1 c2), (c2 c0); `face_nodes`; `face_tangents`);
`crates/rcfd-fem/src/wedge.rs` lines 60 to 130 (`FACES15`: face 1 is `[3, 4, 5, 9, 10, 11]`, the same order);
`crates/rcfd-fem/src/builders.rs` lines 150 to 290 (`tet_box`, the Kuhn split, its surface sets; `upgrade_to_tet10`,
which keeps the surface sets and extends the node sets); `crates/rcfd-linalg/src/eigen.rs` lines 200 to 215 and 360 to 390
(`symmetric_eigen`, cyclic Jacobi, values ascending); `crates/rcfd-api/Cargo.toml` (rcfd-fem, rcfd-linalg are
dependencies); `.github/workflows/gate.yml` lines 1 to 80; the [tolerance table](../process/tolerances.md); the gate runs
49811001639 (success, at `0c0f3f895`, an ancestor of the base) and 49646095945 (failure, at `c7260ba40`) by `gh run view`.

## Sources

No published source beyond the repository is used. The face functions are those of the repository's FE code
(`rcfd_fem::loads::face_shape_functions`: Tri6 `L_i (2 L_i - 1)` and `4 L_i L_j`, the 8-node serendipity face of Hex20 as
`rcfd_fem::hex20::face_shape_functions`, ADR 0276, ADR 0383), the traces of the Tet10, Wedge15 and Hex20 functions on their
faces; that each set sums to 1 and reproduces the face's own map `x(u, v) = sum_a N_a(u, v) x_a` is the isoparametric
definition. The nearest point is the stationary point of `|x(u, v) - p|^2` (D3, first principles). The offset correction
and its exactness for rigid motions are those of ADR 0263 D1, D2, D5 (derived there); the conservation of the transposed
map is ADR 1120 D3. The error arithmetic uses the Euler-Bernoulli clamped-free modes derived in ADR 1120 (Sources). No
vendor document was read.

## Arithmetic before this registration

**A1, the CFD wall's own quadrature.** The mapped generalised force is `sum_f F_f . d_f`, `d_f` the mean of the face's
point values: along the span that is the trapezoid rule on the wall faces, whatever the map. For the first three
clamped-free bending (flap) shapes, mass-normalised, `arith.py` gives the trapezoid error at 50 intervals relative to the
largest `|int phi|`: `1.17e-4`, `4.07e-4` and `6.68e-4` (`bL = 1.875104`, `4.694091`, `7.854757`). The strip's modes at
240 rad/s (ADR 1120: 55.44, 224.41, 443.27, 638.46 Hz) are the first flap, the second flap, the torsion and the third flap
(a beam estimate gives 36, 227 and 635 Hz for the flaps before stiffening). ADR 1120 measured with the piecewise-linear map
`1.1e-4`, `2.5e-4`, `1.7e-5`, `7.0e-4` on the 10 x 50 wall: the 7.0e-4 of the third flap is almost all the wall's
trapezoid error (6.7e-4), not the interpolation. An exact interpolation on that wall would still give about 6.7e-4, so a
limit below 7.0e-4 there cannot show the quadratic map. The check of b4 therefore uses the same strip with a wall 4 times
finer along the span (10 x 200 faces): the trapezoid error scales with `h^2`, `6.68e-4 (50/200)^2 = 4.2e-5`. Estimate of
b4 with the quadratic map on that wall: `5e-5`. The piecewise-linear map on that wall keeps its interpolation error, the
trapezoid rule at the node spacing `L/72` of the 8-node faces: `6.68e-4 (50/72)^2 = 3.2e-4` (third flap), `1.96e-4`
(second flap).

**A2, the wall's offset from the quadratic faces.** The wall points lie on the exact strip surface `S(r, s) - (t/2) n`;
`arith2.py` evaluates the 8-node interpolant of one Hex20 face (nodes on that surface) against the surface at 441 points of
four faces (root, mid-span, tip, chord edge and mid-chord): the largest distance is `6.2e-10` m. Without the offset
correction a rigid rotation then misses by about `norm(w) 6.2e-10 / (norm(t) + norm(w) R) = 0.81 x 6.2e-10 / 0.75 =
6.7e-10` (C2's normalisation, `R` about 0.16 m), far above 1e-12; with it the defect is rounding (ADR 1120 measured
`3.5e-14` with offsets of 3.4e-6 m). The ring of faces around a face of the strip spans three directions (the twist puts
the ring's nodes out of a plane by about `6e-3 x 0.021 = 1.3e-4` m against an in-plane spread of about `6e-3` m, a ratio
far above the rank rule's 1e-6).

## Design

Opt-in: one new public function in `crates/rcfd-api/src/mode_wall.rs`; every existing line of that file stays as it is
(the change is additions only), and no other library file changes. A call that does not use the new function runs exactly
the code it ran before.

**D1, the signature.**

```rust
pub fn map_modes_quadratic(model: &SolidModel, shapes: &ModeShapes, set: &str, mesh: &Mesh, patch: &str,
                           settings: &MapSettings) -> Result<WallModes, String>;
```

It returns the same `WallModes` as `map_modes` (so `map_nodal`, `generalised_forces` and `vtu_string` apply unchanged).
`settings.method` must be `Projection` or `BilinearProjection` (their `correct_offset` is used; a 4-node face is bilinear
in both); `RadialBasis` is refused: `mode shapes: the quadratic map is a projection; the radial basis is not used with it
(map_modes builds it)`. `max_distance` and `unmapped` act as in F-362 (`MapSettings::validate`, the same refusal text as
`interface_rows`: "wall point", its coordinates, its distance, "max_distance"). The patch is checked first, as in
`map_modes` (the same messages).

**D2, the set's faces.** Every face of the set by `SolidMesh::face_nodes` (corners, then mid-edge nodes, in the local face
orders of `rcfd-fem`), kept whole: 3, 4, 6 or 8 nodes; any other count is refused naming the set and the count. Nodes are
those of the set's faces, sorted, numbered `0..` (as `map_modes`).

**D3, the nearest point of a curved face.** For a wall point `p` and a face of `n` nodes at `x_a`, with
`N_a, dN_a = rcfd_fem::loads::face_shape_functions(n, (u, v))`, `x(u, v) = sum N_a x_a`: Gauss-Newton on
`|x(u, v) - p|^2`, `H = [x_u . x_u, x_u . x_v; x_u . x_v, x_v . x_v]`, `g = [r . x_u, r . x_v]`, `r = x - p`, step
`-H^-1 g`, then the point is put back into the reference domain (`[-1, 1]^2` for 4 and 8 nodes by clamping each
coordinate; the triangle `u, v >= 0, u + v <= 1` for 3 and 6 nodes by clamping the negative coordinates to 0 and then, if
`u + v > 1`, moving both by half the excess and clamping again); start at the centre (`(0, 0)`, `(1/3, 1/3)`); stop when
the largest change of `(u, v)` is at most `1e-14` or after 50 steps or when `det H <= 1e-12 H_uu H_vv`. At a stationary
point inside the face `r` is normal to the face (`g = 0`): the nearest point when the face is curved less than `1/|r|`,
which holds here (`|r|` below `1e-9` m). The nearest face is the first face at the smallest distance; a face whose bounding
sphere (centroid of its nodes, largest node distance) is farther than the best distance found is skipped (the result is
the same). The row is `(node, N_a(u*, v*))` with equal nodes merged and zero weights dropped.

**D4, the offset correction.** With `correct_offset` and the point inside `max_distance`, the row is corrected as ADR
0263 D5: `g = p - sum_a w_a x_a`, the ring is the nodes of every set face that shares a node with the nearest face, `c`
their centroid, `S = sum_i (x_i - c)(x_i - c)^T`, its eigenpairs by `rcfd_linalg::eigen::symmetric_eigen`, `beta =
sum_k e_k (e_k . g) / mu_k` over the eigenpairs with `mu_k > 0` and `sqrt(mu_k / mu_max) >= 1e-6`, and each ring node
gains `beta . (x_i - c)`. The row sum is kept (`sum_i (x_i - c) = 0`) and the row then reproduces `p` in the spanned
directions, so a rigid motion is reproduced exactly up to rounding (ADR 0263 D1). Points outside `max_distance` with
`Unmapped::Nearest` keep the row at the foot, uncorrected (as F-362). `MapReport`: `distances`, `outside`,
`precision_defect` (the largest `|sum_i H_pi x_i - p|` over the points inside), `condition: None`.

**D5, the map.** `InterfaceMap::new(rows, nodes.len(), faces)` (F-362, unchanged), then the modes as in `map_modes`.

## Checks

Every check runs in the release profile, once, as registered, in the registered run (row G), with the new test file
`crates/rcfd-api/tests/mode_wall_f1194.rs` (header naming ADR 1151 and F-1194). Locally, before the gate, the same tests
run once on the final head with `CARGO_BUILD_JOBS=2` and the scratch target; their numbers are recorded in the addendum
as the local run; the met or missed of each row is the gate run's. Each test prints its numbers and `met` or `MISSED` per
row before one assertion.

Cases. **Strips** (ADR 1120's twisted strip, chord 0.05 m, thickness 0.001 m, span 0.15 m, twist 30 degrees, steel,
clamped `ymin`, set `zmax`), each built from the same parameter box `[-0.025, 0.025] x [0, 0.15] x [-0.0005, 0.0005]` of
12 x 36 x 1 cells and the same map of parameters to space as ADR 1120's `strip()`: **H** Hex20 (`hex_box` and
`upgrade_to_hex20_mapped`, as ADR 1120); **T** its Tet10 copy (`tet_box` of the same box, `upgrade_to_tet10`, every node
then moved by the map, mid-edge nodes from their parameter midpoints); **W** its Wedge15 copy (each cell split into the
two wedges over the parameter triangles `(c00, c10, c11)` and `(c00, c11, c01)` of the chord-span plane, extruded through
the thickness, mid-edge nodes at the parameter midpoints, all moved by the map; set `zmax` the 6-node top faces, face 1).
**Walls**: **W200** `box_mesh` of 10 x 200 x 1 cells over the chord, the span and 0.01 m, warped onto the fluid side of
`zmax` exactly as ADR 1120's `strip_wall` (patch `zmin`); **W50** ADR 1120's own wall (10 x 50); **Won** the 10 x 50 x 1
box warped so that its `zmin` points lie on the FE's own quadratic surface: the test finds, in parameters, the face of
`zmax` that holds the point and evaluates there its own face functions (written in the test: `L_i (2 L_i - 1)`, `4 L_i
L_j` from the barycentric coordinates of the parameter triangle; the serendipity formulas from the parameter rectangle).
**Fields**: two nodal fields of a fixed LCG (seed 1194, components in [-1, 1]) as the `re` of two modes and two more as
their `im`, for the checks that need no solve; the four modes of the strip at 240 rad/s by `RotatingPart::modes` with
ADR 1120's options (6 modes, backward residual test, tolerance 1e-10) for b4. Settings `MapSettings::projection(1e-5)`.

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind | Test |
|---|---|---|---|---|---|---|---|
| Q1 | b1: on **Won** for H, T and W, every mapped field (`re` and `im` of both LCG modes) at every wall point equals the test's own evaluation of the face functions at the point's place on its face | max abs difference `<= 1e-12` times the largest abs nodal value | [tolerance table](../process/tolerances.md), "same discrete problem by two routes", `1e-12` where only rounding separates | 1e-15 | 1000 | code verification | `q1_values_at_the_nearest_point_of_the_curved_face` |
| Q2 | b2: a rigid translation `t = (0.3, -0.2, 0.5)` and rotation `w = (0.4, 0.1, -0.7)` about `(0.07, 0.02, -0.01)` at every node, mapped by `map_nodal`, on **W200** for H, T and W | max `norm(d_p - (t + w x (x_p - o)))` `<= 1e-12 (norm(t) + norm(w) R)`, `R` the largest distance of a wall point from `o` | the acceptance of F-1194 (1e-12) | 1e-14 (ADR 1120: 3.5e-14) | 100 | code verification | `q2_rigid_motions` |
| Q3 | b3: wall face forces of an LCG (seed 1194) on **W200** for H, T and W, the LCG modes (`re` and `im`): `generalised_forces` against `sum_f F_f . d_f` of the mapped modes | `abs(difference) <= 1e-12 sum_f norm(F_f) norm(d_f)` per mode and part | the acceptance of F-1194 (1e-12) | 1e-16 | 1e4 | code verification | `q3_generalised_force_conserved` |
| Q4 | b4, Hex20: strip H, its four modes, uniform pressure `p = 1000` Pa on **W200** (`F_f = p S_f`, ADR 1120 C4) through the quadratic map, against `Q_FE,k = sum phi_k . f` with `f` the FE consistent load of `Load::pressure("zmax", p)` by `rcfd_fem::loads::nodal_load_vector` on a copy of the model; `e_k = abs(Q_map,k - Q_FE,k) / max_j abs(Q_FE,j)` | `max e_k <= 2e-4` | the acceptance of F-1194 (a limit below the piecewise-linear map's 7.0e-4), set at 2e-4 so that the improvement exceeds a factor 3.5 | 5e-5 (A1) | 4 | solution verification | `q4_hex20_strip_pressure` |
| Q5 | b4, Tet10: as Q4 on strip T | `max e_k <= 2e-4` | as Q4 | 5e-5 (A1) | 4 | solution verification | `q5_tet10_strip_pressure` |
| Q6 | refusals: `map_modes_quadratic` with `MapSettings::radial_basis` (message holds "radial basis"); an unknown set (holds `'nope'`); an unknown patch (holds `'nope'`); strip H on **W200** with `max_distance = 1e-14` (holds "wall point" and "max_distance") | each refused with those words | the design (D1) | refused | - | code verification | `q6_refusals` |
| D | b5: `git diff --numstat` of the base and the head: `crates/rcfd-api/src/mode_wall.rs` has 0 deleted lines; no other file changes but the new test file, its mutation patch, this ADR and the proposal file; no golden, hash table or existing test changes; the F-1051 tests and `baseline_hashes` pass in the gate | that diff; those tests ok | rule 3 | that diff | - | unchanged default output | the report's diff and the gate run |
| G | the registered run: one full gate on GitHub on the final head (`gate/f1194-mode-wall-quadratic-faces`, `-f os=windows-latest -f shards=4`) | every test of `mode_wall_f1194` in its log as ok, and its failed tests a subset of the failed tests of the base run 49811001639 (at `0c0f3f895`, no failed test); a failed test outside the base's is this work's miss until shown otherwise, with the evidence | the brief (the lead's rule of 2026-12-16) | met | - | unchanged default output | the gate run |

Recorded without a limit (printed by `q4_hex20_strip_pressure`, for the record of A1): **R1** the quadratic map's `max e_k`
on **W50** (expected about 6.7e-4, the wall's own trapezoid error).

Negative controls: **N1** (in `q1`) the default map `map_modes` with `MapSettings::projection(1e-5)` on **Won** for H: its
difference from the test's quadratic evaluation is above `1e-12` (the flat split of ADR 1120 D2 interpolates the field
piecewise linearly), which shows that Q1 can fail; **N2** (in `q2`) the quadratic map without the offset correction
(`Projection { correct_offset: false }`) on **W200** for H: the rigid defect is above `1e-12` (A2: about 6.7e-10), which
shows that Q2 can fail on this wall; **N3** (in `q4`) the default map `map_modes` with `MapSettings::projection(1e-5)` on
**W200** for H: its `max e_k` is at least 2 times the quadratic map's (A1: about 3.2e-4 against 5e-5), which shows that Q4
separates the two maps.

Mutations (rule 16), each on a scratch copy of the head, run against the one test named, expected to fail it:

| Id | Mutation (in `mode_wall.rs`, the new code) | Test |
|---|---|---|
| M1 | the 6-node face's weights of the mid-edge nodes (c0 c1) and (c1 c2) are exchanged | `q1_values_at_the_nearest_point_of_the_curved_face` |
| M2 | the nearest-point search stops after its first step | `q1_values_at_the_nearest_point_of_the_curved_face` |
| M3 | the offset correction is never applied | `q2_rigid_motions` |
| M4 | a 6-node face is evaluated by the 3-node functions of its corners | `q1_values_at_the_nearest_point_of_the_curved_face` |

M1 is committed as `crates/rcfd-api/tests/mode_wall_f1194.mutation.patch`, first line
`# expect-fail: cargo test -p rcfd-api --release --test mode_wall_f1194 q1_values_at_the_nearest_point_of_the_curved_face`.

Local runs (the brief, Task 3): `cargo check -p rcfd-api`, `cargo fmt -p rcfd-api --check` (or, if that fails on the
Windows command-line limit as in ADR 1120, `rustfmt --edition 2021 --check` over the crate's files in batches), `cargo
clippy -p rcfd-api --all-targets -- -D warnings`, the new test file, and each mutation against its test; nothing else.
`rcfd-api` is the only crate touched.

## Decision rule

Done for the registered part (the whole item) if every row Q1 to Q6, D and G holds in the registered run with no
amendment, the negative controls N1 to N3 hold, the defaults are bit-identical (D and the gate's `baseline_hashes`) and each
mutation is caught; partial otherwise. A miss is recorded with its number, the test kept as `*_known_miss` with its limit
(rule 2).

## Not covered

The wall of b4 is 10 x 200, not ADR 1120's 10 x 50 (A1: on that wall the wall's own quadrature is 6.7e-4 whatever the
map, so a limit below 7.0e-4 cannot test the map there; R1 records the number). This reading of "the twisted strip of ADR
1120" is taken on the maintainer's standing instruction of 2026-11-11 (take the recommendation) and is open question Q1.
A case-file entry (`map_case_modes` keeps the default map; no quadratic twin is added), the radial basis on quadratic faces
(it uses the nodes only and is unchanged in `map_modes`), shell and beam sets, a CLI or MCP entry, and Wedge15 in b4 (the
acceptance names Hex20 and Tet10 there; Wedge15 is in Q1 to Q3).

## Open questions for the maintainer

**Q1. The wall of b4.** The acceptance compares with the piecewise-linear map's 7.0e-4 measured on ADR 1120's 10 x 50
wall, but A1 shows that number is the wall's trapezoid error. Options: (a) check b4 on a wall 4 times finer along the span
(10 x 200), where the quadratic map's error should be about 5e-5 and the piecewise-linear map's about 3.2e-4 (N3); (b)
check it on the 10 x 50 wall with a limit just below 7.0e-4, which an exact map would barely meet and which shows nothing
of the map; (c) amend the acceptance to compare the two maps on the same wall. Recommendation: (a), taken here; (c) as the
wording of any later item.

## Amendment 1 (2026-12-16): the wall of Q4 and Q5, written before the corrected run

**What was run.** The code and tests as registered (commit `9746de33a`) were
run once locally on the scratch target (`cargo test -p rcfd-api --release --test mode_wall_f1194`, log `local_run1.log` in
the scratch folder). Q1, Q2, Q3, Q6, N1 and N2 were met (numbers in the addendum). **Q4 missed**: `max e_k = 5.43e-4`
(modes `9.40e-5`, `3.91e-4`, `1.18e-5`, `5.43e-4`; limit 2e-4); **N3 missed**: the default map's `max e_k` on W200 was
`1.10e-4`, 0.20 times the quadratic map's (registered: at least 2 times); **Q5 missed**: `5.40e-4` (limit 2e-4). R1 (W50):
`1.40e-4`. These are a local run, not the registered one; they are recorded because the defect was found in it.

**Diagnosis** (scratch copy of the head, tests `diag` to `diag4` added there only, logs `diag1.log` and the console
lines kept in the scratch folder). (1) The quadratic map is right: on W50 to W400 the test's own evaluation of the FE field
at each wall point's parameters gives the same sums as the map to all printed digits (Q4's numbers). (2) The wall's area
is right: the sum of the wall's area vectors equals the FE consistent load of a unit pressure to `2e-7` (W200). (3) The FE
consistent load is right: a 12 x 12 midpoint sum of the mode times `-p x_u x x_v` over the FE faces gives `Q_FE` to
`1.5e-5`. (4) Smooth fields varying only along the span converge on W50, W200, W400 to `Q_FE` (`3e-6` at W400). (5) For
the modes, the quadratic map's error on walls 10 x 100, 10 x 200, 10 x 400 is `4.06e-4`, `5.43e-4`, `5.77e-4` (mode 4):
the changes fall by 4 per halving, so the span is converged toward `5.9e-4` and the rest is the error of the 10 faces
along the chord, which W200 did not refine. A1 counted the span only: the modes of the twisted strip vary across the chord
more than the beam shapes assumed, and 10 chordwise faces against 12 elements (24 node intervals) leave about 5.9e-4.
On W50 the span and chord errors partly cancelled (1.4e-4). The defect is the wall of the set-up, not the code: W200 cannot
separate the map's error from the wall's chordwise quadrature, and N3's comparison on it is between two errors of the wall.

**Corrected set-up.** Wall **W40x400**: `box_mesh` of 40 x 400 x 1 cells over the chord, the span and 0.01 m, warped as
W200 (patch `zmin`). Arithmetic from the diagnosis, fixed before the corrected run: the chord error scales with `h^2`,
`5.9e-4 / 16 = 3.7e-5`; the span error at 400 is `5.9e-4 - 5.77e-4 = 1.3e-5`; estimate of Q4 and Q5 `5e-5`, limit
unchanged `2e-4` (margin 4). The default map's own interpolation error on mode 4 is the difference of the two maps on the
same wall, `(5.3405 - 5.3274) / 23.26 = 5.6e-4` on W200; on W40x400 its `max e_k` is expected about `5.6e-4`, about 10
times the quadratic map's; N3's threshold (at least 2 times) unchanged. R1 (W50) is still printed. Every other check, case
and limit is as registered.

**The tests.** As rule 2 says, the registered tests stay as ignored records with their limits intact:
`q4_hex20_strip_pressure` becomes `q4_hex20_strip_pressure_known_miss` and `q5_tet10_strip_pressure` becomes
`q5_tet10_strip_pressure_known_miss`, each `#[ignore]` with the reason naming this amendment and the numbers above. The
corrected tests are new: `q4b_hex20_strip_pressure` (Q4, N3 and R1 with W40x400 in place of W200) and
`q5b_tet10_strip_pressure` (Q5 with W40x400). The registered run of row G is made once on the head that holds them.

**Decision.** By the registered rule (done only "with no amendment"), this amendment makes the outcome **partial**,
whatever the registered run gives.

## Addendum 1: results (2026-12-16)

**Commits.** `94d93daab` the registration, alone; `9746de33a` the code and the tests; `6d62ee75b` amendment 1, alone,
before its corrected run; `c20701c3c` the corrected tests (Q4 and Q5 kept as ignored `*_known_miss` records), fmt and
clippy; `130d5b89b` the committed mutation M1 (`crates/rcfd-api/tests/mode_wall_f1194.mutation.patch`). This addendum and
the proposal file are the last commit; they change no code.

**The registered run (row G).** Gate run 49878880313 on `130d5b89b919d94578ddd71688efe7843b75e82f`, Windows, four
shards. Shards 1 to 3 passed; shard 4 failed in its step tests on one test, `rcfd-runner/runner_w47b::s1_concurrency_never_exceeds_max_runs`
(`runner_w47b.rs:266`, the assertion of its negative-control sampler), which the base run 49811001639 did not fail. The
evidence that it is not this work's: the gate's own attribution (artifact `gate-attribution-...-shard-4`) re-ran it and
it passed ("ok (flaky)"); `rcfd-runner` does not depend on `rcfd-api` (`cargo tree -p rcfd-runner -e normal`: rcfd-core,
rcfd-project only); and this work changes only `rcfd-api` files that the runner cannot reach. By the registered rule (a
failed test outside the base's is this work's miss "until shown otherwise, with the evidence") G is **met, with that
evidence**. Every active test of `mode_wall_f1194` is in the logs as ok (`q1_...`, `q2_rigid_motions`,
`q3_generalised_force_conserved`, `q4b_hex20_strip_pressure`, `q5b_tet10_strip_pressure`, `q6_refusals`), the two records
`q4_hex20_strip_pressure_known_miss` and `q5_tet10_strip_pressure_known_miss` ignored; every active test of
`mode_wall_f1051` and `baseline_hashes::heated_cavity_paths_match_registered_hashes` ok. The gate prints no numbers of a
passing test; the numbers below are those of the local run on the same code (`local_run3.log`, identical to
`local_run2.log` line for line).

| Id | Limit | Measured | Met |
|---|---|---|---|
| Q1 | 1e-12 relative | Hex20 3.4e-14, Tet10 4.9e-14, Wedge15 4.9e-14 (561 of 561 points each; distances at most 7.0e-17 m) | met |
| N1 | above 1e-12 | default map on Won, Hex20: 0.96 | met |
| Q2 | 1e-12 | Hex20 6.5e-16, Tet10 6.9e-16, Wedge15 6.5e-16 (largest distance 6.14e-10 m, A2 estimated 6.2e-10) | met |
| N2 | above 1e-12 | 4.7e-10 (A2: 6.7e-10) | met |
| Q3 | 1e-12 | at most 1.0e-16 (three strips, two modes, re and im) | met |
| Q4 (as registered, W200) | 2e-4 | 5.43e-4 (modes 9.4e-5, 3.9e-4, 1.2e-5, 5.4e-4) | missed (set-up), record `q4_..._known_miss` |
| N3 (as registered, W200) | at least 2 | 0.20 | missed (set-up), same record |
| Q5 (as registered, W200) | 2e-4 | 5.40e-4 | missed (set-up), record `q5_..._known_miss` |
| Q4b (amendment 1, W40x400) | 2e-4 | 2.53e-5 (modes 4.5e-6, 2.0e-5, 7.9e-7, 2.5e-5) | met |
| N3b (amendment 1) | at least 2 | 21.9 (default map 5.54e-4) | met |
| Q5b (amendment 1, W40x400) | 2e-4 | 2.52e-5 (modes 4.4e-6, 2.0e-5, 6.1e-7, 2.5e-5) | met |
| R1 (no limit) | - | quadratic map on W50: 1.40e-4 (A1 expected 6.7e-4; its span and chord errors partly cancel there) | recorded |
| Q6 | refused with the words | radial basis, `'nope'` set, `'nope'` patch, `max_distance` 1e-14: each refused with its words | met |
| D | additions only | `git diff --numstat 0f060bf39 130d5b89b`: `mode_wall.rs` 312 added, 0 deleted; the new test file, its patch and this ADR; nothing else | met |
| G | base failures only; every test ok | run 49878880313: one failure outside the base, shown flaky and unreachable from this work (above); every test of this work ok | met, with evidence |

The strip's modes at 240 rad/s are 55.44, 224.41, 443.27, 638.46 Hz (Hex20) and 55.45, 224.48, 443.77, 639.02 Hz (Tet10).

**Mutations** (scratch copy of `c20701c3c`, `mutations.log`): all four caught, none by a build error. M1 (6-node mid-edge
weights exchanged) by `q1_...` (Tet10 1.50, Wedge15 1.36); M2 (one search step) by `q1_...` (1.3e-3 to 2.0e-3); M3 (no
offset correction) by `q2_rigid_motions` (4.7e-10); M4 (6-node faces by their corner functions) by `q1_...`, whose
set-up refused a Tet10 wall point at 1.02e-5 m, beyond `max_distance`.

**Local checks.** `cargo fmt -p rcfd-api --check` fails on this machine before reading a file ("The filename or extension
is too long. (os error 206)", as in ADR 1120); `rustfmt --edition 2021 --check` over every `.rs` file of the crate, in
batches of 50, is clean, and the gate's fmt step passed. `cargo clippy -p rcfd-api --all-targets -- -D warnings` clean
(after one `map_or(true, ..)` became `is_none_or`). `python scripts/process_report.py --check`: one failure, the generated
`docs/adr/index.md` not current (left to the lead, rule 9).

**Deviations.** Amendment 1, after one local run: A1 counted the span only, and the wall W200 left the chordwise
quadrature error (about 5.9e-4), so Q4, Q5 and N3 could not test the map; corrected on W40x400 with the limits unchanged.
The diagnosis was made with scratch tests on a scratch copy (`diag` to `diag4`), not in the repository. Three local runs
of the test file in all (the third after the fmt and clippy edits, identical numbers).

**Not run.** The unit tests of `rcfd-api` (`--lib`) and other integration tests locally (the gate ran them).

**Size (actual):** partial; 0 further registrations (one amendment); 0 heavy runs on the shared machine; 1 question; about 420000 bytes read.

**Decision.** Partial by the registered rule: every corrected check holds and every mutation is caught, but the outcome
needed amendment 1. In substance the acceptance is met: Tet10, Wedge15 and Hex20 faces are mapped by their quadratic
functions at the nearest point of the curved face (opt-in), rigid motions within 7e-16, the generalised force conserved
within 1e-16, the strip's uniform-pressure error 2.5e-5 (Hex20 and Tet10) against a limit of 2e-4 below 7.0e-4, the
default map unchanged.

## Open questions for the maintainer

**Q1. The wall of b4** (as registered, still open). Options and recommendation as in the registration's question Q1:
(a), taken here on the maintainer's standing instruction of 2026-11-11 (take the recommendation), with the wall refined
along both directions (amendment 1).

## For the lead: roadmap entries

> Status of F-1194: partial.

> ADR 1151, 2026-12-16, partial: opt-in rcfd_api::mode_wall::map_modes_quadratic maps Tet10, Wedge15 and Hex20 surface sets face by face with their quadratic shape functions at the nearest point of the curved face (Gauss-Newton, offset correction of ADR 0263); rigid motions to 6.9e-16, generalised force conserved to 1.0e-16, the twisted strip's uniform pressure within 2.5e-5 of the FE consistent load for Hex20 and its Tet10 copy (limit 2e-4; default map 5.5e-4 on the same 40 x 400 wall), default map unchanged, 4 of 4 mutations caught, gate 49878880313 met; partial because the wall of Q4 and Q5 was corrected by amendment 1.

> Gap: Missing: Q4, Q5 and N3 met as first registered (the 10 x 200 wall left about 5.9e-4 of chordwise quadrature error; corrected by amendment 1 on a 40 x 400 wall, where they pass). The maintainer's answer to ADR 1151 Q1 (which wall b4 is read on).
The same entries are in `docs/roadmap/proposals/1151-F-1194.json`.
