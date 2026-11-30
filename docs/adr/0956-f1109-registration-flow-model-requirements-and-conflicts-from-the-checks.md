# ADR 0956: F-1109 registration: the flow models' requirements and conflicts in the feature registry, taken from the checks the code makes today, with seeded agreement and an on-and-off round trip of the case text

Status: **REGISTERED 2026-11-30, written before any code of F-1109 and before any run of its checks.** Before this text
nothing of F-1109 was written in the repository and nothing was run; the code was read (below). Results go in the addenda
at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1109-registry-flow-models.md` ([the brief](briefs/f1109-registry-flow-models.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1109-registry-flow-models`, at
the brief's commit 898342fd. Scratch folder `E:/projects/cfd/w49i-work/f1109-registry-flow-models-scratch`. Parent: the
plan [ADR 0942](0942-retiring-the-mesh-generator-enumeration-build-tools-feature-toggles-and-region-roles-plan.md) (key
`registry-group-flow-models`, its A5); the registry of [ADR 0947](0947-f1108-registration-feature-registry-data-file-and-its-schema-checks.md)
and its re-run [ADR 0955](0955-f1108-registration-adr-0947-checks-run-unamended.md).

Size (agent): done; 0; 0; 2; 250000

## The item

The acceptance of F-1109, as `docs/roadmap.json` holds it (read with a script) and as the brief quotes it, equal:

> Every limit not stated here is registered in the ADR before the run. Each feature of the group is in the registry with its switch, attachment, requirements and conflicts, taken from the checks the code makes today (cited by file and function); for each feature, on at least two seeded cases per requirement and per conflict, the registry's rule fires exactly where the existing check refuses; every case file of the inventory that has the feature at its default gives the same bits; turning the feature on and off through the registry's switch leaves a case text byte-equal to the original. Defaults keep their bits: a case, mesh or call that does not use the new capability gives the bytes it gave before, and baseline_hashes.rs and the case and mesh hash tables pass unedited.

Clauses: **c1** each feature of the group is in the registry with its switch, attachment, requirements and conflicts,
taken from today's checks and cited by file and function; **c2** for each feature, on at least two seeded cases per
requirement and per conflict, the registry's rule fires exactly where the existing check refuses; **c3** every case file of
the inventory that has the feature at its default gives the same bits; **c4** turning the feature on and off through the
registry's switch leaves a case text byte-equal to the original; **c5** defaults keep their bits, `baseline_hashes.rs` and
the case and mesh hash tables pass unedited.

## What was read

AGENTS.md, the rules (version 6) and the brief, in full. ADR 0942: A5 (lines 128 to 135), the item notes and risks (270 to
330), the inventory of E1 to E3 (lines 167 to 175). ADR 0947 in full; ADR 0955's headings and table of checks. The
acceptances of F-1109, F-1110 and F-1115 in `docs/roadmap.json` (by a script). Code at 898342fd:

- `crates/rcfd-api/src/features.rs` in full; `crates/rcfd-api/rules/feature_registry.json` in full;
  `crates/rcfd-api/tests/feature_registry_f1108.rs` and its committed patch `feature_registry_f1108.mutation.patch` in full.
- `crates/rcfd-api/src/rules.rs` lines 1 to 40 (the F-240 grammar: `all`, `any`, `not`, `path`, `count` with `where` and
  `@`, operands `{"path": P}`, operators `eq ne gt ge lt le in not_in vec_zero vec_nonzero is_empty non_empty name_in`).
