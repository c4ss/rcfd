# ADR 1299: F-1247 registration: validate_case MG004, inconsistent normals on the shell element sets of a solid case

Status: **REGISTERED 2026-12-22, written before any code of F-1247 and before any run of its checks.** Results go in addenda
at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief
`docs/adr/briefs/f1247-shell-normals.md` ([the brief](briefs/f1247-shell-normals.md)) and follows `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 7. Branch `f1247-shell-normals`, base 01fda03b0 (the fixed commit of every
comparison below), scratch folder `E:/projects/cfd/w49i-work/f1247-shell-normals-scratch`.

Size (agent): done; 0; 0; 0; 45000

## The acceptance (F-1247, `docs/roadmap.json`)

> Every limit not stated here is registered in the ADR before the run. Once a solid case reads shell groups or a case names a coupling surface, validate_case reports MG004 (error) with the misoriented_edges count of rcfd_mesh::surface::diagnose for each shell element set and coupling surface; it fires on a seeded set with one flipped element at that set and on none of the evaluation set's meshes, the generator meshes or the shipped examples; defaults bit-identical; nothing is written.

Clauses: (a1) MG004, an error with that count, for each shell element set; (a2) for each coupling surface; (a3) it fires at the seeded
set; (a4) none on the evaluation set, the generator meshes, the shipped examples; (a5) defaults bit-identical; (a6) nothing written.

## What was read

`crates/rcfd-mesh/src/surface.rs` (`diagnose`, `edge_groups`) and `mesh.rs` (`Mesh::validate`); `crates/rcfd-api/src/validate_case.rs`
(`solid`, `topology_solid`, `topology_flow`), `validate_case/setup_graph.rs`, `solid_case/shell_sections.rs`, `cosim_case.rs`,
`mode_wall.rs`; `crates/rcfd-fem/src/shell.rs`, `shell3.rs` (`faces`); `crates/rcfd-io/src/gmsh_solid.rs`;
the tests `validate_case_mesh_topology*_f1079.rs` and `solid_case_shell_sections_f1040.rs`;
[ADR 1077](1077-f1079-registration-validate-case-mesh-topology.md) (question 1),
[ADR 1082](1082-f1079-registration-mesh-topology-checks-with-corrected-expectations.md),
[ADR 1251](1251-f1079-registration-landing-of-the-mesh-topology-diagnostics.md),
[ADR 1288](1288-f1040-registration-shell-sections-in-the-solid-case-file.md). No external source was read.

## Design

**D1. The sets.** The element set of every `[shell_sections.<name>]`, in the order of the names, on the mesh of the built model.
Every shell of a case needs exactly one section, so this covers every shell element once. Other sets with shells in them
(`all`, or a set over several sections) are not checked: they would repeat an error of their parts, and report the edge where two
sections meet. Two sections may have opposite normals there; plates of a box are often made so, and each section's layup, angles
and faces refer to its own normal. A set that `mesh.excluded_sets` removes is not in the model and is not checked.

**D2. The count.** Each shell gives its corner loop, a quadrilateral as two triangles (the diagonal is traversed both ways and
counts nothing). `diagnose` counts the edges used by exactly two triangles in the same direction; MG004 is reported when that
count is above zero. Free edges, separate parts and edges with three or more shells (T-junctions) are legitimate and are not
counted: which of three shells is the wrong one has no answer. A flipped shell beside a T-junction is found by its other edges.
The number is of edges and not of elements: one flipped quadrilateral inside a set gives 4, at a corner 2, a flipped half its seam.

**D3. The diagnostic.** `code` MG004, `severity` error, `check` topology, `path` `shell_sections.<name>.element_set` with its `line`,
`region` the set, `misoriented_edges` the count, `edges` the first five as node pairs. The message names the first edge with the
coordinates of its middle, since a user does not know the node numbers, and what the orientation decides: for one material the
top and bottom faces, with the signs of the moments and of the stresses on them; for a layup also the order of the plies (bottom
first) and the sense of their angles. It says so for every layup, also a symmetric one, whose angles still turn. A section
has no offset key today. The suggestion: reverse the elements on one side, or give the parts sections of their own if the
opposite normals are meant.

**D4. Coupling surfaces, by name.** What a case can name today, and the decision:

| Surface | Decision |
|---|---|
| `cosim.patch` of a flow case, the only node `coupling_surface` of the set-up graph (F-1076) | not applicable |
| patches of `mesh.interfaces`, periodic pairs, `mixing_plane`, sliding and conjugate-heat interfaces | not applicable |
| surface sets of a solid case: `[radiated_sound].set`, `[supports]` with `foundation`, `[cyclic]`, traction and pressure loads, the set that `mode_wall` maps (named in a call, not in a case) | not applicable |
| `[reduction].interface` | not applicable: a node set |
| tie and contact surfaces | the case file has none (library only) |

The reason is the same for all: their faces have no orientation of their own. A flow patch holds faces of cells; `Mesh::validate`
refuses every mesh with a cell whose faces are not a closed surface oriented one way, so a face turned round never reaches
this check (row C1; MG007 of F-1248 counts such cells). A surface set of a solid model holds (element, local face) pairs of solid
elements, outward by the element's own table; a shell has no such faces (`shell::faces` is empty), so no surface set can hold
one. A check there could only report legitimate geometry: where two cells touch along one edge only, their outward faces on that
edge traverse it the same way (row C2). So a2 is met by no diagnostic: the count is zero by construction, except where it would
be false. If a case later names a coupling surface made of free triangles, D2 applies to it unchanged.

**D5. The code** is a new file `crates/rcfd-api/src/validate_case/shell_normals.rs` and one call after `topology_solid`, clear of
F-1248's hunks. As the other codes of the mesh, MG004 needs a model that builds. Held, because the brief keeps those texts: the
code's name in the description of the tool `validate_case` (`crates/rcfd-mcp/src/project.rs`, golden
`tools_list_project_f270.json`) and in the list of codes of `docs/mcp-tools.md`, a line that F-1248 changes at the same time.
`docs/solid-case-file.md` describes it.

These choices are taken on the maintainer's standing instruction of 2026-11-11 (take the recommendation).

## The models

A flat grid of `nx` by `ny` quadrilaterals as a `.msh` file with physical surface groups, clamped at `x = 0`. "Flipped" is the node loop
reversed. Each test has a temporary folder of its own. **T**: a grid of 4 x 3 with a second sheet of 3 standing on its middle line,
so 3 edges have three shells.

## Checks

Tests: `crates/rcfd-api/tests/validate_case_shell_normals_f1247.rs`, and
`crates/rcfd-api/tests/validate_case_shell_default_bits_f1247.rs` for B1 (it must compile on the base commit). "MG004 n" is one
diagnostic with the count n.

| # | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| S1 | a1, a3 | set `skin` of 4 x 3: one inner quadrilateral flipped, one at a corner, two neighbours in the middle row, the two left columns; the same grid cut in triangles with one inner triangle flipped | MG004 4, 2, 6, 3, 3 | D2, counted by hand | equal | exact | code verification |
| S2 | a1 | 20 grids of 6 x 5, each cell a quadrilateral or two triangles and each flipped or not by a fixed random sequence: the count against the number of inner edges whose two shells differ, counted in the test over the flips | 20 of 20 | D2 | equal | exact | code verification |
| S3 | a1, D3 | first seed: exactly one MG004; its severity, check, path, line, region; every pair in `edges` is an edge of the flipped cell; `ok` false in the page of the tool | all | D3 | all | exact | code verification |
| S4 | a1, D3 | the seed as a layup, and in a native mesh file: MG004 4 each; the layup's message names the plies, the other does not | all | D3 | all | exact | code verification |
| L1 | D1, D2 | no MG004: the grid; the grid with every cell flipped; T with the sheet either way round; two separate parts with opposite normals; a closed box; two sections with opposite normals that meet on an edge; a flipped set that `mesh.excluded_sets` removes | 0 on 8 | D1, D2 | 0 | exact | code verification |
| L2 | D2 | T with the quadrilateral beside the junction flipped | MG004 3 | D2: 4 less the junction's edge | 3 | exact | code verification |
| C1 | a2, D4 | a box mesh from the generator, one face of a boundary patch reversed in its topology: `Mesh::from_topology` | refused | D4 | refused | exact | code verification |
| C2 | a2, D4 | two cubes that share one edge, all boundary faces one patch: the mesh is valid, and `diagnose` on two of its outward faces at that edge | valid; 1 | D4 | 1 | exact | code verification |
| E1 | a4 | MG004 on the evaluation set of F-1079 (c01, e_sector, e_cad, s00), 16 generator meshes, every case of `example-projects`, each mesh built | 0 | acceptance | 0 | exact | code verification |
| W1 | a6 | files of the case folder before and after the calls of S1 | equal | acceptance | equal | exact | code verification |
| B1 | a5 | digests of the whole report (diagnostics, spec, graph) of three clean shell cases (triangles, layup, two sections), s00 and the shipped examples, recorded from the base commit | equal | acceptance; rule 3 | equal | exact | unchanged default output |
| B2 | a5 | unedited: the three `validate_case_mesh_topology*_f1079`, `solid_case_shell_sections_f1040`, `solid_case_ply_results_f1041`, `solid_rigid_modes_f1080`, `analysis_setup_f1123`, `validate_case_f1032`, `validate_case_corrected_f1032`, `validate_case_feature_rules_f1116`, `setup_graph_f1076`, `region_roles_f1117`, the test of `tools_list_project_f270.json`, `docs_site`, `build_mesh_solid_f1097`, `case_hashes_w48u`, `baseline_hashes`, `--lib` of `rcfd-api` | all pass | rule 3 | pass | exact | unchanged default output |

E1 has no shell mesh, because none of those sets has one: there it only shows that the code stays away. The clean shell meshes
are L1, B1 and the unedited tests of F-1040 and F-1041. No row is a validation: the item claims no agreement with a measured case.

**Mutations** (rule 16), each on a `git archive` copy with a `CARGO_TARGET_DIR` of its own, made and run once:

| Id | Change | Must be caught by |
|---|---|---|
| MU1 | the call is left out | S1 (committed as `validate_case_shell_normals_f1247.mutation.patch`) |
| MU2 | edges with three shells are counted too | L1 |
| MU3 | one triangle per quadrilateral | S1 |
| MU4 | all shells of the mesh are taken for each set | L1 |
| MU5 | triangles are left out | S1 |
| MU6 | the severity is warning | S3 |
| MU7 | the path is `mesh` | S3 |

### The registered run

`CARGO_TARGET_DIR` under the scratch folder, `CARGO_BUILD_JOBS=2`, release. The digests of B1 come first, from the base commit in the
copy that later holds the mutations. Then `rcfd-cli`, `rcfd-runner` and `rcfd-mcp` are built, each test runs once, then the mutations;
`rustfmt --check` on the tracked `.rs` files of the crate touched; clippy of it with `--all-targets -- -D warnings`; `git apply
--check` on every tracked `*.mutation.patch`; `scripts/roadmap_proposals.py check`; `scripts/process_report.py --check`. Then one
hosted gate, whose result the lead reads.

## Decision rule

**Done** if every row holds in the one run and each mutation is caught by what it names; clause a2 then rests on D4 with C1 and C2,
which the report says. An amendment that only corrects a defective set-up is reported beside the result and leaves the decision to
the lead. **Partial** if a row is missed or a mutation survives; a miss is kept as an ignored `*_known_miss` test. **Todo** if the run
cannot be made.

## What is not covered

Opposite normals between two sections (D1). Which side of a set is the wrong one. A set with every element flipped: consistent, and
nothing in the file says which way is meant. A surface with one side only (a Moebius strip) always has a misoriented edge and
cannot be given one normal. The same element twice, which `diagnose` counts where its edges are free. Shell meshes of a case that
does not build. The code's name in the texts of D5.

## Amendment 1 (2026-12-22, after run 1 on 3aab88664 and before the corrected run)

In run 1 the tests of S1 with W1, S2, S3, S4 and of L1 with L2 failed, all with the same VS110: "elements of the set 'skin' also have the
material on the element set 'all'". The model was not built, so the check of this item was not reached. S4 was the exception for
its first half: the layup built and gave MG004 4.

**The fault is in the set-up of the test.** Its `case` always writes a second material, `light`, without an `element_set`. A material
used by a section needs none, but one that no section uses goes on the default set `all` (`docs/solid-case-file.md`), and the build
rightly refuses it together with a section. Only the layup names `light`. In the cases of B1 a section uses `light`, and
that test asserts that they have no error.

**The correction.** `case` writes `light` only where a section's body names it. The meshes, seeds, hand counts, limits and
assertions are the same, and no library line changes between the runs. The corrected tests are in
`crates/rcfd-api/tests/validate_case_shell_normals_corrected_f1247.rs`; the five first forms stay in the first file, ignored, as the
record. C1, C2 and E1 stay there and run as before.

**The mutations are repeated.** The unmutated copy M0 failed too, so the seven failures of run 1 show nothing. They run on the
corrected file, after M0 has passed on it; a mutation counts as caught only by a failure of the test of the row that the table
names. The committed patch of MU1 moves to the corrected test's name.

The corrected run makes the two test files, B1, `clippy`, `rustfmt`, the check of the patches, M0 and MU1 to MU7. B2 is not repeated: it
passed in run 1 and reads nothing that changes. The decision stays as registered: the lead's, with both runs reported.

## Addendum 1: results (2026-12-22)

**Run 1** on 3aab88664: C1, C2, E1, B1 and B2 met; S1 to S4, L1, L2 and W1 failed on the faulty set-up of amendment 1; its mutation
results are void. **Corrected run** on b3fce23d5, made once: every row met. No limit and no library line changed between them.

| # | Limit | Measured | Met |
|---|---|---|---|
| S1 | 4, 2, 6, 3, 3 | 4, 2, 6, 3, 3 | after amendment 1 |
| S2 | 20 of 20 | 20 of 20 (629 edges in all) | after amendment 1 |
| S3 | all | all | after amendment 1 |
| S4 | all | 4 and 4; plies named for the layup only | after amendment 1 |
| L1 | 0 on 8 | 0 on 8 | after amendment 1 |
| L2 | 3 | 3 | after amendment 1 |
| W1 | equal | equal, 5 of 5 | after amendment 1 |
| C1 | refused | refused, "a directed edge appears twice" | yes, both runs |
| C2 | valid; 1 | valid; 1 for one of the three pairs | yes, both runs |
| E1 | 0 | 0; 33 of 33 meshes built, 13 of them examples | yes, both runs |
| B1 | equal | equal | yes, both runs |
| B2 | all pass | all pass, unedited; `--lib` 167 | yes, run 1 |

**Mutations: 7 of 7 caught**, M0 passes: MU1, MU3 and MU5 by S1, MU2 and MU4 by L1, MU6 and MU7 by S3. MU2 is caught in the T case
of L1 by a panic (the count is above zero and the list of edges is empty), not by a wrong number in a report.

Two differences from the text of the rows. C1 turns a face of a mesh of two cubes made in the test, not of a generator's box; the
refusal comes from the same `Mesh::validate`. In C2 only one of the three pairs at the edge gives 1, the others 0, so a count
over a whole patch would see four faces there and not two: the false report arises where a patch holds just such a pair.

Clippy (`--all-targets -- -D warnings`) and `rustfmt --check` of `rcfd-api`: exit 0 in both runs. `git apply --check`: 397 of 397. No
existing test, golden or hash is edited.

**Held** (D5): MG004 in the description of the tool `validate_case` (`crates/rcfd-mcp/src/project.rs`), with its golden
`tools_list_project_f270.json`, and in the list of codes of `docs/mcp-tools.md`. Best done once, together with MG007 of F-1248.

By the decision rule the corrected set-up leaves the decision to the lead; proposed is **done**. Clause a2 rests on D4.

Size (actual): done; 0 further registrations, 1 amendment; 0 heavy runs; 0 questions; about 67631 bytes of diff.

## Open questions for the maintainer

None. D4 (no check on coupling surfaces) is the choice to look at.

## For the lead: roadmap entries

> F-1247: done.

> ADR 1299, 2026-12-22, done: validate_case reports MG004 (error) at shell_sections.<name>.element_set with misoriented_edges of rcfd_mesh::surface::diagnose and the first five edges, one per shell section. Seeded sets give the hand counts 4, 2, 6, 3, 3 and 20 of 20 random grids agree; free edges, T-junctions, separate parts, closed boxes and two sections with opposite normals give none; 0 on the evaluation set, 16 generator meshes and 13 example cases (none has shells). Coupling surfaces get no diagnostic, by decision D4: their faces are faces of cells or solid elements, oriented by construction, and a count there would report valid meshes. Results after amendment 1, which corrected the test set-up only (an unused material, refused as VS110); no limit changed. 7 of 7 mutations caught; reports of clean cases unchanged. Held: the code's name in the validate_case tool description, its golden and docs/mcp-tools.md.

## Note of the lead (2026-12-22): F-1247 partial

The proposal says done. The shell element sets are done: every row holds in the corrected run, amendment 1 changed the set-up of
the tests and no limit or library line. F-1247 is **partial** for one clause: the acceptance asks for the count on each coupling
surface too, and D4 gives none. D4 is right as far as C1 and C2 show, because such a count can flag a valid mesh, but it leaves out
what the acceptance asks for, and changing the acceptance is the maintainer's. Asked: drop the clause; F-1247 is then done.

## Note of the lead (2026-12-22): F-1247 done

The maintainer dropped the clause on coupling surfaces from the acceptance of F-1247 on 2026-12-22 (decision 21), for the reason D4
gives with C1 and C2: such a count can flag a valid mesh. What is left of the acceptance is met, so F-1247 is **done**; this replaces the
status in the note above.
