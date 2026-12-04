# ADR 0990: F-1024 registration: import_mesh takes an optional length_unit and writes a region-inventory sidecar with warnings

Status: **REGISTERED 2026-12-04, written before any code of F-1024 and before any run of its checks.** Before this text
nothing of F-1024 was written in the repository and nothing was compiled or run: the files under "What was read" were
read. Results go in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1024-import-mesh-units.md` ([the brief](briefs/f1024-import-mesh-units.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1024-import-mesh-units`, at the
brief's commit d2bcbae8 (equal to `origin/main` when this was written). Scratch folder
`E:/projects/cfd/w49i-work/f1024-import-mesh-units-scratch`. Roadmap item F-1024 (deps F-272, F-1023), scoped by
[ADR 0932](0932-scoping-proposal-named-mesh-regions-and-region-setup-from-the-mcp-server.md) (key
`import-mesh-length-unit-and-warnings`; its open decision 3 answered (a) on 2026-11-30: the unit is reported `unknown`
until set and `mesh.scale` keeps its meaning).

Size (agent): done; 0; 0; 2; 260000

## The item

The acceptance of F-1024, read from `docs/roadmap.json` by a script (equal to the brief's text):

> import_mesh takes an optional length_unit (m, cm, mm, in or unknown; default unknown) and writes beside the mesh meshes/<name>.import.json with the unit, the source hash, the inventory of inspect_mesh and warnings; a warning is given for a Gmsh file without physical groups, a MSH2 file whose elements carry no physical tag, every element the reader dropped (counted), a region name used in two dimensions and each entity_<dim>_<tag> fallback name, each checked on a sample that raises it; the existing result fields keep their values for the same call and the new fields are additive; mesh.scale keeps its meaning and nothing writes it from the unit; a mesh without a sidecar behaves as before. The change of import_mesh's input schema in the tools-list golden is additive and needs the maintainer's approval. Every limit not stated here is registered in the ADR before the run; every new key is optional, a case without it keeps its bits and its case hash, and generator meshes give identical results.

Clauses: **a1** `import_mesh` takes an optional `length_unit`, one of `m`, `cm`, `mm`, `in`, `unknown`, default `unknown`;
**a2** it writes beside the mesh `meshes/<name>.import.json` with the unit, the source hash, the inventory of
`inspect_mesh` and the warnings; **a3** a warning is given for (w1) a Gmsh file without physical groups, (w2) a MSH2 file
whose elements carry no physical tag, (w3) every element the reader dropped, counted, (w4) a region name used in two
dimensions and (w5) each `entity_<dim>_<tag>` fallback name, each checked on a sample that raises it; **a4** the existing
result fields keep their values for the same call and the new fields are additive; **a5** `mesh.scale` keeps its meaning
and nothing writes it from the unit; a mesh without a sidecar behaves as before; **a6** the change of `import_mesh`'s input
schema in the tools-list golden is additive (it needs the maintainer's approval); **a7** every new key is optional, a case
without it keeps its bits and its case hash, and generator meshes give identical results.

## What was read

AGENTS.md, the rules (version 6) and the brief, in full; the roadmap entries of F-1024, F-1023 and F-1027 (by a script);
ADR 0932 in full; [ADR 0946](0946-f1027-registration-mesh-recipes-and-define-region.md) in full (the registration form,
its check table and how it placed its additive golden edit); the briefs of F-1088, F-1026 and F-1039 (their lists of owned
files: F-1039 owns the mixed surface and volume path of the Gmsh reader, so `crates/rcfd-io/src/gmsh.rs` is not edited
here). Code, at d2bcbae8:

- `crates/rcfd-workspace/src/meshes.rs` lines 1 to 60 and 170 to 821 (`import_mesh`, `read_exodus`, `list_meshes`,
  `write_file`, `write_folder`, `mesh_entries`, `cut_to`, `patch_json`); `crates/rcfd-workspace/src/inventory.rs` lines 1
  to 10, 95 to 330, 470 to 514 and 740 to 970 (`Tags`, `exodus_tags`, `file_tags`, `tag_of`, `inventory`, `page`,
  `inspect_mesh`, `inspect_path`); `crates/rcfd-workspace/src/lib.rs` lines 55 to 120 and 264 to 290 (error codes,
  `TEXT_BUDGET` 36 000 against the 40 000 of a whole MCP result, `COMMANDS`, `call`);
  `crates/rcfd-workspace/src/journal.rs` (head and `append`); `crates/rcfd-workspace/Cargo.toml`; the workspace
  `Cargo.toml` (`serde_json` with `float_roundtrip`).
- `crates/rcfd-io/src/gmsh.rs` lines 1 to 730 (the reader: `Reader`, `nodes_per_type`, `classify`, `read_entities`,
  `read_nodes_v2`, `read_nodes_v4`, `read_elements_v2`, `read_elements_v4`, `group_names`, `assemble`);
  `crates/rcfd-io/src/lib.rs` lines 40 to 70 (`read_msh_with_notes` and the family rule); `crates/rcfd-io/src/common.rs`
  lines 195 to 270 (`build_mesh`); `crates/rcfd-mesh/src/mesh.rs` lines 734 to 754 (`add_cell_zone`, `add_face_zone`);
  `crates/rcfd-project/src/filehash.rs` head and `crates/rcfd-project/src/records.rs` (`hash_bytes`).
- `crates/rcfd-mcp/src/project.rs` lines 300 to 360 and 660 to 670 (the `import_mesh` descriptor);
  `crates/rcfd-mcp/src/lib.rs` lines 75 to 82 and 600 to 660 (`obj`, `validate_args`: `enum` and
  `additionalProperties` are enforced before a call).
- Tests: `crates/rcfd-workspace/tests/mesh_f272.rs` lines 1 to 430 and 700 to 800, `journal_f273.rs` lines 160 to 245,
  `feed_replay_f275.rs` lines 80 to 140, `exodus_import_f1036.rs` and `calculix_import_f1037.rs` (the `import_mesh`
  calls); `crates/rcfd-mcp/tests/mesh_setup_f272.rs` lines 40 to 192, `project_list_f270.rs` (head, lines 80 to 130 and
  520 to 585), `inspect_mesh_list_f1023.rs` lines 1 to 60, `tests/common/mod.rs` lines 40 to 112; the list of test files
  that include `golden/tools_list_project_f270.json` (`doc_counts_f1021`, `golden_every_tool_f1001`,
  `inspect_mesh_f1023`, `inspect_mesh_list_f1023`, `project_list_f270`, `solid_tools_f405`).
- Data: `crates/rcfd-io/tests/data/` (listing); the `$PhysicalNames` of `hex_v2.2_ascii.msh` and `hex_v4.1_ascii.msh`; an
  element census, by a script, of `hex_v2.2_ascii.msh` (96 quads, 64 hexahedra, all tagged), `tet_v2.2_ascii.msh` (576
  triangles, 1139 tetrahedra, all tagged) and `prism_v2.2_ascii.msh` (224 triangles, 84 quads, 336 prisms, all tagged), so
  none of the twelve samples holds a line or a point element; `region_roles/cad_export.msh` (MSH 2.2 ASCII, no
  `$PhysicalNames`, 336 elements, each with two tags of which the physical is 0: 256 quads in elementary surfaces 1 to 8,
  112 hexahedra in volumes 1 and 2) and its `truth.json`; `region_roles/rotor_stator_360/boundary` and `cellZones` (six
  named patches, zones `rotor` and `stator`, no name shared).
- `docs/process/tolerances.md` (the rows), `docs/mcp-tools.md` (the `import_mesh` row), `docs/mesh-import.md` (headings).

No published source is needed. The warnings are counts over the file's elements and the mesh's region names. The layout of
the MSH 2.2 and 4.1 element and entity sections that the census of D3 parses is the one the repository's reader parses,
read at `crates/rcfd-io/src/gmsh.rs` lines 245 to 566 (which cites the Gmsh reference manual, chapter 10); no new source is
used and no vendor document. Arithmetic beforehand (the expected warnings of C3, from the census above and the samples
written in the test, D7): `cad_export.msh` has 336 elements, none in a physical group, no line or point; its mesh has two
cell groups (`entity_3_1`, `entity_3_2`, kept because there are two) and eight patches `entity_2_1` to `entity_2_8`, so ten
fallback names.

## Design

All code is in the workspace crate and the `import_mesh` descriptor; no reader, no solver file and no case key is
touched. Nothing a call without `length_unit` used to return changes value.

- **D1, the argument.** `length_unit`, optional, one of `m`, `cm`, `mm`, `in`, `unknown` (exact, lower case); absent or
  `null` means `unknown`. Any other value is refused with `PARAMS` (-32602) before anything is read or written. The unit
  is recorded only; nothing converts coordinates or writes `mesh.scale` (ADR 0932 answer Q3 (a)).
- **D2, the sidecar** `meshes/<name>.import.json`, where `<name>` is the mesh's name in `meshes/` (a file keeps its
  extension: `meshes/a.msh` has `meshes/a.msh.import.json`; an OpenFOAM folder `meshes/foam` has
  `meshes/foam.import.json`). Content, by `serde_json::to_string_pretty` with a final newline (keys sorted, no time
  stamp, so the same call gives the same bytes): `form` 1; `mesh` (the mesh's project path); `length_unit`; `source` (the
  source's project path); `source_hash` (`rcfd_project::filehash::hash_path` of the source as given: a file's `fnv64:` of
  its bytes, a folder's of its sorted lines); `format`; `files` [{`path`, `bytes`, `hash`}] (the result's files without
  `written`); `inventory`; `warnings` (D4); `notes` (the reader's notes, as in the result).
  `inventory` is `rcfd_workspace::inventory::inventory` of the mesh read, about `inspect_mesh`'s default axis `[0, 0, 1]`
  and origin `[0, 0, 0]`, with the tags `inspect_mesh` uses for the same file (`file_tags` of the bytes for Gmsh and
  Fluent, `exodus_tags` of the reader's report for Exodus II, none for CalculiX and OpenFOAM): the mesh-wide object with
  `axis`, `origin`, `regions_total` and `regions` (every region, unpaged; the sidecar is a file and has no budget).
- **D3, the census** (new module `crates/rcfd-workspace/src/import_report.rs`, one `pub mod` line in `lib.rs`). For a file
  of format `gmsh`, a second pass over the bytes reads `$MeshFormat`, `$PhysicalNames`, `$Entities` (4.1) and `$Elements`
  in the layout of the reader (2.2 and 4.1, ASCII and binary; other sections are skipped to their end marker) and counts:
  elements by type; elements in no physical group (2.2: no tag or a first tag of 0; 4.1: an entity with no physical tag);
  the `$PhysicalNames` entries as (dimension, name). An element is dropped when its type is neither a cell (types 4, 5, 6,
  7, 11, 12, 13, 14, 17, 18, 19) nor a surface (2, 3, 9, 10, 16) in the reader's `classify`: lines (1, 8) and points (15).
  If the census fails on a file the reader read, the warnings hold one `census_failed` entry with the error, and the
  import goes on.
- **D4, the warnings**, each an object with `code`, `message` and the fields named, in this order:
  - w1 `no_physical_groups` {`elements`}: a Gmsh file of which no element is in a physical group;
  - w2 `msh2_untagged_elements` {`elements`, `of`}: a MSH 2.x file with at least one element in no physical group (the count
    and the file's total);
  - w3 `dropped_elements` {`elements`, `by_type` [{`type`, `elements`}] ascending by type}: a Gmsh file with at least one
    dropped element;
  - w4 `name_in_two_dimensions` {`name`, `dimensions`} per name, sorted by name: a name held in two or more dimensions,
    the dimensions taken from the mesh (cell zones 3; patches and face zones 2; node sets 0) and, for a Gmsh file, from
    its `$PhysicalNames`;
  - w5 `fallback_name` {`name`, `region`, `dimension`, `tag`} per region of a Gmsh file whose name is `entity_<d>_<t>`
    (digits): patches, then cell zones, then face zones, each in the mesh's order (`region` `patch`, `cell_zone` or
    `face_zone`).
  Other formats get w4 only (their readers' notes stay in `notes`; open question 1).
- **D5, the write rule.** After the existing reading and name checks: when the mesh target does not exist yet, a sidecar
  target that exists with other bytes, or is a folder, is refused with 1004 and nothing is written. The mesh is written as
  before; only when it was written (`copied` true) is the sidecar written, by the same `write_file` (never replacing;
  the same bytes already there count as written false). A call whose mesh was already there with the same bytes writes
  nothing, the sidecar included (open question 2). The one `mesh_imported` journal line of a writing call gains the fields
  `length_unit` and `sidecar` {`path`, `hash`}; no line is added.
- **D6, the result.** The object of d2bcbae8 is built and cut exactly as before (its sixteen keys `source`, `path`,
  `copied`, `format`, `files`, `cells`, `faces`, `internal_faces`, `points`, `patches_total`, `patches`, `zones_total`,
  `zones`, `bounds`, `notes`, `mesh_file`). Then five keys are added: `length_unit`, `sidecar` (the sidecar's project path
  when the file exists after the call, else `null`), `sidecar_written`, `warnings_total` and `warnings` (cut from the end
  while the text is over `TEXT_BUDGET`). The old keys are never cut further for the new ones, so in the one case where
  the old object was already within the size of the new scalars of the budget the whole may pass 36 000 bytes by at most
  those scalars (under 300 bytes, inside the 40 000 of a whole MCP result).
- **D7, `list_meshes`.** A file whose name ends in `.import.json` is not listed as a mesh (it cannot be one). Nothing else
  of `list_meshes` changes; a project without such a file lists as before.
- **D8, the descriptor** (`crates/rcfd-mcp/src/project.rs`): `import_mesh`'s `inputSchema.properties` gains
  `length_unit` {`type` `string`, `enum` [`m`, `cm`, `mm`, `in`, `unknown`], `description`}. The tool's description, its
  other properties, `required` and annotations are unchanged.

## Checks

The workspace checks are in `crates/rcfd-workspace/tests/import_units_f1024.rs` (header `ADR 0990`, `F-1024`), the MCP
check in `crates/rcfd-mcp/tests/import_mesh_units_f1024.rs`. Each test prints its numbers and `met` or `MISSED` per row
before its one assertion. Projects are made fresh with `rcfd_project::Project::create`; files are copied in from
`crates/rcfd-io/tests/data/`. Two samples are written by the test:

- **S-v4**: MSH 4.1 ASCII, the unit cube as one hexahedron (type 5, volume entity 1) and its six quads (type 3, surface
  entities 1 to 6), no `$PhysicalNames` and no physical tag on any entity. Census: 7 elements, none in a group.
- **S-dims**: MSH 2.2 ASCII, the same cube; `$PhysicalNames` (3, 1, `fluid`), (2, 2, `fluid`), (2, 3, `walls`),
  (1, 4, `edges`); the hexahedron in physical 1; one quad in physical 2, four in physical 3, one in physical 0 of
  elementary 9; two lines (type 1) in physical 4; three points (type 15) in physical 0 of elementary 7. Census: 12
  elements, 4 in no group (the quad and the three points), 5 dropped (2 of type 1, 3 of type 15).

| Id | Clause | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| C1 | a1 | `hex_v4.1_ascii.msh` imported five times under five names with `length_unit` `m`, `cm`, `mm`, `in`, `unknown`: the result's and the sidecar's `length_unit` equal the one given; once without the argument: `unknown` in both; refused with -32602 for `km`, `M`, the empty text and the number 1, each with the project's files and journal unchanged (`c1_length_unit_values_and_default`) | 5 of 5 recorded; default `unknown`; 4 of 4 refused, 0 files changed | the acceptance (a1) | as stated | 1 | code verification |
| C2 | a2 | sidecars of `cad_export.msh` (`mm`), the folder `rotor_stator_360` (no unit), `hex_v2.2_bin.msh` (`m`), `exodus_cantilever_hex8.exo` and `calculix_cantilever_hex8.inp` (`cm`): each at `meshes/<name>.import.json` with `form` 1, `mesh`, `source`, `format` as the result's, `source_hash` equal to `filehash::hash_path` of the source, `files` equal to the result's without `written`, `notes` and `warnings` equal to the result's; `inventory` without `regions`, `axis`, `origin` and `regions_total` equal to `inspect_mesh` of the mesh's path without its paging keys, and `regions` equal to the pages of `inspect_mesh` joined, with `regions_total` their count (`c2_sidecar_holds_unit_hash_inventory_and_warnings`) | 5 of 5 sidecars equal as stated | the acceptance (a2); the tolerance table, row "Bit-identity of default output" (exact) | 5 of 5 | 1 | code verification |
| C3 | a3 | the warnings of the result, as (code and its fields), equal the list fixed here: `cad_export.msh` w1 (336), w2 (336 of 336), w5 for `entity_2_1` to `entity_2_8` and `entity_3_1`, `entity_3_2` (10), nothing else; S-v4 w1 (7), w5 for `entity_2_1` to `entity_2_6` (6), nothing else; S-dims w2 (4 of 12), w3 (5: type 1 two, type 15 three), w4 `fluid` in dimensions 2 and 3, w5 for `entity_2_9` (1), nothing else (`c3_each_warning_on_a_sample_that_raises_it`) | 3 of 3 samples exactly as listed | the acceptance (a3, "each checked on a sample that raises it") | 3 of 3 | 1 | code verification |
| C4 | a3 | negative control: the twelve Gmsh samples (tetrahedra, hexahedra, prisms; 2.2 and 4.1; ASCII and binary) and the OpenFOAM folder `rotor_stator_360` give `warnings` [] and `warnings_total` 0 (`c4_named_samples_raise_no_warning`) | 13 of 13 with no warning | the acceptance (a3: a warning only where its cause is) | 13 of 13 | 1 | code verification |
| C5 | a3 | the census against the reader: for the twelve samples, `cad_export.msh`, S-v4 and S-dims, the census's cell elements equal `n_cells` of `rcfd_io::read_msh_file`, and its total equals the element count of the file's `$Elements` header; each binary sample's census equals its ASCII twin's (by type, in no group, names) (`c5_census_agrees_with_the_reader`) | 15 of 15 equal; 6 of 6 twins equal | the acceptance (a3, "counted"); the tolerance table, row "Same discrete problem by two routes" (exact for counts) | as stated | 1 | code verification |
| C6 | a4 | for the twelve samples, `cad_export.msh`, `rotor_stator_360` and S-dims, each imported in a fresh project without `length_unit` and in another with `mm`: the result's keys are the sixteen of D6 and the five new ones; its `cells`, `faces`, `internal_faces`, `points`, `patches`, `zones`, `format`, `path`, `mesh_file`, `copied` and `files[*].hash` equal the reader's values and the file's hash, and `notes` the reader's notes; the sixteen old keys of the `mm` call equal those of the call without (`c6_existing_fields_keep_their_values`) | 15 of 15 for each part | the acceptance (a4) | 15 of 15 | 1 | unchanged default output |
| C7 | a5, a7 | project P with `cad_export.msh` imported with `mm` and twin project Q with the same file copied into `meshes/` by the test (no sidecar), each with `cases/c.toml` (`mesh.source = "file"`, `mesh.file = "../meshes/cad_export.msh"`) and `cases/s.toml` (the same with `mesh.scale = 0.001`): after the import the bytes of every file of P outside `meshes/` and `.rcfd/` are unchanged; `content_hash` of `rcfd_api::sim::build_mesh` of each case is equal in P and Q, `c`'s points equal the reader's bit for bit; `check_case_mesh` and `inspect_mesh` of each case are equal in P and Q; after the sidecar is deleted from P, the two hashes are unchanged (`c7_scale_untouched_and_meshes_without_sidecar_as_before`) | all equal | the acceptance (a5); the tolerance table, row "Bit-identity of default output" | all equal | 1 | unchanged default output |
| C8 | a2 | the write rule: (a) a writing import adds exactly one journal line, `mesh_imported`, holding `length_unit` and `sidecar` {`path`, `hash` equal to `hash_bytes` of the sidecar}; the same call again writes nothing (every file and the journal unchanged), answering `copied` false, `sidecar_written` false and the sidecar's path; (b) a file `meshes/x.msh.import.json` with other bytes placed before importing `x.msh` makes the import fail with 1004 and leaves every file and the journal unchanged; (c) after the imports of (a), `list_meshes` lists the meshes and no `.import.json` file, its `total` the number of meshes (`c8_write_rule_journal_and_list`) | 3 of 3 as stated | the acceptance (a2, "beside the mesh") and the write rule of `import_mesh` (ADR 0187 M5, ADR 0188 J5) | 3 of 3 | 1 | code verification |
| C9 | a6 | an in-process MCP server with the project tools: `import_mesh`'s `inputSchema.properties.length_unit` has `type` `string` and `enum` [`m`, `cm`, `mm`, `in`, `unknown`]; the descriptor without that property equals, as text, the golden's `import_mesh` entry without it, and `required` is [`path`]; a `tools/call` with `mm` succeeds and writes the sidecar; one with `km` is refused and writes nothing (`c9_import_mesh_schema_gains_length_unit_only`) | as stated | the acceptance (a6) | as stated | 1 | code verification |
| U1 | a4 | unit test in `import_report.rs`: an old result object of about 30 000 bytes with 2 000 warnings appended by D6's function: the old keys unchanged, the whole at most `TEXT_BUDGET`, `warnings` a prefix of the list, `warnings_total` 2 000 (`u1_warnings_cut_to_the_budget`) | as stated | `TEXT_BUDGET` (ADR 0135 F8) | as stated | 1 | code verification |
| G1 | a6 | after the separate golden-edit commit (below), the test files that hold the project golden pass: `project_list_f270`, `tool_list_f275`, `golden_every_tool_f1001`, `inspect_mesh_f1023`, `inspect_mesh_list_f1023`, `doc_counts_f1021`, `solid_tools_f405` | 0 failed | rule 3 (the class of additive golden edits); the acceptance (a6) | 0 failed | 1 | unchanged default output |
| DE | a4, a5, a7 | the existing tests unedited and passing on the code commit: `rcfd-workspace` and `rcfd-mcp` `--lib`; `rcfd-workspace` `mesh_f272`, `journal_f273`, `feed_replay_f275`, `exodus_import_f1036`, `calculix_import_f1037`; `rcfd-mcp` `mesh_setup_f272`, `define_region_f1027` | 0 failed | rule 3; the acceptance (a4, a5) | 0 failed | 1 | unchanged default output |
| B1 | a7 | `cargo test -p rcfd-api --release --test baseline_hashes` | pass | rule 3 | pass | 1 | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case. Every limit is exact, so the margins are
1. No case key, schema or case hash table is touched (a7: no case can hold a new key; the generators are not reached by
any changed line), so B1 is the bit-identity check of the solver's defaults.

**The registered run**, each command once, in the worktree with `CARGO_TARGET_DIR` the scratch folder's `target` and
`CARGO_BUILD_JOBS=8`, after `cargo build --release -p rcfd-mcp -p rcfd-cli -p rcfd-runner` (the binaries some named tests
start):

1. on the code commit: `cargo test -p rcfd-workspace --release --test import_units_f1024 -- --test-threads=1
   --nocapture` (C1 to C8) and `cargo test -p rcfd-mcp --release --test import_mesh_units_f1024 -- --nocapture` (C9);
2. on the code commit: `cargo test --release --lib -p rcfd-workspace -p rcfd-mcp` (U1 and the rest);
   `cargo test -p rcfd-workspace --release --test mesh_f272 --test journal_f273 --test feed_replay_f275 --test
   exodus_import_f1036 --test calculix_import_f1037`; `cargo test -p rcfd-mcp --release --test mesh_setup_f272 --test
   define_region_f1027` (DE);
3. `cargo test -p rcfd-api --release --test baseline_hashes` (B1);
4. on the golden-edit commit: `cargo test -p rcfd-mcp --release --test project_list_f270 --test tool_list_f275 --test
   golden_every_tool_f1001 --test inspect_mesh_f1023 --test inspect_mesh_list_f1023 --test doc_counts_f1021 --test
   solid_tools_f405` (G1).

The tests of step 4 compare the live list with the golden, so on the code commit, before the golden edit, they are
expected to fail on `import_mesh`'s new property alone; they are not run there.

Beside these, by rule 7: before the registered run `cargo fmt -p rcfd-workspace -p rcfd-mcp --check` and
`cargo clippy -p rcfd-workspace -p rcfd-mcp --all-targets -- -D warnings`; after it `cargo test -p rcfd-cli --release
--test docs_site`, `python scripts/roadmap_proposals.py check --start 1143 docs/roadmap/proposals/0990-F-1024.json` and
`python scripts/process_report.py --check`. Each is made once.

**Defaults (rule 3).** No schema golden, CLI help, case hash table, reader or solver file and not `baseline_hashes.rs` is
touched. The changed files are `crates/rcfd-workspace/src/meshes.rs` (`import_mesh`, `read_exodus`, `mesh_entries`),
`crates/rcfd-workspace/src/import_report.rs` (new), `crates/rcfd-workspace/src/lib.rs` (one module line),
`crates/rcfd-mcp/src/project.rs` (one property), the two new test files, the mutation patch, `docs/mcp-tools.md` (the
`import_mesh` row) and `docs/mesh-import.md` (a new section).

**The additive golden edit (a6), a separate commit after steps 1 to 3.** `crates/rcfd-mcp/tests/golden/tools_list_project_f270.json`:
the `import_mesh` entry's `inputSchema.properties` gains the `length_unit` object of D8, in the golden's key order;
nothing else of the file changes. No existing test file needs an edit for it: the tool count, order and required lists
are unchanged. It waits for the maintainer's word at the merge (rule 3, the brief).

## Negative controls and mutations (rule 16)

C1's refusals, C4, C8 (b) and C9's refusal are the negative controls. Planned mutations, each run once on a `git archive`
copy of the code commit in the scratch folder with `--target-dir target/mutation`, `git diff --stat` checked before each
and the mutated line shown to be reached (by the test that should catch it failing, or by a print where it passes):

| Id | Mutation | Expected to be caught by |
|---|---|---|
| MU1 | w1 is tested on the total of elements being 0 instead of the elements in a group being 0 | C3 |
| MU2 | the census counts a MSH 2.2 element as in no group only when it has no tag (a first tag of 0 counts as a group) | C3 |
| MU3 | type 15 (point) is not counted as dropped | C3 |
| MU4 | w4 asks for three dimensions | C3 |
| MU5 | w5 looks at patches only | C3 |
| MU6 | the default unit is `m` | C1 |
| MU7 | D5's check of an existing sidecar removed | C8 (b) |
| MU8 | D7's filter removed | C8 (c) |
| MU9 | the census reads the tags of a binary MSH 2.2 element as 8-byte sizes | C5 |
| MU10 | the sidecar's inventory taken about the axis `[1, 0, 0]` | C2 |
| MU11 | the result's `notes` gain the warnings' messages | C6 |

MU2 is committed as `crates/rcfd-workspace/tests/import_units_f1024.mutation.patch`, first line
`# expect-fail: cargo test --release --target-dir target/mutation -p rcfd-workspace --test import_units_f1024 c3_each_warning_on_a_sample_that_raises_it`.

## Decision rule

Done for F-1024 if every clause holds in its registered run with no amendment (C1 to C9, U1, G1, DE and B1 all met), the
defaults are bit-identical (DE, B1) and each mutation MU1 to MU11 is caught by a registered check; partial otherwise. A
mutation that does not compile, or a run not made for lack of disk space, is not a run and is reported as such; it makes
the item partial. The merge of the golden edit waits for the maintainer's word; that wait does not change the verdict.

## Not covered

Counted warnings for dropped elements of the Fluent, OpenFOAM, Exodus II and CalculiX readers (their notes are carried in
the sidecar; open question 1). A sidecar for a mesh imported before this item (open question 2). Reading the sidecar
anywhere: no case, check or run reads it; the plausibility rules that will (F-1033) are a later item. Conversion of
coordinates by the unit. Unnamed physical groups (`physical_<dim>_<tag>` names) are not warned about. The Studio.

## Open questions for the maintainer

1. **Dropped elements of the other readers.** (a) Warn for Gmsh files only, where the reader drops element types without a
   word, and keep the other readers' notes in `notes` (recommended; registered in D4: the Exodus II and CalculiX readers
   already refuse or note what they do not read); (b) give each reader a counted report and warn for every format. (b)
   changes reader files other agents own and widens the item, so it is listed and not taken (rule 6).
2. **Re-importing a mesh that is already there.** (a) Write nothing, the sidecar included, as the write rule of
   `import_mesh` does for the mesh (recommended; registered in D5); (b) write a missing sidecar for a mesh imported before
   this item, or replace one with another unit. (b) changes what an existing call writes, so it is listed and not taken.

The additive golden edit of D8 needs the maintainer's word at the merge (the brief); it is not a question of this ADR.

## Amendment 1 (2026-12-04): C2 and C7 corrected for a defective set-up

Written after the registered run of step 1 at 7ab3bd66 (the code commit; baecc5e4 adds only the mutation patch) and
before any corrected run. In that run C1, C3, C4, C5, C6, C8 and C9 were met. C2 and C7 did not reach their limits: both
panicked at the test helper `call` (`crates/rcfd-workspace/tests/import_units_f1024.rs`, `.expect("a workspace command")`)
when they asked for `inspect_mesh`. The cause is in the tests, not in the code under test: `Workspace::call` answers the
names of `rcfd_workspace::COMMANDS`, and `inspect_mesh` is not one of them; the MCP server answers it through the public
method `Workspace::inspect_mesh` (`crates/rcfd-mcp/src/project.rs` line 667, read before this item). Neither run decided
its check; both are recorded as missed (rule 2), and the item cannot be done by the registered rule ("with no
amendment").

Correction, with every limit, input and comparison of C2 and C7 unchanged: two new tests in the same file,
`amend1_c2_sidecar_holds_unit_hash_inventory_and_warnings` and
`amend1_c7_scale_untouched_and_meshes_without_sidecar_as_before`, the same bodies as C2 and C7 except that
`inspect_mesh` is asked through `Workspace::inspect_mesh(&args)`. The tests of the registered run stay in the file as
ignored records (`#[ignore]`, with this amendment named). The corrected run, made once:
`cargo test -p rcfd-workspace --release --test import_units_f1024 amend1_ -- --test-threads=1 --nocapture`.

The planned mutations are run on a copy of the commit that adds the corrected tests; MU10, expected to be caught by C2,
is counted as caught when the corrected C2 catches it.

## Amendment 2 (2026-12-04): the golden edit placed in the golden's key order, G1 run again

Written after the registered run of step 4 at 477b802d and before any corrected run. In that run `doc_counts_f1021` passed
(4) and `golden_every_tool_f1001` failed at its line 44, `assert_eq!(serde_json::to_string(&gold).unwrap(), GOLDEN)`:
the golden's text must be the serialisation of its own value, whose object keys are sorted, and the edit of 477b802d put
`length_unit` after `name` in `import_mesh`'s properties, where the sorted order puts it before `name`. Cargo stopped
at that failure, so `inspect_mesh_f1023`, `inspect_mesh_list_f1023`, `project_list_f270`, `solid_tools_f405` and
`tool_list_f275` were not run. G1 is recorded as missed in its registered run (rule 2), a defect of the golden edit (the
set-up), not of the code: the live descriptor is unchanged and C9 had compared it with the golden by value.

Correction: the same `length_unit` object moved before `name` in the golden's `import_mesh` entry, nothing else changed
(the file's value is unchanged, only its text). The corrected run, made once:
`cargo test -p rcfd-mcp --release --no-fail-fast --test project_list_f270 --test tool_list_f275 --test golden_every_tool_f1001 --test inspect_mesh_f1023 --test inspect_mesh_list_f1023 --test doc_counts_f1021 --test solid_tools_f405`.

## Addendum 1: results (2026-12-04)

Run at the code commit 7ab3bd66 (baecc5e4 adds the mutation patch only), the corrected tests of amendment 1 at b4505d3e
and the golden edit at 477b802d, corrected by amendment 2 at e7d88ec3. `CARGO_TARGET_DIR` the scratch target,
`CARGO_BUILD_JOBS=8`. Before the run: `cargo fmt -p rcfd-workspace -p rcfd-mcp --check` clean; a first `cargo clippy`
refused `cmp_owned` in the new MCP test (fixed before the code commit, no test had run); then `cargo clippy -p
rcfd-workspace -p rcfd-mcp --all-targets -- -D warnings` clean.

| Id | Limit | Measured | Met |
|---|---|---|---|
| C1 | 5 of 5, default `unknown`, 4 of 4 refused | 5 of 5 recorded in result and sidecar; default `unknown` in both; `km`, `M`, empty, 1 refused with -32602, no file changed | met |
| C2 | 5 of 5 sidecars | registered run: panicked before any limit (defective set-up, amendment 1), missed; corrected run: 5 of 5 (inventories of 10, 8, 4, 6 and 7 regions equal to `inspect_mesh`'s pages; `source_hash` equal to `filehash`) | missed, met after amendment 1 |
| C3 | 3 of 3 exactly | `cad_export.msh` w1 336, w2 336 of 336, 10 fallback names; S-v4 w1 7, 6 fallback names; S-dims w2 4 of 12, w3 5 (type 1 two, type 15 three), w4 `fluid` in 2 and 3, w5 `entity_2_9` | met |
| C4 | 13 of 13 | 13 of 13 with no warning | met |
| C5 | 15 of 15, 6 of 6 twins | 15 of 15 (cells and header totals equal), 6 of 6 twins | met |
| C6 | 15 of 15 each | keys 15, reader's values 15, same with `mm` 15 | met |
| C7 | all equal | registered run: panicked before any limit (amendment 1), missed; corrected run: files outside unchanged, `content_hash` 3b88f3ad949507b5 and 366d9bff03828925 equal in P and Q, points bit for bit, reads equal, hashes unchanged after deleting the sidecar | missed, met after amendment 1 |
| C8 | 3 of 3 | one `mesh_imported` line with `length_unit` and `sidecar`; the repeat wrote nothing; a stale sidecar refused with 1004, nothing written; `list_meshes` lists 1 mesh | met |
| C9 | as stated | `length_unit` string with the five values; the rest of the descriptor equal to the golden's; `required` [`path`]; `mm` call writes the sidecar; `km` refused with -32602, nothing written | met |
| U1 | as stated | old 29 920 bytes, whole 35 987, 129 of 2 000 warnings kept, old keys unchanged | met |
| G1 | 0 failed | registered run: `golden_every_tool_f1001` failed (key order of the golden edit, amendment 2), five files not run, missed; corrected run: `doc_counts_f1021` 4, `golden_every_tool_f1001` 1, `inspect_mesh_f1023` 9 (4 ignored), `inspect_mesh_list_f1023` 1, `project_list_f270` 1, `solid_tools_f405` 5 (2 ignored), `tool_list_f275` 8 passed | missed, met after amendment 2 |
| DE | 0 failed | `--lib`: rcfd-mcp 18 (1 ignored), rcfd-workspace 28; `mesh_f272` 7, `journal_f273` 9, `feed_replay_f275` 1, `exodus_import_f1036` 1, `calculix_import_f1037` 1, `mesh_setup_f272` 2, `define_region_f1027` 9 passed | met |
| B1 | pass | 3 passed, 1 ignored as on main | met |

Mutations, each run once on a `git archive` copy of b4505d3e with `--target-dir target/mutation`; each compiled, and a
diff against the unmutated file showed only the mutated lines (the `--stat` the script printed compared a copy written
with other line ends and is not a count of the change):

| Id | Caught by |
|---|---|
| MU1 | C3 (`cad_export.msh`, S-v4) |
| MU2 | C3 (`cad_export.msh`, S-dims) |
| MU3 | C3 (S-dims) |
| MU4 | C3 (S-dims) |
| MU5 | C3 (`cad_export.msh`) |
| MU6 | C1 (default `m`) |
| MU7 | C8 (b) and (c) |
| MU8 | C8 (c) |
| MU9 | C5 (the three binary 2.2 samples and their twins) |
| MU10 | C2 as corrected (5 of 5 inventories differ) |
| MU11 | C6 (`cad_export.msh`, S-dims) |

Deviations: the two amendments; the workspace `--lib` tests were run a second time only to show the U1 line and the
summary that a filter of the first run's output had cut (both passed); a `source_hash` that `filehash` cannot make (over
its caps) is written as null so that such an import goes on as before, a case no check reaches. Not run: nothing
registered was left out. Size (actual): partial; 0; 0; 2; about 300000.

Decision by the registered rule: **partial**. Every clause holds in a run, the defaults are bit-identical (DE, B1) and 11
of 11 mutations were caught, but C2, C7 and G1 were met only after amendments 1 and 2, and the rule asks for no
amendment. The additive golden edit waits for the maintainer's word at the merge.

## Open questions for the maintainer

The two of the registration stand, each left open with its recommendation: question 1 (a), counted dropped-element
warnings for Gmsh files only; question 2 (a), a re-import that finds the mesh already there writes nothing.

## For the lead: roadmap entries

> Status: partial.

> Note: ADR 0990, 2026-12-04, partial: import_mesh takes an optional length_unit (m, cm, mm, in, unknown; default unknown) and writes with the mesh meshes/<name>.import.json holding the unit, the source hash, inspect_mesh's inventory and the warnings (no physical groups, untagged MSH2 elements, dropped elements counted, a name in two dimensions, entity fallback names), each raised on a sample and absent on 13 named meshes; old result fields unchanged, mesh.scale untouched; C2, C7 and G1 met only after amendments for defects of their set-up.

> Gap: ADR 0990's C2 and C7 (sidecar contents; mesh.scale and meshes without a sidecar) and G1 (the golden tests after the additive golden edit) were met only in corrected runs after amendments 1 and 2, for defects of the tests and of the golden edit's key order; an unamended run of ADR 0990's checks as corrected, on main once the golden edit is approved, completes the item (rule 13). The additive golden edit of import_mesh's input schema waits for the maintainer.

The same entries are in `docs/roadmap/proposals/0990-F-1024.json`. Additive golden edit (rule 3): in
`crates/rcfd-mcp/tests/golden/tools_list_project_f270.json`, `import_mesh`'s `inputSchema.properties` gains, before
`name`, `"length_unit":{"description":"length unit of the mesh file's coordinates, recorded with the import warnings and the region inventory in meshes/<name>.import.json (default unknown); mesh.scale is not set from it","enum":["m","cm","mm","in","unknown"],"type":"string"}`;
nothing else changes.

## Answers of the maintainer (2026-12-04), written by the lead

Question 1: option (a), counted dropped-element warnings for Gmsh files only, on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always). Question 2: option (a), a re-import that finds the mesh already there writes nothing, the sidecar included, on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always). The additive golden edit is pre-approved by rule 3. Merged at 85714ca5e; F-1024 recorded partial; the unamended run of the corrected checks is ADR 0992 (rule 13).