- `crates/rcfd-api/src/case.rs` lines 140 to 600: `Case` (public `tree`), `from_json_with` (schema, then
  `semantic_errors`), `semantic_errors` (which calls each model's `check`, lines 545 to 579), `Diagnostic`.
- `crates/rcfd-api/src/case_text.rs` lines 1 to 250 (`toml_literal`, `toml_set`, `json_set`, `apply_sets`).
- The checking functions of the group, read directly or through three read-only surveys whose reports quote the code
  line by line (each condition below is cited by file, function and line): `turb.rs::check` (lines 262 to 632 and the
  model tests at 69 to 100), `rheology.rs::check` (306 to 430), `radiation.rs::check` (18 to 77), `chemistry.rs::check`
  (204 to 404), `electric.rs::check` (79 to 190), `phase_change.rs::check` (64 to 155), `vof.rs::check` (139 to 400, with
  `check_mixture_cavitation` and `check_extensions`), `particles.rs::check` (1007 to 1240 with `check_coupling`,
  `check_droplets`, `check_film`, `check_film_gas`, `check_dispersion_from_model`), `comp.rs::check` (86 to 236),
  `vd.rs::check` (144 to 330), `scalars.rs::check` (87 to 300), `properties.rs::check` (147 to 260), `regions.rs::check`
  (50 to 90); the getters `sim.rs` 73 to 94 and each module's own (`gf`, `gs`, `gb`: a missing key reads 0, "" or false);
  the schema defaults and ranges of every key a condition reads (`schema.rs`: `physics` 300 to 330, `solver` 862 to 1290,
  `turbulence` 1600 to 1610, `fluid` 1836 to 1960, `property_law` 2444 to 2456, `radiation` 2312; `chemistry.rs::schema`).
- The inventory readers: `crates/rcfd-api/tests/case_hashes_w48u.rs` lines 1 to 84 (`case_files`: `cases/`, the two example
  projects' `cases/` and `meshes/`, every crate's `tests/fixtures/`).

**Arithmetic beforehand.** The conditions listed in D2 number 118 (turbulence 9, rheology 3, chemistry 10, electric 2,
phase change 8, multiphase 29, particles 15, radiation 2, compressible 7, variable density 20, scalars 1, species 1, the
three property laws 5, 3 and 3, energy 0), so G2 runs 236 seeds. No published source is needed: the registry is data
about the code's own keys and checks, compared with the code's own output. No vendor document was read or used (rule 4).

## Design

**D1. What a requirement or conflict of a flow model is.** A refusal (a `Diagnostic`) that the feature's checking function
emits while the feature is on and that depends on a setting outside the feature's own tables at case level: another
feature's switch, a key of `solver`, `physics`, `mesh` or `fluid`, or a count of entries of another collection. Each is
written as one F-240 condition: a requirement when the code refuses unless the condition holds, a conflict when it refuses
while the condition holds; a refusal gated by the feature's own keys (for example a temperature shift of the rheology)
carries that gate inside the condition. `enforced_by` is `<file>::<fn>` of the function that emits the diagnostic.
Refusals on the feature's own keys only stay with `checked_by` (they are the feature's settings checks, not relations); per
patch refusals (the `boundaries.<name>` keys, F-1110's boundary kinds), refusals that need the mesh or a loaded file (a
mechanism's species, a table), and refusals whose violating value the schema cannot hold (`physics.rho` and `physics.cp`
at or below 0: the schema's lower bound is 1e-12) are not conditions here and are listed under "Not covered".

**D2. The conditions**, each cited by the line of the `if` that refuses or, for the turbulence algorithm checks, of its message. Model lists: TURB = `k_epsilon`, `k_omega_sst`,
`spalart_allmaras`, `smagorinsky`, `wale`, `mixing_length`, `rsm`, `plugin` (`turb.rs::enabled`, line 69); the property
laws on = any of `properties.viscosity.law`, `.conductivity.law`, `.specific_heat.law` not `constant`
(`properties.rs::enabled`, 147, whose `law` is `Some` for exactly the five other allowed values).

| Id | Feature | Kind | Condition | Enforced by (line) | Diagnostic path |
|---|---|---|---|---|---|
| tu_energy | turbulence | conflicts | energy on | `turb.rs::check` (474) | `turbulence.model` |
| tu_nu | turbulence | requires | `physics.nu` above 0 | `turb.rs::check` (480) | `physics.nu` |
| tu_rsm | turbulence | requires | model rsm needs algorithm piso or pimple | `turb.rs::check` (417) | `turbulence.model` |
| tu_les | turbulence | requires | smagorinsky or wale need piso or pimple | `turb.rs::check` (436) | `turbulence.model` |
| tu_ml | turbulence | requires | mixing_length needs simple, simplec, piso or pimple | `turb.rs::check` (445) | `turbulence.model` |
| tu_sst | turbulence | requires | k_omega_sst needs simple, simplec or pimple | `turb.rs::check` (456) | `turbulence.model` |
| tu_ke_sa | turbulence | requires | k_epsilon, or spalart_allmaras with `sa.des` off, needs simple, simplec or pimple | `turb.rs::check` (463) | `turbulence.model` |
| tu_des | turbulence | requires | spalart_allmaras with `sa.des` not off needs piso or pimple | `turb.rs::check` (426) | `turbulence.sa.des` |
| tu_plugin | turbulence | requires | plugin needs simple or simplec | `turb.rs::check` (470) | `turbulence.model` |
| rh_comp | rheology | conflicts | algorithm compressible | `rheology.rs::check` (416) | `rheology.model` |
| rh_turb | rheology | conflicts | turbulence model in TURB | `rheology.rs::check` (422) | `rheology.model` |
| rh_shift | rheology | requires | shift none, or energy on | `rheology.rs::check` (372) | `rheology.shift` |
| ch_alg | chemistry | requires | algorithm simple, simplec, coupled, piso or pimple | `chemistry.rs::check` (211) | `chemistry.model` |
| ch_frozen | chemistry | conflicts | `solver.frozen_flow` | `chemistry.rs::check` (219) | `chemistry.model` |
| ch_species | chemistry | requires | at least one `species` entry | `chemistry.rs::check` (226) | `species` |
| ch_rho | chemistry | requires | `chemistry.density` at or below 0, or equal to `physics.rho` | `chemistry.rs::check` (275) | `chemistry.density` |
| ch_temp_energy | chemistry | conflicts | energy on and `chemistry.temperature` above 0 | `chemistry.rs::check` (285) | `chemistry.temperature` |
| ch_temp_iso | chemistry | conflicts | energy off and `chemistry.temperature` at or below 0 | `chemistry.rs::check` (291) | `chemistry.temperature` |
| ch_heat | chemistry | requires | `heat_release` false, or energy on | `chemistry.rs::check` (300) | `chemistry.heat_release` |
| ch_accel | chemistry | conflicts | `acceleration` not off and algorithm simple, simplec or coupled | `chemistry.rs::check` (341) | `chemistry.acceleration` |
| ch_turb | chemistry | requires | model eddy_dissipation, finite_rate_eddy_dissipation or edc needs turbulence k_epsilon or k_omega_sst | `chemistry.rs::check` (366) | `chemistry.model` |
| ch_edc_nu | chemistry | conflicts | model edc and `physics.nu` at or below 0 | `chemistry.rs::check` (373) | `physics.nu` |
| el_frozen | electric | requires | `solver.frozen_flow` | `electric.rs::check` (173) | `electric.enabled` |
| el_energy | electric | requires | energy on | `electric.rs::check` (179) | `electric.enabled` |
| pc_frozen | phase_change | requires | `solver.frozen_flow` | `phase_change.rs::check` (110) | `phase_change.enabled` |
| pc_energy | phase_change | requires | energy on | `phase_change.rs::check` (116) | `phase_change.enabled` |
| pc_alg | phase_change | requires | algorithm piso or pimple | `phase_change.rs::check` (120) | `solver.algorithm` |
| pc_scheme | phase_change | requires | `solver.time_scheme` euler | `phase_change.rs::check` (126) | `solver.time_scheme` |
| pc_solids | phase_change | conflicts | at least one `solids` entry | `phase_change.rs::check` (132) | `phase_change.enabled` |
| pc_electric | phase_change | conflicts | `electric.enabled` | `phase_change.rs::check` (138) | `phase_change.enabled` |
| pc_zlin | phase_change | conflicts | a zone source with `linear_coefficient` not 0 | `phase_change.rs::check` (142) | `zone_sources.<z>.linear_coefficient` |
| pc_zfix | phase_change | conflicts | a zone source of kind fixed_value | `phase_change.rs::check` (148) | `zone_sources.<z>.kind` |
| mp_alg | multiphase | requires | algorithm piso or pimple | `vof.rs::check` (278) | `solver.algorithm` |
| mp_density | multiphase | requires | `fluid.density` constant | `vof.rs::check` (287) | `fluid.density` |
| mp_turb, mp_energy, mp_rheology, mp_properties, mp_scalars, mp_sources, mp_components, mp_radiation, mp_statistics, mp_dynmesh, mp_particles, mp_chemistry, mp_electric, mp_phase_change, mp_cht, mp_zone_sources | multiphase | conflicts | in this order: turbulence in TURB; energy on; rheology model not newtonian or shift not none; a property law on; a `scalars` or `species` entry; a `sources` entry; a `components` entry; radiation rosseland or p1; statistics on; dynamic mesh on; particles on; chemistry not off; electric on; phase change on; a `solids` entry, or frozen flow, or a boundary with `temperature` convection; a `zone_sources` entry | `vof.rs::check` (303 to 334) | in order: `turbulence.model`, `energy.enabled`, `rheology.model`, `properties`, `scalars`, `sources`, `components`, `radiation.model`, `statistics.enabled`, `dynamic_mesh.enabled`, `particles.enabled`, `chemistry`, `electric.enabled`, `phase_change.enabled`, `solids`, `zone_sources` |
| mp_fractional, mp_courant, mp_scheme, mp_viscous, mp_bulk, mp_frozen, mp_body_force, mp_periodic_x, mp_periodic_y | multiphase | conflicts | in order: `time_advance` fractional_step; `max_courant` above 0; `time_scheme` not euler; `viscous_stress` full; `bulk_velocity` not 0; frozen flow; `physics.body_force` not zero; `mesh.periodic_x`; `mesh.periodic_y` | `vof.rs::check` (335 to 372) | the key itself |
| mp_rho, mp_nu | multiphase | conflicts | `physics.rho` not 1.0; `physics.nu` not 0.01 | `vof.rs::check` (373, 379) | the key itself |
| pa_props | particles | requires | `physics.rho` and `physics.nu` above 0 | `particles.rs::check` (1060) | `physics.nu` |
| pa_vd | particles | conflicts | `fluid.density` ideal_gas or real_gas, or algorithm compressible | `particles.rs::check` (1066) | `particles.enabled` |
| pa_tw_alg | particles | requires | `two_way` false, or algorithm simple, simplec, piso or pimple | `particles.rs::check_coupling` (898) | `particles.two_way` |
| pa_tw_frozen, pa_tw_dynmesh, pa_tw_error, pa_tw_fractional | particles | conflicts | `two_way` and, in order: frozen flow; dynamic mesh on; `error_tolerance` above 0; `time_advance` fractional_step | `particles.rs::check_coupling` (904, 910, 916, 922) | `particles.two_way` |
| pa_heat_energy | particles | requires | `heat_transfer` false, or energy on | `particles.rs::check_coupling` (973) | `particles.heat_transfer` |
| pa_heat_conductivity | particles | conflicts | `heat_transfer` and `physics.conductivity` at or below 0 | `particles.rs::check_coupling` (982) | `physics.conductivity` |
| pa_evaporation, pa_breakup | particles | requires | `evaporation.enabled` (resp. `breakup.enabled`) false, or algorithm piso or pimple | `particles.rs::check_droplets` (434) | the key itself |
| pa_shear_turb, pa_shear_dynmesh, pa_shear_rotating | particles | conflicts | `film.enabled` and `film.gas_shear` and, in order: turbulence model not laminar; dynamic mesh on; a source of type rotating_frame or mrf | `particles.rs::check_film_gas` (836, 842, 850) | `particles.film.gas_shear` |
| pa_dispersion | particles | requires | `dispersion_from_model.enabled` false, or turbulence k_epsilon or k_omega_sst | `particles.rs::check_dispersion_from_model` (1236) | `particles.dispersion_from_model.enabled` |
| ra_alg | radiation | requires | algorithm simple or simplec | `radiation.rs::check` (50) | `radiation.model` |
| ra_energy | radiation | requires | energy on | `radiation.rs::check` (61) | `radiation.model` |
| co_turb | compressible_density_based | conflicts | turbulence model not laminar | `comp.rs::check` (98) | `turbulence.model` |
| co_energy | compressible_density_based | conflicts | energy on | `comp.rs::check` (104) | `energy.enabled` |
| co_pseudo | compressible_density_based | conflicts | `solver.pseudo_mode` not off | `comp.rs::check` (110) | `solver.pseudo_mode` |
| co_periodic_x, co_periodic_y | compressible_density_based | conflicts | `mesh.periodic_x`; `mesh.periodic_y` | `comp.rs::check` (117) | the key itself |
| co_end | compressible_density_based | conflicts | `compressible.mode` transient and `solver.end_time` at or below 0 | `comp.rs::check` (127) | `solver.end_time` |
| co_reports | compressible_density_based | conflicts | a report of type force, moment, force_coefficient, heat_flow or y_plus | `comp.rs::check` (183) | `reports.<r>.type` |
| vd_alg | variable_density | requires | algorithm simple, simplec or pimple | `vd.rs::check` (225) | `solver.algorithm` |
| vd_courant | variable_density | conflicts | algorithm pimple and `max_courant` above 0 | `vd.rs::check` (234) | `solver.max_courant` |
| vd_inner_iterations, vd_inner_tolerance | variable_density | conflicts | algorithm not pimple and `fluid.inner_iterations` not 30 (resp. `fluid.inner_tolerance` not 1e-8) | `vd.rs::check` (241, 247) | the key itself |
| vd_energy | variable_density | requires | energy on | `vd.rs::check` (277) | `energy.enabled` |
| vd_report | variable_density | conflicts | a heat_flow report with `conductivity` above 0 | `vd.rs::check` (152) | `reports.<r>.conductivity` |
| vd_turb, vd_rheology, vd_properties, vd_scalars, vd_sources, vd_components, vd_radiation, vd_statistics, vd_bulk, vd_body_force, vd_pseudo, vd_periodic_x, vd_periodic_y, vd_udf | variable_density | conflicts | in order: as the multiphase ones of the same names; `bulk_velocity` not 0; `physics.body_force` not zero; `pseudo_mode` not off; the periodic keys; a `udf` entry with `momentum_source` or `viscosity` true | `vd.rs::check` (291 to 328) | in order: `turbulence.model`, `rheology.model`, `properties`, `scalars`, `sources`, `components`, `radiation.model`, `statistics.enabled`, `solver.bulk_velocity`, `physics.body_force`, `solver.pseudo_mode`, `mesh.periodic_x`, `mesh.periodic_y`, `udf.<n>.<key>` |
| sc_alg, sp_alg | scalars, species | requires | algorithm simple, simplec, coupled, piso or pimple | `scalars.rs::check` (109) | `scalars.<n>`, `species.<n>` |
| pv_alg, pk_alg, ps_alg | the three property laws | requires | algorithm simple or simplec | `properties.rs::check` (179) | `properties.<law>.law` |
| pv_energy, pk_energy, ps_energy | the three property laws | requires | energy on | `properties.rs::check` (185) | `properties.<law>.law` |
| pv_rheology, pv_turb | viscosity_law | conflicts | rheology model not newtonian or shift not none; turbulence in TURB | `properties.rs::check` (209, 215) | `properties.viscosity.law` |
| pv_udf | viscosity_law | conflicts | a `udf` entry with `viscosity` true | `properties.rs::check` (222) | `udf.<n>.viscosity` |
| pk_udf, ps_udf | conductivity_law, specific_heat_law | conflicts | a `udf` entry with `conductivity` true | `properties.rs::check` (236) | `udf.<n>.conductivity` |

`energy` has none: no checking function refuses a case because energy is on except those of the features above (turbulence,
multiphase, compressible, chemistry), the dynamic mesh (F-1111) and adaptation (F-1111); each conflict is listed under the
feature whose function emits it. Its switch, attachment (none) and settings stay as F-1108 wrote them. The switches and
attachments of the 16 group features stay as F-1108 wrote them (each read again against the `enabled` test of its module:
equal, except `rheology`, whose code also counts a temperature shift on a newtonian model as on; the registry's switch is the
model, see "Not covered").

**D3. Where the conditions are written.** The F-1108 committed patch `feature_registry_f1108.mutation.patch` holds lines 9
to 15 of the data file as context, among them `"requires": [], "conflicts": [],` of `turbulence` and `energy`; the brief
asks that the patch keep applying. So the group's conditions are not written into the feature objects but into a new
optional top-level list `conditions` of the data file, one object per condition `{"id", "feature", "kind", "when",
"enforced_by"}` (`kind` `requires` or `conflicts`), appended after the existing lists; every existing line of the file stays
as it is. `FeatureRegistry::parse` (in `features.rs`) checks each entry strictly (unknown keys, an id outside `[a-z0-9_]+`
or used twice, a feature that is not in the file, a kind outside the two, the F-240 grammar) and appends it to the named
feature's `requires` or `conflicts`; `Condition` gains an `id` (none for the conditions written inside a feature). So
`violations`, `schema_problems` and `reference_problems` see them unchanged in form, and ADR 0947's checks cover them.

**D4. The switch as a text edit.** Two pure functions in `features.rs`, TOML case text only:

- `switch_set(text, feature, value)`: a switch off at a value gets its key set to `value` by `case_text::toml_set` (the
  rule of `edit_case`: the line replaced in place, or added to its table, or the table appended); an `empty` switch takes an
  object `{entry: {key: value}}` and sets each key the same way. Other forms give `None`.
- `switch_clear(text, feature)`: a switch off at a value gets the line of its key removed from its table, and the table's
  header (with one blank line before it) when no key line is left in the table; an `empty` switch gets every table under
  its path removed, each with one blank line before it. The key then holds its schema default, which ADR 0947's A1 ties to
  the off value.

Turning off writes the off value where the original text held the key, and clears the key where it did not. A rule
without the original cannot be byte-exact for both kinds of text: from a text without the key, on adds the line `k = on`;
from a text with `k = off` at the same place, on gives the same text; one stateless off edit cannot return both
originals. The rule uses only whether the original holds the switch key, which a caller with the case's revision (F-1115,
F-1034) has.

