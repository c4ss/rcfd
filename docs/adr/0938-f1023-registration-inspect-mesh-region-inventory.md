# ADR 0938: F-1023 registration: inspect_mesh, a read-only region inventory of a project mesh with suggested roles and their evidence

Status: **REGISTERED 2026-11-30, written before any code of F-1023 and before any run of its checks.** Before this text
nothing of F-1023 was written, compiled or run: the files under "What was read" were read and nothing else was done.
Results go in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1023-inspect-mesh-tool.md` ([the brief](briefs/f1023-inspect-mesh-tool.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1023-inspect-mesh-tool`, at the
brief's commit 8c3cb972. Scratch folder `E:/projects/cfd/w49i-work/f1023-inspect-mesh-tool-scratch`. Roadmap item F-1023
(deps F-272, F-275, F-1022), scoped by
[ADR 0932](0932-scoping-proposal-named-mesh-regions-and-region-setup-from-the-mcp-server.md) (key `inspect-mesh-tool`).

## The item

The acceptance of F-1023 (read from `docs/roadmap.json` by a script), binding:

> A read tool inspect_mesh in project mode takes a case or a meshes/ path and returns, paged under the 36 000-byte budget, every cell zone, patch, face zone and node set with kind, name, integer tag where the format has one, dimension, counts, area or volume, centroid, bounding box, the normal of a planar patch, radial extent and the surface-of-revolution measure about a given axis and origin (the measure of the MRF check of crates/rcfd-api/src/sources.rs, exposed as a query), and adjacency (the zones a patch bounds, zone-to-zone interfaces); suggested roles each carry their evidence and are never applied; on the meshes of the evaluation set the counts, areas and volumes equal the mesh's own sums to 1e-12 relative and the suggestions' score is recorded; nothing is written to the project. The tools-list golden gains only this entry; that golden edit is additive and needs the maintainer's approval. Every limit not stated here is registered in the ADR before the run; every new key is optional, a case without it keeps its bits and its case hash, and generator meshes give identical results.

Its clauses, as read here:

- **a1** a read tool `inspect_mesh` in project mode takes a case or a `meshes/` path;
- **a2** it returns, paged under the 36 000-byte budget (`rcfd_workspace::TEXT_BUDGET`), every cell zone, patch, face zone
  and node set;
- **a3** each with kind, name, integer tag where the format has one, dimension, counts, area or volume, centroid, bounding
  box, the normal of a planar patch, radial extent;
- **a4** and the surface-of-revolution measure about a given axis and origin, the measure of the MRF check;
- **a5** and adjacency: the zones a patch bounds, zone-to-zone interfaces;
- **a6** suggested roles each carry their evidence and are never applied;
- **a7** on the meshes of the evaluation set (ADR 0935) the counts, areas and volumes equal the mesh's own sums to 1e-12
  relative, and the suggestions' score is recorded;
- **a8** nothing is written to the project;
- **a9** the tools-list golden gains only this entry; the edit is additive and needs the maintainer's approval;
- **a10** every new key optional, a case without it keeps its bits and its case hash, generator meshes give identical
  results.

## What was read

