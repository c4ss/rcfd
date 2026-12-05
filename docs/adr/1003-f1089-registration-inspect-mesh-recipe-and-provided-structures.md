# ADR 1003: F-1089 registration: inspect_mesh and list_meshes report a built mesh's recipe, provided structures and origin

Status: **REGISTERED 2026-12-05, written before any code of F-1089 and before any run of its checks.** Before this text
nothing of F-1089 was written in the repository and nothing was compiled or run: the files under "What was read" were
read. Results go in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1089-inspect-mesh-recipe.md` ([the brief](briefs/f1089-inspect-mesh-recipe.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1089-inspect-mesh-recipe`, at
the brief's commit 965ae3b7. Scratch folder `E:/projects/cfd/w49i-work/f1089-inspect-mesh-recipe-scratch`. Roadmap item
F-1089 (deps F-1023, F-1088), scoped by
[ADR 0942](0942-retiring-the-mesh-generator-enumeration-build-tools-feature-toggles-and-region-roles-plan.md) (key
`inspect-mesh-lists-recipe-and-structures`, its A3). It extends the replies of `inspect_mesh`
([ADR 0938](0938-f1023-registration-inspect-mesh-region-inventory.md), F-1023) and `list_meshes` (ADR 0187, F-272) for
the native file of [ADR 0944](0944-f1087-registration-native-mesh-file-in-the-f015-container.md) (F-1087) that
`build_mesh` writes ([ADR 0988](0988-f1088-registration-build-mesh-tool-and-the-cavity-2d-family.md), F-1088).

Size (agent): done; 0; 1; 1; 260000

## The item

The acceptance of F-1089, read from `docs/roadmap.json` by a script (equal to the brief's text):

> Every limit not stated here is registered in the ADR before the run. For a .rcfdmesh file inspect_mesh adds to its inventory the recipe (family, parameters, each tagged file or default) and the provided structures (lattice, layer stack, interface blocks, periodic pairs, counts), and list_meshes gives each mesh's origin (built, imported, recipe) beside used_by; for every other mesh both replies keep their bytes; on the built meshes of the build-recipe items the reported counts equal the file's own to the integer and the recipe equals the recipe file's. A golden that holds these replies gains only the new fields; that golden edit is additive and waits for the maintainer's word at the merge. Defaults keep their bits: a case, mesh or call that does not use the new capability gives the bytes it gave before, and baseline_hashes.rs and the case and mesh hash tables pass unedited.

Clauses: **a1** every limit not stated is registered here, before the run; **a2** for a `.rcfdmesh` file `inspect_mesh`
adds the recipe (family, parameters, each tagged as given or default) and the provided structures (lattice, layer stack,
interface blocks, periodic pairs, counts); **a3** `list_meshes` gives each `.rcfdmesh` mesh's origin (`built`,
`imported`, `recipe`) beside `used_by`; **a4** for every other mesh both replies keep their bytes; **a5** on the built
meshes of the build-recipe items the reported counts equal the file's own to the integer and the recipe equals the recipe
file's; **a6** a golden that holds these replies gains only the new fields (additive, waiting for the maintainer); **a7**
defaults keep their bits: `baseline_hashes.rs` and the case and mesh hash tables pass unedited.