**D5. Tests.** A new file `crates/rcfd-api/tests/feature_registry_f1109.rs` (header `ADR 0956`, `F-1109`). Seeds are
resolved settings (`SettingsTree::from_json(case_schema(), seed).to_json()`) and a `Case` built from the same tree, so a
seed that the checks refuse is still a case to check. "The existing check refuses" for a condition means: its enforcing
function, called on the seed's `Case`, returns a diagnostic whose path is the condition's registered path and whose message
holds a fragment copied from the code's message literal (held in the test beside the seed). "The registry's rule fires"
means: a registry holding only that feature with only that condition reports a violation (`violations`).

## Checks

The registered run, once each, in the worktree with `CARGO_TARGET_DIR` the scratch folder's `target` and
`CARGO_BUILD_JOBS=8`:

1. `cargo test -p rcfd-api --release --test feature_registry_f1109 -- --test-threads=1 --nocapture` (G1, G2, G3a, G4, N1);
2. `cargo test -p rcfd-api --release --test feature_registry_f1108 -- --test-threads=1` (DE1);
3. `cargo test -p rcfd-api --release --lib` (DE2);
4. `cargo test -p rcfd-api --release --test case_hashes_w48u --test w48v_case_hashes --test case_schema_page` (G3b, DE3);
5. `cargo test -p rcfd-api --release --test baseline_hashes` (B1).

