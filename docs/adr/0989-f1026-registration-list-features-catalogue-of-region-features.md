# ADR 0989: F-1026 registration: list_features, the catalogue of the features that attach to named regions

Status: **REGISTERED 2026-12-04, written before any code of F-1026 and before any run of its checks.** Before this text
nothing of F-1026 was written in the repository and nothing was compiled or run: the files under "What was read" were
read. Results go in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1026-list-features.md` ([the brief](briefs/f1026-list-features.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1026-list-features`, at the
brief's commit d2bcbae8 (equal to `origin/main` when this was written). Scratch folder
`E:/projects/cfd/w49i-work/f1026-list-features-scratch`. Roadmap item F-1026 (deps F-275, F-240, F-1108), scoped by
[ADR 0932](0932-scoping-proposal-named-mesh-regions-and-region-setup-from-the-mcp-server.md) (key `list-features-tool`);
[ADR 0942](0942-retiring-the-mesh-generator-enumeration-build-tools-feature-toggles-and-region-roles-plan.md) A5 and its
table of changes to ADR 0932's items say that its "one table" is the feature registry of F-1108
([ADR 0947](0947-f1108-registration-feature-registry-data-file-and-its-schema-checks.md)).

Size (agent): done; 0; 0; 1; 260000

**This work stops after this registration** (see "Existing tests this work would change" below): the tool cannot be
added to the project tool list without changing count literals and name lists in four existing test files, and the
lead's instruction for this work is that rule 2 has no exception. What follows registers the whole item so that the run
can be made unamended once the maintainer has given his word on those edits.

## The item

