# ADR 1266: F-1111 registration: mesh motion, interfaces and coupling in the feature registry, their requirements and conflicts taken from the checks the code makes today, with the mesh property each needs

Status: **REGISTERED 2026-12-21, written before any code of F-1111 and before any run of its checks.** Results go in
addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1111-registry-motion-coupling.md` ([the brief](briefs/f1111-registry-motion-coupling.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch
`f1111-registry-motion-coupling`, BASE `6298114b2d69b1908ab8a66aacfd9a4c883c0366` (the brief's commit), scratch folder
`E:/projects/cfd/w49i-work/f1111-registry-motion-coupling-scratch`. The form follows
[ADR 0956](0956-f1109-registration-flow-model-requirements-and-conflicts-from-the-checks.md) and
[ADR 0963](0963-f1110-registration-zone-and-patch-feature-conditions-from-the-checks.md) (groups 1 and 2),
[ADR 0947](0947-f1108-registration-feature-registry-data-file-and-its-schema-checks.md) (the registry, A3b) and
[ADR 1238](1238-f1230-registration-registry-transient-coupled-keys.md) (F-1230).

Size (agent): partial; 0; 1; 3; 600000

(Heavy runs: the release build of the test binaries of rcfd-api, rcfd-mcp and rcfd-cli.)

## The item

The acceptance of F-1111 in `docs/roadmap.json` at BASE:

> Every limit not stated here is registered in the ADR before the run. As group 1, with the mesh properties each needs as provided structures or region kinds (sliding: an interface pair; layering: a layer stack; adapt: a lattice; mixing plane: two patches), cosim of F-444 and the [solid] table of F-404 once they are in the schema, and overset (F-312, F-313) listed as unavailable with its items. Defaults keep their bits: a case, mesh or call that does not use the new capability gives the bytes it gave before, and baseline_hashes.rs and the case and mesh hash tables pass unedited.

Its note asks for ADR 0947's A3b on the extended registry. "As group 1" is read as ADR 0963 reads it: **c1** each feature
with its switch, attachment, requirements and conflicts, taken from today's checks and cited by file and function; **c2**
on at least two seeded cases per requirement and conflict the registry fires exactly where the check refuses; **c3** the
inventory's case files at each feature's default give the same bits; **c4** on and off through the switch leaves a case
text byte-equal; **c5** the mesh property of each; **c6** defaults keep their bits, hash tables unedited; **c7** A3b.

Two readings, both from what the tree holds at BASE:

- **Overset** was scoped when it was not in the tree. It is now (F-312 partial, ADR 1163; the feature `overset`, group
  F-312, F-313 todo), so it is not "unavailable": it is held with the refusals of its check and its items.
- **The coupled case**: F-404 is todo and no `[solid]` table is in the flow schema, so by the acceptance's "once they are
  in the schema" it is not entered. `analysis.mode = "coupled"` of F-1123 is a key of the set-up file, whose schema the
  registry does not read (`features.rs::roots` has flow and solid only). Question 2.

## What was read

AGENTS.md, the rules and the brief in full; ADRs 0956, 0963, 1238 and 1254; `features.rs`, `feature_catalogue.rs`,
`rules.rs`, `validate_case.rs` and `validate_case/feature_rules.rs`, `feature_registry.json`; the tests
`feature_registry_f1108`, `_f1109`, `_f1109_restore`, `_f1110`, `_f1112`, `_f1230`, `list_features_f1026`, `_f1114`,
`overset_features_f312`, `planar_pair_tools_f1147`; the checks `dynmesh.rs::check` with `check_layering`,
`check_remeshing`, `check_compressible`, `check_coupling`, `check_force_reports`; `sim/sliding.rs::check`, `check_named`,
`check_planar`; `motions.rs::check_sliding`; `sim/adapt.rs::check`; `sim/overset.rs::check`; `cosim_case.rs::check`;
`mixing_run.rs::check`; `periodic_pairs.rs::check`; `mesh_interfaces.rs::check`; `sim.rs::check_mesh_options`. No
published source is needed: the registry is data about the code's own keys, compared with the code's own checks. No
vendor document was read or used (rule 4).

**Arithmetic beforehand** (scratch scripts; no check of this ADR was run):

- Existing tests that count: no test asserts the total of 70 features, or 42, or 28. The counts asserted are of groups
  F-1109, F-1110, F-1112 and F-1113 and of their lists, which do not change.
- Every seed below was compared with the JSON schema that a build of the same schema prints (unknown keys, types,
  enumerations): no difference. This says that the seeds are valid settings, not what any check does with them.
- The page of `list_features`, from the replies of the binary of F-1114's landing (pages of 35,490, 34,897 and 30,408
  bytes, 70 entries) with the conflicts below added to their entries: 4 pages, the largest about 35,510 bytes; the
  largest entries `boundary_conditions` 26,200, `adaptation` 7,700, `sliding` 7,200. `feature_catalogue::list` ends a page
  before 36,000 bytes, so only one entry larger than that could break L6, and none comes near.

## The held step: the algorithm requirement of the mixing plane

`mixing_run.rs::check` refuses, at `mixing_plane.enabled`, an algorithm outside simple and simplec without
`transient_coupled`. ADR 1238 (question 1, option (a)) left that condition to F-1111:

    {"id": "mx_alg", "feature": "mixing_plane", "kind": "requires", "enforced_by": "mixing_run.rs::check", "when":
     {"any": [{"path": "solver.algorithm", "op": "in", "value": ["simple", "simplec"]}, {"all": [{"path":
     "mixing_plane.transient_coupled", "op": "eq", "value": true}, {"path": "solver.algorithm", "op": "in", "value":
     ["piso", "pimple", "coupled"]}]}]}}

It would break two existing tests of `crates/rcfd-api/tests/feature_registry_f1230.rs`:
`k2_mixing_plane_conflict_fires_exactly_where_the_check_refuses` (it evaluates every condition of `mixing_plane` against
the diagnostics of `mixing_plane.transient_coupled` alone; limit 36 of 36 agree, fires in 2) and
`k3_without_the_key_the_three_entries_evaluate_as_at_the_base` (limit 0 violations in 24 cases without the key). By hand:
K2 18 of 36 agree and fires in 20, K3 16 violations. The brief says to stop at such a step and build everything else, so
`mx_alg` is **not entered**. H1 below measures the break. It is question 1, and it makes the expected outcome partial.

## Design

**D1. The data.** `feature_registry.json` gains two lists, `conditions_f1111` (125 conditions, group F-1111) and
`conditions_f1111_overset` (10, group F-312, the group of `overset`), read by two more calls of
`merge_group_conditions` with their two names in `TOP_LEVEL_KEYS`. A requirement or conflict is what ADR 0963 D1 says: a
refusal of the feature's checking function, while the feature is on, that depends on a setting outside the feature's own
keys. The conditions per feature: dynamic_mesh 15, six_dof 2, mesh_smoothing 1, layering 14, remeshing 12, sliding 22, overset 10, mixing_plane 1, periodic_x 1, periodic_y 1, periodic_z 1, periodic_pairs 1, interface_pairs 1, adaptation 49, cosim 4.

**D2. Three features more** (73: 45 flow, 28 solid), because the goal names the pairs and `deformation = "remeshing"` is
mesh motion that no feature held:

| Feature | Switch | Attachments | Settings | Checked by | Validation |
|---|---|---|---|---|---|
| remeshing | `dynamic_mesh.deformation`, off rigid, on remeshing | none | `dynamic_mesh.remeshing` | `dynmesh.rs::check_remeshing` | partial, F-305 |
| periodic_pairs | `mesh.periodic_pairs`, off empty | `mesh.periodic_pairs.{name}.a`, `.b`: patch | `mesh.periodic_pairs` | `periodic_pairs.rs::check` | done, F-1029 |
| interface_pairs | `mesh.interfaces`, off empty | `mesh.interfaces.{name}.rotor_zone`: cell_zone | `mesh.interfaces` | `mesh_interfaces.rs::check` | done, F-1030 |

`rotor_patch` and `stator_patch` are not attachments: the join consumes them, so the built mesh that `validate_case`
looks at does not have them.

**D3. Attachments corrected or added.** `sliding`: `mesh.sliding.rotor_walls` is an enumeration (rotating, rest), not a
patch name, so `validate_case` should today report an unknown region 'rotating' on a correct sliding case; it is replaced
by `mesh.sliding.pressure.turning_walls` (patch). `dynamic_mesh`: `follow_patches`, `fixed_patches`, `rest_patches` beside
what it has (patch). `six_dof`: `dynamic_mesh.six_dof.force_patches` (patch). `cosim`: `cosim.fixed_patches` (patch).
`periodic_x`, `periodic_y`, `periodic_z`: `checked_by` `sim.rs::check_mesh_options` (empty before).

**D4. The mesh property of each feature** in `MESH_NEEDS` of `feature_catalogue.rs`; the property names are the fields of
`Provided` in `rcfd-io/src/native_mesh.rs` (`lattice`, `layer_stack`, `interface_blocks`), or `patches` for a region kind.
The rows of `overset`, `periodic_x`, `periodic_y` and `periodic_z` stay. The text of `sliding` said that a mesh file is
refused; since F-1031 a named pair of a mesh file slides, and the text says so.

| Feature | Property | Need | Checked by |
|---|---|---|---|
| dynamic_mesh | patches | the patches that dynamic_mesh.moving_patches, follow_patches, fixed_patches and rest_patches name | `dynmesh.rs::from_case` |
| six_dof | patches | the patches of the body: dynamic_mesh.moving_patches, and dynamic_mesh.six_dof.force_patches where given | `dynmesh.rs::from_case` |
| mesh_smoothing | patches | at least one moving patch; the patches of dynamic_mesh.fixed_patches stay and every other patch slides in its plane | `dynmesh.rs::from_case` |
| layering | layer_stack | a layer stack along x whose last plane, the patch xmax, is the piston: the generator box_3d with at least 2 layers (mesh.nx >= 2), with piso or pimple the extruded stack (mesh.box_3d.section rectangles or triangles) | `dynmesh.rs::check_layering` |
| remeshing | none | the box of the generator box_3d, whose side xmax is the piston; the tetrahedral mesh is built by the feature | `dynmesh.rs::check_remeshing` |
| sliding | interface_blocks | an interface pair: the rotor and stator blocks of the generator annulus_3d_cylindrical_interface or annulus_3d_sector_cylindrical_interface, or the slider and stator halves of the generator box_2d with periodic_x = true (the planar pair, [mesh.sliding.planar]), or, for a mesh file or recipe, the one pair of mesh.interfaces that mesh.sliding.interface names | `sim/sliding.rs::check` |
| mixing_plane | patches | two patches: mixing_plane.upstream_patch and mixing_plane.downstream_patch, different from each other | `mixing_run.rs::check` |
| periodic_pairs | patches | a mesh file or recipe with two patches a and b per pair, one the image of the other; they become a cyclic pair | `periodic_pairs.rs::check` |
| interface_pairs | interface_blocks | a mesh file or recipe with two disconnected blocks: the cell zone rotor_zone with its patch rotor_patch, and the other cells with stator_patch | `mesh_interfaces.rs::check` |
| adaptation | lattice | a base lattice: the uniform box of the generator cavity_2d, box_2d or box_3d | `sim/adapt.rs::check` |
| cosim | patches | the moving wall patch that cosim.patch names, and the patches of cosim.fixed_patches | `cosim_case.rs::check` |

**D5. No key, no refusal and no reply field is new.** The registry refuses nothing itself. What changes in replies:
`list_features` has three entries more and fuller ones for this group; `validate_case` gives VC240 and VC250 beside the
refusals the checks make already. F-1070's `dynamic_mesh.region_motion` and F-1071's `sources.<n>.motion` are left out as
the brief says.

**D6. The conditions**, with their seeds. A seed is the feature's base case with the change merged in (`null` removes the
key). "Fires" is the case the check refuses, with a diagnostic at the path that holds the text (`<v>` is any value); "holds"
is the case where it does not.

Base cases:

- `dynamic_mesh`: `{"dynamic_mesh":{"enabled":true,"moving_patches":["w"]},"solver":{"algorithm":"pimple"}}`
- `six_dof`: `{"dynamic_mesh":{"enabled":true,"moving_patches":["w"],"motion":"six_dof","six_dof":{"mass":1.0,"inertia":[1.0,1.0,1.0]}},"solver":{"algorithm":"pimple"}}`
- `mesh_smoothing`: `{"dynamic_mesh":{"enabled":true,"moving_patches":["w"],"deformation":"smoothing"},"solver":{"algorithm":"pimple"}}`
- `layering`: `{"mesh":{"generator":"box_3d","nx":4},"dynamic_mesh":{"enabled":true,"moving_patches":["xmax"],"deformation":"layering"},"solver":{"algorithm":"compressible"}}`
- `remeshing`: `{"mesh":{"generator":"box_3d","nx":4},"dynamic_mesh":{"enabled":true,"moving_patches":["xmax"],"deformation":"remeshing","remeshing":{"h0":0.1}},"solver":{"algorithm":"compressible"}}`
- `sliding`: `{"mesh":{"generator":"annulus_3d_cylindrical_interface","sliding":{"angular_velocity":1.0}},"solver":{"algorithm":"pimple"}}`
- `overset`: `{"mesh":{"generator":"box_2d","overset":{}},"solver":{"algorithm":"piso"}}`
- `mixing_plane`: `{"mixing_plane":{"enabled":true,"upstream_patch":"u","downstream_patch":"d","bands":2},"solver":{"algorithm":"simple"}}`
- `periodic_x`: `{"mesh":{"generator":"box_2d","nx":4,"ny":4,"periodic_x":true}}`
- `periodic_y`: `{"mesh":{"generator":"box_2d","nx":4,"ny":4,"periodic_y":true}}`
- `periodic_z`: `{"mesh":{"generator":"pipe_sweep","nx":4,"ny":4,"nz":2,"periodic_z":true}}`
- `periodic_pairs`: `{"mesh":{"source":"file","periodic_pairs":{"p":{"a":"a","b":"b","axis":[0.0,0.0,1.0],"angle":40.0}}}}`
- `interface_pairs`: `{"mesh":{"source":"file","interfaces":{"i":{"rotor_zone":"r","rotor_patch":"a","stator_patch":"b","axis":[0.0,0.0,1.0]}}}}`
- `adaptation`: `{"mesh":{"generator":"cavity_2d","adapt":{}},"solver":{"algorithm":"simplec"}}`
- `cosim`: `{"cosim":{"patch":"w"},"solver":{"algorithm":"piso"}}`

| Id | Feature | Kind | Condition | Enforced by | Diagnostic path | Text | Fires | Holds |
|---|---|---|---|---|---|---|---|---|
| dm_alg | dynamic_mesh | requires | `{"path":"solver.algorithm","op":"in","value":["piso","pimple","compressible"]}` | `dynmesh.rs::check` | `dynamic_mesh.enabled` | together with solver.algorithm other than piso / pimple | `{"solver":{"algorithm":"simplec"}}` | `{"solver":{"algorithm":"piso"}}` |
| dm_time_scheme | dynamic_mesh | conflicts | `{"all":[{"path":"solver.algorithm","op":"ne","value":"compressible"},{"path":"solver.time_scheme","op":"ne","value":"euler"}]}` | `dynmesh.rs::check` | `dynamic_mesh.enabled` | together with solver.time_scheme other than euler | `{"solver":{"time_scheme":"bdf2"}}` | `{"solver":{"algorithm":"compressible","time_scheme":"bdf2"}}` |
| dm_turbulence | dynamic_mesh | conflicts | `{"all":[{"path":"solver.algorithm","op":"ne","value":"compressible"},{"path":"turbulence.model","op":"ne","value":"laminar"}]}` | `dynmesh.rs::check` | `dynamic_mesh.enabled` | together with a turbulence model | `{"turbulence":{"model":"k_omega_sst"}}` | `{"solver":{"algorithm":"compressible"},"turbulence":{"model":"k_omega_sst"}}` |
| dm_energy | dynamic_mesh | conflicts | `{"all":[{"path":"solver.algorithm","op":"ne","value":"compressible"},{"path":"energy.enabled","op":"eq","value":true}]}` | `dynmesh.rs::check` | `dynamic_mesh.enabled` | together with the energy equation | `{"energy":{"enabled":true}}` | `{"solver":{"algorithm":"compressible"},"energy":{"enabled":true}}` |
| dm_time_step | dynamic_mesh | conflicts | `{"all":[{"path":"solver.algorithm","op":"ne","value":"compressible"},{"path":"dynamic_mesh.compressible.time_step","op":"eq","value":"mesh_speed"}]}` | `dynmesh.rs::check` | `dynamic_mesh.compressible.time_step` | the mesh-speed step is the explicit step of the compressible solver | `{"dynamic_mesh":{"compressible":{"time_step":"mesh_speed"}}}` | `{"solver":{"algorithm":"compressible"},"dynamic_mesh":{"compressible":{"time_step":"mesh_speed"}}}` |
| dm_statistics | dynamic_mesh | conflicts | `{"path":"statistics.enabled","op":"eq","value":true}` | `dynmesh.rs::check` | `dynamic_mesh.enabled` | together with statistics | `{"statistics":{"enabled":true}}` | `{}` |
| dm_scalars | dynamic_mesh | conflicts | `{"any":[{"count":"scalars","op":"gt","value":0},{"count":"species","op":"gt","value":0}]}` | `dynmesh.rs::check` | `dynamic_mesh.enabled` | together with passive scalars / species | `{"species":{"s":{}}}` | `{}` |
| dm_particles | dynamic_mesh | conflicts | `{"path":"particles.enabled","op":"eq","value":true}` | `dynmesh.rs::check` | `dynamic_mesh.enabled` | together with particles | `{"particles":{"enabled":true}}` | `{}` |
| dm_sources | dynamic_mesh | conflicts | `{"count":"sources","op":"gt","value":0}` | `dynmesh.rs::check` | `dynamic_mesh.enabled` | together with momentum sources | `{"sources":{"s":{"type":"porous"}}}` | `{}` |
| dm_rheology | dynamic_mesh | conflicts | `{"any":[{"path":"rheology.model","op":"ne","value":"newtonian"},{"path":"rheology.shift","op":"ne","value":"none"}]}` | `dynmesh.rs::check` | `dynamic_mesh.enabled` | together with a rheology model | `{"rheology":{"model":"power_law"}}` | `{}` |
| dm_restart | dynamic_mesh | conflicts | `{"path":"restart.from","op":"non_empty"}` | `dynmesh.rs::check` | `dynamic_mesh.enabled` | together with restart | `{"restart":{"from":"r"}}` | `{}` |
| dm_steady | dynamic_mesh | conflicts | `{"all":[{"path":"solver.algorithm","op":"eq","value":"compressible"},{"path":"compressible.mode","op":"eq","value":"steady"}]}` | `dynmesh.rs::check_compressible` | `dynamic_mesh.enabled` | a moving mesh needs compressible.mode | `{"solver":{"algorithm":"compressible"},"compressible":{"mode":"steady"}}` | `{"compressible":{"mode":"steady"}}` |
| dm_rest_compressible | dynamic_mesh | conflicts | `{"all":[{"path":"solver.algorithm","op":"eq","value":"compressible"},{"path":"dynamic_mesh.rest_patches","op":"non_empty"}]}` | `dynmesh.rs::check` | `dynamic_mesh.rest_patches` | walls at rest belong to piso / pimple | `{"solver":{"algorithm":"compressible"},"dynamic_mesh":{"rest_patches":["r"]}}` | `{"dynamic_mesh":{"rest_patches":["r"]}}` |
| dm_follow_compressible | dynamic_mesh | conflicts | `{"all":[{"path":"solver.algorithm","op":"eq","value":"compressible"},{"path":"dynamic_mesh.follow_patches","op":"non_empty"}]}` | `dynmesh.rs::check_compressible` | `dynamic_mesh.follow_patches` | following patches belong to piso / pimple | `{"solver":{"algorithm":"compressible"},"dynamic_mesh":{"follow_patches":["r"]}}` | `{"dynamic_mesh":{"follow_patches":["r"]}}` |
| dm_force_reports | dynamic_mesh | conflicts | `{"all":[{"path":"solver.algorithm","op":"eq","value":"compressible"},{"path":"dynamic_mesh.force_reports.wall_pressure","op":"eq","value":"prescribed_gradient"}]}` | `dynmesh.rs::check_force_reports` | `dynamic_mesh.force_reports.wall_pressure` | the compressible solver has no following or resting walls and no force reports | `{"solver":{"algorithm":"compressible"},"dynamic_mesh":{"force_reports":{}}}` | `{"solver":{"algorithm":"compressible"}}` |
| sd_compressible | six_dof | conflicts | `{"all":[{"path":"dynamic_mesh.enabled","op":"eq","value":true},{"path":"solver.algorithm","op":"eq","value":"compressible"}]}` | `dynmesh.rs::check_compressible` | `dynamic_mesh.motion` | six-degree-of-freedom motion is not available with the compressible solver | `{"solver":{"algorithm":"compressible"}}` | `{"solver":{"algorithm":"compressible"},"dynamic_mesh":{"enabled":false}}` |
| sd_strong_rest | six_dof | conflicts | `{"all":[{"path":"dynamic_mesh.enabled","op":"eq","value":true},{"path":"dynamic_mesh.six_dof.coupling.scheme","op":"eq","value":"strong"},{"path":"dynamic_mesh.rest_patches","op":"non_empty"}]}` | `dynmesh.rs::check_coupling` | `dynamic_mesh.six_dof.coupling.scheme` | the strong coupling sets the following walls only | `{"dynamic_mesh":{"rest_patches":["r"],"six_dof":{"coupling":{"scheme":"strong"}}}}` | `{"dynamic_mesh":{"rest_patches":["r"],"six_dof":{"coupling":{"scheme":"loose"}}}}` |
| sm_rest | mesh_smoothing | conflicts | `{"all":[{"path":"dynamic_mesh.enabled","op":"eq","value":true},{"path":"solver.algorithm","op":"ne","value":"compressible"},{"path":"dynamic_mesh.rest_patches","op":"non_empty"}]}` | `dynmesh.rs::check` | `dynamic_mesh.rest_patches` | walls at rest are available with deformation | `{"dynamic_mesh":{"rest_patches":["r"]}}` | `{"solver":{"algorithm":"compressible"},"dynamic_mesh":{"rest_patches":["r"]}}` |
| ly_alg | layering | requires | `{"any":[{"not":{"path":"dynamic_mesh.enabled","op":"eq","value":true}},{"path":"solver.algorithm","op":"in","value":["compressible","piso","pimple"]}]}` | `dynmesh.rs::check_layering` | `dynamic_mesh.deformation` | layering is available with solver.algorithm | `{"solver":{"algorithm":"simplec"}}` | `{"solver":{"algorithm":"piso"},"mesh":{"box_3d":{"section":"rectangles"}}}` |
| ly_section | layering | conflicts | `{"all":[{"path":"dynamic_mesh.enabled","op":"eq","value":true},{"path":"solver.algorithm","op":"in","value":["piso","pimple"]},{"not":{"path":"mesh.box_3d.section","op":"in","value":["rectangles","triangles"]}}]}` | `dynmesh.rs::check_layering` | `dynamic_mesh.deformation` | needs the extruded layer stack | `{"solver":{"algorithm":"pimple"}}` | `{"solver":{"algorithm":"pimple"},"mesh":{"box_3d":{"section":"triangles"}}}` |
| ly_six_dof | layering | conflicts | `{"all":[{"path":"dynamic_mesh.enabled","op":"eq","value":true},{"path":"solver.algorithm","op":"ne","value":"compressible"},{"path":"dynamic_mesh.motion","op":"eq","value":"six_dof"}]}` | `dynmesh.rs::check_layering` | `dynamic_mesh.motion` | layering moves the piston by displacement_expression_x | `{"solver":{"algorithm":"pimple"},"dynamic_mesh":{"motion":"six_dof"}}` | `{"dynamic_mesh":{"motion":"six_dof"}}` |
| ly_file | layering | conflicts | `{"all":[{"path":"dynamic_mesh.enabled","op":"eq","value":true},{"path":"mesh.source","op":"eq","value":"file"}]}` | `dynmesh.rs::check_layering` | `mesh.source` | layering needs the generated mesh | `{"mesh":{"source":"file"}}` | `{"mesh":{"source":"file"},"dynamic_mesh":{"enabled":false}}` |
| ly_generator | layering | conflicts | `{"all":[{"path":"dynamic_mesh.enabled","op":"eq","value":true},{"path":"mesh.source","op":"ne","value":"file"},{"path":"mesh.generator","op":"ne","value":"box_3d"}]}` | `dynmesh.rs::check_layering` | `mesh.generator` | layering needs mesh.generator | `{"mesh":{"generator":"box_2d"}}` | `{"mesh":{"generator":"box_2d","source":"file"}}` |
| ly_moving | layering | conflicts | `{"all":[{"path":"dynamic_mesh.enabled","op":"eq","value":true},{"path":"dynamic_mesh.moving_patches","op":"non_empty"},{"path":"dynamic_mesh.moving_patches","op":"ne","value":["xmax"]}]}` | `dynmesh.rs::check_layering` | `dynamic_mesh.moving_patches` | layering moves one piston | `{"dynamic_mesh":{"moving_patches":["xmin"]}}` | `{"dynamic_mesh":{"moving_patches":[]}}` |
| ly_direction_y | layering | conflicts | `{"all":[{"path":"dynamic_mesh.enabled","op":"eq","value":true},{"path":"dynamic_mesh.displacement_expression_y","op":"non_empty"}]}` | `dynmesh.rs::check_layering` | `dynamic_mesh.displacement_expression_y` | layering moves the piston along x only | `{"dynamic_mesh":{"displacement_expression_y":"t"}}` | `{}` |
| ly_direction_z | layering | conflicts | `{"all":[{"path":"dynamic_mesh.enabled","op":"eq","value":true},{"path":"dynamic_mesh.displacement_expression_z","op":"non_empty"}]}` | `dynmesh.rs::check_layering` | `dynamic_mesh.displacement_expression_z` | layering moves the piston along x only | `{"dynamic_mesh":{"displacement_expression_z":"t"}}` | `{"dynamic_mesh":{"displacement_expression_y":"t"}}` |
| ly_rotation | layering | conflicts | `{"all":[{"path":"dynamic_mesh.enabled","op":"eq","value":true},{"path":"dynamic_mesh.rotation_angle_expression","op":"non_empty"}]}` | `dynmesh.rs::check_layering` | `dynamic_mesh.rotation_angle_expression` | layering moves the piston along x only | `{"dynamic_mesh":{"rotation_angle_expression":"t"}}` | `{}` |
| ly_fixed | layering | conflicts | `{"all":[{"path":"dynamic_mesh.enabled","op":"eq","value":true},{"path":"dynamic_mesh.fixed_patches","op":"non_empty"}]}` | `dynmesh.rs::check_layering` | `dynamic_mesh.fixed_patches` | fixed_patches belongs to deformation | `{"dynamic_mesh":{"fixed_patches":["xmin"]}}` | `{}` |
| ly_transform | layering | conflicts | `{"all":[{"path":"dynamic_mesh.enabled","op":"eq","value":true},{"path":"mesh.transform.rotate_z_deg","op":"not_in","value":[0,360,-360]}]}` | `dynmesh.rs::check_layering` | `mesh.transform.rotate_z_deg` | layering stacks the layers along x | `{"mesh":{"transform":{"rotate_z_deg":10.0}}}` | `{"mesh":{"transform":{"rotate_z_deg":360.0}}}` |
| ly_layers | layering | conflicts | `{"all":[{"path":"dynamic_mesh.enabled","op":"eq","value":true},{"path":"mesh.nx","op":"lt","value":2}]}` | `dynmesh.rs::check_layering` | `mesh.nx` | layering needs at least 2 layers | `{"mesh":{"nx":1}}` | `{"mesh":{"nx":2}}` |
| ly_rest | layering | conflicts | `{"all":[{"path":"dynamic_mesh.enabled","op":"eq","value":true},{"path":"solver.algorithm","op":"ne","value":"compressible"},{"path":"dynamic_mesh.rest_patches","op":"non_empty"}]}` | `dynmesh.rs::check` | `dynamic_mesh.rest_patches` | walls at rest are available with deformation | `{"solver":{"algorithm":"pimple"},"dynamic_mesh":{"rest_patches":["r"]}}` | `{"dynamic_mesh":{"rest_patches":["r"]}}` |
| ly_force_reports | layering | conflicts | `{"all":[{"path":"dynamic_mesh.enabled","op":"eq","value":true},{"path":"dynamic_mesh.force_reports.wall_pressure","op":"eq","value":"prescribed_gradient"}]}` | `dynmesh.rs::check_force_reports` | `dynamic_mesh.force_reports.wall_pressure` | the layered piston keeps no wall pressure gradient | `{"dynamic_mesh":{"force_reports":{}}}` | `{"dynamic_mesh":{"force_reports":{"wall_pressure":"boundary_value"}}}` |
| rm_table | remeshing | requires | `{"any":[{"not":{"path":"dynamic_mesh.enabled","op":"eq","value":true}},{"path":"dynamic_mesh.remeshing","op":"ne","value":null}]}` | `dynmesh.rs::check_remeshing` | `dynamic_mesh.remeshing` | remeshing needs the table | `{"dynamic_mesh":{"remeshing":null}}` | `{}` |
| rm_alg | remeshing | requires | `{"any":[{"not":{"path":"dynamic_mesh.enabled","op":"eq","value":true}},{"path":"solver.algorithm","op":"eq","value":"compressible"}]}` | `dynmesh.rs::check_remeshing` | `dynamic_mesh.deformation` | remeshing is available with solver.algorithm | `{"solver":{"algorithm":"pimple"}}` | `{"solver":{"algorithm":"pimple"},"dynamic_mesh":{"enabled":false}}` |
| rm_file | remeshing | conflicts | `{"all":[{"path":"dynamic_mesh.enabled","op":"eq","value":true},{"path":"mesh.source","op":"eq","value":"file"}]}` | `dynmesh.rs::check_remeshing` | `mesh.source` | remeshing needs the generated mesh | `{"mesh":{"source":"file"}}` | `{"mesh":{"source":"file"},"dynamic_mesh":{"enabled":false}}` |
| rm_generator | remeshing | conflicts | `{"all":[{"path":"dynamic_mesh.enabled","op":"eq","value":true},{"path":"mesh.source","op":"ne","value":"file"},{"path":"mesh.generator","op":"ne","value":"box_3d"}]}` | `dynmesh.rs::check_remeshing` | `mesh.generator` | remeshing needs mesh.generator | `{"mesh":{"generator":"box_2d"}}` | `{"mesh":{"generator":"box_2d","source":"file"}}` |
| rm_moving | remeshing | conflicts | `{"all":[{"path":"dynamic_mesh.enabled","op":"eq","value":true},{"path":"dynamic_mesh.moving_patches","op":"non_empty"},{"path":"dynamic_mesh.moving_patches","op":"ne","value":["xmax"]}]}` | `dynmesh.rs::check_remeshing` | `dynamic_mesh.moving_patches` | remeshing moves one piston | `{"dynamic_mesh":{"moving_patches":["xmin"]}}` | `{"dynamic_mesh":{"moving_patches":[]}}` |
| rm_direction_y | remeshing | conflicts | `{"all":[{"path":"dynamic_mesh.enabled","op":"eq","value":true},{"path":"dynamic_mesh.displacement_expression_y","op":"non_empty"}]}` | `dynmesh.rs::check_remeshing` | `dynamic_mesh.displacement_expression_y` | remeshing moves the piston along x only | `{"dynamic_mesh":{"displacement_expression_y":"t"}}` | `{}` |
| rm_direction_z | remeshing | conflicts | `{"all":[{"path":"dynamic_mesh.enabled","op":"eq","value":true},{"path":"dynamic_mesh.displacement_expression_z","op":"non_empty"}]}` | `dynmesh.rs::check_remeshing` | `dynamic_mesh.displacement_expression_z` | remeshing moves the piston along x only | `{"dynamic_mesh":{"displacement_expression_z":"t"}}` | `{"dynamic_mesh":{"displacement_expression_y":"t"}}` |
| rm_rotation | remeshing | conflicts | `{"all":[{"path":"dynamic_mesh.enabled","op":"eq","value":true},{"path":"dynamic_mesh.rotation_angle_expression","op":"non_empty"}]}` | `dynmesh.rs::check_remeshing` | `dynamic_mesh.rotation_angle_expression` | remeshing moves the piston along x only | `{"dynamic_mesh":{"rotation_angle_expression":"t"}}` | `{}` |
| rm_fixed | remeshing | conflicts | `{"all":[{"path":"dynamic_mesh.enabled","op":"eq","value":true},{"path":"dynamic_mesh.fixed_patches","op":"non_empty"}]}` | `dynmesh.rs::check_remeshing` | `dynamic_mesh.fixed_patches` | fixed_patches belongs to deformation | `{"dynamic_mesh":{"fixed_patches":["xmin"]}}` | `{}` |
| rm_transform | remeshing | conflicts | `{"all":[{"path":"dynamic_mesh.enabled","op":"eq","value":true},{"path":"mesh.transform.rotate_z_deg","op":"not_in","value":[0,360,-360]}]}` | `dynmesh.rs::check_remeshing` | `mesh.transform.rotate_z_deg` | remeshing keeps the sides of the box on axis-aligned planes | `{"mesh":{"transform":{"rotate_z_deg":10.0}}}` | `{"mesh":{"transform":{"rotate_z_deg":360.0}}}` |
| rm_section | remeshing | conflicts | `{"all":[{"path":"dynamic_mesh.enabled","op":"eq","value":true},{"path":"mesh.box_3d.section","op":"in","value":["rectangles","triangles"]}]}` | `dynmesh.rs::check_remeshing` | `mesh.box_3d.section` | remeshing builds its own tetrahedral mesh | `{"mesh":{"box_3d":{"section":"rectangles"}}}` | `{"mesh":{"box_3d":{"section":"box"}}}` |
| rm_rest | remeshing | conflicts | `{"all":[{"path":"dynamic_mesh.enabled","op":"eq","value":true},{"path":"solver.algorithm","op":"ne","value":"compressible"},{"path":"dynamic_mesh.rest_patches","op":"non_empty"}]}` | `dynmesh.rs::check` | `dynamic_mesh.rest_patches` | walls at rest are available with deformation | `{"solver":{"algorithm":"pimple"},"dynamic_mesh":{"rest_patches":["r"]}}` | `{"dynamic_mesh":{"rest_patches":["r"]}}` |
| sl_file | sliding | conflicts | `{"all":[{"path":"mesh.source","op":"eq","value":"file"},{"path":"mesh.sliding.interface","op":"is_empty"}]}` | `sim/sliding.rs::check` | `mesh.source` | a mesh file is not available with [mesh.sliding] | `{"mesh":{"source":"file"}}` | `{"mesh":{"source":"file","interfaces":{"i":{"rotor_zone":"rotor"}},"sliding":{"interface":"i"}}}` |
| sl_generator | sliding | conflicts | `{"all":[{"path":"mesh.source","op":"ne","value":"file"},{"path":"mesh.generator","op":"not_in","value":["annulus_3d_cylindrical_interface","annulus_3d_sector_cylindrical_interface","box_2d"]}]}` | `sim/sliding.rs::check` | `mesh.generator` | is not available with [mesh.sliding] | `{"mesh":{"generator":"annulus_3d"}}` | `{"mesh":{"generator":"annulus_3d_sector_cylindrical_interface"}}` |
| sl_interface_name | sliding | conflicts | `{"all":[{"all":[{"path":"mesh.source","op":"eq","value":"file"},{"path":"mesh.sliding.interface","op":"non_empty"}]},{"not":{"path":"mesh.sliding.interface","op":"name_in","value":"mesh.interfaces"}}]}` | `sim/sliding.rs::check` | `mesh.sliding.interface` | no interface pair | `{"mesh":{"source":"file","sliding":{"interface":"k"}}}` | `{"mesh":{"source":"file","interfaces":{"i":{"rotor_zone":"rotor"}},"sliding":{"interface":"i"}}}` |
| sl_one_interface | sliding | conflicts | `{"all":[{"all":[{"path":"mesh.source","op":"eq","value":"file"},{"path":"mesh.sliding.interface","op":"non_empty"}]},{"path":"mesh.sliding.interface","op":"name_in","value":"mesh.interfaces"},{"count":"mesh.interfaces","op":"gt","value":1}]}` | `sim/sliding.rs::check` | `mesh.interfaces` | turns one interface pair | `{"mesh":{"source":"file","interfaces":{"i":{"rotor_zone":"rotor"},"j":{"rotor_zone":"r2"}},"sliding":{"interface":"i"}}}` | `{"mesh":{"source":"file","interfaces":{"i":{"rotor_zone":"rotor"}},"sliding":{"interface":"i"}}}` |
| sl_generator_pair | sliding | conflicts | `{"all":[{"path":"mesh.source","op":"ne","value":"file"},{"path":"mesh.generator","op":"in","value":["annulus_3d_cylindrical_interface","annulus_3d_sector_cylindrical_interface","box_2d"]},{"path":"mesh.sliding.interface","op":"not_in","value":["","rotor"]}]}` | `sim/sliding.rs::check` | `mesh.sliding.interface` | provides one interface pair | `{"mesh":{"sliding":{"interface":"i"}}}` | `{"mesh":{"sliding":{"interface":"rotor"}}}` |
| sl_alg | sliding | requires | `{"path":"solver.algorithm","op":"in","value":["piso","pimple"]}` | `sim/sliding.rs::check` | `solver.algorithm` | is not available with [mesh.sliding] | `{"solver":{"algorithm":"simplec"}}` | `{"solver":{"algorithm":"piso"}}` |
| sl_time_scheme | sliding | conflicts | `{"path":"solver.time_scheme","op":"ne","value":"euler"}` | `sim/sliding.rs::check` | `solver.time_scheme` | is not available with [mesh.sliding] | `{"solver":{"time_scheme":"bdf2"}}` | `{}` |
| sl_dynamic_mesh | sliding | conflicts | `{"path":"dynamic_mesh.enabled","op":"eq","value":true}` | `sim/sliding.rs::check` | `dynamic_mesh.enabled` | a dynamic mesh is not available with [mesh.sliding] | `{"dynamic_mesh":{"enabled":true}}` | `{}` |
| sl_fractional_step | sliding | conflicts | `{"path":"solver.time_advance","op":"eq","value":"fractional_step"}` | `sim/sliding.rs::check` | `solver.time_advance` | the fractional step is not available with [mesh.sliding] | `{"solver":{"time_advance":"fractional_step"}}` | `{}` |
| sl_sector_forwards | sliding | conflicts | `{"all":[{"path":"mesh.sliding.angular_velocity","op":"lt","value":0},{"any":[{"all":[{"all":[{"path":"mesh.source","op":"eq","value":"file"},{"path":"mesh.sliding.interface","op":"non_empty"}]},{"count":"mesh.periodic_pairs","op":"gt","value":0,"where":{"path":"@.type","op":"eq","value":"rotational"}}]},{"all":[{"not":{"all":[{"path":"mesh.source","op":"eq","value":"file"},{"path":"mesh.sliding.interface","op":"non_empty"}]}},{"path":"mesh.generator","op":"eq","value":"annulus_3d_sector_cylindrical_interface"}]}]}]}` | `sim/sliding.rs::check` | `mesh.sliding.angular_velocity` | turns forwards only | `{"mesh":{"generator":"annulus_3d_sector_cylindrical_interface","sliding":{"angular_velocity":-1.0}}}` | `{"mesh":{"sliding":{"angular_velocity":-1.0}}}` |
| sl_motion_name | sliding | conflicts | `{"all":[{"path":"mesh.sliding.motion","op":"non_empty"},{"not":{"path":"mesh.sliding.motion","op":"name_in","value":"motions"}}]}` | `motions.rs::check_sliding` | `mesh.sliding.motion` | no motion ' | `{"mesh":{"sliding":{"motion":"k"}},"motions":{"m":{"kind":"prescribed","region":"rotor","axis":[0.0,0.0,1.0]}}}` | `{"mesh":{"sliding":{"motion":"m","angular_velocity":0.0}},"motions":{"m":{"kind":"prescribed","region":"rotor","axis":[0.0,0.0,1.0]}}}` |
| sl_motion_speed | sliding | conflicts | `{"all":[{"path":"mesh.sliding.motion","op":"name_in","value":"motions"},{"path":"mesh.sliding.angular_velocity","op":"ne","value":0}]}` | `motions.rs::check_sliding` | `mesh.sliding.motion` | takes angular_velocity or motion, not both | `{"mesh":{"sliding":{"motion":"m"}},"motions":{"m":{"kind":"prescribed","region":"rotor","axis":[0.0,0.0,1.0]}}}` | `{"mesh":{"sliding":{"motion":"m","angular_velocity":0.0}},"motions":{"m":{"kind":"prescribed","region":"rotor","axis":[0.0,0.0,1.0]}}}` |
| sl_coincidences | sliding | conflicts | `{"all":[{"path":"mesh.sliding.coincidences","op":"ne","value":null},{"not":{"any":[{"all":[{"all":[{"path":"mesh.source","op":"eq","value":"file"},{"path":"mesh.sliding.interface","op":"non_empty"}]},{"count":"mesh.periodic_pairs","op":"gt","value":0,"where":{"path":"@.type","op":"eq","value":"rotational"}}]},{"all":[{"not":{"all":[{"path":"mesh.source","op":"eq","value":"file"},{"path":"mesh.sliding.interface","op":"non_empty"}]}},{"path":"mesh.generator","op":"eq","value":"annulus_3d_sector_cylindrical_interface"}]}]}},{"not":{"all":[{"not":{"all":[{"path":"mesh.source","op":"eq","value":"file"},{"path":"mesh.sliding.interface","op":"non_empty"}]}},{"path":"mesh.generator","op":"eq","value":"box_2d"}]}}]}` | `sim/sliding.rs::check` | `mesh.sliding.coincidences` | [mesh.sliding.coincidences] is for | `{"mesh":{"sliding":{"coincidences":{}}}}` | `{"mesh":{"generator":"annulus_3d_sector_cylindrical_interface","sliding":{"coincidences":{}}}}` |
| sl_radial_inlet | sliding | conflicts | `{"all":[{"path":"mesh.sliding.radial_inlet","op":"ne","value":null},{"not":{"all":[{"not":{"all":[{"path":"mesh.source","op":"eq","value":"file"},{"path":"mesh.sliding.interface","op":"non_empty"}]}},{"path":"mesh.generator","op":"eq","value":"annulus_3d_cylindrical_interface"}]}}]}` | `sim/sliding.rs::check` | `mesh.sliding.radial_inlet` | [mesh.sliding.radial_inlet] is for | `{"mesh":{"source":"file","interfaces":{"i":{"rotor_zone":"rotor"}},"sliding":{"interface":"i","radial_inlet":{}}}}` | `{"mesh":{"sliding":{"radial_inlet":{}}}}` |
| sl_pressure | sliding | conflicts | `{"all":[{"path":"mesh.sliding.pressure","op":"ne","value":null},{"not":{"any":[{"all":[{"all":[{"path":"mesh.source","op":"eq","value":"file"},{"path":"mesh.sliding.interface","op":"non_empty"}]},{"not":{"count":"mesh.periodic_pairs","op":"gt","value":0,"where":{"path":"@.type","op":"eq","value":"rotational"}}}]},{"all":[{"not":{"all":[{"path":"mesh.source","op":"eq","value":"file"},{"path":"mesh.sliding.interface","op":"non_empty"}]}},{"path":"mesh.generator","op":"eq","value":"annulus_3d_cylindrical_interface"}]}]}}]}` | `sim/sliding.rs::check` | `mesh.sliding.pressure` | [mesh.sliding.pressure] is for | `{"mesh":{"generator":"annulus_3d_sector_cylindrical_interface","sliding":{"pressure":{}}}}` | `{"mesh":{"source":"file","interfaces":{"i":{"rotor_zone":"rotor"}},"sliding":{"interface":"i","pressure":{}}}}` |
| sl_planar | sliding | conflicts | `{"all":[{"path":"mesh.sliding.planar","op":"ne","value":null},{"not":{"all":[{"not":{"all":[{"path":"mesh.source","op":"eq","value":"file"},{"path":"mesh.sliding.interface","op":"non_empty"}]}},{"path":"mesh.generator","op":"eq","value":"box_2d"}]}}]}` | `sim/sliding.rs::check` | `mesh.sliding.planar` | [mesh.sliding.planar] is for | `{"mesh":{"sliding":{"planar":{}}}}` | `{"mesh":{"generator":"box_2d","periodic_x":true,"sliding":{"planar":{},"angular_velocity":0.0}}}` |
| sl_planar_periodic_x | sliding | requires | `{"any":[{"not":{"all":[{"not":{"all":[{"path":"mesh.source","op":"eq","value":"file"},{"path":"mesh.sliding.interface","op":"non_empty"}]}},{"path":"mesh.generator","op":"eq","value":"box_2d"}]}},{"path":"mesh.periodic_x","op":"eq","value":true}]}` | `sim/sliding.rs::check_planar` | `mesh.periodic_x` | needs periodic_x = true | `{"mesh":{"generator":"box_2d","periodic_x":false,"sliding":{"angular_velocity":0.0}}}` | `{"mesh":{"generator":"box_2d","periodic_x":true,"sliding":{"angular_velocity":0.0}}}` |
| sl_planar_periodic_y | sliding | conflicts | `{"all":[{"all":[{"not":{"all":[{"path":"mesh.source","op":"eq","value":"file"},{"path":"mesh.sliding.interface","op":"non_empty"}]}},{"path":"mesh.generator","op":"eq","value":"box_2d"}]},{"path":"mesh.periodic_y","op":"eq","value":true}]}` | `sim/sliding.rs::check_planar` | `mesh.periodic_y` | needs periodic_y = false | `{"mesh":{"generator":"box_2d","periodic_x":true,"sliding":{"angular_velocity":0.0},"periodic_y":true}}` | `{"mesh":{"generator":"box_2d","periodic_x":true,"sliding":{"angular_velocity":0.0}}}` |
| sl_planar_grading | sliding | conflicts | `{"all":[{"all":[{"not":{"all":[{"path":"mesh.source","op":"eq","value":"file"},{"path":"mesh.sliding.interface","op":"non_empty"}]}},{"path":"mesh.generator","op":"eq","value":"box_2d"}]},{"path":"mesh.grading","op":"ne","value":1}]}` | `sim/sliding.rs::check_planar` | `mesh.grading` | has uniform cells: grading must be 1 | `{"mesh":{"generator":"box_2d","periodic_x":true,"sliding":{"angular_velocity":0.0},"grading":2.0}}` | `{"mesh":{"generator":"box_2d","periodic_x":true,"sliding":{"angular_velocity":0.0}}}` |
| sl_planar_wall_layers | sliding | conflicts | `{"all":[{"all":[{"not":{"all":[{"path":"mesh.source","op":"eq","value":"file"},{"path":"mesh.sliding.interface","op":"non_empty"}]}},{"path":"mesh.generator","op":"eq","value":"box_2d"}]},{"path":"mesh.wall_layers","op":"gt","value":0}]}` | `sim/sliding.rs::check_planar` | `mesh.wall_layers` | has uniform cells: no wall layers | `{"mesh":{"generator":"box_2d","periodic_x":true,"sliding":{"angular_velocity":0.0},"wall_layers":2}}` | `{"mesh":{"generator":"box_2d","periodic_x":true,"sliding":{"angular_velocity":0.0}}}` |
| sl_planar_speed | sliding | conflicts | `{"all":[{"all":[{"not":{"all":[{"path":"mesh.source","op":"eq","value":"file"},{"path":"mesh.sliding.interface","op":"non_empty"}]}},{"path":"mesh.generator","op":"eq","value":"box_2d"}]},{"path":"mesh.sliding.angular_velocity","op":"ne","value":0}]}` | `sim/sliding.rs::check_planar` | `mesh.sliding.angular_velocity` | angular_velocity must be 0 | `{"mesh":{"generator":"box_2d","periodic_x":true,"sliding":{"angular_velocity":1.0}}}` | `{"mesh":{"generator":"box_2d","periodic_x":true,"sliding":{"angular_velocity":0.0}}}` |
| sl_planar_coincidences | sliding | conflicts | `{"all":[{"all":[{"not":{"all":[{"path":"mesh.source","op":"eq","value":"file"},{"path":"mesh.sliding.interface","op":"non_empty"}]}},{"path":"mesh.generator","op":"eq","value":"box_2d"}]},{"path":"mesh.sliding.coincidences","op":"ne","value":null}]}` | `sim/sliding.rs::check_planar` | `mesh.sliding.coincidences` | [mesh.sliding.coincidences] is not available for | `{"mesh":{"generator":"box_2d","periodic_x":true,"sliding":{"angular_velocity":0.0,"coincidences":{}}}}` | `{"mesh":{"generator":"box_2d","periodic_x":true,"sliding":{"angular_velocity":0.0}}}` |
| ov_file | overset | conflicts | `{"path":"mesh.source","op":"eq","value":"file"}` | `sim/overset.rs::check` | `mesh.source` | a mesh file is not available with [mesh.overset] | `{"mesh":{"source":"file"}}` | `{}` |
| ov_generator | overset | conflicts | `{"all":[{"path":"mesh.source","op":"ne","value":"file"},{"path":"mesh.generator","op":"ne","value":"box_2d"}]}` | `sim/overset.rs::check` | `mesh.generator` | is not available with [mesh.overset] | `{"mesh":{"generator":"cavity_2d"}}` | `{"mesh":{"generator":"cavity_2d","source":"file"}}` |
| ov_periodic_x | overset | conflicts | `{"path":"mesh.periodic_x","op":"eq","value":true}` | `sim/overset.rs::check` | `mesh.periodic_x` | a periodic background is not available with [mesh.overset] | `{"mesh":{"periodic_x":true}}` | `{}` |
| ov_periodic_y | overset | conflicts | `{"path":"mesh.periodic_y","op":"eq","value":true}` | `sim/overset.rs::check` | `mesh.periodic_y` | a periodic background is not available with [mesh.overset] | `{"mesh":{"periodic_y":true}}` | `{}` |
| ov_alg | overset | requires | `{"path":"solver.algorithm","op":"eq","value":"piso"}` | `sim/overset.rs::check` | `solver.algorithm` | is not available with [mesh.overset] | `{"solver":{"algorithm":"pimple"}}` | `{}` |
| ov_time_scheme | overset | conflicts | `{"path":"solver.time_scheme","op":"ne","value":"euler"}` | `sim/overset.rs::check` | `solver.time_scheme` | is not available with [mesh.overset] | `{"solver":{"time_scheme":"bdf2"}}` | `{}` |
| ov_dynamic_mesh | overset | conflicts | `{"path":"dynamic_mesh.enabled","op":"eq","value":true}` | `sim/overset.rs::check` | `dynamic_mesh.enabled` | a dynamic mesh is not available with [mesh.overset] | `{"dynamic_mesh":{"enabled":true}}` | `{}` |
| ov_fractional_step | overset | conflicts | `{"path":"solver.time_advance","op":"eq","value":"fractional_step"}` | `sim/overset.rs::check` | `solver.time_advance` | the fractional step is not available with [mesh.overset] | `{"solver":{"time_advance":"fractional_step"}}` | `{}` |
| ov_sliding | overset | conflicts | `{"path":"mesh.sliding","op":"ne","value":null}` | `sim/overset.rs::check` | `mesh.sliding` | a sliding interface ([mesh.sliding]) is not available with [mesh.overset] | `{"mesh":{"sliding":{}}}` | `{}` |
| ov_adapt | overset | conflicts | `{"path":"mesh.adapt","op":"ne","value":null}` | `sim/overset.rs::check` | `mesh.adapt` | solution-adaptive refinement ([mesh.adapt]) is not available with [mesh.overset] | `{"mesh":{"adapt":{}}}` | `{}` |
| mx_frozen_flow | mixing_plane | conflicts | `{"path":"solver.frozen_flow","op":"eq","value":true}` | `mixing_run.rs::check` | `mixing_plane.enabled` | the mixing plane needs a solved flow | `{"solver":{"frozen_flow":true}}` | `{}` |
| px_generator | periodic_x | conflicts | `{"all":[{"path":"mesh.source","op":"ne","value":"file"},{"path":"mesh.generator","op":"ne","value":"box_2d"}]}` | `sim.rs::check_mesh_options` | `mesh.periodic_x` | does not use periodic pairs (box_2d only) | `{"mesh":{"generator":"cavity_2d"}}` | `{"mesh":{"generator":"cavity_2d","source":"file","file":"none.msh"}}` |
| py_generator | periodic_y | conflicts | `{"all":[{"path":"mesh.source","op":"ne","value":"file"},{"path":"mesh.generator","op":"ne","value":"box_2d"}]}` | `sim.rs::check_mesh_options` | `mesh.periodic_y` | does not use periodic pairs (box_2d only) | `{"mesh":{"generator":"cavity_2d"}}` | `{"mesh":{"generator":"cavity_2d","source":"file","file":"none.msh"}}` |
| pz_generator | periodic_z | conflicts | `{"all":[{"path":"mesh.source","op":"ne","value":"file"},{"path":"mesh.generator","op":"ne","value":"pipe_sweep"}]}` | `sim.rs::check_mesh_options` | `mesh.periodic_z` | does not use a periodic z pair (pipe_sweep only) | `{"mesh":{"generator":"cavity_2d"}}` | `{"mesh":{"generator":"cavity_2d","source":"file","file":"none.msh"}}` |
| pp_file | periodic_pairs | requires | `{"path":"mesh.source","op":"eq","value":"file"}` | `periodic_pairs.rs::check` | `mesh.periodic_pairs.p` | periodic pairs are made for a mesh file or recipe | `{"mesh":{"source":"generator"}}` | `{}` |
| ip_file | interface_pairs | requires | `{"path":"mesh.source","op":"eq","value":"file"}` | `mesh_interfaces.rs::check` | `mesh.interfaces.i` | an interface pair is made for a mesh file or recipe | `{"mesh":{"source":"generator"}}` | `{}` |
| am_file | adaptation | conflicts | `{"path":"mesh.source","op":"eq","value":"file"}` | `sim/adapt.rs::check` | `mesh.source` | a mesh file is not available with [mesh.adapt] | `{"mesh":{"source":"file"}}` | `{}` |
| am_generator | adaptation | conflicts | `{"all":[{"path":"mesh.source","op":"ne","value":"file"},{"path":"mesh.generator","op":"not_in","value":["cavity_2d","box_2d","box_3d"]}]}` | `sim/adapt.rs::check` | `mesh.generator` | is not available with [mesh.adapt] | `{"mesh":{"generator":"channel_2d"}}` | `{"mesh":{"generator":"box_3d"}}` |
| am_grading | adaptation | conflicts | `{"all":[{"path":"mesh.generator","op":"eq","value":"box_2d"},{"path":"mesh.grading","op":"ne","value":1}]}` | `sim/adapt.rs::check` | `mesh.grading` | a graded mesh is not available with [mesh.adapt] | `{"mesh":{"generator":"box_2d","grading":2.0}}` | `{"mesh":{"generator":"box_3d","grading":2.0}}` |
| am_wall_layers | adaptation | conflicts | `{"all":[{"path":"mesh.generator","op":"eq","value":"box_2d"},{"path":"mesh.wall_layers","op":"gt","value":0}]}` | `sim/adapt.rs::check` | `mesh.wall_layers` | boundary-layer inflation is not available with [mesh.adapt] | `{"mesh":{"generator":"box_2d","wall_layers":2}}` | `{"mesh":{"wall_layers":2}}` |
| am_periodic_x | adaptation | conflicts | `{"all":[{"path":"mesh.generator","op":"eq","value":"box_2d"},{"path":"mesh.periodic_x","op":"eq","value":true}]}` | `sim/adapt.rs::check` | `mesh.periodic_x` | a periodic pair is not available with [mesh.adapt] | `{"mesh":{"generator":"box_2d","periodic_x":true}}` | `{"mesh":{"periodic_x":true}}` |
| am_periodic_y | adaptation | conflicts | `{"all":[{"path":"mesh.generator","op":"eq","value":"box_2d"},{"path":"mesh.periodic_y","op":"eq","value":true}]}` | `sim/adapt.rs::check` | `mesh.periodic_y` | a periodic pair is not available with [mesh.adapt] | `{"mesh":{"generator":"box_2d","periodic_y":true}}` | `{"mesh":{"periodic_y":true}}` |
| am_section | adaptation | conflicts | `{"all":[{"path":"mesh.generator","op":"eq","value":"box_3d"},{"path":"mesh.box_3d.section","op":"in","value":["rectangles","triangles"]}]}` | `sim/adapt.rs::check` | `mesh.box_3d.section` | is not available with [mesh.adapt] | `{"mesh":{"generator":"box_3d","box_3d":{"section":"triangles"}}}` | `{"mesh":{"box_3d":{"section":"triangles"}}}` |
| am_transform | adaptation | conflicts | `{"path":"mesh.transform.rotate_z_deg","op":"not_in","value":[0,360,-360]}` | `sim/adapt.rs::check` | `mesh.transform.rotate_z_deg` | a mesh rotation is not available with [mesh.adapt] | `{"mesh":{"transform":{"rotate_z_deg":10.0}}}` | `{"mesh":{"transform":{"rotate_z_deg":-360.0}}}` |
| am_alg | adaptation | requires | `{"path":"solver.algorithm","op":"in","value":["simple","simplec"]}` | `sim/adapt.rs::check` | `solver.algorithm` | is not available with [mesh.adapt] | `{"solver":{"algorithm":"coupled"}}` | `{"solver":{"algorithm":"simple"}}` |
| am_register | adaptation | conflicts | `{"all":[{"path":"mesh.adapt.register","op":"non_empty"},{"not":{"path":"mesh.adapt.register","op":"name_in","value":"registers"}}]}` | `sim/adapt.rs::check` | `mesh.adapt.register` | unknown register | `{"mesh":{"adapt":{"register":"k"}},"registers":{"r":{}}}` | `{"mesh":{"adapt":{"register":"r"}},"registers":{"r":{}}}` |
| am_turbulence | adaptation | conflicts | `{"path":"turbulence.model","op":"in","value":["k_epsilon","k_omega_sst","spalart_allmaras","smagorinsky","wale","mixing_length","rsm","plugin"]}` | `sim/adapt.rs::check` | `turbulence.model` | a turbulence model is not available with [mesh.adapt] | `{"turbulence":{"model":"k_epsilon"}}` | `{}` |
| am_energy | adaptation | conflicts | `{"path":"energy.enabled","op":"eq","value":true}` | `sim/adapt.rs::check` | `energy.enabled` | the energy equation is not available with [mesh.adapt] | `{"energy":{"enabled":true}}` | `{}` |
| am_scalars | adaptation | conflicts | `{"any":[{"count":"scalars","op":"gt","value":0},{"count":"species","op":"gt","value":0}]}` | `sim/adapt.rs::check` | `scalars` | transported scalars is not available with [mesh.adapt] | `{"scalars":{"s":{}}}` | `{}` |
| am_chemistry | adaptation | conflicts | `{"path":"chemistry.model","op":"ne","value":"off"}` | `sim/adapt.rs::check` | `chemistry.model` | chemistry is not available with [mesh.adapt] | `{"chemistry":{"model":"finite_rate"}}` | `{}` |
| am_cht | adaptation | conflicts | `{"any":[{"count":"solids","op":"gt","value":0},{"path":"solver.frozen_flow","op":"eq","value":true},{"count":"boundaries","op":"gt","value":0,"where":{"path":"@.temperature","op":"eq","value":"convection"}}]}` | `sim/adapt.rs::check` | `solids` | conjugate heat transfer is not available with [mesh.adapt] | `{"boundaries":{"b":{"temperature":"convection"}}}` | `{}` |
| am_electric | adaptation | conflicts | `{"path":"electric.enabled","op":"eq","value":true}` | `sim/adapt.rs::check` | `electric.enabled` | the electric potential is not available with [mesh.adapt] | `{"electric":{"enabled":true}}` | `{}` |
| am_phase_change | adaptation | conflicts | `{"path":"phase_change.enabled","op":"eq","value":true}` | `sim/adapt.rs::check` | `phase_change.enabled` | phase change is not available with [mesh.adapt] | `{"phase_change":{"enabled":true}}` | `{}` |
| am_properties | adaptation | conflicts | `{"any":[{"path":"properties.viscosity.law","op":"ne","value":"constant"},{"path":"properties.conductivity.law","op":"ne","value":"constant"},{"path":"properties.specific_heat.law","op":"ne","value":"constant"}]}` | `sim/adapt.rs::check` | `properties` | temperature-dependent properties is not available with [mesh.adapt] | `{"properties":{"viscosity":{"law":"sutherland"}}}` | `{}` |
| am_radiation | adaptation | conflicts | `{"path":"radiation.model","op":"in","value":["rosseland","p1"]}` | `sim/adapt.rs::check` | `radiation.model` | radiation is not available with [mesh.adapt] | `{"radiation":{"model":"p1"}}` | `{}` |
| am_rheology | adaptation | conflicts | `{"any":[{"path":"rheology.model","op":"ne","value":"newtonian"},{"path":"rheology.shift","op":"ne","value":"none"}]}` | `sim/adapt.rs::check` | `rheology.model` | non-Newtonian rheology is not available with [mesh.adapt] | `{"rheology":{"model":"power_law"}}` | `{}` |
| am_sources | adaptation | conflicts | `{"count":"sources","op":"gt","value":0}` | `sim/adapt.rs::check` | `sources` | momentum sources is not available with [mesh.adapt] | `{"sources":{"s":{"type":"porous"}}}` | `{}` |
| am_components | adaptation | conflicts | `{"count":"components","op":"gt","value":0}` | `sim/adapt.rs::check` | `components` | lumped components is not available with [mesh.adapt] | `{"components":{"c":{"type":"fan"}}}` | `{}` |
| am_zone_sources | adaptation | conflicts | `{"count":"zone_sources","op":"gt","value":0}` | `sim/adapt.rs::check` | `zone_sources` | zone sources is not available with [mesh.adapt] | `{"zone_sources":{"z":{}}}` | `{}` |
| am_particles | adaptation | conflicts | `{"path":"particles.enabled","op":"eq","value":true}` | `sim/adapt.rs::check` | `particles.enabled` | particle tracking is not available with [mesh.adapt] | `{"particles":{"enabled":true}}` | `{}` |
| am_mixing_plane | adaptation | conflicts | `{"path":"mixing_plane.enabled","op":"eq","value":true}` | `sim/adapt.rs::check` | `mixing_plane.enabled` | a mixing plane is not available with [mesh.adapt] | `{"mixing_plane":{"enabled":true}}` | `{}` |
| am_statistics | adaptation | conflicts | `{"path":"statistics.enabled","op":"eq","value":true}` | `sim/adapt.rs::check` | `statistics.enabled` | statistics is not available with [mesh.adapt] | `{"statistics":{"enabled":true}}` | `{}` |
| am_dynamic_mesh | adaptation | conflicts | `{"path":"dynamic_mesh.enabled","op":"eq","value":true}` | `sim/adapt.rs::check` | `dynamic_mesh.enabled` | a moving mesh is not available with [mesh.adapt] | `{"dynamic_mesh":{"enabled":true}}` | `{}` |
| am_density | adaptation | conflicts | `{"path":"fluid.density","op":"in","value":["ideal_gas","real_gas"]}` | `sim/adapt.rs::check` | `fluid.density` | a variable density is not available with [mesh.adapt] | `{"fluid":{"density":"ideal_gas"}}` | `{}` |
| am_multiphase | adaptation | conflicts | `{"path":"multiphase.enabled","op":"eq","value":true}` | `sim/adapt.rs::check` | `multiphase.enabled` | multiphase flow is not available with [mesh.adapt] | `{"multiphase":{"enabled":true}}` | `{}` |
| am_udf | adaptation | conflicts | `{"count":"udf","op":"gt","value":0}` | `sim/adapt.rs::check` | `udf` | a user function is not available with [mesh.adapt] | `{"udf":{"f":{}}}` | `{}` |
| am_body_force | adaptation | conflicts | `{"path":"physics.body_force","op":"vec_nonzero"}` | `sim/adapt.rs::check` | `physics.body_force` | a body force is not available with [mesh.adapt] | `{"physics":{"body_force":[1.0,0.0,0.0]}}` | `{"physics":{"body_force":[0.0,0.0,0.0]}}` |
| am_bulk_velocity | adaptation | conflicts | `{"path":"solver.bulk_velocity","op":"ne","value":0}` | `sim/adapt.rs::check` | `solver.bulk_velocity` | a bulk-velocity driver is not available with [mesh.adapt] | `{"solver":{"bulk_velocity":1.0}}` | `{}` |
| am_limiter | adaptation | conflicts | `{"path":"solver.linear_upwind_limiter","op":"ne","value":"none"}` | `sim/adapt.rs::check` | `solver.linear_upwind_limiter` | a linear-upwind limiter is not available with [mesh.adapt] | `{"solver":{"linear_upwind_limiter":"barth_jespersen"}}` | `{}` |
| am_periodic_gradient | adaptation | conflicts | `{"path":"solver.periodic_gradient","op":"eq","value":"partner_cell"}` | `sim/adapt.rs::check` | `solver.periodic_gradient` | the partner-cell periodic gradient is not available with [mesh.adapt] | `{"solver":{"periodic_gradient":"partner_cell"}}` | `{}` |
| am_velocity_correction | adaptation | conflicts | `{"path":"solver.velocity_correction","op":"eq","value":"face_flux"}` | `sim/adapt.rs::check` | `solver.velocity_correction` | the face-flux velocity correction is not available with [mesh.adapt] | `{"solver":{"velocity_correction":"face_flux"}}` | `{}` |
| am_simplec_compensation | adaptation | conflicts | `{"path":"solver.simplec_boundary_compensation","op":"eq","value":true}` | `sim/adapt.rs::check` | `solver.simplec_boundary_compensation` | the SIMPLEC boundary compensation is not available with [mesh.adapt] | `{"solver":{"simplec_boundary_compensation":true}}` | `{}` |
| am_pressure_interpolation | adaptation | conflicts | `{"path":"solver.pressure_interpolation","op":"ne","value":"linear"}` | `sim/adapt.rs::check` | `solver.pressure_interpolation` | a pressure interpolation other than linear is not available with [mesh.adapt] | `{"solver":{"pressure_interpolation":"skew_corrected"}}` | `{}` |
| am_pseudo_mode | adaptation | conflicts | `{"path":"solver.pseudo_mode","op":"ne","value":"off"}` | `sim/adapt.rs::check` | `solver.pseudo_mode` | pseudo-time stepping is not available with [mesh.adapt] | `{"solver":{"pseudo_mode":"auto"}}` | `{}` |
| am_pseudo_control | adaptation | conflicts | `{"path":"solver.pseudo_control","op":"ne","value":"off"}` | `sim/adapt.rs::check` | `solver.pseudo_control` | the pseudo-time-step controller is not available with [mesh.adapt] | `{"solver":{"pseudo_control":"ser2"}}` | `{}` |
| am_residual_norm | adaptation | conflicts | `{"path":"solver.residual_norm","op":"ne","value":"reference"}` | `sim/adapt.rs::check` | `solver.residual_norm` | a residual norm other than reference is not available with [mesh.adapt] | `{"solver":{"residual_norm":"scaled"}}` | `{}` |
| am_component_diagonal | adaptation | conflicts | `{"path":"solver.component_diagonal","op":"eq","value":"corrected"}` | `sim/adapt.rs::check` | `solver.component_diagonal` | the corrected component diagonal is not available with [mesh.adapt] | `{"solver":{"component_diagonal":"corrected"}}` | `{}` |
| am_initial | adaptation | conflicts | `{"path":"initial.method","op":"ne","value":"uniform"}` | `sim/adapt.rs::check` | `initial.method` | an initial method other than uniform is not available with [mesh.adapt] | `{"initial":{"method":"potential"}}` | `{}` |
| am_convergence | adaptation | conflicts | `{"count":"convergence","op":"gt","value":0}` | `sim/adapt.rs::check` | `convergence.c` | a convergence condition | `{"convergence":{"c":{}}}` | `{}` |
| am_velocity_expression_x | adaptation | conflicts | `{"count":"boundaries","op":"gt","value":0,"where":{"path":"@.velocity_expression_x","op":"non_empty"}}` | `sim/adapt.rs::check` | `boundaries.b.velocity_expression_x` | a velocity expression is not available with [mesh.adapt] | `{"boundaries":{"b":{"velocity_expression_x":"1"}}}` | `{"boundaries":{"b":{}}}` |
| am_velocity_expression_y | adaptation | conflicts | `{"count":"boundaries","op":"gt","value":0,"where":{"path":"@.velocity_expression_y","op":"non_empty"}}` | `sim/adapt.rs::check` | `boundaries.b.velocity_expression_y` | a velocity expression is not available with [mesh.adapt] | `{"boundaries":{"b":{"velocity_expression_y":"1"}}}` | `{"boundaries":{"b":{}}}` |
| am_velocity_expression_z | adaptation | conflicts | `{"count":"boundaries","op":"gt","value":0,"where":{"path":"@.velocity_expression_z","op":"non_empty"}}` | `sim/adapt.rs::check` | `boundaries.b.velocity_expression_z` | a velocity expression is not available with [mesh.adapt] | `{"boundaries":{"b":{"velocity_expression_z":"1"}}}` | `{"boundaries":{"b":{}}}` |
| am_velocity_udf | adaptation | conflicts | `{"count":"boundaries","op":"gt","value":0,"where":{"path":"@.velocity_udf","op":"non_empty"}}` | `sim/adapt.rs::check` | `boundaries.b.velocity_udf` | a user-function velocity is not available with [mesh.adapt] | `{"boundaries":{"b":{"velocity_udf":"f"}}}` | `{"boundaries":{"b":{}}}` |
| am_marangoni | adaptation | conflicts | `{"count":"boundaries","op":"gt","value":0,"where":{"path":"@.velocity","op":"eq","value":"marangoni"}}` | `sim/adapt.rs::check` | `boundaries.b.velocity` | a Marangoni stress is not available with [mesh.adapt] | `{"boundaries":{"b":{"velocity":"marangoni"}}}` | `{"boundaries":{"b":{"velocity":"symmetry"}}}` |
| am_bc_kind | adaptation | conflicts | `{"count":"boundaries","op":"gt","value":0,"where":{"path":"@.bc_kind","op":"ne","value":"none"}}` | `sim/adapt.rs::check` | `boundaries.b.bc_kind` | a boundary-condition catalogue entry is not available with [mesh.adapt] | `{"boundaries":{"b":{"bc_kind":"outflow"}}}` | `{"boundaries":{"b":{"bc_kind":"none"}}}` |
| cf_alg | cosim | requires | `{"path":"solver.algorithm","op":"in","value":["piso","pimple"]}` | `cosim_case.rs::check` | `solver.algorithm` | a co-simulation fluid participant needs | `{"solver":{"algorithm":"simplec"}}` | `{"solver":{"algorithm":"pimple"}}` |
| cf_corrector_control | cosim | conflicts | `{"path":"solver.corrector_control","op":"eq","value":"adaptive"}` | `cosim_case.rs::check` | `solver.corrector_control` | the adaptive corrector count is not supported | `{"solver":{"corrector_control":"adaptive"}}` | `{}` |
| cf_dynamic_mesh | cosim | conflicts | `{"path":"dynamic_mesh.enabled","op":"eq","value":true}` | `cosim_case.rs::check` | `dynamic_mesh.enabled` | the co-simulation fluid participant moves the mesh itself | `{"dynamic_mesh":{"enabled":true}}` | `{}` |
| cf_adapt | cosim | conflicts | `{"path":"mesh.adapt","op":"ne","value":null}` | `cosim_case.rs::check` | `mesh.adapt` | mesh adaptation is not available for a co-simulation | `{"mesh":{"adapt":{}}}` | `{}` |

A real number compared with 1 or 0 by `ne` differs from the code's tolerance of 1e-12 inside that tolerance only; the
rotation condition knows the multiples 0, 360 and -360 degrees, which are all that the schema's range holds.

## Checks (rule 14)

Release profile, target folder `target` in the scratch folder, `CARGO_BUILD_JOBS=2`. New test
`crates/rcfd-api/tests/feature_registry_f1111.rs`. Each registered run is made once.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| Z1 | c1 | `z1_`: the 14 features of group F-1111 and `overset` have a `checked_by`; the two lists hold the registered ids; every one is merged and seeded; `schema_problems` and `reference_problems` of the registry | 14 + 1 features, 125 + 10 conditions, 0 problems | acceptance ("as group 1"); ADR 0963 Z1 | 0 | exact | code verification |
| Z2 | c2 | `z2_`: each condition on its two seeds: the feature is on, the registry fires exactly where the check refuses, and that is where the table says | 270 of 270 | acceptance, at least two per condition; ADR 0963 Z2 | 270 | exact | code verification |
| Z2b | c2 | `z2b_`: every condition of a feature on every seed of that feature: registry and check equal | 7154 of 7154 | acceptance, "exactly where" | 7154 | exact | code verification |
| Z3a | c3 | `z3a_`: each of the 15 features at its default in the inventory's flow case files | at least 1 file each | ADR 0963 Z3a | all but one file | exact | unchanged default output |
| Z3b | c3 | `z3b_`: violations of the 15 features on the inventory's flow cases, all of which the code accepts | 0 | acceptance, "exactly where" | 0 | exact | code verification |
| Z4 | c4 | `z4_`: on and off through the switch in each TOML flow case file, by `switch_set`/`switch_restore` or, for an absent switch, `table_switch_set`/`table_switch_restore`; a feature already on is not tried | 0 failures, at least 1 round trip per feature | acceptance ("as group 1"); ADR 0963 Z4 | 0 | exact | code verification |
| Z5 | c5 | `z5_`: the catalogue's mesh need of the 11 features of D4 has the property and function of its row, and `overset` and the three periodic switches have a need | 15 of 15 | acceptance, "the mesh properties each needs" | 15 | exact | code verification |
| V1 | c1 | `v1_`: `validate_case::validate` on a small correct sliding case: VC200 diagnostics at a path under `mesh.sliding`; the same case with `pressure.turning_walls = ["nope"]` | 0; exactly 1 | D3; acceptance, "attachment" | 0; 1 | exact | code verification |
| N1 | rule 16 | `n1_`: six wrong inputs: a requirement read as a conflict agrees on 0 of 2 seeds; a condition of another group's feature, a duplicate id and an unknown key are refused by name; an on edit that changes nothing and a restore that keeps the probe are reported | 6 of 6 | ADR 0963 N1z | 6 | exact | code verification |
| A3b | c7 | `feature_registry_f1108` whole, `a3b_` in it | pass; problems 0 | the item's note; ADR 0947 A3b | 0 | exact | code verification |
| E1 | c6 | rcfd-api `feature_registry_f1109`, `_f1109_restore`, `_f1110`, `_f1112`, `_f1113`, `_f1140`, `_f1230`, `planar_pair_tools_f1147`, `analysis_setup_f1123`, `case_schema_page`, `solid_rigid_modes_f1080`, and the `validate_case_*` files of rcfd-api | pass, unedited | rule 2 | pass | exact | unchanged default output |
| E2 | c6 | rcfd-mcp `list_features_f1026`, `list_features_f1114`, `overset_features_f312`, `validate_case_f1032`, `validate_case_corrected_f1032`, `validate_case_feature_rules_f1116`, `rotor_rules_f1033`, `project_list_f270`, `tool_list_f275` | pass, unedited | rule 2 | pass | exact | unchanged default output |
| L6 | c6 | L6 of `list_features_f1026` in E2's run | largest page under 36,000 bytes | ADR 0989 D6; the brief | 35,510 | 1.01 | code verification |
| S1 | c6 | the entries of `list_features` at BASE (`s1_print_the_entries`, run before the code) and at HEAD, those of features outside the 12 this ADR changes or completes (`overset` and the 11 of group F-1111) | 58 of 58 lines equal | acceptance, defaults | 58 | exact | unchanged default output |
| B1 | c6 | `baseline_hashes`, `case_hashes_w48u`; the ignored `w48v_case_hashes` at BASE and at HEAD | pass, files unedited; equal lines | acceptance; rule 3 | equal | exact | unchanged default output |
| G1 | c6 | `git diff --name-status` BASE to HEAD | only `feature_registry.json`, `features.rs`, `feature_catalogue.rs`, the new test and its patch, this ADR, the proposal | rule 3; the brief | 7 files | exact | unchanged default output |
| P1 | rule 7 | `scripts/fmt_check.py rcfd-api`; clippy of rcfd-api `--all-targets -- -D warnings`; `--lib` of rcfd-api; rcfd-cli `docs_site`; `roadmap_proposals.py check`; `git apply --check` of every tracked `*.mutation.patch`; `process_report.py --check` | exit 0 each, 0 patches that do not apply; of the process report only `docs/adr/index.md` not current | rules 7, 9, 16 | as stated | exact | code verification |
| GATE | rule 7 | one hosted run of `gate.yml` on `gate/f1111-registry-motion-coupling`, read by the lead | no failed test | the brief | pass | exact | unchanged default output |

**H1, a record without a limit:** `mx_alg` entered for one run of `feature_registry_f1230`; the numbers of K2 and K3 are
written down for question 1.

### Mutations (rule 16)

Applied in the worktree by a script that finds the original text once and takes it back by the same script, after the
commit of the code; the tree is shown clean afterwards. Not on a scratch copy, so that one build folder serves; as ADR
1238 did.

| Id | Mutation | Must fail |
|---|---|---|
| M1 | `ly_layers` fires below 3 layers instead of 2 (the committed patch `feature_registry_f1111.mutation.patch`) | Z2 |
| M2 | the attachment of `sliding` back to `mesh.sliding.rotor_walls` | V1 |
| M3 | the call that merges `conditions_f1111_overset` left out | Z1 |
| M4 | the property of `layering` in `MESH_NEEDS` none | Z5 |
| M5 | `am_section` without its `box_3d` clause | Z2 |

## Decision rule

**done** if every check above is met in its registered run without an amendment, each mutation is caught by its named
check, and every refusal of the group that D1 covers is entered, `mx_alg` among them. **partial** if a check missed or a
part is held. As `mx_alg` is held, the outcome of this registration is **partial** at best, unless the maintainer answers
question 1 with an approval before the end. A miss is recorded with its number and kept as a `*_known_miss` record (rule 2).

## Not covered

- `mx_alg` (above) and the coupled case (F-404).
- Refusals that the grammar cannot state: the keys of a boundary that a value names (the velocity, pressure and bc kind of
  the mixing plane's patches; the velocity of following and resting walls), the kind, region and axis of the motion that
  `mesh.sliding.motion` names, a field register of the adaptation, an odd `mesh.ny` of the planar pair, an expression of
  blanks only.
- Refusals that need the mesh read: unknown patches (VC200 has them), the joins of periodic and interface pairs, equality of
  the case's mesh with the layer stack.
- Refusals on a feature's own keys only; they stay with `checked_by`.

## Open questions for the maintainer

1. `mx_alg` breaks K2 and K3 of `feature_registry_f1230.rs`. (a) Approve an edit of those two tests that reads the one
   conflict of F-1230 instead of all conditions of `mixing_plane`, and enter `mx_alg`; (b) leave it out for good. Not taken:
   it edits an existing test. Recommendation (a).
2. The coupled case. (a) Enter it with F-404, whose table the acceptance names; (b) give the registry a `setup` case kind
   for F-1123's `analysis.mode`, which changes R2 of `list_features_f1114.rs`. Recommendation (a).
3. `remeshing`, `periodic_pairs` and `interface_pairs` as features of their own. Taken as recommended, on the maintainer's
   standing instruction of 2026-11-11 (take the recommendation): the goal names the pairs.

## Amendment 1 (2026-12-21): the binaries beside rcfd-mcp, and two failures looked at on the base

Written after the first run of E1 and E2 at the code commit, before any run named here. No limit changes.

- **E2, a defective set-up.** `validate_case_f1032` (5 of 6 tests) and `validate_case_corrected_f1032` (9 of 11) stopped
  in `common::binaries` with "rcfd-runner.exe missing": they need `rcfd` and `rcfd-runner` beside `rcfd-mcp`, and the
  registration did not name that build. Corrected set-up: `cargo build --release -p rcfd-cli -p rcfd-runner -p rcfd-mcp`,
  then these two files whole, once. The first run stays recorded as it was.
- **E1, two failures.** `z3c_solid_files_accepted_and_no_violation` of `feature_registry_f1112` and of
  `feature_registry_f1113` fail: 71 of 72 solid case files accepted (limit all). The refused file is
  `crates/rcfd-api/tests/solid_rigid_modes_f1080/sd09.toml`, "analysis.free_free: applies to type = modal", a file of
  F-1080 (ADR 1252) that main already holds. New check **E1b**: the same two test files with `feature_registry.json`,
  `features.rs` and `feature_catalogue.rs` taken back to BASE. If they fail in the same way there, the failures are not of
  this work; E1 stays missed as registered, and is reported so.

## Addendum 1 (2026-12-21): results

Commits: the registration alone first, then the code with its test, amendment 1, and this addendum with the
committed mutation and the proposal. The registered run of every row was made at the code commit, except where stated.

| Id | Limit | Measured | Met |
|---|---|---|---|
| Z1 | 14 + 1 features, 125 + 10 conditions, 0 problems | 15, 135, 0 | met |
| Z2 | 270 of 270 | 270 of 270 | met |
| Z2b | 7154 of 7154 | 7154 of 7154, the registry fires in 143 | met |
| Z3a | at least 1 file each | 25 flow case files; `periodic_x` 22, `adaptation` 24, the other 13 features 25 | met |
| Z3b | 0 | 0 violations in 25 files, features on 4 times | met |
| Z4 | 0 failures, at least 1 per feature | 371 round trips byte-equal, 0 failures, 4 already on; at least 22 per feature | met |
| Z5 | 15 of 15 | 15 of 15 | met |
| V1 | 0; exactly 1 | 0; 1 | met |
| N1 | 6 of 6 | 6 of 6 | met |
| A3b | problems 0 | 73 features, 35 with attachments, 465 conditions, 538 references, problems 0; the file 6 passed, 1 ignored record | met |
| E1 | pass | 12 of 14 rcfd-api files pass; `z3c_` of `feature_registry_f1112` and of `feature_registry_f1113` fail (71 of 72 solid files accepted) | **missed** |
| E1b | the same at BASE | the same two tests fail with the same numbers with the three files at BASE | not of this work |
| E2 | pass | first run: 7 files pass, `validate_case_f1032` and `validate_case_corrected_f1032` stopped for a missing binary; with the set-up of amendment 1: 6 and 11 passed | met by the corrected run |
| L6 | under 36,000 bytes | 35,852 bytes; pages 35,488, 33,465, 35,852 and 23,732; largest entry 26,310 | met |
| S1 | 58 of 58 | 58 of 58 equal (62 of all 70; the 8 that differ are of group F-1111) | met |
| B1 | pass, unedited; equal lines | `baseline_hashes` 3 passed, 1 ignored record; `case_hashes_w48u` 1 passed; `w48v_case_hashes` prints the same 41 lines at BASE and HEAD | met |
| G1 | the 7 files | the 7 files, no other | met |
| P1 | exit 0 each | fmt 376 target files, no difference; clippy no warning; `--lib` 161 passed; with this addendum in the tree: `docs_site` 2 passed, the proposal check exit 0, 0 of 359 patches do not apply, the process report names `docs/adr/index.md` only | met |
| GATE | no failed test | not read when this was written (WAITING ON GATE) | pending |

L6 came nearer to the limit than estimated (35,852 against 35,510) because the texts of D4 were not in the estimate. The
paging ends a page before 36,000 bytes, so the limit cannot be passed by more entries, only by one entry that large.

**The miss of E1.** Cause: `sd09.toml` of F-1080 (ADR 1252) is a file that is refused on purpose, and it lies in the
folder tree that `z3c_` of the two older tests reads, whose limit is "all accepted". Main has the failure at BASE. This
work edits neither the tests nor the file. It is question 4.

**H1.** With `mx_alg` entered: K2 18 of 36 agree, fires in 20; K3 16 violations in 24 cases, as computed by hand. Both
fail. The entry was taken out again.

| Id | Caught by | What it printed |
|---|---|---|
| M1 | Z2 (and Z2b) | 269 of 270; `ly_layers` holds: registry true, check false |
| M2 | V1 | 1 VC200 under `mesh.sliding` on the correct case: the wrong report of D3, seen |
| M3 | Z1 (and Z2, Z2b) | 10 problems; 250 of 270 |
| M4 | Z5 | 14 of 15 |
| M5 | Z2 (and Z2b) | 269 of 270; `am_section` holds: registry true, check false |

Deviations: amendment 1. The mutations ran in the worktree, applied and taken back, as registered. Not run: the whole
crates' integration suites (rule 7).

Size (agent), actual: partial; 0; 1; 4; about 700000

**Decision by the registered rule: partial.** `mx_alg` is held (question 1), and E1 missed by a failure that main has at
BASE. Everything else is met; GATE is pending, and the same two `z3c_` tests are expected to fail in it.

## Open questions for the maintainer (addendum 1)

Questions 1 to 3 stand as above, question 3 taken as recommended. One is new:

4. `z3c_` of `feature_registry_f1112.rs` and `feature_registry_f1113.rs` fail on main since F-1080 brought `sd09.toml`.
   (a) Give that file an ending the two walks do not read, in the folder and test of F-1080; (b) let the two tests leave
   out files that are refused on purpose. Either edits existing test material, so it is not taken. Recommendation (a).

## For the lead: roadmap entries

Status proposed: partial.

> Note: ADR 1266, 2026-12-21, partial: the feature registry holds mesh motion, interfaces and coupling (14 features of group F-1111, with remeshing, periodic_pairs and interface_pairs new, and overset) with 135 conditions taken from today's checks; on 270 of 270 seeds and 7154 of 7154 cross comparisons the registry fires exactly where the check refuses; each feature has its mesh property (layer stack, lattice, interface blocks, patches); ADR 0947's A3b met on 73 features (0 problems); defaults keep their bits; the wrong unknown-region report on a correct sliding case is gone.

> Gap: the mixing plane's algorithm requirement (mx_alg) is held: it breaks K2 and K3 of feature_registry_f1230.rs, whose edit needs the maintainer's approval (ADR 1266 question 1); the coupled case is not entered, since F-404's [solid] table is not in the schema (question 2).