| Id | Clause | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| G1 | c1 | the 16 features whose group is F-1109 are in the built-in registry, each with a switch, an attachment list and at least one `checked_by` except `energy`; their conditions are exactly the 118 ids of D2, each with a function `enforced_by`, merged into the named feature; ADR 0947's schema and reference problems are 0 for the whole registry (`g1_group_entries_and_conditions`) | 16 features, 118 conditions, 0 problems | the acceptance (c1) | 16, 118, 0 | 1 | code verification |
| G2 | c2 | for each of the 118 conditions two seeds with the feature on, one violating and one holding; on each seed the registry's rule fires exactly when the enforcing function returns the condition's diagnostic (`g2_registry_fires_exactly_where_the_check_refuses`) | 236 of 236 seeds agree, at least 2 per condition | the acceptance (c2: "at least two seeded cases", "exactly where") | 236 of 236 | 1 | code verification |
| G3a | c3 | for each group feature, the number of TOML and JSON case files of the inventory (the files `case_hashes_w48u.rs` reads that parse as a flow case) in which it is at its default by `is_on` (`g3_features_at_their_default_in_the_inventory`) | at least 1 file for each of the 16 features | the acceptance (c3: the clause is not empty) | 16 of 16 | 1 | unchanged default output |
| G3b | c3, c5 | `case_hashes_w48u` (the settings hash, both written texts and the mesh hash of every inventory file) and `w48v_case_hashes`, unedited | pass | the acceptance (c3, c5); rule 3 | pass | 1 | unchanged default output |
| G4 | c4 | for each TOML case file of the inventory that parses as a flow case and each group feature: off in the original, `switch_set` with the on value (`on`, or `true`, or the first allowed value other than off; an `empty` switch an entry `f1109_probe` with `diffusivity = 0.001`) then the off edit of D4; on in the original (a value switch), `switch_set` with the off value then with the original value; the middle text parses and has the feature in the other state; the last text equals the original byte for byte (`g4_on_and_off_returns_the_case_text`) | 0 failures, at least 1 round trip per feature | the acceptance (c4) | 0 | 1 | code verification |
| N1 | c1, c2, c4 | negative controls: (a) `ra_energy` with its kind turned to `conflicts`: G2's comparison disagrees on both its seeds; (b) a `conditions` entry naming the feature `turbulance`: a parse error naming it; (c) an entry of kind `needs`: a parse error naming the kind; (d) a duplicate id: a parse error naming it; (e) the round-trip comparison of G4 given an on edit that changes nothing: reported as not toggled; (f) given an off edit that leaves the added line: reported as not byte-equal (`n1_wrong_inputs_are_refused`) | 6 of 6 refused as stated | rule 16 | 6 of 6 | 1 | code verification |
| DE1 | c1, c5 | `feature_registry_f1108` unedited: A1, A2, A3b, A4, A5, N1 pass on the extended registry (A3 stays its ignored record) | 6 passed, 0 failed | ADR 0955's limits; the brief | 6 passed | 1 | code verification |
| DE2 | c5 | `cargo test -p rcfd-api --release --lib` | 0 failed | rule 7 | 0 failed | 1 | unchanged default output |
| DE3 | c5 | `case_schema_page` unedited | pass | rule 3 | pass | 1 | unchanged default output |
| B1 | c5 | `baseline_hashes` unedited | pass | rule 3; the acceptance (c5) | pass | 1 | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case. Every limit is exact, so the margins are 1.

