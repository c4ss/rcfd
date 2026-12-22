# ADR 1327: F-1257 registration: `[mesh.sliding] keep_interface_flux`, the case key of the kept interface flux

Status: **REGISTERED 2026-12-22, written before any code of F-1257 and before any run of its checks.** Results go in addenda at the end;
nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. The task came as a message of the lead with no brief file of
its own; the library half was issued by `docs/adr/briefs/f1251-keep-interface-flux.md` ([the brief](briefs/f1251-keep-interface-flux.md)). It follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1257-keep-interface-flux`, base 93d10b05d (the
branch of F-1047, which changes the same check). Scratch folder `E:/projects/cfd/w49i-work/f1257-keep-interface-flux-scratch`.

Size (agent): done; 0; 0; 0; 400000

## The acceptance, by clause

(a) An optional key of `[mesh.sliding]`, absent by default, switches on the opt-in of
[ADR 1292](1292-f1251-registration-sliding-step-keeps-the-interface-flux-at-rest.md); (b) a case with it gives the bits of the library run with
`set_sliding_keep_interface_flux(true)` on the annulus and the sector pair; (c) the planar slider and the settings that ADR 1292 refuses give
located errors; (d) a case without the key keeps its bits and (e) its schema output apart from the additive row.

## What was read

The item; ADR 1292 and [ADR 1308](1308-f1047-registration-case-key-of-bdf2-on-the-sliding-mesh.md), whole; `sim/sliding.rs` (schema, `check`, `new_sliding`, the
setter), `set_sliding_keep_interface_flux` in `sim.rs`, `keep_interface_flux_available` in `motion_mesh.rs`, `features.rs`, `rules/feature_registry.json`; the tests
`sliding_keep_flux_f1251.rs`, `sliding_bdf2_case_f1047.rs`, `feature_registry_f1111.rs`. Nothing was built or run.

## Design

**D1. The key is the switch.** `keep_interface_flux`, a boolean, default false. `new_sliding` builds the run as today, then calls
`set_sliding_time_scheme` where the scheme is BDF2 (ADR 1308), and then, with the key true, `set_sliding_keep_interface_flux(true)`. So the run is the library's by
construction, and whatever the switch refuses is refused at `mesh.sliding.keep_interface_flux`. Nothing in rcfd-fv or rcfd-turb changes. The key is left out
of the case hash at its default.

**D2. The static check**, before any mesh, refuses at the key what ADR 1292 D4 lists and a case can say:

| ADR 1292 refuses | In a case | Refused at the key |
| --- | --- | --- |
| the planar slider | `[mesh.sliding]` on `box_2d` | yes |
| the step-consistent Rhie-Chow form | `solver.rhie_chow.step_consistent = true` | yes |
| the fractional step | `solver.time_advance = "fractional_step"` | yes, beside the refusal at its own key that every sliding case has |
| `coupled_ddt_correction` | no case key sets it (check R3) | not reachable; the switch refuses it all the same |

**D3. BDF2 with the key is allowed**, not refused: ADR 1292 D4 supports it, its check H holds the frozen join to `1e-12` with BDF2 on both pairs, laminar. SST with BDF2 it only recorded
(P2). As a case can now ask for all three together, check Z runs them. If a BDF2 row of Z misses, BDF2 with SST and the key is refused at the key by an amendment.

**D4. Accepted without a check of its own**, as the library does: rotor walls that deform, where the key has no effect (ADR 1292 D4, their step at rest keeps the flux already), the radial inlet,
turning walls and the consistent correctors, which ADR 1292 does not name. For these only (b) is claimed.

**D5. The registry.** One condition `sl_keep_interface_flux` of the feature `sliding` says D2. It goes into a list of its own, `conditions_f1257`, since the existing lists have registered lengths
(Z1 of `feature_registry_f1111.rs`); this is how groups were added before.

**D6. Texts.** The key's row in the schema, `docs/case-schema.md`, `docs/dynamic-mesh.md` (it says "library only") and the setter's comment. The Studio inventory gets its one row (approved in advance).

## Checks

In `crates/rcfd-api/tests/sliding_keep_flux_case_f1257.rs`, once, in release. The set-ups are those of ADR 1308 (annulus 144 x 8 and 120 x 8, sector 24 x 8 and 20 x 8, `dt` 0.005). "Stops and starts" is
the angle `2 min(t, 0.015) + 2 max(0, t - 0.035)`: three steps turning, four at rest, then turning.

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| K1 | a, b | the case with the key against the case without it and the setter called, 12 steps, on both pairs: at rest, turning, stopping and starting, laminar and SST, Euler and BDF2, a solved motion explicit and sub-iterated, a radial inlet, consistent correctors: velocity, pressure, flux, points, face viscosity, k, omega, nu_t, the motion | equal bits after every step | acceptance; tolerances row 1 | equal | exact | code verification |
| K2 | b | the same against the case without the key: where the rotor rests in some step, velocity, pressure and flux differ; where it always turns, equal bits | as stated | negative control of K1; ADR 1292 D2 | as stated | exact | code verification |
| Z | b | the case with the key at 0 rad/s against the case without `[mesh.sliding]`, 10 steps, both pairs, laminar and SST, Euler and BDF2 (8 rows): velocity, pressure, k, omega, nu_t | `<= 1e-12` relative | ADR 1292 Z, ZL, H | 1e-13 | 10 | code verification |
| R1 | c | the planar slider, the step-consistent form, the fractional step, each with the key: `Simulation::new` and the static check give an error at the key that names the setting; the same case without the key has none there | refused | acceptance | refused | exact | code verification |
| R2 | c | the same three without the key, the setter called where the case is built: the library refuses too | refused | ADR 1292 E | refused | exact | code verification |
| R3 | c | no key of the case schema is named `coupled_ddt_correction` | none | D2 | none | exact | code verification |
| R4 | c | the registry condition on every case of K1 and R1 | fires exactly where the check refuses | ADR 1308 K5 | agrees | exact | code verification |
| B1 | d | the key written `false`: bits and case hash of the case without it | equal | acceptance | equal | exact | unchanged default output |
| B2 | d | unedited: `baseline_hashes`, `case_hashes_w48u`, `motion_mesh_bits_f1065`, `sliding_case_f303`, `sliding_sector_case_f711`, `sliding_planar_case_f729`, `sliding_sst_f1046`, `sliding_keep_flux_f1251`, `sliding_bdf2_case_f1047`, `sliding_bdf2_f1047` | 0 failed | rule 3 | 0 failed | exact | unchanged default output |
| S1 | e | the case schema as published, of the base and of the head, compared by a script | one property more, `mesh.sliding.keep_interface_flux`; nothing else differs | acceptance | one | exact | unchanged default output |
| S2 | e | every test file of the workspace that hands over or reads a schema, an inventory, a feature list or a diagnostics list, found by a search of the code (the pattern and the list go in the addendum), and `--lib` of rcfd-api and rcfd-mcp, `docs_site`; for the Studio its unit tests | 0 failed | the task; rule 7 | 0 failed | exact | unchanged default output |

### Mutations

In a copy with a build folder of its own: MK1 `new_sliding` does not call the switch: K1 (committed beside the test). MK2 the check leaves out the step-consistent form: R4. MK3 the condition leaves out the planar slider: R4.
MK4 the switch is called before the time scheme: recorded, since the order may not matter.

## Decision rule

Every row met in the one registered run and MK1 to MK3 caught: **done**. A row that misses is recorded with its limit and becomes an ignored `*_known_miss` test, and the item is **partial**. If an existing test asks for something this
design breaks, that step stops and the test is listed for the maintainer.

## What is not covered

What ADR 1292 lists: the pressure pulse of a start from rest, the defect carried over a turning step, the order in time across rest and turning. Whether the combinations of D4 at rest equal a frozen run.

## Amendment 1 (2026-12-22): the key is left out of the written case at its default; written before the corrected run

The registered run on 8e4629b12 met K1, K2, Z, R1 to R4, B1, B2 and S1. **S2 missed** in two existing tests, both not edited:

| Test | Row | Measured |
| --- | --- | --- |
| `sliding_deforming_case_f1044`, `d1_a_case_without_the_table_and_the_schema_keep_their_bytes` | written text and JSON of a case with `[mesh.sliding]` and without the key | the text and JSON digests differ from the record; the case hash is equal |
| `inertia_inside_project_f1261`, `e1_cases_inside_the_project_keep_their_bytes` | the bytes of three `validate_case` reports | 0xc2b16647d5399529, recorded 0xe88cc0d1463206b2; the runs are equal |

Cause: a case written out by the engine lists every key, so a sliding case without the key was written with `keep_interface_flux = false`. The runs and the case hash keep their bits, but the
written case does not, and the item says "absent by default". So the tests are right and D1 was incomplete.

**D1, completed.** The field also takes `write_omit_default()` (ADR 1109, amendment 4): at `false` the key is neither in the written text and JSON nor in the `required` list of the published schema. With `true` it is written.
No test is edited and no limit changes. Row S1 becomes stricter by itself: in the first run the head differed by the property and its entry in `required`; now by the property alone.

**New row W1**, in the same test file: a sliding case without the key and the same with the key `false` are written with equal text and JSON that do not contain the key; with `true` the text contains it and reads back
as the same case. Limit: equal, exact; source: the acceptance ("absent by default").

As the code changes, the corrected run repeats every row (K1 to W1, B2, S1, S2) and the mutations.

## Addendum 1 (2026-12-22): results

The corrected run of amendment 1 on c68ef8c63, once, in release on Windows. Every row met.

| Row | Limit | Measured | Met |
| --- | --- | --- | --- |
| K1 | equal bits after every step | equal in the 26 cases, 5 to 10 quantities, 12 steps | yes |
| K2 | as stated | where the rotor rests velocity, pressure and flux differ (with SST also face viscosity, k, omega, nu_t); where it always turns, equal bits | yes |
| Z | `<= 1e-12` | met in the eight rows; the print has two decimals, 0.00, so the margin is not known | yes |
| R1, R2 | refused | the three at the key, and by the library without it | yes |
| R3 | none | none | yes |
| R4 | agrees | agrees on every case of K1 and R1 | yes |
| B1, W1 | equal | equal | yes |
| B2 | 0 failed | 10 files, 60 passed, 0 failed, 15 ignored | yes |
| S1 | one property more | `mesh.sliding.keep_interface_flux`, nothing else | yes |
| S2 | 0 failed | the 185 files below, `docs_site`, `sliding_planar_case_f729` of rcfd-cli and the two `--lib`: 1275 passed, 0 failed, 160 ignored; Studio unit tests 575 passed, 0 failed, 29 skipped | yes |

**The first run**, on 8e4629b12, met every row but S2 (amendment 1): 1272 passed, 2 failed. Both tests pass on the build of the base and on c68ef8c63.

**BDF2 with the key** is allowed: its four rows of Z are met, with k-omega SST too, so no amendment refuses it.

**Mutations**, on the corrected code. MK1: K1 fails at the first step at rest, and Z fails. MK2: R4 and R1 fail. MK3: R4 fails. MK4: nothing fails, so the order of the two switches does not matter (recorded).

**The search of S2.** `git grep -lE` over `crates/*/tests/*.rs` with
`case_schema|solid_schema|json_schema|settings\.schema|schema::|inventory\.json|FeatureRegistry|feature_registry|list_features|validate_case|setup_graph|case-schema\.md|schema_ui|dynmesh::check|rcfd_api::rules|"check"|check_case|tools/list|tools_list|"diagnostics"|Vec<Diagnostic>|\.check\(`:

- rcfd-api (115): analysis_setup_f1123, case_facts_adr0737, case_schema_page, cgrid_case_w34a, cht_case, coupled_cht, dispersion_f255, droplet_feedback_f326, electric_case, erosion_presets_f254, f126_interfaces_transient_coupled, f616_superelement_case_default_bits, f894_bit_identity, fan01_mesh_w35d, fan01_p10_w36d, fan01_wall_metric_w49k, fan_cgrid_case, feature_registry_f1108, feature_registry_f1109, feature_registry_f1109_restore, feature_registry_f1110, feature_registry_f1111, feature_registry_f1112, feature_registry_f1113, feature_registry_f1140, feature_registry_f1230, film_gas_f292, frame_motion_f1071, inertia_inside_project_f1261, mesh_exclude_f1119, mesh_interfaces_f1030, mesh_params, mesh_transform_w48u, mixing_plane_run, mixture_cavitation_tree, motions_connectors_f1069, native_mesh_f1087, participation_checks_f1118, particles_case, particles_ext_case, periodic_pairs_f1029, phase_change_case, physics_schema, region_motion_f1070, registers, registry_setups_w39a, revolved_sector_w45b, rotor_walls_f1250, rules_w19c, runctl, sa_relax_nut_second_case_f967, sb_solid_case, schema_defaults_f834, service_base_dir_w48j, setup_warnings_w49j, setup_warnings_w49j_meshes, sgs_tree, si_solid_case, si_solid_case_dynamic, sliding_bdf2_case_f1047, sliding_deforming_case_f1044, sliding_keep_flux_case_f1257, sliding_named_interface_f1031, sliding_pressure_keys_f1199, sliding_sector_coincidence_f730, sliding_sector_named_interface_f1092, sliding_swirl_report_f1203, sliding_turned_axis_f1209, solid_case_advanced_f435, solid_case_arrhenius_creep_f1014, solid_case_elastic_bbar_f1010, solid_case_excluded_sets_f1120, solid_case_fan_blade_f593, solid_case_fatigue_fields_f533, solid_case_hyperelastic_f621, solid_case_inertia_f842, solid_case_load_only_combined_f1122, solid_case_load_only_f1122, solid_case_load_only_rigid_f1122, solid_case_nl_transient_f1142, solid_case_nonlinear_default_bits_f973, solid_case_nonlinear_f973, solid_case_part2_f435, solid_case_ply_results_f1041, solid_case_random_f565, solid_case_reduction_keys_f889, solid_case_rigid_region_f1121, solid_case_shell_sections_f1040, solid_node_set_box_default_count_f1028, solid_node_set_box_default_f1028, solid_node_set_selectors_f1028, solid_reads_motion_history_f1074, solid_rigid_modes_f1080, solid_speed_history_f1073, solid_speed_history_prestress_f1211, sst_dynamic_mesh_case_f1259, sst_dynamic_mesh_f1048, sv301_service_w48z, thermal_extras_case, turb_models, ui_byte_identity_adr0730, ui_metadata_adr0730, validate_case_faulty_cells_f1248, validate_case_mesh_topology_corrected_f1079, validate_case_mesh_topology_f1079, validate_case_mesh_topology_landing_f1079, validate_case_shell_default_bits_f1247, validate_case_shell_normals_corrected_f1247, validate_case_shell_normals_f1247, vof_tree, vof_wiring_tree, w34c_component_diagonal_transient, w48v_adaptive_correctors, wall_film_f253, wall_interaction_f254.
- rcfd-mcp (53): build_mesh_2d_blocks_f1090, build_mesh_annulus_pipe_f1091, build_mesh_f1088, canvas_follow_f986, canvas_layout_f977, canvas_live_f979, canvas_picture_f984, canvas_process_f978, canvas_view_f976, case_facts_adr0737, default_f1, define_region_f1027, design_dist_keys_f895, design_journal_f274, design_uq_sobol_f339, doc_counts_f1021, example_projects_w48h, excluded_role_f1120, excluded_zone_f1119, export_view_f980, export_view_f996, golden_every_tool_f1001, import_mesh_units_f1024, inspect_mesh_f1023, inspect_mesh_families_f1158, inspect_mesh_list_f1023, list_features_f1026, list_features_f1075, list_features_f1114, load_only_role_f1122, mesh_setup_f272, overset_features_f312, project_list_f270, project_runs_w48f, project_w48f, region_roles_f1117, rigid_role_f1121, rotor_rules_f1033, setup_graph_f1076, show_view_case_forms_f1009, show_view_description_f1005, show_view_description_f987, show_view_section_f1007, solid_tools_f405, start_run_golden_f1002, start_run_store_description_f862, structural_run_f990, sv301_mcp_w48z, tool_list_adr0730, tool_list_f275, validate_case_corrected_f1032, validate_case_f1032, validate_case_feature_rules_f1116.
- rcfd-workspace (8): build_mesh_axial_fan_f1096, build_mesh_registry_f1098, build_mesh_solid_f1097, cgns_import_f1232, import_units_f1024, mesh_f272, new_case_f271, solid_run_f990.
- rcfd-cli (8): check_inputs_adr0739, check_refine_adr0737, cli, solid_shell_warnings_f1040, ui_cli_adr0730, w19c_run_control, w48v_coupling_warning, w49j_warnings.
- rcfd-runner (1): sites_adr0739.

**Beside the registered rows.** The Studio window tests that hand over the engine's schema, `settings-rcfd`, `settings` and `case-editor` (headless): 24 passed.

**Deviations.** The first Studio unit run had 5 failures because the app was not built; after `npm run build` there were none, in three runs. Amendment 1 cites amendment 4 of ADR 1109 for `write_omit_default`; it came with its amendment 3.
The Studio inventory has one row more and `docs/studio-coverage.md` its counts, both written by the generator. No existing test was edited.

Size (actual): done; 1; 0; 0; 400000

**Decision.** Every row met, MK1 to MK3 caught: **F-1257 is done.**

### For the lead: roadmap entries

> status: done

> ADR 1327, 2026-12-22, done: [mesh.sliding] keep_interface_flux = true runs from the case file and gives the bits of Simulation::set_sliding_keep_interface_flux after each of 12 steps in 26 cases (annulus and sector, laminar and k-omega SST, Euler and BDF2, at rest, turning, stopping and starting, solved and sub-iterated motion). A rotor at 0 rad/s equals the run without the table within 1e-12 in eight rows, four of them BDF2. Refused at the key: the planar slider, solver.rhie_chow.step_consistent, time_advance = fractional_step. Without the key the runs, the case hash and the written case keep their bits, and the case schema has one property more.

The same entries are in `docs/roadmap/proposals/1327-F-1257.json`.
