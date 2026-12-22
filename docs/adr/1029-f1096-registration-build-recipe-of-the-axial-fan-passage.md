# ADR 1029: F-1096 registration: build recipe of the axial fan passage (h_slit and c_grid) from the mesh.fan parameters

Status: **REGISTERED 2026-12-05, written before any code of F-1096 was committed and before any run of its checks.**
Before this commit the code and the test were drafted in the worktree, uncommitted, so that each planned mutation could be
compiled on a scratch copy before registering (the lead's instruction for this brief); none of the checks below was run.
The nine registered cases R1 to R9 were built once each by today's generator through the base's binary (`rcfd
check-mesh` and, for R1, R2 and R9, `rcfd check`) to confirm that the generator accepts them: R1 13784 cells, R2 13524 (6
patches, no blade), R3 to R7 11536 each, R8 13332, R9 11760 (6 patches); that is a check of the inputs, not of this item.
The branch was at d6911300 (main with the local merge of the done F-1098 branch and the brief); `df -h /e` gave 434 GB
free on E: and 15 GB of RAM were free. Results go in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1096-build-recipe-axial-fan.md` ([the brief](briefs/f1096-build-recipe-axial-fan.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1096-build-recipe-axial-fan`,
at the brief's commit d6911300 (the fixed base of this work). Scratch folder
`E:/projects/cfd/w49i-work/f1096-build-recipe-axial-fan-scratch`, `CARGO_TARGET_DIR` its `target`, `CARGO_BUILD_JOBS=8`,
`TMP` and `TEMP` its `tmp`. Roadmap item F-1096 (deps F-1088), scoped by
[ADR 0942](0942-retiring-the-mesh-generator-enumeration-build-tools-feature-toggles-and-region-roles-plan.md) (key
`build-recipe-axial-fan-sector`, its A2 to A4 and the equivalence check E1 to E3). It adds a family to the tool of
[ADR 0988](0988-f1088-registration-build-mesh-tool-and-the-cavity-2d-family.md) (F-1088), beside those of
[ADR 1008](1008-f1091-registration-build-recipes-of-the-annulus-and-pipe-family.md) (F-1091),
[ADR 1012](1012-f1097-registration-build-recipes-of-the-solid-box-and-fan-blade.md) (F-1097) and
[ADR 1020](1020-f1098-registration-build-recipes-of-the-benchmark-registry.md) (F-1098).

Before this registration, on the base d6911300, as the brief asks: `cargo test --release -p rcfd-workspace --test
build_mesh_registry_f1098` gave 5 passed, 0 failed, 0 ignored.

Size (agent): done; 0; 0; 2; 330000

## The item

The acceptance of F-1096, read from `docs/roadmap.json` by a script (equal to the brief's text):

> Every limit not stated here is registered in the ADR before the run. build_mesh takes the family axial_fan_sector with every key of mesh.fan (crates/rcfd-api/src/fan_case.rs) as a build parameter, the station checks of fan_case.rs refusing with today's texts, and records n_blades, the sector angle and the rotor zone as provided structures; both shipped fan examples (cases/axial_fan_sector, cases/axial_fan_cgrid) and the example project's fan01 case are in the inventory. Equivalence E1 to E3 of ADR 0942, for each generator of the family and each case of the inventory that uses it (the case files case_hashes_w48u.rs reads, the inline cases of baseline_hashes.rs, read and not edited, and cases of the registration that cover every option of the family): E1, the mesh written by the build tool and read back from its file equals the generator's mesh in memory (content_hash, the bits of every coordinate, every patch's kind, start, size, periodic partner and rotation, every zone); E2, its derived geometry (face centres, area vectors, cell centres, volumes) is equal bit for bit; E3, the case run with mesh.file naming the built file gives the field and face-flux bits of the generator path after the registered iterations, hashed as baseline_hashes.rs hashes them. A difference is a known miss with a diagnosis, never a tolerance, and the family stays disabled in the translator until E1 to E3 pass. Defaults keep their bits: a case, mesh or call that does not use the new capability gives the bytes it gave before, and baseline_hashes.rs and the case and mesh hash tables pass unedited.

Clauses: **a1** `build_mesh` takes the family `axial_fan_sector` with every key of `mesh.fan` as a build parameter;
**a2** the station checks of `fan_case.rs` refuse with today's texts; **a3** the file records `n_blades`, the sector angle
and the rotor zone as provided structures; **a4** both shipped fan examples and the example project's fan01 case are in
the inventory; **a5** E1; **a6** E2; **a7** E3, a difference a known miss with a diagnosis; **a8** the family stays
disabled in the translator until E1 to E3 pass; **a9** defaults keep their bits, `baseline_hashes.rs` and the case and
mesh hash tables pass unedited.

## What was read

AGENTS.md, the rules (version 6) and the brief, in full, before any other work. The roadmap entry of F-1096 (by a
script). [ADR 0942](0942-retiring-the-mesh-generator-enumeration-build-tools-feature-toggles-and-region-roles-plan.md) in
full (A2 to A4: the provided structures a build records; E1 to E3; the answers of 2026-11-30).
[ADR 1008](1008-f1091-registration-build-recipes-of-the-annulus-and-pipe-family.md) in full and
[ADR 1020](1020-f1098-registration-build-recipes-of-the-benchmark-registry.md) lines 1 to 40 and 153 to 255, for the
form. At d6911300: `crates/rcfd-api/src/fan_case.rs` in full (317 lines: the schema of `mesh.fan`, 50 keys;
`station_problems`, `station_path`, `fan_of`, `spec_of`, `cgrid_spec_of`, `build`); `crates/rcfd-workspace/src/build.rs`
in full (527 lines), `build/registry.rs` in full (186 lines), `build/solid.rs` lines 1 to 60 and 232 to 374;
`crates/rcfd-io/src/native_mesh.rs` lines 1 to 152, 495 to 520 and 700 to 800 (the sections; a section the build does not
know is kept in `NativeMesh::other` and written back; `mesh_differences`); `crates/rcfd-mesh/src/fan.rs` lines 224 to 340
(`sector_angle` is `TAU / n_blades`; `validate` and its station paths `stations[i].<field>`); `fan_mesh.rs` lines 462 and
685 to 697 and `fan_cgrid.rs` line 2394 (both set the seam pair `seam_lo` / `seam_hi` with the rotation about +z by
`fan.sector_angle()` and the cell zone `rotor` of every cell; an empty `blade` patch is left out);
`crates/rcfd-mesh/src/mesh.rs` lines 94 to 99 and 710 to 740 (`set_periodic_rotation`: `seam_hi` holds the inverse, its
angle negated); `crates/rcfd-api/src/refine.rs` lines 10 to 27 (`count_keys` is `None` for this generator, so the family
records no `recipe_counts`); `crates/rcfd-api/src/sim.rs` line 993 (the dispatch to `fan_case::build`); the three fan
cases of the inventory; `crates/rcfd-api/tests/fan_sector.rs` in full and `fan_cgrid_case.rs` lines 1 to 80 (the small
passages, the physics of the shipped examples); `baseline_hashes.rs` lines 1 to 30 and the generators of its cases
(`cavity_2d`, `box_2d` and five files of `cases/`, none on this generator); `case_hashes_w48u.rs` lines 1 to 60 and its
record's rows of the two shipped fan examples; the build_mesh tests of F-1088 (`build_mesh_f1088.rs` lines 330 to 660),
F-1091 (`build_mesh_annulus_pipe_f1091.rs` lines 1 to 130, 290 to 375 and 655 to 972) and F-1098
(`build_mesh_registry_f1098.rs` lines 1 to 340 and 595 to 672), and F-1097's refusal (j) (`build_mesh_solid_f1097.rs`
lines 990 to 1020); `docs/process/tolerances.md` row "Bit-identity of default output"; the row of `build_mesh` in
[the tool page](../mcp-tools.md). No outside source: the work calls today's generator unchanged and compares bits, so
there is no algorithm and no reference value to cite (rule 4).