Beside these, by rule 7: before the registered run `python scripts/fmt_check.py rcfd-api` and
`cargo clippy -p rcfd-api --all-targets -- -D warnings`; after it `cargo test -p rcfd-cli --release --test docs_site`,
`python scripts/roadmap_proposals.py check --start 1138 docs/roadmap/proposals/0956-F-1109.json` and
`python scripts/process_report.py --check`. Each is made once.

**Defaults (rule 3).** No golden, schema, CLI help, tools list, case hash table or `baseline_hashes.rs` is touched; no
additive golden edit is needed. No solver file is changed. The edited existing files are the data file (lines added after
the existing lists, none changed) and `features.rs` (the `conditions` list, `Condition::id`, the two text functions);
nothing outside the tests reads the registry, so no case, mesh or call changes. G3b, DE2, DE3 and B1 check it.

## Negative controls and mutations (rule 16)

N1 holds the negative controls. Planned mutations, each run once on a `git archive` copy of the code commit in the scratch
folder with `--target-dir target/mutation`, `git diff --stat` checked before each, the whole new test file run for each:

| Id | Mutation | Expected to be caught by |
|---|---|---|
| M1 | the data file: `ra_energy` requires `energy.enabled` equal to `false` instead of `true` | G2 (both ra_energy seeds) |
| M2 | `parse` reads the `conditions` list but appends nothing | G1, G2 |
| M3 | `switch_clear` returns the text unchanged | G4 |
| M4 | `switch_set` writes the given value as a string of its JSON text | G4 |
| M5 | the data file: `pc_solids` counts with `ge 0` instead of `gt 0` | G2 (its holding seed) |

