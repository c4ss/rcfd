# ADR 1163: F-312 registration: an overset component in the case tree, listed by the CLI and the tool surface, against the library loop bit for bit

Status: **REGISTERED 2026-12-16, written before any code of F-312 and before any run of its checks.** Before this text
nothing was built or run for F-312: the code of the base was read only. Results go in addenda at the end; nothing above
them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f312-overset-in-case-tree.md` ([the brief](briefs/f312-overset-in-case-tree.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f312-overset-in-case-tree`,
at the brief's commit 4e585de40 (`4e585de40eaba3e31b20f25f1bf06b3cb3b26c82`), the base B of every comparison below.
Scratch folder `E:/projects/cfd/w49i-work/f312-overset-in-case-tree-scratch`.

Size (agent): done; 0; 0; 1; 260000

## The item

F-312 (deps F-134), from [ADR 0219](0219-f134-registration-overset-coupling-of-a-moving-component-mesh.md) question 1,
recommendation (a) taken. Its acceptance, read from `docs/roadmap.json` by a script, unchanged:

> A case with an overset component runs from a case file; the CLI and the tool surface list it; a registered check reproduces the library result bit for bit.

Clauses (this work is the whole item):

- **c1** a case file with an overset component runs: `rcfd run <case file>` exits 0 and its results are those of the
  same text run in process;
- **c2** the CLI lists it: `rcfd schema` prints the table and its keys; the tool surface lists it: the MCP tool
  `list_features` (the catalogue of ADR 0989, built from the feature registry of ADR 0947) holds an entry `overset`;
- **c3** a registered check reproduces the library result bit for bit: the tree's run of a case equals, bit for bit, the
  library's overset loop (`rcfd_fv::overset::OversetSolver`, ADR 0219) driven by library calls written in the test.

## What was read

`AGENTS.md`, the rules (version 6) and the brief, each in full, before any other work. The F-312, F-134, F-304 and F-711
entries of `docs/roadmap.json` (by a script). [ADR 0219](0219-f134-registration-overset-coupling-of-a-moving-component-mesh.md)
in full, with its question 1. [ADR 0637](0637-f303-registration-sliding-interface-in-the-case-tree.md) (F-303, the
pattern of an optional mesh table in the tree) lines 1 to 380. Code: `crates/rcfd-fv/src/overset.rs` lines 1 to 200
and 849 to 1260 (`OversetSolver`, `refusal`, `new`, `prepare`, `step`, `advance_mesh`); the public items of
`crates/rcfd-mesh/src/overset.rs` and its `compose`; `rcfd_mesh::gen::cylinder_ogrid` and `box_2d_graded`;
`rcfd_mesh::motion::Pose`; `crates/rcfd-fv/tests/overset_f134.rs` lines 1 to 200 (the library set-ups); the whole of
`crates/rcfd-api/src/sim/sliding.rs`; of `crates/rcfd-api/src/sim.rs` the module heads, `Simulation::new`, the
transient settings (lines 2180 to 2260), the transient step's mesh arms (lines 4400 to 4530), `into_cosim_flow`, the
accessors near line 3040; `sim/restart.rs` lines 85 to 105; `dynmesh::check`'s head; `feature_catalogue.rs` lines 1 to
80; `features.rs` (registry, `schema_problems`, `coverage_problems`, `reference_problems`); the registry JSON's
`sliding` and `dynamic_mesh` entries; `crates/rcfd-mcp/tests/list_features_f1026.rs` (L2, L3, L5, L6); the loops of the
registry tests F-1108 to F-1140; `rules_w19c.rs` E2; `crates/rcfd-cli/src/main.rs` (dispatch, `schema`, `cases`,
`call`); `crates/rcfd-cli/tests/sliding_case_f303.rs`; the Studio inventory's head and its `mesh.adapt` rows and
`apps/studio-web/scripts/write-capabilities.mjs`; `.github/workflows/gate.yml` lines 1 to 150; a recent registration
(ADR 1133) for the form. Bytes read: about 260 000. No published source is needed: the method is ADR 0219's (derived
there from first principles); this work is wiring, checked against the library's own loop.

What the code read shows, before any code:

1. **The library** (ADR 0219 S1, S2 and the follow-ups F-314 to F-503): `compose(background, component, prefix)`,
   `OversetSpec { outer_patches, hole }`, `Overset::new`, `OversetCoupling { overset, pose }`, `OversetSolver::new(geom,
   u, p, settings, MassMode, Some(coupling))` (it interpolates the fringe cells of `u` and `p` and builds the flux), and
   `OversetSolver::step(dt, pose, walls)` (move the component to `pose`, the follow conditions of `walls`, the kinds and
   stencils, one PISO step). `new` refuses (`Err`) a time scheme other than implicit Euler, `n_outer != 1`,
   non-orthogonal correctors, convection other than upwind, central or blended, `amg_pressure`, the component diagonal,
   the lag check, the adaptive correctors, the consistent correctors and periodic patches, among others (`refusal`).
