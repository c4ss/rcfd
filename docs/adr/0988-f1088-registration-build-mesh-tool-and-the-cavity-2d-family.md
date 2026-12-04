# ADR 0988: F-1088 registration: build_mesh, a project tool that runs a named mesh-build family, and its first family cavity_2d

Status: **REGISTERED 2026-12-04, written before any code of F-1088 and before any run of its checks.** Before this text
nothing of F-1088 was written in the repository and nothing was compiled or run: the files under "What was read" were
read. Results go in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1088-build-mesh-tool.md` ([the brief](briefs/f1088-build-mesh-tool.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1088-build-mesh-tool`, at the
brief's commit d2bcbae8. Scratch folder `E:/projects/cfd/w49i-work/f1088-build-mesh-tool-scratch`. Roadmap item F-1088
(deps F-272, F-273, F-275, F-1027, F-1087), scoped by
[ADR 0942](0942-retiring-the-mesh-generator-enumeration-build-tools-feature-toggles-and-region-roles-plan.md) (key
`mesh-build-tools`, its A2 and A3, the equivalence checks E1 to E3). It extends the recipe format of
[ADR 0946](0946-f1027-registration-mesh-recipes-and-define-region.md) (F-1027) and writes the native mesh file of
[ADR 0944](0944-f1087-registration-native-mesh-file-in-the-f015-container.md) (F-1087).

Size (agent): done; 0; 0; 2; 220000

## The item