M1 is committed as `crates/rcfd-api/tests/feature_registry_f1109.mutation.patch`, first line
`# expect-fail: cargo test -p rcfd-api --release --test feature_registry_f1109 -- g2_registry_fires_exactly_where_the_check_refuses`.

## Decision rule

Done for F-1109 if every clause holds in its registered run with no amendment (G1, G2, G3a, G3b, G4, N1, DE1 to DE3 and B1
all met), the defaults are bit-identical (G3b, DE2, DE3, B1, no golden or table touched) and each mutation M1 to M5 is
caught by a registered check; partial otherwise. A mutation that does not compile is not a run and makes the item partial.

## Not covered

- Per-patch refusals of the group's checks (`boundaries.<name>` keys: the turbulence roles and inlet specs, the multiphase
  velocity and pressure kinds and inlet patch, the compressible characteristic conditions, the variable-density stagnation
  inlets, the electric potential patches, the radiation emissivities, the film gas-shear walls): F-1110's boundary kinds.
- Refusals that need the mesh (the wall count of the turbulence models, the particle walls) or a loaded file (a chemistry
  mechanism's species, a rheology shift table, an expression's symbols such as `T` in an algebraic scalar), and those gated
  by per-entry own keys in a way a condition would only copy line by line (the Schmidt number with `physics.nu`, steady
  two-way coupling with several injections, the evaporating species, the heat-capacity comparison of chemistry, the drift
  flux and wave gravity of multiphase).