**Rule 2, the existing tests read before registering.** The tests that name a build_mesh family (`build_mesh_f1088.rs`,
`build_mesh_same_transform_f1088.rs`, `build_mesh_annulus_pipe_f1091.rs`, `build_mesh_solid_f1097.rs`,
`build_mesh_registry_f1098.rs`, and the tool-list tests `tool_list_f275.rs`, `project_list_f270.rs` and
`list_features_f1026.rs`, which hold the description): no test asserts that `axial_fan_sector` is refused or that the list
of valid families is exactly a given list; the refusals of an unknown family (F-1088 C6 (a) and (b), F-1097 S4 (j),
F-1098 R4 (i)) ask that the message contains named families, which a further name keeps. No test of a family selects
its inventory in a way this family enters (F-1088 keeps `cavity_2d`, F-1091 its six generators). The tests that read
`mesh.fan` or pin the fan cases' hashes (`case_hashes_w48u.rs`, `case_facts_estimate_files_adr0844.rs`, `fan_sector.rs`,
`fan_cgrid_case.rs`, `cgrid_case_w34a.rs`, the FAN-01 tests `f870_*` to `f885_*`, `exp_rot_pc.rs`) run `rcfd-api` code,
which this work does not change (N1 checks it). No existing test is expected to fail; none is edited.

**The family name.** `axial_fan_sector` is not a family at d6911300: the families are `cavity_2d`, `cylinder_ogrid`,
`annulus_3d`, `annulus_3d_interface`, `annulus_3d_stage`, `annulus_3d_sector`, `pipe_sweep`, `registry_cavity_2d`,
`registry_channel`, `registry_box`, `registry_backward_step`, `box` and `fan_blade`; a call naming `axial_fan_sector` today
gets the refusal "unknown family ... ('axial_fan_sector' is a generator of mesh.generator but not yet a build family)".

