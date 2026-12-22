# ADR 1298: F-1248 registration: validate_case MG007, every faulty cell of a mesh read that fails Mesh::validate

Status: **REGISTERED 2026-12-22, written before any code of F-1248 and before any run of its checks.** The arithmetic below is
a script of the scratch folder that uses no code of rcfd. Results go in addenda at the end; nothing above them is changed
after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief
`docs/adr/briefs/f1248-every-faulty-cell.md` ([the brief](briefs/f1248-every-faulty-cell.md)) under
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1248-every-faulty-cell` at
4fda3080f (the fixed commit of every comparison below). Scratch folder
`E:/projects/cfd/w49i-work/f1248-every-faulty-cell-scratch`, `CARGO_BUILD_JOBS=2`.

Size (agent): done; 0; 0; 0; 250000

## The item

F-1248, deps F-1079. Its acceptance by clause: a0 the limits registered here; a1 where a mesh read fails `Mesh::validate`, the
readers give the topology read before the build; a2 rcfd-mesh gives the fault of every cell by validate's own checks; a3
`validate_case` reports MG007 with the count and the first cells; a4 on seeded meshes with a registered number of faulty cells
the count equals it; a5 `Mesh::validate`'s result and message and the quality report are unchanged; a6 defaults bit-identical;
a7 nothing is written.

## What was read

AGENTS.md, the rules and the brief, whole. ADR 1077 and ADR 1251 in most parts; the MG007 row of ADR 0941. Code: `rcfd-mesh`
`mesh.rs` (the build, `validate`), `quality.rs` (`check_mesh_with`); `rcfd-api` `validate_case.rs`, `sim.rs` (`build_mesh` and the
dispatch of the readers), `solid_case.rs` (`mesh`, `set_names`), `solid_case/shell_sections.rs` (`read_with_shells`); in `rcfd-io` the
end of every reader (`common.rs`, `openfoam.rs`, `container.rs`, `native_mesh.rs`, `cgns.rs`, `fluent.rs`, `gmsh.rs`,
`gmsh_solid.rs`, `exodus.rs`, `calculix.rs`, `recipe.rs`, `lib.rs`). No external source: the item uses the checks the code has.

## Design

**D1, one set of checks.** The body of the loop over cells of `validate` becomes one private function that gives the fault of
one cell or none (fewer than 4 faces, a directed edge twice, an edge without its reverse, area vectors that do not sum to
zero, a volume not positive), in the order of today, as a small value whose `Display` is today's text. `validate` calls it
cell by cell and stops at the first; the new `Mesh::faults(topology, keep)` calls it for every cell. There is no second copy.

**D2, the count.** `count` is the number of cells for which D1's function gives a fault: at most one per cell, the one
`validate` would name for that cell. The checks of `validate` that are not about a cell (the order of the faces, the patches,
the direction of an internal face, the zones) stop it with no faulty cell of their own; they are not turned into cells. If
the only fault is such a one, MG007 is given with `count` 0 and quotes it: the read did fail `Mesh::validate`.

**D3, the bound.** One pass over the cells, the cost of `validate` on a good mesh, and one more derivation of the
geometry. Only the first 5 faulty cells are kept with their text (5 as `MAX_PAIRS` of MG006), whatever the count.

**D4, the readers.** `Mesh::from_topology`, `from_face_lists` and `from_cell_faces` each get a sibling `*_keeping` with an
out-parameter `failed: &mut Option<MeshTopology>`: where `validate` refuses the mesh, the topology is moved there, not copied. The
present functions call the sibling with a place that is dropped, so the errors and the meshes are the same values. Each
reader of a case's mesh gets the same sibling and hands the place down. A failure before `validate` (a file that does not
parse, a point number out of range, a face of a cell list with no area) leaves the place empty.

**D5, the sources, by name.**

| Source | MG007 |
|---|---|
| OpenFOAM `polyMesh` folder | yes |
| native mesh file (`.rcfdmesh`, section `fv/mesh`) | yes; a block of `provided/interface_blocks` that fails: not available (it is not the case's mesh) |
| Gmsh `.msh`, 2.x and 4.1 | yes, in a flow case and a solid case (with `mesh.prisms` and `[shell_sections]` too) |
| Fluent `.msh`/`.cas`, 3D and extruded 2D | yes |
| CGNS | yes |
| Exodus II (netCDF classic) | yes, flow and solid; the HDF5 form is refused by its reader before any mesh |
| CalculiX deck | yes, flow and solid |
| mesh recipe `*.recipe.json` | yes, for the read of its source; a step works on a mesh that passed |
| the generators, and every step after the read (`mesh.scale`, `periodic_pairs`, `interfaces`, `exclude`, `transform`) | no: not a mesh read; the first fault stays in VC110 |
| the solid mesh of a native file (section `solid`) | no: it does not go through `Mesh::validate` |

**D6, the diagnostic.** Right after the VC110 or VS110 of the read: code `MG007`, severity error (ADR 0941), check `topology`,
path `mesh.file`, region null, with `count`, `cells_total` and `first_cells` [{`cell`, `fault`}], cells numbered from 0 as in
validate's message. The flow path takes the topology from its one build. The solid path reads the file once more after a
failed build (as `set_names` does today). VC110 and VS110 and every other diagnostic keep their bytes.

**D7, held.** The description of the tool `validate_case` and its golden do not name MG007 (the brief). The row of
`docs/mcp-tools.md` and `docs/mesh-quality.md` may.

## The seeds and their registered counts

**H (cell lists).** 12 hexahedra, each with 8 points of its own: cell c is the unit cube at x = 3c, with corner 6 (the
corner (1, 1, 1)) at height 1 + (c + 1)/1024. In the cells 2, 5 and 9 that height is −2. The readers of cell lists turn each
face away from the mean of the cell's corners. For the bad cell the script gives the products (face normal · face centre
less mean) −0.125, 0.125, 0.5, −0.25, −0.25, 0.5 in the reader's order of faces, for a cube −0.5, 0.5, 0.5, 0.5, 0.5, 0.5: three of the six faces
turn, none has product 0. A closed surface has two consistent orientations, all faces or their reverse; with some faces
turned and some not, the edge between a turned and an unturned face is run twice in one direction. So every bad cell is
faulty and no good one is (heights 1 to 1.012: signs as for the cube). **Count 3 of 12, first cell 2, cells 2, 5, 9.** Written as Gmsh
2.2 text, a CalculiX deck, Fluent text (faces with their cell), and as CGNS by `cgns_write` from the good mesh with the 8
bytes of each bad height replaced (each height occurs once).

**E (Exodus).** `exodus_cantilever_hex8.exo` (80 hexahedra, 20 x 2 x 2) with `coordy` of the corner nodes 20, 42 and 188
(0-based) moved by three cell heights to 0.15, −0.05 and −0.05. A corner node is in one cell. The script, over all 80 cells with
the owner's turn of each shared face: **count 3 of 80, cells 19, 20, 79**; undisturbed 0.

**O (face lists).** `box_mesh` 4 x 3 x 2 (24 cells) written by `openfoam::write_dir`, then changed as text or lists:

| Seed | Change | Count | Why |
|---|---|---|---|
| O1 | the loops of one boundary face of cells 3, 8 and 23 and of the first internal face whose two cells are neither of these, both at or above 12, reversed | 5 | a reversed face runs its edges as its neighbours do: each cell that holds it is faulty, one or two per face |
| O2 | x of every point negated | 24 | the mirrored mesh is closed and every volume changes its sign |
| O3 | the last boundary face dropped (faces, owner, the patch's size) | 1 | its cell is open |
| O4 | the first two internal faces exchanged (faces, owner, neighbour) | 0 | only the order of the faces is wrong |

**N (native).** `box_mesh` 20 x 20 x 20 with every x negated in the bytes of `fv/mesh`: **count 8000 of 8000**, 5 cells listed.

## Checks

New tests: `crates/rcfd-mesh/src/mesh/faults_f1248.rs` (unit tests, for the private build; V1 to V3), beside it the frozen copy
of `validate` at 4fda3080f, and `crates/rcfd-api/tests/validate_case_faulty_cells_f1248.rs` (S1 to S9; header `ADR 1298`, `F-1248`).
Each test has a folder of its own, by process id and test name.

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| V1 | a5 | `validate` against the frozen copy on 2000 topologies of a 3 x 3 x 2 box changed at random (fixed generator: loops reversed, points moved, faces, patches, zones and order changed) and on hand-made cases, so that each of the 13 texts of `validate` occurs | 0 different results or texts; 13 of 13 texts seen | the acceptance (unchanged); tolerance table, "Bit-identity of default output" | 0; 13 | 1 | unchanged default output |
| V2 | a2 | on the same meshes, `faults`: its count against the number of cells whose own faces alone, as a mesh of one cell, the frozen copy refuses with a fault of a cell; where the frozen copy names a cell, it is the first kept cell and its text | 0 different | the acceptance (validate's own checks) | 0 | 1 | code verification |
| V3 | a2 | `faults` with keep 5 on the mirrored 20 x 20 x 20 box | count 8000; exactly 5 kept, cells 0 to 4 | seed N; D3 | as stated | 1 | code verification |
| S1 | a1, a3, a4 | OpenFOAM O1 to O4 through `validate_case::validate` | one MG007 each, counts 5, 24, 1, 0; the cells listed are the first 5 of the seed's | the acceptance (the count equals the registered number); the seeds | as stated | 1 | code verification |
| S2 | same | native N, in a flow and in a solid case | one MG007 each, count 8000, `cells_total` 8000, 5 listed | same | as stated | 1 | code verification |
| S3 | same | H as Gmsh, CalculiX, Fluent, CGNS and through a recipe with no steps, in a flow case | one MG007 each, count 3 of 12, cells 2, 5, 9 | same | as stated | 1 | code verification |
| S4 | same | E, in a flow case | one MG007, count 3 of 80, cells 19, 20, 79 | same | as stated | 1 | code verification |
| S5 | same | solid cases: H as Gmsh, as Gmsh with `mesh.prisms`, as Gmsh with `[shell_sections]`, as CalculiX; E | one MG007 each, the counts of S3 and S4 | same | as stated | 1 | code verification |
| S6 | a3, a4 | no MG007 where the read does not fail `validate`: every seed unchanged (H in its 4 forms and the recipe, E, O, N); O with a point number out of range (VC110 only); O good with a `periodic_pairs` entry that names no patch (VC110 from the later step) | 0 MG007; VC110 present in the last two | the acceptance ("where a mesh read fails") | 0 | 1 | code verification |
| S7 | a5 | in S1 to S4, the VC110 message is `<path>: <text>` with the text of the reader's present public function; MG007 comes right after it; the texts of the listed cells begin with validate's own where it names a cell | 0 different | the acceptance (result and message unchanged) | 0 | 1 | unchanged default output |
| S8 | a7 | every file of every project of S1 to S6 before and after, by bytes | 0 changed, added or removed | the acceptance (nothing is written) | 0 | 1 | code verification |
| E1 | a6 | `cargo test --release --lib -p rcfd-mesh -p rcfd-io -p rcfd-api -p rcfd-mcp` | 0 failed | rule 7 | 0 | 1 | unchanged default output |
| E2 | a6 | rcfd-io's test files of the readers changed: `calculix_f1037`, `calculix_every_face_f1037`, `calculix_same_shape_f1135`, `calculix_surface_elements_f1136`, `calculix_wedge_f1159`, `cgns_export_f103`, `cgns_reader_f014`, `exodus_f1036`, `f1022_region_role_eval`, `fluent_3d_w39a`, `gmsh_periodic_f1025`, `gmsh_periodic_geometric_f1060`, `gmsh_samples`, `gmsh_shell_solid_f1039`, `gmsh_wedge_f1042`, `gmsh_wedge_refusal_f1157`, `interchange`; rcfd-mesh's `edit`, `measures` | 0 failed | rule 7 | 0 | 1 | unchanged default output |
| E3 | a5, a6 | rcfd-api: the three `validate_case_mesh_topology*_f1079`, `analysis_setup_f1123`, `solid_case_prisms_f1160`, `solid_case_shell_sections_f1040`, `rules_w19c`, `case_hashes_w48u`, `errors_catalogue_adr0730`; rcfd-mcp: `validate_case_f1032`, `validate_case_corrected_f1032`, `validate_case_feature_rules_f1116`, `rotor_rules_f1033`, `project_list_f270`, `doc_counts_f1021`, `inspect_mesh_f1023`, `build_mesh_f1088` | 0 failed | rule 2; rule 7 | 0 | 1 | unchanged default output |
| B1 | a6 | rcfd-api `baseline_hashes` | 0 failed | rule 3; tolerance table, "Bit-identity of default output" | 0 | 1 | unchanged default output |
| N1 | a5, a6 | at the results commit `git diff --stat 4fda3080f` names only the owned files; `quality.rs` and every golden, hash table and existing test are not among them | as stated | rule 2; rule 3 | as stated | 1 | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case.

**Owned files.** This ADR and its proposal `docs/roadmap/proposals/1298-F-1248.json`; `crates/rcfd-mesh/src/mesh.rs` and
`crates/rcfd-mesh/src/mesh/`; the readers named under "What was read"; `crates/rcfd-api/src/validate_case.rs`, `sim.rs`,
`solid_case.rs`, `solid_case/shell_sections.rs`; the new test and its `.mutation.patch`; `docs/mcp-tools.md`,
`docs/mesh-quality.md`.

**The registered run.** Release profile, on the code commit, each check once. A test that does not compile or a file name of
E2 or E3 that does not exist is not a run. After it `scripts/fmt_check.py` (or `rustfmt --check` on the tracked files) and
clippy with `-D warnings` for rcfd-mesh, rcfd-io and rcfd-api, `docs_site`, the proposal check, `git apply --check` of every
tracked `*.mutation.patch`, `process_report.py --check`, and one hosted gate.

## Negative controls and mutations

Negative controls: S6 and the undisturbed boxes in V1. Mutations, each on a scratch copy with a `CARGO_TARGET_DIR` of its own:

| Id | Mutation | Catcher |
|---|---|---|
| MU1 | `faults` stops at the first faulty cell | S1 (committed) |
| MU2 | the shared cell check leaves out the test for a directed edge used twice | V1 |
| MU3 | the shared cell check tests the volume before the edges | V1 |
| MU4 | `faults` keeps every faulty cell | V3 |
| MU5 | the OpenFOAM reader does not hand the place down | S1 |
| MU6 | the shell and prism route of the Gmsh solid reader does not hand it down | S5 |

MU1 is committed as `crates/rcfd-api/tests/validate_case_faulty_cells_f1248.mutation.patch`.

## Decision rule

Done if every row is met in its registered run and MU1 to MU6 are each caught by their catcher. Partial if a row is missed, a
mutation is not caught, or a run is not made. A faulty set-up of a test is amended before the corrected run, with no limit
changed; a defect of the library found by the registered run makes the item partial until a clean run again.

## Not covered

Faulty faces are not counted (the direction of an internal face, the order): MG007 quotes the first. `Mesh::validate`'s area-sum
fault has no seed file: a closed set of loops sums to zero, so only V1 reaches it, by a changed area vector. Meshes that a
step after the read spoils. `analysis_setup` and `rcfd validate`, which report the first fault as before.

## Open questions for the maintainer

None.

## Addendum 1: results (2026-12-22)

Written by Claude Opus 5.6 (`claude-opus-5-6`). Nothing above this addendum is changed. Commits: cec89692d this registration,
alone; a6ee71d8d the code, the tests and the two pages; bd0c0262d the committed mutation MU1; then the results commit. The run was
made once, on bd0c0262d, in the release profile.

| Id | Limit | Measured | Met |
|---|---|---|---|
| V1 | 0 different; 13 of 13 texts | 0 different on 2000 random meshes (714 valid) and 4 by hand; 13 of 13 | met |
| V2 | 0 different | 0 counts, 0 names (up to 18 faulty cells) | met |
| V3 | 8000; 5 kept, 0 to 4 | 8000; 5 kept, 0 to 4 | met |
| S1 | 5, 24, 1, 0 | 5 (cells 3, 8, 12, 13, 23), 24, 1 (cell 23), 0 | met |
| S2 | 8000 of 8000, 5 listed, flow and solid | the same, both | met |
| S3 | 3 of 12, cells 2, 5, 9 | the same in all 5 (Gmsh, CalculiX, Fluent, CGNS, recipe) | met |
| S4 | 3 of 80, cells 19, 20, 79 | the same | met |
| S5 | the counts of S3 and S4 | the same in all 5 | met |
| S6 | 0 MG007; VC110 in the last two | 0 in 10 calls; VC110 in the last two | met |
| S7 | 0 different | 0, in S1 to S5 | met |
| S8 | 0 | 0 files in 27 calls | met |
| E1 | 0 failed | rcfd-api 167 passed, rcfd-io 40, rcfd-mcp 18, rcfd-mesh 82; 0 failed | met |
| E2 | 0 failed | 0 failed in 19 files | met |
| E3 | 0 failed | 0 failed in 17 files | met |
| B1 | 0 failed | 3 passed, 1 ignored | met |

N1, `docs_site`, the proposal check, the patch check and `process_report --check` are made on the results commit; their output
and the gate's number are in the report to the lead.

**Mutations**, on a `git archive` copy with a target folder of its own, each compiled; the unchanged copy passed both test files
first. MU1 caught by S1 (and S2 to S5), MU2 by V1 (760 different), MU3 by V1 (12 different), MU4 by V3 (and V2), MU5 by S1,
MU6 by S5 (prisms and shells). 6 of 6 caught by their catcher.

**Deviations.** `fmt_check` and clippy (`--release`, `-D warnings`, `--all-targets`; clean) were made before the registered run,
on the same Rust text, not after it. S7 was checked in S5 too.

**Held.** The description of the tool `validate_case` (`crates/rcfd-mcp/src/project.rs`) and its golden
`tools_list_project_f270.json` do not name MG007, as the brief says. If it should: after "MG006 duplicated nodes (warning; count,
pairs)" the clause ", MG007 a mesh read that fails Mesh::validate (count of the faulty cells, cells_total, first_cells)", which
changes one existing string of the golden.

Size (actual): done; 0; 0; 0; 300000 (the bytes read are an estimate).

Decision by the registered rule: **done**, given N1 on the results commit.

### For the lead: roadmap entries

> Status: done.

> Note: ADR 1298, 2026-12-22, done: validate_case reports MG007 where the read of a mesh file fails Mesh::validate, with the number of faulty cells and the first five, found by the one function validate itself uses. The count equals the registered number on every seed: OpenFOAM 5, 24, 1 and 0 of 24, a native file 8000 of 8000, Gmsh, CalculiX, Fluent, CGNS and a recipe 3 of 12, Exodus 3 of 80, and five solid cases; no code on the good meshes or where another step refuses. validate equals a frozen copy of itself on 2000 changed meshes (all 13 messages), defaults and existing tests unchanged, nothing written, 6 of 6 mutations caught. The tool description does not name MG007 yet (golden edit, held).

## Addendum 2: amendment 1 (2026-12-22), written before the code it names and before the second run

Written by Claude Opus 5.6 (`claude-opus-5-6`). **The decision of addendum 1 is withdrawn: F-1248 is partial until the run below
is clean.** The patch check, the part of the registered run made on the results commit, failed: 5 of the 394 tracked mutation
patches no longer apply (`calculix_flow_f1137`, `cgns_route_f1232`, `exodus_flow_f1127`, `exodus_hdf5_f1139`,
`solid_case_prisms_f1160`), because a6ee71d8d changed lines of the readers' dispatch in `sim.rs` and `solid_case.rs` that they
hold as context. They are existing test-side records and are not edited; the code gives way.

**What changes in the design.** D4: the siblings of the readers stay, but the place is no longer handed through the case build.
`sim.rs`, `solid_case.rs`, `solid_case/shell_sections.rs` and `gmsh_solid.rs` get their text of 4fda3080f back, but for one new function
in `sim.rs`, `failed_topology(path)`: it reads the mesh file once more, by the same tests of the file as the dispatch, through
the siblings, and gives the topology that `Mesh::validate` refused, or none. D6: both paths of `validate_case` call it after a
build that gave VC110 or VS110 for a mesh file inside the project. Where the build failed at a later step, the second read
succeeds and there is no MG007. A solid case's `.msh` is read there by the flow reader, whose cells are those the solid
readers build from (with `[shell_sections]` the shells are taken out of the patches, not of the cells). The cost is one more
read of a file that has just failed. The order of the readers now stands in two places: a file one of them sends elsewhere
gives no MG007 rather than a wrong count.

**What does not change.** Every check, seed, count and limit of the table; no test is changed. MU6 has lost its line; in its
place **MU6b**: the solid path does not ask for the topology; catcher S5.

**The second run**, once, on the commit of this change: V1 to V3, S1 to S8, E1 to E3, B1, `fmt_check`, clippy, MU1 to MU5 and
MU6b, then N1, `docs_site`, the proposal check, `git apply --check` of every tracked patch (limit: all apply) and
`process_report.py --check`. Decision rule as registered.

## Addendum 3: results of the second run (2026-12-22)

Written by Claude Opus 5.6 (`claude-opus-5-6`). Nothing above this addendum is changed. Commits: ed48d5f5d amendment 1, alone;
79ddff697 its code; then this results commit. The run was made once, on 79ddff697, with the text of the tests as in the first run.

Every row of the table was met with the numbers of addendum 1: V1 0 different, 13 of 13 texts; V2 0 and 0; V3 8000, 5 kept; S1 5,
24, 1, 0; S2 8000 twice; S3 3 of 12 in 5 forms; S4 3 of 80; S5 in 5 solid cases; S6 0 MG007 in 10 calls; S7 0 different; S8 0
files in 27 calls; E1 (167, 40, 18 and 82 passed), E2 (19 files), E3 (17 files) and B1 (3 passed) 0 failed. `fmt_check` and
clippy clean, made before the run on the same Rust text. Every tracked mutation patch applies on 79ddff697.

Mutations, on a new copy with a target folder of its own: MU1 caught by S1 (and S2 to S5), MU2 and MU3 by V1, MU4 by V3 (and V2), MU5
by S1, MU6b by S5 (and S2). 6 of 6 caught by their catcher.

Size (actual): done; 0; 0; 0; 350000 (the bytes read are an estimate). What is held is as in addendum 1.

Decision by the registered rule: **done**, given N1, `docs_site`, the proposal check, the patch check and `process_report --check`
on the results commit. The status and the note under addendum 1 stand; the proposal file holds the same note.