**How a3 is read.** Read alone, "each mesh's origin" would put a key on every row; read with a4 ("for every other mesh
both replies keep their bytes") and a7, a row of a mesh that is not a `.rcfdmesh` file keeps its bytes, so it gains no
key. This registration takes the reading that keeps both: the origin is given on the rows of `.rcfdmesh` files, and the
three values name where such a file's content came from (D3). Whether the maintainer wants the origin on every row (which
changes the bytes of today's replies) is open question 1; it is a question of scope and of default output, so rule 6 does
not let it be taken here.

**The build-recipe items** (a5) merged at 965ae3b7: F-1088 alone, with the one family `cavity_2d`
(`crates/rcfd-workspace/src/build.rs`, `FAMILIES`). F-1090 to F-1098 are not merged; their families are not covered.

## What was read

At the start of this work, in full: AGENTS.md, the rules (version 6), the brief, and ADR 0942 (the brief's reading list).
Then, at 965ae3b7: `crates/rcfd-workspace/src/build.rs` (read only; F-1090 has changes to it on its branch), the
`list_meshes` code and `mesh_entries` of `crates/rcfd-workspace/src/meshes.rs` (lines 646 to 907), `inspect_mesh`,
`inspect_case`, `inspect_path`, `page` and the top of `inventory` of `crates/rcfd-workspace/src/inventory.rs` (lines 1 to
36, 486 to 512, 740 to 970), `crates/rcfd-io/src/native_mesh.rs` (lines 1 to 120, 495 to 560, 615 to 740: the sections,
`Provided`, `NativeMesh`, `to_bytes`, `from_bytes`, `read_file`, `has_magic`), the structs `LayerStack`, `ExtrudedStack`
and `Section` of `crates/rcfd-mesh/src/layering.rs` and `Patch` of `crates/rcfd-mesh/src/mesh.rs`, the dispatch of
`inspect_mesh` in `crates/rcfd-mcp/src/project.rs` (lines 690 to 730) and `ok_result` of `crates/rcfd-mcp/src/lib.rs`,
the test helpers `crates/rcfd-mcp/tests/common/mod.rs` (lines 1 to 100), the heads and the forms of
`crates/rcfd-mcp/tests/inspect_mesh_f1023.rs`, `build_mesh_f1088.rs` (lines 1 to 140) and its mutation patch's first line,
`crates/rcfd-api/tests/native_mesh_f1087.rs` (its builders of a lattice, two layer stacks and interface blocks, lines 56 to
110 and 250 to 296), `crates/rcfd-workspace/tests/mesh_f272.rs` (C8-L, lines 705 to 805), the rows of `list_meshes` and
`inspect_mesh` in `docs/mcp-tools.md` (lines 266 to 271), the entries of both tools in
`crates/rcfd-mcp/tests/golden/tools_list_project_f270.json`, the head of `crates/rcfd-mcp/tests/doc_counts_f1021.rs`,
ADR 0988 (its header and its sections "Checks" to "Not covered"), ADR 0996 in full, the row "Bit-identity of default
output" of `docs/process/tolerances.md`, and the checks of registrations in `scripts/process_report.py` (sections c and
r). No outside source is used: the work reports what a file holds and needs no algorithm beyond counting.

**Arithmetic and searches beforehand.**

- No golden holds these replies (a6): `git grep -l -e '"used_by"' -e '"regions_total"' 965ae3b7 -- '*.json' '*.jsonl'
  '*.snap'` lists no file. The goldens of `crates/rcfd-mcp/tests/golden/` hold tool lists (`tools_list_*`), the shapes of
  other project replies (`project_shapes.json`, no `list_meshes` or `inspect_mesh` reply) and a `start_run` reply. The
  tool list holds the two tools' descriptions, which this work does not change (D5). So no golden edit is expected; G0
  measures that again on the code commit.
- The Studio reads `used_by` of `list_meshes` rows (`apps/studio-web/src/shared/project.ts`,
  `src/renderer/project/ProjectHome.tsx`, `src/main/project/session.ts`); an added key on a `.rcfdmesh` row is not read by
  it and does not change it.
- Today `inspect_mesh {path: "meshes/<n>.rcfdmesh"}` fails: `inspect_path` hands any file that is not Exodus or CalculiX
  to `rcfd_io::read_msh_with_notes`, which reads Gmsh or Fluent, and the native file is neither (error 1003, "no mesh reader
  reads it"). The case form on a case whose `mesh.file` names a native file succeeds (the case's mesh is built by
  `rcfd_api::sim::build_mesh`, which reads the native file by its magic, `sim.rs` line 754).
- A cavity build of `nx` by `ny` has `nx ny` cells, `(nx + 1)(ny + 1)` points per plane times 2 planes, and its file's
  `provided/recipe_counts` is {`nx`, `ny`} (`build.rs`, `build_family`); the expected numbers of C1 are taken from the
  file in the test, never written there.
- `serde_json` is built without `preserve_order` (no crate of the workspace asks for it), so a `Value` object's keys are
  written in sorted order: added keys change neither the order nor the bytes of the keys that were there.

## Design

**D1. A native file.** A file whose name ends in `.rcfdmesh` and that starts with the container magic
(`rcfd_io::native_mesh::has_magic`). Only such a file takes the new path; every other file and folder takes exactly
today's code.

**D2. `inspect_mesh` on a native file.** The path form reads the file with `native_mesh::from_bytes` (its message names the
file and the section or byte; a refusal is error 1003, `inspect_mesh: <message>`); a file without a finite-volume mesh is
refused with 1003 naming the file ("a solid mesh only"). Its `source` is {`path`, `format`: `rcfdmesh`}; integer tags are
none (the native file has no tag table). The case form: when the case has `mesh.source = "file"` and `mesh.file` resolves
inside the project to a native file, the inventory is of the case's mesh as today, and the three keys below are added from
the file. Keys added to the reply (and only for a native file):

- `origin`: as D3.
- `recipe`: the file's `recipe` section as stored (for a build: `form`, `steps` [{`kind` `build`, `family`, `params`
  {p: {`value`, `default`}}, `rcfd_version`}]; `default` is the tag, true for a materialised default and false for a given
  value), or null.