Arithmetic beforehand (read, not run). The inventory walk of `case_hashes_w48u.rs` (`cases/`, `example-projects/*/cases`
and `*/meshes`, `crates/*/tests/fixtures`, the fenced `toml` blocks of `docs/**/*.md`) finds three files that name the
generator: `cases/axial_fan_sector/axial_fan_sector.toml` (h_slit, 13332 cells by its hash record),
`cases/axial_fan_cgrid/axial_fan_cgrid.toml` (c_grid, pursuit, 11536 cells) and
`example-projects/axial-fan/cases/fan01-passage-upwind.toml` (c_grid, camber_seam_h, 16 stations, k-omega SST). A search
of the fenced `toml` blocks of `docs/` for `axial_fan_sector` or `[mesh.fan` finds none; the fixtures hold none. With R1 to
R9 the inventory is 12 cases. Estimates, not limits.

## Design

**D1. The family.** A new module `crates/rcfd-workspace/src/build/fan.rs` holds the family `axial_fan_sector` with the 50
keys of `mesh.fan` (the fields of `fan_case::schema`, sorted) as its parameters, the station lists among them.

**D2. The build.** The call's `params` become the `mesh.fan` table of the legacy case `{"mesh": {"source": "generator",
"generator": "axial_fan_sector", "fan": params}}`, read by `Case::from_json`, and the mesh is `rcfd_api::sim::build_mesh`
of that case, which calls `fan_case::build` (the station checks, `fan_of`, both topologies, every construction and
grading) unchanged. The materialised parameters are the case's `mesh.fan.<key>` for every key, tagged `default` when the
call did not give it. The recipe is that of the flow families (form 1, one step of kind `build`). The native file records
no `recipe_counts` (`count_keys` gives none for this generator).

**D3. Refusals.** A key that is not of the family is refused at `/params/<key>` with the valid names and, when the case
reader names that key, its text ("today's generator says: ..."), as F-1088. Otherwise every diagnostic of the case reader
or of the generator is passed with its message unchanged and located: `mesh.fan.<key>` at `/params/<key>`,
`mesh.fan.<key>[i]` (the station path of `fan_case::station_path`) at `/params/<key>/<i>`, anything else at `/params`.

**D4. The provided structures.** The native file of ADR 0944 has the provided sections `lattice`, `layer_stack`,
`interface_blocks` and `recipe_counts`, and keeps in `NativeMesh::other` every section it does not know. The fan's
structures are written as the section `provided/fan_sector`, the JSON `{"n_blades": N, "sector_angle": <the bits of
fan_of(case).sector_angle()>, "seam_pair": ["seam_lo", "seam_hi"], "rotor_zone": "rotor"}`, the angle as its `f64` bits
as the file stores every `f64`. The mesh itself carries the seam pair with its rotation and the zone. `rcfd-io` is not
changed: today's reader keeps the section and writes it back; a typed field of `Provided` is open question 2. The reply's
`provided` gains `fan_sector` with the section's values, the angle as a number (`sector_angle`, radians) and as its bits
(`sector_angle_bits`); a reply of any other family is unchanged.

**D5. Verify.** `verify = true` on a fan file rebuilds the mesh and the section from the recorded values and writes the
bytes with the recorded recipe, as the registry branch does.

**D6. The edits of `build.rs`, exactly five, each adding lines and removing none:** e1 `mod fan;`; e2 the family's name in
`family_names` (the list of valid names); e3 the dispatch of a call to `fan::build` when the family is
`axial_fan_sector`, before `build_family`; e4 the reply's `provided.fan_sector` when the written bytes hold the section;
e5 the verify branch of D5, before the flow families'. No generator, solver, reader or case-reader code changes; no
golden. The description of `build_mesh` in the tools list is not changed (open question 1); the row of `build_mesh` in
[the tool page](../mcp-tools.md) gains the family (a page; it holds no fenced `toml` block).

**D7. No translator (a8).** At d6911300 no translator exists (F-1102 is todo; `git grep -n migrate_case d6911300 --
crates` finds nothing). This work adds none.

## The registered cases

Each a case text in the new test file. H is the mesh control set of `cases/axial_fan_sector` (`n_up` 8, `n_chord` 12,
`n_down` 8, `n_side` 10, `n_mid` 1, `n_span` 16, `n_gap` 7, `n_bl` 2, `growth` 1.2, `first_cell_height` 1e-3); C is that of
`cases/axial_fan_cgrid` (`topology` c_grid, `n_up` 8, `n_chord` 16, `n_down` 8, `n_side` 10, `n_nose` 4, `n_core` 1,
`n_span` 14, `n_gap` 7, `n_bl` 2, `growth` 1.2, `first_cell_height` 1e-3). The physics of every R is that of the shipped
examples (nu 0.02, rho 1; inlet fixed (0, 0, 1); outlet zero gradient, pressure fixed; hub fixed; blade fixed, left out
when `include_blade = false`; shroud fixed at the velocity expressions 20 y and -20 x; `[sources.frame]` a rotating frame
about +z at 20 rad/s with the centrifugal term; simplec, upwind). Iterations of E3: 60, as `baseline_hashes.rs`.

| Case | `[mesh.fan]` |
|---|---|
| R1 | H with `n_mid` 2, `growth` 1.15, `family` circular_arc, `n_blades` 7, `r_hub` 0.12, `r_tip` 0.32, `tip_clearance` 0.008, `axial_extent` 0.75, `z_le_root` 0.32, `hub_chord` 0.11, `tip_chord` 0.08, `hub_stagger` 30, `tip_stagger` 15, `hub_camber` 0.05, `tip_camber` 0.03, `camber_pos` 0.45, `hub_thickness` 0.09, `tip_thickness` 0.05, `hub_sweep` 0.005, `tip_sweep` 0.015, `hub_lean` 0.002, `tip_lean` 0.008, `trunc_le` 0.03, `trunc_te` 0.02 |
| R2 | H with `first_cell_height` 0, `include_blade` false, `y_plus` 20, `ref_speed` 50, `nu` 2e-5 |
| R3 | C with `c_grid_construction` smoothed, `front_gap` 0.4 |
| R4 | C with `c_grid_construction` camber_seam |
| R5 | C with `c_grid_grading` radial_geometric |
| R6 | C with `c_grid_grading` wake_geometric |
| R7 | C with `c_grid_grading` radial_wake_geometric |
| R8 | H with `station_radius` [0.1, 0.2, 0.3], `station_chord` [0.1, 0.085, 0.07], `station_stagger` [35, 27.5, 20], `station_camber` [0.04, 0.04, 0.04], `station_thickness` [0.1, 0.08, 0.06] (the optional lists left empty) |
| R9 | C with `include_blade` false |

With the inventory, every key of `mesh.fan` holds a value other than its default in at least one case (the fan01 case
gives `station_camber_pos`, `station_sweep`, `station_lean` and `c_grid_construction` camber_seam_h; the shipped c_grid
example `n_nose` and `n_core`), and every value of the three enumerations and of `include_blade` occurs.

**K, G0, K_file, as in ADR 1008.** For a case K of the inventory, the tool builds `meshes/<name>.rcfdmesh` with family
`axial_fan_sector` and `params` K's `mesh.fan` table as the case reader gives it (every key). G0 is
`rcfd_api::sim::build_mesh` of K with its `[mesh.transform]` removed (none of the 12 has one); K_file is K with
`mesh.source = "file"`, `mesh.file` the absolute path of the built file, and `generator` and `fan` removed from `mesh`,
every other key kept.

## Checks

All in the new file `crates/rcfd-workspace/tests/build_mesh_axial_fan_f1096.rs` (header `ADR 1029`, `F-1096`) unless named
otherwise; each test prints a row per item with `met` or `MISSED` and ends in one assertion. Every limit is exact, so every
margin is 1. No row is of kind validation: the item claims no agreement with a measured case.

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| F1 | a1 | `f1_builds_and_records_every_mesh_fan_key`: in a fresh project, R1 and R3 through the tool with the keys each gives; each: the project's bytes differ in exactly `.rcfd/edits.jsonl` (one more line, kind `mesh_built`) and the two new files; the recipe's step is of kind `build`, family `axial_fan_sector`, and its params have exactly the keys of `mesh.fan` as the case reader fills them for a case naming the generator alone (the schema's 50 keys), each given key `{value: the given value, default: false}`, every other `{value: the schema default, default: true}` (numbers compared as `f64`); the file read back has a finite-volume mesh, no solid, the recipe equal to the recipe file's JSON and no `recipe_counts`; the reply's `provided.recipe_counts` is `{}` and its cells, faces and content hash equal G0's | 2 of 2 as stated | the acceptance (a1); ADR 0988 C2 and C4 | 2 of 2 | 1 | code verification |
| F2 | a1, a2 | `f2_refusals_are_located_and_write_nothing`: each refused with 1003 at the stated pointer, the message as stated, the project's bytes unchanged: (a) `nx` 4 at `/params/nx`, the message naming `valid:`, `n_blades`, `station_radius` and `topology`; (b) `n_blades` 1 at `/params/n_blades`; (c) the station lists of R8 with `station_chord` [0.1, 0.07] at `/params/station_chord`; (d) `station_chord` [0.1, 0.07] alone at `/params/station_chord`; (e) the lists of R8 with `station_chord` [0.1, -0.05, 0.07] at `/params/station_chord/1`; (f) `topology` "x" at `/params/topology`; for (b) to (f) the message contains today's message at the same case path (`mesh.fan.<key>`; for (e) `mesh.fan.station_chord[1]`) of the legacy case naming the generator with that `mesh.fan` table, taken in the test from the case reader and then `rcfd_api::sim::build_mesh`; (g) family `axial_fan` at `/family`, naming `axial_fan_sector` and `cavity_2d` | 7 of 7 as stated, 0 bytes changed | the acceptance (a2: today's texts); ADR 0988 C6 | 7 of 7 | 1 | code verification |
| F3 | a3, a4 | `f3_provided_structures_are_recorded`: for every case of the inventory built through the tool, the file's section `provided/fan_sector` is exactly `{"n_blades": N, "sector_angle": the bits of TAU / N, "seam_pair": ["seam_lo", "seam_hi"], "rotor_zone": "rotor"}`, N the case's `n_blades`, TAU / N computed in the test; in the file's mesh `seam_lo` has the rotation about (0, 0, 1) by those bits and `seam_hi` by their negation; the cell zone `rotor` holds every cell; the reply's `provided.fan_sector` has `n_blades` N, `sector_angle` with those bits, `sector_angle_bits` those bits, the seam pair and `rotor`; the three files of the inventory and R1 to R9 among the cases | every case as stated; none of the 12 named missing | the acceptance (a3, a4) | 12 of 12 | 1 | code verification |
| F4 | a1 | `f4_verify_rebuilds_the_fan_file`: after R1 and R3 are built, (a) verify of R1 and (b) of R3: `equal` true, no byte changed; (c) the last byte of R1's file XOR 1: `equal` false, `first_difference` that offset; (d) R3's recipe with `n_blades` 6: `equal` false | 4 of 4 | the acceptance of F-1088 (verify), carried to this family | 4 of 4 | 1 | code verification |
| E1 | a4, a5 | `e1_built_file_equals_the_generator_mesh`: on every case K of the inventory, `mesh_differences(M, G0)` is empty, M the file read back; and the content hash of `build_mesh(K_file)` equals that of `build_mesh(K)`; the three files and R1 to R9 among the K | 0 differences in every K, 0 refusals; none of the 12 named missing | the acceptance (a5, E1 of ADR 0942); the tolerance table, row "Bit-identity of default output" | 0; 12 cases | 1 | unchanged default output |
| E2 | a6 | `e2_derived_geometry_bit_for_bit`: face centres, face area vectors, cell centres and cell volumes of M and G0 as `f64` bits, by the test's own loop, on every K of E1 | 0 differing values in every K | the acceptance (a6, E2 of ADR 0942); the tolerance table, row "Bit-identity of default output" | 0 | 1 | unchanged default output |
| E3 | a4, a7 | `e3_runs_on_the_built_file_give_the_generator_bits`: for every K of E1 whose `Simulation::new(K)` is a result, `Simulation::new(K_file)` is a result and `run(60)` of each gives equal (steps, hash), the hash FNV-1a over `ux`, `uy`, `p`, `T` and the face flux as `baseline_hashes.rs`; the three files and R1 to R9 all in this set | every pair equal, 0 refusals; the 12 named in the set | the acceptance (a7, E3 of ADR 0942); the tolerance table, row "Bit-identity of default output" | 12 runs, 0 differ | 1 | unchanged default output |
| NC1 | a5 | `nc1_the_comparison_sees_a_different_mesh`: `mesh_differences` of R1's file against the generator mesh of R1 with `n_blades` 6, and E2's loop on the same pair | at least one difference each | rule 16 (a negative control) | non-empty | 1 | code verification |
| T1 | a8 | `git grep -n migrate_case d6911300 -- crates` and `git grep -n migrate_case <head> -- crates` | no line at either | the acceptance (a8); ADR 0942 | no line | 1 | code verification |
| DE | a9 | unedited and passing on the head (with `--no-fail-fast`): `rcfd-workspace` `--lib`, `build_mesh_registry_f1098`, `build_mesh_solid_f1097`; `rcfd-mcp` `build_mesh_f1088`, `build_mesh_same_transform_f1088`, `build_mesh_annulus_pipe_f1091`, `inspect_mesh_f1023`, `list_features_f1026`; `rcfd-api` `native_mesh_f1087`, `case_hashes_w48u`, `w48v_case_hashes` | 0 failed | rule 3; the acceptance (a9) | 0 failed | 1 | unchanged default output |
| G1 | a9 | the tool-list and golden tests, unedited, the golden unedited: `rcfd-mcp` `project_list_f270`, `tool_list_f275`, `golden_every_tool_f1001`, `doc_counts_f1021` | 0 failed | rule 3; the acceptance (a9) | 0 failed | 1 | unchanged default output |
| B1 | a9 | `cargo test -p rcfd-api --release --test baseline_hashes`, the file unedited | pass | rule 3; the acceptance (a9) | pass | 1 | unchanged default output |
| N1 | a9 | `git diff --name-only d6911300 <head>` lists only `crates/rcfd-workspace/src/build.rs`, `crates/rcfd-workspace/src/build/fan.rs`, the new test file, its mutation patch, `docs/mcp-tools.md`, this ADR and `docs/roadmap/proposals/1029-F-1096.json`; `git diff -U0 d6911300 <head> -- crates/rcfd-workspace/src/build.rs` has exactly 5 hunks (e1 to e5) and removes 0 lines; `git diff --stat d6911300 <head> -- crates/rcfd-api crates/rcfd-mesh crates/rcfd-io cases example-projects` is empty; the committed patch passes `git apply --check` at the head without its first line | as stated | rule 2; rule 3; rule 9; the brief (files owned; the generators called unchanged) | as stated | 1 | unchanged default output |

The fixed commits of N1 and T1 are this work's base d6911300 and its own head, never `origin/main` (the brief; ADR 0996).
The addendum's own commit changes this ADR alone, which N1 lists.

**The registered run**, each command once, in the worktree, with
`CARGO_TARGET_DIR=E:\projects\cfd\w49i-work\f1096-build-recipe-axial-fan-scratch\target`, `CARGO_BUILD_JOBS=8` and `TMP`,
`TEMP` the scratch `tmp`, on the commit of the code, the test file and its patch:

0. by rule 7: `python scripts/fmt_check.py rcfd-workspace` (the check of `cargo fmt -p rcfd-workspace --check`, in
   batches, for Windows); `cargo clippy -p rcfd-workspace --all-targets -- -D warnings`; `cargo build --release -p
   rcfd-cli -p rcfd-runner -p rcfd-mcp` (the binaries some named tests start; a build, not a check);
1. `cargo test -p rcfd-workspace --release --test build_mesh_axial_fan_f1096 -- --test-threads=1 --nocapture` (F1 to F4,
   E1 to E3, NC1);
2. `cargo test --release --no-fail-fast --lib -p rcfd-workspace`; `cargo test -p rcfd-workspace --release --no-fail-fast
   --test build_mesh_registry_f1098 --test build_mesh_solid_f1097`; `cargo test -p rcfd-mcp --release --no-fail-fast
   --test build_mesh_f1088 --test build_mesh_same_transform_f1088 --test build_mesh_annulus_pipe_f1091 --test
   inspect_mesh_f1023 --test list_features_f1026`; `cargo test -p rcfd-api --release --no-fail-fast --test
   native_mesh_f1087 --test case_hashes_w48u --test w48v_case_hashes` (DE);
3. `cargo test -p rcfd-mcp --release --no-fail-fast --test project_list_f270 --test tool_list_f275 --test
   golden_every_tool_f1001 --test doc_counts_f1021` (G1);
4. `cargo test -p rcfd-api --release --test baseline_hashes` (B1);
5. after the proposal commit: `git diff --name-only d6911300 HEAD`, `git diff -U0 d6911300 HEAD --
   crates/rcfd-workspace/src/build.rs`, `git diff --stat d6911300 HEAD -- crates/rcfd-api crates/rcfd-mesh crates/rcfd-io
   cases example-projects`, `git apply --check` of the committed patch without its first line (N1); `git grep -n
   migrate_case d6911300 -- crates` and `git grep -n migrate_case HEAD -- crates` (T1); `cargo test -p rcfd-cli --release
   --test docs_site`; `python scripts/roadmap_proposals.py check --start 1145 docs/roadmap/proposals/1029-F-1096.json`;
   `python scripts/process_report.py --check`.

A command of more than two minutes runs in the background and is waited for. A test that fails on a file refused by the
operating system under the shared machine's load is reported as such, not run again.

## Negative controls and mutations (rule 16)

NC1 above, and F2's seven refusals (each must refuse, so a tool that accepts everything fails F2). Each mutation is
applied alone to a scratch copy of the code (the base's `git archive` with the three code and test files of this work)
by an exact text replacement, built with its own `--target-dir` under the scratch folder, and the named test run once;
each must fail. Each was compiled there before this registration was committed.

| Id | Mutation | Reach | Must fail |
|---|---|---|---|
| MU1 (committed) | in `fan::pointer`, a station path `mesh.fan.<key>[i]` located at `/params/<key>` (the index dropped) | F2 (e) | F2 |
| MU2 | the section records `n_blades` 5 whatever the fan | the files of R1 (7) and fan01 (9) | F3 |
| MU3 | the section records half the sector angle | every file | F3 |
| MU4 | e4 replaced by `let _ = p;` (the reply without `fan_sector`) | every reply of this family | F3 |
| MU5 | the verify branch of e5 compares the file's bytes with themselves | F4 (c), (d) | F4 |
| MU6 | `include_blade` dropped from the parameters handed to the generator (always its default) | R2, R9 | E1 (and E2, E3) |
| MU7 | the refusal of a key not of the family removed (the case reader then refuses `mesh.fan.nx`, located at `/params`) | F2 (a) | F2 |
| MU8 | every materialised parameter tagged `default: false` | the recipes of R1 and R3 | F1 |

MU1 is committed as `crates/rcfd-workspace/tests/build_mesh_axial_fan_f1096.mutation.patch` (made with `git diff`), first
line `# expect-fail: cargo test --release -p rcfd-workspace --target-dir target/mutation --test build_mesh_axial_fan_f1096
f2_refusals_are_located_and_write_nothing`. A mutation that does not compile is not a run.

## Decision rule

**Done** for F-1096 if every check F1 to F4, E1 to E3, NC1, T1, DE, G1, B1 and N1 holds in its registered run with no
amendment, the defaults are bit-identical (DE, G1, B1, N1) and each mutation MU1 to MU8 is caught by a registered check.
**Partial** otherwise. A miss is recorded with its number and its diagnosis, kept as an ignored `*_known_miss` record with
its limit (rule 2). A mutation not run, or a check not run, makes the item partial.

## Not covered

The tool description in the tool-list goldens (open question 1). A typed provided field in `rcfd-io` (open question 2).
The translator (F-1102), refine and the coarse pre-solve on a built fan mesh (F-1099; `count_keys` has no counts for this
generator), the Studio's flow category (F-1100) and the shipped examples on built meshes (F-1104). Cases with
`[mesh.transform]` on this generator: the inventory holds none (G0 removes it and K_file keeps it, as ADR 1008, if one
appears). Fan performance: the runs are bit comparisons, not a validation.

## Open questions for the maintainer

Not taken (rule 6: a golden):

1. **The tool's description lists only `cavity_2d`.** As ADR 1008's question 1 and ADR 1020's: (a) one later commit, on
   the maintainer's word, changes the description and the `family` and `params` texts of build_mesh and the golden
   `tools_list_project_f270.json` together for every family item of ADR 0942 (recommended); (b) this item changes them
   now, waiting for the maintainer's word at its merge; (c) leave them, with `docs/mcp-tools.md` as the list of families.

Taken on the maintainer's standing instruction of 2026-11-11 (take the recommendation), and listed so that it can be
changed:

2. **Where the fan's provided structures live in the file.** (a) The section `provided/fan_sector`, written through the
   kept-sections map of today's reader, `rcfd-io` unchanged, the format still 1.0 (recommended and taken: within the
   files this brief gives, read and written back by today's code, no default changed); (b) a typed field of
   `native_mesh::Provided` and a known section with the minor version 1, which changes `rcfd-io` (not a file of this
   brief) and is a later item's; (c) no section: the blade count in the recipe, the angle in the seam pair's rotation and
   the zone in the mesh, which the acceptance's "as provided structures" does not meet.

## Addendum 1: results (2026-12-05)

The registered run, steps 0 to 4, on da092af38 (the code, the test file and the committed patch); step 5 on b6ac32c80
(the proposal commit), with `CARGO_TARGET_DIR` the scratch `target`, `CARGO_BUILD_JOBS=8`, `TMP` and `TEMP` the scratch
`tmp`, release profile. Each command once, except as stated under "Deviations". Commits: 835f3f5fd (this registration,
alone), ce36c5744 (code and test), da092af38 (the patch of MU1), b6ac32c80 (the proposal).

| Check | Limit | Measured | Met |
|---|---|---|---|
| F1 | 2 of 2 as stated | R1 (32 keys given) and R3 (14 given): exactly the two files and the journal changed, one `mesh_built` line; 50 params, the schema's keys, 0 wrong values or tags; file with the recipe, no `recipe_counts`; reply cells, faces and hash equal G0's (13784, 43342, 035748c621de0cb8; 11536, 36267, 4b5709913066ec1b) | met |
| F2 | 7 of 7 as stated, 0 bytes changed | 7 of 7, each 1003 at its pointer: (a) /params/nx with the 50 valid names; (b) "1 outside [Some(2), Some(100000)]"; (c) "needs 3 values (one per station_radius), has 2"; (d) "station lists need mesh.fan.station_radius"; (e) /params/station_chord/1 "must be positive"; (f) the enumeration text of `topology`; (g) /family naming `axial_fan_sector` and `cavity_2d`; 0 files changed | met |
| F3 | every case as stated, none of the 12 missing | 12 of 12: section, seam rotations (+ and - the bits of TAU / N: N 5, 7, 9), zone `rotor` of every cell, reply `provided.fan_sector`; none missing | met |
| F4 | 4 of 4 | (a), (b) equal, no byte changed; (c) equal false at byte 2850366, the changed byte; (d) equal false | met |
| E1 | 0 differences in every K, 0 refusals, none of the 12 missing | 12 cases (the 2 shipped examples 11536 and 13332 cells, fan01 4920, R1 to R9), 0 differences, the K_file hash equal in all 12 | met |
| E2 | 0 differing values in every K | 0 in all 12 | met |
| E3 | every pair equal, 0 refusals, the 12 in the set | 12 runs of 60 iterations, 12 equal (for example axial_fan_sector f9ab8135d5e41962, fan01 2b326638b9f200b9), 0 refused; all 12 in the set (197 s) | met |
| NC1 | at least one difference each | content hash, points, the seam rotations and the derived geometry differ | met |
| T1 | no line at either commit | none at d6911300, none at b6ac32c80 | met |
| DE | 0 failed | `rcfd-workspace` `--lib` 28 passed; `build_mesh_registry_f1098` 5, `build_mesh_solid_f1097` 5 (1 ignored); `build_mesh_f1088` 9 (4 ignored), `build_mesh_same_transform_f1088` 1, `build_mesh_annulus_pipe_f1091` 9 (1 ignored), `inspect_mesh_f1023` 9 (4 ignored), `list_features_f1026` 7 (2 ignored); `native_mesh_f1087` 8, `case_hashes_w48u` 1, `w48v_case_hashes` 0 (1 ignored); 0 failed | met |
| G1 | 0 failed | `project_list_f270` 1, `tool_list_f275` 8, `golden_every_tool_f1001` 1, `doc_counts_f1021` 4 passed; the golden unedited | met |
| B1 | pass, file unedited | 3 passed, 1 ignored (its own) | met |
| N1 | as stated | `git diff --name-only d6911300 b6ac32c80` names the seven registered files only; `build.rs` 5 hunks, 0 lines removed; `crates/rcfd-api`, `crates/rcfd-mesh`, `crates/rcfd-io`, `cases`, `example-projects` unchanged; the patch applies | met |

Rule 7 checks: `python scripts/fmt_check.py rcfd-workspace` passed (27 target files) and `cargo clippy -p rcfd-workspace
--all-targets -- -D warnings` passed on da092af38; `cargo test -p rcfd-cli --release --test docs_site` 2 passed;
`python scripts/roadmap_proposals.py check --start 1145 docs/roadmap/proposals/1029-F-1096.json`: "F-1096: todo -> done;
note + 626 characters"; `python scripts/process_report.py --check`: one failure, `docs/adr/index.md` not current (a
generated file, the lead's, rule 9).

**Mutations**, each alone on a `git archive` copy of da092af38 (the same three code and test files as registered) with
`--target-dir` a scratch `target-mutation`, the named test run once; each compiled before the registration. MU1: F2 failed
((e) at /params/station_chord). MU2: F3 failed (R1 and fan01 wrong). MU3: F3 failed. MU4: F3 failed (reply null). MU5: F4
failed ((c) and (d) equal). MU6: E1 failed (R2 and R9 differ: 7 patches against 6). MU7: F2 failed ((a) at /params with
the case reader's "unknown setting 'nx'"). MU8: F1 failed (every given-false tag wrong). 8 of 8 caught by a registered
check.

**Deviations.** `roadmap_proposals.py check` ran once before the proposal commit (the same file) and again in step 5.
`cargo fmt` (rustfmt on the two new files), clippy and a `--no-run` build ran on the drafts before the registration, as
stated in its status line. The new test file takes 252 s in release (E3 197 s of it); rule 7 asks that a new test over
about two minutes be an ignored heavy record with a fast test on the same path. The registration did not do that and
nothing is changed after the run; a later commit may mark E3 heavy with a fast E3 on the two shipped examples, which is
the lead's choice (it edits a test of this item). Nothing else was run again.

**Not run.** The translator (none exists). The tool description of `build_mesh` was not changed (open question 1).

Size (actual): done; 0; 0; 2; 330000

**Decision by the registered rule: done.** Every check F1 to F4, E1 to E3, NC1, T1, DE, G1, B1 and N1 held in its
registered run with no amendment, the defaults are bit-identical and 8 of 8 mutations are caught.

## For the lead: roadmap entries

> Status: done.

> Note: ADR 1029, 2026-12-05, done: build_mesh takes the family axial_fan_sector with the 50 keys of mesh.fan as parameters (h_slit and c_grid, stations, constructions, gradings, include_blade), built by today's generator unchanged, refusals with today's texts at /params/<key> or /params/<key>/<index>, and the section provided/fan_sector recording n_blades, the sector angle and the rotor zone; on 12 cases (both shipped fan examples, fan01 and R1 to R9) the built file equals the generator mesh with 0 differences (E1, E2) and all 12 runs of 60 iterations give the generator's bits (E3); defaults bit-identical; MU1 to MU8 caught.

No follow-up item. The same entries are in `docs/roadmap/proposals/1029-F-1096.json`.