- `physics.rho` and `physics.cp` at or below 0 (turbulence, particles, properties): the schema refuses those values first.
- Refusals while a feature is off (`turbulence` roles and `y_plus` reports with a laminar model, `electric` and
  `compressible_bc` keys while off, `energy.viscous_heating` and `energy.heat_source` without variable density): they are
  requirements of the other side's settings, not of the feature being on.
- Run-time refusals in `Simulation::from_geometry`, `timectl` and `sim/sliding.rs` (energy with the fractional step, the
  error control and sliding): not settings checks.
- JSON case files in G4 (a JSON write re-serialises the whole document, so byte equality is not a property of the switch);
  `regions` (per-region turbulence), whose entry is in group F-1110 (question 1); the rheology switch's coverage of a
  shift on a newtonian model.

## Open questions for the maintainer

None of these is taken: each concerns the scope of the item (rule 6).

1. **Per-region turbulence.** F-1109's title names it, and the registry entry `regions` (F-216) is in group F-1110, whose
   title names "F-216 regions". (a) It stays in F-1110, as the registry and F-1110's title have it (recommended: one
   owner per entry; F-1110 covers the zone-attached features); (b) F-1109 takes it in a further registration.
   This work follows (a) as the data file stands, and leaves the entry unedited.
2. **What counts as a requirement or conflict.** (a) Case-level relations to keys outside the feature's tables, as D1
   (recommended: the relations `validate_case` and `set_feature` need; per-patch relations come with the boundary kinds of
   F-1110 and mesh relations with the region inventory of F-1116); (b) every refusal of the checking function, own-key
   ranges included, as conditions.

## Addendum 1: results (2026-11-30)

Commits: registration da69d58b; data file, loader, text edits and tests 2cd640b1; the two misses held as known-miss records
and the committed mutation 4edd663c. Each registered run was made once, in the worktree, with `CARGO_TARGET_DIR` the
scratch folder's `target` and `CARGO_BUILD_JOBS=8`: checks 1 to 5 on 2cd640b1 (4edd663c changes only the new test file's
attributes and adds the patch).

Before the run, by rule 7: `python scripts/fmt_check.py rcfd-api` found formatting differences in the two edited Rust files
only; they were formatted with `rustfmt` before the code commit and the check then passed. `cargo clippy -p rcfd-api
--all-targets -- -D warnings`: clean.

| Id | Limit | Measured | Met |
|---|---|---|---|
| G1 | 16 features, 118 conditions, 0 problems | 16 group features, 118 conditions, 0 problems | met |
| G2 | 236 of 236 seeds agree | 236 of 236 over 118 conditions | met |
| G3a | at least 1 file for each of 16 features | 16 of 16 (25 inventory files parse as flow cases; each feature at its default in 18 to 25 of them) | met |
| G3b | pass | `case_hashes_w48u` 1 passed; `w48v_case_hashes` 0 passed, its one test ignored before this work; 0 failed | met |
| G4 | 0 failures, at least 1 round trip per feature | 25 TOML flow case files, 398 round trips byte-equal, 2 failures | missed |
| N1 | 6 of 6 refused as stated | 5 of 6 | missed |
| DE1 | 6 passed, 0 failed | 6 passed, 0 failed (A3 its ignored record) | met |
| DE2 | 0 failed | 160 passed, 0 failed (4 ignored before this work) | met |
| DE3 | pass | `case_schema_page` 2 passed | met |
| B1 | pass | `baseline_hashes` 3 passed, 0 failed (1 ignored before this work) | met |

