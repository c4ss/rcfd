# ADR 0963: F-1110 registration: the requirements and conflicts of the features attached to zones and patches in the feature registry, taken from the checks the code makes today, with seeded agreement, the MRF surface of revolution as a mesh property and an on-and-off round trip of the case text

Status: **REGISTERED 2026-11-30, written before any code of F-1110 and before any run of its checks.** Before this text
nothing of F-1110 was written in the repository and nothing was run; the code was read (below). Results go in the addenda
at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1110-registry-zone-features.md` ([the brief](briefs/f1110-registry-zone-features.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1110-registry-zone-features`,
at the brief's commit bb892a3e (equal to `origin/main` when this was written). Scratch folder
`E:/projects/cfd/w49i-work/f1110-registry-zone-features-scratch`. Parent: the plan
[ADR 0942](0942-retiring-the-mesh-generator-enumeration-build-tools-feature-toggles-and-region-roles-plan.md) (key
`registry-group-flow-zone-features`, its A5); the registry of
[ADR 0947](0947-f1108-registration-feature-registry-data-file-and-its-schema-checks.md) and
[ADR 0955](0955-f1108-registration-adr-0947-checks-run-unamended.md); group 1 in
[ADR 0956](0956-f1109-registration-flow-model-requirements-and-conflicts-from-the-checks.md) and
[ADR 0960](0960-f1109-registration-switch-restore-and-adr-0956-checks-again.md), whose form this registration follows.

Size (agent): done; 0; 0; 2; 420000

## The item

The acceptance of F-1110, as `docs/roadmap.json` holds it (read with a script at bb892a3e) and as the brief quotes it,
equal:

> Every limit not stated here is registered in the ADR before the run. As group 1, for porous, rotating_frame, mrf (its surface-of-revolution requirement as a mesh property), acceleration, actuator_disk, lorentz, zone_sources, solids and thermal_interfaces, regions of F-216 and the boundary condition kinds with the patch kinds each takes. Defaults keep their bits: a case, mesh or call that does not use the new capability gives the bytes it gave before, and baseline_hashes.rs and the case and mesh hash tables pass unedited.

"As group 1" reads the clauses of F-1109's acceptance (ADR 0956) for this group: **c1** each feature of the group is in
the registry with its switch, attachment, requirements and conflicts, taken from the checks the code makes today and cited
by file and function, mrf's surface-of-revolution requirement as a mesh property; **c2** for each feature, on at least two
seeded cases per requirement and per conflict, the registry's rule fires exactly where the existing check refuses; **c3**
every case file of the inventory that has the feature at its default gives the same bits; **c4** turning the feature on
and off through the registry's switch leaves a case text byte-equal to the original; **c5** the boundary condition kinds
with the patch kinds each takes; **c6** defaults keep their bits, `baseline_hashes.rs` and the case and mesh hash tables
pass unedited.