- `provided`: {`recipe_counts` (the file's `provided/recipe_counts`, an object of name to integer, `{}` when absent),
  `lattice` (null or {`cells` [the lengths of the three coordinate lists less one], `axes`, `max_level`, `patches`
  [{`name`, `kind`}, six]}), `layer_stack` (null, or {`form` `planar`, `layers` (planes less one), `cross`, `cells`
  (layers times the cross product)}, or {`form` `extruded`, `layers`, `section_points`, `section_cells`,
  `section_patches` [names], `cells` (layers times section cells)}), `interface_blocks` (null or {`a`, `b`, each
  {`patch`, `cells`, `faces`, `points`}}), `periodic_pairs` [{`patch`, `partner`, `rotation` (true when the patch has a
  rotation)}] (the native file's finite-volume mesh's patches with `periodic_with`, each pair once, at the place of its
  first patch)}.

The keys go into the mesh-wide part of the reply before paging, so the page still stops under the 36 000-byte budget.

**D3. Origin.** Of a native file that reads: `built` when its recipe is an object with `form` 1 whose first step has
`kind` `build` (what `build_mesh` writes); `recipe` when it has a recipe of any other form; `imported` when it has none (a
native file written otherwise, brought into `meshes/`). Of a `.rcfdmesh` file that does not read as a native file
(truncated, a newer major version, no magic): null in `list_meshes`; `inspect_mesh` refuses it (D2) or, without the magic,
reads it as today.

**D4. `list_meshes`.** A row whose path ends in `.rcfdmesh` and is a file gains `origin` (D3) beside `used_by`. Every
other row and every other key of the reply is unchanged.

**D5. What does not change.** The tools' descriptions and input schemas in `crates/rcfd-mcp/src/project.rs` (they are in
the tool-list golden, which F-1143 is editing), every existing test, every golden, `build.rs`, `baseline_hashes.rs` and the
hash tables. `docs/mcp-tools.md` gains the keys in the two tools' rows. No new tool, no new crate, no unsafe code.

Files to change: `crates/rcfd-workspace/src/inventory.rs`, `crates/rcfd-workspace/src/meshes.rs`, `docs/mcp-tools.md`;
new: `crates/rcfd-mcp/tests/inspect_mesh_recipe_f1089.rs` (header `ADR 1003`, `F-1089`) and its mutation patch, this ADR,
`docs/roadmap/proposals/1003-F-1089.json`.

## Checks

The test file `crates/rcfd-mcp/tests/inspect_mesh_recipe_f1089.rs` makes project folders with
`rcfd_project::Project::create` and calls the tools through `rcfd_mcp::McpServer` in project mode (`common/mod.rs`). Each
test prints its numbers and `met` or `MISSED` per row before its one assertion. "The file's own" is what
`rcfd_io::native_mesh::read_file` returns for the file, taken in the test, never through the workspace code.