**G4, diagnosed.** Both failures are `compressible_density_based` in `example-projects/wind-tunnel/cases/cylinder-re100.toml`
and `cylinder-re200.toml`, which hold `algorithm = "piso"`. The switch `solver.algorithm` is off at `simplec` with the on
value `compressible`: an enumeration whose other values are other settings, not one off value. The feature is off in the
file, so the round trip set `compressible` and then wrote the registry's off value `simplec`, not the file's `piso`. D4's
rule "off writes the off value where the original held the key" is right for a switch whose every off state is the one off
value, and wrong for a switch with an `on` value, where it must restore the original value. The other 398 round trips (the
15 other features in every file, and the compressible switch in the 23 other files) came back byte for byte.

**N1, diagnosed.** Control (e), an on edit that changes nothing, was refused, but by the clear edit ("clear not placed":
the energy key was never added, so there was nothing to clear), before the comparison whose message the control names
("not toggled"). A set-up defect of the control, not of the code under test: `round_trip` makes the off edit before the
toggle comparison. The other five controls were refused as stated.

By rule 2 the two tests are kept as ignored records with their limits intact and the measured numbers in their reasons:
`g4_on_and_off_returns_the_case_text_known_miss` and `n1_wrong_inputs_are_refused_known_miss` (4edd663c). They were not run
again.

**Mutations**, on a `git archive` copy of 2cd640b1 made a git repository of its own, `--target-dir target/mutation`, the
whole new test file run for each; `git diff --stat` showed one file changed before each (M1 and M5 the data file, M2 to M4
`features.rs`), each compiled, the copy was clean after each and was deleted after the runs. Each mutated line is on the
path of the check that caught it: the seeds of `ra_energy` and `pc_solids` evaluate the mutated conditions, G1 and G2 read
the merged conditions, and G4 calls both text edits on every file.

| Id | Caught by |
|---|---|
| M1 | G2 (234 of 236: both `ra_energy` seeds differ) |
| M2 | G1 (0 conditions, 119 problems) and G2 (0 of 236) |
| M3 | G4 (369 failures against the 2 of the unmutated run) |
| M4 | G4 (350 failures) and N1 |
| M5 | G2 (235 of 236: the holding seed of `pc_solids`) |

Five of five caught. M3 and M4 were caught by G4, which is now a known-miss record, so in the tip G1 and G2 keep catching
mutations of the data file and the merge, and nothing running catches a mutation of the text edits. M1 is the committed
patch `crates/rcfd-api/tests/feature_registry_f1109.mutation.patch`; `git apply --check` passes for it and for F-1108's
patch.

**Deviations.** D3 said the `conditions` list is appended after the existing lists; it was inserted before `features`,
because appending would have changed the line that closes `not_features` (a comma), and the registration's stronger
promise is that every existing line stays as it is (the data file's diff: 120 lines added, none removed). No limit was
changed, no registered run was repeated, and no test was removed or loosened.

**Not run.** Nothing registered was left out.

**Size (actual):** partial; 1; 0; 3; 330000.

**Decision by the registered rule: partial.** c1, c2, c3 and c5 hold in their registered runs (G1, G2, G3a, G3b, DE1 to
DE3, B1), the defaults are bit-identical and the five mutations were caught, but c4's check G4 missed (2 round trips of the
compressible switch) and the negative controls N1 missed one control's stated reason.

### Open questions for the maintainer

Questions 1 (per-region turbulence) and 2 (what counts as a requirement or conflict) stand as registered above, not taken.

3. **The follow-up of the misses.** (a) A registration under F-1109 (rule 13) that makes the off edit of a switch with an
   `on` value restore the original value, puts the toggle comparison of `round_trip` before the off edit, and runs G4 and
   N1 again (recommended: the cause is one rule, and the item closes on its own acceptance); (b) leave c4 to `set_feature`
   (F-1115), which writes the switch through revisions. Not taken: it concerns the status of the item.

### For the lead: roadmap entries

> Status of F-1109: partial.

> ADR 0956, 2026-11-30, partial: 118 requirements and conflicts of the 16 flow-model features taken from the checks the code makes today (by file, function and line) in a new conditions list of the feature registry, with switch text edits; the registry fires exactly where the check refuses on 236 of 236 seeds, every feature is at its default in the inventory with the hash tables and baseline_hashes unchanged, 5 of 5 mutations caught; the on-and-off round trip missed 2 of 400 (the compressible switch over solver.algorithm = piso) and one negative control missed its stated reason.

> Gap of F-1109: The on-and-off round trip (c4) returns 398 of 400 case texts byte for byte; the compressible switch, which shares solver.algorithm with other algorithms, is turned off to simplec instead of the file's own piso (2 files). One negative control of the round trip stops before the comparison it names. A registration under F-1109 that restores the original value for a switch with an on value and runs G4 and N1 again closes it.

## Answers of the maintainer (2026-11-30), written by the lead

Taken by the lead on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always): question 1, option (a); question 2, option (a); question 3, option (a), ADR 0960 under F-1109.

Merged at 7a267b69.