The group is the 12 features whose `group` is `F-1110` in `crates/rcfd-api/rules/feature_registry.json` (F-1108): porous,
rotating_frame, mrf, acceleration, actuator_disk, lorentz, zone_sources, regions, cht_solids (the acceptance's "solids"),
thermal_interfaces, components and boundary_conditions. `components` (F-113, a cell-zone feature) is not named in the
acceptance; the data file puts it in this group, and it is covered here as the data file has it.

## What was read

AGENTS.md, the rules (version 6) and the brief, in full. ADR 0942: A5 and A6, the stage table and the item notes. ADR 0956
in full and ADR 0960 in full. The acceptance and note of F-1110 in `docs/roadmap.json` (by a script). Code at bb892a3e:

- `crates/rcfd-api/src/features.rs` in full; `crates/rcfd-api/rules/feature_registry.json` lines 1 to 8, 118 to 128 and the
  12 group entries (by a script); the three committed patches `feature_registry_f1108.mutation.patch`,
  `feature_registry_f1109.mutation.patch` and `feature_registry_f1109_restore.mutation.patch`.
- `crates/rcfd-api/tests/feature_registry_f1108.rs` lines 1 to 420 (A1 to A5, N1, the `edited` texts);
  `feature_registry_f1109.rs` lines 1 to 130, 930 to 1047 and 1255 to 1300 (helpers, G1, N1's `edited` texts);
  `feature_registry_f1109_restore.rs` lines 1 to 228 and 295 to 420 (helpers, the round trip, G4r, N1r).
- `crates/rcfd-api/src/rules.rs` lines 1 to 60 and 430 to 580 (the F-240 grammar and its evaluation: `name_in` takes a
  path string whose object's keys hold the name; a `$mesh.` path missing from the context is false; `mesh_context`, lines
  798 to 800, is the serialised quality report).
- The checking functions of the group, read directly: `sources.rs` in full (`check`, `check_zone`, `zone_cells`,
  `Sources::from_case`); `zone_sources.rs` lines 1 to 300 (`check`, `ZoneSources::from_case`); `regions.rs` in full;
  `cht.rs` lines 26 to 520 (`check`, `convection_patches`, `enabled`, the start of `ChtModel::from_case`); `lumped.rs` lines
  1 to 215 (`check`); `bc_cat.rs` lines 1 to 470 (`KINDS`, `check`, the start of `Catalogue::from_case`); `sim.rs` lines
  1424 to 1446 and 1545 to 1600 and 1800 to 1825 (`Simulation::new`, the boundary loop of `from_geometry`); the `enabled`
  predicates of `comp.rs`, `vd.rs`, `radiation.rs`, `rheology.rs`, `lumped.rs`, `properties.rs`, `turb.rs` (and
  `is_rsm`, `model_key`); `scalars.rs::balance_of`; `registers.rs::names`.
- `crates/rcfd-fv/src/sources.rs` lines 175 to 212 (`MrfZone::worst_non_axisymmetry`); `crates/rcfd-mesh/src/mesh.rs`
  lines 10 to 35 (`PatchKind`); `crates/rcfd-mesh/src/gen.rs` lines 250 to 265 (the 2-D cavity's patches `lid` and `walls`
  of kind wall, `frontAndBack` of kind empty); `crates/rcfd-api/tests/mrf.rs` lines 1 to 130 and 540 to 600 (the annulus
  set-up and the radially cut box that M7 refuses).
- The schema defaults and allowed values of every key a condition reads (`schema.rs`: `physics` 338 to 350, `energy`
  399 to 404, `initial.method` 383, `boundaries` 591 to 840, `solver.algorithm` 866, `time_advance` 1270, `sources`
  2100 to 2180, `components` 2185 to 2290; `zone_sources.rs::schema`, `regions.rs::schema`, `cht.rs::solids_schema`; the
  `components` zone takes `all`, `box` and `cell_zone` only).
- `crates/rcfd-api/rules/setup_rules.json` lines 6 to 14 (SV001, SV002); a grep of `PatchKind::` over `crates/rcfd-api/src`
  (14 files) and of the patch names of the inventory's TOML files.

**Arithmetic beforehand.** The conditions of D2 number 58 (the six source features 3 each and mrf 2 and rotating_frame 1
and lorentz 1 more, so 22; zone_sources 5; regions 4; cht_solids 12; thermal_interfaces 3; components 5;
boundary_conditions 7), so Z2 runs 116 seeds. ADR 0960 found 25 TOML flow case files in the inventory, so Z4 makes an
estimated 300 round trips (12 features each). A grep of the inventory's TOML files (`cases/`, the two example projects,
the crates' `tests/fixtures/`) finds a `[boundaries.*]` table in every case file, so `boundary_conditions` is at its
default in an estimated 0 of them. No published source is needed: the registry is data about the code's own keys and
checks, compared with the code's own output. No vendor document was read or used (rule 4).

## Design

**D1. What a requirement or conflict is.** As ADR 0956 D1: a refusal that the feature's checking function emits while the
feature is on and that depends on a setting outside the feature's own entry: another feature's switch, a key of `solver`,
`physics`, `energy`, `initial`, `fluid`, `electric`, `rheology`, `properties`, `radiation`, `turbulence` or
`dynamic_mesh`, or a count of entries of another collection (an entry's key naming an entry of another collection is such
a count, by `name_in`). A refusal gated by the entry's own keys carries that gate inside the condition (a count with a
`where`). Refusals on an entry's own keys only stay with `checked_by`. `enforced_by` is `<file>::<fn>` of the function
that emits the diagnostic. A mesh property is a `$mesh.` path of a mesh context (D4).

**D2. The conditions**, each cited by the line of the `if` that refuses (or, for a refusal inside a list, of its entry).
TURB = `k_epsilon`, `k_omega_sst`, `spalart_allmaras`, `smagorinsky`, `wale`, `mixing_length`, `rsm`, `plugin`
(`turb.rs::enabled`). SRC = the six source features porous, rotating_frame, mrf, acceleration, actuator_disk, lorentz with
the id prefixes `po`, `rf`, `mr`, `ac`, `ad`, `lo`; a source feature is on when an entry of `sources` has its `type`.
VD = `fluid.density` ideal_gas or real_gas (`vd.rs::enabled`); a property law on = any of `properties.viscosity.law`,
`.conductivity.law`, `.specific_heat.law` not constant (`properties.rs::enabled`); rheology on = `rheology.model` not
newtonian or `rheology.shift` not none (`rheology.rs::enabled`). ZOK = neither algorithm compressible or coupled nor VD
(`zone_sources.rs::check` line 140 `continue`s before the entry's other checks). A REG entry = an entry with `zone`
register whose `register` names no `registers` entry (`sources.rs::check_zone`, line 316).

| Id | Feature | Kind | Condition | Enforced by (line) | Diagnostic path |
|---|---|---|---|---|---|
| po_alg, rf_alg, mr_alg, ac_alg, ad_alg, lo_alg | SRC | requires | algorithm simple, simplec, piso or pimple | `sources.rs::check` (65) | `sources.<n>.type` |
| po_fractional, rf_fractional, mr_fractional, ac_fractional, ad_fractional, lo_fractional | SRC | conflicts | algorithm piso or pimple and `solver.time_advance` fractional_step | `sources.rs::check` (86) | `sources.<n>.type` |
| po_register, rf_register, mr_register, ac_register, ad_register, lo_register | SRC | conflicts | a REG source of the feature's type | `sources.rs::check_zone` (316, called at 100) | `sources.<n>.register` |
| mr_steady | mrf | requires | algorithm neither piso nor pimple | `sources.rs::check` (75) | `sources.<n>.type` |
| rf_piso | rotating_frame | conflicts | algorithm piso | `sources.rs::check` (80) | `sources.<n>.type` |
| lo_electric | lorentz | conflicts | `electric.enabled` | `sources.rs::check` (250) | `sources.<n>.type` |
| mr_revolution | mrf | requires | the mesh property `$mesh.mrf_non_axisymmetry` (D4) at or below 1e-6 | `sources.rs::from_case` (480) | `sources.<n>.zone` |
| zs_alg | zone_sources | conflicts | ZOK does not hold | `zone_sources.rs::check` (140) | `zone_sources.<n>` |
| zs_energy | zone_sources | conflicts | ZOK, an entry with `target` temperature, and energy off | `zone_sources.rs::check` (150) | `zone_sources.<n>.target` |
| zs_radiation | zone_sources | conflicts | ZOK, an entry with `target` temperature, and `radiation.model` rosseland or p1 | `zone_sources.rs::check` (162) | `zone_sources.<n>.target` |
| zs_target | zone_sources | conflicts | ZOK and an entry whose `target` is not temperature and names no `scalars` and no `species` entry | `zone_sources.rs::check` (173) | `zone_sources.<n>.target` |
| zs_register | zone_sources | conflicts | ZOK and a REG entry | `sources.rs::check_zone` (316, called at `zone_sources.rs` 201) | `zone_sources.<n>.register` |
| rg_turbulence | regions | conflicts | an entry with `turbulence` laminar, and `turbulence.model` not in TURB | `regions.rs::check` (65) | `regions.<n>.turbulence` |
| rg_rsm | regions | conflicts | a laminar entry, and `turbulence.model` rsm or plugin | `regions.rs::check` (70) | `regions.<n>.turbulence` |
| rg_viscosity | regions | conflicts | a laminar entry, and rheology on or `properties.viscosity.law` not constant | `regions.rs::check` (76) | `regions.<n>.turbulence` |
| rg_register | regions | conflicts | a REG entry | `sources.rs::check_zone` (316, called at `regions.rs` 54) | `regions.<n>.register` |
| cs_scalars | cht_solids | conflicts | a `scalars` or `species` entry | `cht.rs::check` (200) | `scalars` |
| cs_properties | cht_solids | conflicts | a property law on | `cht.rs::check` (208) | `properties` |
| cs_radiation | cht_solids | conflicts | `radiation.model` rosseland or p1 | `cht.rs::check` (213) | `radiation.model` |
| cs_turbulence | cht_solids | conflicts | `turbulence.model` not laminar | `cht.rs::check` (218) | `turbulence.model` |
| cs_compressible | cht_solids | conflicts | algorithm compressible, or VD | `cht.rs::check` (223) | `compressible` |
| cs_components | cht_solids | conflicts | a `components` entry | `cht.rs::check` (227) | `components` |
| cs_coupled_frozen | cht_solids | conflicts | algorithm coupled and `solver.frozen_flow` | `cht.rs::check` (231) | `solver.algorithm` |
| cs_buoyancy | cht_solids | conflicts | not (algorithm coupled and frozen flow off), `energy.buoyancy`, `physics.thermal_expansion` not 0 and `physics.gravity` not zero | `cht.rs::check` (236) | `energy.buoyancy` |
| cs_rheology | cht_solids | conflicts | rheology on | `cht.rs::check` (244) | `rheology.model` |
| cs_udf | cht_solids | conflicts | a `udf` entry | `cht.rs::check` (249) | `udf` |
| cs_zone_fixed | cht_solids | conflicts | a `zone_sources` entry of kind fixed_value | `cht.rs::check` (263) | `zone_sources.<z>.kind` |
| cs_register | cht_solids | conflicts | a REG solid | `sources.rs::check_zone` (316, called at `cht.rs` 289) | `solids.<n>.register` |
| ti_solids | thermal_interfaces | requires | at least one `solids` entry | `cht.rs::check` (314) | `thermal_interfaces.<n>.solid_a` |
| ti_solid_a, ti_solid_b | thermal_interfaces | conflicts | an entry whose `solid_a` (resp. `solid_b`) is neither empty nor fluid and names no `solids` entry | `cht.rs::check` (325) | the key itself |
| cm_alg | components | requires | algorithm simple, simplec, piso or pimple | `lumped.rs::check` (58) | `components.<n>.type` |
| cm_fractional | components | conflicts | algorithm piso or pimple and `time_advance` fractional_step | `lumped.rs::check` (65) | `components.<n>.type` |
| cm_dynamic_mesh | components | conflicts | algorithm piso or pimple and `dynamic_mesh.enabled` | `lumped.rs::check` (71) | `components.<n>.type` |
| cm_heat_energy | components | conflicts | a heat_exchanger entry and energy off | `lumped.rs::check` (119) | `components.<n>.type` |
| cm_patch | components | conflicts | a fan_boundary or network_outlet entry whose `patch` is not empty and names no `boundaries` entry | `lumped.rs::check` (199, 212) | `components.<n>.patch` |
| bc_algorithm | boundary_conditions | conflicts | an entry with `bc_kind` not none, and algorithm compressible or coupled, or VD | `bc_cat.rs::check` (163) | `boundaries.<n>.bc_kind` |
| bc_potential | boundary_conditions | conflicts | `initial.method` potential and an entry with `bc_kind` neither none nor mass_flow | `bc_cat.rs::check` (220) | `boundaries.<n>.bc_kind` |
| bc_mass_flow_turbulence | boundary_conditions | conflicts | `turbulence.model` in TURB and a mass_flow entry with `mass_flow_source_patch` not empty, `turbulence` auto and `turbulence_spec` not values | `bc_cat.rs::check` (272) | `boundaries.<n>.turbulence_spec` |
| bc_total_pressure_turbulence | boundary_conditions | conflicts | `turbulence.model` in TURB and a total_pressure_inlet entry with `turbulence` auto and `turbulence_spec` not values | `bc_cat.rs::check` (299) | `boundaries.<n>.turbulence_spec` |
| bc_convection_properties | boundary_conditions | conflicts | an entry with `temperature` convection and a property law on | `cht.rs::check` (173, 177) | `boundaries.<n>.temperature` |
| bc_convection_compressible | boundary_conditions | conflicts | an entry with `temperature` convection, and algorithm compressible or VD | `cht.rs::check` (173, 182) | `boundaries.<n>.temperature` |
| bc_convection_energy | boundary_conditions | conflicts | an entry with `temperature` convection and energy off | `cht.rs::check` (397) | `boundaries.<n>.temperature` |

`cht_solids` keeps the two requirements F-1108 wrote inside its entry (SV001 frozen flow, SV002 energy on, rules of
`setup_rules.json`). `cht.rs::check` also refuses solids without energy (line 272) and solids without frozen flow unless
the algorithm is coupled with a solved flow (line 275); they are not added again as conditions of `cht.rs::check`, because
`feature_registry_f1108.rs` A4 (unedited) compares every violation of the registry with the rules on seeds with a solid
and energy off or frozen flow off, and a second condition would add `cht.rs::check` to the registry's side there. SV001 is
narrower than the code: it refuses a solid with a solved coupled flow, which `cht.rs::check` accepts (ADR 0029); this is
recorded, not changed (`setup_rules.json` is not this work's).

**D3. Where the conditions are written.** F-1109's G1 (`feature_registry_f1109.rs`, unedited) asserts that the number of
entries of the top-level `conditions` list equals the number of group 1 conditions; an entry of group 2 there would fail
it. So group 2's conditions go in a new optional top-level list `conditions_f1110` of the data file, inserted as new lines
after the `comment` line and before `"conditions": [`, each entry `{"id", "feature", "kind", "when", "enforced_by"}` as in
ADR 0956 D3. Every existing line of the data file stays as it is, and the three committed patches keep applying (their
context lines are unchanged; `git apply` takes the shifted offset). In `features.rs`:

- a new function `merge_group_conditions(doc, key, group, features)` appended at the end of the file: the strict checks of
  `merge_conditions` (unknown or missing keys, an id outside `[a-z0-9_]+`, a kind outside `requires` and `conflicts`, the
  F-240 grammar), and in addition an id already used by any condition of the registry is a duplicate, and an entry naming
  a feature whose `group` is not `group` is refused;
- one added line in `FeatureRegistry::parse` after `merge_conditions(&doc, &mut features)?;`:
  `merge_group_conditions(&doc, "conditions_f1110", "F-1110", &mut features)?;`
- one changed line: the list of allowed top-level keys in `FeatureRegistry::parse` (line 300) gains `"conditions_f1110"`.

The brief says "added code only" for `features.rs`. No form of the file's allowed keys admits a new list without this one
line, and the alternatives break an unedited test (entries in `conditions`) or change existing lines of the data file
(conditions inside the group's entries, which `conditions` of `features.rs` reads without ids). The one-line change is
taken on the maintainer's standing instruction of 2026-11-11 (take the recommendation); it changes no default output and
no committed patch's context.

**D4. The mesh property.** `pub fn mesh_properties(case: &Case, geom: &FvGeometry) -> Value`, appended to `features.rs`:
the object `{"mrf_non_axisymmetry": w}`, where `w` is the largest `MrfZone::worst_non_axisymmetry` over the `sources`
entries of type mrf, each zone built by `sources::zone_cells(case, prefix, geom, None)` and each `MrfZone` from the entry's
`rotation_origin`, `rotation_axis` (unit, default z), `angular_velocity` and `cyclic_seams` as `Sources::from_case` builds
it (lines 467 to 478); an entry whose zone cannot be built is left out (its refusal is another check); `w` is 0 without an
MRF entry. `mr_revolution` reads `$mesh.mrf_non_axisymmetry`; `eval` leaves it unevaluated without a mesh context, so
every evaluation without a mesh (A5 of F-1108, the seeds of F-1109) is unchanged. Nothing outside the new tests calls it.

**D5. The boundary condition kinds and the patch kinds each takes (c5).** What the code checks today, by the grep of
`PatchKind::` over `crates/rcfd-api/src` and the boundary loop of `sim.rs::from_geometry`:

| bc kind | Patch kinds it is applied on | Patch kinds where it is skipped without a refusal | Refused on a patch kind |
|---|---|---|---|
| none (the `velocity`, `pressure` and `temperature` conditions) | generic, wall, inlet, outlet, symmetry | empty, cyclic (`sim.rs::from_geometry` line 1567) | none |
| mass_flow, outflow, pressure_outlet, opening, vent, total_pressure_inlet, radial_equilibrium_outlet, target_mass_flow_outlet | generic, wall, inlet, outlet, symmetry | empty, cyclic (`bc_cat.rs::Catalogue::from_case` line 429) | none |

The code makes no check of a bc kind against a patch kind, so the registry gains no condition for it and this table is the
record. Two related refusals of `sim.rs::from_geometry` concern the patches, not the kinds: a mesh patch of kind other than
empty and cyclic without a `boundaries` entry (line 1571, skipped for the compressible solver) and a `boundaries` entry
that names no mesh patch (line 1814). The second is the attachment `boundaries.{name}` (region kind `patch`) that F-1108
wrote. The first is not a condition here: its F-240 form is a count over a list of the mesh context whose `where` reads
`@` paths, and `condition_paths` in `features.rs` (existing code) resolves such paths against the case schema, so A1 of
F-1108 and G1 of F-1109 would report them (question 2). Z5 checks the table on the 2-D cavity.

**D6. Tests.** A new file `crates/rcfd-api/tests/feature_registry_f1110.rs` (header `ADR 0963`, `F-1110`); helpers copied
from `feature_registry_f1109_restore.rs` (a test file cannot import another's). Seeds are resolved settings and a `Case`
built from the same tree (`SettingsTree::from_json`), as ADR 0956 D5. "The existing check refuses": the enforcing
function, called on the seed's `Case`, returns a diagnostic whose path is the condition's path for the seed's entry and
whose message holds a fragment copied from the code's message literal; `sources.rs::check_zone` is reached through the
`check` of the feature's module (`sources`, `zone_sources`, `regions`, `cht`); `sources.rs::from_case` is called as
`Sources::from_case(&case, &geom, None)` on the mesh of `sim::build_mesh`. "The registry's rule fires": a registry
holding only that feature with only that condition reports a violation, with the mesh context of D4 for `mr_revolution`
and none for the others. The two `mr_revolution` seeds are the annulus of `mrf.rs` (`annulus_3d`, 48 by 8 by 2,
`r_in` 0.5, `r_out` 1.0, `lz` 0.4) with one MRF source about z: zone all (holds) and the radially cut box of `mrf.rs` M7
(`box_min` [0, -2, -1], `box_max` [2, 2, 2], violates).

The round trip (Z4) for an `empty` switch: `switch_set` with a probe entry `f1110_probe` (the six source features
`{"type": <the feature's type>}`; zone_sources `{"target": "temperature"}`; regions `{"turbulence": "model"}`; cht_solids
`{"conductivity": 1.0}`; thermal_interfaces `{"resistance": 0.0}`; components `{"type": "fan"}`; boundary_conditions
`{"velocity": "fixed"}`); the middle text must give valid settings in which the feature is on and the collection holds
`f1110_probe` and one entry more than the original (the toggle comparison, made before the off edit; for a feature on in
the original, which `boundary_conditions` is in every file, the probe entry is what is turned on and off); then
`switch_restore(middle, original, feature)` (ADR 0960); the last text must equal the original byte for byte.

## Checks

The registered run, once each, in the worktree with `CARGO_TARGET_DIR` the scratch folder's `target` and
`CARGO_BUILD_JOBS=8`:

1. `cargo test -p rcfd-api --release --test feature_registry_f1110 -- --test-threads=1 --nocapture` (Z1, Z2, Z3a, Z4, Z5,
   N1z);
2. `cargo test -p rcfd-api --release --test feature_registry_f1108 -- --test-threads=1` (DE1);
3. `cargo test -p rcfd-api --release --test feature_registry_f1109 --test feature_registry_f1109_restore -- --test-threads=1`
   (DE4);
4. `cargo test -p rcfd-api --release --lib` (DE2);
5. `cargo test -p rcfd-api --release --test case_hashes_w48u --test w48v_case_hashes --test case_schema_page` (Z3b, DE3);
6. `cargo test -p rcfd-api --release --test baseline_hashes` (B1).

| Id | Clause | Check (test; model it runs on) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| Z1 | c1 | the 12 features whose group is F-1110 are in the built-in registry, each with a switch and at least one `checked_by`; `conditions_f1110` holds exactly the 58 ids of D2, each with a function `enforced_by`, merged into a feature of the group; `cht_solids` keeps SV001 and SV002 first; ADR 0947's schema and reference problems are 0 for the whole registry (`z1_group_entries_and_conditions`; the built-in registry) | 12 features, 58 conditions, 0 problems | the acceptance (c1) | 12, 58, 0 | 1 | code verification |
| Z2 | c1, c2 | for each of the 58 conditions two seeds with the feature on, one violating and one holding; on each the registry's rule fires exactly when the enforcing function returns the condition's diagnostic (`z2_registry_fires_exactly_where_the_check_refuses`; 114 seeded settings and the two annulus meshes of D6) | 116 of 116 seeds agree, at least 2 per condition | the acceptance (c2: "at least two seeded cases", "exactly where") | 116 of 116 | 1 | code verification |
| Z3a | c3 | for each group feature, the number of TOML and JSON case files of the inventory that parse as a flow case in which it is at its default by `is_on` (`z3_features_at_their_default_in_the_inventory`; the inventory of `case_hashes_w48u.rs`) | at least 1 file for each of the 11 features other than boundary_conditions; boundary_conditions reported (estimate 0, so c3 holds for it with no file and Z3b is its bits check) | the acceptance (c3: the clause is not empty) | 11 of 11 | 1 | unchanged default output |
| Z3b | c3, c6 | `case_hashes_w48u` (the settings hash, both written texts and the mesh hash of every inventory file) and `w48v_case_hashes`, unedited (run 5) | pass | the acceptance (c3, c6); rule 3 | pass | 1 | unchanged default output |
| Z4 | c4 | the round trip of D6 with `switch_set` and `switch_restore` on every TOML flow case file of the inventory and every group feature (`z4_on_and_off_restores_the_case_text`; 25 TOML flow case files) | 0 failures, at least 1 round trip per feature | the acceptance (c4) | 0 failures, 300 round trips | 1 | code verification |
| Z5 | c5 | the table of D5 on the 2-D cavity (`cavity_2d`, 4 by 4, `lid` and `walls` of kind wall, `frontAndBack` of kind empty): (a) for each of the 8 kinds of `bc_cat::KINDS` on `frontAndBack`, `Simulation::new` gives no diagnostic whose path starts with `boundaries.frontAndBack`; (b) with no `walls` entry it gives a diagnostic at `boundaries.walls` holding "no boundary condition for mesh patch"; (c) with no `frontAndBack` entry it gives none at `boundaries.frontAndBack` (`z5_bc_kinds_and_patch_kinds`) | 10 of 10 as stated | the acceptance (c5) | 10 of 10 | 1 | code verification |
| N1z | c1, c2, c4 | negative controls: (a) `lo_electric` with its kind turned to `requires`: Z2's comparison disagrees on both its seeds; (b) a `conditions_f1110` entry naming the feature `turbulence` (group F-1109): a parse error naming it; (c) an entry with the id `tu_energy` of the `conditions` list: a parse error "duplicate id tu_energy"; (d) an entry with an unknown key `colour`: a parse error naming it; (e) the round trip given an on edit that changes nothing: reported as not toggled; (f) given a restore that returns the middle text: reported as not byte-equal (`n1_wrong_inputs_are_refused`) | 6 of 6 refused as stated | rule 16 | 6 of 6 | 1 | code verification |
| DE1 | c1, c6 | `feature_registry_f1108` unedited: A1, A2, A3b, A4, A5, N1 pass on the extended registry (A3 stays its ignored record); this is the run of A3b that F-1110's note asks for (run 2) | 6 passed, 0 failed | ADR 0955's limits; the item's note | 6 passed | 1 | code verification |
| DE4 | c1, c6 | `feature_registry_f1109` (G1, G2, G3a; its two known-miss records stay ignored) and `feature_registry_f1109_restore` (G4r, N1r) unedited (run 3) | 5 passed, 0 failed | ADR 0960's limits | 5 passed | 1 | code verification |
| DE2 | c6 | `cargo test -p rcfd-api --release --lib` (run 4) | 0 failed | rule 7 | 0 failed | 1 | unchanged default output |
| DE3 | c6 | `case_schema_page` unedited (run 5) | pass | rule 3 | pass | 1 | unchanged default output |
| B1 | c6 | `baseline_hashes` unedited (run 6) | pass | rule 3; the acceptance (c6); the tolerance table, row "Bit-identity of default output" | pass | 1 | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case. Every limit is exact, so the margins are 1.

Beside these, by rule 7: before the registered run `python scripts/fmt_check.py rcfd-api` and
`cargo clippy -p rcfd-api --all-targets -- -D warnings`; after it `cargo test -p rcfd-cli --release --test docs_site`,
`git apply --check` of the four committed patches (`feature_registry_f1108`, `feature_registry_f1109`,
`feature_registry_f1109_restore`, `feature_registry_f1110`), `python scripts/roadmap_proposals.py check --start 1140
docs/roadmap/proposals/0963-F-1110.json` and `python scripts/process_report.py --check`. Each is made once.

**Defaults (rule 3).** No golden, schema, CLI help, tools list, case hash table or `baseline_hashes.rs` is touched; no
additive golden edit is needed. No solver file is changed. The edited existing files are the data file (lines added, none
changed) and `features.rs` (one line of allowed keys changed, one call added, two functions appended); nothing outside the
tests reads the registry or calls the new functions, so no case, mesh or call changes. Z3b, DE2, DE3 and B1 check it.

## Negative controls and mutations (rule 16)

N1z holds the negative controls. Mutations, each run once on a `git archive` copy of the code commit in the scratch
folder made a git repository of its own, with `--target-dir target/mutation`, `git diff --stat` checked before each (one
file changed), run 1 (the new test file) made for each; the copy is deleted after the runs:

| Id | Mutation | Expected to be caught by |
|---|---|---|
| M1 | the data file: `lo_electric` reads `electric.enabled` equal to `false` instead of `true` | Z2 (both `lo_electric` seeds) |
| M2 | `merge_group_conditions` appends nothing (the two pushes dropped) | Z1, Z2 |
| M3 | `mesh_properties` gives `mrf_non_axisymmetry` 0 whatever the zones | Z2 (the violating `mr_revolution` seed) |
| M4 | the data file: `zs_target` loses its clause on `species` | Z2 (the holding `zs_target` seed, whose target is a species) |
| M5 | the data file: `cs_turbulence` with `eq` instead of `ne` | Z2 (both `cs_turbulence` seeds) |
| M6 | `merge_group_conditions` accepts a feature of any group | N1z (b) |

M1 is committed as `crates/rcfd-api/tests/feature_registry_f1110.mutation.patch`, first line
`# expect-fail: cargo test -p rcfd-api --release --test feature_registry_f1110 -- z2_registry_fires_exactly_where_the_check_refuses`,
a test that exists and runs (not ignored). Each mutated line is on the path of the check named: Z2's seeds evaluate the
mutated conditions and call `mesh_properties`, Z1 and Z2 read the merged list, N1z (b) parses the refused entry.

## Decision rule

Done for F-1110 if every clause holds in its registered run with no amendment (Z1, Z2, Z3a, Z3b, Z4, Z5, N1z, DE1 to DE4
and B1 all met), the defaults are bit-identical (Z3b, DE2, DE3, B1, no golden or table touched) and each mutation M1 to M6
is caught by a registered check that runs; partial otherwise. A mutation that does not compile is not a run and makes the
item partial.

## Not covered

- Per-patch refusals of the group 1 checking functions (the turbulence roles and inlet specifications of `turb.rs`, the
  multiphase velocity and pressure kinds of `vof.rs`, the characteristic conditions of `comp.rs`, the stagnation inlets of
  `vd.rs`, the potential patches of `electric.rs`, the emissivities of `radiation.rs`, the film walls of `particles.rs`),
  which ADR 0956 left to "F-1110's boundary kinds": this work takes the bc kinds of `bc_cat.rs` and the thermal kind of
  `cht.rs` (the `checked_by` of `boundary_conditions` and the convection condition); the rest is question 1.
- The patch-entry requirement of `sim.rs::from_geometry` (D5, question 2), and every other refusal that needs the mesh
  beyond `mr_revolution`: an empty zone, an unknown cell zone, overlapping MRF or rotating zones, the actuator disk's
  force cells, the fixed-value overlap of zone sources, solid overlaps and interfaces without faces, unknown patches of
  components and of the mass-flow source.
- Refusals that the grammar cannot state: the balance species of `zone_sources.rs::check` (line 168: the species with
  `remainder`, else the last species in order), the fixed pressure of a component's patch (`lumped.rs` 201: a path built
  from an entry's value), the value expressions of zone sources and of mass-flow shapes.
- Refusals whose violating value the schema cannot hold: `physics.rho` at or below 0 (actuator_disk, lorentz); a
  component zone of kind register (the schema allows `all`, `box`, `cell_zone` only).
- Refusals while the feature is off: the frozen-flow checks of `cht.rs::check` without solids (line 157), the
  "only used with convection" keys of a boundary; refusals on an entry's own keys only.
- The `variant` of a source switch counts every source for the shared refusals (an algorithm refusal of one source is a
  refusal of each source feature that is on); the seeds hold one source each.

## Open questions for the maintainer

None of these is taken: each concerns the scope of the item (rule 6).

1. **The per-patch refusals of the group 1 functions.** (a) A further registration under F-1110 (rule 13) that adds them
   as conditions of `boundary_conditions`, each a count over `boundaries` with its own keys in the `where` (recommended:
   ADR 0956 handed them to this item, and the grammar can state most of them); (b) leave them to F-1116, which evaluates
   the registry against the region inventory.
2. **The patch-entry requirement.** (a) Leave it to F-1116's region inventory, where the mesh's patches are listed
   (recommended: it is a relation between the mesh and `boundaries`, as the attachment is); (b) a registration that
   teaches `condition_paths` to leave `@` paths of a `$mesh.` count out of the schema check (an edit of existing code of
   `features.rs`) and adds the condition with a list of patches in the mesh context.

## Addendum 1: results (2026-11-30)

Commits: registration db8bcf51; data file, `features.rs` and the new test file 5053b7b3; the committed mutation patch,
this addendum and the proposal file in the commit after. Each registered run was made once, on 5053b7b3, in the worktree,
with `CARGO_TARGET_DIR` the scratch folder's `target` and `CARGO_BUILD_JOBS=8`.

Before the run, by rule 7: `python scripts/fmt_check.py rcfd-api` found formatting differences in the new test file and
in the changed line of allowed keys (rustfmt splits the longer list over nine lines); the test file was formatted with
`rustfmt`, and the list was moved into an added constant `TOP_LEVEL_KEYS` so that the changed line reads `TOP_LEVEL_KEYS,`
(still one line changed, as D3 registers); the check then passed (exit 0). `cargo clippy -p rcfd-api --all-targets -- -D
warnings`: clean (exit 0). Both before the code commit.

| Id | Limit | Measured | Met |
|---|---|---|---|
| Z1 | 12 features, 58 conditions, 0 problems | 12, 58, 0 | met |
| Z2 | 116 of 116 seeds agree | 116 of 116 over 58 conditions; `mr_revolution` with `mrf_non_axisymmetry` 1.0 on the cut box and 9.3e-16 on the whole annulus | met |
| Z3a | at least 1 file for each of the 11 features other than boundary_conditions | 11 of 11 (25 flow case files; each at its default in 22 to 25); boundary_conditions at its default in 1 file (estimate 0) | met |
| Z3b | pass | `case_hashes_w48u` 1 passed; `w48v_case_hashes` 0 passed, its one test ignored before this work; 0 failed | met |
| Z4 | 0 failures, at least 1 round trip per feature | 25 TOML flow case files, 300 round trips byte-equal (272 from off, 28 with the feature already on), 0 failures; 25 for each of the 12 features | met |
| Z5 | 10 of 10 as stated | 10 of 10: the 8 kinds on `frontAndBack` give nothing there; `walls` without an entry refused ("no boundary condition for mesh patch 'walls'"); `frontAndBack` without an entry not refused | met |
| N1z | 6 of 6 refused as stated | 6 of 6: (a) both `lo_electric` seeds differ; (b) "feature 'turbulence' is of group F-1109, not F-1110"; (c) "duplicate id tu_energy"; (d) "unknown key 'colour'"; (e) "not toggled"; (f) "not byte-equal" | met |
| DE1 | 6 passed, 0 failed | 6 passed, 0 failed (A3 its ignored record); A3b among them | met |
| DE4 | 5 passed, 0 failed | `feature_registry_f1109` 3 passed (2 known-miss records ignored before this work), `feature_registry_f1109_restore` 2 passed | met |
| DE2 | 0 failed | 160 passed, 0 failed (4 ignored before this work) | met |
| DE3 | pass | `case_schema_page` 2 passed | met |
| B1 | pass | `baseline_hashes` 3 passed, 0 failed (1 ignored before this work) | met |

**Mutations**, on a `git archive` copy of 5053b7b3 made a git repository of its own, `--target-dir target/mutation`, run
1 made for each; `git diff --stat` showed one file changed before each (M1, M4, M5 the data file; M2, M3, M6
`features.rs`), each compiled, the copy was clean after each and was deleted after the runs.

| Id | Caught by |
|---|---|
| M1 | Z2 (114 of 116: both `lo_electric` seeds differ) and N1z (5 of 6: control (a) no longer differs) |
| M2 | Z1 (58 problems: no condition merged) and Z2 (0 of 116) |
| M3 | Z2 (115 of 116: the violating `mr_revolution` seed) |
| M4 | Z2 (115 of 116: the holding `zs_target` seed) |
| M5 | Z2 (114 of 116: both `cs_turbulence` seeds) |
| M6 | N1z (5 of 6: control (b) not refused) |

Six of six caught, each by a test that runs in the tip; M1 by N1z besides the expected Z2. M1 is committed as
`crates/rcfd-api/tests/feature_registry_f1110.mutation.patch` (its `# expect-fail:` line names
`z2_registry_fires_exactly_where_the_check_refuses`, which runs). `git apply --check` passes for it and for the patches of
`feature_registry_f1108`, `feature_registry_f1109` and `feature_registry_f1109_restore`.

**Deviations.** The allowed top-level keys moved into an added constant (above), a form of D3's one changed line. No
limit was changed, no registered run was repeated, and no test, ignored record, committed patch, golden or table was
edited.

**Not run.** Nothing registered was left out.

**Size (actual):** done; 0; 0; 2; 430000.

**Decision by the registered rule: done.** Every clause holds in its registered run with no amendment (Z1, Z2, Z3a, Z3b,
Z4, Z5, N1z, DE1 to DE4, B1 all met), the defaults are bit-identical (Z3b, DE2, DE3, B1; no golden or table touched) and
M1 to M6 were each caught by a registered check that runs.

### Open questions for the maintainer

Questions 1 (the per-patch refusals of the group 1 functions) and 2 (the patch-entry requirement) stand as registered
above, not taken.

### For the lead: roadmap entries

> Status of F-1110: done.

> ADR 0963, 2026-11-30, done: 58 requirements and conflicts of the 12 zone and patch features (sources, zone sources, regions, CHT solids and thermal interfaces, components, bc kinds) taken from the checks the code makes today, by file, function and line, in a new conditions_f1110 list of the feature registry, mrf's surface of revolution as the mesh property mrf_non_axisymmetry; 116 of 116 seeds agree with the checks, 300 of 300 on-and-off round trips byte-equal, the bc kinds and patch kinds recorded and checked 10 of 10, hash tables and baseline_hashes unchanged, 6 of 6 mutations caught.

## Answers of the maintainer (2026-11-30), written by the lead

Taken by the lead on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always): question 1, option (a), entered as F-1140; question 2, option (a), left to F-1116. The deviation recorded before the code is accepted.

Merged at dfd7378c.