**The project P0**: `meshes/a.msh` (bytes of `crates/rcfd-io/tests/data/region_roles/cad_export.msh`),
`meshes/solid_blade.msh`, the OpenFOAM folders `meshes/rotor_sector` and `meshes/rotor_stator_360` (copies from the same
data folder), the F-1027 recipe `meshes/r.recipe.json` made by `define_region` {`recipe` `meshes/r.recipe.json`, `source`
`meshes/a.msh`, `step` {`kind` `cell_zone`, `name` `all`, `select` {`by` `box`, `min` [-1e9, -1e9, -1e9], `max` [1e9,
1e9, 1e9]}}}, and the cases `cases/cavity.toml` (`common::cavity(12, 30)`, a generator case), `cases/a.toml` and
`cases/r.toml` (`mesh.source = "file"`, `mesh.file` `../meshes/a.msh` and `../meshes/r.recipe.json`). **The project P1**:
P0 and the built meshes B0 to B3, made by `build_mesh` with `name` `b0` to `b3` and `params` {}, {`nx` 8, `ny` 5, `lx`
2.0}, {`nx` 1, `ny` 1}, {`nx` 40, `ny` 3, `ly` 0.5} (each with its `.recipe.json`); `meshes/s1.rcfdmesh`, written by
`native_mesh::to_bytes` in the test: the mesh of the generator case `annulus_3d_sector` of `native_mesh_f1087.rs`'s
`fixed_text` (a sector with a rotational periodic pair), the lattice, planar stack and interface blocks of that file's
builders (written again here), `recipe_counts` {`nx` 8, `ny` 6, `nz` 8} and the recipe {`form` 1, `steps` [{`kind`
`cell_zone`, `name` `z`}]}; `meshes/s2.rcfdmesh`: the default cavity mesh with that file's extruded stack and no recipe;
`meshes/t.rcfdmesh`: the first 64 bytes of B0's file; `meshes/g.rcfdmesh`: the bytes of `a.msh` (no magic); and
`cases/b1.toml` on `../meshes/b1.rcfdmesh`.

