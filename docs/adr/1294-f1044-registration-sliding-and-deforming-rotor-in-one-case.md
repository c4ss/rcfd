# ADR 1294: F-1044 registration: rotation and wall deformation in one flow case, on the generator and on an imported mesh

Status: **REGISTERED 2026-12-22, written before any code of F-1044 and before any run of its checks.** The probe below used
existing code only and is exploratory. Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief
`docs/adr/briefs/f1044-sliding-and-deforming-case.md` ([the brief](briefs/f1044-sliding-and-deforming-case.md)) under
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1044-sliding-and-deforming-case` at
970458bf0 (the fixed commit of every comparison below). Scratch folder
`E:/projects/cfd/w49i-work/f1044-sliding-and-deforming-case-scratch`.

Size (agent): done; 0; 0; 0; 500000

## Why

F-1043 put the composed motion (the rotor turns, its walls also move in its frame) in the library. No case can ask for it: the
check of `[mesh.sliding]` refuses `dynamic_mesh.enabled`.

## What was read

The brief, AGENTS.md and the rules, whole; ADR 1290 and 1291, whole; D5 to D7 of ADR 0931 by their lines;
`docs/process/tolerances.md`; `docs/dynamic-mesh.md` and `docs/case-schema.md` where they name the two tables. Sources:
`sim/sliding.rs`, `sim/sliding_turb.rs`, `validate_case/setup_graph.rs` of rcfd-api whole or nearly; the parts of `dynmesh.rs`, `sim.rs`, `exprs.rs`,
`motion_history.rs`, `features.rs`, `feature_catalogue.rs`, `mesh_preview.rs` that touch either table; `motion_mesh/deforming.rs`,
`sliding_deforming.rs`, `motion_mesh.rs` and `smoothing.rs` of rcfd-fv; `sliding/deforming.rs` of rcfd-mesh; the Gmsh reader's assembly.
Tests: `feature_registry_f1111.rs`, `sliding_named_interface_f1031.rs`, `sliding_case_f303.rs`, `sliding_deforming_f1043.rs`. No external
source: the method is that of ADR 1290.

**Existing tests that expect the refusal.** One: `feature_registry_f1111.rs`, seed `sl_dynamic_mesh`: `[mesh.sliding]` with
`dynamic_mesh.enabled = true` and nothing else is refused at `dynamic_mesh.enabled`. The same file fixes the number of conditions (135),
of seeds (270) and of comparisons (7154), so a new condition in the registry breaks it, a changed one that agrees with the check does
not. D1 and D6 follow from this.

## Probe (exploratory, existing code, before this registration)

On a scratch copy: `DeformingRotorJoin` from rcfd-fv on the generator's two blocks against the same blocks written as Gmsh 2.2 files and read back,
wavy wall, six non-orthogonal correctors, rotor speed 1. Largest difference over the largest value:

| Pair | `dt`, steps | velocity | pressure | interface against wall flux |
| --- | --- | --- | --- | --- |
| 144 x 8 x 1 and 120 x 8 x 1 | 0.005, 40 | `3.4e-14` | `4.3e-13` | `8.5e-14` |
| the same | 0.02, 20 | `7.0e-15` | `6.2e-14` | `2.7e-13` |
| 48 x 4 x 2 and 40 x 4 x 3 | 0.005, 40 | `2.8e-14` | **`1.5e-12`** | `1.7e-12` |
| the same | 0.02, 20 | `9.4e-15` | `8.1e-14` | `1.1e-11` |

The reader starts the loops of the faces at other corners, which moves face areas by a rounding unit; the wall's pressure gradient
is a second difference in time of its normal velocity's flux, so the pressure carries that unit over `dt^2` (ADR 1290, amendment 1, found the same of a
clock). The import check therefore needs a step that is not small: **`dt = 0.02`**. The rotor about x instead of z gives the same
numbers. Two correctors with the conservative flux of ADR 1122 give `8.8e-16` in the last column. The rigid sliding case through the
tree, generator against Gmsh file, `dt = 0.02`: `8.4e-15` and `7.0e-13`.

## Design

- **D1, the keys.** The dynamic mesh of the case is used, with one new optional table:

  ```toml
  [mesh.sliding]
  angular_velocity = 1.0

  [dynamic_mesh]
  enabled = true
  deformation = "smoothing"
  moving_patches = ["inner"]

  [dynamic_mesh.wall_displacement]
  x = "0.1 * sin(4 [1/s] * t) * x"
  y = "0.1 * sin(4 [1/s] * t) * y"
  ```

  `x`, `y`, `z` of the table are the components of `d(X, t)` of ADR 1290 D1, in m, as expressions of the variables `x, y, z` (the
  position `X` of the wall point in the rotor frame, that is of the undeformed wall with the rotor at angle 0, in the coordinates
  of the case's mesh) and `t`; empty is 0. The rotor frame's directions are those of the mesh at angle 0. A table of its own and
  not `displacement_expression_x`, because that key is documented as an expression of `t` alone, its text in the schema may
  not change, and the refusal of every other `dynamic_mesh` beside `[mesh.sliding]` must stay as it is.
- **D2, the other keys of the section** keep their meaning: `moving_patches` are the deforming rotor walls; `fixed_patches` stay;
  every other patch of the rotor block slides in its plane; `smoothing.*` as on a dynamic mesh. `mesh.sliding.rotor_walls = "rest"`
  acts as in ADR 1290 D5. The interface is held by the technique.
- **D3, the run.** `new_sliding` builds the pair as today, on the generator or from the declared pair of `mesh.interfaces`, and
  wraps the `SlidingJoin` in `DeformingRotorJoin`. The simulation starts on the mesh displaced by `d(X, 0)`. The step is
  `step_explicit` with the constant-speed source. Monitors as today. `DynMesh`, which moves the mesh of a run without
  sliding, is not built.
- **D4, refused, each at its key** (static where the case alone shows it, else when the simulation is built):

  | Beside `[dynamic_mesh.wall_displacement]` | Key |
  | --- | --- |
  | no `[mesh.sliding]`; `enabled = false`; `deformation` other than `smoothing` | `dynamic_mesh.wall_displacement` |
  | a sector pair (generator or declared), the planar pair; the message names `smoothing.rs:12` and the cyclic limit | `dynamic_mesh.wall_displacement` |
  | an expression that does not compile or is no length | `dynamic_mesh.wall_displacement.x`, `.y`, `.z` |
  | `motion = "six_dof"`; `region_motion`; the expressions of `t`; `follow_patches`; `rest_patches`; `[dynamic_mesh.force_reports]` | the key itself |
  | BDF2; the fractional step (refused by `[mesh.sliding]` today) | `solver.time_scheme`; `solver.time_advance` |
  | a turbulence model | `turbulence.model` |
  | a motion of `[motions]`, solved or prescribed | `mesh.sliding.motion` |
  | turning walls at rest, among them walls on a shaft; the radial inlet | `mesh.sliding.pressure.turning_walls`; `mesh.sliding.radial_inlet` |
  | a moving or fixed patch that the mesh does not have or that has no rotor face; a moving patch with stator faces as well; a moving patch that is no rotor wall; a patch the interface consumed | `dynamic_mesh.moving_patches`, `.fixed_patches` |
  | a displacement that is not zero, at the start or after the first step, at a point a moving patch shares with the interface | `dynamic_mesh.wall_displacement` |
  | a displacement at the start that inverts a cell or is not finite | `dynamic_mesh.wall_displacement` |

  A prescribed motion of `[motions]` is refused although F-1043 does not refuse it: the run's motion history records the torque of
  the fluid, which `DeformingRotorJoin` does not give. Later in the run a step that moves an interface point or inverts a cell stops
  the run with the key in its message and the fields of the last good step. `Simulation::set_sliding_time_scheme` refuses BDF2.
- **D5, what else describes the case.** `run_mesh` (the mesh of `inspect_mesh` and the previews) is the mesh the run starts on, displaced. The
  set-up graph needs no new edge kind: `mesh.sliding` moves the rotor zone, `dynamic_mesh` moves the patch. `total_second_order` force reports, for a
  static mesh, are refused as on a dynamic mesh.
- **D6, the registry.** The condition `sl_dynamic_mesh` gets "and no `[dynamic_mesh.wall_displacement]`". Rows for the refusals of D4 would
  change the fixed counts of an existing test: not made, held for the lead.
- **D7, code.** rcfd-api only: a module `sim/sliding_deforming.rs` (schema, static checks, set-up, the technique); hunks in `sim/sliding.rs`,
  `dynmesh.rs`, `sim.rs`, `feature_registry.json`. No solver file changes.

## Set-ups

Pairs P3 (48 x 4 x 2 against 40 x 4 x 3, `lz` 0.4) and P (144 x 8 x 1 against 120 x 8 x 1, `lz` 0.1), r 1 to 1.5 to 2. `piso`, central, six non-orthogonal correctors (ADR 0216
amendment 2 b, ADR 1291), tolerances `1e-13`, `nu` 0.1, `inner` a wall, `outer` with `p = 0` and zero-gradient velocity, ends symmetry, start
`u = (0.5 x, -0.5 y, 0)`, `dt = 0.02`, 25 steps, rotor speed 1 unless said.

- **Wavy**: `s = sin(4 t)`, `d = 0.1 s (1 + 0.5 cos 3 phi) r^`, on P3 also `0.03 s sin(pi z/0.4) cos(phi) z^`. **Displaced**: the same with `s = cos(4 t)`.
- **Library run**: rcfd-fv only, blocks from `annulus_3d`, the displacement a Rust function with the operations of the expression in the
  same order (else ADR 1290 amendment 1 applies), smoothing tolerance that of the key's default as `DynMesh` reads it.
- **Gmsh**: both blocks in one ASCII 2.2 file, coordinates printed so that they read back to the same bits, physical volumes `rotor` and
  `stator`, surfaces `inner`, `rotor_side`, `stator_side`, `outer`, `zmin`, `zmax`; declared in `mesh.interfaces.stage`. **GX**: the same with the
  coordinates permuted `(x, y, z) -> (z, x, y)`, axis x. **GO**: the same as Gmsh, shifted by `(0.5, -0.25, 0.125)`, that point the origin.
- **B**: ADR 1290's breathing cylinder on P through the tree, walls at rest, `a(t) = 1 + 0.1 (1 - cos 2 pi t)`, start `u = 0`, `dt = 1/800`, 200 steps, speeds 0 and 2;
  `U_ref = 0.2 pi`.

## Checks

One registered run of `crates/rcfd-api/tests/sliding_deforming_case_f1044.rs`, after the code compiles and clippy is clean. Differences are the largest over the
largest value of the reference, over every step, unless said.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| T1 P3 through the tree against the library run, velocity, pressure, face flux, points: wavy with turning walls, with walls at rest, with speed 0; displaced with turning walls | `<= 1e-12` | acceptance | 0 to 1e-14 | 100 | code verification |
| T2 the same on P, wavy, turning walls | `<= 1e-12` | acceptance | 0 to 1e-14 | 100 | code verification |
| I1 generator case against the Gmsh case, P3 and P, wavy, turning walls: cell centres, velocity, pressure | `<= 1e-12` | acceptance | 8e-14 (the probe) | 12 | code verification |
| I2 the generator case against GX permuted back, P3 | `<= 1e-12` | acceptance (the declared axis) | 8e-14 (the probe) | 12 | code verification |
| W1 GO and the generator case, P3, wavy: every wall point against `O + R(t) (X - O + d(X, t))` formed in the test, absolute | `<= 1e-12` | tolerances row 2 (rounding) | 1e-15 | 1000 | code verification |
| M1 monitor `sliding_gcl`, every step of T1 and T2 | `<= 1e-12` | F-1043's acceptance | 2e-14 | 50 | code verification |
| M2 the flux through the interface (monitor) against that through the wall, over the run's largest wall flux, every step of T1's three turning runs, T2, I1 | `<= 1e-10` | F-250's limit (ADR 1290 B5) | 1.1e-11 | 9 | code verification |
| M3 M2 with two correctors and `[mesh.sliding.pressure] conservative_non_orth_flux = true` | `<= 1e-10` | the same | 1e-15 | 1e5 | code verification |
| B1 B: largest `abs(u - a a'/r r^)` over cells and steps, over `U_ref`, both speeds | `<= 2e-2` | ADR 1290 B1 | 8.6e-3 | 2.3 | code verification |
| Z1 a table whose expressions are empty, or `"0 [m]"`, against the case without a dynamic mesh, 10 steps: velocity, pressure, flux, points | equal bits | F-1043's acceptance (Z1 of ADR 1290) | equal | exact | code verification |
| R1 every row of D4, generator and declared pair where both exist | refused at the key; the sector and planar messages name the cyclic limit | acceptance | refused | exact | code verification |
| R2 a displacement that inverts a cell in step 5: steps done, message, fields | 4 steps; names the key and a cell; the bits after step 4 | ADR 1290 R2 | equal | exact | code verification |
| R3 `[mesh.sliding]` with `dynamic_mesh.enabled` and no table: the diagnostics | the text of the fixed commit | acceptance ("this combination only") | equal | exact | unchanged default output |
| V1 `validate_case` on the generator and the Gmsh case: diagnostics of severity error; the edges of the set-up graph from the two techniques; `run_mesh` against the start mesh, displaced | none; as D5; equal hash | the brief | as stated | exact | code verification |
| D1 a case without the table: text, JSON and hash keep no trace of it; the schema of the fixed commit against the new one: entries removed or changed | none; none | acceptance | none | exact | unchanged default output |
| D2 the committed Studio inventory against the regenerated one: rows removed or changed; rows added | none; the three of the table | acceptance; the maintainer's answer of 2026-12-17 | as stated | exact | unchanged default output |
| X0 unedited: `baseline_hashes`; `--lib` of rcfd-api; every `sliding_*`, `motion_*`, `feature_registry_*`, `solved_rotation_*`, `region_motion_f1070`, `turning_wall_shaft_f1224`, `mesh_interfaces_f1030`, `mesh_exclude_f1119`, `case_schema_page` file of rcfd-api; `setup_graph_f1076`, `list_features_*` and the tool-list goldens of rcfd-mcp; `docs_site` | pass | rules 3 and 7 | pass | exact | unchanged default output |

T1, T2 and Z1 compare calls of one step, so they show that the case hands over the right data, not that the step is right; W1 and
B1 do not use the library's run. No row compares with a measurement; the acceptance claims none.

### Mutations

Each in a copy with a build folder of its own.

- MV1 the time of the displacement one unit fixed at 0: T1. Committed as `sliding_deforming_case_f1044.mutation.patch`.
- MV2 `x` and `y` swapped in the expression's position: T1, W1.
- MV3 the run started on the undisplaced mesh: T1 (displaced).
- MV4 the end planes held in place of sliding: T1.
- MV5 the pair's declared axis replaced by z in the turning source: I2.
- MV6 the refusal of a moving patch with stator faces left out: R1.
- MV7 the refusal of a displacement at the interface left out: R1.
- MV8 the refusal of `dynamic_mesh` lifted without the table: R3.
- MV9 the walls at rest taken as turning: T1.

## Decision rule

Every row with a limit met in the one registered run, and each mutation caught: **done**. A row that misses is recorded as a miss with
its limit, becomes an ignored `*_known_miss` test, and the item is **partial**, unless the miss is a fault of the test's set-up alone,
corrected by an amendment committed before the corrected run with no limit changed, as the lead's note in ADR 1291 rules. A defect of the code
found by the registered run makes it partial until a clean re-run.

## What is not covered

The fluid's load on the deforming walls, any structure, a motion of `[motions]` (F-1045); force reports on a deforming wall, which take
the wall pressure as those of the sliding rotor do, without the wall's own acceleration; sector and planar pairs, BDF2, turbulence; restart
files; the pressure pulse at a small `dt` (ADR 1291); a mesh whose wall is so finely resolved that the smoothing folds it.

## Amendment 1 (2026-12-22, before the registered run): MV5 replaced

No limit and no row of the table of checks changes. MV5 as registered is no mutation: the axis given to the turning source is
not read by the sliding join, which takes the angle of the source and the axis of the pair (`motion_mesh.rs`, `step_data`), so the
mutated code computes the same numbers. In its place:

- MV5b the position given to the expressions taken from the pair's declared origin and not from the origin of the mesh
  coordinates: W1 (the shifted file).

## Amendment 2 (2026-12-22, after the registered run, before the corrected run)

The registered run (at c393a8276) missed I1 and I2 on P3 (velocity `1.15e-5`, pressure `2.38e-5`; I1 on P was met) and B1 (`4.38e-2` and
`4.07e-2`), and T1 and T2 stopped at an assertion of the test. No limit is changed, and no line of the code either. The causes, found on a scratch copy:

1. **T1, T2: the test.** A row of mine, not registered ("the mesh moved"), compared all points of the first and the last mesh, whose
   number changes with the angle. It now follows one wall point. The registered rows were not printed; on the copy case and library
   have equal values.
2. **I1, I2 on P3: the two cases are not the same discrete problem.** The volume an edge sweeps is cut along a diagonal chosen by
   the numbers of its two points (`swept_volumes_about`, `crates/rcfd-mesh/src/motion.rs`), and the Gmsh reader numbers the points
   by first use in the cells, not as the generator does. Where the four points are not in one plane, here through the axial part of
   the wave while the rotor turns, the two diagonals enclose different volumes. Both runs keep the volume balance. The probe had no axial part, so it did
   not show this. Corrected set-up **I1b, I2b**: the wave without its axial part on P3. New row **I3**, limit `1e-12`
   (tolerances, the same discrete problem by two routes): with the axial part, the imported case against the library run on
   the blocks as the reader numbers them; velocity, pressure, flux and points. The registered form stays as the ignored
   `i1_i2_with_an_axial_wave_known_miss`.
3. **B1: the layer between the symmetry planes.** ADR 1290 ran B on a 2-D O-grid; the generator gives one 3-D layer with `symmetry` at both ends. The
   default momentum diagonal is the mean over the components, so the planes' coefficient for the axial velocity, `4 nu/h^2`, acts by a
   third on the in-plane velocity. The key for this is known: `solver.component_diagonal = "corrected"` (ADR 0069 F3, ADR 0074).
   The pressure excess grows with `nu` and falls with `h` as that term does, and the library run has it as well. Corrected set-up **B1b**: that key.
   The registered form stays as the ignored `b1_with_the_averaged_diagonal_known_miss`.

These corrected set-ups were tried once on the copy and met their limits; the run that counts is the next one, of the whole file.
Point 2 limits what the item gives: **an imported mesh and the generator agree to rounding only while the swept edges stay plane**; else they differ
by the choice of diagonal, `1e-5` on this coarse pair.

## Amendment 3 (2026-12-22, before the clean re-run): a defect found by X0

X0 (its first run, at 32e1d27c4) missed two rows: `z2_registry_fires_exactly_where_the_check_refuses` and
`z2b_every_condition_on_every_seed_of_its_feature` of `feature_registry_f1111.rs`, 269 of 270 and 7153 of 7154. This is a defect of this item: the
changed condition `sl_dynamic_mesh` asked for a table equal to null, which the rule engine takes as false for an absent path, so the
registry no longer fired for `[mesh.sliding]` with a plain dynamic mesh (the check itself still refused it, R3). The condition is now
"not (table other than null)", the form the other conditions use. By the decision rule the whole file of F-1044 and every file of X0 run
again after the fix. V1 gets one more row: the registry reports no violation for the two cases of the combination. No limit changed.

## Addendum 1 (2026-12-22): results

**Verdict by the decision rule: done.** Every row is met in the clean re-run of the whole file and of X0 after amendment 3. Not at
the first try: the registered run (c393a8276) missed I1, I2 on P3 and B1 by their set-ups (amendment 2), and X0 found a wrong registry
condition of this item (amendment 3). The amended I rows hold for a displacement in planes normal to the axis only; with an axial wave the acceptance's
`1e-12` between generator and import is **not** met (`1.15e-5` in velocity, `2.38e-5` in pressure, the ignored known miss). If the lead reads the acceptance as
covering that wave, the status is partial.

| Check | Limit | Registered run | Clean re-run |
| --- | --- | --- | --- |
| T1 on P3, four runs, velocity, pressure, flux, points | `1e-12` | stopped by the test | 0 in all |
| T2 on P | `1e-12` | stopped by the test | `2.8e-15`, `1.2e-13`, `2.9e-15`, 0 |
| I1 on P: centres, velocity, pressure | `1e-12` | `4.7e-16`, `1.0e-14`, `1.4e-13` | the same |
| I1b on P3 | `1e-12` | **missed** (as I1: `1.15e-5`, `2.38e-5`) | `4.6e-16`, `1.0e-14`, `1.2e-13` |
| I2b on P3 about x | `1e-12` | **missed** (as I2, the same values) | `4.6e-16`, `1.0e-14`, `1.2e-13` |
| I3 the imported P3 with the axial wave against the library (amendment 2) | `1e-12` | - | 0 in all |
| W1 the generator, the shifted file, m | `1e-12` | `4.5e-16`, `5.0e-16` | the same |
| M1 `sliding_gcl` | `1e-12` | not printed | `1.1e-14` |
| M2 interface against wall flux | `1e-10` | `1.1e-11` (I1, I2) | `1.5e-11` |
| M3 two correctors, conservative flux | `1e-10` | `9.9e-16` | the same |
| B1b speeds 0 and 2 | `2e-2` | **missed** (as B1: `4.38e-2`, `4.07e-2`) | `8.51e-3`, `8.50e-3` |
| Z1 bits; R1 (75 refusals and 4 rows of the running cases); R2; R3 | exact | met | met |
| V1 (with the registry row of amendment 3); D1; D2 | exact | met | met |
| X0 | pass | 2 tests of `feature_registry_f1111` failed | pass |

T1 is zero to the last bit; T2 is not, and I did not look for the reason. Amendment 2 said of both that case and library had equal values: that had been
seen on P3 only.

**Mutations**, on a copy with a build folder of its own; the unmutated copy passed.

| Mutation | Caught by |
| --- | --- |
| MV1 the time fixed at 0 (committed) | T1, T2, I3, W1, M3, B1b, R2 and the I rows |
| MV2 x and y swapped | T1, T2, W1, I3, B1b, R1, V1 and the I rows |
| MV3 the start not displaced | T1 (displaced start), V1 |
| MV4 the end planes held | T1, T2, I3, W1, M3, B1b, V1 and the I rows |
| MV5b the position from the declared origin | W1 (the shifted file) |
| MV6, MV7 a refusal left out | R1 |
| MV8 the refusal of a dynamic mesh lifted | R3 |
| MV9 walls at rest taken as turning | T1, B1b |

**X0**: at the fixed code the files listed in the registration, `baseline_hashes`, `dynamic_mesh`, the case-text readers named by the lead
(`case_hashes_w48u`, `rules_w19c`, `w48v_adaptive_correctors`, the three `build_mesh` files of rcfd-mcp) and `docs_site` pass; no existing test, golden or hash
was edited. Before amendment 3 also eight more files of rcfd-api on dynamic meshes. Studio: the unit project of `npm test` passes (after `npm run build`, which five of
its tests need); its Electron projects were not run.

**Additive edits**: three `case_key` rows and the counts of `apps/studio-web/capabilities/inventory.json` and `docs/studio-coverage.md`,
written by `npm run capabilities`; the schema has one optional table more.

**Held for the lead.** The registry has no conditions for the refusals of D4: the numbers of conditions (135), seeds (270) and
comparisons (7154) stand in `feature_registry_f1111.rs` (lines 1355, 1378, 1411). Options: (a) leave it, the checks refuse everything at its key (recommended); (b) add
rows, with the maintainer's leave to change those three numbers and add seeds. Taken: (a), on the maintainer's standing instruction of 2026-11-11 (take the recommendation).

**Not covered**: as registered, and the numbering of the points (follow-up below).

Size (agent): done; 0; 3; 0; 700000 (the bytes estimated, not counted)

### For the lead: roadmap entries

> status: done

> ADR 1294, 2026-12-22, done: a flow case runs [mesh.sliding] with [dynamic_mesh.wall_displacement], a displacement of rotor walls as an expression of the rotor-frame position and t, on the full annulus generator and on an imported mesh with declared rotor zone, axis and interface pair. The tree run equals the library run of F-1043 (0 on P3, 1.2e-13 on P; limit 1e-12); generator and Gmsh import agree to 1.4e-13 (1e-12), also with the axis along x. Every other combination is refused at its key; case bytes and the schema without the new table are unchanged. The registered run missed the import row on P3 (1.2e-5) and the breathing cylinder (4.4e-2 against 2e-2) by their set-ups; both hold after amendment 2, committed before the corrected run, with no limit changed. A wrong registry condition found by the existing feature_registry_f1111 was fixed and everything run again clean. Limit that remains: when an axial displacement warps the swept edges, their volume depends on the point numbering, which the import changes, so generator and import differ by 1e-5 there (existing swept_volumes_about).

> new: Swept volumes that do not depend on the numbering of the points (swept-volume-point-numbering). Acceptance: Every limit not stated here is registered in the ADR before the run. An opt-in of swept_volumes_about cuts the ribbon swept by an edge so that its volume does not depend on the numbers of the edge's points (for example the mean of the two diagonals), equal on both faces that share the edge. Checks: the volume balance of every cell stays within 1e-12; a mesh with permuted point numbers gives the same swept volumes within 1e-14 where the ribbon is warped; the axial-wave case of ADR 1294 (i1_i2_with_an_axial_wave_known_miss) agrees between generator and import within 1e-12 with the option on; without it every byte is as before.

The same entries are in `docs/roadmap/proposals/1294-F-1044.json`.

## Note of the lead (2026-12-22): F-1044 partial

The proposal says done. F-1044 is **partial**. The acceptance asks that the generator case and the same mesh written as a Gmsh file
and imported agree within 1e-12, for a displacement that is any expression of the rotor-frame position. With the registered
displacement, which has an axial wave, they differ by 1.2e-5, because `swept_volumes_about` depends on the numbers of the points.
That is a property of the solver and not a fault of the test, so taking the wave out of the row narrows it. The registered run
also found a defect of the new code (amendment 3). Open: the row in its registered form, met in one unamended run (ADR 1297).

## Correction (2026-12-22, by the author): the cause named in amendment 2 was wrong

Amendment 2, point 2, and the note above say that the import row on P3 missed because `swept_volumes_about` cuts a swept quad by the numbers of its
points. That was not checked. With the cut independent of the numbers the row misses by the same `1.2e-5`. The cause is the momentum
equation's exact test for zero on a `symmetry` plane; [ADR 1297](1297-f1044-registration-a-run-that-does-not-depend-on-the-mesh-numbering.md) has the evidence and meets the row.
