# ADR 1077: F-1079 registration: validate_case's mesh-topology diagnostics MG002 to MG006

Status: **REGISTERED 2026-12-05, written before any code of F-1079 and before any run of its checks.** Before this text
nothing of F-1079 was written in the repository and nothing of it was compiled or run: the files under "What was read"
were read, the seed meshes and cases below were written in the scratch folder by `make_seeds.py`, and `rcfd validate`
and `rcfd solid --check` (the scratch target's release binary built at the base, which has no F-1079 code) were run on
them, with the output quoted below. Results go in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1079-validate-case-mesh-topology.md` ([the brief](briefs/f1079-validate-case-mesh-topology.md)) and
follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch
`f1079-validate-case-mesh-topology`, fixed base e3e65a071e5bf0b114e382fc8f943f71fca8ddf6 (e3e65a071, the lead's briefs
commit on main 974002582; never `origin/main`). Scratch folder `E:/projects/cfd/w49i-work/f1079-validate-case-mesh-topology-scratch`,
with its own `CARGO_TARGET_DIR` (`target`) and `CARGO_BUILD_JOBS=8`.

Size (agent): partial; 1; 0; 2; 260000

## Checks

The new test file `crates/rcfd-api/tests/validate_case_mesh_topology_f1079.rs` (header `ADR 1077`, `F-1079`) calls
`rcfd_api::validate_case::validate` (the library of the `validate_case` tool, ADR 1007 D2) on cases copied with their
meshes into one scratch project, prints its numbers and `met` or `MISSED` per row before its one assertion. "MG
diagnostics" below are the diagnostics whose code starts with `MG`.

| Id | Clause | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| T1 | MG002 | seed `f_mg002` (`t1_empty_patch_and_zone`): MG002 diagnostics | exactly 2, both errors: path `boundaries.spare` region `spare`, and path `mesh` region `void` | the acceptance (a named region or patch with no cells or faces) | 2 | 1 | code verification |
| T2 | MG003 | seed `f_mg003` (`t2_disconnected_component`): MG003 diagnostics | exactly 1, error, path `mesh`, region `stator`, `cells` 64 | the acceptance (a component not joined and with no pressure reference) | 1 | 1 | code verification |
| T3 | MG005 | seed `s_mg005` (`t3_non_manifold_skin`): MG005 diagnostics | exactly 1, error, region `blade`, `nonmanifold_edges` 1, `free_edges` 0 | the acceptance (the counts of rcfd-mesh's surface diagnostics) | 1 | 1 | code verification |
| T4 | MG006 | seed `f_mg006` (`t4_duplicated_nodes`): MG006 diagnostics | exactly 1, warning, region `left`, `count` 4 | the acceptance (points within the fraction D5 that are not one node) | 1 | 1 | code verification |
| T5 | all codes | the four meshes of the evaluation set of F-1022 (`t5_evaluation_set_is_clean`): `c01` on rotor_stator_360, `e_sector` on rotor_sector, `e_cad` on cad_export.msh, `s00` on solid_blade.msh | each mesh built (no VC110 or VS110 at `mesh` or `mesh.file`); 0 MG diagnostics | the acceptance (none of the evaluation set's clean meshes) | 0 | 1 | code verification |
| T6 | all codes | one case per generator of `mesh.generator`, 16 (`t6_generator_meshes_are_clean`): `[mesh] generator = <g>` and nothing else, except `annulus_3d_stage` with `mixing_plane` enabled between `plane_out` and `plane_in` (the use its schema text names) | 0 MG diagnostics over the meshes that build; a generator whose mesh does not build is recorded as not run | the acceptance (none of the generator meshes) | 0; 16 of 16 built | 1 | code verification |
| T7 | all codes | every case of `example-projects/*/cases` (`t7_shipped_examples_are_clean`) | 0 MG diagnostics | the acceptance; rule 3 (defaults) | 0 | 1 | unchanged default output |
| T8 | nothing is written | every call of T1 to T6 (`t8_nothing_is_written`): the project's files before and after, by bytes | 0 changed, added or removed | the acceptance (nothing is written) | 0 | 1 | code verification |
| E1 | unchanged results | `cargo test -p rcfd-mcp --release --test validate_case_corrected_f1032 -- --test-threads=1` and the same of `validate_case_f1032` | 0 failed; passed and ignored as at the base | rule 2; rule 7; the acceptance (existing codes kept) | 0 failed | 1 | unchanged default output |
| DE | unchanged results | `cargo test --release --lib -p rcfd-api` | 0 failed | rule 3; rule 7 | 0 failed | 1 | unchanged default output |
| B1 | defaults' bits | `cargo test -p rcfd-api --release --test baseline_hashes` | 0 failed | rule 3; the tolerance table, row "Bit-identity of default output" (exact) | 0 failed | 1 | unchanged default output |
| N1 | Mesh::validate and the quality report keep their results | at the head H after the results commit: `git diff --stat e3e65a071 H` names only the owned files below; `git diff e3e65a071 H -- crates/rcfd-mesh crates/rcfd-io crates/rcfd-mcp crates/rcfd-api/tests/golden docs/roadmap.json docs/process/ledger.tsv` is empty | as stated | rule 2; rule 3; the acceptance | as stated | 1 | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case. MG007's full count and MG004 are not
checked: they are open questions (below), so the decision rule gives partial.

**Owned files, and no other:** this ADR; `crates/rcfd-api/src/validate_case.rs` (the new checks); the new test file, its
folder `crates/rcfd-api/tests/validate_case_mesh_topology_f1079/` (the four seed cases and their three meshes) and
`crates/rcfd-api/tests/validate_case_mesh_topology_f1079.mutation.patch`; `docs/roadmap/proposals/1077-F-1079.json`.
`rcfd-mesh` is not changed: every count used is already public (`surface::diagnose`, the `Mesh` accessors). The brief
places validate_case's code in `rcfd-workspace`; it is in `crates/rcfd-api/src/validate_case.rs` (ADR 1007, ADR 1018),
and that is the file changed. No golden, tool descriptor, `docs/` page or existing test changes.

**The registered run**, each command once, in the worktree with `CARGO_TARGET_DIR` the scratch folder's `target`,
`CARGO_BUILD_JOBS=8`, TMP and TEMP in the scratch folder. Before it, on the code commit C:
`python scripts/fmt_check.py rcfd-api` and `cargo clippy -p rcfd-api --all-targets -- -D warnings`.

1. On C: the set-up build `cargo build --release -p rcfd-cli -p rcfd-runner -p rcfd-mcp`; then
   `cargo test -p rcfd-api --release --test validate_case_mesh_topology_f1079 -- --test-threads=1 --nocapture` (T1 to T8).
2. On C: E1; DE; B1.
3. The mutations, on a copy.
4. After the results commit: N1; `cargo test -p rcfd-cli --release --test docs_site`;
   `python scripts/roadmap_proposals.py check --start 1159 docs/roadmap/proposals/1077-F-1079.json`;
   `git apply --check` of every committed `*.mutation.patch`; `python scripts/process_report.py --check`.

## The item

F-1079, phase 8, deps F-1032 and F-1023. Its acceptance, read from `docs/roadmap.json` by a script, clause by clause:
"Every limit not stated here is registered in the ADR before the run." (a0) "validate_case reports MG002 to MG005
(errors), MG006 (warning) and the full count for MG007 of ADR 0941's catalogue": a1 a named region or patch with no cells
or faces (MG002); a2 a face-connected cell component not joined by an interface or periodic pair and with no pressure
reference of its own (MG003); a3 inconsistent normals on a shell element set or coupling surface (MG004); a4 a
non-manifold or open surface where a closed one is needed, with the counts of rcfd-mesh's surface diagnostics (MG005);
a5 points within a registered fraction of the local edge length that are not one node (MG006); a6 every faulty cell of
`Mesh::validate` counted, not the first only (MG007). Checks: a7 each code fires on a seeded mesh at the expected region
and on none of the evaluation set's clean meshes (F-1022) or the generator meshes; a8 `Mesh::validate` and the quality
report keep their results; a9 nothing is written. The lead's decision of 2026-12-04 in the brief takes F-1079 on the
maintainer's standing instruction of 2026-11-26 (go with the recommended option always).

Rows: a1 T1; a2 T2; a4 T3; a5 T4; a7 T1 to T7; a8 N1, E1, DE; a9 T8; the defaults B1, T7, E1. a3 and a6 are open
(questions 1 and 2).

## What was read

AGENTS.md, the rules (version 6) and the brief, in full; ADR 1018 in full (the reading list); ADR 0941's catalogue
section "General 3D mesh topology" and its neighbours (lines 260 to 330, 440 to 470). Code at the base:
`crates/rcfd-api/src/validate_case.rs` in full; `crates/rcfd-mesh/src/mesh.rs` lines 1 to 300 (`PatchKind`, `Patch`,
`Zone`, `MeshTopology`, `Mesh`, `from_face_lists`, `from_topology`) and 480 to 600 (`validate`), and its public accessors
(by a search); `crates/rcfd-mesh/src/quality.rs` lines 247 to 330 (`check_mesh_with`, which pushes `validate`'s error);
`crates/rcfd-mesh/src/surface.rs` lines 1 to 35, 120 to 153 (`edge_groups`) and 345 to 630 (`DiagOptions`,
`Diagnostics`, `diagnose`); `crates/rcfd-api/src/sim.rs` lines 692 to 860 (`build_mesh`, the readers' dispatch, the
generators) and 1960 to 1990 (`solver.p_ref_cell`); `crates/rcfd-api/src/schema.rs` lines 72 to 80 (the generators) and
1205 to 1225 (`p_ref_cell`: "Cell whose pressure is pinned when no patch fixes the pressure level");
`crates/rcfd-api/src/init.rs` lines 150 to 180 (a patch fixes the pressure when `boundaries.<p>.pressure = "fixed"`);
`crates/rcfd-api/src/comp.rs` line 20 (`enabled`: `solver.algorithm = "compressible"`); the fields of
`crate::mixing_run::schema()` (`enabled`, `upstream_patch`, `downstream_patch`, ...); the doc text of
`crate::sim::sliding::schema`; `crates/rcfd-api/src/periodic_pairs.rs` lines 1 to 20; `crates/rcfd-io/src/openfoam.rs`
lines 200 to 332 (`read_dir`, which builds through `Mesh::from_face_lists`); `crates/rcfd-io/src/gmsh_solid.rs` lines 1 to
70 (shell groups are an option of the reader); `crates/rcfd-fem/src/mesh.rs`'s public `SolidMesh` and `ElementKind`
functions (by a search); `crates/rcfd-api/src/solid_case.rs` lines 573 to 590 (`SolidSetup`) and 1359 to 1392
(`set_names`, `build`); `crates/rcfd-mcp/tests/validate_case_corrected_f1032.rs` lines 140 to 232 (the harness: the
evaluation meshes, the shipped examples); its `c01.toml` and `s00.toml`; the evaluation set's files under
`crates/rcfd-io/tests/data/region_roles/` (the boundary and cellZones files of rotor_stator_360, the truth file of
rotor_sector, the head of solid_blade.msh); F-1022's, F-1023's and F-1027's acceptance texts (by a script).

No published source is needed and none is used: the components are the connected components of the cell graph (first
principles), the surface counts are those of `rcfd_mesh::surface::diagnose` (ADR 0030 part A), and the duplicate test is
derived in D5.

## Design

All the new checks run in `validate_case`'s flow and solid paths after the existing checks, on the mesh those paths
already build, and only push diagnostics with the codes below (check `topology`, the ADR 1007 D9 object, plus the extra
fields named). Nothing else in the library changes: a case read by anything other than `validate_case` gives the same
bytes, and `validate_case`'s existing codes, paths and texts are unchanged; its output gains MG diagnostics only where one
fires (additive).

**D1, MG002 (error).** Flow: every patch with `size` 0 (path `boundaries.<name>`), every cell zone and face zone with no
ids (path `mesh`); region the name. Solid, after a build that succeeds: every node, element and surface set of the built
mesh with no member (path `mesh`).

**D2, MG003 (error), flow only and not for `solver.algorithm = "compressible"` (the density fixes the pressure level).**
Cells are joined by every internal face (union-find); a cyclic patch joins every cell next to its faces with every cell
next to its partner's (`periodic_with`); with `mixing_plane.enabled` the cells next to `upstream_patch` and
`downstream_patch` are joined the same way. A group has a pressure reference of its own when one of its boundary faces is
on a patch with `boundaries.<p>.pressure = "fixed"`, or, when no patch of the mesh is so, it holds the cell
`solver.p_ref_cell` (the cell the solver pins then). With two or more groups, every group without a reference gives one
MG003 at path `mesh`, region the first cell zone (in mesh order) that holds the group's lowest cell (none if no zone does),
extra fields `cells` (its cell count) and `bbox` (its cells' centres' bounding box). One group alone gives nothing (the
pinned cell is its reference). The seed: rotor_stator_360 is two blocks merged without shared faces (its truth file:
"two rcfd_mesh::gen::annulus_3d blocks ... joined by rcfd_mesh::edit::merge_meshes"), the rotor zone is cells 0 to 47
(cellZones: `rotor ... 48( 0 1 2 ...`), so with no fixed pressure the pinned cell 0 serves the rotor and the stator group,
112 - 48 = 64 cells, has none. In c01 `outlet` fixes the pressure and has faces on both blocks (56 = 24 + 32 faces), so
c01 gives nothing.

**D3, MG005 (error), solid only, after a build that succeeds.** "The wetted surface of a solid that is meant to enclose
it" (ADR 0941): for every element set of the built mesh, its skin is the element faces of its solid elements whose
corner-node set occurs once among those faces (the boundary of the set's volume), each face split into triangles from its
first corner (a quadrilateral a b c d into a b c and a c d). `surface::diagnose` with the default options gives
`free_edges` and `nonmanifold_edges`; either above 0 gives MG005 at path `mesh`, region the set, with both counts and
`open_loops` (the number of closed loops of free edges). The skin of conforming elements has no free edge (each edge of
a face of the skin is shared with another face of the skin); two parts of one set that touch along an edge only give an
edge of four triangles. The seed: two linear tetrahedra (1 2 3 4) and (1 2 5 6) of the set `blade` that share the edge
1-2 and nothing else: 8 skin triangles, the edge 1-2 used by 4 of them, so `nonmanifold_edges` 1 and `free_edges` 0
(every other edge is used by exactly 2 triangles of its own tetrahedron).

**D4, MG006 (warning), flow and solid.** For each point used by a face (flow) or an element (solid), its local edge
length `h` is the shortest edge through it (face loops for flow, `ElementKind::edges` for solid). A pair of distinct
points `i < j` is a duplicate when `|x_i - x_j| <= f min(h_i, h_j)` with `f` of D5; in the flow mesh a pair of points on
the faces of two partner cyclic patches is not counted (the pair is declared). The pairs are found by a hash grid of
spacing `f h_max` (the 27 neighbouring cells), sorted; one MG006 at path `mesh` gives `count` and the first five pairs
(`pairs`: `[i, j, distance]`), region the patch of the lowest boundary face through the first pair's `i` (flow) or the
first element set holding an element through it (solid), none otherwise. The seed: two unit hexahedra at x in [0, 1]
and [1, 2], each with its own eight points, patches `left` (the six faces of the first) and `right`: the four points of
the first at x = 1 are at distance 0 from four of the second, `h` = 1, so `count` 4, first pair (1, 8), region `left`.

**D5, the fraction `f = 1e-6` (the registered fraction of a5).** A duplicated node of a crack is a point written twice
with the same coordinates, so its distance is 0 or the round-off of the writer: about `1e-16 |x|`, and for an edge as
short as `1e-6 |x|` a ratio of about `1e-10`, four orders under `f`. Two distinct points of valid cells are at least
about `h sin(alpha_min)` apart, with `alpha_min` the smallest angle of the faces through them; `f = 1e-6` treats them as
duplicates only below `alpha_min` of about `6e-5` degrees, far below any cell the quality report accepts.

**D6, the order and the location.** The MG diagnostics follow those of ADR 1007 (after VC230 in the flow path, after the
region checks in the solid path), in code order MG002, MG003, MG005, MG006, and within a code in mesh order. No `line`
is given (they are about the mesh, not a line of the case).

### The seeds, checked before this registration

In a scratch project (`seeds`), with the evaluation meshes rotor_stator_360 and solid_blade.msh copied in:

- `f_mg002`, c01's text on `../meshes/empty_regions` (rotor_stator_360 with the patch `spare`, `nFaces 0`, `startFace
  448`, and the cell zone `void`, `0()`): `rcfd validate` gives "boundaries.spare: no boundary condition for mesh patch
  'spare'", exit 3, a message of the set-up, so the mesh builds. Expected MG002 at `boundaries.spare` (spare) and at
  `mesh` (void).
- `f_mg003`, c01's text without `pressure = "fixed"`: "cases/f_mg003.toml: ok", exit 0. Expected one MG003, region
  `stator`, 64 cells.
- `f_mg006`, the two hexahedra of D4 with `pressure = "fixed"` on `left` and `right` (so D2 gives nothing): "ok", exit 0.
  Expected one MG006, region `left`, count 4.
- `s_mg005`, s00's text on `../meshes/edge_tets.msh` (D3, gmsh 2.2, the triangle `root` (1 3 2) and `top` (1 6 5)):
  `rcfd solid --check` gives "ok (static, 6 nodes, 2 elements)", exit 0. Expected one MG005, region `blade`.

The clean cases of T5: `c01` and `s00` of ADR 1018 (copied with the first comment line naming this ADR); `e_sector`, `[mesh]
source = "file"`, `file = "../meshes/rotor_sector"` and nothing else; `e_cad`, the same with `../meshes/cad_export.msh`.

## Negative controls and mutations (rule 16)

Negative controls: the four evaluation meshes (T5), the 16 generator meshes (T6), the shipped examples (T7); within the
seeds, `f_mg006` sets a fixed pressure on both blocks so that D2 gives nothing, and `c01` is `f_mg003` with the outlet's
fixed pressure (no MG003). The mutations are made by `mutate.py` in the scratch folder, each once on a new `git archive`
copy of C (`copy1077`) with `--target-dir target/mutation`, a guard that the mutated text is present before and after,
each compiled first (`cargo test --no-run` of the new file; a mutation that does not compile is not a run), the new
file's tests only.

| Id | Mutation | Expected to be caught by |
|---|---|---|
| MU1 | D1: the cell and face zones are not checked | T1 |
| MU2 | D2: the pinned cell gives no group a reference | T6 (every one-group generator case has no fixed pressure) |
| MU3 | D5: `f` = 0 and the test strict (`<`), so no pair is a duplicate | T4 |
| MU4 | D3: `nonmanifold_edges` not counted | T3 |
| MU5 | D2: the region of MG003 left out | T2 |
| MU6 | D2: the mixing-plane join left out | T6 (annulus_3d_stage) |

MU3 is committed as `crates/rcfd-api/tests/validate_case_mesh_topology_f1079.mutation.patch`, first line
`# expect-fail: cargo test -p rcfd-api --release --target-dir target/mutation --test validate_case_mesh_topology_f1079 t4_duplicated_nodes`.

## Decision rule

Done for F-1079 if every clause a0 to a9 holds in its registered run with no amendment (T1 to T8, E1, DE, B1, N1 met),
the defaults are bit-identical (B1, T7, E1) and each mutation MU1 to MU6 is caught by its registered check; partial
otherwise. A mutation that does not compile, or a run not made, is not a run and makes the item partial. With questions
1 and 2 open (a3 and a6 not covered) the expected verdict is partial.

## Not covered

MG004 and MG007's full count (questions 1 and 2). MG005 in the other contexts ADR 0941 names (a blade surface given to a
mesh-build tool, a region selected by "inside"): neither exists in a case today. MG003 across an overset pair or a
non-conformal pair that a case could declare in the future (`mesh.interfaces`, F-1030): today a file mesh's interface
patches are not joined, so a block with no fixed pressure of its own gives MG003 (as the seed shows). MG006 across
a declared interface pair other than a cyclic one (none can be declared today). The MCP tool's descriptor and
`docs/mcp-tools.md` keep their text (no golden edit).

## Open questions for the maintainer

1. **MG004 has no context a case can reach.** A solid case file does not read shells (`shell_groups` is an option of
   `rcfd_io::gmsh_solid` only, F-1039, and `solid_case.rs` has no key for it), element faces of a surface set are
   oriented by their element so they cannot be misoriented, and no case key names a coupling surface. Options: (a) a
   follow-up item that adds MG004 (the `misoriented_edges` count of `surface::diagnose` on each shell element set and
   coupling surface) when the solid case reads shell groups or a coupling surface is declared (recommended: the check is
   a few lines once there is an input that can be wrong); (b) MG004 on the skins of D3 now, which cannot fire on any valid
   input, so no seed could show it; (c) drop MG004 from F-1079.
2. **MG007's full count needs the topology of a mesh that does not build.** Every reader builds through
   `Mesh::from_topology`, which calls `Mesh::validate` and returns its first fault as the error text, so `validate_case`
   holds no mesh to count over (it reports the first fault as VC110, F-1032). Counting needs an unvalidated read in
   `rcfd-io` (outside this brief's files) and a per-cell fault list in `rcfd-mesh` (a new computation, not a count it
   already computes). Options: (a) a follow-up item: `rcfd-io` readers return the topology before the build where it
   fails, `rcfd-mesh` gains a fault list over every cell with `validate`'s tests, and `validate_case` reports MG007 with
   the count (recommended); (b) change `from_topology`'s error to carry the count (changes the text of every mesh error,
   a default output); (c) drop the full count.

## Addendum 1: results (2026-12-05)

Written by Claude Opus 5.5 (`claude-opus-5-5`). Nothing above this addendum is changed. Commits, in order: a038ac368
this registration, alone; 6923d963b the code (C: `validate_case.rs`), the new test file and its seed folder; 98ccdc3ef
the three missed rows held as ignored `*_known_miss` tests with their limits intact, and the committed mutation (MU3);
then the results commit (this addendum and the proposal file). Before the run, on C's tree: `python scripts/fmt_check.py
rcfd-api` clean (after one `rustfmt` of the two new files before the commit) and `cargo clippy -p rcfd-api --all-targets
-- -D warnings` clean (one `sort_by` made `sort_by_key` before the commit); both also clean at the base (step 0) and on
98ccdc3ef. Step 1 ran on C after `cargo build --release -p rcfd-cli -p rcfd-runner -p rcfd-mcp` (exit 0); each command
once (logs `step1-test.log`, `e1a.log`, `e1b.log`, `de.log`, `b1.log`, `mutations1077.log` in the scratch folder).

| Id | Limit | Measured | Met |
|---|---|---|---|
| T1 | exactly 2 MG002: `boundaries.spare` (spare), `mesh` (void) | 2: error at `boundaries.spare` (spare), error at `mesh` (void) | met |
| T2 | exactly 1 MG003, error, `mesh`, stator, 64 cells | 1: error, `mesh`, stator, 64 cells | met |
| T3 | exactly 1 MG005, region blade, non-manifold 1, free 0 | 2: at blade and at all, each non-manifold 1, free 0 | missed |
| T4 | exactly 1 MG006, warning, left, count 4 | 1: warning, left, count 4, pairs (1, 8), (2, 11), (5, 12), (6, 15) at distance 0 | met |
| T5 | each of 4 meshes built; 0 MG | 4 of 4 built; c01, e_sector, s00 0 MG; e_cad 1 (MG003 at entity_3_2) | missed |
| T6 | 0 MG; 16 of 16 built | 16 of 16 built; 15 with 0 MG; annulus_3d_stage 1 (MG006 at inner) | missed |
| T7 | 0 MG | 13 example cases, 0 MG | met |
| T8 | 0 changed, added or removed | 24 calls, 0, 0, 0 | met |
| E1 | 0 failed; as at the base | validate_case_corrected_f1032 11 passed, 0 ignored; validate_case_f1032 6 passed, 4 ignored; 0 failed | met |
| DE | 0 failed | rcfd-api lib 160 passed, 5 ignored, 0 failed | met |
| B1 | 0 failed | 3 passed, 1 ignored, 0 failed | met |

N1, `docs_site`, the proposal check, the patch check and `process_report --check` run on the results commit, as step 4
registers; their output is in the report to the lead.

**Diagnosis of the misses** (held as `t3_non_manifold_skin_known_miss`, `t5_evaluation_set_is_clean_known_miss`,
`t6_generator_meshes_are_clean_known_miss`; nothing re-run):

- T3: the seed's derivation in D3 counted the set `blade` only, but the gmsh solid build also makes the element set `all`
  of every element (`rcfd-fem` `builders.rs` lines 113, 182, 357), so D3, which checks every element set, reports the same
  non-manifold edge twice. An error of the seed's expectation; the code does what D3 says.
- T5: `cad_export.msh` is the two blocks of rotor_stator_360 (its truth file), and the registered clean case `e_cad` names
  no boundaries, so no patch fixes the pressure, the pinned cell serves one block and the other (entity_3_2) has no
  reference. The code does what D2 says; the set-up of the clean case left out the fixed-pressure outlet that c01 has (the
  interface between the blocks cannot be declared in a case today).
- T6: `annulus_3d_stage`'s blocks are not connected and `plane_out` and `plane_in` coincide, so their points are duplicates
  by D4, which excludes only cyclic partners and not the mixing-plane pair. A defect of D4's design.

**Mutations**, each once on a fresh `git archive` copy of C with a fresh `target/mutation`, the guard of `mutate.py` (the
old text once before, the new text present after), each compiled first (`--no-run`, exit 0 for all six):

| Id | Registered catcher | Result |
|---|---|---|
| MU1 | T1 | caught: 1 MG002 (void missing) |
| MU2 | T6 | not caught by T6 (missed on C already, its count unchanged, 1); T2 newly missed (2 MG003, rotor 48 and stator 64) |
| MU3 | T4 | caught: 0 MG006 |
| MU4 | T3 | not caught: T3 measured 0 MG005, but T3 misses on C already |
| MU5 | T2 | caught: region null |
| MU6 | T6 | not caught: T6 measured 2 MG (an MG003 on annulus_3d_stage added), but T6 misses on C already |

A catcher counts only where it passes on C; 3 of 6 are caught by their registered check (MU1, MU3, MU5).

Deviations: the brief places validate_case in `rcfd-workspace`; the file is `crates/rcfd-api/src/validate_case.rs`, as
registered. The file `validate_case.rs` was mutated (MU3) in the worktree for a moment to make the committed patch and
restored by `git checkout` while E1 ran; E1's log shows it compiled `rcfd-mcp` only, on step 1's `rcfd-api`, and DE and
B1 rebuilt `rcfd-api` from C's text (git status clean). Not run: a corrected run of T3, T5 and T6 (it needs an amendment;
rule 13 follow-up proposed below).

Size (actual): partial; 1; 0; 2; 300000.

Decision by the registered rule: **partial**. T3, T5 and T6 missed, MU2, MU4 and MU6 were not caught by a passing
registered check, and a3 (MG004) and a6 (MG007's full count) are open. T1, T2, T4, T7, T8, E1, DE and B1 were met; the
defaults are bit-identical (B1, E1, T7) and nothing is written (T8).

### Open questions for the maintainer

Questions 1 (MG004) and 2 (MG007's full count) above, unchanged. In addition:

3. **The correction of T3, T5 and T6.** Options: (a) an amendment under rule 13 (a registration `NNNN-f1079-registration-...`):
   T3's expectation counts every element set holding the edge (blade and all); `e_cad` gets c01's boundaries; D4 excludes
   a pair on the two patches of an enabled mixing plane as it does a cyclic pair; the three rows and MU2, MU4, MU6 re-run
   (recommended: two of the three are errors of the set-up and one a one-line exclusion); (b) leave them as known misses.

### For the lead: roadmap entries

> Status: partial.

> Note: ADR 1077, 2026-12-05, partial: validate_case reports MG002, MG003, MG005 and MG006 on the mesh it builds (opt-in by nothing, additive: the 13 shipped examples gain none, defaults and existing validate_case tests unchanged, nothing written); T1, T2, T4 met on seeded meshes, T3, T5, T6 missed (the seed's set all, a clean case without a fixed pressure, mixing-plane points counted as duplicates), 3 of 6 mutations caught; MG004 and MG007's full count open.

> Gap: Missing: MG004 (no case reads shells or names a coupling surface), MG007's full count (needs an unvalidated topology read in rcfd-io), and a corrected run of ADR 1077's T3, T5 and T6 (the element set all in T3's expectation, c01's boundaries for e_cad, the mixing-plane pair excluded from MG006) with MU2, MU4 and MU6 re-run.
