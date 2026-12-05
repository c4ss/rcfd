# ADR 1007: F-1032 registration: validate_case, the resolved spec with its sources and the coded, located diagnostics

Status: **REGISTERED 2026-12-05, written before any code of F-1032 and before any run of its checks.** Before this text
nothing of F-1032 was written in the repository and nothing was compiled or run: the files under "What was read" were
read. Results go in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1032-validate-case.md` ([the brief](briefs/f1032-validate-case.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1032-validate-case`, at the
brief's commit 562bc154 (the fixed base of every comparison below; never `origin/main`). Scratch folder
`E:/projects/cfd/w49i-work/f1032-validate-case-scratch`, with its own `CARGO_TARGET_DIR` (`target`) and
`CARGO_BUILD_JOBS=8`. Roadmap item F-1032 (deps F-240, F-275, F-1023, F-1026), scoped by
[ADR 0932](0932-scoping-proposal-named-mesh-regions-and-region-setup-from-the-mcp-server.md) (key `validate-case-tool`).

Size (agent): done; 0; 0; 0; 300000

## The item

The acceptance of F-1032, read from `docs/roadmap.json` by a script (equal to the brief's text):

> A read tool validate_case takes a project case (flow or solid) and returns the resolved spec with every value tagged source = file, default or derived, and every diagnostic of the existing checks (the case's semantic checks, the F-240 rule set, the mesh build, solid_check for a solid case) with a stable code (the F-240 rule id or a new code per check), severity, path, region, message and suggestion; a reference to a region the mesh does not have lists the valid names of that kind and the nearest three by edit distance; regions no feature names, dimension mismatches and interface or periodic pairs that do not overlap are reported; on at least 10 seeded broken cases from the evaluation set each expected code appears at the expected path, and the shipped examples raise no error-level diagnostic that rcfd validate does not raise; the F-240 mesh context gains the region names additively and no existing rule's result changes; nothing is written. The tools-list golden gains only this entry; that golden edit is additive and needs the maintainer's approval.

Clauses: **a1** a read tool `validate_case` takes a project case, flow or solid; **a2** it returns the resolved spec with
every value tagged `file`, `default` or `derived`; **a3** every diagnostic of the existing checks (semantic checks, the
F-240 rules, the mesh build, `solid_check` for a solid case) with a stable code, severity, path, region, message and
suggestion; **a4** a reference to a region the mesh does not have lists the valid names of that kind and the nearest three
by edit distance; **a5** regions no feature names, dimension mismatches and interface or periodic pairs that do not
overlap are reported; **a6** on at least 10 seeded broken cases from the evaluation set each expected code appears at the
expected path; **a7** the shipped examples raise no error-level diagnostic that `rcfd validate` does not raise; **a8** the
F-240 mesh context gains the region names additively and no existing rule's result changes; **a9** nothing is written;
**a10** the tools-list golden gains only this entry (an additive golden edit, approved by the maintainer at the merge).

## What was read

AGENTS.md, the rules (version 6) and the brief, in full, before any other work. The roadmap entries of F-1032, F-1022,
F-1023, F-1026, F-1143, F-240 and F-275 (by a script). ADR 0932 in full; ADR 0989 in full (the form of a registration
that adds a project tool, its amendments on the tool's place and the binaries); ADR 0998 lines 1 to 200 (F-1143: which
tool-list tests read the golden, and how). Code, at 562bc154:

- `crates/rcfd-api/src/case.rs` lines 1 to 140, 340 to 420 and 700 to 740 (`Diagnostic`, `collect_errors`, `locate_line`,
  `Case`, `semantic_errors`, `sandbox_contains`); `crates/rcfd-api/src/rules.rs` lines 1 to 140, 340 to 420, 575 to 605
  and 745 to 821 (`Severity`, `RuleDiagnostic`, `evaluate`, `check_case`, `mesh_context`); the 21 rules of
  `crates/rcfd-api/rules/setup_rules.json` (by a script: ids, severities, `each`, conditions, paths);
  `crates/rcfd-api/src/features.rs` (the public items, `is_on` lines 603 to 621) and the attachments of
  `crates/rcfd-api/rules/feature_registry.json` (by a script: 17 flow and 18 solid attachment paths);
  `crates/rcfd-api/src/sim.rs` lines 670 to 760 (`sliding_blocks`, `build_mesh`, the mesh file's diagnostics at
  `mesh.file` and `mesh`) and 1600 to 1660 (`from_geometry`: a patch of kind other than `empty` and `cyclic` without
  `boundaries.<patch>` is the error "no boundary condition for mesh patch"; an entry naming no patch is not read);
  `crates/rcfd-api/src/regions.rs` lines 24 to 50; `crates/rcfd-api/src/sources.rs` (the `zone` and `cell_zone`
  lines found by grep); `crates/rcfd-api/src/solid_case.rs` lines 536 to 548 and 1335 to 1420 (`SolidCase`, `build`: the
  missing-set diagnostics with the known names) and the `pub fn` list; `crates/rcfd-core/src/settings.rs` lines 20 to 110
  (`Kind`, `Schema`) and its `pub fn` list (`schema_at`, `default_value`); `crates/rcfd-mesh/src/mesh.rs` lines 1 to 60
  (`PatchKind`, `Patch`, `PeriodicRotation`), 620 to 650 and 690 to 760 (`points`, `face_points`, `face_centres`,
  `face_area_vectors`, `set_periodic`, `set_periodic_rotation`, the zones); `crates/rcfd-io/src/openfoam.rs` lines 275 to
  300 (`cyclic` and `cyclicAMI` read as `Cyclic` with `neighbourPatch`).
- `crates/rcfd-cli/src/main.rs` `cmd_validate` and `crates/rcfd-cli/src/cmd_w19c.rs` lines 100 to 135 (`rcfd validate`:
  the case read, `semantic_errors`, then `Simulation::new`, then the rules with the mesh context; exit 3 on an error).
- `crates/rcfd-mcp/src/project.rs` lines 89 to 420 and 640 to 738 (descriptors, `ProjectTools::call`);
  `crates/rcfd-mcp/src/solid.rs` in full (`solid_check`); `crates/rcfd-mcp/src/lib.rs` line 678 (`ok_result`);
  `crates/rcfd-workspace/src/meshes.rs` lines 110 to 140 and 200 to 300 (`resolve_mesh_file`, `read_case_file`,
  `build_case_mesh`, `check_case_mesh`); `crates/rcfd-runner/src/mesh.rs` lines 79 to 104 (`solid_case`: a case file with
  `materials` is a solid case).
- The tests that hold the project tool list or a tool's neighbours: `golden_every_tool_f1001.rs` lines 1 to 60,
  `project_list_f270.rs` lines 140 to 240 (with F-1143's derived tail and the taking-off of new tools), `build_mesh_f1088.rs`
  lines 1015 to 1080, `inspect_mesh_list_f1023.rs` lines 25 to 110, `inspect_mesh_f1023.rs` lines 795 to 870,
  `define_region_f1027.rs` lines 745 to 800, `canvas_view_f976.rs` (the tail), `list_features_f1026.rs` (L1, L1a, L1b),
  `mesh_setup_f272.rs` lines 75 to 95, and a grep of every test of `crates/rcfd-mcp/tests` for `position`, `windows(2)`,
  `[i - 1]`, `[i + 1]` and count literals; `doc_counts_f1021.rs` (its checks' names); the golden
  `golden/tools_list_project_f270.json` (by a script: 80 entries, `case_facts` at 71 and `refine_case_mesh` at 72).
- The evaluation set of F-1022: `crates/rcfd-io/tests/data/region_roles/` (the four meshes and their truth files: the
  OpenFOAM folders `rotor_sector` and `rotor_stator_360` with their `boundary` and `cellZones`, `solid_blade.msh` with its
  physical names `root`, `wetted`, `blade`, `cad_export.msh` with `entity_2_1` to `entity_2_8` and `entity_3_1`,
  `entity_3_2`). The shipped examples: the 13 case files under `example-projects/*/cases/`; `cavity-re100.toml` read.
- `docs/mcp-tools.md` lines 200 to 280; `docs/process/tolerances.md` (the classes of checks).

No published source is needed and none is used: the tool reads rcfd's own checks and schemas; the one algorithm is the
edit distance of Levenshtein, derived here from first principles (D5). No vendor document is used.

Arithmetic beforehand: the project golden at 562bc154 holds 80 entries (37 session, 43 project); with this tool 81 and 44,
and 65 listed under `--project` (21 kept session tools plus 44). The evaluation set's names: in `cad_export.msh` the
eight patches `entity_2_1` to `entity_2_8` are all at edit distance 1 from `entity_2_9`, so its nearest three are
`entity_2_1`, `entity_2_2`, `entity_2_3` by the tie rule of D5.

## Design

Nothing that does not call the tool runs a new line of code. One new library module, one new tool, one added function in
each of two shared files.

- **D1, the module** `crates/rcfd-api/src/validate_case.rs` (one `pub mod validate_case;` line in
  `crates/rcfd-api/src/lib.rs`). `pub fn validate(input: &Input) -> Report` with `Input {text, is_json, solid, base_dir,
  root, confine}` (`confine` a function that refuses a data or mesh file outside the project; the caller's), and
  `pub fn page(report, offset, limit, budget) -> Value`. It reads nothing but the case's own mesh and data files (through
  `confine`) and writes nothing.
- **D2, the checks, in order, each with its code.** A flow case: the case read (`Case::parse_toml_with` or
  `parse_json_with`, project as sandbox): each diagnostic **VC100**, error. `semantic_errors`: **VC101**, error. The mesh
  (`sim::build_mesh`, after `confine` of `mesh.file`; a refused file is a VC110 at `mesh.file`): **VC110**, error.
  `Simulation::new`, when the mesh was built and VC101 gave nothing (as `rcfd validate`): **VC120**, error. The mesh
  build, its quality report and `Simulation::new` run under `std::panic::catch_unwind`; a panic is a VC120 at `mesh`
  with its message (a seeded mesh may hold a pair the solver's set-up does not expect). The F-240
  rules (`rules::check_case` with the context of D6, or without a mesh when it was not built): their own id (`SVnnn`,
  `MT101`) and severity. Then the region checks of D3 and D4 when a mesh was built. A solid case (a file with `materials`,
  as `rcfd_runner::mesh::solid_case`): the read (`SolidCase::parse_toml_in`): **VS100**, error; the build
  (`SolidCase::build`, as `solid_check`, after `confine` of `mesh.file` and of each `superelements.*.file`): **VS110**,
  error; then D3 over the solid sets.
- **D3, region references.** The attachment paths of the feature registry (`FeatureRegistry::builtin()`, every feature of
  the case kind; each path once, with the union of its region kinds), checked only for a feature that is on
  (`FeatureRegistry::is_on`). A path with `{name}` is expanded over the collection's entries; for `boundaries.{name}` the
  name is the entry's key, otherwise the value at the path (a string, or each string of a list; an empty string is not a
  reference). An item with a `zone` field other than `cell_zone` is skipped. Region kinds: a flow mesh's `patch`,
  `cell_zone`, `face_zone` (the built `Mesh`); a solid case's `node_set`, `element_set`, `surface_set` (a new function
  `SolidCase::set_names`, D7). A name that is no region of any kind is **VC200**; a name that is a region of another kind
  only (a cell zone named as a patch, an element set named as a node set) is **VC220**, the dimension mismatch. Both are
  errors, except at `boundaries.{name}`, where they are warnings (the solver does not read an entry that names no patch,
  `sim.rs` `from_geometry`). Each carries `valid` (the names of the attachment's kinds, in mesh order, at most 50, with
  `valid_total`) and `nearest` (D5), and its message and suggestion name them.
- **D4, regions no feature names and pairs.** **VC210**, info, path `mesh`, for every cell zone and face zone, and every
  patch of kind other than `empty` and `cyclic` (path `boundaries.<patch>` for those), that no reference of D3 names (a
  solid case: every set that none names). **VC230**, warning, path `mesh`, region the first patch, for a cyclic pair
  (`Patch::periodic_with`; each pair once) that does not overlap: with A the summed face areas, the pair overlaps when
  the two areas differ by at most `1e-6` of the larger and every face centre of the first patch, mapped onto the second
  (rotated by `Patch::rotation` when it has one, else translated by the difference of the area-weighted centroids), lies
  in the second patch's vertex bounding box grown by `1e-6` of its diagonal. These two constants are design values of the
  criterion, not limits of a check. A `cyclicAMI` pair is read as `Cyclic` (`openfoam.rs`), so interface pairs are
  covered by the same test.
- **D5, the nearest three.** The Levenshtein distance over bytes (first principles: the least number of single-byte
  insertions, deletions and substitutions turning one name into the other, by the two-row dynamic programme
  d(i, j) = min(d(i-1, j) + 1, d(i, j-1) + 1, d(i-1, j-1) + [a_i != b_j])); the valid names sorted by (distance, name),
  the first three (fewer when there are fewer names).
- **D6, the mesh context.** A new `pub fn mesh_context_regions(q, mesh) -> Value` in `crates/rcfd-api/src/rules.rs`:
  `mesh_context(q)` with one added key `regions` = `{patches, cell_zones, face_zones}` (names in mesh order).
  `mesh_context` and every existing caller are unchanged; `validate_case` evaluates the rules with the new context.
- **D7, the solid sets.** A new `pub fn set_names(&self) -> Result<[Vec<String>; 3], Vec<Diagnostic>>` in
  `crates/rcfd-api/src/solid_case.rs`: the node, element and surface set names of the mesh as `build` makes it before
  its materials (the mesh, its mapping and the case's `node_sets`), each sorted. No existing function is changed.
- **D8, the resolved spec.** For a flow case the leaves of `case.tree.to_json()` (a value that is not an object, or an
  empty object), dotted paths, sorted. The file's own document (TOML or JSON, parsed to JSON) is the raw. A leaf is
  `file` when the raw holds it with an equal value (numbers compared as `f64`), `derived` when the raw holds it with
  another value (a unit string such as `"200 GPa"` coerced to SI), `default` when the raw does not hold it and it equals
  `tree.schema_at(path)`'s `default_value()`, and `derived` otherwise. A leaf of the raw that the tree does not hold (the
  solid case's tables checked against their own schemas) is added as `file`. A solid case the same over
  `SolidCase::tree`. A case that cannot be read has no spec (`spec_total` 0).
- **D9, a diagnostic** is `{code, severity, check, path, region, message, suggestion}` (`check` one of `schema`,
  `semantic`, `mesh`, `simulation`, `rules`, `regions`, `pairs`, `solid_read`, `solid_build`; `region` a name or null:
  the name of the region the path is about, by the attachment patterns of D3, for every code; `suggestion` a non-empty
  text: a rule's `fix` as "set <path> to <value>" (the fix also given as `fix`), D3's "did you mean ..." with the nearest
  name, otherwise a fixed text per code), with `line` when the case is TOML and the path is located (`locate_line`), and
  `valid`, `valid_total`, `nearest` for VC200 and VC220.
- **D10, the tool** (descriptor in `crates/rcfd-mcp/src/project.rs` **right after `case_facts` and before
  `refine_case_mesh`**; answered in `ProjectTools::call` before the workspace's commands, as `list_features` is): name
  `validate_case`, access `read`, arguments `case` (project-relative `.toml` or `.json`, required), `offset` (integer, at
  least 0), `limit` (integer 1 to 500, default 200), `additionalProperties` false. The path is resolved by the project
  (`Workspace::project().resolve`, refused as the workspace refuses), the mesh file confined by
  `rcfd_workspace::meshes::resolve_mesh_file`. Reply: `{case, kind (flow or solid), ok (no error), counts {error, warning,
  info}, diagnostics_total, diagnostics, spec_total, offset, next_offset, spec [{path, value, source}]}`; the spec is paged
  and a page also stops before an entry that would take its text over 36 000 bytes (`TEXT_BUDGET`), with at least one
  entry; the diagnostics are on every page (cut from the end over half the budget, with `diagnostics_omitted`).
  Neighbours: no test outside the four of F-1143 holds `case_facts`'s successor or `refine_case_mesh`'s predecessor
  (`project_list_f270.rs` holds `case_facts` before `refine_case_mesh` only after it has taken the golden's new tools
  off the live list, ADR 0998 D3); the golden entry goes right after `case_facts`'s, so the live order and the golden
  order agree as `build_mesh_f1088.rs` C10b and `project_list_f270.rs` require.
- **D11, documentation.** A row for `validate_case` after `case_facts`'s in the project table of `docs/mcp-tools.md`.

**Owned files, and no other:** `crates/rcfd-api/src/validate_case.rs` (new), `crates/rcfd-api/src/lib.rs` (one line),
`crates/rcfd-api/src/rules.rs` (D6, an added function), `crates/rcfd-api/src/solid_case.rs` (D7, an added function),
`crates/rcfd-mcp/src/project.rs` (descriptor and dispatch), `crates/rcfd-mcp/tests/validate_case_f1032.rs` (new),
`crates/rcfd-mcp/tests/validate_case_f1032/` (new: the seeded cases and the seeded pair mesh's `boundary`),
`crates/rcfd-mcp/tests/validate_case_f1032.mutation.patch` (new), `docs/mcp-tools.md` (the row; the two stated counts in
the golden commit), the golden `crates/rcfd-mcp/tests/golden/tools_list_project_f270.json` (one entry, its own commit),
this ADR and `docs/roadmap/proposals/1007-F-1032.json`.

## The seeded broken cases (a6)

A test project (a temporary folder made by `rcfd_project::Project::create`) holds under `meshes/` copies of the four
meshes of the evaluation set and one seeded mesh, `rotor_stator_pairs`: the folder `rotor_stator_360` with its `boundary`
replaced by the committed one, in which `hub` and `rotor_interface` (24 faces each, coaxial cylinders of different radii)
are a `cyclic` pair and `inlet` and `outlet` (56 faces each, the two end annuli) another. Under `cases/` the committed
case files below (each a flow case on `rotor_stator_360` with every patch given a boundary unless the row says otherwise,
or a solid case on `solid_blade.msh`). The expected codes and paths, fixed now:

| Case | Seeded fault | Expected code at path |
|---|---|---|
| b01 | `solver.algoritm` written | VC100 at `solver.algoritm` |
| b02 | `initial.velocity = [1.0, 0.0]` | VC101 at `initial.velocity` |
| b03 | `mesh.file` names a missing file under `meshes/` | VC110 at `mesh.file` |
| b04 | no `boundaries.hub`; `boundaries.hubb` written | VC120 at `boundaries.hub`; VC200 at `boundaries.hubb` |
| b05 | a `rotating_frame` source with `zone = "cell_zone"`, `cell_zone = "rotr"` | VC200 at `sources.spin.cell_zone` |
| b06 | as b05 with `cell_zone = "inlet"` (a patch) | VC220 at `sources.spin.cell_zone` |
| b07 | `boundaries.rotor` written (a cell zone) | VC220 at `boundaries.rotor` |
| b08 | `decomposition.method = "none"`, `parts = 4` | SV008 at `decomposition.method` |
| b09 | laminar, `boundaries.inlet.turbulence = "inlet"` | SV013 at `boundaries.inlet.turbulence` |
| b10 | on `rotor_stator_pairs`, no source | VC230 at `mesh` (region `hub` or `rotor_interface`); VC210 at `mesh` (region `stator`) |
| b11 | on `cad_export.msh`, `boundaries.entity_2_9` written | VC200 at `boundaries.entity_2_9` |
| b12 | on `rotor_sector`, `regions.r1` with `zone = "cell_zone"`, `cell_zone = "rotr"` | VC200 at `regions.r1.cell_zone` |
| s01 | solid, `materials.steel.element_set = "blades"` | VC200 and VS110 at `materials.steel.element_set` |
| s02 | solid, `constraints.fix.set = "rot"` | VC200 at `constraints.fix.set` |
| s03 | solid, `constraints.fix.set = "blade"` (an element set) | VC220 at `constraints.fix.set` |

Two clean cases are the negative controls: **c01** on `rotor_stator_360` (every patch with its boundary, no source) and
**s00** on `solid_blade.msh` (`materials.steel` on `blade`, a constraint on `root`, a traction on `wetted`, Young's
modulus written `"200 GPa"`). Each seeded case is called once.

## Checks

The test file `crates/rcfd-mcp/tests/validate_case_f1032.rs` (header `ADR 1007`, `F-1032`) calls the tool through
`McpServer` with the project policy, prints its numbers and `met` or `MISSED` per row before its one assertion.

| Id | Clause | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| V1 | a1 | `validate_case` listed once, right after `case_facts` and right before `refine_case_mesh`; access `read`, readOnlyHint true, destructiveHint false; input properties exactly `case`, `offset`, `limit`, required `["case"]`, additionalProperties false; a server with the read-only policy answers it for c01 (`v1_validate_case_is_a_read_tool`) | as stated | the acceptance (a1) | as stated | 1 | code verification |
| V2 | a2 | over every case of the run (c01, s00, b02 to b12, s01 to s03 and the 13 examples): every spec entry has `source` in the three; the spec's paths are once each and equal the leaves of the resolved tree computed in the test (`Case` or `SolidCase` loaded by the test, `tree.to_json()` flattened by the test's own walk), values equal; every `default` value equals `default_value()` of `schema_at(path)`; for c01 and s00, the `file` and `derived` entries are exactly the leaves the committed file writes (listed in the test by hand), with `materials.steel.youngs_modulus` `derived` and every other `derived` set empty (`v2_the_spec_tags_every_value`) | 0 entries not as stated | the acceptance (a2) | 0 | 1 | code verification |
| V3 | a3 | on b01 to b04, b08, b09 and s01: VC100, VC101, VC110, VC120, SV008, SV013 and VS110 at the paths of the table; on every case of the run every diagnostic has a non-empty `code`, `severity` in error, warning, info, a string `path`, `region` a string or null, a non-empty `message` and `suggestion`; for every case with a mesh the rule diagnostics (code starting `SV` or `MT`) equal, as (id, severity, path, message), `rules::check_case(case, Some(&mesh_context(q)))` computed in the test (`v3_existing_checks_are_coded_and_located`) | 7 of 7 codes; 0 malformed; 0 rule differences | the acceptance (a3) | as stated | 1 | code verification |
| V4 | a4 | for b04, b05, b11, b12 and s02: the VC200's `valid` equals the names of the attachment's kinds computed in the test (the case's mesh built by `sim::build_mesh` in the test; for s02 the set names of s00's `SolidCase::build` model), and `nearest` equals the test's own Levenshtein (written in the test) first three by (distance, name); b11's nearest is `entity_2_1`, `entity_2_2`, `entity_2_3` (`v4_a_missing_region_lists_valid_and_nearest_names`) | 5 of 5 | the acceptance (a4) | 5 of 5 | 1 | code verification |
| V5 | a5 | b10: a VC230 for the `hub`/`rotor_interface` pair and none for `inlet`/`outlet`; c01: VC210 for the zones `rotor` and `stator` and no VC200, VC220, VC230; b06, b07 and s03: VC220 (`v5_unassigned_regions_dimension_mismatches_and_pairs`) | as stated | the acceptance (a5) | as stated | 1 | code verification |
| V6 | a6 | the 15 seeded cases of the table (at least 10): every expected (code, path) of the table appears in its reply (`v6_seeded_broken_cases_raise_their_codes_at_their_paths`) | 18 of 18 pairs, 15 cases | the acceptance (a6) | 18 of 18 | 1 | code verification |
| V7 | a7 | the 13 case files of `example-projects/*/cases/`, each in a copy of its project in a temporary folder: `rcfd validate <case>` (the binary next to `rcfd-mcp`), and the tool; every error-level diagnostic of the tool has its message in `rcfd validate`'s standard error (none when it exits 0) (`v7_shipped_examples_raise_no_error_rcfd_validate_does_not`) | 0 errors not raised by `rcfd validate` | the acceptance (a7) | 0 | 1 | unchanged default output |
| V8 | a8 | for every case of the run with a built mesh (c01, b04 to b12 that build, the 13 examples): `mesh_context_regions(q, mesh)` equals `mesh_context(q)` with exactly one added key `regions`, whose lists equal the mesh's names; the built-in rules evaluated on both contexts give equal diagnostics (`v8_the_mesh_context_gains_region_names_only`) | 0 differences | the acceptance (a8); the tolerance table, row "Bit-identity of default output" (exact) | 0 | 1 | unchanged default output |
| V9 | a9 | in the test project: every file's bytes before the calls of V2 to V6 and a refused call (`case` `../x.toml`) and after them are equal, no file added or removed (`.rcfd/` included) (`v9_nothing_is_written`) | 0 bytes changed | the acceptance (a9) | 0 | 1 | code verification |
| V10 | a1 | every page's text under 36 000 bytes; for c01 the pages of `limit` 50 give the same spec entries, in order, as the pages of the default limit (`v10_pages_stay_under_the_budget`) | under 36 000 bytes; equal | `TEXT_BUDGET` of `rcfd-workspace` | under 30 000 | 1.2 | code verification |
| G1 | a10 | on the golden commit: `cargo test -p rcfd-mcp --release --no-fail-fast --test tool_list_f275 --test project_list_f270 --test project_w48f --test project_runs_w48f --test golden_every_tool_f1001 --test inspect_mesh_list_f1023 --test inspect_mesh_f1023 --test define_region_f1027 --test build_mesh_f1088 --test list_features_f1026 --test canvas_view_f976 --test doc_counts_f1021 --test default_f1` after `cargo build --release -p rcfd-cli -p rcfd-runner` | 0 failed; ignored as at 562bc154 | rule 3 (additive golden edits); the acceptance (a10) | 0 failed | 1 | unchanged default output |
| DE | a8, a9 | on the code commit: `cargo test --release --lib -p rcfd-api -p rcfd-mcp`; `cargo test -p rcfd-api --release --test rules_w19c --test feature_registry_f1108 --test solid_node_set_selectors_f1028` | 0 failed | rule 3; rule 7 | 0 failed | 1 | unchanged default output |
| B1 | a8 | `cargo test -p rcfd-api --release --test baseline_hashes` (two shared files gain a function) | pass | rule 3 | pass | 1 | unchanged default output |
| N1 | a9, a10 | at the head H after the results commit: `git diff --stat 562bc154 H` names only the owned files; `git diff --name-only --diff-filter=MD 562bc154 H -- crates` names only `rcfd-api/src/lib.rs`, `rules.rs`, `solid_case.rs`, `rcfd-mcp/src/project.rs` and the golden; the golden at H with the `validate_case` entry removed, serialised, equals the golden at 562bc154 byte for byte (a script in the scratch folder) | as stated | rule 3; the brief's owned files | as stated | 1 | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case. Every limit but V10's is exact, so those
margins are 1. V10's estimate: c01's spec is a few hundred leaves of about 60 bytes, paged.

**The registered run**, each command once, in the worktree with `CARGO_TARGET_DIR` the scratch folder's `target` and
`CARGO_BUILD_JOBS=8`. Before it: `python scripts/fmt_check.py rcfd-api rcfd-mcp` (as ADR 0989's run, `cargo fmt -p ...
--check` stopping on Windows with os error 206 for these crates) and `cargo clippy -p rcfd-api -p rcfd-mcp --all-targets
-- -D warnings`.

1. On the code commit C: `cargo build --release -p rcfd-cli -p rcfd-runner -p rcfd-mcp`; then
   `cargo test -p rcfd-mcp --release --test validate_case_f1032 -- --test-threads=1 --nocapture` (V1 to V10).
2. On C: DE's two commands; B1.
3. The mutations (below), on a copy.
4. On the golden commit G (after C, the golden entry and the counts 43 and 64 of `docs/mcp-tools.md` made 44 and 65,
   nothing else): G1's command.
5. After the results commit: N1; `cargo test -p rcfd-cli --release --test docs_site`;
   `python scripts/roadmap_proposals.py check --start 1145 docs/roadmap/proposals/1007-F-1032.json`;
   `python scripts/process_report.py --check`.

**Defaults (rule 3).** No schema, CLI help, case hash table, registry, solver path or `baseline_hashes.rs` changes; the
two shared files only gain a function no existing code calls. The list without a project is unchanged (`default_f1` in
G1).

**The additive golden edit (a10), its own commit after C.** The project golden gains the live `validate_case` entry right
after `case_facts`'s; no other entry changes (N1). In `docs/mcp-tools.md` the stated counts 43 and 64 become 44 and 65
(`doc_counts_f1021` reads them from the golden). The merge waits for the maintainer's word on it (rule 3). The Studio's
`apps/studio-web/capabilities/inventory.json` is regenerated by the lead (`npm run capabilities`), as for F-1026; not here.

## Negative controls and mutations (rule 16)

Negative controls: c01 (no VC200, VC220, VC230), the overlapping pair `inlet`/`outlet` of b10 (no VC230), s00,
the 13 examples (V7) and the refused call of V9. Planned mutations, each run once on a `git archive` copy of C in the
scratch folder (`copy`) with `--target-dir target/mutation` (the copy's own), `git diff --stat` checked before each, the
named tests only. Reach: every mutated line is in `validate_case.rs`, `rules.rs`'s new function, or the descriptor, and
each named catcher calls the tool on a case that reaches it (the case named per row).

| Id | Mutation | Reach | Expected to be caught by |
|---|---|---|---|
| MU1 | D5: `nearest` takes the first three valid names in mesh order, not by distance | b04 (`hubb`: by distance `hub`, `inlet`, `casing`; in mesh order `hub`, `rotor_interface`, `inlet`), b05, b11, b12, s02 | V4 |
| MU2 | D8: a leaf the raw holds is always `file` (no `derived`) | s00 (`"200 GPa"`) | V2 |
| MU3 | D6: the key `regions` left out of the new context | every case with a mesh | V8 |
| MU4 | D4: every pair overlaps (the VC230 test returns true) | b10 | V5 (and V6) |
| MU5 | D10: the descriptor's access `write_files` | the list | V1 |
| MU6 | D2: the VC120 diagnostics of `Simulation::new` dropped | b04 | V3 (and V6) |
| MU7 | D3: a solid reference checked against the element sets for every kind | s02, s03 | V4 (s02's `valid`) and V5 (s03 then gives VC200, not VC220) |

MU4 is committed as `crates/rcfd-mcp/tests/validate_case_f1032.mutation.patch`, first line
`# expect-fail: cargo test -p rcfd-mcp --release --target-dir target/mutation --test validate_case_f1032 v5_unassigned_regions_dimension_mismatches_and_pairs`.

## Decision rule

Done for F-1032 if every clause holds in its registered run with no amendment (V1 to V10, G1, DE, B1 and N1 all met), the
defaults are bit-identical (DE, B1, N1) and each mutation MU1 to MU7 is caught by a registered check; partial otherwise.
A mutation that does not compile, or a run not made, is not a run and is reported as such; it makes the item partial. The
merge of the golden edit waits for the maintainer's word; that wait does not change the verdict.

## Not covered

`mesh.periodic_pairs` and `mesh.interfaces` (F-1029, F-1030) are not in the schema; the pairs checked are the mesh's
cyclic pairs. Region references outside the registry's attachments (for example `reports.*.patch`). Revisions and the run
gate (F-1034); `start_run` is unchanged. The plausibility rules of F-1033. A solid case's tables of ADR 0863 and ADR 0867
are tagged `file` from the raw (D8) and have no `default` entries. The Studio.

## Open questions for the maintainer

1. **Severity of a reference at `boundaries.<name>` that names no patch.** (a) Warning, since the solver ignores the
   entry (recommended: the shipped examples keep their verdict, and the client still sees the valid names and the nearest
   three); (b) error, as every other unknown reference. Taken (a) on the maintainer's standing instruction of 2026-11-11
   (take the recommendation): it changes no default, golden or scope.
2. **Severity of a pair that does not overlap.** (a) Warning (recommended: no existing check refuses it, and a run is
   not refused by this tool); (b) error. Taken (a) on the same instruction.
3. **The tool's place.** (a) Right after `case_facts` (recommended: no existing test outside the four that read the
   golden holds that place); (b) after `check_case_mesh`. Taken (a) on the same instruction.

## Addendum 1: results (2026-12-05)

Written by Claude Opus 5.5 (`claude-opus-5-5`). Nothing above this addendum is changed. Commits, in order: ccd9d004f this
registration; aeafc24b2 the code, the test, the seeded cases and the row of `docs/mcp-tools.md`; 38d340198 the committed
mutation (MU4); 91ad3b61f a type alias in the test for clippy's `type_complexity`, found by the first clippy run before any
registered run (clippy then clean, `python scripts/fmt_check.py rcfd-api rcfd-mcp` clean); 2c541f4a2 V2, V3, V4 and V6
kept as ignored `*_known_miss` tests with their limits; 114250ef9 the additive golden edit and the counts 44 and 65; then
the results commit (this addendum, the proposal file, and the unit test of DE kept as an ignored known miss). Step 1 ran
on 91ad3b61f, after `cargo build --release -p rcfd-cli -p rcfd-runner -p rcfd-mcp`.

| Id | Limit | Measured | Met |
|---|---|---|---|
| V1 | as stated | listed once at 48, after `case_facts`, before `refine_case_mesh`; read, readOnlyHint true, destructiveHint false; properties `case`, `limit`, `offset`; required `case`; answered read-only | met |
| V2 | 0 entries not as stated | 29 cases, 19 323 entries; 4 not as stated: b02, b08, b09, b12 not loadable by the test (the case read refuses them); c01 and s00 by hand as stated | missed |
| V3 | 7 of 7; 0 malformed; 0 rule differences | 4 of 7 (b02, b08, b09 gave VC100 at the expected path); 0 malformed; 0 rule differences over 20 cases | missed |
| V4 | 5 of 5 | 4 of 5 (b12 refused by the case read, no region check) | missed |
| V5 | as stated | b10 VC230 for hub, none for inlet and outlet; c01 VC210 rotor and stator, no VC200, VC220, VC230; VC220 3 of 3 | met |
| V6 | 18 of 18, 15 cases | 14 of 18 (b02, b08, b09, b12 as V3, V4) | missed |
| V7 | 0 | 13 examples, all exit 0 under `rcfd validate`, 0 tool errors | met |
| V8 | 0 differences | 20 cases with a mesh, 0 | met |
| V9 | 0 bytes changed | 78 calls, 0 changed, added or removed; `../x.toml` refused | met |
| V10 | under 36 000; equal | largest page 18 501 bytes; c01 1 030 entries, 6 pages and 21 pages of 50, equal | met |
| G1 | 0 failed | 13 files, 68 passed, 0 failed, ignored as before | met |
| DE | 0 failed | `rcfd-api` and `rcfd-mcp` lib: 160 passed, 1 failed (this work's own `edit_distance_of_known_pairs`); `rules_w19c` 8, `feature_registry_f1108` 6, `solid_node_set_selectors_f1028` 9 passed | missed |
| B1 | pass | 3 passed | met |

Diagnosis of the misses. b02 (`initial.velocity` of two components), b08 (`decomposition.parts` without a method) and
b09 (a patch turbulence role on a laminar case) are refused by `Case::parse_toml_with` itself, which runs those
cross-field checks; the tool reports them as VC100 at exactly the registered paths (shown in the run's log), not as
VC101, SV008 and SV013. b12's `regions.r1.turbulence = "laminar"` on a laminar case is refused by the read the same way, so
the region check never ran. The cause is the choice of seeds (a set-up defect), not the library. DE's miss: the unit
test's hand-counted nearest names of `hubb` (hub, inlet, casing) were wrong; the tool and V4's independent distance both
give hub, inlet, outlet; the registration's MU1 reach note repeats that slip. No limit was changed and no check re-run.

Mutations, each once on a `git archive` copy of 91ad3b61f with `--target-dir target/mutation` (log
`E:/projects/cfd/w49i-work/f1032-validate-case-scratch/mutations.log`), each compiled: MU1 caught by V4 (b04, b11, s02
newly missed); MU2 by V2 (s00's derived set empty); MU3 by V8 (20 of 20 contexts); MU4 by V5; MU5 by V1; MU6 by V3 (b04's
VC120 newly missed); MU7 by V4 (s02's valid names) and V5 (s03 VC220 2 of 3). 7 of 7 caught; MU1, MU2 and MU6 were caught
by catchers that already miss on the unmutated code, each by an item that passes there.

Deviations: the clippy fix commit; four tests and one unit test held as known misses. Not run: the corrected run of the
seeds (it needs an amendment; left to a re-run under F-1032, rule 13); `npm run capabilities` (the lead's).

Size (actual): partial; 1; 0; 0; 320000.

Decision by the registered rule: **partial**. V2, V3, V4, V6 and DE missed in their registered runs (seeds refused by the
case read; a hand count). Every other clause held, the defaults are bit-identical (B1, G1, V7, V8) and 7 of 7 mutations
were caught. The golden edit is additive (one entry after `case_facts`) and waits for the maintainer's word.

### Open questions for the maintainer

1. **The re-run.** (a) A re-run registration under F-1032 with seeds that pass the case read (b02, b08, b09, b12 replaced
   by faults only the later checks see) and the unit test's expectation corrected (recommended); (b) accept VC100 at the
   expected paths as meeting a6. Not taken: it decides the item's status.

### For the lead: roadmap entries

> Status: partial.

> Note: ADR 1007, 2026-12-05, partial: validate_case, a read project tool after case_facts, returns the resolved spec tagged file, default or derived and coded, located diagnostics (VC100 to VC230, the F-240 ids, VS100, VS110) with valid names and the nearest three; 13 examples raise no error rcfd validate does not, the mesh context gains region names with no rule changed, nothing is written; four seeded cases are refused by the case read first, so V2, V3, V4 and V6 missed.

> Gap: F-1032's code works (ADR 1007: V1, V5, V7 to V10, G1, B1 met, 7 of 7 mutations caught), but four seeded cases (b02, b08, b09, b12) carry faults the case read itself refuses, so they gave VC100 instead of VC101, SV008, SV013 and VC200, and V2, V3, V4, V6 missed; a unit test's hand-counted nearest names was wrong. A re-run under F-1032 (rule 13) with seeds that pass the case read closes it; no library change.