AGENTS.md; the rules (version 6, in full); the brief (in full); the roadmap entries of F-1021, F-1022 and F-1023 (by a
script); ADR 0932 (in full); [ADR 0935](0935-f1022-registration-region-role-eval-set-and-scorer.md) (in full: the eval
set, its truth roles and the scorer); the head of ADR 0934. Code: `crates/rcfd-io/src/region_roles.rs` (in full: `KINDS`,
`FEATURES`, `parse_truth`, `score`, `coverage`, `guess_kind_assignment`); the file list of
`crates/rcfd-io/tests/data/region_roles/`; `crates/rcfd-io/src/lib.rs` lines 30 to 60 (`read_msh_with_notes`, the family
rule); `crates/rcfd-io/src/fluent.rs` lines 40 to 75 (`ZoneInfo` with the zone `id`, `Report`) and its public readers;
`crates/rcfd-io/src/gmsh.rs` lines 221 to 246 (`GmshReport`, the readers); `crates/rcfd-mesh/src/mesh.rs` lines 10 to 116
(`PatchKind`, `Patch`, `PeriodicRotation`, `Zone`) and the list of public methods of `Mesh`; `crates/rcfd-fv/src/sources.rs`
lines 118 to 205 (`MrfZone`, `seam_pairs`, `worst_non_axisymmetry`); `crates/rcfd-api/src/sources.rs` lines 440 to 520 (the
MRF check that calls it, limit `1e-6`); `crates/rcfd-workspace/src/lib.rs` lines 1 to 140 (`TEXT_BUDGET = 36_000`,
`COMMANDS`, error codes); `crates/rcfd-workspace/src/meshes.rs` lines 1 to 440 (`resolve_mesh_file`, `read_case_file`,
`build_case_mesh`, `check_case_mesh`, `import_mesh`'s readers); `crates/rcfd-mcp/src/project.rs` lines 1 to 330 and 560 to
642 (the descriptors, `ProjectTools::call` with `export_view` answered outside `COMMANDS`); `crates/rcfd-mcp/src/lib.rs`
lines 30 to 82 and 690 to 800 (`SESSION_ONLY`, `tool_list`, `call_tool`, the shallow `validate_args`); the tests
`crates/rcfd-mcp/tests/common/mod.rs` (head), `mesh_setup_f272.rs` (head), `doc_counts_f1021.rs`,
`project_list_f270.rs` (head and the F-1001 block), `golden_every_tool_f1001.rs`; the merge 0a972d62 (`git show --stat`:
how the lead re-recorded the goldens and count literals for F-405); `docs/mcp-tools.md` (its headings and the mesh rows);
the rows "Bit-identity of default output" and "Same discrete problem by two routes" of [the tolerance
table](../process/tolerances.md).

No published source is needed beyond first principles: every quantity below is a sum or extremum over the mesh's own faces,
cells and points, and the revolution measure is the expression the MRF check already uses (`worst_non_axisymmetry`, read
above). No vendor document is used.

Arithmetic beforehand. (i) The measure of `worst_non_axisymmetry` for a face of centre `c` and area vector `S` is
`|(Omega a x (c - o)) . S| / (|Omega| |r_perp| |S|)` with `r_perp` the part of `c - o` normal to the unit axis `a`; `Omega`
cancels, and `a x (c - o) = a x r_perp`, so the measure is `|(a x r_perp) . S| / (|r_perp| |S|)`, in `[0, 1]`,
independent of the angular velocity. (ii) A planar face normal to `a` has `S` parallel to `a`, so the measure is 0; a quad
with its four nodes on the cylinder `|r_perp| = R` at angles `t1`, `t2` has `S` radial at `(t1 + t2) / 2`, where its centre
also lies, so the measure is 0 up to rounding. (iii) In a 12 x 12 cavity cut into two cell zones at the middle of x, one
layer deep, 12 internal faces join the zones.

## Design

Everything is new and opt-in: no case key, no schema key, no solver file and no existing function changes.

- **D1, the inventory** (new module `crates/rcfd-workspace/src/inventory.rs`, one `pub mod inventory;` line and one doc
  mention in `crates/rcfd-workspace/src/lib.rs`). `inventory(mesh, axis, origin, tags)` lists the regions in the order cell
  zones, patches, face zones, node sets, each as a JSON object:
  `entity` (`cell_zone`, `patch`, `face_zone`, `node_set`); `name`; `kind` (a patch: the mesh's `PatchKind` in lower case,
  which for a file is the reader's own guess; a cell zone `cells`; a face zone `faces`); `tag` and `tag_source` (D3);
  `dimension` (3 for a cell zone, 2 for a patch or face zone, 0 for a node set); `counts` (`cells` for a cell zone, `faces`,
  `nodes`); `volume` (a cell zone: the sum of its cells' `cell_volumes`) or `area` (a face set: the sum of `|S_f|`);
  `centroid` (volume-weighted cell centres, or area-weighted face centres); `bbox` {`min`, `max`} over the region's nodes;
  `normal` (a face set: `sum S_f / |sum S_f|` when the region is planar, every node within `1e-9 L` of the plane through
  the centroid with that normal, `L` the diagonal of the mesh's bounding box; otherwise null); `radial` {`min`, `max`} of
  `|r_perp|` over the nodes and `axial` {`min`, `max`} of `(x - o) . a`; `revolution` (D2); `bounds` (D4); `suggestions`
  (D5). The mesh-wide object adds `cells`, `faces`, `internal_faces`, `boundary_faces`, `points`, `volume` (the mesh's
  `total_volume`), `interfaces` (D4) and `node_sets_note`.
- **D2, the revolution measure.** Per face, the expression of arithmetic (i), skipped (as the MRF check skips it) where
  `|r_perp| |S|` is 0. A patch or face zone gives the largest over its faces. A cell zone gives the largest over the faces
  with exactly one side in the zone (boundary faces of zone cells and faces to other cells), leaving out faces of patches of
  kind `Empty`: the face set of `worst_non_axisymmetry` with `cyclic_seams` false, so the zone's value is the MRF check's
  value (the check refuses above `1e-6`). The face where it is largest is named (`revolution_at`: its patch or "the
  interface to other cells", as the check's message names it). The axis and origin are arguments, default `[0, 0, 1]` and
  `[0, 0, 0]` (the MRF source's defaults); the axis is normalised and a zero or non-finite vector is refused.
- **D3, tags.** Only where the format has one: a Gmsh file's `$PhysicalNames` lines `dim tag "name"` (read from the file's
  text; dimension 2 for a patch, 3 for a cell zone), `tag_source = "physical"`; a region named `entity_<dim>_<tag>` by the
  Gmsh reader, the elementary tag, `tag_source = "elementary"`; a Fluent file's zone id from the reader's `Report.zones`,
  `tag_source = "zone_id"`. OpenFOAM folders and generator meshes carry no integer tag: `tag` null, `tag_source` null.
- **D4, adjacency.** Each cell's zones are found from the zones' ids. A patch's `bounds` lists the cell zones of its
  faces' owner cells, with the count of faces of each and `unzoned` for owners in no zone. A face zone's `bounds` lists the
  zones on its owner and neighbour sides. A cell zone's `bounds` lists the patches its cells own faces of. The mesh-wide
  `interfaces` lists each pair of different cell zones (by the first zone of each cell, `unzoned` included) joined by
  internal faces, with the number of faces and their area.
- **D5, suggested roles.** Each region gets zero or more suggestions `{kind, feature, partner, rule, evidence, applied:
  false}` in the vocabulary of `rcfd_io::region_roles` (`KINDS`, `FEATURES`); the first is the one an assignment takes.
  Nothing applies them: the tool only reads (a8). Rules, fixed here, in order, the first that matches a region wins:
  - P1 periodic pair, declared: a patch of kind `Cyclic` with `periodic_with` gives `periodic`, `mesh.periodic_pairs`,
    partner that patch; evidence the declaration and its rotation if any.
  - P2 periodic pair, rotational about the given axis: two patches with equal face counts, areas within `1e-8` relative,
    centroids off the axis by more than `1e-9 L`; the angle `phi` from the first centroid's `r_perp` to the second's; every
    face centre of the first turned by `phi` lies within `1e-6 L` of a face centre of the second (tried only when each has
    at most 20 000 faces); evidence `phi` in degrees and the worst distance.
  - P3 interface pair: two patches each with `revolution <= 1e-6` and radial spread `max - min <= 1e-6 max`, radii equal
    within `1e-6` relative, axial ranges overlapping, and non-empty disjoint sets of bounding cell zones; gives
    `interface`, `mesh.interfaces`, the other as partner; evidence the radius, the measures and the zones.
  - P4 name: `rcfd_io::common::guess_kind` (through `region_roles::guess_kind_assignment`) not `Generic`: that kind,
    `boundaries`; evidence the name matched.
  - P5 opening: a planar patch with `|n . a| >= 1 - 1e-9` whose centroid's axial coordinate is the mesh's smallest (within
    `1e-9 L`) gives `inlet`, the largest `outlet`, `boundaries`; evidence the axial position and the assumption that the flow
    runs along `+a`.
  - P6 wall of revolution: `revolution <= 1e-6` and radial spread `<= 1e-6 max`: `wall`, `boundaries`; evidence the radius.
  - P7 other boundary patch: `wall`, `boundaries`; evidence "no other rule matched".
  - Z1 cell zone with an interface pair: of two cell zones bounded by the two patches of a P3 pair, the one whose centroid
    has the smaller `|r_perp|` gives `rotor_zone`, `mesh.interfaces`; the other `stator_zone`, `none`; evidence the radii
    and the assumption that the rotor is inside.
  - Z2 cell zone with a rotational pair: a zone bounding both patches of a P1 pair with a rotation about the given axis, or
    of a P2 pair: `rotor_zone`, `sources`; evidence the pair and its angle.
  - Face zones, node sets and other cell zones get no suggestion.
  These rules were written after the eval set's truth files were read (ADR 0935), so its score is not an independent
  measure of them; it is recorded, with no limit, as the acceptance asks.
- **D6, the query** (`Workspace::inspect_mesh` in `inventory.rs`). Arguments: `case` (a project case file, read and built
  as `check_case_mesh` builds it, generator or `mesh.file`) or `path` (a project-relative path under `meshes/`: a Gmsh or
  Fluent file read by `rcfd_io::read_msh_with_notes`, an OpenFOAM folder by `rcfd_io::openfoam::read_dir` on its
  `polyMesh` subfolder or itself), exactly one; `axis`, `origin` (three finite numbers each); `offset` (default 0) and
  `limit` (1 to 500, default 100). The answer carries `source`, `axis`, `origin`, the mesh-wide values, `regions_total`,
  `offset`, `next_offset` (null on the last page) and the page of regions: regions are added from `offset` while the
  answer's text stays at most `TEXT_BUDGET` bytes and fewer than `limit` are taken; the mesh-wide `interfaces` are cut from
  the end to the budget with `interfaces_total`. Errors: neither or both of `case` and `path`, a bad axis or origin, a
  `limit` outside its range: -32602; a path outside `meshes/`: 1004; no such file: 1202; no reader reads it: 1003. Nothing
  is written: no file, no journal line.
- **D7, the tool** (`crates/rcfd-mcp/src/project.rs`): a descriptor `inspect_mesh`, class `read`, placed after
  `list_meshes`, answered by `Workspace::inspect_mesh` in `ProjectTools::call` before the workspace's `COMMANDS` (as
  `export_view` is), so `COMMANDS` and the Studio's command list stay as they are. Without `--project` nothing changes.
- **D8, the additive golden edit, left to the lead (rule 3).** The project tool list gains one entry; that is the class of
  additive golden edits, approved in advance and re-recorded by the lead, here with the maintainer's word at the merge as
  the brief says. Not done on this branch: the entry inserted into `crates/rcfd-mcp/tests/golden/tools_list_project_f270.json`
  after `list_meshes`'s place in live order, `inspect_mesh` added to `ADDED` of `project_list_f270.rs` and the count
  literals of the tests that count the project list raised by one (the files are named in the addendum from the run), the
  Studio's capability inventory `apps/studio-web/capabilities/inventory.json` if it lists MCP tools, and the counts of
  `docs/mcp-tools.md` (39 added and 60 listed become 40 and 61) with the golden, so that `doc_counts_f1021.rs` holds. On this
  branch `docs/mcp-tools.md` gains only the row of `inspect_mesh`, its counts unchanged. The default list (without
  `--project`) and its golden do not change.

## Checks

Tests in the new file `crates/rcfd-mcp/tests/inspect_mesh_f1023.rs` (T1 to T10), with an in-process server on a fresh
project whose `meshes/` holds copies of the four eval-set meshes of `crates/rcfd-io/tests/data/region_roles/`, and one unit
test in `inventory.rs` (U1). The mesh's own sums are taken in the test from the mesh read by the same reader
(`rcfd_io::openfoam::read_dir`, `rcfd_io::read_msh_with_notes`) or built by `rcfd_api::sim::build_mesh`, through `Mesh`'s
public accessors, never through `inventory`. Every row prints its value and "met" or "MISSED"; each test asserts at its
end.

| Id | Clause | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| C1 | a1, a2 | T1 `c1_every_region_listed_through_pages`: for each of the four eval meshes by `path` and for `cases/cavity.toml` (generator `cavity_2d`) by `case`, all pages at `limit` 3 joined: the names by entity equal the mesh's patches, cell zones and face zones exactly, in order, none twice; node sets: the list holds none and `node_sets_note` says the mesh carries none; each page's text at most 36 000 bytes; `next_offset` null on the last page only | 0 differences; 36 000 bytes | the acceptance (a1, a2) | 0; under 9 000 | 1; about 4 | code verification |
| C2 | a3 | T2 `c2_fields_and_tags`: every region has `entity`, `name`, `kind`, `tag`, `dimension`, `counts`, `volume` or `area`, `centroid`, `bbox`, `normal`, `radial`, `axial`, `revolution`, `bounds`, `suggestions`; `cad_export.msh`: each region's `tag` is the integer of its `entity_<dim>_<tag>` name with `tag_source` `elementary`; `solid_blade.msh`: `blade` 1, `root` 2, `wetted` 3 with `tag_source` `physical` (its `$PhysicalNames`, ADR 0935 D3); OpenFOAM and generator meshes: every `tag` null | as stated | the acceptance (a3) | as stated | 1 | code verification |
| C3 | a7 | T3 `c3_counts_areas_volumes_equal_the_mesh_sums`: on the four eval meshes and the cavity, every region's counts equal the mesh's (faces, cells, distinct nodes) exactly; `area` and `volume` within `1e-12` relative of the test's own sum; centroid within `1e-12 L`; bbox equal exactly; the sum of the patches' faces equals `boundary_faces` | exact; `1e-12` relative | the acceptance (a7, 1e-12); tolerance table, "Same discrete problem by two routes" | 0 and about 1e-16 | about 1e4 | code verification |
| C4 | a3 | T4 `c4_planar_normals_and_radial_extent`: `rotor_stator_360`: `inlet`, `outlet` normals within `1e-12` of `-z`, `+z` (or the reverse; the test reports which); `hub` radial `[0.05, 0.05]`, `casing` `[0.15, 0.15]`, `rotor_interface` and `stator_interface` `[0.10, 0.10]`, each within `1e-12` relative; `rotor_sector`: `blade` normal null (negative control) | `1e-12` | tolerance table, "Same discrete problem by two routes" (only rounding separates the two) | about 1e-16 | about 1e4 | code verification |
| C5 | a4 | T5 `c5_revolution_measure_is_the_mrf_check_measure`: for every cell zone of `rotor_sector` and `rotor_stator_360` about `+z` through the origin, and for `rotor_stator_360` with origin `[0.01, 0, 0]`, the zone's `revolution` equals `MrfZone { omega: 3.0, cyclic_seams: false }.worst_non_axisymmetry` on `rcfd_fv::FvGeometry::new` of the same mesh | absolute difference `<= 1e-12` (the measure lies in `[0, 1]`) | the acceptance (a4: the MRF check's measure); tolerance table, "Same discrete problem by two routes" | about 1e-16 | about 1e4 | code verification |
| C6 | a4 | T5: `rotor_stator_360` about `+z`: `revolution` of `hub`, `casing`, the two interfaces, `inlet`, `outlet` and both zones at most `1e-12` (arithmetic (ii)); negative controls: about `+x` the `hub`'s measure exceeds `1e-3`; `rotor_sector`'s `blade` exceeds `1e-3` about `+z` | `1e-12`; `> 1e-3` | arithmetic (ii); tolerance table, "Same discrete problem by two routes" | about 1e-16; order 0.1 | about 1e4 | code verification |
| C7 | a5 | T6 `c6_adjacency`: `rotor_stator_360`: `rotor_interface` bounds `rotor` only, `stator_interface` `stator` only, `inlet` both, `interfaces` empty (two disconnected blocks, ADR 0935); a 12 x 12 cavity with cell zones `left` and `right` (cell centres below and above the middle of x), written by `rcfd_io::openfoam::write_dir` into `meshes/`: one interface `left`-`right` of 12 faces with the area of the test's sum within `1e-12` relative | exact; `1e-12` relative | the acceptance (a5); arithmetic (iii); tolerance table, "Same discrete problem by two routes" | as stated | 1 | code verification |
| C8 | a6, a7 | T7 `c7_suggestions_have_evidence_and_are_scored`: every suggestion has a non-empty `evidence` object, `applied` false, `kind` in `KINDS` and `feature` in `FEATURES`; the first suggestion of each region, as an assignment, scored by `rcfd_io::region_roles::score` against each truth file: correct, wrong, missing and share printed per mesh and over the four; asserted only that each mesh's counts sum to its truth regions | none (recorded); counts sum | the acceptance (a7: the score is recorded); D5 | 26 of 29 by D5 read against the truth table of ADR 0935 (a reading, not a limit) | none | code verification |
| C9 | a8 | T8 `c8_nothing_written`: the project tree (every path with its bytes) after all the calls of T1 to T7 for one project, including a server with `Policy::read_only()`, equals the tree before; the journal `.rcfd/edits.jsonl` unchanged | equal | the acceptance (a8) | equal | 1 | unchanged default output |
| C10 | a1 | T9 `c9_refusals` (negative control): neither `case` nor `path`, both, `path` `cases/cavity.toml` (outside `meshes/`), `meshes/none.msh`, `axis` `[0, 0, 0]`, `axis` of two numbers, `limit` 0: refused with -32602, -32602, 1004, 1202, -32602, -32602, -32602 | as stated | D6 | as stated | 1 | code verification |
| C11 | a9 | T10 `c10_tool_list_gains_only_inspect_mesh`: the in-process project list less `inspect_mesh` holds the golden's names, each entry byte for byte the golden's; `inspect_mesh` is class `read` with `readOnlyHint` true and comes right after `list_meshes`; the list without a project equals `golden/tools_list_default.json` byte for byte | as stated | the acceptance (a9); rule 3 | as stated | 1 | unchanged default output |
| C12 | a2 | U1 `page_cuts_to_the_budget` (`cargo test -p rcfd-workspace --lib`): 200 synthetic regions of about 1 000 bytes each: every page at most `TEXT_BUDGET`, pages joined give the 200 in order, `next_offset` set on every page but the last; a `limit` of 7 gives pages of 7 | as stated | D6; the acceptance (a2) | as stated | 1 | code verification |
| B1 | a10 | `git diff 8c3cb972 --stat` lists only: this ADR, `docs/roadmap/proposals/0938-F-1023.json`, `docs/mcp-tools.md` (the `inspect_mesh` row), `crates/rcfd-workspace/src/inventory.rs`, `crates/rcfd-workspace/src/lib.rs` (module line and doc mention), `crates/rcfd-mcp/src/project.rs` (descriptor and dispatch), `crates/rcfd-mcp/Cargo.toml` (dev-dependencies `rcfd-fv` and `rcfd-mesh`, workspace crates), `Cargo.lock` (those two lines), the new test file and its mutation patch; no golden, no existing test, no case or schema file | as stated | the brief (owned files); rule 3 | as stated | 1 | unchanged default output |
| B2 | a10 | `cargo test -p rcfd-api --release --test baseline_hashes` passes | pass | rule 3; tolerance table, "Bit-identity of default output" | pass | 1 | unchanged default output |
| B3 | a10 | `rcfd-workspace --lib`, `rcfd-mcp --lib`, `mesh_setup_f272`, `default_f1`, `doc_counts_f1021` pass, none edited | pass | rule 3; rule 7 | pass | 1 | unchanged default output |
| B4 | a9 | `project_list_f270`, `golden_every_tool_f1001`, `tool_list_f275`, `project_w48f`, `project_runs_w48f`, `tool_list_adr0730`: run once; each either passes or fails only at an assertion of the project list's entries or count, the failure naming `inspect_mesh` or a count one above the literal; these are the lead's re-record (D8) | as stated | rule 3 (the additive class) | some fail as stated | 1 | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case.

The registered runs, once each, in the worktree with `CARGO_TARGET_DIR` in the scratch folder and `CARGO_BUILD_JOBS=8`,
after `python scripts/fmt_check.py rcfd-workspace rcfd-mcp` and `cargo clippy -p rcfd-workspace -p rcfd-mcp --release
--all-targets -- -D warnings`:

- R1: `cargo test -p rcfd-mcp --release --test inspect_mesh_f1023 -- --test-threads=1 --nocapture` (T1 to T10).
- R2: `cargo test -p rcfd-workspace --release --lib` (U1 and the existing unit tests); `cargo test -p rcfd-mcp --release
  --lib`; `cargo test -p rcfd-mcp --release --test mesh_setup_f272 --test default_f1 --test doc_counts_f1021`;
  `cargo test -p rcfd-api --release --test baseline_hashes`.
- R3: `cargo test -p rcfd-mcp --release --no-fail-fast --test project_list_f270 --test golden_every_tool_f1001 --test
  tool_list_f275 --test project_w48f --test project_runs_w48f --test tool_list_adr0730` (B4).

Beside these, by rule 7: `cargo test -p rcfd-cli --release --test docs_site`, `python scripts/roadmap_proposals.py check`
on the proposal file, and `python scripts/process_report.py --check`. Each is made once; an output already shown is not
made again.

## Negative controls and planned mutations

The negative controls are in C4 (the blade has no normal), C6 (another axis, the blade) and C10 (refusals). The mutations,
of `crates/rcfd-workspace/src/inventory.rs` unless named:

| Id | Mutation | Must be caught by |
|---|---|---|
| MU1 (committed, rule 16) | a face set's `area` as `abs(sum S_f)` instead of `sum abs(S_f)` | C3 |
| MU2 | the revolution measure divided by `abs(r)` instead of `abs(r_perp)` | C5 |
| MU3 | a cell zone's revolution measure also over faces with both sides in the zone | C5 |
| MU4 | a patch's `bounds` taken from the zone of the cell whose index is the face's index, instead of the face's owner | C7 |
| MU5 | `next_offset` left null when a page is cut by `limit` | C1 or C12 |
| MU6 | suggestions given an empty `evidence` object | C8 |
| MU7 | `normal` given for every face set, planar or not | C4 |
| MU8 | the tool's class `write_files` instead of `read` (in `project.rs`) | C11 |

MU1 is committed as `crates/rcfd-mcp/tests/inspect_mesh_f1023.mutation.patch` (made with `git diff`), first line
`# expect-fail: cargo test --release -p rcfd-mcp --target-dir target/mutation --test inspect_mesh_f1023 c3_counts_areas_volumes_equal_the_mesh_sums`.

The mutations are applied by a script, one at a time, to a single `git archive` copy of the branch head (after the patch
commit) in the scratch folder, made a git repository, by exact text replacement (each old text checked to occur once), the
source restored before the next, all built in the copy's `target/mutation`. Before each run `git diff --stat` in the copy
shows the changed source; a mutant that does not compile is not a run and is reported. Each mutant runs once
`cargo test --release -p rcfd-mcp --target-dir target/mutation --test inspect_mesh_f1023 --no-fail-fast -- --test-threads=1`,
and MU5 also `cargo test --release -p rcfd-workspace --target-dir target/mutation --lib inventory`. MU1 is applied by `git
apply` of the committed patch and its first line's command is run in the copy. MU0, the copy without a mutation, is run
first the same way and must pass.

## Size

Size (agent): done; 0; 0; 2; 160000

(Expected done: a read-only query over a built mesh, no solver change. No further registration and no heavy run. Two
questions for the maintainer, of scope. Bytes read: about 160000.)

## Decision rule

- **done** for F-1023: every clause holds in its registered run with no amendment of this registration (C1 to C12 met,
  C8 recorded); the defaults are bit-identical (B1 to B3, and B4 as stated); and each of MU1 to MU8 is caught by the check
  it must be caught by. The golden edit of D8 waits for the maintainer's word at the merge and does not decide the status.
- **partial**: otherwise, with the new tests built and the defaults bit-identical: a check missed (recorded as a miss with
  its number and cause, held by rule 2 as a `*_known_miss` record after an amendment), a check met only after an
  amendment, a check not run or not decided, or a mutation not caught.
- **todo**: the code does not build, or a default (B1 to B3) changes.

## What is not covered

- Node sets: `rcfd_mesh::Mesh` carries none (ADR 0932, problem 7), so the inventory lists none and says so; a Gmsh boundary
  group used as a node set reaches rcfd as a patch and is listed as one. Node sets in `Mesh` come with F-1036's reader.
- Tags of an OpenFOAM folder or a generator mesh: the formats have none. A name used in two dimensions is not reported.
- The sidecar `meshes/<name>.import.json` and the length unit (F-1024); applying a suggestion (open decision 4 of ADR 0932:
  the client confirms each role through the case keys).
- A recorded session of a real client.

## Open questions for the maintainer

1. **Where the inventory lives.** Options: (a) `rcfd-workspace` beside the other mesh commands, answered outside its
   `COMMANDS` so that the Studio's command list does not change (recommended: one implementation for both front ends later,
   no Studio change now); (b) in `rcfd-mcp` only. Taken on the maintainer's standing instruction of 2026-11-11 (take the
   recommendation): (a). Whether the Studio should also offer it as a command is scope, and is left open.
2. **Suggestion rules.** The rules of D5 were written knowing the eval set. Options: (a) keep them and score them on more
   meshes when ADR 0935's set grows (its question 2, answered (a)) (recommended); (b) withhold a score until a held-out set
   exists. This is scope, so it is listed and not taken.

## Amendment 1 (2026-11-30): two defects of the set-up found by R1, C5 and C11

Written and committed after the registered run R1 (logged in the scratch folder as `r1.log`) and before any corrected
run. R1 gave: T1 to T4, T6, T7 and T9 passed (C1 to C4, C7, C8, C10 met; C8's score recorded); T5, T8 and T10 failed.
Recorded here as they came out:

- **T5 (C5, C6) not decided.** The test stopped before any comparison: `rcfd_fv::geometry::FvGeometry::new` on
  `rotor_sector` as `rcfd_io::openfoam::read_dir` returns it refused the mesh with `Mesh("periodic patches
  seam_lo/seam_hi are not matched by the periodic transform")`. The reader declares the two seams `Cyclic` without their
  rotation, and the geometry checks a translational match. The reference of C5 could not be built on that mesh; the
  inventory itself answered (T1 to T4 read the same mesh). The `rotor_stator_360` rows of C5 and every row of C6 were not
  reached. A defect of the check's set-up (rule 2), not a result of the inventory.
- **T8 (C9) not decided.** It calls T5's body and stopped at the same refusal before its second snapshot.
- **T10 (C11) missed, by two defects of the comparison.** Measured: `inspect_mesh` is listed right after `list_meshes`,
  class `read`, `readOnlyHint` true (met); the project list has 61 tools, of which 60 less `inspect_mesh`, against the
  golden's 76; the list without a project differs from `tools_list_default.json`. Diagnosis from the existing tests read
  after the run (`default_f1.rs` lines 30 to 60; `project_list_f270.rs`'s `HIDDEN`): the project golden also holds the 16
  session tools that project mode hides (`SESSION_ONLY`, ADR 0195 P1), and the default golden holds 37 tools, the live list
  without a project those and `create_project` (ADR 0731 P3). The registered comparison left both out.

Corrections, each in a new test; the three tests above are kept as ignored records named `*_known_miss`, their limits
intact (rule 2):

- `c5_revolution_measure_is_the_mrf_check_measure_corrected`: C5 and C6 unchanged, except that the reference geometry of
  each mesh is built from the mesh as read with every `Cyclic` patch turned `Generic`, `periodic_with` and `rotation` set
  to none (through its public `MeshTopology` and `Mesh::from_topology`). With `cyclic_seams` false the MRF measure does not
  use the pair, so its face set and values are those of the registered reference; the inventory is called as registered.
- `c8_nothing_written_corrected`: C9 unchanged, calling the corrected body of C5.
- `c10_tool_list_gains_only_inspect_mesh_corrected`: C11 with the live project list less `inspect_mesh` compared with the
  project golden less the 16 names of `rcfd_mcp::SESSION_ONLY` (same names, each entry byte for byte), and the live list
  without a project less `create_project` compared with the default golden byte for byte; the place and class of
  `inspect_mesh` as registered.

They run once, R1c: `cargo test -p rcfd-mcp --release --test inspect_mesh_f1023 corrected -- --test-threads=1
--nocapture`. No limit, check, mutation or other row changes. By the decision rule an amendment makes the item partial,
whatever R1c gives.

## Addendum 1: results (2026-11-30)

Commits: 499b639a (this registration, alone), b5eee1c0 (the code, the tests and the `docs/mcp-tools.md` row), 92cbde99
(the committed mutation MU1), 9db8e1c9 (amendment 1, after R1), 13a5a404 and 5ef5b453 (the known-miss records and the
corrected tests; the second keeps the corrected C11 test, missed in R1c, as a record). Runs with `CARGO_TARGET_DIR` in
the scratch folder and `CARGO_BUILD_JOBS=8`; logs `r1.log`, `r1c.log`, `r2r3.log`, `r2b.log`, `mutants.log`,
`mutants.out` and `mutants2.out` in `f1023-inspect-mesh-tool-scratch`. fmt (`scripts/fmt_check.py rcfd-workspace
rcfd-mcp`) and clippy (`-p rcfd-workspace -p rcfd-mcp --release --all-targets -D warnings`) clean before R1 and before R1c.

| Id | Limit | Measured | Met |
|---|---|---|---|
| C1 | 0 differences; 36 000 bytes | five inputs (four eval meshes, the cavity case), all pages at `limit` 3: names equal, 0 node sets with the note, largest page 3 144 bytes, `next_offset` null on the last page only | yes |
| C2 | as stated | every field on every region; `cad_export` 10 elementary tags; `solid_blade` 1, 2, 3 physical; OpenFOAM and generator tags null | yes |
| C3 | exact; `1e-12` relative | counts 0 differing; area and volume relative difference 0 on all five; centroid at most `1.3e-16 L`; boxes 0 differing; patch faces equal boundary faces (342, 224, 38, 224, 336) | yes |
| C4 | `1e-12` | inlet `[0, 0, -1]`, outlet `[0, 0, 1]`; radii 0.05, 0.15, 0.10, 0.10 to at most `3e-16` relative; blade normal null | yes |
| C5 (R1) | `1e-12` | not decided: the reference `FvGeometry` refused `rotor_sector` (cyclic seams without rotation), before any comparison | **no** (record `..._known_miss`) |
| C5 (R1c, amendment 1) | `1e-12` | five zone comparisons, largest difference `1.1e-16` (`rotor_sector` rotor 0.99990; `rotor_stator_360` off axis 0.2068 and 0.1014) | yes |
| C6 (R1c) | `1e-12`; `> 1e-3` | the eight surfaces at most `6.9e-16`; hub about `+x` 0.605, blade 0.967 | yes |
| C7 | exact; `1e-12` | `rotor_interface` bounds rotor, `stator_interface` stator, inlet both, 0 interfaces; two_zones one interface `left`-`right` of 12 faces, area equal | yes |
| C8 | none (recorded) | every suggestion with evidence, `applied` false, in the vocabulary; score 25 of 29 (0.862): `rotor_sector` 7 of 8 (`rotor` missing: the reader declares the seams cyclic without a rotation, so Z2 did not fire), `rotor_stator_360` 8 of 8, `solid_blade` 0 of 3 (`root` suggested inlet, `wetted` wall, `blade` none), `cad_export` 10 of 10; D5 read 26 | recorded |
| C9 (R1) | equal | not decided (stopped in C5's body) | **no** (record) |
| C9 (R1c) | equal | 31 paths before and after, none changed, journal unchanged, after C1 to C8 and C1 on a read-only server | yes |
| C10 | as stated | the seven refusals with -32602, -32602, 1004, 1202, -32602, -32602, -32602 | yes |
| C11 (R1) | as stated | place and class met (after `list_meshes`, read); list comparison missed (the golden holds the 16 session tools; the default golden lacks `create_project`) | **no** (record) |
| C11 (R1c) | as stated | default list less `create_project` equal byte for byte; place and class met; project list missed: 9 entries of the golden's 7c960bb part (`design_run_operating_map`, `design_run_study`, `design_evaluate`, `edit_case`, `write_note`, `start_run`, `pause_run`, `resume_run`, `cancel_run`) differ from the live ones by the changes `project_list_f270.rs` takes off | **no** (record `..._corrected_known_miss`) |
| C12 | as stated | U1: 6 pages, 200 regions joined in order, `limit` 7 honoured | yes |
| B1 | as stated | `git diff 8c3cb972 --stat`: this ADR, the proposal file, `docs/mcp-tools.md` (one row), `inventory.rs`, `rcfd-workspace/src/lib.rs` (module line and doc mention), `project.rs` (descriptor and dispatch), `rcfd-mcp/Cargo.toml` (dev-dependencies), `Cargo.lock` (two lines), the test file and its patch | yes |
| B2 | pass | `baseline_hashes` 3 passed, 1 ignored (existing) | yes |
| B3 | pass | `rcfd-workspace --lib` 27 passed; `rcfd-mcp --lib` 18 passed, 1 ignored; `default_f1` 2 and `doc_counts_f1021` 4 passed; `mesh_setup_f272`: 1 passed, `c8c` not decided (`rcfd.exe` is not built in this target folder; the test needs it next to `rcfd-mcp`) | yes, one test not decided |
| B4 | as stated | `tool_list_adr0730` passed; `golden_every_tool_f1001`: "inspect_mesh is not in the golden"; `project_list_f270` line 382: `inspect_mesh` where `list_meshes` was expected; `project_w48f` lines 120 (the name set gains `inspect_mesh`) and 137 (61 against 60); `tool_list_f275` line 134 (61 against 60); `project_runs_w48f` line 354 (61 against 60), and its `f3_f11` not decided (`rcfd.exe` missing) | yes, one test not decided |

Mutations, on one `git archive` copy of 5ef5b453 in `target/mutation`; MU0 passed (9 passed, 4 records ignored):

| Id | Caught by | Result |
|---|---|---|
| MU1 | C3 | caught; also by `git apply` of the committed patch and its `expect-fail` command (exit 101) |
| MU2 | C5 | caught (corrected test) |
| MU3 | C5 | caught (corrected test) |
| MU4 | C7 | caught |
| MU5 | C1 or C12 | caught by both |
| MU6 | C8 | caught; its first form did not compile (not a run) and was written again as an empty `evidence` object |
| MU7 | C4 | caught |
| MU8 | C11 | **not caught by C11**, whose tests are known-miss records; caught by C9 (the read-only server refuses the call). Its first text matched four places and was not applied; corrected before its run |

Deviations: amendment 1 (the C5 and C11 set-up defects found by R1); the corrected C11 missed again in R1c; in R2, U1 ran
twice (a filtered run before the whole `--lib` run); the first attempt of `baseline_hashes` and R3 did not compile because
the disk E: was full (other builds on the machine; no test ran), and both were made once when space came back. Not run:
`mesh_setup_f272`'s `c8c` and `project_runs_w48f`'s `f3_f11` (they need `rcfd.exe`, not built here). Actual size:
partial; 0 further registrations; 0 heavy runs; 2 questions; about 200000 bytes read.

The additive golden edit for the lead (D8), with the maintainer's word: insert the live `inspect_mesh` entry (printed by
T10 in `r1.log`) into `tools_list_project_f270.json` after the golden's `list_meshes`; add `inspect_mesh` to `ADDED` of
`project_list_f270.rs` after `list_meshes`; raise the project counts 60 to 61 in `project_w48f.rs` (line 137, and the
name set at line 120), `tool_list_f275.rs` (line 134, 38 to 39 project tools) and `project_runs_w48f.rs` (line 354); the
counts of `docs/mcp-tools.md` from 39 and 60 to 40 and 61; the Studio inventory `apps/studio-web/capabilities/inventory.json`
if it lists MCP tools. The default list and its golden do not change.

Decision by the registered rule: **partial**. The inventory's checks hold (C1 to C10, C12), the defaults are
bit-identical and seven of eight mutations are caught by their check, but C5 and C9 held only after amendment 1, C11
missed twice by defects of its comparison, and MU8 was not caught by C11.

## For the lead: roadmap entries

> Proposed status: partial.

> ADR 0938, 2026-11-30, partial: inspect_mesh, a read-only project tool, lists every cell zone, patch and face zone of a case's mesh or a meshes/ mesh with kind, tag, counts, volume or area, centroid, box, planar normal, radial extent, the MRF check's revolution measure (equal to it within 1.1e-16) and adjacency, paged under 36 000 bytes, with suggested roles and evidence scoring 25 of 29 on the F-1022 set; sums equal the mesh's exactly and nothing is written; C5 needed amendment 1 and the tool-list comparison C11 missed twice by defects of the comparison.

> Gap: The inventory's checks hold, but C5 held only after amendment 1 and C11 (the tool list less inspect_mesh against the golden) missed by defects of its comparison, so MU8 was caught only by the nothing-written check; the additive golden edit (the inspect_mesh entry, ADDED and the count literals, docs counts 40 and 61) waits for the maintainer; node sets are listed as none because Mesh carries none.

## Answers of the maintainer (2026-11-30), written by the lead

Taken by the lead on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always): question 1: option (a). Question 2: option (a). The additive golden edit was approved by the maintainer on 2026-11-30 and made by the lead before the merge. The partial status is answered with ADR 0945, ADR 0938's checks run again on main from the start (rule 13).

Merged at 014343ee.
