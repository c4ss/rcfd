# ADR 1120: F-1051 registration: mode shapes of a solid-case result mapped to a named CFD wall on a non-matching mesh

Status: **REGISTERED 2026-12-16, written before any code of F-1051 and before any run of its checks.** Before this text
nothing of F-1051 was written, compiled or run; the code and documents under "What was read" were read and the arithmetic
under "Arithmetic before this registration" was done with one scratch script (`arith.py` in the scratch folder, plain
Python, no solver). Results go in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1051-mode-shapes-to-wall.md` ([the brief](briefs/f1051-mode-shapes-to-wall.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1051-mode-shapes-to-wall`,
base `ed79c1f70e05d69b192ec6e3ed79a00903efbb80` (the brief's commit). Scratch folder
`E:/projects/cfd/w49i-work/f1051-mode-shapes-to-wall-scratch`, its `target` folder the cargo target of this work alone.
Parents: [ADR 0933](0933-frequency-domain-flutter-milestone-plan.md) (item 2, `mode-shape-wall-transfer`, which scoped
F-1051), [ADR 0263](0263-f362-registration-interface-mapping.md) (F-362, the map), [ADR 0412](0412-f502-registration-nonmatching-coupled-frequency.md)
(F-502), [ADR 0414](0414-f504-registration-bilinear-quad-projection.md) (F-504, the bilinear projection) and
[ADR 0473](0473-f420-registration-stress-stiffening-of-beams-and-shells.md) (F-420, the twisted strip).

Size (agent): done; 0; 0; 1; 420000

## The item

The acceptance of F-1051, read from `docs/roadmap.json` with a script (the item's record only):

> Every limit not stated here is registered in the ADR before the run. From a solid case file's modal, prestressed-modal or rotating result at a named speed, a named surface set and a flow case's named wall patch, the map of F-362 is built and the mode shapes are mapped to the wall points. Rigid translation and rotation reproduced within 1e-12; the transposed map conserves the generalised force of any wall force within 1e-12. On the twisted strip of F-420 (Hex20, clamped) against a CFD wall of different resolution, the generalised force of a uniform pressure through the map equals the FE consistent load projected on the mode within a registered limit, for the projection and the radial-basis map. The largest projection distance and unmapped points are reported; unmapped points are refused or mapped by the stated F-362 policy. Six-node triangle faces of Tet10 are mapped by their quadratic shape functions or refused with the set name. Complex modes map their real and imaginary parts. The mapped shapes can be written to a .vtu of the wall. Solid-case outputs keep their bits.

Clauses: **a1** from a solid case file's modal, prestressed-modal or rotating result at a named speed, a named surface set
and a flow case's named wall patch, the F-362 map is built and the mode shapes mapped to the wall points; **a2** rigid
translation and rotation within 1e-12; **a3** the transposed map conserves the generalised force of any wall force within
1e-12; **a4** the twisted strip (Hex20, clamped) against a CFD wall of another resolution: the generalised force of a
uniform pressure through the map equals the FE consistent load projected on the mode within a registered limit, for the
projection and the radial-basis map; **a5** the largest projection distance and the unmapped points are reported, and
unmapped points are refused or mapped by the F-362 policy; **a6** six-node triangle faces of Tet10 mapped by their
quadratic functions or refused with the set name; **a7** complex modes map their real and imaginary parts; **a8** the
mapped shapes can be written to a `.vtu` of the wall; **a9** solid-case outputs keep their bits.

The entry lists the prerequisites F-396 (partial), F-499, F-403, F-386, F-362, F-502; F-420 (whose twisted strip a4 uses)
is partial. The lead issued the item with them unmet (the brief, "What the lead decided"). The code this work calls exists
at the base: the rotating modes and Campbell table of F-396 (`rcfd_fem::rotating`), the split (complex) modes of F-499
(`rcfd_fem::gyro`), the solid case file runs of F-386 and F-403 (`rcfd_api::solid_case::run_solid_case_any`) and the Hex20
twisted strip of ADR 0473 (built in `crates/rcfd-fem/tests/sa_geometric_struct.rs`, lines 469 to 547). The partial gaps of
F-396 (the flap-lag identity on the beam) and F-420 (the Shell3 strip) do not touch the paths used here.

## What was read

AGENTS.md, the rules (version 6) and the brief, in full, before any other work. The roadmap records of F-1051, F-1052,
F-1053, F-362, F-502, F-504, F-139, F-386, F-396, F-403, F-420, F-499 (by a script). ADR 0933 lines 100 to 180 (the items
and item 2 in full). ADR 0263 lines 1 to 30 and 170 to 210 (the support rule `rho = 3 h`, `h` the longest edge of the
structural elements). Code at the base: `crates/rcfd-fv/src/cosim.rs` lines 60 to 260 (`InterfaceMap::new`, `build`,
`displacement_to_points`, `face_displacements`, `forces_to_nodes`); `crates/rcfd-fv/src/cosim/mapping.rs` lines 1 to 260
(`MapMethod`, `Unmapped`, `MapSettings`, `MapReport`, `interface_rows`, 1 to 4 node elements, the quadrilateral split
`(0, 1, 2)`, `(0, 2, 3)`); `crates/rcfd-api/src/solid_case.rs` lines 540 to 780, 2181 to 2236, 2500 to 2600 and 5270 to 5420
(`SolidSetup`, `CaseRun`, `SolidOutcome`, `IntermediateOutcome::{PrestressedModal, Rotating}`, `Part2Outcome::Coriolis`,
`modal_vtu_string`); `crates/rcfd-fem/src/rotating.rs` lines 690 to 760 (`ModeTrack`, `CampbellTable`: modes "the model's
equations"); `crates/rcfd-fem/src/gyro.rs` lines 239 to 278 (`SplitMode`: `re`, `im`, `frequency`; `SplitModes`:
`speed`); `crates/rcfd-fem/src/modal.rs` lines 102 to 152 (`ModalResult`, `dofs()`); `crates/rcfd-fem/src/model.rs`
lines 40 to 110 and 915 to 935 (`DofMap`, `Load::pressure`); `crates/rcfd-fem/src/mesh.rs` lines 560 to 620 and 860 to
1080 (`SolidMesh`, `surface_set`, `face_nodes`, `face_tangents` for 3, 4, 6 and 8 node faces);
`crates/rcfd-fem/src/hex20.rs` lines 197 to 205 (the 8-node face order: corners, then mid-edge nodes `(0,-1)`, `(1,0)`,
`(0,1)`, `(-1,0)`, i.e. on the edges 0-1, 1-2, 2-3, 3-0) and 340 to 420 (`pressure_loads`: `t = -p n`, consistent nodal
forces on Hex20 faces; `upgrade_to_hex20_mapped` keeps surface sets); `crates/rcfd-fem/src/builders.rs` lines 80 to 160
(`hex_box`, its surface sets `xmin` to `zmax`); `crates/rcfd-mesh/src/mesh.rs` lines 20 to 60 and 600 to 720 (`Patch`,
`PatchKind::Wall`, `patch`, `face_points`, `face_area_vectors`); `crates/rcfd-mesh/src/gen.rs` lines 160 to 240 and 960 to
983 (`box_mesh`, patches `xmin` to `zmax` all walls; `warp`); `crates/rcfd-api/src/sim.rs` lines 680 to 720 and 800 to 1010
(`build_mesh`, generator `box_3d`); `crates/rcfd-io/src/vtk.rs` lines 385 to 500 (`fe_vtu_string`, cell types 5 and 9);
`crates/rcfd-fem/tests/sa_geometric_struct.rs` lines 1 to 100, 215, 469 to 640 (the strip: chord 0.05 m, thickness
0.001 m, span 0.15 m, 12 x 36 Hex20, twist 30 degrees, clamped `ymin`, steel, axis z through the origin, speeds 0, 120,
240, 360 rad/s); the case files `crates/rcfd-api/tests/solid_cases/bar_hex8.toml`,
`crates/rcfd-api/tests/solid_cases_si/{rotating_bar,prestressed_beam_tension,coriolis_block}.toml`;
`.github/workflows/gate.yml` lines 1 to 60 and its step names; the [tolerance table](../process/tolerances.md);
`scripts/process_report.py`, sections r and s.

## Sources

No published source beyond the repository is used. The map, its exactness for rigid motions and the conservation of its
transpose are those of ADR 0263 D1, D2 (derived there from first principles). The one derivation added here (D3 below) is
the identity of the generalised force through the transposed map, from the definition of the transpose. The error
arithmetic of a4 uses the Euler-Bernoulli clamped-free beam, derived here: `EI w'''' = rho A omega^2 w`, `w = w' = 0` at
the root and `w'' = w''' = 0` at the tip give `1 + cosh(bL) cos(bL) = 0`, first root `bL = 1.8751040687` (found by the
script), the shape `cosh bx - cos bx - s (sinh bx - sin bx)`, `s = (cosh bL + cos bL)/(sinh bL + sin bL) = 0.73410`. No
vendor document was read.

## Arithmetic before this registration

**A1, the trapezoid error of the flap mode.** The mapped generalised force of a uniform pressure is a sum over the CFD wall
faces of the face force times the mean of the face's point displacements; along the span that is the trapezoid rule on
faces of length `h`, relative error `(h^2/12) phi'(L) / int phi` for the first clamped-free shape. The script gives
`int_0^1 phi = 0.782992` (equal to `2 s/b`) and relative errors `2.26e-4`, `1.17e-4`, `5.65e-5` for 36, 50 and 72
intervals (the formula and the sum agree to 4 digits).

**A2, the projection's error on the strip.** The map interpolates the Hex20 face field piecewise linearly between the face
nodes (D2: corners and mid-edge nodes, spacing `L/72` along the span at 36 elements), sampled at the CFD wall points (50
faces along the span) and summed by the trapezoid rule: the script gives `1.74e-4` relative to the exact integral of the
first shape. The FE consistent load integrates the quadratic field exactly on the FE surface. Chordwise the flap shape is
nearly constant and the torsion shapes nearly linear, which the piecewise-linear interpolant keeps; the error of the
modes is normalised by the largest `|Q_FE|` of the four (D5), which is the flap mode's. Estimate for a4 with the
projection: `2e-4`.

**A3, the radial basis on the strip.** No closed estimate is made; the repository's measured cases are the guide: on the
model problem of ADR 0256 the radial basis shifted the frequencies by `-5.2e-4` and `+1.9e-4` where the projection was
exact (ADR 0263 note in the roadmap record of F-362), and on F-502 its frequency changes at the finer faces were below the
projection's. Estimate for a4 with the radial basis: `5e-4`.

**A4, the strip's offset.** The CFD wall points lie on the mapped surface `S(r, s) - (t/2) n(r, s)`; the FE face elements
of D2 are flat triangles and quadrilaterals between FE nodes on the same surface. The surface's largest second derivative
is the twist rate `k = (pi/6)/0.15 = 3.49` rad/m times the chord coordinate (`z = s sin(k r)`); over a sub-element of
about 3 mm the chord's offset is below `k (3e-3)^2 / 8 = 3.9e-6` m, under the registered `max_distance` of `1e-5` m
(1 percent of the thickness).

## Design

New files only, and one line of `crates/rcfd-api/src/lib.rs` (`pub mod mode_wall;`, the line that makes the module
reachable). Nothing existing calls the new module; every existing output keeps its bits.

**D1, the public signature (for F-1052).** In `crates/rcfd-api/src/mode_wall.rs`:

```rust
pub struct ModeShapes {            // translations at every node of the model, one entry per mode
    pub frequencies: Vec<f64>,     // Hz
    pub index: Vec<usize>,         // mode number of the result (track number of a Campbell table)
    pub re: Vec<Vec<Vec3>>,
    pub im: Option<Vec<Vec<Vec3>>>, // Some for complex (Coriolis split) modes
}
pub fn modal_shapes(model: &SolidModel, modal: &ModalResult) -> ModeShapes;
pub fn mode_shapes(run: &CaseRun, speed: Option<f64>) -> Result<(&SolidModel, ModeShapes), String>;
pub struct WallModes {
    pub set: String, pub patch: String,
    pub points: Vec<Vec3>,         // the wall points, in order of first appearance in the patch's faces
    pub faces: Vec<Vec<usize>>,    // the patch's faces, indices into `points`
    pub nodes: Vec<usize>,         // the structural nodes of the set, sorted; the map's node i is nodes[i]
    pub map: InterfaceMap, pub report: MapReport,
    pub largest_distance: f64,     // the largest distance of a wall point from the structure, m
    pub outside: Vec<usize>,       // the wall points mapped by Unmapped::Nearest
    pub frequencies: Vec<f64>, pub index: Vec<usize>,
    pub re: Vec<Vec<Vec3>>,        // per mode, per wall point
    pub im: Option<Vec<Vec<Vec3>>>,
}
pub fn map_modes(model: &SolidModel, shapes: &ModeShapes, set: &str, mesh: &Mesh, patch: &str,
                 settings: &MapSettings) -> Result<WallModes, String>;
pub fn map_case_modes(run: &CaseRun, speed: Option<f64>, set: &str, flow: &Case, patch: &str,
                      settings: &MapSettings) -> Result<WallModes, String>;
impl WallModes {
    pub fn map_nodal(&self, nodal: &[Vec3]) -> Result<Vec<Vec3>, String>;          // a field at every model node
    pub fn generalised_forces(&self, face_forces: &[Vec3]) -> Result<Vec<(f64, f64)>, String>; // (re, im) per mode
    pub fn vtu_string(&self) -> Result<String, String>;
}
```

**D2, the structure's interface elements.** The faces of the surface set by `SolidMesh::face_nodes`: a face of 3 or 4
nodes is passed to `interface_rows` as it is; a face of 8 nodes (Hex20; the order corners `c0..c3`, then the mid-edge
nodes `m01, m12, m23, m30`) is passed as the four corner triangles `(c0, m01, m30)`, `(c1, m12, m01)`, `(c2, m23, m12)`,
`(c3, m30, m23)` and the inner quadrilateral `(m01, m12, m23, m30)`, flat elements through all eight nodes, so that the
F-362 builders apply unchanged and keep their exactness (ADR 0263 D1, D2) on every node of the face. A face of 6 nodes
(Tet10, the triangles of Wedge15) is refused, naming the set: `surface set '<set>': six-node triangle faces (Tet10,
Wedge15) are not mapped (refused, F-1051)`; this is the second option a6 allows. Any other count is refused naming the set
and the count. The nodes are those of the set's faces, sorted, numbered `0..` in that order.

**D3, the generalised force.** For a mode `phi` (nodal translations) and wall face forces `F_f`, the map gives the nodal
forces `f = H^T F` (`InterfaceMap::forces_to_nodes`: each face's force in equal shares to its points, then by the points'
weights) and `Q = sum_i phi_i . f_i`. By the definition of the transpose, `sum_i phi_i . (H^T F)_i = sum_f F_f . d_f` with
`d_f` the mean of the mapped displacements `d_p = sum_i H_pi phi_i` of the face's points: the generalised force through
the transposed map equals the work of the wall forces on the mapped mode, exactly up to rounding, for any forces. a3
checks this identity on the computed numbers. A complex mode gives `(Q(re), Q(im))`.

**D4, the result.** `mode_shapes` takes: `CaseRun::Solid` with a modal outcome (its `ModalResult`, `dofs()`);
`CaseRun::Intermediate` with `PrestressedModal` (same) or `Rotating` (the Campbell table: `speed` must equal one of its
speeds, `==`; every track with a mode at that speed, in track order, `index` the track number); `CaseRun::Part2` with
`Coriolis` (the `SplitModes` whose `speed` equals `speed`: `re` and `im`, `index` the mode number). A rotating result
without a speed, or with a speed not in its list, is refused naming the speeds; a speed given to a modal or pre-stressed
result is refused; any other outcome is refused naming it ("holds no mode shapes"). Equations follow the result's
`DofMap` (the `ModalResult`'s, else `model.dof_map()`); a prescribed or absent component is 0.

**D5, the wall.** `map_modes` takes the patch by name (an unknown name is refused listing the patches; a patch whose kind
is not `PatchKind::Wall` is refused naming it and its kind), its faces' points by `Mesh::face_points`, builds
`InterfaceMap::build(nodes, elements, points, faces, settings)` (F-362, unchanged) and maps every mode's `re` (and `im`)
by `displacement_to_points`. `largest_distance` is the maximum of `report.distances`, `outside` is `report.outside`.
`map_case_modes` builds the flow mesh by `sim::build_mesh(flow)` and calls `map_modes`.

**D6, the `.vtu`.** `vtu_string` writes the wall points and faces by `rcfd_io::vtk::fe_vtu_string` (triangles as VTK 5,
quadrilaterals as VTK 9, in that block order; a face of more than 4 points is refused naming it) with one point array of
3 components per mode, `mode_<k>` (`k` from 1), and `mode_<k>_im` after it for a complex mode.

## Checks

Every check runs in the release profile, once, as registered, in the registered run (the gate run of G below), with the
new test file `crates/rcfd-api/tests/mode_wall_f1051.rs` (header naming ADR 1120 and F-1051) and its case files in
`crates/rcfd-api/tests/mode_wall_f1051/`. Locally, before the gate, the same tests are run on the final head with
`CARGO_BUILD_JOBS=2` and the scratch target, and their numbers are recorded in the addendum as the local run; the met or
missed of each row is the gate run's. Each test prints its numbers and `met` or `MISSED` per row before one assertion.

Cases. **Box**: solid case files, Hex8 box `[0, 1] x [0, 0.1] x [0, 0.1]` m of 10 x 2 x 2, steel (E 2e11 Pa, nu 0.3, rho
7850), `xmin` clamped: `modal.toml` (4 modes), `prestressed.toml` (traction `1e8` Pa along x on `xmax`, 4 modes),
`rotating.toml` (axis z, speeds 0, 200, 400 rad/s, 3 modes; named speed 400), `coriolis.toml` (the same with
`coriolis = true`, speeds 100, 300; named speed 300), `tet10.toml` (the box in Tet10, modal, 2 modes), `static.toml`
(static, for the refusal); flow case `flow.toml`, generator `box_3d`, 7 x 3 x 3 cells of the same box; set and patch
`ymax` (the plane y = 0.1). **Strip**: the Hex20 strip of ADR 0473 built as there (12 x 36 x 1, clamped `ymin`), modes at
240 rad/s by `RotatingPart::modes` (4 modes, ADR 0473's options), set `zmax`; the CFD wall is `rcfd_mesh::gen::box_mesh`
of 10 x 50 x 1 cells over the chord, the span and a height of 0.01 m, warped by the strip's map onto the fluid side of that
face, patch `zmin`. Settings: projection `MapSettings::projection(1e-5)`; bilinear `MapSettings::bilinear_projection(1e-9)`
(box); radial basis `MapSettings::radial_basis(3 h, 1e-5)`, `h` the longest edge of the elements D2 passes (ADR 0263's
rule).

| Id | Check | Limit | Source of the limit | Estimate | Margin | Kind | Test |
|---|---|---|---|---|---|---|---|
| C1 | a1, a7: from each of the four box case files (modal, pre-stressed, rotating at 400, Coriolis at 300) through `map_case_modes` with the bilinear projection, every mapped mode (`re`, and `im` for Coriolis) at every wall point equals the test's own bilinear evaluation of the result's mode on the Hex8 face that holds the point; the Coriolis `im` is not zero (its largest value above 1e-3 of `re`'s) | max abs difference `<= 1e-12` times the largest abs nodal value of the mode | [tolerance table](../process/tolerances.md), "same discrete problem by two routes", `1e-12` where only rounding separates | 1e-15 | 1000 | code verification | `c1_files_modes_on_the_wall` |
| C2 | a2: a rigid translation `t = (0.3, -0.2, 0.5)` and rotation `w = (0.4, 0.1, -0.7)` about `(0.07, 0.02, -0.01)` given at every node, mapped by `map_nodal`, on the strip (projection and radial basis) and on the box (projection) | max `norm(d_p - (t + w x (x_p - o)))` `<= 1e-12 (norm(t) + norm(w) R)`, `R` the largest distance of a wall point from `o` | the acceptance of F-1051 (1e-12) | 1e-15 (ADR 0263 measured 1.3e-15) | 1000 | code verification | `c2_rigid_motions` |
| C3 | a3: wall face forces of a fixed pseudo-random field (an LCG, seed 1051) on the strip (both maps, 4 modes) and on the Coriolis box (`re` and `im`): `generalised_forces` against `sum_f F_f . d_f` of the mapped modes | `abs(difference) <= 1e-12 sum_f norm(F_f) norm(d_f)` per mode and part | the acceptance of F-1051 (1e-12) | 1e-16 | 1e4 | code verification | `c3_generalised_force_conserved` |
| C4 | a4: strip, uniform pressure `p = 1000` Pa on the CFD wall (`F_f = p S_f`, `S_f` the face area vector, outward of the fluid) through the map, against `Q_FE = sum phi . f` with `f = rcfd_fem::hex20::pressure_loads(mesh, "zmax", p)`; per mode `k` of 4, `e_k = abs(Q_map,k - Q_FE,k) / max_j abs(Q_FE,j)` | projection: `max e_k <= 1e-3`; radial basis: `max e_k <= 1e-3` | [tolerance table](../process/tolerances.md), "agreement with a closed form", `1e-3` where the form is exact only for the continuum (the FE consistent load is the exact integral of the FE field over the FE surface, which the map's sum approaches as the wall is refined) | 2e-4 (A2); 5e-4 (A3) | 5; 2 | solution verification | `c4_twisted_strip_pressure` |
| C5 | a5: a flow box 20 percent longer than the solid (`lx = 1.2`, 8 x 3 x 3): with `Unmapped::Refuse` the build is refused naming a wall point and its distance; with `Unmapped::Nearest` `outside` is exactly the points with `x > 1 + 1e-12`, `largest_distance` equals the largest `x - 1` among them, and each outside point's mapped mode equals the mapped mode of a point at its foot `(1, y, z)` (the test's bilinear evaluation there) | refusal message holds "wall point" and "max_distance"; sets equal; distance and modes within `1e-12` (relative as C1) | the policy of F-362 (ADR 0263) and the tolerance table row of C1 | exact; 1e-15 | 1000 | code verification | `c5_distance_and_unmapped_points` |
| C6 | a6: `tet10.toml` and set `ymax` | refused; the message holds `'ymax'` and "six-node" | the acceptance of F-1051 (the second option) | refused | - | code verification | `c6_tet10_faces_refused` |
| C7 | a8: `vtu_string` of the Coriolis box result: the text's `NumberOfPoints` and `NumberOfCells` are the wall's counts, and the arrays `mode_1` and `mode_1_im` read back equal `re[0]` and `im[0]` bit for bit | equal bits | [tolerance table](../process/tolerances.md), "bit-identity" (the writer's shortest round-trip format) | exact | - | code verification | `c7_vtu_of_the_wall` |
| C8 | refusals: unknown set (named), unknown patch (named), a non-wall patch (`inlet` of `gen::channel`, named), a static result ("holds no mode shapes"), a rotating result without a speed and with 300 (the speeds named), a speed given to the modal result | each refused with the name in the message | the design (D4, D5) | refused | - | code verification | `c8_refusals` |
| D | a9: the change between the base and the head outside the new files is the one line `pub mod mode_wall;` of `crates/rcfd-api/src/lib.rs`; no file of `rcfd-fem`, `rcfd-fv`, `solid_case.rs`, a golden, a hash table or an existing test changes (`git diff --stat` of base and head) | that diff only | rule 3 | that diff | - | unchanged default output | the report's diff |
| G | the registered run: one full gate on GitHub on the final head (brief, Task 4), dispatched with `-f os=windows-latest -f shards=8` (the lead's message of 2026-12-16 on the maintainer's instruction of that day, "use more shards to speed up the gates", replacing the brief's `shards=4`) | every test of `mode_wall_f1051` in its log as ok, and its failed tests a subset of the failed tests of the base run 49646095945 (at c7260ba40); a failed test outside the base's is this work's miss until shown otherwise | the brief (the lead's rule of 2026-12-16) | met | - | unchanged default output | the gate run |

Negative control: **N1**, in `c2_rigid_motions`, the strip's rigid rotation through the projection without the offset
correction (`correct_offset: false`) misses: its defect is above `1e-12 (norm(t) + norm(w) R)` (A4: offsets up to about 4e-6 m),
which shows that C2 can fail on this wall.

Mutations (rule 16), each on a scratch copy of the head, run against the one test named, expected to fail it:

| Id | Mutation (in `mode_wall.rs`) | Test |
|---|---|---|
| M1 | the nodal extraction reads component `(c + 1) % 3` for `c` | `c1_files_modes_on_the_wall` |
| M2 | the rotating result takes the first speed's modes whatever the speed named | `c1_files_modes_on_the_wall` |
| M3 | a complex mode's `im` is mapped from its `re` | `c1_files_modes_on_the_wall` |
| M4 | the inner quadrilateral of an 8-node face is left out | `c2_rigid_motions` |
| M5 | a 6-node face is passed as its corner triangle instead of refused | `c6_tet10_faces_refused` |
| M6 | `largest_distance` is the first distance instead of the largest | `c5_distance_and_unmapped_points` |
| M7 | the generalised force takes the mode at the map's local node `i` instead of at `nodes[i]` | `c3_generalised_force_conserved` |
| M8 | the `.vtu` array `mode_<k>_im` is written from `re` | `c7_vtu_of_the_wall` |

M1 is committed as `crates/rcfd-api/tests/mode_wall_f1051.mutation.patch`, first line
`# expect-fail: cargo test -p rcfd-api --release --test mode_wall_f1051 c1_files_modes_on_the_wall`.

Local runs (the brief, Task 3): `cargo check`, `cargo fmt -p rcfd-api --check`, `cargo clippy -p rcfd-api --all-targets
-- -D warnings`, the new test file, and each mutation against its test; nothing else. `rcfd-api` is the only crate touched.

## Decision rule

Done for the registered part (the whole item) if every row C1 to C8, D and G holds in the registered run with no
amendment, the defaults are bit-identical (D and the gate's `baseline_hashes`) and each mutation is caught; partial
otherwise. A miss is recorded with its number, the test kept as `*_known_miss` with its limit (rule 2).

## Not covered

The quadratic evaluation of 6-node faces (refused, a6's second option) and of 8-node faces (D2 maps them piecewise
linearly through all eight nodes); a cyclic sector's harmonic modes (refused as an outcome without mode shapes);
shell and beam surface sets (their faces are 3 or 4 nodes and are mapped, rotations ignored; not checked); a polygon wall
face of more than 4 points in the `.vtu` (refused); a CLI or MCP entry and a case-file key (none added; F-1058 scopes
them); the flow solve on the mapped shapes (F-1050, F-1052).

## Amendment 1 (2026-12-16): two defective set-ups, written before the code is committed and before the registered run

**What was run.** The code and the test file as registered, not yet committed, were run once locally on the scratch target
(`cargo test -p rcfd-api --release --test mode_wall_f1051`, the local run the registration names; log
`local_run1.log` in the scratch folder). Six tests passed; two failed. Numbers of that run: C1 agreement rows of the four
files `1.2e-16` to `4.3e-16` (limit 1e-12), the Coriolis `im` rows `3.8e-22`, `4.4e-31`, `1.9e-21`, but the row "the
Coriolis `im` is not zero" **missed**: largest `im` over largest `re` on the wall `9.24e-7`, `2.48e-15`, `5.46e-6`
(limit: above 1e-3). C6 did not reach its check: the run of `tet10.toml` failed in the eigensolver ("subspace iteration
did not converge in 200 iterations (tolerance 1e-10)", residuals `1.34e-10`, `1.24e-10`). C2 `3.5e-14`, `4.4e-15`,
`1.7e-16`, N1 `2.5e-6` (above 1e-12, as registered); C3 at most `6.5e-17`; C4 projection `6.97e-4`, radial basis
`1.08e-4` (limit 1e-3); C5, C7, C8 met. These are a local run, not the registered one; they are recorded because the
two defects were found in it.

**Defect A (C1, the Coriolis case).** In `coriolis.toml` the box is clamped at `xmin` and spins about z: its three lowest
modes are bending and axial modes that the Coriolis matrix barely couples, so their split shapes are real to `1e-6`; the
row "the `im` is not zero" cannot hold on that set-up whatever the code does. The limit (above 1e-3) is kept. Corrected
set-up: a new file `coriolis_whirl.toml`, the same box and material without the clamp, z fixed at every node, springs in x
and in y of `19823.2` N/m at every node (set `all`; 99 nodes and 7.85 kg give an in-plane translation frequency
`sqrt(99 x 19823.2 / 7.85) = 500` rad/s), axis z through the box's centre `(0.5, 0.05, 0.05)` (no net centrifugal force),
`stress_stiffening = false`, speeds 100 and 300 rad/s, 3 modes, named speed 300: the in-plane translation pair whirls,
the mechanism of `crates/rcfd-api/tests/solid_cases_si/coriolis_block.toml` (ADR 0872 arithmetic 4). C3 and C7 keep
`coriolis.toml` (their rows were met and need no `im` of a given size).

**Defect B (C6).** The box's section is square (0.1 x 0.1 m), so its bending modes come in degenerate pairs and the
Tet10 modal solve of two modes does not converge to its tolerance; the refusal C6 checks is never reached. Corrected
set-up: a new file `tet10_flat.toml`, the Tet10 box of lengths `[1.0, 0.1, 0.05]` and divisions `[10, 2, 1]` (distinct
bending frequencies), 2 modes, set `ymax`; the limit (refused, the message holds `'ymax'` and "six-node") is kept.

**The tests.** As rule 2 says, the registered tests stay as ignored records with their limits intact:
`c1_files_modes_on_the_wall` becomes `c1_files_modes_on_the_wall_known_miss` and `c6_tet10_faces_refused` becomes
`c6_tet10_faces_refused_known_miss`, each `#[ignore]` with the reason naming this amendment and the numbers above. The
corrected tests are new: `c1b_files_modes_on_the_wall` (rows of C1 with `coriolis_whirl.toml` in place of
`coriolis.toml`, limits unchanged) and `c6b_tet10_faces_refused` (`tet10_flat.toml`). Every other test and limit is as
registered. The mutations M1, M2 and M3 are run against `c1b_files_modes_on_the_wall` and M5 against
`c6b_tet10_faces_refused`; the committed patch's `# expect-fail:` line names `c1b_files_modes_on_the_wall`.

**The registered run.** The gate run of row G is made once on the head that holds this amendment's tests, with
`shards=8` as registered.

**Decision.** By the registered rule (done only "with no amendment"), this amendment makes the outcome **partial**,
whatever the registered run gives.

## Amendment 2 (2026-12-16): the eigensolver's residual test of the corrected set-ups, and four shards

**What was run.** The tests of amendment 1, not yet committed, were run once locally (log `local_run2.log` in the scratch
folder). `c1b_files_modes_on_the_wall` and `c6b_tet10_faces_refused` failed before their checks, both in the eigensolver:
`coriolis_whirl.toml` "subspace iteration did not converge in 200 iterations (tolerance 1e-10)", residuals `1.90e-10`,
`1.38e-10`, `1.52e-10`; `tet10_flat.toml` the same, residuals `4.85e-10`, `1.14e-10`. Every other test passed with the
numbers of amendment 1's run.

**Diagnosis, correcting amendment 1.** Defect B was not the square section: the flat section fails the same way. Both
failures are the default residual test of the case files (`relative` at `1e-10`), which these two models reach only to a
few `1e-10`; the strip of C2 to C4 uses the backward test (ADR 0473's options) and the existing case
`crates/rcfd-api/tests/solid_cases_si/prestressed_beam_tension.toml` sets `residual_test = "backward"` for the same
reason. Defect A's diagnosis (the clamped box's modes are barely coupled) stands; its correction needs the backward test too.

**Corrected set-ups.** New files `coriolis_whirl_backward.toml` and `tet10_flat_backward.toml`: those of amendment 1 with
`residual_test = "backward"` in `[rotating]` and in `[analysis]`. The tests of amendment 1 stay as ignored records
(`c1b_files_modes_on_the_wall_known_miss`, `c6b_tet10_faces_refused_known_miss`, the reason naming this amendment); the
corrected tests are `c1c_files_modes_on_the_wall` and `c6c_tet10_faces_refused`, rows and limits as registered. M1, M2
and M3 run against `c1c_files_modes_on_the_wall`, M5 against `c6c_tet10_faces_refused`; the committed patch names
`c1c_files_modes_on_the_wall`.

**Shards.** The lead withdrew the change to eight shards on the maintainer's later word of 2026-12-16 ("keep four shards
for the pending runs"). The registered run of row G is dispatched with `-f os=windows-latest -f shards=4`, as the brief
says; nothing else of row G changes.

**Decision.** Partial, as amendment 1 already records.

## Addendum 1: results (2026-12-16)

**Commits.** `eea9f82b9` the registration (alone); `b4df6debe` amendment 1; `a7778130d` amendment 2 (each alone, before
the code); `a28b2b60f` the code and the tests; `4589dbf9a` the committed mutation M1. This addendum and the proposal file
are the last commit; they change no code.

**The registered run (row G).** Gate run 49816701176 on `4589dbf9a8869022c767d498f3821422130631b5`, Windows, four
shards (amendment 2). Shards 2, 3 and 4 failed in the step tests; shard 1 passed; fmt and clippy passed on every shard.
Its failed tests are `b_m_the_record_of_main`, `view::pictures::tests::u2_f1006_a_mesh_picture_is_drawn` and
`z3c_solid_files_accepted_and_no_violation`: exactly the failed tests of the base run 49646095945 (at c7260ba40). `z3c`
fails for the base's reason (the files `s11` to `s13` of `validate_case_feature_rules_f1116`, 1 and 4 violations at the
base and here); this work's ten solid case files enter it as "accepted; violations 0" (64 files and 61 accepted against
54 and 51 at the base). In the shard-3 log every test of `mode_wall_f1051` is listed: `c1c_files_modes_on_the_wall`,
`c2_rigid_motions`, `c3_generalised_force_conserved`, `c4_twisted_strip_pressure`, `c5_distance_and_unmapped_points`,
`c6c_tet10_faces_refused`, `c7_vtu_of_the_wall`, `c8_refusals` ok; the four records of amendments 1 and 2 ignored.
**G met.** The gate prints no numbers of a passing test; the numbers below are those of the local run on the same code
(`local_run3.log`, before a test-side type alias that clippy asked for, which changes no value).

| Id | Limit | Measured | Met |
|---|---|---|---|
| C1 (as registered, `coriolis.toml`) | Coriolis im over re on the wall above 1e-3 | 9.24e-7, 2.48e-15, 5.46e-6 (amendment 1) | missed (set-up), record `c1_..._known_miss` |
| C1b (amendment 1) | as C1 | not reached: eigensolver residuals 1.90e-10 to 1.52e-10 against 1e-10 | missed (set-up), record `c1b_..._known_miss` |
| C1c (amendment 2) | 1e-12 relative; im over re above 1e-3 | modal 4.3e-16, pre-stressed 4.1e-16, rotating at 400 4.1e-16, Coriolis whirl at 300 re 1.7e-16, im 3.5e-16; im over re 1.0003 and 1.0003 | met |
| C2 | 1e-12 | strip projection 3.5e-14, strip radial basis 4.4e-15, box projection 1.7e-16 | met |
| N1 | above 1e-12 | 2.5e-6 | met (the check can fail) |
| C3 | 1e-12 | at most 6.5e-17 (strip, both maps, 4 modes; Coriolis box re and im) | met |
| C4 | 1e-3 | projection 6.97e-4 (modes 1.1e-4, 2.5e-4, 1.7e-5, 7.0e-4), radial basis 1.08e-4 (2.1e-6, 1.1e-4, 1.6e-5, 3.9e-5) | met |
| C5 | refusal; sets equal; 1e-12 | refused naming wall point 14 at 0.05; 8 of 8 outside points; distance difference 0; modes at the foot 1.4e-16 | met |
| C6 (as registered, `tet10.toml`) | refused with `'ymax'` | not reached: eigensolver did not converge | missed (set-up), record `c6_..._known_miss` |
| C6b (amendment 1) | as C6 | not reached: residuals 4.85e-10, 1.14e-10 against 1e-10 | missed (set-up), record `c6b_..._known_miss` |
| C6c (amendment 2) | as C6 | "surface set 'ymax': six-node triangle faces (Tet10, Wedge15) are not mapped (refused, F-1051)" | met |
| C7 | equal bits | 32 points, 21 cells, `mode_1` and `mode_1_im` equal bit for bit | met |
| C8 | refused with the name | all seven refusals name the set, patch, kind, speeds or speed | met |
| D | the one line of `lib.rs` | `git diff --stat ed79c1f70 4589dbf9a`: the line `pub mod mode_wall;` and new files only | met |
| G | base failures only; every test ok | run 49816701176: the base's three failures; every active test ok | met |

The strip's largest projection distance was 3.40e-6 m (A4 estimated below 3.9e-6 m); its four modes at 240 rad/s are
55.44, 224.41, 443.27 and 638.46 Hz; the radial-basis support was 8.87e-3 m.

**Mutations** (scratch copy of `a28b2b60f`, `mutations.log`): all eight caught by a check, none by a build error. M1
(C1 modal mode 1: 1.67), M2 (C1 rotating mode 1: 0.46), M3 (C1 whirl im: 1.41) by `c1c_files_modes_on_the_wall`; M4 by
`c2_rigid_motions` (a wall point refused at a distance above `max_distance`); M5 by `c6c_tet10_faces_refused` (no refusal
naming the set); M6 by `c5_distance_and_unmapped_points` (0.2); M7 by `c3_generalised_force_conserved` (9.1e-2); M8 by
`c7_vtu_of_the_wall` (bits of im).

**Local checks.** `cargo check -p rcfd-api --release` clean. `cargo fmt -p rcfd-api --check` fails on this machine
before reading a file ("The filename or extension is too long. (os error 206)", the Windows command-line limit for the
crate's file list); `rustfmt --edition 2021 --check` over every `.rs` file of the crate, in batches of 50, is clean, and
the gate's fmt step passed. `cargo clippy -p rcfd-api --all-targets -- -D warnings` clean (after the type alias).

**Deviations.** Two amendments before the code was committed (the set-ups of C1 and C6), after two local runs of the
uncommitted tests; amendment 1's diagnosis of the Tet10 case (the square section) was wrong and is corrected in amendment
2. The local runs were three, not one: each found a set-up defect that the next amendment corrected.

**Size (actual):** partial; 0 further registrations (two amendments); 0 heavy runs on the shared machine; 1 question; about 450000 bytes read.

**Decision.** Partial by the registered rule: every corrected check holds in the registered run, the defaults are
unchanged and every mutation is caught, but the outcome needed amendments 1 and 2. In substance the acceptance is met:
a6 by its second option (refusal).

## Open questions for the maintainer

**Q1. Quadratic faces.** 6-node faces (Tet10, Wedge15) are refused, as a6 allows, and 8-node Hex20 faces are mapped
piecewise linearly through their nodes (D2; 7.0e-4 of the strip's generalised force with the projection). A blade imported
from Gmsh in Tet10 cannot be mapped yet. Options: (a) a follow-up item that maps 6-node and 8-node faces by their
quadratic functions at the nearest point of the curved face, opt-in; (b) split 6-node faces into four flat triangles as
D2 does for 8-node faces (no new evaluation, the strip's accuracy); (c) leave them refused. Recommendation: (a), proposed
below; until it lands, (b) is the smallest change that unblocks Tet10 blades.

## For the lead: roadmap entries

> Status of F-1051: partial.

> ADR 1120, 2026-12-16, partial: opt-in rcfd_api::mode_wall maps the mode shapes of a solid case's modal, pre-stressed, rotating (named speed) or Coriolis (complex) result from a named surface set to a flow case's named wall patch by the F-362 map (Hex20 faces as five flat elements through their eight nodes, 6-node faces refused with the set name), reports the largest distance and the unmapped points, gives generalised forces through the transposed map and writes the wall .vtu; rigid motions to 3.5e-14, generalised force conserved to 6.5e-17, twisted strip pressure 7.0e-4 (projection) and 1.1e-4 (radial basis) of the largest Q_FE (limit 1e-3), 8 of 8 mutations caught; partial by the registered rule because two set-ups (the Coriolis box of C1 and the Tet10 case of C6) were corrected by amendments 1 and 2.

> Gap: Missing: C1 and C6 met as first registered (their Coriolis and Tet10 set-ups were defective and were corrected by amendments 1 and 2, whose checks passed). Six-node faces (Tet10, Wedge15) are refused, not mapped by their quadratic functions, and 8-node Hex20 faces are interpolated piecewise linearly through their nodes (ADR 1120 Q1).

> Follow-up (key mode-shape-wall-quadratic-faces, deps F-1051): Mode shapes mapped to a CFD wall from 6-node and 8-node faces by their quadratic shape functions. Acceptance: Every limit not stated here is registered in the ADR before the run. rcfd_api::mode_wall maps the faces of a Tet10, Wedge15 or Hex20 surface set by their quadratic shape functions at the nearest point of the curved face, as an opt-in, with rigid translation and rotation reproduced within 1e-12 and the generalised force conserved within 1e-12; on the twisted strip of ADR 1120 (Hex20) and on its Tet10 copy, the generalised force of a uniform pressure equals the FE consistent load within a registered limit that is below the piecewise-linear map's measured 7.0e-4; the default map keeps its bits.

The same entries are in `docs/roadmap/proposals/1120-F-1051.json`.
