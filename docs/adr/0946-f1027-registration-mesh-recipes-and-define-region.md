# ADR 0946: F-1027 registration: mesh recipes under meshes/ with region selectors, and the define_region tool

Status: **REGISTERED 2026-11-30, written before any code of F-1027 and before any run of its checks.** Before this text
nothing of F-1027 was written in the repository and nothing was compiled or run: the files under "What was read" were
read. Results go in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1027-mesh-recipes-define-region.md` ([the brief](briefs/f1027-mesh-recipes-define-region.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1027-mesh-recipes-define-region`,
at the brief's commit 5b96221e (equal to `origin/main` when this was written). Scratch folder
`E:/projects/cfd/w49i-work/f1027-mesh-recipes-define-region-scratch`. Roadmap item F-1027 (deps F-272, F-273, F-1023),
scoped by [ADR 0932](0932-scoping-proposal-named-mesh-regions-and-region-setup-from-the-mcp-server.md) (key
`mesh-recipe-region-selectors`; the recipe format of ADR 0173 D8 (b)); the build step that
[ADR 0942](0942-retiring-the-mesh-generator-enumeration-build-tools-feature-toggles-and-region-roles-plan.md) adds to the
format later (A2, F-1088) is not part of this item.

Size (agent): done; 0; 0; 1; 200000

## The item