The acceptance of F-1088, read from `docs/roadmap.json` by a script (equal to the brief's text):

> Every limit not stated here is registered in the ADR before the run. A project tool build_mesh {family, params, name} runs the build code of a named recipe family (the generator code of crates/rcfd-api/src/sim.rs and solid_case.rs called unchanged as a library function) and writes meshes/<name>.rcfdmesh and meshes/<name>.recipe.json (the recipe format of F-1027 with a first step of kind build: family, params with every default materialised and tagged default, the rcfd version) through the workspace write rule with one journal line; it never replaces a file; it returns the patches, zones and sets as import_mesh returns them and the provided structures; a call with verify = true rebuilds a file from its recorded recipe and reports whether the bytes are equal; an unknown family, an unknown parameter or an option the family refuses today is refused with a located diagnostic that lists the valid names and the message text the generator gives today, and nothing is written. The first family is cavity_2d, with E1 to E3 of ADR 0942 on the cavity cases of the inventory (the other families are their own items). The tools-list golden tools_list_project_f270.json gains only this tool; that golden edit is additive and waits for the maintainer's word at the merge. Defaults keep their bits: a case, mesh or call that does not use the new capability gives the bytes it gave before, and baseline_hashes.rs and the case and mesh hash tables pass unedited.

Clauses: **a1** a project tool `build_mesh` {`family`, `params`, `name`} runs the build code of a named family, the
generator code called unchanged as a library function; **a2** it writes `meshes/<name>.rcfdmesh` and
`meshes/<name>.recipe.json`, the recipe in F-1027's format with a first step of kind `build` (family, params with every
default materialised and tagged `default`, the rcfd version); **a3** through the workspace write rule with one journal line;
**a4** it never replaces a file; **a5** it returns the patches, zones and sets as `import_mesh` returns them, and the
provided structures; **a6** `verify = true` rebuilds a file from its recorded recipe and reports whether the bytes are
equal; **a7** an unknown family, an unknown parameter or an option the family refuses today is refused with a located
diagnostic that lists the valid names and the message text the generator gives today, and nothing is written; **a8** the
first family is `cavity_2d`, with E1 to E3 of ADR 0942 on the cavity cases of the inventory; **a9** the tools-list golden
`tools_list_project_f270.json` gains only this tool (additive, waiting for the maintainer's word at the merge); **a10**
defaults keep their bits: `baseline_hashes.rs` and the case and mesh hash tables pass unedited.

## What was read

AGENTS.md, the rules (version 6) and the brief, in full, before any other work; the roadmap entries of F-1088, F-1087,
F-1027, F-1023 and F-1024 (by a script); ADR 0942 in full; ADR 0946 in full (the registration form, its design D1 to D8,
its checks and its golden-edit commit, its addenda and the maintainer's answer of 2026-12-04); the head of ADR 0944. Code,
at d2bcbae8:

- `crates/rcfd-api/src/sim.rs` lines 420 to 500 (`check_mesh_options`: for `cavity_2d` it refuses `wall_layers > 0`,
  `grading != 1`, `periodic_x`, `periodic_y`, `periodic_z`, `core_fraction != 0.5`, `r_interface != 0`,
  `isotropic_interface` and `sector_angle != 0`, each with the text `mesh.generator = "cavity_2d" does not use <what>;
  remove it`), lines 680 to 830 and 990 to 1015 (`build_mesh`, `build_untransformed_mesh`: the file branch with its
  recipe and native-magic dispatch; the generator branch, where `cavity_2d` is `gen::cavity_2d_rect(nx, ny, lx, ly)`).
- `crates/rcfd-api/src/schema.rs` lines 55 to 150 (`mesh.source` default `generator`, `mesh.generator` default
  `cavity_2d`, `nx` and `ny` int 20 in 1 to 100000, `lx` and `ly` float 1.0 at least 1e-12);
  `crates/rcfd-api/src/case.rs` (the constructors `from_json`, `from_json_in`, `parse_toml`, `load`, by their lines 208
  to 310); `crates/rcfd-api/src/sim/adapt.rs` lines 100 to 125 and `crates/rcfd-api/src/init.rs` lines 39 and 65 to 95
  (the refusals of a mesh file by `[mesh.adapt]` and by the coarse pre-solve).
- `crates/rcfd-api/tests/baseline_hashes.rs` lines 1 to 175 (the five inline cavity cases, the hash: FNV-1a over the
  little-endian bytes of `f64::to_bits` of `ux`, `uy`, `p`, `T` and the face fluxes after `Simulation::run(60)`);
  `crates/rcfd-api/tests/case_hashes_w48u.rs` lines 1 to 262 (the inventory walk `case_files` and `doc_blocks`, the record
  line) and its record `tests/fixtures/case_hashes_6867e40.txt` (43 lines).
- `crates/rcfd-io/src/native_mesh.rs` (the public items by their lines: `Provided` with `recipe_counts`, `NativeMesh`,
  `to_bytes`, `from_bytes`, `write_file`, `read_file`, `has_magic`, and `mesh_differences` in full, lines 756 to 830:
  content hash, coordinate bits, topology, patch name, start, size, kind, partner and rotation, zones, face centres, face
  area vectors, cell centres, cell volumes, cell face lists); `crates/rcfd-mesh/src/mesh.rs` (the accessors at lines 620
  to 760).
- `crates/rcfd-workspace/Cargo.toml` (it has `rcfd-api`, `rcfd-io`, `rcfd-mesh`, `rcfd-project`; version from the
  workspace, 0.1.0 in the root `Cargo.toml`); `crates/rcfd-workspace/src/recipes.rs` lines 1 to 60 and 130 to 175
  (`define_region`); `crates/rcfd-workspace/src/meshes.rs` lines 184 to 200 (`patch_json`), 373 to 560 (`import_mesh`:
  its reply and its one journal line of kind `mesh_imported` by `journal::append`), 651 to 720 (`check_mesh_name`,
  `write_file` by `atomic::write_new`); `crates/rcfd-workspace/src/journal.rs` lines 1 to 30 and 185 to 205 (`append`);
  `crates/rcfd-workspace/src/lib.rs` (its module list).
- `crates/rcfd-mcp/src/project.rs` (the `inspect_mesh` and `define_region` descriptors at lines 334 to 356 and their
  answers at lines 667 to 673); the tests that hold the project tool list: `tool_list_f275.rs` lines 53 to 145
  (`PROJECT_TOOLS: [&str; 41]`, the count 62), `project_w48f.rs` lines 130 to 145 (`21 + 41`), `project_runs_w48f.rs`
  (the count 62 at lines 106 and 361), `project_list_f270.rs` (`ADDED: [&str; 21]`, the live-list block of
  `define_region` at lines 379 to 390), `golden_every_tool_f1001.rs` lines 1 to 30, `doc_counts_f1021.rs` (its assertions),
  and the head of `define_region_f1027.rs`; `docs/mcp-tools.md` (the counts 41 and 62 at lines 204 to 206 and the row of
  `define_region`).
- `docs/process/tolerances.md` (the rows), `scripts/process_report.py` (the registration checks of section r).

No published source is needed: the item moves an existing generator's output into a file and back and compares bits; no
algorithm is new. No vendor document is used.

Arithmetic beforehand. The cavity cases of the inventory, read in the files (not run): the five inline cases of
`baseline_hashes.rs` (20 x 20, `lx = ly = 1`); `crates/rcfd-project/tests/fixtures/legacy_runner_1248a76/cavity.toml`
(12 x 12); `example-projects/quick-start/cases/cavity-re100.toml` and `cavity-re400.toml` (32 x 32);
`cases/cavity/adapt_re100.toml` (24 x 24, with `[mesh.adapt]`); the TOML blocks of `docs/tutorials/cavity.md` and
`docs/tutorials/desktop-assistant.md` (32 x 32) and `docs/tutorials/quick-start-cli.md` (16 x 16 and 8 x 8); 7
occurrences of `generator = "cavity_2d"` in 5 files of `docs/`, plus blocks that leave `mesh.generator` at its default
`cavity_2d` (the record has two such 400-cell blocks, of `docs/case-schema.md` and `docs/studies.md`, with one mesh hash).
Every one of them is square (`nx = ny`, `lx = ly`), so a swap of the two directions would not show in E1 on the inventory;
C2 and C4 therefore use the non-square call `nx = 8`, `ny = 5`, `lx = 2.0` (40 cells; `ly` left at its default 1.0).

## Design

Nothing that does not name `build_mesh` takes a new line of code. No file of `rcfd-api`, `rcfd-io`, `rcfd-mesh` or
`rcfd-runner` is edited; the generator is reached through the public `rcfd_api::sim::build_mesh`.

- **D1, the family table** (new module `crates/rcfd-workspace/src/build.rs`, one `pub mod build;` line in
  `crates/rcfd-workspace/src/lib.rs`). A family is a name, its parameter names and the generator it drives. F-1088 has one:
  `cavity_2d`, parameters `nx`, `ny`, `lx`, `ly` (the four keys `gen::cavity_2d_rect` reads in `build_untransformed_mesh`),
  generator `cavity_2d`. The other generators are their own items (F-1090 to F-1098) and are not families here.
- **D2, the build** (a1). `build::build_family(family, params)` checks the family and the parameter names (D5), then makes
  the case value `{"mesh": {"source": "generator", "generator": <generator>, <params as given>}}`, reads it with
  `rcfd_api::case::Case::from_json` (the schema's own type and range checks, with their messages) and builds it with
  `rcfd_api::sim::build_mesh` (the case has no `[mesh.transform]`, so the mesh is the generator's, unchanged). The
  materialised parameters are read back from the case (`get` of `mesh.<p>`): each is `{"value": v, "default": b}` with
  `b` true exactly when the key was not in `params`. The provided structures (ADR 0944's `Provided`) are
  `recipe_counts` {`nx`, `ny`} and nothing else (no lattice, layer stack or interface blocks for this family).
- **D3, the recipe** (a2). `meshes/<name>.recipe.json`, `serde_json::to_string_pretty` with a final newline:
  `{"form": 1, "steps": [{"kind": "build", "family": "cavity_2d", "params": {<p>: {"value", "default"}}, "rcfd_version":
  <the workspace package version, env CARGO_PKG_VERSION of rcfd-workspace>}]}`. The step `build` is the first and, for
  F-1088, the only step; the recipe has no `source` (the mesh is built, not read). `rcfd_io::recipe` is not edited, so a
  case whose `mesh.file` names a build recipe is refused there with its located message; a case names the
  `.rcfdmesh` file (ADR 0942's answer Q2 (a): the file is materialised). The same JSON value is stored as the `recipe` of
  the native file.
- **D4, the mesh file** (a2). `meshes/<name>.rcfdmesh` is `rcfd_io::native_mesh::to_bytes` of a `NativeMesh` with the
  mesh, no node sets, no solid mesh, D2's `Provided` and D3's recipe.
- **D5, refusals** (a7). Error 1003 (validation) with `data.diagnostics` [{`path`, `message`}], `path` a JSON pointer into
  the call's arguments, nothing written and no journal line:
  - `/family`: a family not in D1's table; the message lists the valid families (`cavity_2d`) and, where the name is one
    of `case_schema()`'s generators, says it is not yet a build family;
  - `/params/<key>`: a key not among the family's parameters; the message lists the valid names (`lx`, `ly`, `nx`, `ny`)
    and, where today's generator path refuses that key with that value (the diagnostics at `mesh.<key>` of
    `rcfd_api::sim::build_mesh` of the legacy case `{"mesh": {"generator": <generator>, <key>: <value>}}`, read as D2
    reads its case), appends each such message verbatim after `today's generator says: `, so `grading = 2` gives
    `mesh.generator = "cavity_2d" does not use grading; remove it`;
  - `/params/<p>`: a parameter of the family whose value the case reader or the generator refuses (the diagnostic at
    `mesh.<p>`, its message verbatim; for example `nx = 0` out of the schema's range);
  - `/name`: a name refused by `meshes::check_mesh_name` (called with no extension), or one that ends in `.rcfdmesh` or
    `.recipe.json`.
  Arguments other than `family`, `params`, `name`, `verify` and `reason` are refused by the descriptor's
  `additionalProperties: false` (-32602), as for every tool.
- **D6, the write** (a3, a4). Both targets are checked first: if `meshes/<name>.rcfdmesh` or `meshes/<name>.recipe.json`
  exists, or `meshes/` holds a name differing only in letter case from either, the call is refused with 1004 and nothing is
  written. The mesh file is written with `rcfd_project::atomic::write_new` (which fails on an existing file), then the
  recipe likewise; if the second write fails the first file is removed again. Then one journal line by
  `crate::journal::append` of kind `mesh_built` with `who` `build_mesh`, the origin's actor and reason, and the fields
  `path`, `recipe`, `family`, `files` [{`path`, `bytes`, `hash`}] (hashes by `rcfd_project::records::hash_bytes`),
  `cells`, `faces`, `patches`: the same rule as `import_mesh`'s new file and its one line.
- **D7, the reply** (a5): `path`, `recipe`, `family`, `params` (D2's materialised form), `files` [{`path`, `bytes`,
  `hash`, `written`: true}], `cells`, `faces`, `internal_faces`, `points`, `patches_total`, `patches` [{`name`, `faces`,
  `kind`}] (the shape of `import_mesh`'s `patch_json`, written again in `build.rs` because that function is private),
  `zones_total`, `zones` [{`name`, `kind` `cell` or `face`, `size`}], `sets_total`, `sets` [{`name`, `kind` `node`,
  `size`}] (the mesh's node sets; none for `cavity_2d`), `bounds` {`min`, `max`}, `content_hash` (16 hex digits),
  `provided` {`recipe_counts`, `lattice`, `layer_stack`, `interface_blocks`} (the last three `null` here), and `mesh_file`
  `../meshes/<name>.rcfdmesh` (the value a case under `cases/` names). Lists are cut to the 36 000-byte budget as
  `import_mesh` cuts them.
- **D8, verify** (a6). `{name, verify: true}` (with `family` and `params` absent; given, they are refused with 1003 at
  `/family` or `/params`, saying that verify reads them from the recipe) reads
  `meshes/<name>.recipe.json`, checks it is a build recipe of D3's form (else 1003 at the recipe's pointer), runs D2 with
  the recorded values (every parameter, as recorded), makes D4's bytes with the recorded recipe value, and compares them
  with the bytes of `meshes/<name>.rcfdmesh`. Reply: `equal` (bool), `bytes_file`, `bytes_rebuilt`, `hash_file`,
  `hash_rebuilt`, `first_difference` (the byte offset or `null`), `rcfd_version_recorded`, `rcfd_version_now`. A missing
  file is 1004. It writes nothing and appends no journal line.
- **D9, the descriptor** (a9; `crates/rcfd-mcp/src/project.rs`): `build_mesh`, access `write_files`, right after
  `define_region`; required `["name"]`; properties `family` (string), `params` (object), `name` (string), `verify`
  (boolean), `reason` (string); `additionalProperties` false; answered in `ProjectTools::call` by
  `self.ws.build_mesh(args)` as `define_region` is (not one of the workspace's `COMMANDS`). `docs/mcp-tools.md` gains a
  row for `build_mesh` after `define_region`'s and its counts 41 and 62 become 42 and 63.

## Checks

The test file `crates/rcfd-mcp/tests/build_mesh_f1088.rs` (header `ADR 0988`, `F-1088`) makes fresh project folders with
`rcfd_project::Project::create` and calls the tool through `rcfd_mcp::McpServer` in project mode, as
`define_region_f1027.rs` does. Each test prints its numbers and `met` or `MISSED` per row before its one assertion. "The
project's bytes" is the map of every file of the project folder to its bytes, journal included. "The legacy mesh" of a
setting is `rcfd_api::sim::build_mesh` of the case text with `[mesh] generator = "cavity_2d"` and those keys, built in the
test, independently of `build.rs`. The call P is `{"family": "cavity_2d", "params": {"nx": 8, "ny": 5, "lx": 2.0},
"name": "p"}`.

**The inventory of E1 to E3** (a8). The test walks the same files as `case_hashes_w48u.rs` (its rule written again: the
`.toml` and `.json` files of `cases/`, of `example-projects/quick-start` and `example-projects/wind-tunnel` under `cases/`
and `meshes/`, of every `crates/*/tests/fixtures/`, skipping folders `runs`, `target` and `reference`, and every fenced
`toml` block of `docs/**/*.md`), adds the five inline cavity texts of `baseline_hashes.rs` (written again in the test from
lines 16 to 20 of that file, which is read and not edited), and keeps each that parses with `mesh.source` `generator`,
`mesh.generator` `cavity_2d` and `nx * ny` at most 400 000 (the cap of `case_hashes_w48u.rs`). For each kept case K: B is
`build_mesh` called with `params` {`nx`, `ny`, `lx`, `ly`} = K's resolved values, in one project, names `k0`, `k1`, ...;
G is the legacy mesh of K (`rcfd_api::sim::build_mesh(&K)` less any `[mesh.transform]`: K is built with the table removed).
K_file is K with `mesh.source = "file"`, `mesh.file` = the absolute path of B's `.rcfdmesh`, and `generator`, `nx`, `ny`,
`lx`, `ly` removed from `[mesh]`; every other key kept. The E3 set is the kept cases with `nx * ny <= 4096` for which
`Simulation::new(&K)` succeeds; a K_file refused by `Simulation::new` with a diagnostic at `mesh.source` whose message
starts `a mesh file is not available with [mesh.adapt]`, or at `initial.method` naming `an imported mesh (mesh.source =
"file") has none`, is listed as out of scope (F-1095, F-1099: features that need a provided lattice or recipe counts) and
is not a miss; any other refusal is a miss.

| Id | Clause | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| C1 | a1, a3 | call P: the reply is a result (no error); after it the project's bytes differ from before in exactly three files, `meshes/p.rcfdmesh` and `meshes/p.recipe.json` (new) and `.rcfd/edits.jsonl` (one line more); that line has `kind` `mesh_built`, `who` `build_mesh`, `path` and `recipe` the two paths and `files` with each file's byte count and `hash_bytes` (`c1_one_call_writes_two_files_and_one_journal_line`) | 3 files, 1 line, fields as stated | the acceptance (a1, a3); the write rule (ADR 0173 D6) | as stated | 1 | code verification |
| C2 | a2 | the recipe of P parsed: `form` 1; one step; `kind` `build`; `family` `cavity_2d`; `params` has exactly the keys `lx`, `ly`, `nx`, `ny` with `nx` {8, false}, `ny` {5, false}, `lx` {2.0, false}, `ly` {1.0, true}; `rcfd_version` equals `CARGO_PKG_VERSION`; `native_mesh::read_file` of `p.rcfdmesh` has `recipe` equal to the file's JSON value, `provided.recipe_counts` {`nx`: 8, `ny`: 5} and no other provided structure (`c2_the_recipe_materialises_and_tags_defaults`) | every item as stated | the acceptance (a2) | as stated | 1 | code verification |
| C3 | a4 | after P, each refused with 1004 and the project's bytes unchanged: (a) P again; (b) P with name `P` (letter case); (c) a call named `q` after a file `meshes/q.recipe.json` was placed by hand; (d) one named `r` after `meshes/r.rcfdmesh` was placed by hand (`c3_never_replaces_a_file`) | 4 of 4 refused, 0 bytes changed | the acceptance (a4) | 4 of 4 | 1 | code verification |
| C4 | a5, a1 | the reply of P against the legacy mesh of `nx = 8`, `ny = 5`, `lx = 2.0`: `patches` equals [{`name`, `faces`, `kind` as `{:?}`}] of its patches in order, `zones` and `sets` equal its cell and face zones and node sets in that shape (both empty lists for this mesh), `cells`, `faces`, `internal_faces`, `points` and `content_hash` equal its own; `provided.recipe_counts` {8, 5}, the other three `null`; `mesh_file` `../meshes/p.rcfdmesh` (`c4_the_reply_lists_regions_as_import_mesh_does`) | every item equal | the acceptance (a5); the tolerance table, row "Bit-identity of default output" (exact) | equal | 1 | code verification |
| C5 | a6 | (a) `{name: "p", verify: true}`: `equal` true, `hash_file` = `hash_rebuilt`, the project's bytes unchanged (no journal line); (b) in a second project after P, the recipe's `nx.value` changed to 9 by hand: `equal` false; (c) in a third, the last byte of `p.rcfdmesh` changed by hand (XOR 1): `equal` false with `first_difference` the offset of that byte; (d) verify on a name with no files: 1004, nothing written (`c5_verify_rebuilds_and_compares_bytes`) | 4 of 4 as stated | the acceptance (a6) | 4 of 4 | 1 | code verification |
| C6 | a7 | each refused with 1003, `data.diagnostics[0].path` as stated, the message as stated and the project's bytes unchanged: (a) family `box_2d` at `/family`, naming `cavity_2d`; (b) family `nope` at `/family`, naming `cavity_2d`; (c) param `nz` = 3 at `/params/nz`, naming `lx`, `ly`, `nx`, `ny`; (d) `grading` = 2.0 at `/params/grading`, containing the message the legacy case with `grading = 2.0` gets at `mesh.grading` (taken in the test from `rcfd_api::sim::build_mesh`) and the four names; (e) `wall_layers` = 3 likewise at `/params/wall_layers`; (f) `nx` = 0 at `/params/nx`, containing the message the legacy case with `nx = 0` gets at `mesh.nx` from `Case::parse_toml`; (g) `nx` = "a" likewise; (h) name `a/b` at `/name`; (i) with `verify` true and `family` given, at `/family` (`c6_refusals_are_located_and_write_nothing`) | 9 of 9 refused as stated, 0 bytes changed | the acceptance (a7) | 9 of 9 | 1 | code verification |
| C7 | a8 (E1) | for every case K of the inventory: `native_mesh::read_file` of B's file gives a mesh M with `mesh_differences(M, G)` empty (content hash, coordinate bits, topology, each patch's kind, start, size, partner and rotation, zones, cell face lists); and `rcfd_api::sim::build_mesh(&K_file)` has G's content hash (`c7_e1_built_file_equals_the_generator_mesh`) | 0 differences in every K; at least the 9 cases named under "Arithmetic beforehand" (5 inline, `cavity.toml`, `cavity-re100.toml`, `cavity-re400.toml`, `adapt_re100.toml`) among the K | the acceptance (a8, E1 of ADR 0942: bits); the tolerance table, row "Bit-identity of default output" | 0 | 1 | unchanged default output |
| C8 | a8 (E2) | for every K: face centres, face area vectors, cell centres and cell volumes of M and G, compared value by value as `f64` bits by the test's own loop (not by `mesh_differences`) (`c8_e2_derived_geometry_bit_for_bit`) | 0 differing values in every K | the acceptance (a8, E2 of ADR 0942); the tolerance table, row "Bit-identity of default output" | 0 | 1 | unchanged default output |
| C9 | a8 (E3) | for every K of the E3 set: `Simulation::run(60)` of K and of K_file give equal (steps, hash), the hash of `baseline_hashes.rs` written again; for the five inline cases the K_file pair also equals the value registered in `baseline_hashes.rs` (simple `(60, 07e7461c36893384)`, simplec `(60, 58d5c4fd29432b05)`, piso and pimple `(30, 2a042a42594c418b)`, coupled `(59, 123b5330dae3f36a)` on Windows only, printed elsewhere); the out-of-scope list printed and expected to hold `adapt_re100.toml` (`c9_e3_runs_on_the_built_file_give_the_generator_bits`) | every pair equal, 0 other refusals; 4 of 4 registered values (5 of 5 on Windows) | the acceptance (a8, E3 of ADR 0942); `baseline_hashes.rs` lines 104 to 117 | equal | 1 | unchanged default output |
| C10 | a9 | the project tool list: `build_mesh` listed once, right after `define_region`, `_meta.rcfd/access` `write_files`, `readOnlyHint` false, `destructiveHint` false, required `["name"]`, `additionalProperties` false; the list less `build_mesh` has the names of the golden `tools_list_project_f270.json` of d2bcbae8 that the live list held before, in their order (`c10_the_tool_list_gains_build_mesh`) | as stated | the acceptance (a9) | as stated | 1 | code verification |
| G1 | a9 | after the golden-edit commit (below): `project_list_f270`, `tool_list_f275`, `project_w48f`, `project_runs_w48f`, `golden_every_tool_f1001`, `doc_counts_f1021`, `inspect_mesh_list_f1023` | 0 failed | rule 3 (the class of additive golden edits); the acceptance (a9) | 0 failed | 1 | unchanged default output |
| DE | a10 | unedited and passing on the code commit: `rcfd-workspace` and `rcfd-mcp` `--lib`; `rcfd-mcp` `define_region_f1027`, `inspect_mesh_f1023`, `mesh_setup_f272`, `default_f1`; `rcfd-api` `native_mesh_f1087`, `case_hashes_w48u`, `w48v_case_hashes` | 0 failed | rule 3; the acceptance (a10) | 0 failed | 1 | unchanged default output |
| B1 | a10 | `cargo test -p rcfd-api --release --test baseline_hashes` | pass, file unedited | rule 3; the acceptance (a10) | pass | 1 | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case. Every limit is exact, so every margin
is 1. C7 to C9 are timed by the test's print; the estimate for the whole file is under one minute in release (the largest
E3 meshes are 32 x 32, 60 iterations each).

**The registered run**, each command once, in the worktree with `CARGO_TARGET_DIR` the scratch folder's `target` and
`CARGO_BUILD_JOBS=8`, after `cargo build --release -p rcfd-cli -p rcfd-runner -p rcfd-mcp`:

1. on the code commit: `cargo test -p rcfd-mcp --release --test build_mesh_f1088 -- --test-threads=1 --nocapture`
   (C1 to C10);
2. on the code commit: `cargo test --release --lib -p rcfd-workspace -p rcfd-mcp`;
   `cargo test -p rcfd-mcp --release --test define_region_f1027 --test inspect_mesh_f1023 --test mesh_setup_f272 --test
   default_f1`; `cargo test -p rcfd-api --release --test native_mesh_f1087 --test case_hashes_w48u --test
   w48v_case_hashes` (DE);
3. `cargo test -p rcfd-api --release --test baseline_hashes` (B1);
4. on the golden-edit commit: `cargo test -p rcfd-mcp --release --test project_list_f270 --test tool_list_f275 --test
   project_w48f --test project_runs_w48f --test golden_every_tool_f1001 --test doc_counts_f1021 --test
   inspect_mesh_list_f1023` (G1).

Beside these, by rule 7: before the registered run `python scripts/fmt_check.py rcfd-workspace rcfd-mcp` and
`cargo clippy -p rcfd-workspace -p rcfd-mcp --all-targets -- -D warnings`; after it `cargo test -p rcfd-cli --release
--test docs_site`, `python scripts/roadmap_proposals.py check --start 1143 docs/roadmap/proposals/0988-F-1088.json` and
`python scripts/process_report.py --check`. Each is made once.

**Defaults (rule 3).** No schema, CLI help, case hash table, golden or `baseline_hashes.rs` is touched by the code commit,
and no shared solver file is edited. The only existing source files edited are `crates/rcfd-workspace/src/lib.rs` (one
module line) and `crates/rcfd-mcp/src/project.rs` (one descriptor and one answer), and `docs/mcp-tools.md`.

**The golden-edit commit (a9), and the edits of existing tests it needs.** Adding a tool to the project list breaks the
tests that hold the list by number or by name. The edit, made only after the maintainer's word: the golden
`crates/rcfd-mcp/tests/golden/tools_list_project_f270.json` gains the `build_mesh` entry after `define_region`'s; in
`project_list_f270.rs`, `ADDED` gains `build_mesh` after `define_region` (21 to 22 entries) and a block takes `build_mesh`
off the live list as the block of `define_region` does; in `tool_list_f275.rs`, `PROJECT_TOOLS` gains `build_mesh` (41 to
42) and the count 62 becomes 63 with its message; in `project_w48f.rs`, `21 + 41` becomes `21 + 42`; in
`project_runs_w48f.rs`, the count 62 becomes 63 in its two places; `doc_counts_f1021.mutation.patch` gets the new counts
of `docs/mcp-tools.md` in its context lines (the same mutation). The golden edit is of the additive class of rule 3; the
other six are edits of existing tests, which rule 2 does not allow an agent to make and which the lead cannot approve. See
open question 1: the work stops after this registration until the maintainer's word.

## Negative controls and mutations (rule 16)

C3, C5 (b) to (d) and C6 are the negative controls. Planned mutations, each run once on a `git archive` copy of the code
commit in the scratch folder with `--target-dir target/mutation`, `git diff --stat` checked before each. Each changes a
line of `build.rs` that the named test reaches: every call of C1 to C6 goes through `Workspace::build_mesh`, which calls
the changed function on that path (named in the third column).

| Id | Mutation | Reached by | Expected to be caught by |
|---|---|---|---|
| MU1 | every materialised parameter tagged `default: false` | C2's call P, through D2's materialisation | C2 |
| MU2 | the mesh file written by `std::fs::write` (replacing) and the existence check of D6 removed | C3 (a), the second call P | C3 |
| MU3 | the refusal of a key not among the family's parameters removed (the key passed into the case and ignored by the generator) | C6 (c), the call with `nz` | C6 |
| MU4 | today's generator message not appended to the unknown-parameter refusal | C6 (d), (e) | C6 |
| MU5 | verify reports `equal` true without comparing | C5 (b), (c) | C5 |
| MU6 | D2 passes `ny` as `nx` and `nx` as `ny` into the case | C4's call P (8 by 5) | C4, C2 (`recipe_counts`) |
| MU7 | the journal line of D6 not appended | C1 | C1 |
| MU8 | the native file written without the recipe (`recipe: None`) | C2's read-back of P | C2, C5 (a) |

MU3 is committed as `crates/rcfd-mcp/tests/build_mesh_f1088.mutation.patch`, first line
`# expect-fail: cargo test --release -p rcfd-mcp --target-dir target/mutation --test build_mesh_f1088 c6_refusals_are_located_and_write_nothing`.

## Decision rule

Done for F-1088 if every clause holds in its registered run with no amendment (C1 to C10, G1, DE and B1 all met), the
defaults are bit-identical (DE, B1, C7 to C9) and each mutation MU1 to MU8 is caught by a registered check; partial
otherwise. A mutation that does not compile, or a run not made, is not a run and makes the item partial. The merge of the
golden edit waits for the maintainer's word; that wait does not change the verdict, but G1 cannot run before the edits of
existing tests that open question 1 asks for, so without them the item is partial.

## Not covered

The other generators and the solid box and fan blade (F-1090 to F-1098). A case whose `mesh.file` names a build recipe
(D3: refused by today's reader; open question 2). `define_region` steps after a `build` step. `inspect_mesh` listing the
recipe and the provided structures (F-1089). Adaptation and the coarse pre-solve on a built file (F-1095, F-1099). The
legacy translator (F-1102). The Studio.

## Open questions for the maintainer

1. **The edits of existing tests that a new project tool needs.** Listing `build_mesh` breaks `tool_list_f275.rs` (count
   62 and `PROJECT_TOOLS`), `project_w48f.rs` (`21 + 41`), `project_runs_w48f.rs` (count 62, twice),
   `project_list_f270.rs` (`ADDED` and the live-list block) and `doc_counts_f1021.mutation.patch` (its context lines).
   (a) The maintainer approves these edits as listed under "The golden-edit commit", as the answer of 2026-12-04 approved
   the same edits for `define_region` (ADR 0946); the work then resumes under this registration with no amendment
   (recommended: the edits only add one name and raise counts by one); (b) a separate item first replaces the literal
   counts and lists of these tests by values read from the golden, so later tools need only the additive golden edit;
   F-1088 waits for it; (c) F-1088 waits for F-1026 and F-1024, which edit the same tests, and the lead merges the three
   edits at once. Not taken: rule 2 has no exception and the lead's brief note says to stop and report.
2. **A case naming a build recipe.** (a) Leave it: a case names the materialised `.rcfdmesh` (ADR 0942 Q2 (a)), and the
   reader of `rcfd_io::recipe` is extended for `build` steps by a later item that needs it (recommended: no shared file
   is edited here); (b) extend `rcfd_io::recipe` here so `mesh.file` may name a build recipe, rebuilt at each run. (b)
   changes the scope of the item, so it is listed and not taken (rule 6).

## Addendum 1: stopped after the registration (2026-12-04)

The work stops here, as the lead's note to the brief says for any work that needs a change to an existing test (rule 2
has no exception). Listing `build_mesh` in the project tool list needs the edits of six existing test files and one
committed mutation patch named under "The golden-edit commit" (open question 1). No code, no test and no mutation patch of
F-1088 was written; nothing registered was run. Checks made: `cargo test -p rcfd-cli --release --test docs_site` on the
registration before its commit (2 passed). The registration stands unamended; on the maintainer's answer (a) to question
1 the work resumes under it.

Size (actual, to this point): stopped; 0; 0; 2; about 150000.

Decision by the registered rule: none yet; nothing was run, so F-1088 stays todo.

## For the lead: roadmap entries

> Status: todo.

> Note: ADR 0988, 2026-12-04, registered and stopped before the code: build_mesh {family, params, name} with the cavity_2d family, its recipe with a build step, verify, located refusals and E1 to E3 on the cavity cases are registered with 10 checks and 8 mutations; listing the tool needs edits of six existing tests that hold the project tool list by count or name, which wait for the maintainer's word (question 1).

## Answers of the maintainer (2026-12-04), written by the lead

Question 1: option (a), approved, the maintainer's answer of 2026-12-04 ("1 yes, 2 yes"): the edits of the existing tests that hold the project tool list (`tool_list_f275.rs`, `project_list_f270.rs`, `project_w48f.rs`, `project_runs_w48f.rs`) and the context lines of `doc_counts_f1021.mutation.patch`, by exactly this tool's entry and the counts it moves, made against main as it stands; F-1088 and F-1026 each add their own entry, and the lead combines the counts at the merge. Also approved: a follow-up item that makes those tests read the list and its counts from the golden, so a new tool needs only the golden entry. The work resumes under this registration with no amendment. Other questions: as the agent took them or recommended, on the maintainer's standing instruction of 2026-11-26.

## Amendment 1: corrected set-ups of C7, C9 and C10 (2026-12-04)

Written after step 1 of the registered run (C1 to C10 once, at the code commit 1ab0ceda2) and before any corrected run.
Step 1 gave C1 to C6 and C8 met, and C7, C9 and C10 failed. The three failures are defects of the tests' set-up, not
measurements of the item; each is diagnosed here from the step's output, and no limit is changed (rule 2).

1. **C7 and C9: K_file is refused when it is read.** The registration placed the refusal of a mesh file by `[mesh.adapt]`
   at `Simulation::new` (C9's out-of-scope rule). It is made earlier: `Case::from_json_in` of K_file already refuses it
   ("a mesh file is not available with [mesh.adapt] ...", at `mesh.source`), and the test's helper `with_mesh` panicked on
   it. `cases/cavity/adapt_re100.toml` is the first case of the inventory, so neither test measured any case: C7 printed
   no row and C9 none. C8, which builds the same inventory and does not read K_file, measured all 18 cases with 0
   differing values. Correction: K_file is a result; a K_file refused at its read or at `Simulation::new` with one of the
   two out-of-scope messages of C9 is listed as out of scope, in C7 for the part "`build_mesh(&K_file)` has G's content
   hash" and in C9 for the run; any other refusal is a miss. The E1 file comparison of C7 (`mesh_differences(M, G)`)
   applies to every case, out of scope or not. The limits stand: 0 differences in every K and the 9 named cases among
   the K (C7); every pair equal, 0 other refusals and the registered values (C9).
2. **C10: the comparison with the golden.** The registered text compares the list less `build_mesh` with "the names of
   the golden that the live list held before". The test compared with every name of the golden, 78, but the project
   golden also holds the 16 session tools that project mode leaves out (`rcfd_mcp::SESSION_ONLY`; `doc_counts_f1021.rs`
   C2 states that rule), so the sets could not be equal. Correction: the golden's names less `SESSION_ONLY` and less
   `build_mesh`, as a set equal to the live names less `build_mesh`, with the golden's entries before and after
   `export_view`, restricted to those names, each in the live order. The other items of C10 measured met in step 1
   (listed once, at 43, after `define_region`, the class and the schema) and are kept unchanged.

The tests `c7_e1_built_file_equals_the_generator_mesh`, `c9_e3_runs_on_the_built_file_give_the_generator_bits` and
`c10_the_tool_list_gains_build_mesh` stay in the file as ignored records. The corrected tests, in the same file, are
`c7b_e1_built_file_equals_the_generator_mesh`, `c9b_e3_runs_on_the_built_file_give_the_generator_bits` and
`c10b_the_tool_list_gains_build_mesh`, each run once, after the commit of this amendment, by
`cargo test -p rcfd-mcp --release --test build_mesh_f1088 <name> -- --exact --test-threads=1 --nocapture`. Mutations
that C7 or C10 was registered to catch are caught, if at all, by the corrected tests. With an amendment the decision
rule gives partial.

## Addendum 2: results to the second stop (2026-12-04)

The maintainer's answer to question 1 was taken: the approved edits of the tests that hold the project tool list were
committed alone (7bd1d74df) after the merge of `origin/main` (4ac22637b), then the code (1ab0ceda2) and the committed
mutation MU3 (569f7ae95). Before the run: `python scripts/fmt_check.py rcfd-workspace rcfd-mcp` clean and
`cargo clippy -p rcfd-workspace -p rcfd-mcp --all-targets -- -D warnings` with no warning. Steps 1 to 3 of the registered
run were made once each, at 1ab0ceda2.

| Id | Limit | Measured | Met |
|---|---|---|---|
| C1 | 3 files, 1 line, fields as stated | `edits.jsonl`, `p.rcfdmesh`, `p.recipe.json` changed; one line `mesh_built`, `build_mesh`, both paths, 12250 and 461 bytes with their hashes | met |
| C2 | every item as stated | form 1, one `build` step of `cavity_2d`; `nx` {8, false}, `ny` {5, false}, `lx` {2.0, false}, `ly` {1.0, true}; `rcfd_version` 0.1.0; the native recipe equal, `recipe_counts` {nx 8, ny 5}, no other structure | met |
| C3 | 4 of 4 refused, 0 bytes changed | (a) to (d) 1004, no file changed | met |
| C4 | every item equal | 3 patches (lid 8, walls 18, frontAndBack 80), no zone or set, 40 cells, 173 faces, 67 internal, 108 points, content hash ca8aae63ade09e09 equal; provided and `mesh_file` as stated | met |
| C5 | 4 of 4 | (a) equal, no file changed; (b) equal false; (c) equal false at byte 12249, the changed byte; (d) 1004 | met |
| C6 | 9 of 9, 0 bytes changed | (a) to (i) 1003 at the stated pointers with the valid names and today's texts (grading, boundary-layer inflation, the range of `nx`, the type of `nx`), no file changed | met |
| C7 | 0 differences, 9 named cases | not measured: the set-up panicked at the first case (amendment 1) | missed (set-up) |
| C8 | 0 differing values | 18 cases, 0 differing values | met |
| C9 | every pair equal | not measured: the same set-up defect (amendment 1) | missed (set-up) |
| C10 | as stated | listed once at 43 after `define_region`, class and schema as stated; the comparison with the golden failed by its set-up (amendment 1) | missed (set-up) |
| DE | 0 failed | `--lib` rcfd-workspace 28, rcfd-mcp 18 (1 ignored) passed; `default_f1` 2 passed; `define_region_f1027` 8 passed, 1 failed (`c9_the_tool_list_gains_define_region`); `inspect_mesh_f1023` and `mesh_setup_f272` not run (cargo stopped at the failed test file); `native_mesh_f1087` 8, `case_hashes_w48u` 1 passed, `w48v_case_hashes` 0 (1 ignored, as on main) | missed |
| B1 | pass, file unedited | 3 passed, 1 ignored as on main | met |

**The second stop.** `define_region_f1027.rs`, an existing test, holds the neighbours of `define_region` in the live list:
its C9 requires `runner_config` right after `define_region`, and its rest check requires `inspect_mesh` between
`list_meshes` and `runner_config` in the list less `define_region`. D9 places `build_mesh` right after `define_region`,
so both items of that C9 fail ("before build_mesh: MISSED"). The test was not among the edits the maintainer approved,
and the lead's instruction is to stop when any other existing test needs a change. Amendment 1 is committed; its
corrected runs, the mutations MU1, MU2 and MU4 to MU8, the golden edit and G1 were not made.

Size (actual, to this point): partial; 1 (amendment 1); 0; 3; about 260000.

Decision by the registered rule: **partial** (C7, C9, C10 and DE missed in the registered run; an amendment; mutations
not run).

## Open questions for the maintainer

3. **`define_region_f1027.rs` C9 and the place of `build_mesh`.** (a) Approve the edit of that test's C9 by this tool's
   entry: `runner_config` or `build_mesh` after `define_region`, and the rest less `build_mesh` too (recommended: the
   place after `define_region` keeps the mesh tools together, and the edit only names the new neighbour); (b) amend D9 to
   place `build_mesh` elsewhere (after `runner_config` or last), which avoids this test but needs an amendment and
   changes the approved edits of `tool_list_f275.rs` and `project_list_f270.rs`; (c) wait for the follow-up the
   maintainer approved on 2026-12-04 that makes the list tests read the golden, and run this item after it. Whether
   `inspect_mesh_f1023.rs` or `mesh_setup_f272.rs` also hold the list was not measured (not run); under (a) they are
   run first.

## For the lead: roadmap entries

> Status: partial.

> Note: ADR 0988, 2026-12-04, partial: build_mesh {family, params, name} builds the cavity_2d family through the generator unchanged into meshes/<name>.rcfdmesh and a build recipe with materialised, tagged defaults, never replaces a file, refuses unknown families and parameters at a JSON pointer with the generator's own text and verifies by rebuilding bytes (C1 to C6 and E2 met on 18 cavity cases); E1, E3 and the tool-list check need amendment 1's corrected runs, and the existing define_region_f1027 C9 fails on the new neighbour and waits for the maintainer's word.

> Gap: amendment 1's corrected runs of C7 (E1), C9 (E3) and C10, the mutations, the golden edit and G1 wait for the maintainer's word on the edit of define_region_f1027.rs C9 (question 3).

## Amendment 2: the place of build_mesh in the tool list (2026-12-04)

The lead's answer to question 3, on the maintainer's standing instruction of 2026-11-26: option (b), the place is a
design choice and no further existing test is edited; `define_region_f1027.rs` is not edited. Written before any code of
this amendment and before the corrected runs of amendment 1.

**Which tests hold a neighbour, read before choosing.** Every test file of `crates/rcfd-mcp/tests`,
`crates/rcfd-workspace/tests` and `crates/rcfd-cli/tests` was searched for index neighbours (`[at - 1]`, `[at + 1]`,
`[i - 1]`, `[i + 1]`, `[k - 1]`, `[k + 1]`), `last()` on a tool list and contiguous runs; the test files that request
`tools/list` or call `tool_list()` were searched for counts. The pairs of the live project list that a test holds:
`list_meshes` then `inspect_mesh` (`inspect_mesh_f1023.rs` lines 808 and 864, `inspect_mesh_list_f1023.rs` line 44);
`inspect_mesh` then `define_region` then `runner_config`, and in the list less `define_region` `list_meshes`,
`inspect_mesh`, `runner_config` (`define_region_f1027.rs` lines 761 and 773); `refine_case_mesh`, `list_sites`,
`start_run`; `set_runner_config`, `case_facts`, `refine_case_mesh`; `render_field`, `derive_picture`;
`read_project_file`, `hash_project_file`; `write_note`, `new_case` and the four mesh tools contiguous after it
(`check_case_mesh`, `preview_mesh`, `import_mesh`, `list_meshes`), and `list_meshes`, `runner_config`,
`set_runner_config` (`project_list_f270.rs`, each after its own blocks have taken the later tools out of the list); and
`show_view`, `read_view`, `export_view` last. The count tests are the ones the approved edits cover; `default_f1.rs`
holds the default list, which project tools do not enter.

**The place chosen: right after `import_mesh`**, before `list_meshes`. No test holds the neighbour after `import_mesh`:
the only run that holds it, the four mesh tools of `project_list_f270.rs`, is checked after that file's block has taken
`build_mesh` out, and that block is the approved edit of this tool's entry. The tool that writes a built mesh then stands
beside the tool that writes an imported one.

What moves, each by this tool's entry only: the descriptor in `crates/rcfd-mcp/src/project.rs` (after `import_mesh`'s);
in `tool_list_f275.rs` the entry `build_mesh` of `PROJECT_TOOLS` (after `import_mesh`; length 42 and the count 63
unchanged); in `project_list_f270.rs` the entry of `ADDED` (after `import_mesh`; length 22 unchanged) and the block's
neighbour assertion (`import_mesh` in place of `define_region`); the row of `docs/mcp-tools.md` (after `import_mesh`'s);
and the golden entry of the golden-edit commit (after `import_mesh`'s, so that `golden_every_tool_f1001.rs` finds the
entries after `export_view` in the live order). The approved counts are unchanged.

C10's place item becomes "right after `import_mesh`" (in `c10b`, amendment 1); D9 is read with this place. Everything
else of the registration and of amendment 1 stands.

## Addendum 3: results after amendment 2 (2026-12-04)

Everything not run before was run once each, after amendment 2 (054b77a99) and its code (6325df0d1). The steps of
addendum 2 (C1 to C6, C8 and B1 at 1ab0ceda2) were not made again: amendment 2 moves the tool's place in the list
and changes no line of `build.rs`. `python scripts/fmt_check.py rcfd-workspace rcfd-mcp` clean and `cargo clippy -p
rcfd-workspace -p rcfd-mcp --all-targets -- -D warnings` with 0 warnings at 6325df0d1 and again at the head.

| Id | Limit | Measured | Met |
|---|---|---|---|
| C7b (E1) | 0 differences in every K; the 9 named cases among the K | 18 cases, the 9 named among them; the file comparison 0 differences in all 18; the K_file hash equal in 16 of the 17 in scope and different in one, the `docs/case-schema.md` block 46e761937bab06b8 (9fc84ec17fad179d against f706d550c5b4ea25); `adapt_re100.toml` out of scope at the K_file read | missed |
| C9b (E3) | every pair equal, 0 other refusals; the registered values | 11 runs compared, 0 differ, 0 other refusals; 5 of 5 registered values of `baseline_hashes.rs` reproduced on the built file (Windows); out of scope `adapt_re100.toml`; 6 docs blocks not in the E3 set (the generator case does not start) | met |
| C10b | as stated | 63 tools, `build_mesh` once at 40 after `import_mesh`, `write_files`, the hints false, required `["name"]`, `additionalProperties` false; the 62 others are the golden's names less `SESSION_ONLY`, in its order | met |
| G1 | 0 failed | after the golden-edit commit 59f10badc: `doc_counts_f1021` 4, `golden_every_tool_f1001` 1, `inspect_mesh_list_f1023` 1, `project_list_f270` 1, `project_runs_w48f` 3, `project_w48f` 10, `tool_list_f275` 8 passed | met |
| DE | 0 failed | at 6325df0d1, with `--no-fail-fast`: `--lib` rcfd-mcp 18 (1 ignored), rcfd-workspace 28; `default_f1` 2, `define_region_f1027` 9, `inspect_mesh_f1023` 9 (4 ignored records), `mesh_setup_f272` 2, `case_hashes_w48u` 1, `native_mesh_f1087` 8 passed, `w48v_case_hashes` 1 ignored as on main | met |

**The miss of C7b, diagnosed.** The block 46e761937bab06b8 of `docs/case-schema.md` is a fragment with `[mesh.transform]`
(`rotate_z_deg = -4.0` about `[0.25, 0, 0]`) and the mesh keys at their defaults (the 20 x 20 cavity). C7's definition
builds G with the table removed while K_file keeps it, so the K_file mesh is the rotated mesh and its hash differs; the
built file itself equals G with 0 differences, and C8 found 0 differing derived values on the same case. This is a defect
of the check's definition, not of `build_mesh`. The test is kept as `c7b_e1_built_file_equals_the_generator_mesh_known_miss`
(ignored, the limit intact, a343f8f6f).

**Mutations**, each run once on a `git archive` copy of 59f10badc in the scratch folder with `--target-dir
target/mutation`, the whole test file run for each (MU3 by its committed patch's command, the C6 test only); each
compiled, each changed line was reached by the tests named, and the copy was deleted:

| Id | Caught by |
|---|---|
| MU1 | C2 (`ly` tagged `default` false) |
| MU2 | C3 ((a) and (d): files written or removed) |
| MU3 | C6 ((c) written, (d) and (e) at `/params`), by `cargo test --release -p rcfd-mcp --target-dir target/mutation --test build_mesh_f1088 c6_refusals_are_located_and_write_nothing` |
| MU4 | C6 ((d) and (e) without today's message) |
| MU5 | C5 ((b) and (c) equal true) |
| MU6 | C2, C4 (lid 5 faces), C5, C6 ((f) and (g) at `/params/ny`) |
| MU7 | C1 (no journal line) |
| MU8 | C2 (no recipe in the file); C5 (a) did not catch it, as verify writes the same recipe-less bytes |

8 of 8 caught by a registered check.

**Other checks** after this addendum: `cargo test -p rcfd-cli --release --test docs_site`,
`python scripts/roadmap_proposals.py check --start 1143 docs/roadmap/proposals/0988-F-1088.json` and
`python scripts/process_report.py --check`; their results are in the report to the lead. `git apply --check` of
`doc_counts_f1021.mutation.patch` and of `build_mesh_f1088.mutation.patch` at the head: both apply.

**Not run**: `npm test` of `apps/studio-web` (not touched; not allowed). Noted for the lead: `apps/studio-web/capabilities/inventory.json`
lists the MCP tools of `tools/list` and holds neither `define_region` nor `build_mesh`; its spec compares the committed
inventory with what the engine reports, so it may need the lead's update.

**For a re-run (rule 13).** Run C1 to C6, C7b, C8, C9b, C10b, G1, DE and B1 unamended from the start, with C7b's
definition corrected before the run so that G and K_file agree on `[mesh.transform]` (G built with the case's table, or
K_file without it); the place right after `import_mesh`; the inventory walk as in `build_mesh_f1088.rs` (18 cases at
59f10badc: 5 inline, 3 case files, 10 docs blocks, of which `adapt_re100.toml` is out of scope for the K_file parts and 6
docs blocks do not start on the generator path); the mutation table above with MU8's catcher C2.

Size (actual): partial; 2 (amendments 1 and 2); 0; 3; about 330000.

Decision by the registered rule: **partial**. Two amendments; C7, C9 and C10 missed in the registered run by their
set-ups and C7b missed after amendment 1 by its definition; DE missed in the registered run (the neighbour of
`define_region`), met after amendment 2; every mutation caught.

## For the lead: roadmap entries (after addendum 3)

> Status: partial.

> Note: ADR 0988, 2026-12-04, partial: build_mesh {family, params, name} builds the cavity_2d family through today's generator into meshes/<name>.rcfdmesh with a build recipe of materialised, tagged defaults, never replaces a file, refuses at a JSON pointer with the valid names and the generator's own text, and verifies by rebuilding bytes; the built file equals the generator's mesh with 0 differences on 18 cavity cases and runs on it give the generator's bits on 11, the five registered baseline hashes included; two amendments (set-ups, the list place after import_mesh), C7b missed on one docs block with a mesh transform; 8 of 8 mutations caught; the additive golden edit waits for the maintainer.

> Gap: a re-run of ADR 0988's checks unamended (rule 13), with C7b's comparison taking the case's mesh transform on both sides; the Studio capabilities inventory lacks define_region and build_mesh.

## Answers of the maintainer (2026-12-04), written by the lead

Question 2 (a recipe as mesh.file): option (a), cases name the built .rcfdmesh file and a recipe in mesh.file is a later item, on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always). Question 3 (define_region_f1027's C9): option (b), the tool placed where no existing test fixes its neighbour, on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always). Merged at c76d55dfe; F-1088 recorded partial; the unamended run of the corrected checks is ADR 0994 (rule 13).