2. **The tree** sets `amg_pressure = geom.n_cells() > 2000` on every transient solver (`sim.rs`, transient settings), an
   internal choice, not a case key; the overset path refuses it. The library's own pressure solve of a system with fringe
   or hole rows is GMRES with one AMG cycle (ADR 0219 amendment 1), whatever `amg_pressure` says.
3. **The pattern** of F-303 (ADR 0637 D1 to D6): an optional table under `mesh` (absent from the data of every case
   that does not write it, so the settings hash, `to_toml` and the mesh of every existing input are unchanged and no
   hash table or golden is edited, ADR 0637 read 5); `Simulation::new` branches on `present`; a struct field `None`
   otherwise; a guarded arm of the transient step; `transient_restartable` and `into_cosim_flow` gain a false term;
   static checks through `dynmesh::check`.
4. **`cylinder_ogrid(n_theta, n_r, r_in, r_out, grading, depth)`**: an O-grid about the z axis, `z` in `[0, depth]`,
   patches `cylinder` (wall), `farfield` (generic), `frontAndBack` (empty). **`box_2d(nx, ny, lx, ly, ..)`**: `[0, lx] x
   [0, ly]`, `z` in `[0, lx / nx]`, patches `xmin`, `xmax`, `ymin`, `ymax` (walls), `frontAndBack` (empty). A component
   of depth `lx / nx` therefore spans the background's `z` exactly.
5. **The tool surface.** `list_features` lists the registry features that have an attachment or a mesh need of
   `feature_catalogue::MESH_NEEDS`; its entry carries the switch, the validation status and items, and the mesh needs.
   The registry's `coverage_problems` already covers `mesh.overset` (`mesh` is a not-feature). The registry tests check
   the schema paths, the roadmap ids and every `checked_by` function reference.