| Id | Clause | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| C1 | a2, a5 | for B0 to B3, `inspect_mesh {path}`: (i) `recipe` equals the JSON value of `meshes/bi.recipe.json` and the file's own recipe; (ii) `origin` `built`; (iii) `provided.recipe_counts` equals the file's own, key by key as integers; (iv) `cells`, `faces`, `internal_faces`, `boundary_faces`, `points` equal the file's mesh's; (v) `lattice`, `layer_stack`, `interface_blocks` null and the file's own absent, `periodic_pairs` empty and the file's mesh with no periodic patch; (vi) `source` {`path`, `format` `rcfdmesh`}; (vii) each of `lx`, `ly`, `nx`, `ny` tagged `default` exactly when the call did not give it (`c1_built_meshes_report_the_recipe_and_counts_of_the_file`) | 4 of 4 meshes, 0 differing items | the acceptance (a2, a5: to the integer, the recipe file's); tolerance table row "Bit-identity of default output" | 0 | 1 | code verification |
| C2 | a2 | `inspect_mesh {case: "cases/b1.toml"}`: `origin`, `recipe` and `provided` equal those of `inspect_mesh {path: "meshes/b1.rcfdmesh"}` (`c2_a_case_on_a_built_mesh_reports_the_same`) | equal | the acceptance (a2) | equal | 1 | code verification |
| C3 | a2 | for S1 and S2, `inspect_mesh {path}` against the structures written: S1 `origin` `recipe`, `recipe` equal to the one written; lattice `cells` [7, 3, 1], `axes`, `max_level` 2 and the six patch names and kinds; planar stack `layers` 5, `cross` [3, 2], `cells` 30; interface blocks `a` and `b` with the written patch names and each block's own cell, face and point counts; `periodic_pairs` equal to the pairs of the written mesh's patches (taken in the test, each pair once) and not empty; `recipe_counts` {8, 6, 8}. S2 `origin` `imported`, `recipe` null; extruded stack `layers`, `section_points`, `section_cells`, `section_patches` and `cells` equal the written stack's; the other structures null (`c3_provided_structures_report_their_own_counts`) | 0 differing items | the acceptance (a2) | 0 | 1 | code verification |
| C4 | a3 | `list_meshes {}` on P1: the rows of B0 to B3 have `origin` `built`, S1 `recipe`, S2 `imported`, T and G null; the row of B1 has `used_by` [`cases/b1.toml`]; every other row has exactly the keys `path`, `kind`, `bytes`, `files`, `used_by` (`c4_list_meshes_gives_the_origin_of_native_files`) | 8 of 8 origins as stated; 0 other rows with another key | the acceptance (a3) | as stated | 1 | code verification |
| C5 | a2 | the text of `structuredContent` of every reply of C1 to C4 (`serde_json::to_string`) (`c5_replies_stay_under_the_budget`) | at most 36 000 bytes each | the acceptance of F-1023 (the 36 000-byte budget) | under 8 000 | 4.5 | code verification |
| C6 | a2 | negative control: `inspect_mesh {path: "meshes/t.rcfdmesh"}` is refused with 1003 and a message that names `meshes/t.rcfdmesh` (`c6_a_truncated_native_file_is_refused_with_its_place`) | refused as stated | ADR 0944 D5 (a truncated file refused with a located message) | as stated | 1 | code verification |
| C7 | a2, a3 | the project's bytes (every file, journal included) are equal before and after all the `inspect_mesh` and `list_meshes` calls of C1 to C6 (`c7_inspect_and_list_write_nothing`) | 0 files changed | ADR 0938 (nothing is written) | 0 | 1 | code verification |
| D0 | a4 | on P1, for every call of the set D below that does not name a native file, `structuredContent` has none of the keys `origin`, `recipe`, `provided`; in `list_meshes` every row that is not a `.rcfdmesh` file has no `origin` (`d0_other_meshes_gain_no_new_key`) | 0 keys | the acceptance (a4) | 0 | 1 | unchanged default output |
| D1 | a4, a7 | the replies of the set D, made at the code commit and at 965ae3b7 by the same test in the same fixed project folder, compared as the bytes of the JSON-RPC response; for the two calls that name native files (D's last two) the response's `structuredContent` with the new keys taken out (`origin`, `recipe`, `provided` at the top; `origin` of the `.rcfdmesh` rows) against the base's (`d1_other_meshes_keep_their_bytes_against_the_base`, an ignored record: it needs the base's replies) | every reply equal byte for byte | the acceptance (a4, a7); tolerance table row "Bit-identity of default output" | equal | 1 | unchanged default output |
| G0 | a6 | at the code commit: `git grep -l -e '"used_by"' -e '"regions_total"' <code commit> -- '*.json' '*.jsonl' '*.snap'` lists no file, and `git diff --stat 965ae3b7 <code commit> -- crates/rcfd-mcp/tests/golden crates/rcfd-mcp/src/project.rs` is empty | 0 files | rule 3; the acceptance (a6) | 0 | 1 | unchanged default output |
| N1 | a4, a7 | `git diff --stat 965ae3b7 <code commit>` names exactly this ADR, `crates/rcfd-workspace/src/inventory.rs`, `crates/rcfd-workspace/src/meshes.rs`, `docs/mcp-tools.md`, `crates/rcfd-mcp/tests/inspect_mesh_recipe_f1089.rs` and its `.mutation.patch` | these 6 files and none else | rule 3; the brief (files owned); ADR 0996 (fixed commits) | 6 files | 1 | unchanged default output |
| DE | a4, a7 | unedited and passing on the code commit: `rcfd-workspace` and `rcfd-mcp` `--lib`; `rcfd-mcp` `inspect_mesh_f1023`, `inspect_mesh_list_f1023`, `build_mesh_f1088`, `define_region_f1027`, `mesh_setup_f272`, `doc_counts_f1021`; `rcfd-workspace` `mesh_f272`, `import_units_f1024`; `rcfd-api` `case_hashes_w48u`, `w48v_case_hashes` | 0 failed | rule 3; the acceptance (a7) | 0 failed | 1 | unchanged default output |
| B1 | a7 | `cargo test -p rcfd-api --release --test baseline_hashes` | pass, file unedited | rule 3; the acceptance (a7) | pass | 1 | unchanged default output |

**The set D**, in this order: `list_meshes {}` on P0 (made before the native files are added) and `list_meshes
{limit: 1}` on P0; then on P1 `inspect_mesh {path}` of `meshes/a.msh`, `meshes/solid_blade.msh`, `meshes/rotor_sector`,
`meshes/rotor_stator_360`, `meshes/g.rcfdmesh`, `meshes/r.recipe.json`, `meshes/b1.recipe.json` and `meshes/none.msh`
(the last three refusals as today); `inspect_mesh {case}` of `cases/cavity.toml`, `cases/a.toml` and `cases/r.toml`; then
the two that name native files, `list_meshes {}` on P1 and `inspect_mesh {case: "cases/b1.toml"}`. The fixed folder is
`<temp>/rcfd-f1089-d1/proj`, removed and made again by the test, so the two runs see the same paths. With
`F1089_REPLIES=<file>` the test writes every reply to that file; with `F1089_BASE=<file>` as well it compares and asserts.

No row is of kind validation: the item claims no agreement with a measured case. Every limit is exact except C5's, whose
estimate is the largest reply expected (S1's inventory of a sector of 8 by 6 by 8 cells, its regions paged at 100).

**The registered run**, each command once, in the worktree with `CARGO_TARGET_DIR` the scratch folder's `target` and
`CARGO_BUILD_JOBS=8`, after `cargo build --release -p rcfd-cli -p rcfd-runner`:

1. Before the code commit's run, the base record: a `git archive` of 965ae3b7 in the scratch folder, with the test file
   of the code commit copied in, `CARGO_TARGET_DIR` the scratch folder's `target-base`; there `F1089_REPLIES=<scratch>/
   base.json cargo test -p rcfd-mcp --release --test inspect_mesh_recipe_f1089 d1_ -- --ignored --nocapture` (it records
   and asserts nothing). This is the one heavy run (a second build of `rcfd-mcp`'s tests in release).
2. On the code commit: `cargo test -p rcfd-mcp --release --test inspect_mesh_recipe_f1089 -- --test-threads=1
   --nocapture` (C1 to C7, D0), then `F1089_REPLIES=<scratch>/head.json F1089_BASE=<scratch>/base.json cargo test -p
   rcfd-mcp --release --test inspect_mesh_recipe_f1089 d1_ -- --ignored --nocapture` (D1).
3. G0 and N1 by the git commands of their rows.
4. `cargo test --release --lib -p rcfd-workspace -p rcfd-mcp`; `cargo test -p rcfd-mcp --release --test
   inspect_mesh_f1023 --test inspect_mesh_list_f1023 --test build_mesh_f1088 --test define_region_f1027 --test
   mesh_setup_f272 --test doc_counts_f1021`; `cargo test -p rcfd-workspace --release --test mesh_f272 --test
   import_units_f1024`; `cargo test -p rcfd-api --release --test case_hashes_w48u --test w48v_case_hashes` (DE).
5. `cargo test -p rcfd-api --release --test baseline_hashes` (B1).

Beside these, by rule 7: before the registered run `cargo fmt -p rcfd-workspace -p rcfd-mcp --check` and `cargo clippy
-p rcfd-workspace -p rcfd-mcp --all-targets -- -D warnings`; after it `cargo test -p rcfd-cli --release --test
docs_site`, `python scripts/roadmap_proposals.py check --start 1144 docs/roadmap/proposals/1003-F-1089.json` and `python
scripts/process_report.py --check`. Each is made once.

**Defaults (rule 3).** No schema, CLI help, case hash table, golden, existing test or `baseline_hashes.rs` is touched, and
no shared solver file is edited. The library change is in two files of `rcfd-workspace` and is reached only through the
native-file test of design D1.

## Negative controls and mutations (rule 16)

C6 (a truncated native file), the file `g.rcfdmesh` without the magic (D1: today's reply) and D0 are the negative
controls. Planned mutations, each run once on a `git archive` copy of the code commit in the scratch folder with
`--target-dir target/mutation`, `git diff --stat` checked before each. Each changes a line that the named test reaches: C1
to C4 call `inspect_mesh` and `list_meshes` on native files, which go through the changed function (third column).

| Id | Mutation | Reached by | Expected to be caught by |
|---|---|---|---|
| MU1 | D3: the test of `kind` `build` inverted (a build recipe gives `recipe`, another gives `built`) | C1 (ii) and C4, the origin of B0 to B3 | C1, C3, C4 |
| MU2 | D2: the last entry of `recipe_counts` dropped from the reply | C1 (iii), every Bi has `nx` and `ny` | C1 |
| MU3 | D4: `origin` (null) added to every row of `list_meshes`, not only `.rcfdmesh` rows | D0's and C4's `list_meshes` | D0, C4 |
| MU4 | D2: lattice `cells` the coordinate lists' lengths (planes, not cells) | C3, S1's lattice | C3 |
| MU5 | D2: `periodic_pairs` lists both patches of each pair | C3, S1's pair | C3 |
| MU6 | D2: the case form adds no key (the native test of `inspect_case` left out) | C2, `cases/b1.toml` | C2 |
| MU7 | D2: interface blocks `a` and `b` swapped | C3, S1's blocks of 1152 and 960 cells | C3 |

MU2 is committed as `crates/rcfd-mcp/tests/inspect_mesh_recipe_f1089.mutation.patch`, first line
`# expect-fail: cargo test --release -p rcfd-mcp --target-dir target/mutation --test inspect_mesh_recipe_f1089 c1_built_meshes_report_the_recipe_and_counts_of_the_file`.

## Decision rule

Done for F-1089 if every row (C1 to C7, D0, D1, G0, N1, DE, B1) is met in its registered run with no amendment, the
defaults are bit-identical (D0, D1, DE, B1) and each mutation MU1 to MU7 is caught by a registered check; partial
otherwise. A mutation that does not compile, or a run not made, is not a run and makes the item partial. Open question 1
does not change the verdict by this rule; an answer that asks for the origin on every row is a new registration.

## Not covered

The families of F-1090 to F-1098 (not merged). The solid mesh of a native file (its nodes, element blocks and sets) and the
native file's node sets: neither is in the acceptance's list; `inspect_mesh` refuses a native file without a
finite-volume mesh (D2). A recipe's later steps beyond what the stored recipe holds. The tools' descriptions (D5). The
Studio.

## Open questions for the maintainer

1. **The origin on every row of `list_meshes`.** (a) On the rows of `.rcfdmesh` files only, so every other row keeps its
   bytes, as a4 and a7 ask (recommended, and what this registration does); (b) on every row: `built`, `recipe` or
   `imported` for a native file, `imported` for every other mesh file and folder, `recipe` for a `*.recipe.json` file:
   it changes the bytes of every existing `list_meshes` reply, which a4 and a7 forbid without the maintainer's word; (c)
   (a), and the tool's description gains a sentence about the key, which changes the tool-list golden (an additive edit
   the lead re-records at the merge). Not taken here (rule 6: scope and default output).

## Amendment 1: the key of the origin in `inspect_mesh` (2026-12-05)

Written before any run of a registered check (only a type-check of the code has been made), and committed alone before the
code commit. Nothing above is changed.

**The defect.** `inspect_mesh` already has a top-level key `origin`: the point of the axis (`whole["origin"] =
json!(fr.origin)`, `crates/rcfd-workspace/src/inventory.rs`, `inspect_mesh`, read again after the registration). D2's key
`origin` would be overwritten by it, and taking it would change the meaning of an existing key. The registration missed it
when it read the function.

**The correction.** In `inspect_mesh` the file's origin (D3's value) is the key `mesh_origin`; `list_meshes` keeps
`origin` on the `.rcfdmesh` rows (D4, no clash there). So D2's added keys are `mesh_origin`, `recipe` and `provided`. The
checks read as follows; their limits, sources and kinds are unchanged:

- C1 (ii): `mesh_origin` `built`. C3: S1 `mesh_origin` `recipe`, S2 `mesh_origin` `imported`.
- C2: `mesh_origin`, `recipe` and `provided` of the case form equal those of the path form.
- D0: for `inspect_mesh` calls, none of the keys `mesh_origin`, `recipe`, `provided`; `origin` (the axis point, in every
  reply) is not one of the new keys. The `list_meshes` part is unchanged.
- D1: the new keys taken out of the two native replies are `mesh_origin`, `recipe` and `provided` at the top and `origin`
  of the `.rcfdmesh` rows of `list_meshes`.
- MU1 is read on `mesh_origin` in C1 and C3 and on `origin` in C4.

The test file is written in this form from the start; no test of the first form exists, so none is kept as a record.

## Amendment 2: the form of the committed mutation MU2 (2026-12-05)

Written after the run of the mutations and before any run of the corrected form; nothing above is changed. MU2, as
committed in `crates/rcfd-mcp/tests/inspect_mesh_recipe_f1089.mutation.patch` at e3bedbed1, put a block expression inside
the `json!` macro, which the macro does not accept: on the scratch copy it did not compile ("unexpected end of macro
invocation"), so MU2 was not a run and stays recorded as such (the decision rule: a mutation that does not compile is
not a run). **MU2b**, the same mutation in a form that compiles: in `provided_json`, before the `json!` call, `let mut rc
= p.recipe_counts.clone(); rc.pop_last();`, and `"recipe_counts": rc`. It replaces the committed patch (same file name,
same first line, same expected catcher C1), committed after this amendment, and is run once on a scratch copy of that
commit with `--target-dir` the scratch folder's `target-mutation`.