The acceptance of F-1027, read from `docs/roadmap.json` by a script (equal to the brief's text):

> A recipe meshes/<name>.recipe.json names a source mesh of meshes/ by path and hash and an ordered list of steps: a cell zone by cylinder, radius band, box or union of zones, and a patch split of a named patch by radius band, plane side or adjacency to a cell zone; mesh.file may name a recipe, the mesh build applies its steps to the source and the run record's mesh_hash covers recipe and source; a project tool define_region appends one step through the workspace write rule with one journal line and returns the new region's inventory entry; a selector that selects nothing, or a name already in use, is refused with a located diagnostic and nothing is written; on the evaluation set's unnamed export, selectors recreate the rotor zone and interface patches of the named mesh with the same cells and faces; a case whose mesh.file is not a recipe builds the same mesh as before; surface-to-volume steps stay out. The tools-list golden gains only this entry; that golden edit is additive and needs the maintainer's approval. Every limit not stated here is registered in the ADR before the run; every new key is optional, a case without it keeps its bits and its case hash, and generator meshes give identical results.

Clauses: **a1** a recipe `meshes/<name>.recipe.json` names a source mesh of `meshes/` by path and hash and an ordered list
of steps; **a2** the step kinds: a cell zone by cylinder, radius band, box or union of zones, and a patch split of a named
patch by radius band, plane side or adjacency to a cell zone; **a3** `mesh.file` may name a recipe and the mesh build
applies its steps to the source; **a4** the run record's `mesh_hash` covers recipe and source; **a5** a project tool
`define_region` appends one step through the workspace write rule with one journal line and returns the new region's
inventory entry; **a6** a selector that selects nothing, or a name already in use, is refused with a located diagnostic
and nothing is written; **a7** on the evaluation set's unnamed export, selectors recreate the rotor zone and interface
patches of the named mesh with the same cells and faces; **a8** a case whose `mesh.file` is not a recipe builds the same
mesh as before; **a9** surface-to-volume steps stay out; **a10** the tools-list golden gains only this entry (an additive
edit that needs the maintainer's approval); **a11** every new key is optional, a case without it keeps its bits and its
case hash, and generator meshes give identical results.

## What was read

AGENTS.md, the rules (version 6) and the brief, in full; the roadmap entries of F-1027 and F-1023 (by a script); ADR 0932
in full; ADR 0942 (the lines that name F-1027, its A1 to A3 and the answers); ADR 0935 (F-1022, the evaluation set: the
design D1 to D3 and the role table); ADR 0944 (the registration form and its check table). Code, at 5b96221e:

- `crates/rcfd-api/src/sim.rs` lines 680 to 760: `build_mesh` and the file branch of `build_untransformed_mesh` (a folder
  is read by `rcfd_io::openfoam::read_dir`, a file with the container magic by `rcfd_io::native_mesh::read_file`, any
  other file by `rcfd_io::read_msh_file`; then `mesh.scale`; the transform after).
- `crates/rcfd-io/src/lib.rs` lines 1 to 65 (`read_msh_with_notes`, `read_msh_file`), `Cargo.toml` of `rcfd-io` (it has
  `serde_json`), `crates/rcfd-io/tests/data/region_roles/` (the files `cad_export.msh` head, `rotor_stator_360/points`
  head, `boundary` and `cellZones` head).
- `crates/rcfd-mesh/src/mesh.rs` lines 1 to 300 and 590 to 800 (`Patch` as a contiguous face range, `Zone`,
  `MeshTopology`, `from_topology`, `add_cell_zone`, `content_hash`); `crates/rcfd-mesh/src/edit.rs` lines 515 to 683
  (`regroup_boundary`, private, `merge_patches`, `separate_patch`).
- `crates/rcfd-runner/src/mesh.rs` in full (`case_mesh`), `crates/rcfd-runner/src/store.rs` lines 86 to 260 (`mesh_of`:
  `mesh_hash` is `rcfd_project::filehash::hash_path` of the case's mesh file), `crates/rcfd-project/src/filehash.rs` in
  full (`fnv64:` of a file's bytes; a folder by its sorted lines), `crates/rcfd-project/src/atomic.rs` lines 440 to 560
  (`replace_if_hash_with`: `base = None` means the file must not exist; one edit line per accepted write).
- `crates/rcfd-workspace/src/write.rs` in full (the write rule of `edit_case` and `write_note`),
  `crates/rcfd-workspace/src/inventory.rs` lines 1 to 10, 99 to 111 and 700 to 909 (`Tags`, `inventory`, `inspect_mesh`,
  `inspect_path`), `crates/rcfd-workspace/src/meshes.rs` lines 100 to 180, 266 to 290 and 728 to 780
  (`resolve_mesh_file`, `build_case_mesh`, `mesh_entries`), `crates/rcfd-workspace/Cargo.toml`.
- `crates/rcfd-mcp/src/project.rs` lines 1 to 60, 280 to 360 and 560 to 664 (the descriptors of the mesh tools and
  `ProjectTools::call`, where `inspect_mesh` is answered by a workspace method); the tests
  `crates/rcfd-mcp/tests/inspect_mesh_f1023.rs` (lines 1 to 125 and 785 to 900), `project_list_f270.rs` (lines 90 to
  420), `tool_list_f275.rs` (lines 60 to 145), `project_w48f.rs` (lines 100 to 150), `project_runs_w48f.rs` (lines 95 to
  110), `golden_every_tool_f1001.rs` (head), `default_f1.rs` (head), `doc_counts_f1021.rs` (head) and
  `doc_counts_f1021.mutation.patch`; `crates/rcfd-runner/tests/run_records_adr0734.rs` (the lines naming `mesh_hash`).
- `docs/architecture.md` (the crate graph and its layering rule), `docs/process/tolerances.md`.

No published source is needed: the selectors are elementary geometry (the distance of a point from an axis, the side of a
plane, membership of a box), derived below, and the evaluation set's two meshes are rcfd's own (ADR 0935 D2, D3). No
vendor document is used. Arithmetic beforehand, from ADR 0935 D2: the named mesh `rotor_stator_360` has a rotor block
`annulus_3d(12, 2, 2, 0.05, 0.10, 0.05, ...)` of 12 x 2 x 2 = 48 cells (cell zone `rotor`) and a stator block of
16 x 2 x 2 = 64 cells; `rotor_interface` has 12 x 2 = 24 faces and `stator_interface` 16 x 2 = 32 (the `boundary` file
says 24 and 32). Every rotor cell lies between the radii 0.05 and 0.10 and every stator cell between 0.10 and 0.15. The
estimate (not a limit: C6 compares sets of cells, not radii) is that the cylinder of radius 0.10 about +z separates the
two blocks' cell centres: the rotor's outer cell centres lie near `0.0875 cos(15 deg) = 0.0845` from the axis, the
stator's inner ones near `0.1125 cos(11.25 deg) = 0.1103`. The interface faces' centres lie near
`0.10 cos(15 deg) = 0.0966` (rotor side) and `0.10 cos(11.25 deg) = 0.0981` (stator side), inside the band 0.09 to 0.11
of R-export's step 3.

## Design

Two new modules, one new tool, and two opt-in branches in existing files. Nothing that does not name a recipe takes a new
line of code.

- **D1, the format** (`rcfd_io::recipe`, new module of `crates/rcfd-io/src/recipe.rs`, one `pub mod recipe;` line and
  one doc bullet in `crates/rcfd-io/src/lib.rs`). A recipe is a JSON file whose name ends in `.recipe.json` (ASCII case
  ignored), `{"form": 1, "source": {"path": <text>, "hash": "fnv64:<16 hex>"}, "steps": [<step>...]}`. `source.path` is
  relative to the recipe's folder, made of plain components only (no `..`, `.`, root or drive), so the source lies in the
  recipe's folder or below it (`meshes/` for a recipe of `meshes/`); it names a Gmsh or Fluent file, a native
  `.rcfdmesh` file or an OpenFOAM folder, never another recipe. `source.hash` is the hash `rcfd_project::filehash`
  computes (a file: `fnv64:` of its bytes; a folder: `fnv64:` of its sorted lines `<relative path>\0<file hash>\n`),
  computed again in `rcfd-io` with `rcfd_core::hash::fnv64` (the crate graph has no edge from `io` to `project`, and none
  is added). Unknown keys are refused, so a misspelt key is not silently ignored.
- **D2, the steps.** `{"kind": "cell_zone", "name", "select"}` adds a cell zone of the cells whose centre the selector
  takes; `{"kind": "patch_split", "name", "patch", "select"}` moves the faces of the boundary patch `patch` whose centre
  the selector takes into a new patch `name` of the same kind, placed right after `patch`; when every face of `patch` is
  taken, `patch` is removed (no patch of zero faces is made; open question 1). A periodic (cyclic) patch is not split.
  Selectors, with `a` the unit axis (default `[0, 0, 1]`), `o` the origin (default `[0, 0, 0]`), `d = x - o`,
  `h = d . a` and `r = |d - h a|` for the centre `x`:
  - cell zones: `cylinder` {`origin`, `axis`, `radius` > 0, optional `axial` [`h0`, `h1`] with `h0 < h1`}: `r <= radius`
    and, with `axial`, `h0 <= h <= h1`; `radius_band` {`origin`, `axis`, `r_min` >= 0, `r_max` > `r_min`}:
    `r_min <= r <= r_max`; `box` {`min`, `max`, `min <= max` in each component}: `min <= x <= max` in each component;
    `union` {`zones`: two or more distinct names of cell zones that exist at that step}: the union of their cells;
  - patch splits: `radius_band` as above; `plane_side` {`point`, `normal` non-zero}: `(x - point) . normal > 0`;
    `adjacent_zone` {`zone`: a cell zone that exists at that step}: the face's owner cell is in the zone.
  Numbers must be finite. Steps apply in order to the source mesh as its reader returns it, before `mesh.scale` and
  `[mesh.transform]` (which a case applies after, as for any mesh file). A name is 1 to 64 of `A-Z a-z 0-9 _ - .`; a name
  is "in use" when a patch, a cell zone or a face zone of the mesh at that step has it (the source's regions and those of
  earlier steps).
- **D3, refusals are located.** Every refusal is a `RecipeError { file, at, message }` whose `at` is a JSON pointer into
  the recipe (`/source/hash`, `/steps/3/select`, `/steps/3/name`, `/steps/3/kind`, ...), displayed as
  `<file>: <at>: <message>`. A selector that takes nothing is refused at `/steps/<k>/select` with the counts it looked
  at; a name in use at `/steps/<k>/name`, naming the region that has it; a step kind other than the two of D2 at
  `/steps/<k>/kind`, which names the two kinds and says that surface-to-volume steps are not part of the format (a9).
- **D4, the build.** `rcfd_io::recipe::build_file(path)` reads the recipe, checks the source's hash, reads the source
  (the dispatch of `build_untransformed_mesh`: a folder by `openfoam::read_dir`, with its `polyMesh` folder when it has
  one; a file with the container magic by `native_mesh::read_file`; any other file by `read_msh_file`) and applies the
  steps. A cell zone is added with `Mesh::add_cell_zone`; a patch split rebuilds the boundary face order as
  `rcfd_mesh::edit`'s private `regroup_boundary` does (internal faces keep their ids, face zones are remapped), written
  again in the module from the public `MeshTopology` (`rcfd-mesh` is not edited), then `Mesh::from_topology`.
- **D5, `mesh.file` names a recipe** (a3). In `build_untransformed_mesh`, a new branch before the native-magic test:
  a path whose name ends in `.recipe.json` is built by `build_file`, its error given as the diagnostic at `mesh.file`.
  Every other path takes the code of 5b96221e unchanged. No case key is added (ADR 0932 answer Q10 (a)): the schema
  and the case hash tables do not change (a11).
- **D6, the run record** (a4). `rcfd_runner::mesh::mesh_hash(path)`: for a recipe, `fnv64:` of the text
  `recipe\0<hash of the recipe file>\nsource\0<hash of the source>\n` (each by `rcfd_project::filehash::hash_path`, the
  source resolved by D1's rule); `None` when the recipe does not parse or a file cannot be hashed. Any other path gives
  `hash_path(path).hash` as before. `FsStore::mesh_of` calls it in place of `hash_path`.
- **D7, `define_region`** (a5, a6), a workspace method `Workspace::define_region` in the new module
  `crates/rcfd-workspace/src/recipes.rs`, answered in `ProjectTools::call` as `inspect_mesh` is (not one of the
  workspace's `COMMANDS`). Arguments: `recipe` (project path `meshes/<name>.recipe.json`), `step` (one step of D2),
  `source` (project path of a mesh under `meshes/`: required when the recipe does not exist; when it exists, absent or
  naming the recipe's own source), `base_hash` (required when the recipe exists, absent when it does not: the write
  rule), `reason` (optional, as every write tool). It builds the recipe with the step appended (D4) and, only if that
  succeeds, writes it with `rcfd_project::atomic::replace_if_hash_with` (`who = "define_region"`, the actor and reason
  fields of `Workspace::origin`, and `step` and `region` fields), which takes the edit lock, compares the base hash and
  appends the one journal line. A refusal is error 1003 (validation) with `data.diagnostics` = [{`path`: the pointer,
  `message`}], a stale base hash error 1200 (conflict); in both, nothing is written. The reply: `path`, `created`,
  `old_hash`, `new_hash`, `steps` (the count), `source` {`path`, `hash`}, and `region`: the entry of the new region in
  `rcfd_workspace::inventory::inventory(mesh, frame, &Tags::default())` of the built mesh, the frame being the step's
  `axis` and `origin` where its selector has them, else `[0, 0, 1]` and `[0, 0, 0]`. The written recipe is serialised by
  `serde_json::to_string_pretty` with a final newline; the step is stored as given (after the check).
- **D8, the descriptor** (`crates/rcfd-mcp/src/project.rs`): `define_region`, access `write_files`, right after
  `inspect_mesh`; required `recipe` and `step`; `additionalProperties` false (the `obj` helper).

## Checks

The test file `crates/rcfd-mcp/tests/define_region_f1027.rs` (header `ADR 0946`, `F-1027`; `rcfd-mcp` has every crate the
checks need) makes fresh project folders with `rcfd_project::Project::create` and copies `cad_export.msh` and the folder
`rotor_stator_360` of `crates/rcfd-io/tests/data/region_roles/` into their `meshes/`. Each test prints its numbers and
`met` or `MISSED` per row before its one assertion. Sets of cells and faces are compared by key: a face's key is the sorted
list of its points' coordinates as `f64` bits (with `-0.0` taken as `0.0`), a cell's the sorted list of the coordinates of
the points of its faces; two sets are equal when their sorted key lists are equal. The independent sets of C1 are computed
in the test from `Mesh::cell_centres` and `Mesh::face_centres` with the formulas of D2 written again there.

Recipes used (steps as in D2; origin and axis left to their defaults unless given):

- **R-named**, source `rotor_stator_360` (the named mesh): (1) cell zone `low` by `box` min `[-1, -1, -1]`, max
  `[1, 1, 0.025]`; (2) cell zone `both` by `union` of `rotor` and `stator`; (3) cell zone `rotor_low` by `cylinder`
  radius 0.1, axial `[0, 0.025]`; (4) cell zone `inner` by `radius_band` 0 to 0.1; (5) patch split `rotor_inlet` of
  `inlet` by `adjacent_zone` `rotor`; (6) patch split `rotor_outlet` of `outlet` by `radius_band` 0 to 0.1; (7) patch
  split `casing_x` of `casing` by `plane_side` point `[0.05, 0, 0]`, normal `[1, 0, 0]`.
- **R-export**, source `cad_export.msh` (the unnamed export): (1) cell zone `rotor` by `cylinder` radius 0.1; (2) patch
  split `rotor_interface` of `entity_2_2` by `adjacent_zone` `rotor`; (3) patch split `stator_interface` of `entity_2_3`
  by `radius_band` 0.09 to 0.11.

| Id | Clause | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| C1 | a1, a2 | R-named built by `build_file`: each of its seven regions equals the test's independent set (cell zones: cells of the source whose centre meets the formula; splits: faces of the named patch whose centre meets it, or whose owner is in the zone); `rotor_inlet` equals the faces of `entity_2_5` and `rotor_outlet` those of `entity_2_7` of the export; every source patch less its split faces is unchanged; `low`, `both`, `rotor_low`, `inner` have 56, 112, 24, 48 cells and the splits 24, 24 and a count printed (`c1_every_selector_takes_its_set`) | 7 of 7 sets equal, 2 of 2 export patches equal, remainders equal | the acceptance (a2: the selectors as named); the tolerance table, row "Bit-identity of default output" (exact) | 7 of 7, 2 of 2 | 1 | code verification |
| C2 | a3 | the case `cases/r.toml` with `[mesh] source = "file"`, `file = "../meshes/export.recipe.json"` (R-export) built by `rcfd_api::sim::build_mesh`: its `content_hash` equals that of `build_file` of the recipe and it holds `rotor`, `rotor_interface` and `stator_interface`; with `mesh.scale = 2`, the points are twice those of the unscaled build, bit for bit (`c2_a_case_builds_its_recipe`) | equal hashes; 3 of 3 regions; points equal | the acceptance (a3); the tolerance table, row "Bit-identity of default output" | equal | 1 | code verification |
| C3 | a4 | `run.json` of `rcfd_runner::store::FsStore::create_run_tagged` for that case: `mesh` is `meshes/export.recipe.json` and `mesh_hash` equals the `fnv64:` of D6's text computed in the test from `hash_path` of recipe and source; one space added at the end of the recipe changes it; one comment line added to the end of the source file changes it; a case naming `meshes/cad_export.msh` directly gets `hash_path` of that file as before (`c3_run_record_mesh_hash_covers_recipe_and_source`) | 4 of 4 as stated | the acceptance (a4) | 4 of 4 | 1 | code verification |
| C4 | a5 | in a project with `meshes/cad_export.msh`, three `define_region` calls writing R-export's three steps to `meshes/cad.recipe.json` (the first with `source` and no `base_hash`, the others with the `new_hash` of the call before): after each, the file holds one more step, equal to the step given; `.rcfd/edits.jsonl` has exactly one more line, with `who` `define_region`, the recipe's path and the reply's `new_hash`; no other file of the project changed; the reply's `region` equals the entry of that name in `inventory` of `build_file` of the written recipe with D7's frame; the final file builds a mesh with the `content_hash` of C2's; a fourth call with the first call's (stale) `new_hash` is refused with 1200 and writes nothing (`c4_define_region_appends_one_step_and_one_journal_line`) | 3 of 3 calls as stated; the stale call refused, nothing written | the acceptance (a5) and the write rule (ADR 0173 D6) | 3 of 3 | 1 | code verification |
| C5 | a6 | against the recipe of C4 (three steps), each refused with 1003, `data.diagnostics[0].path` the stated pointer, the message naming the cause, and the whole project folder (every file's bytes, the journal included) unchanged: (a) cell zone `tiny` by `cylinder` radius 0.01 (`/steps/3/select`); (b) patch split `none` of `entity_2_4` by `radius_band` 0 to 0.1 (`/steps/3/select`); (c) cell zone named `entity_3_1` (a source zone) by `box` around all (`/steps/3/name`); (d) patch split named `entity_2_1` (a source patch) of `entity_2_4` by `plane_side` (`/steps/3/name`); (e) cell zone named `rotor` (an earlier step's) (`/steps/3/name`); (f) a recipe written by hand with step 1 selecting nothing, named by a case: `build_mesh` refuses with a diagnostic at `mesh.file` whose message holds the recipe's path and `/steps/1/select` (`c5_refusals_are_located_and_write_nothing`) | 6 of 6 refused as stated, 0 bytes changed | the acceptance (a6) | 6 of 6 | 1 | code verification |
| C6 | a7 | R-export built by `build_file` against the named mesh read by `openfoam::read_dir`: the cells of `rotor` equal the named mesh's `rotor` cells; the faces of `rotor_interface` and `stator_interface` equal the named mesh's patches of those names; also `rotor` equals the export's `entity_3_1` (`c6_selectors_recreate_the_named_rotor_zone_and_interfaces`) | 3 of 3 sets equal (0 keys differ), and the zone equal to `entity_3_1` | the acceptance (a7, "the same cells and faces") | 3 of 3 | 1 | code verification |
| C7 | a9 | a step of kind `extrude`, `surface_to_volume` or `build` given to `define_region`, and an unknown key `selector` in a step: each refused with 1003 at `/steps/3/kind` (the first three) or `/steps/3/selector`, nothing written (`c7_other_step_kinds_are_refused`) | 4 of 4 refused as stated | the acceptance (a9) | 4 of 4 | 1 | code verification |
| C8 | a1 | the source rules: `source_hash` of `cad_export.msh` and of the folder `rotor_stator_360` equal `rcfd_project::filehash::hash_path`; a recipe naming another hash is refused at `/source/hash`, with `../cad_export.msh` or an absolute path at `/source/path`, with a recipe as its source at `/source/path`; `define_region` with a `source` outside `meshes/` or a `recipe` not named `meshes/<name>.recipe.json` is refused and writes nothing (`c8_source_path_and_hash_rules`) | 2 of 2 hashes equal; 5 of 5 refused | the acceptance (a1, "by path and hash") | as stated | 1 | code verification |
| C9 | a10 | the project tool list: `define_region` listed once, right after `inspect_mesh`, `_meta.rcfd/access` `write_files`, `readOnlyHint` false, `destructiveHint` false, required `["recipe", "step"]`, `additionalProperties` false; the list less `define_region` has every other name in the order of the list with `inspect_mesh`'s neighbours as on main (`c9_the_tool_list_gains_define_region`) | as stated | the acceptance (a10) | as stated | 1 | code verification |
| G1 | a10 | after the separate golden-edit commit (below), the existing tests that hold the list pass: `project_list_f270`, `tool_list_f275`, `project_w48f`, `project_runs_w48f`, `golden_every_tool_f1001`, `doc_counts_f1021` | 0 failed | rule 3 (the class of additive golden edits); the acceptance (a10) | 0 failed | 1 | unchanged default output |
| DE | a8, a11 | the existing tests unedited and passing on the code commit: `rcfd-io`, `rcfd-api`, `rcfd-runner`, `rcfd-workspace` and `rcfd-mcp` `--lib`; `rcfd-api` `native_mesh_f1087` (its H1: the twelve Gmsh samples through a case keep their `content_hash`), `case_hashes_w48u`, `w48v_case_hashes`; `rcfd-mcp` `inspect_mesh_f1023`, `mesh_setup_f272`, `default_f1`; `rcfd-runner` `run_records_adr0734` | 0 failed | rule 3; the acceptance (a8, a11) | 0 failed | 1 | unchanged default output |
| B1 | a8, a11 | `cargo test -p rcfd-api --release --test baseline_hashes` | pass | rule 3 | pass | 1 | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case. Every limit is exact, so the margins
are 1.

**The registered run**, each command once, in the worktree with `CARGO_TARGET_DIR` the scratch folder's `target` and
`CARGO_BUILD_JOBS=8`, after `cargo build --release -p rcfd-cli -p rcfd-runner`:

1. on the code commit: `cargo test -p rcfd-mcp --release --test define_region_f1027 -- --test-threads=1 --nocapture`
   (C1 to C9);
2. on the code commit: `cargo test --release --lib -p rcfd-io -p rcfd-api -p rcfd-runner -p rcfd-workspace -p rcfd-mcp`;
   `cargo test -p rcfd-api --release --test native_mesh_f1087 --test case_hashes_w48u --test w48v_case_hashes`;
   `cargo test -p rcfd-mcp --release --test inspect_mesh_f1023 --test mesh_setup_f272 --test default_f1`;
   `cargo test -p rcfd-runner --release --test run_records_adr0734` (DE);
3. `cargo test -p rcfd-api --release --test baseline_hashes` (B1);
4. on the golden-edit commit: `cargo test -p rcfd-mcp --release --test project_list_f270 --test tool_list_f275 --test
   project_w48f --test project_runs_w48f --test golden_every_tool_f1001 --test doc_counts_f1021` (G1).

Beside these, by rule 7: before the registered run `python scripts/fmt_check.py` for the crates touched and
`cargo clippy -p rcfd-io -p rcfd-api -p rcfd-runner -p rcfd-workspace -p rcfd-mcp --all-targets -- -D warnings`; after
it `cargo test -p rcfd-cli --release --test docs_site`, `python scripts/roadmap_proposals.py check --start 1127
docs/roadmap/proposals/0946-F-1027.json` and `python scripts/process_report.py --check`. Each is made once.

**Defaults (rule 3).** No schema, CLI help, case hash table or `baseline_hashes.rs` is touched. The changed shared files
are `crates/rcfd-api/src/sim.rs` (one branch in the file part of `build_untransformed_mesh`, taken only by a name ending
in `.recipe.json`), `crates/rcfd-runner/src/store.rs` (`mesh_of` calls D6, which gives `hash_path` for every other path)
and `crates/rcfd-runner/src/mesh.rs` (D6 added). DE and B1 check them.

**The additive golden edit (a10), a separate commit after the run.** The project golden
`crates/rcfd-mcp/tests/golden/tools_list_project_f270.json` gains the `define_region` entry after `inspect_mesh`, and
the tests that count or list the project tools follow it: in `project_list_f270.rs`, `ADDED` gains `define_region` after
`inspect_mesh` (its length 20 to 21) and a block takes `define_region` off the live list (right after `inspect_mesh`,
class `write_files`); in `tool_list_f275.rs`, `PROJECT_TOOLS` gains `("define_region", "write_files")` and the count 61
becomes 62 with its message; in `project_w48f.rs`, `21 + 40` becomes `21 + 41` (the read set is unchanged: the tool is
not read); in `project_runs_w48f.rs`, the count 61 becomes 62 in its two places; in `docs/mcp-tools.md`, the stated
counts 40 and 61 become 41 and 62 and a row for `define_region` is added after `inspect_mesh`'s; F-1021's
`doc_counts_f1021.mutation.patch` gets the new counts in its context lines (the same mutation). The edit adds one entry
and changes no other entry; it waits for the maintainer's word at the merge (rule 3, the brief).

## Negative controls and mutations (rule 16)

C5, C7 and C8 are the negative controls. Planned mutations, each run once on a `git archive` copy of the code commit in
the scratch folder with `--target-dir target/mutation`, `git diff --stat` checked before each and the mutated line shown
to be reached (by the test that should catch it failing, or by a print where it passes):

| Id | Mutation | Expected to be caught by |
|---|---|---|
| MU1 | the cylinder test compares `r * r <= radius` (a squared radius against a radius) | C1, C6 |
| MU2 | `adjacent_zone` takes faces whose owner is not in the zone | C1, C6 |
| MU3 | the refusal of a selector that takes nothing removed | C5 (a), (b), (f) |
| MU4 | the name-in-use test looks at patches only | C5 (c), (e) |
| MU5 | `define_region` passes `base_hash` as `None` to the write when the recipe exists | C4 |
| MU6 | the recipe branch of `build_untransformed_mesh` removed | C2, C5 (f) |
| MU7 | D6 hashes the recipe file alone | C3 |
| MU8 | `plane_side` takes `>= 0` of the reversed normal | C1 |

MU3 is committed as `crates/rcfd-mcp/tests/define_region_f1027.mutation.patch`, first line
`# expect-fail: cargo test --release -p rcfd-mcp --target-dir target/mutation --test define_region_f1027 c5_refusals_are_located_and_write_nothing`.

## Decision rule

Done for F-1027 if every clause holds in its registered run with no amendment (C1 to C9, G1, DE and B1 all met), the
defaults are bit-identical (DE, B1) and each mutation MU1 to MU8 is caught by a registered check; partial otherwise. A
mutation that does not compile, or a run not made for lack of disk space, is not a run and is reported as such; it makes
the item partial. The merge of the golden edit waits for the maintainer's word; that wait does not change the verdict.

## Not covered

Surface-to-volume steps and the `build` step of ADR 0942 (later step kinds of the same format). Node sets (the mesh
carries none; F-1028 gives the solid case its own selectors). The solid case's `mesh.file` (it reads Gmsh and native files
only; a recipe there is not read). `inspect_mesh` with a `path` that names a recipe (open question 2); a case that names a
recipe is inspected through its case. The Studio. Selectors on cell or face zones other than those named in D2.

## Open questions for the maintainer

1. **A patch split that takes every face of its patch.** (a) The source patch is removed, so no patch of zero faces
   reaches the solver (recommended; registered in D2); (b) the source patch is kept with zero faces, so a case naming it
   keeps a valid boundary key. Taken (a) on the maintainer's standing instruction of 2026-11-11 (take the
   recommendation): it changes no default, golden or scope.
2. **`inspect_mesh` on a recipe path.** (a) Leave it to F-1089 (`inspect-mesh-lists-recipe-and-structures`), which
   already extends `inspect_mesh` for recipes (recommended); (b) add it here. This changes the scope of the item, so it
   is listed and not taken (rule 6).

## Addendum 1: results (2026-11-30)

Run as registered, once each, with no amendment, at the code commit 482cb4bf (the committed mutation patch 5b774725 changes
no code) and, for G1, at the golden-edit commit 453e50a8. Before the run: `python scripts/fmt_check.py rcfd-io rcfd-api
rcfd-runner rcfd-workspace rcfd-mcp` passed; the first `cargo clippy` refused `Option::is_none_or` in `rcfd-io` (the
crate's MSRV is 1.75, the method 1.82); it was replaced by `map_or(true, ...)` before the code commit and clippy then
passed with `-D warnings` (no test had been run).

| Id | Limit | Measured | Met |
|---|---|---|---|
| C1 | 7 of 7 sets, 2 of 2 export patches, remainders equal | `low` 56, `both` 112, `rotor_low` 24, `inner` 48 cells, each equal to the formula's set; `rotor_inlet` 24, `rotor_outlet` 24, `casing_x` 14 faces, equal to the formula's, remainders 32, 32, 18 equal; `rotor_inlet` = `entity_2_5`, `rotor_outlet` = `entity_2_7`; `hub`, `rotor_interface`, `stator_interface` unchanged | met |
| C2 | equal hashes, 3 regions, points doubled | `content_hash` e133065749c6ee1b by the case and by `build_file`; 3 of 3 regions; every point doubled bit for bit | met |
| C3 | 4 of 4 | the recipe case's `mesh_hash` fnv64:2cb9c23234b345f1 equals D6's hash; changed by a space in the recipe and by a comment in the source; a `.msh` case keeps `hash_path` | met |
| C4 | 3 of 3 calls; stale refused | each call one step more, the step as given, one journal line (`define_region`, the path, the reply's hash), no other file changed, the region entry equal to the inventory's; the tool's recipe builds C2's hash; the stale base refused with 1200, nothing written | met |
| C5 | 6 of 6, 0 bytes changed | (a), (b) at `/steps/3/select`; (c), (d), (e) at `/steps/3/name`; (f) at `mesh.file` naming `hand.recipe.json` and `/steps/1/select`; nothing written | met |
| C6 | 3 of 3 sets, 0 keys differ | `rotor` 48 cells = the named mesh's and `entity_3_1`; `rotor_interface` 24 and `stator_interface` 32 faces, 0 keys differ | met |
| C7 | 4 of 4 | `extrude`, `surface_to_volume`, `build` at `/steps/3/kind`; `selector` at `/steps/3/selector`; nothing written | met |
| C8 | 2 of 2 hashes, 5 of 5 refused | `source_hash` equals `filehash` for the file and the folder; another hash at `/source/hash`; `..`, absolute and recipe sources at `/source/path`; the two tool refusals 1004, nothing written | met |
| C9 | as stated | 62 tools, `define_region` once at 42 between `inspect_mesh` and `runner_config`, `write_files`, the hints false, required `recipe`, `step` | met |
| G1 | 0 failed | `project_list_f270` 1, `tool_list_f275` 8, `project_w48f` 10, `project_runs_w48f` 3, `golden_every_tool_f1001` 1, `doc_counts_f1021` 4 passed | met |
| DE | 0 failed | `--lib`: rcfd-api 160, rcfd-io 35, rcfd-mcp 18, rcfd-runner 37, rcfd-workspace 27 passed; `native_mesh_f1087` 8, `case_hashes_w48u` 1, `w48v_case_hashes` 0 (1 ignored, as on main), `inspect_mesh_f1023` 9 (4 ignored records), `mesh_setup_f272` 2, `default_f1` 2, `run_records_adr0734` 2 passed | met |
| B1 | pass | `baseline_hashes` 3 passed (1 ignored, as on main) | met |

Mutations, each run once on a `git archive` copy of 5b774725 with `--target-dir target/mutation`, `git diff --stat` one
file each, every one compiled and reached (the catching test printed the changed set or refusal):

| Id | Caught by |
|---|---|
| MU1 | C1 (`low`, `rotor_low` grew) and C6 (`rotor` 112 cells) |
| MU2 | C1 (`rotor_inlet` 32 faces) and C6 (the interface split took no face) |
| MU3 | C5 (a) to (f) (the empty zone was written; later calls conflicted) |
| MU4 | C5 (c) and (e) |
| MU5 | C4 (call 1 refused with 1200) |
| MU6 | C2 and C5 (f) (the recipe sent to the Gmsh reader) |
| MU7 | C3 (1) to (3) |
| MU8 | C1 (`casing_x` 18 faces against 14) |

The mutation copy was deleted. Deviations: none in the checks. The golden edit was made as registered, in the separate
commit 453e50a8 after steps 1 to 3; it waits for the maintainer's word at the merge. Not run: nothing registered was left
out. Size (actual): done; 0; 0; 1; about 210000.

Decision by the registered rule: **done**. Every clause held in its registered run with no amendment, the defaults are
bit-identical (DE, B1) and 8 of 8 mutations were caught. The merge of the golden edit waits for the maintainer's word,
which does not change the verdict (the decision rule).

## Open questions for the maintainer

The two of the registration stand: question 1 was taken at (a); question 2 (`inspect_mesh` on a recipe path) is left
open with the recommendation (a), leave it to F-1089.

## For the lead: roadmap entries

> Status: done.

> Note: ADR 0946, 2026-11-30, done: mesh recipes meshes/<name>.recipe.json name a source by path and hash and add cell zones (cylinder, radius band, box, union) and patch splits (radius band, plane side, adjacency) without editing the mesh; mesh.file may name one, the run record's mesh_hash covers recipe and source, and define_region appends a step through the write rule with one journal line; empty selections and names in use are refused at a JSON pointer with nothing written; on F-1022's unnamed export the rotor zone and interface patches equal the named mesh's cell for cell and face for face; 8 of 8 mutations caught; the additive tool-list golden edit waits for the maintainer.

## Answers of the maintainer (2026-12-04), written by the lead

The additive tool-list golden edit for define_region and the two counts of inspect_mesh_list_f1023.rs (raised to 62 and 21) are approved, the maintainer's answer of 2026-12-04 ("approve all recommendations", to the lead's decision brief of that day). The branch is merged after it is brought up to main.

## Addendum 2: brought up to main (2026-12-04)

The branch was brought up to `origin/main` 8aa82b72 (270 commits) by the merge a4e26c3a, with no conflict. Main added no
MCP tool and changed nothing under `crates/rcfd-mcp/src` since 5b96221e, so the approved values stand unchanged: the
project tool list has 62 tools and `ADDED` of `project_list_f270.rs` 21 entries, and no count was re-derived. The "two
counts of inspect_mesh_list_f1023.rs" of the answers are the numbers its C11c prints (62 live tools, 21 golden entries
after `export_view`); that file, which main added after this branch began, compares against the golden and holds no literal
count, so it was not edited and passes with the golden edit of 453e50a8. No committed mutation's code was touched by the
merge, so no mutation was run again.

Checks, each once, on the merge, `CARGO_TARGET_DIR` the scratch target, `CARGO_BUILD_JOBS=8`:

| Check | Limit | Measured | Met |
|---|---|---|---|
| `python scripts/fmt_check.py rcfd-io rcfd-api rcfd-runner rcfd-workspace rcfd-mcp` | clean | clean | met |
| `cargo clippy` of the five crates, `--all-targets -D warnings` | 0 warnings | 0 | met |
| `define_region_f1027` | 0 failed | 9 passed | met |
| `project_list_f270`, `tool_list_f275`, `project_w48f`, `project_runs_w48f`, `golden_every_tool_f1001`, `doc_counts_f1021` | 0 failed | 1, 8, 10, 3, 1, 4 passed | met |
| `inspect_mesh_list_f1023`, `inspect_mesh_f1023` | 0 failed | 1 (C11c: 62 live, 21 after `export_view`, 0 differing); 9 passed, 4 ignored records | met |
| `baseline_hashes` | pass, unchanged | 3 passed, 1 ignored as on main | met |
| `cargo test -p rcfd-cli --release --test docs_site` | pass | 2 passed | met |
| `python scripts/roadmap_proposals.py check --start 1143 docs/roadmap/proposals/0946-F-1027.json` | pass | F-1027 todo to done, passed | met |
| `python scripts/process_report.py --check` | only `docs/adr/index.md` | 1 failure: `docs/adr/index.md` not current (the lead's, rule 9) | met |

`project_runs_w48f` first failed on its set-up alone: the `rcfd` and `rcfd-runner` binaries were not yet built in the
fresh target folder (its helper asks for `cargo build -p rcfd-cli -p rcfd-runner`); after that build the file passed.