The acceptance of F-1026, read from `docs/roadmap.json` by a script (equal to the brief's text):

> A read tool list_features returns the flow and solid case features that attach to named regions (at least boundaries by patch kind, the sources rotating_frame, mrf and actuator_disk, regions of F-216, mesh.sliding, periodic pairs and the solid case's node sets and sets), each with its case path, the region kinds and mesh properties it needs (mrf: a cell zone whose boundary is a surface of revolution; mesh.sliding: an interface pair), its valid variants and its validation status with the roadmap item that states it; the catalogue is built from case_schema(), the solid schema and one table, and a test fails when a catalogue path is not in the schema or a listed enumeration differs from the schema's; nothing is written. The tools-list golden gains only this entry; that golden edit is additive and needs the maintainer's approval.

Clauses: **a1** a read tool `list_features`; **a2** it returns the flow and solid features that attach to named regions,
at least boundaries by patch kind, the sources `rotating_frame`, `mrf` and `actuator_disk`, `regions` of F-216,
`mesh.sliding`, periodic pairs and the solid case's features on node sets and sets; **a3** each with its case path, the
region kinds and mesh properties it needs (mrf: a cell zone whose boundary is a surface of revolution; mesh.sliding: an
interface pair), its valid variants and its validation status with the roadmap item that states it; **a4** the catalogue
is built from `case_schema()`, the solid schema and one table; **a5** a test fails when a catalogue path is not in the
schema or a listed enumeration differs from the schema's; **a6** nothing is written; **a7** the tools-list golden gains
only this entry (an additive edit that needs the maintainer's approval).

## What was read

AGENTS.md, the rules (version 6) and the brief, in full; the roadmap entries of F-1026, F-1032, F-1108 to F-1114, F-1140,
F-1029 to F-1031 (by a script); ADR 0932 in full; ADR 0942 lines 125 to 140 (A5), 295 to 305 (the changes to ADR 0932's
items) and its answers; ADR 0946 lines 1 to 260 (the form of a registration that adds a project tool, and its golden
edit). Code, at d2bcbae8:

- `crates/rcfd-api/src/features.rs` in full (the registry's types, `parse`, `schema_problems`, the private `roots`,
  `resolve`, `field`, `allowed`, `mesh_properties`); `crates/rcfd-api/rules/feature_registry.json` through a script (69
  features, their switches, attachments and validation; the conditions that read `$mesh.`; the 22 not-features).
- `crates/rcfd-core/src/settings.rs` lines 20 to 70 (`Kind`) and 271 to 372 (`to_json_schema`: an `Enum` gives
  `"enum": allowed` in order, a `Named` gives `additionalProperties` with the item, an `Object` gives `properties`).
- `crates/rcfd-api/src/lib.rs` (the module list), `crates/rcfd-api/src/schema.rs` lines 170 to 192 (`periodic_x`,
  `periodic_y`, `periodic_z`) and 1980 to 2000 (`boundaries`); `crates/rcfd-api/src/sim.rs` lines 425 to 485
  (`check_mesh_options`: `periodic_z` for `pipe_sweep` only, `periodic_x` and `periodic_y` for `box_2d` only) and 1606 to
  1625 (in `from_geometry`, every patch but kinds `Empty` and `Cyclic` needs `boundaries.<patch>`); `crates/rcfd-api/src/sim/sliding.rs`
  lines 25 to 40 and 95 to 141 (`check`: a mesh file and every generator but
  `annulus_3d_cylindrical_interface` and `annulus_3d_sector_cylindrical_interface` are refused);
  `crates/rcfd-api/src/sources.rs` lines 470 to 492 (the MRF zone check, limit `1e-6`); `crates/rcfd-api/src/bc_cat.rs`
  lines 1 to 60; `crates/rcfd-mesh/src/mesh.rs` lines 9 to 26 (`PatchKind`, seven variants).
- `crates/rcfd-mcp/src/project.rs` lines 1 to 120, 300 to 370 and 560 to 686 (descriptors, `ProjectTools::call`);
  `crates/rcfd-mcp/Cargo.toml`; `crates/rcfd-mcp/tests/common` (the helpers `project`, `server`, `call`, `Mcp`); the
  tests that count or list the project tools: `tool_list_f275.rs` lines 1 to 175, `project_list_f270.rs` (the lines
  naming `ADDED`, `inspect_mesh` and `define_region`), `project_w48f.rs` lines 125 to 142, `project_runs_w48f.rs` lines
  95 to 108, `inspect_mesh_list_f1023.rs` (its checks against the golden), `doc_counts_f1021.rs` lines 1 to 80;
  `crates/rcfd-workspace/src/lib.rs` (`TEXT_BUDGET` = 36 000).
- `docs/mcp-tools.md` (the project section, its stated counts 41 and 62, the rows of `inspect_mesh` and `define_region`),
  `docs/process/tolerances.md` (the rows of the classes of checks), `scripts/process_report.py` (the registration checks).

No published source is needed: the catalogue is a reading of rcfd's own schemas and registry, with no algorithm and no
reference value. No vendor document is used. Arithmetic beforehand, from the registry read by a script: 17 flow features
have at least one attachment (`particles`, `porous`, `rotating_frame`, `mrf`, `acceleration`, `actuator_disk`, `lorentz`,
`zone_sources`, `regions`, `cht_solids`, `components`, `boundary_conditions`, `dynamic_mesh`, `six_dof`, `sliding`,
`mixing_plane`, `cosim`) and 16 solid features (`radiated_sound`, `random_vibration`, `reduction`, `superelements`, the
five material features, `constraints`, `loads`, `rigid_sets`, `supports`, `linear_constraints`, `solid_properties`,
`cyclic`); with the three periodic switches (D3) the catalogue has 36 entries, 20 flow and 16 solid (an estimate; the
checks compare with the set computed from the registry, not with 36).

## Design

One new library module, one new tool, one line in each of two existing files. Nothing that does not call the tool runs a
new line of code, and the registry is read, never changed.

- **D1, the module** `crates/rcfd-api/src/feature_catalogue.rs` (one `pub mod feature_catalogue;` line in
  `crates/rcfd-api/src/lib.rs`). `pub fn catalogue() -> Vec<Value>` builds the entries from
  `FeatureRegistry::builtin()`, `crate::schema::case_schema()` and the solid case's three schemas
  (`solid_case::schema`, `intermediate_schema`, `nonlinear_schema`, as `features.rs`'s `roots` takes them); `pub fn
  list(args: &Value) -> Result<Value, String>` pages them. The schema walk is written in the module (the registry's
  `resolve` is private and is not changed).
- **D2, which features.** Every registry feature of case kind `flow` or `solid` with at least one attachment, and every
  feature named by a row of D3's table, in registry order. The `setup` case kind has no feature today and none is listed.
- **D3, the one table of mesh needs.** The registry holds attachments (paths and region kinds) and, for `mrf`, the mesh
  condition `mr_revolution` (`$mesh.mrf_non_axisymmetry <= 1e-6`, enforced by `sources.rs::from_case`); it does not yet
  hold the mesh properties of sliding, the periodic switches or the patch kinds of boundaries (F-1111, todo, adds the
  first two). A const table `MESH_NEEDS` in the module, one row per feature, gives them as data, each with the function
  that checks it today:
  - `mrf`: "the cell zone's boundary is a surface of revolution about the rotation axis", property
    `mrf_non_axisymmetry`, limit `1e-6`, `sources.rs::from_case`;
  - `sliding`: "an interface pair: the rotor and stator blocks of the generator annulus_3d_cylindrical_interface or
    annulus_3d_sector_cylindrical_interface (a mesh file is refused today)", `sim/sliding.rs::check`;
  - `periodic_x`, `periodic_y`: "a box_2d mesh: its patches xmin and xmax (ymin and ymax) become a cyclic pair",
    `sim.rs::check_mesh_options`; `periodic_z`: "a pipe_sweep mesh: zmin and zmax become a cyclic pair", the same;
  - `boundary_conditions`: patch kinds `generic`, `wall`, `inlet`, `outlet` and `symmetry` need an entry
    `boundaries.<patch>`, kinds `empty` and `cyclic` take none, `sim.rs::from_geometry`.
  With the registry, this table is the "one table" of a4 as the module states it: the registry supplies the features,
  paths, kinds and validation, the table only the mesh needs the registry does not hold (taken under question 2).
- **D4, an entry.** `{name, case, case_path, switch {path, off, on, variant}, attachments [{path, region_kinds}],
  mesh_needs [{need, property, limit, checked_by}], patch_kinds {needs_entry, no_entry}, variants [{path, values}],
  validation {status, items}}`, `patch_kinds` in the boundaries entry only. `case_path` is the switch path, followed by `.{name}` for a switch off
  when empty (a named collection). `off` is `"absent"`, `"empty"` or the value; `variant` is `{key, value}` or null.
  `attachments` and `validation` are the registry's, unchanged (`status` is the roadmap status the registry recorded and
  `items` the roadmap ids that state it).
- **D5, the variants.** In this order, each path once: (i) a switch off at a value whose schema node is an enumeration:
  `{switch path, allowed}`; (ii) a switch with a variant key: `{<switch path>.{name}.<key>, allowed}`; (iii) for each of
  the registry's `settings` tables of the feature, in order: when the table is a named collection, every field of its item
  that is an enumeration, as `<table>.{name}.<field>`; when it is an object, every field that is an enumeration, as
  `<table>.<field>`; fields in schema order, depth one only. `values` are the schema's allowed values in schema order.
- **D6, the tool** (descriptor in `crates/rcfd-mcp/src/project.rs`, right after `define_region`; answered in
  `ProjectTools::call` by `rcfd_api::feature_catalogue::list`, before the workspace's commands, as `inspect_mesh` is):
  name `list_features`, access `read` (so `readOnlyHint` true), arguments `case` (`flow` or `solid`, optional filter),
  `offset` (integer, at least 0), `limit` (integer 1 to 100, default 100), `additionalProperties` false. Reply:
  `{registry {format, version}, features_total, offset, next_offset, features [...]}`; a page also stops before an entry
  that would take its text over 36 000 bytes (`TEXT_BUDGET`), with at least one entry. A `case` other than the two is
  refused with -32602 by the argument check of the schema's enumeration. It reads no file of the project and writes none.
- **D7, documentation.** A row for `list_features` in the project table of `docs/mcp-tools.md`, after `define_region`'s.
  The stated counts of that page (41 and 62) belong to the golden edit (below).

## Checks

The test file `crates/rcfd-mcp/tests/list_features_f1026.rs` (header `ADR 0989`, `F-1026`) calls the tool through
`McpServer` on a fresh project made by the `common` helpers, collects every page (`offset` = the previous `next_offset`),
and prints its numbers and `met` or `MISSED` per row before its one assertion. The independent schema walk of L4 is
written in the test over `to_json_schema()` of `rcfd_api::schema::case_schema()` and of the three solid schemas
(`properties` for an object, `additionalProperties` for a named collection, the segment `{name}` stepping into it), not
through the module's walk over `Kind`.

| Id | Clause | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| L1 | a1 | the project tool list holds `list_features` once, right after `define_region`, `_meta.rcfd/access` `read`, `readOnlyHint` true, `destructiveHint` false, input properties exactly `case`, `offset`, `limit`, `additionalProperties` false; a server with the read-only policy answers it (`l1_list_features_is_a_read_tool`) | as stated | the acceptance (a1) | as stated | 1 | code verification |
| L2 | a2 | the names of all pages equal, in order, the registry's features of case `flow` or `solid` with at least one attachment together with the features of `MESH_NEEDS`, computed in the test from `FeatureRegistry::builtin()`; they include `boundary_conditions`, `rotating_frame`, `mrf`, `actuator_disk`, `regions`, `sliding`, `periodic_x`, `periodic_y`, `periodic_z`, and at least one solid feature attached to each of `node_set`, `element_set` and `surface_set`; with `case` `flow` (`solid`) every entry has that case and the count is that of the set restricted to it (`l2_the_catalogue_holds_the_region_features`) | equal sets and order; 9 of 9 named; 3 of 3 region kinds; both filters as stated | the acceptance (a2) | 36 entries | 1 | code verification |
| L3 | a3 | for every entry: `case_path`, `switch`, `attachments` and `validation` equal the registry feature's (D4), `validation.items` non-empty and each an id of `docs/roadmap.json`; `mrf`'s `mesh_needs` holds property `mrf_non_axisymmetry` with limit `1e-6`, equal to the registry condition `mr_revolution`, and its text says "surface of revolution"; `sliding`'s says "interface pair"; each periodic entry names its patch pair; `boundary_conditions`' `patch_kinds` split the seven `PatchKind` names (serde names in lower case) into the five and the two of D3; every entry has at least one region kind or mesh need (`l3_each_entry_has_path_kinds_needs_variants_and_status`) | every entry as stated | the acceptance (a3) | every entry | 1 | code verification |
| L4 | a4, a5 | the test's schema check over the whole reply: every `case_path`, attachment path and variant path resolves in the independent walk; every listed variant's values equal the schema's `enum` array in order; the set of variant paths equals the set D5 gives, computed in the test from the registry and the independent walk (`l4_paths_and_enumerations_equal_the_schemas`) | 0 problems; equal sets | the acceptance (a5); the tolerance table, row "Bit-identity of default output" (exact) | 0 | 1 | code verification |
| N1 | a5 | the same check on altered copies of the reply names each fault: (a) the last value of `sources.{name}.type` removed; (b) a value `swirl` added to it; (c) `mrf`'s attachment path made `sources.{name}.cell_zones`; (d) `sliding`'s `case_path` made `mesh.slidingx` (`n1_the_schema_check_fails_on_a_wrong_catalogue`) | 4 of 4 named, each with its path | the acceptance (a5, "a test fails") | 4 of 4 | 1 | code verification |
| L5 | a6 | in a project with a case file, five calls (no argument; `case` flow; `case` solid; `offset` 5 `limit` 3; `case` `fluid`, refused with -32602): every file of the project folder, `.rcfd/edits.jsonl` included, has the same bytes after as before, and no file is added or removed (`l5_nothing_is_written`) | 5 of 5 calls, 0 bytes changed | the acceptance (a6) | 0 | 1 | code verification |
| L6 | a1 | every page's text is under 36 000 bytes; the pages of `limit` 1 give the same entries, byte for byte and in order, as the pages of the default limit (`l6_pages_stay_under_the_budget`) | under 36 000 bytes; equal | `TEXT_BUDGET` of `rcfd-workspace` (the rule of every project tool, `docs/mcp-tools.md`) | under 30 000 | 1.2 | code verification |
| G1 | a7 | after the separate golden-edit commit (below), the existing tests that hold the list pass: `project_list_f270`, `tool_list_f275`, `project_w48f`, `project_runs_w48f`, `golden_every_tool_f1001`, `inspect_mesh_list_f1023`, `doc_counts_f1021` | 0 failed | rule 3 (the class of additive golden edits); the acceptance (a7) | 0 failed | 1 | unchanged default output |
| DE | a6, a7 | on the code commit, existing tests unedited and passing: `rcfd-api` and `rcfd-mcp` `--lib`; `rcfd-api` `feature_registry_f1108` (the registry is unchanged); `rcfd-mcp` `default_f1` (the list without a project is unchanged) | 0 failed | rule 3 | 0 failed | 1 | unchanged default output |
| B1 | a6 | `cargo test -p rcfd-api --release --test baseline_hashes` | pass | rule 3 | pass | 1 | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case. Every limit but L6's is exact, so those
margins are 1; L6's estimate is 36 entries of about 800 bytes each (the boundaries entry, with its enumerations, the
largest).

**The registered run**, each command once, in the worktree with `CARGO_TARGET_DIR` the scratch folder's `target` and
`CARGO_BUILD_JOBS=8`:

1. on the code commit: `cargo test -p rcfd-mcp --release --test list_features_f1026 -- --test-threads=1 --nocapture`
   (L1 to L6, N1);
2. on the code commit: `cargo test --release --lib -p rcfd-api -p rcfd-mcp`;
   `cargo test -p rcfd-api --release --test feature_registry_f1108`; `cargo test -p rcfd-mcp --release --test default_f1`
   (DE);
3. `cargo test -p rcfd-api --release --test baseline_hashes` (B1);
4. on the golden-edit commit: `cargo test -p rcfd-mcp --release --test project_list_f270 --test tool_list_f275 --test
   project_w48f --test project_runs_w48f --test golden_every_tool_f1001 --test inspect_mesh_list_f1023 --test
   doc_counts_f1021` (G1).

Beside these, by rule 7: before the registered run `cargo fmt -p rcfd-api -p rcfd-mcp --check` and
`cargo clippy -p rcfd-api -p rcfd-mcp --all-targets -- -D warnings`; after it
`cargo test -p rcfd-cli --release --test docs_site`, `python scripts/roadmap_proposals.py check --start 1143
docs/roadmap/proposals/0989-F-1026.json` and `python scripts/process_report.py --check`. Each is made once.

**Defaults (rule 3).** No schema, CLI help, case hash table, registry or `baseline_hashes.rs` is touched; no solver file
is changed. The changed existing files are `crates/rcfd-api/src/lib.rs` (one module line), `crates/rcfd-mcp/src/project.rs`
(one descriptor and one branch of `call`, taken only by the name `list_features`) and `docs/mcp-tools.md`.
The list without a project is unchanged (DE: `default_f1`).

**The additive golden edit (a7), a separate commit after the run.** The project golden
`crates/rcfd-mcp/tests/golden/tools_list_project_f270.json` gains the `list_features` entry after `define_region`'s; no
other entry changes. In `docs/mcp-tools.md` the stated counts 41 and 62 become 42 and 63.

## Existing tests this work would change

The golden edit is not enough for G1: four existing test files hold the project list as literals, and each fails as soon
as the tool is listed.

- `crates/rcfd-mcp/tests/tool_list_f275.rs`: `PROJECT_TOOLS` gains `("list_features", "read")` after `define_region`, and
  the count 62 of `c5l_project_list_has_no_session_only_tool` becomes 63 with its message;
- `crates/rcfd-mcp/tests/project_list_f270.rs`: `ADDED` gains `list_features` after `define_region` (21 to 22), and a block
  takes `list_features` off the live list, as the blocks of `inspect_mesh` and `define_region` do;
- `crates/rcfd-mcp/tests/project_w48f.rs`: `21 + 41` becomes `21 + 42` in `f3_access_classes_read_only_and_schema`,
  and the set of read-class project tools of its F2 test gains `list_features`;
- `crates/rcfd-mcp/tests/project_runs_w48f.rs`: the count 62 becomes 63;
- and F-1021's committed `crates/rcfd-mcp/tests/doc_counts_f1021.mutation.patch` gets the new counts in its context lines
  (the same mutation).

ADR 0946 made edits of this form for `define_region`, approved at its merge. Rule 2 says existing tests are not edited,
and the lead's instruction for this work is that it has no exception: if the work needs a change to an existing test, it
stops after the registration and reports. So nothing of D1 to D7 is written here. Question 1 asks for the maintainer's
word; with it, the code, the run and the golden edit follow this registration unamended (the edits above going into the
golden-edit commit with the golden). The other agents of the same day (F-1088, F-1024) add tools to the same lists; the
counts above are those of main at d2bcbae8, and the lead resolves the merge.

## Negative controls and mutations (rule 16)

N1 and L5's refused call are the negative controls. Planned mutations, each run once on a `git archive` copy of the code
commit in the scratch folder with `--target-dir target/mutation`, `git diff --stat` checked before each. Every mutated
line is in `catalogue()`, `list()` or the descriptor, which every call of L1 to L6 runs (the build makes every entry
before paging), so each is reached; where a test passes, a print shows the mutated value.

| Id | Mutation | Expected to be caught by |
|---|---|---|
| MU1 | D5 lists each enumeration less its last value | L4 |
| MU2 | D2 takes features with more than one attachment (`> 1` for `>= 1`) | L2 |
| MU3 | the entry's `validation.status` is always `done` | L3 |
| MU4 | the descriptor's access is `write_files` | L1 |
| MU5 | the `mrf` row of `MESH_NEEDS` removed | L3 |
| MU6 | D5 (iii) left out: no variant from the settings tables | L4 |
| MU7 | the `case` filter ignored | L2 |

MU2 is committed as `crates/rcfd-mcp/tests/list_features_f1026.mutation.patch`, first line
`# expect-fail: cargo test --release -p rcfd-mcp --target-dir target/mutation --test list_features_f1026 l2_the_catalogue_holds_the_region_features`.

## Decision rule

Done for F-1026 if every clause holds in its registered run with no amendment (L1 to L6, N1, G1, DE and B1 all met), the
defaults are bit-identical (DE, B1) and each mutation MU1 to MU7 is caught by a registered check; partial otherwise. A
mutation that does not compile, or a run not made for lack of disk space, is not a run and is reported as such; it makes
the item partial. The merge of the golden edit waits for the maintainer's word; that wait does not change the verdict. A
run not made because the maintainer has not given his word on question 1 leaves the item todo, not partial.

## Not covered

`mesh.periodic_pairs` and `mesh.interfaces` (F-1029, F-1030): not in the schema yet, so not listed (question 3). The
`setup` case kind (no feature yet). Features without an attachment (turbulence, energy and the other models): they attach
to no region. Whether a given project's mesh has the regions a feature needs: that is `validate_case` (F-1032) and
`inspect_mesh` (F-1023). Writing a toggle (`set_feature`, F-1115). The registry's conditions other than the mesh condition
of `mrf` (F-1114 returns them). The Studio.

## Open questions for the maintainer

1. **The existing tests that hold the project tool list.** Adding any project tool changes the literal counts and name
   lists of `tool_list_f275.rs`, `project_list_f270.rs`, `project_w48f.rs` and `project_runs_w48f.rs` (listed above).
   (a) Approve those edits with the additive golden edit, in the separate commit after the run, as for ADR 0946
   (recommended: they add one name and raise one count each, and change no other assertion); (b) list `list_features`
   in the session list instead, which changes `tools_list_default.json` and the default counts instead, no fewer files;
   (c) as (a), and a follow-up item makes those four files read their counts and names from the golden, so that a later
   tool needs the golden edit alone. Recommended (a) now and (c) as a follow-up. Not taken: it needs an edit of existing
   tests, which only the maintainer can allow. Until it is answered the work stops here.
2. **Mesh needs the registry does not hold yet.** (a) The module's table `MESH_NEEDS` (D3) gives them, beside the
   registry, until F-1111 puts sliding's interface pair and the periodic pairs into the registry and F-1114 reads them
   from there (recommended: every clause of a3 is met now and the registry is not changed); (b) list only what the
   registry holds, so sliding has no mesh need and a3 is missed; (c) add them to the registry here, which the brief does
   not allow. Taken (a) on the maintainer's standing instruction of 2026-11-11 (take the recommendation): it changes no
   default, golden or scope.
3. **Periodic pairs.** The case's periodic pairs today are the generator switches `mesh.periodic_x`, `periodic_y` and
   `periodic_z`; `mesh.periodic_pairs` arrives with F-1029. (a) List the three switches now with their patch pairs as
   mesh needs, and let `mesh.periodic_pairs` enter through the registry when it is in the schema (recommended: a
   catalogue path must be a schema path, a5); (b) wait for F-1029. Taken (a) on the maintainer's standing instruction of
   2026-11-11 (take the recommendation): it changes no default, golden or scope.
4. **Project mode only.** (a) `list_features` is a project tool, as in ADR 0932's tool surface (recommended: one golden
   changes); (b) also in the list without a project. Taken (a) on the maintainer's standing instruction of 2026-11-11
   (take the recommendation).

## Answers of the maintainer (2026-12-04), written by the lead

Question 1: option (a), approved, the maintainer's answer of 2026-12-04 ("1 yes, 2 yes"): the edits of the existing tests that hold the project tool list (`tool_list_f275.rs`, `project_list_f270.rs`, `project_w48f.rs`, `project_runs_w48f.rs`) and the context lines of `doc_counts_f1021.mutation.patch`, by exactly this tool's entry and the counts it moves, made against main as it stands; F-1088 and F-1026 each add their own entry, and the lead combines the counts at the merge. Also approved: a follow-up item that makes those tests read the list and its counts from the golden, so a new tool needs only the golden entry. The work resumes under this registration with no amendment. Other questions: as the agent took them or recommended, on the maintainer's standing instruction of 2026-11-26.

## Amendment 1 (2026-12-04): G1's set-up, written after G1's registered run and before its corrected run

G1's registered command (step 4 of the registered run) was made once, on the golden-edit commit e1338e09, and missed:
`project_runs_w48f`'s `f3_f11_project_tools_on_runner_made_runs` panicked in `crates/rcfd-mcp/tests/common/mod.rs`
line 147 because `rcfd.exe` and `rcfd-runner.exe` were not next to `rcfd-mcp.exe` in the target folder ("the project run
tools need it next to rcfd-mcp (cargo build -p rcfd-cli -p rcfd-runner)"); cargo then stopped, so `project_w48f` and
`tool_list_f275` did not run. `doc_counts_f1021` (4), `golden_every_tool_f1001` (1), `inspect_mesh_list_f1023` (1),
`project_list_f270` (1) passed, and `project_runs_w48f` 2 of 3. The cause is the set-up of the run, not the tests or the
code: this registration left out the step `cargo build --release -p rcfd-cli -p rcfd-runner` that ADR 0946's run had
before its tests. The registered result stands as a miss of G1.

**G1a**, a corrected run of the same check, registered here before it is made: in the worktree at the golden-edit commit,
with the same `CARGO_TARGET_DIR`, first `cargo build --release -p rcfd-cli -p rcfd-runner`, then once
`cargo test -p rcfd-mcp --release --no-fail-fast --test project_list_f270 --test tool_list_f275 --test project_w48f
--test project_runs_w48f --test golden_every_tool_f1001 --test inspect_mesh_list_f1023 --test doc_counts_f1021`. Limit 0
failed, source and kind as G1's. No test is edited, ignored or skipped. By the decision rule, an amendment makes the item
partial whatever G1a gives.

## Amendment 2 (2026-12-04): the place of list_features in the tool list, after the registered run of L1 to L6 and before its corrected run

D6 put `list_features` right after `define_region`. The existing test `crates/rcfd-mcp/tests/define_region_f1027.rs`
`c9_the_tool_list_gains_define_region` requires `runner_config` right after `define_region`, so that place fails it (found
by the lead from F-1088's run; that test was not among this registration's named tests, which is a gap of DE). It is not
edited. The new place, taken on the maintainer's standing instruction of 2026-11-26 as a design choice and on the lead's
note of that day: **right after `import_mesh` and before `list_meshes`**. No existing test fixes those two neighbours: the
tests that hold places in the project list (read at the merge dd884a1a: `define_region_f1027.rs` C9, `inspect_mesh_f1023.rs`
and `inspect_mesh_list_f1023.rs` (`inspect_mesh` after `list_meshes`), `canvas_view_f976.rs` and `project_list_f270.rs`
(the last tools: `wait_run`, the six trash tools, `show_view`, `read_view`, `export_view`), and the blocks of
`project_list_f270.rs` that run before the block taking `list_features` off (`list_sites` between `refine_case_mesh` and
`start_run`, `case_facts` after `set_runner_config`, `derive_picture` after `render_field`, `hash_project_file` after
`read_project_file`)) name neither `import_mesh`'s successor nor `list_meshes`'s predecessor; the blocks that check the
F-272 order of `import_mesh` and `list_meshes` run after `list_features` is taken off.

What changes, and nothing else:

- D6: the descriptor moves to right after `import_mesh`; the golden entry moves with it (after `import_mesh`'s entry), and
  the row of `docs/mcp-tools.md` after `import_mesh`'s.
- The approved edits of the existing tests follow the entry, the counts unchanged: in `tool_list_f275.rs` `list_features`
  moves in `PROJECT_TOOLS` to after `import_mesh`; in `project_list_f270.rs` it moves in `ADDED` to after `import_mesh`,
  and the block that takes it off asserts `import_mesh` before it (in place of `define_region`).
- **L1a** replaces L1 (L1 stays in the file as an ignored record, `#[ignore]` with the reason, rule 2): as L1 with "right
  after `import_mesh`, and `list_meshes` right after it" for "right after `define_region`". Limit, source and kind as L1's.
- **DE2**, a named existing test DE should have held: `cargo test -p rcfd-mcp --release --test define_region_f1027 --test
  inspect_mesh_f1023 --test canvas_view_f976`, 0 failed, kind unchanged default output, source rule 3.
- **G1b**: G1a's command again on the moved golden, 0 failed.

L2 to L6, N1, DE and B1 are not affected by the place (they do not read it) and are not run again. The corrected run, each
once: `cargo test -p rcfd-mcp --release --test list_features_f1026 l1a -- --nocapture` (L1a), then DE2, then G1b. The
mutation MU4 (the access class) is read by L1 and L1a alike. By the decision rule the item stays partial; an unamended run
needs a new registration under F-1026 (rule 13) with the place after `import_mesh`, the binaries built and
`define_region_f1027` named from the start.

## Addendum 1: results (2026-12-04)

Work resumed on the maintainer's answer to question 1, after the merge of `origin/main` (dd884a1a, main at 5c2760c7).
Commits, in order: 2489fc80 the approved edits of the four existing tests and of F-1021's patch (made first, alone, on
the lead's instruction of that day, not in the golden-edit commit as the section "Existing tests this work would change"
said; the edits are those it lists, with `PROJECT_TOOLS` of `tool_list_f275.rs` a list of names, not of pairs);
c5a792ef the code, the tests and the row of `docs/mcp-tools.md`; 838fe62f the committed mutation; e1338e09 the golden
edit and the counts 42 and 63 of `docs/mcp-tools.md`; 41991bd9 amendment 1; b0e8566d amendment 2; f5e4f9da amendment 2's
code. Before the run `python scripts/fmt_check.py rcfd-api rcfd-mcp` (in place of `cargo fmt -p ... --check`, which
stops on Windows with os error 206 for these crates) and `cargo clippy -p rcfd-api -p rcfd-mcp --all-targets -- -D
warnings`: both clean, and again after amendment 2's code: clean.

| Id | Limit | Measured | Met |
|---|---|---|---|
| L1 | as stated | 8 of 8 as stated (at c5a792ef); now an ignored record, amendment 2 | met |
| L1a | as stated | 8 of 8: listed once, after `import_mesh` with `list_meshes` after it, read, readOnlyHint true, destructiveHint false, properties `case`, `offset`, `limit`, additionalProperties false, answered read-only | met |
| L2 | equal sets and order; 9 of 9; 3 of 3; both filters | 36 entries equal to the 36 expected, in order; 9 of 9 named; 3 of 3 region kinds; flow 20, solid 16 | met |
| L3 | every entry as stated | 36 entries, 0 not as stated | met |
| L4 | 0 problems; equal sets | 87 variants, 0 schema problems, 0 entries whose variant set differs | met |
| N1 | 4 of 4 named | 4 of 4 (value removed, value added, attachment path, case path), baseline 0 | met |
| L5 | 5 of 5 calls, 0 bytes changed | 5 of 5 (`fluid` refused with -32602), 0 files changed | met |
| L6 | under 36 000 bytes; equal | one page of 19 383 bytes; limit 1: 36 pages, largest 2 267; equal byte for byte | met |
| G1 | 0 failed | `project_runs_w48f` 1 failed (the binaries missing, amendment 1), cargo stopped before `project_w48f` and `tool_list_f275`; 4 files passed | missed |
| G1a | 0 failed | 7 files, 29 tests passed | met |
| DE | 0 failed | `rcfd-api` lib 160, `rcfd-mcp` lib 18, `feature_registry_f1108` 6, `default_f1` 2 passed | met |
| DE2 | 0 failed | `define_region_f1027` 9, `inspect_mesh_f1023` 9, `canvas_view_f976` 4 passed | met |
| G1b | 0 failed | 7 files, 29 tests passed, on the moved golden | met |
| B1 | pass | 3 passed | met |

Mutations, each once on a `git archive` copy of 838fe62f with `--target-dir target/mutation` (log
`E:/projects/cfd/w49i-work/f1026-list-features-scratch/mutations.log`), each compiled: MU1 caught by L4 (and N1, whose
baseline then has problems); MU2 by L2; MU3 by L3; MU4 by L1; MU5 by L3; MU6 by L4; MU7 by L2. 7 of 7 caught. MU4 ran
before amendment 2, so it was caught by L1; L1a reads the access class in the same way and was not run against MU4.

Deviations: the order of the commits of the test edits (above); the fmt command (above); the two amendments. Not run: the
whole crates' integration tests (rule 7). Defaults: no schema, case hash table, registry or solver file changed;
`baseline_hashes` and `default_f1` pass.

Size (actual): partial; 1; 0; 1; 330000.

Decision by the registered rule: **partial**. Every clause holds in a run, the defaults are bit-identical and 7 of 7
mutations were caught, but G1 missed in its registered run (amendment 1, the set-up) and the place of the tool was
amended (amendment 2, an existing test the registration did not name). An unamended run is a new registration under
F-1026 (rule 13): this ADR's checks with the place after `import_mesh`, `cargo build --release -p rcfd-cli -p
rcfd-runner` before the tool-list tests, and `define_region_f1027`, `inspect_mesh_f1023` and `canvas_view_f976` named
from the start; it needs no code change.

`python scripts/process_report.py --check` gave one failure, `docs/adr/index.md` not current, the generated file left to
the lead.

### For the lead: roadmap entries

> Status: partial.

> Note: ADR 0989, 2026-12-04, partial: list_features, a read project tool after import_mesh, returns 36 flow and solid features that attach to named regions from the feature registry, the schemas and one table of mesh needs, each with case path, switch, region kinds, mesh needs, variants and validation; paths and 87 enumerations equal the schemas, a wrong catalogue is named 4 of 4, nothing is written, 7 of 7 mutations caught; partial for two amendments (G1's binaries, the tool's place).

> Gap: Every clause of F-1026 held in a run (ADR 0989) and every mutation was caught, but two amendments were made: G1's run lacked the rcfd and rcfd-runner binaries, and the tool moved from after define_region to after import_mesh because define_region_f1027 C9 holds define_region's successor. An unamended re-run under F-1026 (rule 13) with the place after import_mesh, the binaries built and define_region_f1027 named closes it; no code change.

> Follow-up (tool-list-tests-from-golden): The project tool-list tests read the list and its counts from the golden; deps F-1026; acceptance as in the proposal file.