## Addendum 1: results (2026-12-05)

Written by Claude Opus 5.5 (`claude-opus-5-5`). Nothing above this addendum is changed. Commits: registration b9a1873f4
(alone), amendment 1 d1608102b (alone, before the code), code fdf779527, committed mutation e3bedbed1 (the code commit of
the run), amendment 2 f2b8b4ddf (alone), corrected mutation cd8abf4d8. Each check ran once; the base record ran once on a
`git archive` of 965ae3b7 with the test file of e3bedbed1 (15 replies recorded).

| Id | Limit | Measured | Met | Kind |
|---|---|---|---|---|
| C1 | 4 of 4 meshes, 0 differing items | B0 to B3: 0 differing; e.g. B1 recipe equal to the recipe file's, `mesh_origin` built, recipe_counts nx 8 ny 5 = file, cells 40 faces 173 internal 67 boundary 106 points 108 = file; B0 400 cells, B2 1, B3 120 | met | code verification |
| C2 | equal | `mesh_origin`, `recipe` and `provided` of the case form equal the path form's | met | code verification |
| C3 | 0 differing items | S1 recipe origin, lattice cells [7, 3, 1], planar stack 5 layers 30 cells, blocks 1152 and 960 cells, one pair theta_min and theta_max with rotation, counts 8 6 8; S2 imported, extruded stack 4 layers, 9 points, 4 section cells, 16 cells | met | code verification |
| C4 | 8 of 8 origins; 0 other rows with another key | 17 rows, 8 of 8 origins, 0 other rows changed, b1 used_by cases/b1.toml | met | code verification |
| C5 | at most 36 000 bytes | largest 5699 (S1) | met | code verification |
| C6 | refused as stated | 1003, message names meshes/t.rcfdmesh, truncated at byte 64 in section fv/mesh | met | code verification |
| C7 | 0 files changed | 33 files, 0 changed | met | code verification |
| D0 | 0 keys | 11 calls and the list rows, 0 new keys | met | unchanged default output |
| D1 | every reply equal | 13 of 13 replies byte for byte, 2 of 2 native replies equal with the new keys taken out | met | unchanged default output |
| G0 | 0 files | grep lists no file; diff of the golden folder and project.rs empty | met | unchanged default output |
| N1 | these 6 files | 965ae3b7..e3bedbed1: exactly the 6 files | met | unchanged default output |
| DE | 0 failed | lib 18 and 28 passed; the 6 rcfd-mcp files, 2 rcfd-workspace files and 2 rcfd-api files passed, 0 failed (ignored tests are the files' own records) | met | unchanged default output |
| B1 | pass | 3 passed, 1 ignored (the file's own), unedited | met | unchanged default output |

Mutations (each once): MU1 caught by C1, C3 and C4; MU2 as first committed did not compile, not a run (amendment 2);
MU2b caught by C1 (4 of 4 meshes differ); MU3 caught by C4 and D0; MU4 by C3; MU5 by C3; MU6 by C2; MU7 by C3. Seven of
seven run mutations caught; one mutation form was not a run.

Deviations: amendment 1 (the key `mesh_origin`, before any run) and amendment 2 (MU2's form, after the mutation run).
N1 was measured at e3bedbed1; the later commits change only this ADR and the patch file (owned). fmt and clippy of
`rcfd-workspace` and `rcfd-mcp` passed before the run. Not run: nothing registered was left out.

Size (agent), actual: partial; 1; 2; 1; 270000

### Decision

By the registered rule: **partial**. Every row was met in its one run and every mutation that ran was caught, but the
rule asks for no amendment, and this work has two, and MU2's first form was not a run. An unamended run of these checks
as amended, on main, completes the item (rule 13).

### Open questions for the maintainer

Question 1 above (the origin on every row of `list_meshes`) stays open, recommendation (a).

### For the lead: roadmap entries

> Status of F-1089: partial.

> ADR 1003, 2026-12-05, partial: inspect_mesh adds for a native .rcfdmesh file its mesh_origin (built, recipe, imported), its recipe as stored and its provided structures as counts (recipe_counts, lattice, layer stack, interface blocks, periodic pairs), equal to the file's own and the recipe file's on 4 cavity_2d builds, and list_meshes gives origin on .rcfdmesh rows; every other reply equal byte for byte to 965ae3b7's on 13 calls; 7 of 7 run mutations caught; two amendments (the key mesh_origin, the committed mutation's form).

> Gap of F-1089: ADR 1003's checks met in one run but after two amendments (inspect_mesh already had a key origin, so the file's origin is mesh_origin; the committed mutation did not compile in its first form); an unamended run of ADR 1003's checks as amended, on main, completes the item (rule 13). Whether list_meshes gives origin on every row is ADR 1003 question 1.