6. **The Studio inventory** (`apps/studio-web/capabilities/inventory.json`) lists every leaf case key of the schema;
   new keys add rows (checked by the Studio's `npm test`, not by the gate).

## Design (additive)

**D1. The table `[mesh.overset]`** (optional, in the `mesh` object beside `adapt` and `sliding`), ADR 0219 Q1 (a). One
component: the O-grid `cylinder_ogrid(n_theta, n_r, r_in, r_out, grading, lx / nx)` about a circular cylinder, centred
at the origin of its reference frame, its patches prefixed `c_` (`c_cylinder`, `c_farfield`, `c_frontAndBack`), the
outer patch `c_farfield`. Keys (defaults in brackets): `n_theta` [64] and `n_r` [16] (integers, `n_theta >= 3`, `n_r
>= 2`); `r_in` [0.5] and `r_out` [1.0] (m); `grading` [1] (the ratio of the last to the first radial cell; 1 =
uniform, `Grading::Uniform`; otherwise `Grading::Expansion(grading)`); `hole_radius` [0.75] (m; a background cell whose
centre, mapped into the reference frame, lies within this distance of the axis is a hole; `r_in < hole_radius <
r_out`); the motion: `centre` [0, 0, 0] (m, the position of the component's axis at `t = 0`), `velocity` [0, 0, 0] (m/s,
a constant translation) and `angular_velocity` [0] (rad/s, about +z through the component's axis). The pose at time `t`
is `Pose { origin: [0, 0, 0], axis: [0, 0, 1], angle: angular_velocity t, translation: centre + velocity t }` (the
components of the translation computed as `centre[i] + velocity[i] * t`). Absent table: no change anywhere.

**D2. The mesh.** The background is `build_mesh(case)` (only `mesh.generator = "box_2d"`, not periodic, D5); the
component as D1; the composite `compose(background, component, "c_")`; `Overset::new(composite, OversetSpec {
outer_patches: ["c_farfield"], hole: |x| x[0]^2 + x[1]^2 < hole_radius^2 })`. The run's geometry at `t = 0` is the
composite moved to the pose at 0 (`rcfd_mesh::motion::moved_mesh` of `points_at`).

**D3. The fields and the solver.** `Simulation::from_geometry(case, geometry at t = 0)` builds the fields, conditions
and settings as for any case (the boundaries need entries for `c_cylinder` and `c_farfield`). The overset solver is
`OversetSolver::new(geom, u.clone(), p.clone(), settings', MassMode::Conservative, Some(OversetCoupling { overset, pose
at 0 }))`, with `settings'` the tree solver's settings with `amg_pressure = false` (read 2); the tree solver's own
settings are set the same, and it is never stepped. A refusal of `new` is a located diagnostic at `mesh.overset`.

**D4. The step.** In the transient step's mesh match, a new arm guarded by the overset run (before the sliding arm):
`ov.step(dt, pose(ov.time + dt), walls)`, then the tree solver takes the overset solver's state (`geom`, `u`, `p`,
`phi` by clone, `time`) and a `StepInfo` (step, time, dt, Courant, continuity, pressure iterations of the overset step;
the residuals 0) is pushed to its history; `self.geom` follows. Monitors after each step (new names, only with the
table): `overset_holes`, `overset_fringes` (background and component), `overset_changed` (cells whose kind changed),
`overset_delta` (the offset of ADR 0219 M7), `overset_unconverged` (linear solves that did not converge). A failed step
stops the run with `[mesh.overset] step n (t = ..): <the library's message>` (as the sliding arm).

**D5. Refusals.** Static (`rcfd validate`, through `dynmesh::check`): a mesh file, a generator other than `box_2d`,
`periodic_x` or `periodic_y`, `solver.algorithm` other than `piso`, `solver.time_scheme` other than `euler`,
`dynamic_mesh.enabled`, the fractional step, `[mesh.sliding]` or `[mesh.adapt]` with the table, `hole_radius` outside
`(r_in, r_out)`, `n_theta < 3`, `n_r < 2`. At `Simulation::new`: the models the sliding path refuses (the same list,
shared by one helper extracted from `sim/sliding.rs` with no change of its behaviour: energy, turbulence, scalars,
chemistry, rheology, sources, zone sources, lumped components, radiation, conjugate heat transfer, the electric
potential, phase change, particles, a mixing plane, expression or user-function boundary values, Marangoni walls, user
functions, a body force, catalogue conditions, adaptive time steps, the adaptive corrector count); on a component patch
other than `c_farfield` and `c_frontAndBack` a velocity other than `fixed` with value 0 (such a patch is a wall that
moves with the component: its velocity and pressure gradient come from the library's follow conditions every step);
the library's refusals of D3. Restart files are refused (`transient_restartable` false with the table) and a
co-simulation participant with it (`into_cosim_flow`).

**D6. The listing.** `rcfd schema` prints the schema, so the table and its keys are in it with no CLI change. The
feature registry (`crates/rcfd-api/rules/feature_registry.json`) gains the feature `overset` (case flow, group F-312,
switch `mesh.overset` off when absent, settings table `mesh.overset`, `checked_by` `sim/overset.rs::check`, no
condition, validation partial with items F-134 and F-312); `feature_catalogue::MESH_NEEDS` gains its mesh need (a
`box_2d` background, not periodic, that holds the component at every step; the component generated by the table; a
mesh file refused), so `list_features` lists it.

**D7. What a case without the table runs.** `Simulation::new` reaches the new module only through `present` (the data
holds `/mesh/overset`); the new struct field is `None`; the new step arm is guarded by it; the extracted helper returns
the same list in the same order; `transient_restartable` and `into_cosim_flow` gain a term that is false. So every
existing input runs the same operations; the schema gains an optional table only.

Open choices taken on the maintainer's standing instruction of 2026-11-11 (take the recommendation): the place of the
keys (ADR 0219 Q1 (a), beside `[mesh.sliding]`); one component of one shape, an O-grid about a circular cylinder (the
component of ADR 0219's acceptance), on a `box_2d` background; the hole by a radius (ADR 0219 Q3 (a), the user
function); a prescribed constant translation and rotation (ADR 0219 M10 used a prescribed pose); the conservative mass
mode (ADR 0219 Q4 (a)); `amg_pressure` off on the overset path (read 2; it is not a key).

## Set-ups

**OV** (the case of every check): `[mesh] generator = "box_2d"`, `nx = 80`, `ny = 40`, `lx = 4.0`, `ly = 2.0` (cells of
0.05, depth 0.05; 3200 cells); `[mesh.overset] n_theta = 48`, `n_r = 14`, `r_in = 0.25`, `r_out = 0.6`, `hole_radius =
0.4`, `centre = [1.5, 1.0, 0.0]`, `velocity = [0.5, 0.0, 0.0]`, `angular_velocity = 1.0` (672 component cells, radial
cells of 0.025). `[physics] nu = 0.01`; `[initial] velocity = [1.0, 0.0, 0.0]`; boundaries `xmin`, `ymin`, `ymax`
velocity `fixed` `[1.0, 0.0, 0.0]`; `xmax` velocity `zero_gradient`, pressure `fixed` 0; `c_cylinder` velocity `fixed`
(0, a wall moving with the component); `c_farfield` velocity `zero_gradient`. `[solver] algorithm = "piso"`, `convection
= "central"`, `momentum_rel_tol = 1e-12`, `pressure_rel_tol = 1e-12`, `pressure_abs_tol = 1e-15`, `momentum_max_iter =
3000`, `pressure_max_iter = 3000` (ADR 0219 PS), `dt = 0.005`, `end_time = 1.0`; 20 steps (the component moves 0.05,
one background cell, and turns 0.1 rad).

Arithmetic (by hand, disclosed): the background fringe cells lie within about `0.4 + 0.05 sqrt(2) = 0.47` of the axis;
their donors (component cells of radial index up to 8, centres up to 0.4625) are calculated; the component fringe ring
(centres at 0.5875) has background donors whose centres lie at least 0.55 from the axis, beyond the background fringe
band. Courant number about `2 U dt / 0.025 = 0.4` at most on the component.

**LIB** (the library loop of c3, written in the test): the background `rcfd_mesh::gen::box_2d(80, 40, 4.0, 2.0, false,
false)`, the component `cylinder_ogrid(48, 14, 0.25, 0.6, Grading::Uniform, 4.0 / 80.0)`, `compose(.., "c_")`,
`OversetSpec { ["c_farfield"], |x| x[0] * x[0] + x[1] * x[1] < 0.4 * 0.4 }`, the pose of D1 written in the test, the
geometry at pose 0 by `moved_mesh`; the starting fields and settings are those of the tree's unstepped solver of OV
(`Simulation::pimple_solver`: `u`, `p` with their conditions, `settings`), as ADR 0637's NAL took them;
`OversetSolver::new(.., MassMode::Conservative, ..)`; 20 times `step(0.005, pose(time + 0.005), ["c_cylinder"])`.

**LIBN** (negative control): LIB with the pose's angle 0 (no rotation).

**CL** (the CLI): OV written to a temporary case file with `end_time = 0.1` (20 steps) and the reports `ux_mean`,
`uy_mean` (`volume_average` of `ux`, `uy`), run by `rcfd run <case> --out <dir> --quiet`; the same text in process.

## Checks (rule 14)

New test files: `crates/rcfd-api/tests/overset_case_f312.rs` (K, L, N, M, X, E), `crates/rcfd-cli/tests/overset_case_f312.rs`
(C, S), `crates/rcfd-mcp/tests/overset_features_f312.rs` (T). Each prints its numbers and asserts its rows.

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| C1 | c1 | `c1_overset_case_file_through_the_binary_equals_the_in_process_run`: CL through `rcfd run`: the exit code; the last `ux_mean`, `uy_mean` and `overset_delta` of its `monitors.csv` against the in-process run of the same text; the last `overset_holes` | exit 0; relative difference `<= 1e-12` each; holes `>= 1` | ADR 0637 C1 (as ADR 0257 X3) | 0 (same code) | exact | code verification |
| C2 | c1 | `c2_validate_locates_the_refused_generator`: `rcfd validate` of CL with `generator = "box_3d"` | exit 3, stderr names `mesh.overset` | ADR 0637 C2 | as stated | exact | code verification |
| S1 | c2 | `s1_rcfd_schema_lists_the_overset_table`: `rcfd schema` exits 0; its JSON has `properties.mesh.properties.overset` with exactly the nine keys of D1, each with its D1 default | as stated | F-312 acceptance ("the CLI lists it") | as stated | exact | code verification |
| T1 | c2 | `t1_list_features_lists_overset`: the MCP server's `list_features` (`{"case": "flow"}`, every page): one entry `overset`, `case_path` `mesh.overset`, switch off `absent`, validation `{partial, [F-134, F-312]}`, a mesh need naming `box_2d` checked by `sim/overset.rs::check` | as stated | F-312 acceptance ("the tool surface list it") | as stated | exact | code verification |
| L1 | c3 | `l1_the_tree_run_equals_the_library_loop_bit_for_bit`: OV in process (20 `Simulation::step`) against LIB: the bits (`f64::to_bits`) of every `u`, `p`, `phi`, the time and every point of the moved composite after 20 steps; the bits of `delta` of every step (the monitor `overset_delta` against the library's history) | equal, every value | F-312 acceptance ("bit for bit") | equal | exact | code verification |
| N1 | c3 (control) | in L1's test: LIBN against the tree: `max abs(u_tree - u_libn) / 1 m/s` | `>= 1e-6` | rule 16; the form of ADR 0219 N2 | `1e-2` (a wall turning at 0.25 m/s against one at rest) | `1e4` | code verification |
| K0 | c1 | `k0_keys_defaults_and_the_composite`: a case without the table has no `/mesh/overset` in its data and no `overset` in `to_toml`; the table written empty reads the D1 defaults; an unknown key in it is a located parse error; OV's simulation mesh has 3200 + 672 cells and the patches `c_cylinder`, `c_farfield`, `c_frontAndBack` after the background's | as stated | ADR 0637 K0; D1, D2 | as stated | exact | unchanged default output |
| M1 | c1 | `m1_mass_of_every_step`: OV, every step: the tree's `continuity`; `abs(Q_xmin + Q_xmax + Q_ymin + Q_ymax) / (U ly dz)` from the tree solver's `phi` (`U = 1`, `dz = 0.05`) | `<= 1e-9` each | ADR 0219 A1a, A1b | `1e-15`, `1e-14` (ADR 0219: `8.1e-17`, `7.5e-15`) | `1e5` | solution verification |
| X1 | c1 (set-up) | in M1's test: every step `overset_holes >= 1`, `overset_fringes >= 49` (48 component and at least one background fringe cell); the sum of `overset_changed` over the 20 steps; `overset_unconverged` 0 every step | as stated; sum `>= 1` | D1 (the component moves one background cell) | sum about 20 | 20 | code verification |
| E1 | - | `e1_refusals`: `Simulation::new` of OV with, one at a time, `time_scheme = "bdf2"`; `generator = "box_3d"`; `periodic_x = true`; `turbulence.model = "k_epsilon"`; `hole_radius = 0.7`; `[boundaries.c_cylinder] velocity = "moving_wall"`; `[mesh.sliding]` written | `Err` each, a diagnostic at `solver.time_scheme`, `mesh.generator`, `mesh.periodic_x`, `turbulence.model`, `mesh.overset.hole_radius`, `boundaries.c_cylinder.velocity`, `mesh.sliding` | D5 | as stated | exact | code verification |
| E2 | - | in E1's test: OV's `supports_restart()` | false | D5 | false | exact | code verification |
| D1 | - | `cargo test -p rcfd-api --release --test baseline_hashes` (shared files `sim.rs`, `sim/sliding.rs`, `dynmesh.rs`, `sim/restart.rs`) | pass, unedited | rule 3 | pass | exact | unchanged default output |
| D2 | - | the existing suites, unedited, in the registered gate run (below), among them `sliding_case_f303`, `sliding_sector_case_f711`, `sliding_planar_case_f729`, `feature_registry_f1108` to `_f1140`, `list_features_f1026`, `rules_w19c`, `case_hashes_w48u`, `overset_f134` | no test failed that did not fail in the base run | rules 2, 3; the brief | pass | exact | unchanged default output |
| I1 | c2 | the Studio inventory, scratch `inventory_check.mjs` (`readEngine` of `apps/studio-web/tests/support/capabilities.ts` on the release binaries of the head) against the committed `inventory.json` | live = committed plus exactly the nine rows `case:mesh.overset.<key>` of D1, nothing removed or changed | the brief | as stated | exact | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case. No row needs an ignored test or a
timing. Locally (rule 7, the brief): `cargo check`, `cargo fmt -p` and `cargo clippy -p <crate> --all-targets -- -D
warnings` of `rcfd-api`, `rcfd-cli`, `rcfd-mcp`; the three new test files; `baseline_hashes` (D1); the mutations; the
`--lib` tests of `rcfd-api`; I1; `python scripts/roadmap_proposals.py check`; `python scripts/process_report.py
--check`; release, `CARGO_BUILD_JOBS=2`, my own `CARGO_TARGET_DIR` in the scratch folder, one at a time.

**The registered run** is one full gate on GitHub, on the final head, made once: `git push origin
HEAD:refs/heads/gate/f312-overset-in-case-tree`, `gh workflow run gate.yml --ref gate/f312-overset-in-case-tree -f
os=windows-latest -f shards=4`, read with its jobs, `gate-*` artifacts and logs, and the branch deleted from origin
after. **Base:** run 49811001639 (`gate/gate-red-four-test-fixes` at 0c0f3f895, an ancestor of B, Windows, four shards,
completed 2026-12-16 before the brief, every job green: no failed test), the run the brief's decision of 2026-12-16
names; the task text of the brief names 49646095945 (main at c7260ba40, three of four shards failed in the tests), older
and red, and is listed beside it for information only. **Rule:** the run is met when every test this work added (C1, C2,
S1, T1, L1, K0, M1, E1) is in its test log as ok and its set of failed tests holds no test that is not failed in the base
run 49811001639; a failed test outside the base's is this work's miss until shown otherwise, with the evidence.

### Negative controls and mutations (rule 16)

Controls: N1 (LIBN); C2 and E1 (refused cases); K0's case without the table. Mutations, each applied alone to a
`git archive` copy of the code commit in the scratch folder by an exact text replacement whose text occurs once, the
named test run once in release in its own target folder; each must fail:

| Id | Mutation | Must be caught by |
|---|---|---|
| MU1 | the tree's pose drops the rotation (angle 0) | L1 |
| MU2 | the tree passes no moving wall to `step` | L1 |
| MU3 | the tree solver does not take the overset solver's `phi` | L1 |
| MU4 | the hole uses `r_in` in place of `hole_radius` | L1 |
| MU5 | the registry's `overset` switch path is `mesh.oversetx` | T1 |

MU1 is committed as `crates/rcfd-api/tests/overset_case_f312.mutation.patch` (made with `git diff`), first line `#
expect-fail: cargo test -p rcfd-api --release --target-dir target/mutation --test overset_case_f312
l1_the_tree_run_equals_the_library_loop_bit_for_bit`.

## Decision rule

**done** for F-312 if C1, C2, S1, T1, L1, K0, M1, E1, E2, D1 and I1 are met in their runs with no amendment, X1 and N1
hold, the registered gate run is met by its rule (D2), every mutation is caught, and no golden, hash table or
`baseline_hashes.rs` is edited (the Studio inventory's additive rows wait for the maintainer, I1); **partial** otherwise,
naming the check that missed or was not run. **todo** if no case with the table runs. A missed limit is recorded with its
number (rule 2).

## Not covered

A component from a mesh file or of another shape; more than one component; a background other than `box_2d` (no other
2-D generator, no 3-D mesh, no mesh file); a moving background; a motion other than a constant translation and rotation
about +z (no 6-DOF, no motion table); hole cutting from the component's wall geometry (ADR 0219 Q3 (b)); the library's
opt-ins as keys (outer iterations, BDF2, quadratic or continuous donor interpolation, the prescribed fringe flux, the
geometry corrections); the interpolated mass mode; turbulence and the other models of D5; restart; parallel runs; the
mesh preview, case facts and refine tools (they show the background mesh of `build_mesh`); a Studio view of the
component. The case-schema page gets a section (prose only).

## Open questions for the maintainer

- **Q1. The Studio inventory (additive).** The nine keys add nine rows `case:mesh.overset.<key>` to
  `apps/studio-web/capabilities/inventory.json` (and its counts); the brief leaves that edit to the maintainer's word at
  the merge. (a) re-record it at the merge (`npm run capabilities`), as an additive edit; (b) leave the Studio's
  `npm test` red until a Studio item takes the keys. Recommendation (a).

## Amendment 1 (2026-12-16, written after the registered run of E1 and before the corrected run)

**What came out.** The one run of `e1_refusals` (release, scratch target, 2026-12-16) panicked at its first variant,
`time_scheme = "bdf2"`, inside the test's helper `case()` (line 88), before `Simulation::new` was called:
`Case::parse_toml` itself returned `Err([Diagnostic { path: "solver.time_scheme", line: Some(49), message:
"solver.time_scheme = \"bdf2\" is not available with [mesh.overset] ... ADR 1163 ..." }])`. The refusal is the one D5
asks for, at the registered path, with its line; it comes one step earlier than the test expected, because
`Case::parse_toml` runs `dynmesh::check`, which runs this work's static `overset_check`. The other six variants and E2
were not reached. E1 and E2 are recorded as **missed in their registered run** (a defective set-up, rule 2); the
decision rule's "with no amendment" then makes this registration **partial** whatever the corrected run gives.

**Correction (set-up only, limits unchanged).** `e1_refusals` stays in the file as an ignored record, its body
unchanged, with the reason `"ADR 1163 amendment 1: defective set-up record, refused at Case::parse_toml"`. A new test
`e1_refusals_amended` in the same file runs the same seven variants and counts a variant as refused when either
`Case::parse_toml` or, if that succeeds, `Simulation::new` returns `Err` with a diagnostic at the same registered path;
it prints for each variant which step refused it. E2 as registered, in the same test. Limits of E1 and E2 as in the
table: seven of seven at their paths, `supports_restart()` false. The corrected test is run once. The gate rule's E1 is
`e1_refusals_amended`; the ignored record is not counted as an added test that must be ok.

## Addendum 1: results (2026-12-16)

Every local run below was made once, in release, `CARGO_BUILD_JOBS=2`, the target folder in the scratch folder, on the
code of 75e334a08 (E1 corrected: c1db9accb). The registered gate run (D2) is reported in a further addendum.

| Check | Limit | Measured | Met |
|---|---|---|---|
| C1 | relative difference `<= 1e-12`; holes `>= 1` | `rcfd run` exit 0; ux_mean, uy_mean, overset_delta of step 20 equal (relative difference 0, 0, 0); last holes 208 | met |
| C2 | exit 3, a located diagnostic at `mesh.generator` | exit 3, `bad.toml: line 4: mesh.generator: ...` | met |
| S1 | `rcfd schema` lists the nine keys with the D1 defaults | nine keys listed; defaults not as registered: none | met |
| T1 | the `overset` entry of `list_features`, five properties | 5 of 5 (21 flow entries) | met |
| L1 | values whose bits differ 0 each | u 0, p 0, phi 0, time 0, points 0, delta of the 20 steps 0 (3872 cells, 15656 faces) | met |
| N1 | `max |u_tree - u_libn| >= 1e-6` | 3.7531e-1 | holds |
| K0 | five statements | 5 of 5 (3200 + 672 = 3872 cells; component patches after the background's) | met |
| M1 | `<= 1e-9` each | largest continuity 4.8792e-14; largest domain balance 1.1241e-14 | met |
| X1 | holes `>= 1`, fringes `>= 49`, sum changed `>= 1`, unconverged 0 | holes 196..208, fringes 94..96, sum of changes 68, unconverged 0 | holds |
| E1 (registered) | seven refusals at their paths | **missed** (set-up defect, amendment 1): the test panicked at its first variant inside `Case::parse_toml`, which refused it at `solver.time_scheme`, line 49 | missed |
| E2 (registered) | `supports_restart()` false | not reached in the registered run | missed |
| E1 (`e1_refusals_amended`) | as registered | 7 of 7 at their paths: six refused by `Case::parse_toml`, `moving_wall` on `c_cylinder` by `Simulation::new`; `k_epsilon` is refused at `turbulence.model` by the existing check that piso takes no k-epsilon, before this work's own refusal | met |
| E2 (amended test) | false | false | met |
| D1 | `baseline_hashes` passes, unedited | 3 passed, 1 ignored (the existing ignored record) | met |
| I1 | live = committed plus exactly the nine rows | case_key 961 to 970, total 1397 to 1406, the nine `case:mesh.overset.*` rows added, 0 removed or changed | met |

**Mutations** (a `git archive` copy of c1db9accb, each applied alone, its one test run once): MU1 caught by L1 (u 7744,
p 3680, phi 7712, points 2880, delta 20 values differ); MU2 by L1 (u 7328, p 3680, phi 7328, delta 20); MU3 by L1 (phi
7712); MU4 by L1 (u 7584, p 3802, phi 7524, delta 20); MU5 by T1 (`case_path mesh.overset` not as stated). Five of five
caught. MU1 is committed as `crates/rcfd-api/tests/overset_case_f312.mutation.patch`.

**Rule 7.** `cargo test -p rcfd-api --release --lib`: 161 passed, 5 ignored. fmt: `rustfmt --edition 2021 --check` on the
files of `rcfd-api` touched (`cargo fmt -p rcfd-api` fails on this machine with os error 206, a command line too long)
and `cargo fmt -p rcfd-cli --check`, `cargo fmt -p rcfd-mcp --check`: clean. `cargo clippy -p rcfd-api -p rcfd-cli -p
rcfd-mcp --release --all-targets -- -D warnings`: clean after 75e334a08 (a negated comparison in the grading check).

**Deviations.** E1's set-up (amendment 1). S1 reads `centre` and `velocity` as an array of numbers with no default,
because the JSON schema of `rcfd schema` writes no default for a list; that reading was set in the test before its run.
The first try of the mutation script failed in Python before any mutation was applied (`write_text` takes no
`newline` here); its driver was stopped, no test of it counted, and the corrected script ran each mutation once.

**Not run locally:** the existing suites (D2, in the gate), `docs_site` (in the gate), the Studio's `npm test` (the
Studio is not touched; its inventory check waits for Q1).

**Shared files and public signatures.** `crates/rcfd-api/src/sim.rs` (a module, a field, a branch in `Simulation::new`,
a step arm, a term of `into_cosim_flow`), `sim/sliding.rs` (the list of refused models moved into `pub(crate) fn
models_on`, a pure refactor), `sim/restart.rs` (one term), `dynmesh.rs` (one line), `schema.rs` (one field),
`feature_catalogue.rs`, `rules/feature_registry.json`, `docs/case-schema.md` (a section). New public item:
`rcfd_api::sim::has_mesh_overset`.

**Size (actual):** partial; 0; 0; 1; about 300000.

**Decision.** Partial by the registered rule: E1 and E2 were met only after amendment 1. Every other local check is met
and every mutation is caught; the gate run is still to be read.

### For the lead: roadmap entries

> status: partial

> note: ADR 1163, 2026-12-16, partial: the table [mesh.overset] runs a moving cylinder O-grid component on a box_2d background from a case file (rcfd run equals the in-process run, relative difference 0), rcfd schema and list_features list it, and the tree's 20 steps equal the library loop bit for bit (0 differing values in u, p, phi, points, delta); E1 met only after amendment 1, a set-up defect.

> gap: Missing after ADR 1163: the refusal check E1 was met only after amendment 1 (the refusals come at Case::parse_toml, not at Simulation::new), so the registered rule gives partial; the Studio inventory's nine rows case:mesh.overset.* wait for the maintainer's word (ADR 1163 Q1). The case keys take one cylinder O-grid component on a box_2d background, laminar piso with euler, no restart.

The same entries are in `docs/roadmap/proposals/1163-F-312.json`. Q1 above stays open for the maintainer.

## Addendum 2: the registered gate run (2026-12-16)

Run 49902494103, `gate.yml` on `gate/f312-overset-in-case-tree` at 03ba07ccf, windows-latest, four shards, made once:
conclusion success. The shards ran 1730, 1733, 1736 and 1736 of 6935 tests, each "tests finished ..., 0 failed"; the
doc-tests of shard 1 exited 0. Failed set: empty; base 49811001639: empty; no failed test outside the base's. This
work's tests in the log, each ok: `overset_case_f312::c1_overset_case_file_through_the_binary_equals_the_in_process_run`,
`::c2_validate_locates_the_refused_generator`, `::s1_rcfd_schema_lists_the_overset_table`,
`overset_features_f312::t1_list_features_lists_overset`, `overset_case_f312::l1_the_tree_run_equals_the_library_loop_bit_for_bit`,
`::k0_keys_defaults_and_the_composite`, `::m1_mass_of_every_step`, `::e1_refusals_amended`. D2 is met. The gate branch
was deleted from origin after the run was read.

**Decision** (unchanged): partial by the registered rule, because E1 and E2 were met only after amendment 1; every other
check is met, the gate run is met and every mutation is caught.

## Amendment 2 (2026-12-16, written after the registered gate run and before the inventory is re-recorded)

The maintainer's words of 2026-12-16, passed on by the lead, verbatim: "yes, the inventory rows cover F-1199 and F-312
too". They answer Q1 with option (a) for this work's nine rows. Since the brief left that edit to the maintainer's
word, this work now re-records `apps/studio-web/capabilities/inventory.json` and `docs/studio-coverage.md`. It merges
origin/main (2efb73569) first, then runs `npm run capabilities` in `apps/studio-web` with `RCFD_BIN` pinned to this
merged branch's release binaries. Both files go in a commit of their own. **Check I2:** the regenerated inventory equals
main's at 2efb73569 plus exactly the nine rows `case:mesh.overset.{angular_velocity, centre, grading, hole_radius, n_r,
n_theta, r_in, r_out, velocity}` of I1, with nothing removed or changed (source: I1 and the lead's instruction of that
day). Any other difference stops the work and is reported. After that commit, locally and unedited: this work's three
test files, `mesh_interfaces_f1030`, `sliding_named_interface_f1031`, `case_schema_page`, `case_hashes_w48u` and
`baseline_hashes` pass. No further hosted gate is run. F-1199's two rows are not part of this branch; the lead
reconciles the union at that merge.

## Addendum 3: results of amendment 2 (2026-12-17)

origin/main 2efb73569 was merged at 41a874e13 with no conflict. The inventory was re-recorded at 3f9ffeba9 by `npm run
capabilities` with `RCFD_BIN` pinned to the merged branch's release `rcfd.exe`. **I2 met:** against main's inventory,
9 rows were added (the nine `case:mesh.overset.*` rows of I1, types as there), 0 removed and 0 changed. The only other
difference is `counts` (case_key 967 to 976, total 1403 to 1412); `docs/studio-coverage.md` changes only in those
counts and in `mesh` going from 121 to 130. Locally on that head, release, unedited, each run once: `overset_case_f312` (rcfd-api) 4
passed, 1 ignored (the record of amendment 1); `mesh_interfaces_f1030` 10 passed, 1 ignored; `sliding_named_interface_f1031`
8 passed, 2 ignored; `case_schema_page` 2 passed; `case_hashes_w48u` 1 passed; `baseline_hashes` 3 passed, 1 ignored;
`overset_case_f312` (rcfd-cli) 3 passed; `overset_features_f312` 1 passed. Q1 is answered (option (a)). The decision
stays **partial** (amendment 1). The gap of Addendum 1 is replaced by this one:

> gap: Missing after ADR 1163: the refusal check E1 was met only after amendment 1 (the refusals come at Case::parse_toml, not at Simulation::new), so the registered rule gives partial. The case keys take one cylinder O-grid component on a box_2d background, laminar piso with euler, no restart.

## Addendum 4: the merge of 53c0e2c7d (2026-12-17)

At the lead's instruction, the lead's local branch `lead-f1128-perf` at 53c0e2c7d (main 70954b885 plus F-1199 8a8adab76,
F-1092 12ea4dcea and others) was merged locally at d75b0039f. Nothing was pushed.

- `crates/rcfd-api/src/sim/sliding.rs`: the one conflict was this work's `models_on` beside F-1199's new
  `pressure_keys`. Both are kept. The refused-models list of 53c0e2c7d is identical to that of the base 4e585de40, so the
  refactor applies to it unchanged. The diff against 53c0e2c7d in this file is the refactor alone (101 lines, as in
  639facd57).
- `apps/studio-web/capabilities/inventory.json`, `docs/studio-coverage.md`: taken from 53c0e2c7d and regenerated
  (`npm run capabilities`, `RCFD_BIN` pinned to the merged release `rcfd.exe`). Against 53c0e2c7d's file, 9 rows were added
  (the nine `case:mesh.overset.*` rows of I1), 0 removed and 0 changed. Counts went from case_key 969 to 978 and total
  1405 to 1414; the coverage page changes only in those counts and in `mesh` going from 123 to 132.
- Locally on d75b0039f, release, unedited:
  - `overset_case_f312` (rcfd-api): 4 passed, 1 ignored
  - `mesh_interfaces_f1030`: 10 passed, 1 ignored
  - `sliding_named_interface_f1031`: 8 passed, 2 ignored
  - `sliding_pressure_keys_f1199`: 7 passed, 1 ignored
  - `sliding_sector_named_interface_f1092`: 7 passed, 1 ignored
  - `case_schema_page`: 2 passed
  - `case_hashes_w48u`: 1 passed
  - `baseline_hashes`: 3 passed, 1 ignored
  - `overset_case_f312` (rcfd-cli): 3 passed
  - `overset_features_f312`: 1 passed
  - `rustfmt --edition 2021 --check` on every tracked `.rs` file of rcfd-api: clean
  - `cargo clippy -p rcfd-api -p rcfd-cli -p rcfd-mcp --all-targets -- -D warnings`: clean

Nothing beyond the conflict resolution changed, so no hosted gate was run. The decision stays partial (amendment 1).
