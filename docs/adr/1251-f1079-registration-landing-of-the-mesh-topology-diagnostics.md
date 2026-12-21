# ADR 1251: F-1079 registration: landing of validate_case's mesh-topology diagnostics

Status: **REGISTERED 2026-12-21, written before any new code of F-1079 and before any run of its checks on the merged
head.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1079-land.md` ([the brief](briefs/f1079-land.md)) and follows `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 7. Branch `f1079-land`, on main at 9a7278cef; its first commit is
91871719c, the merge of `f1079-validate-case-mesh-topology` (tip ec9785a95), which had no conflict. Item: F-1079.
Scratch folder `E:/projects/cfd/w49i-work/f1079-land-scratch`, with its own `CARGO_TARGET_DIR` (`target`) and
`CARGO_BUILD_JOBS=2`.

Size (agent): done; 0; 0; 0; 250000

## What is landed

[ADR 1077](1077-f1079-registration-validate-case-mesh-topology.md) (partial) and
[ADR 1082](1082-f1079-registration-mesh-topology-checks-with-corrected-expectations.md) (done), with their code
(`crates/rcfd-api/src/validate_case.rs`), their two test files, the seed folder and the two committed mutations. Taken
unchanged: the design D1 to D6 and R1 to R3, every check and every limit of ADR 1082's table. No limit is changed.
A result of the old head is not used as a result of this one.

**The maintainer's answers used**, as the brief gives them, and no further:

1. "the e_cad clause is read as the mesh under a well-posed case, so F-1079 is done by ADR 1082's rule, and a later
   record adds a well-posed cad_export case" (the maintainer's answer of 2026-12-05, recommended option taken). This is
   that later record: row C1. No fixture of ADR 1077 is edited.
2. "The MG codes may be added to the validate_case tool description in its golden, one re-record, in a commit of its
   own" (the maintainer's answer of 2026-12-05, recommended option taken): row G1.

MG004 and MG007's full count stay follow-ups; they are proposed again, not built.

## What changed on main since the old base (e3e65a071 to 9a7278cef)

Read in the diffs of `validate_case.rs`, `sim.rs`, `sim/sliding.rs`, `schema.rs`, `mesh_interfaces.rs`, `solid_case.rs`,
`rcfd-fem/src/mesh.rs`, `convert.rs`, `wedge.rs` and `rcfd-io/src/gmsh_solid.rs`:

- `validate` now appends the feature registry's rules (VC240, VC250; ADR 1078) and the flow path the rotor rules (RP101
  to RP105; ADR 1083) after the MG diagnostics. They use other codes; the merge keeps both.
- The lists of the old tests against main: `mesh.generator` has the same 16 names in the schema; the shipped examples are
  the same 13 cases; the evaluation set is the same four meshes. No list has to grow.
- **The solid case reads prisms** (`mesh.prisms`, ADR 1153) as Wedge6 or Wedge15 (ADR 1000). A wedge's faces have 3 or 4
  corners, and `ElementKind::face_corners` gives 4 for the kind; `corners_of_face(face)` is the count of a face. ADR 1077's
  D3 takes `face_corners` nodes of every face. For Wedge6 the triangle has only its 3 nodes, so the result is right; for
  Wedge15 the fourth node of a triangular face is a mid-edge node, so the skin of a good mesh gets free edges and MG005
  would fire falsely. This is a defect of the merged code found by reading, corrected here (W below).
- `mesh.interfaces` (ADR 1111) joins two blocks of a mesh file. It acts in `build_mesh`, by the same join as the generators
  `annulus_3d_cylindrical_interface`, so its faces are internal faces and D2 joins the blocks with no change. ADR 1077's
  sentence that a case cannot declare the interface is no longer true; row C2 looks at it.
- `mesh.sliding` and `mesh.overset` do not change the mesh `validate_case` builds (the frozen join; the background mesh).

## The change

**W.** In `topology_solid` the corners of a local face are its first `corners_of_face(face)` nodes instead of
`face_corners()`. For Tet4, Tet10, Hex8 and Hex20 the two are equal by definition (`mesh.rs`, `corners_of_face`: `_ =>
self.face_corners()`), so no other result changes.

Derivation of the false count without W, for one Wedge15 with the local face 0 = [0, 2, 1, 8, 7, 6]: the loop
0 2 1 8 gives the triangles (0 2 1) and (0 1 8); the edges 1-8 and 0-8 belong to one triangle each, so they are free,
and the edge 0-1 is held by both and by the side face, so it is non-manifold. With W the loop is 0 2 1 and each edge of
the skin is held by exactly two triangles.

**G.** The description of the tool `validate_case` (`crates/rcfd-mcp/src/project.rs`) gains one clause naming MG002, MG003,
MG005 and MG006, the golden `crates/rcfd-mcp/tests/golden/tools_list_project_f270.json` the same text in that one string,
both in one commit of its own; the row of `docs/mcp-tools.md` gains the codes in the same commit.

## Checks

T1 to T8, E1, DE, B1: the rows of ADR 1082, run again once on the merged head. New rows: C1, C2, P1 (new test file
`crates/rcfd-api/tests/validate_case_mesh_topology_landing_f1079.rs`, header `ADR 1251`, `F-1079`, its cases in the folder
of the same name, its meshes copied from `crates/rcfd-io/tests/data`), E2, G1, G2, N1.

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| T1 to T6, T8 | MG002, MG003, MG005, MG006; clean meshes; nothing written | `validate_case_mesh_topology_corrected_f1079`, tests t1 to t6 and t8 | as ADR 1082's rows | the acceptance of F-1079; ADR 1082 | as ADR 1082 measured | 1 | code verification |
| T7 | the shipped examples | the same file, t7 | 0 MG | the acceptance; rule 3 | 0 | 1 | unchanged default output |
| C1 | the evaluation set's clean meshes, under a well-posed case | `cad_export.msh` with c01's boundaries under its entity names (the truth file: 2_1 and 2_4 walls, 2_2 and 2_3 interfaces, 2_5 and 2_6 inlets, 2_7 and 2_8 outlets with `pressure = "fixed"`) (`c1_cad_export_well_posed`) | the mesh built; 0 MG | the acceptance (none of the clean meshes); the maintainer's answer 1 | 0 | 1 | code verification |
| C2 | a declared interface pair joins the blocks | `cad_export.msh` with `[mesh.interfaces.stage]` (rotor zone entity_3_1, patches entity_2_2 and entity_2_3, axis z) and no fixed pressure (`c2_declared_interface`) | 0 MG if the mesh builds; a refusal by the join's 70-degree check (ADR 0112) is recorded as such | the acceptance (a component "not joined by an interface") | 0 | 1 | code verification |
| P1 | MG005 on prisms (W) | the Wedge6 and the Wedge15 mesh of ADR 1000 (`gmsh_f1042_wedge6_v4.1.msh`, `gmsh_f1042_wedge15_straight_v4.1.msh`) read with `mesh.prisms = true` (`p1_prism_meshes_are_clean`) | each built with no VS100 or VS110; 0 MG | the acceptance (no code on a clean mesh); the derivation of W | 0 | 1 | code verification |
| E1 | unchanged results | `rcfd-mcp`: `validate_case_corrected_f1032`, `validate_case_f1032`; `rcfd-api`: `validate_case_mesh_topology_f1079` | 0 failed; passed and ignored 11 and 0, 6 and 4, 5 and 3 (ADR 1082) | rule 2; rule 7 | 0 failed | 1 | unchanged default output |
| E2 | unchanged results of the users of `validate_case` new on main | `rcfd-mcp`: `validate_case_feature_rules_f1116`, `rotor_rules_f1033`; `rcfd-api`: `analysis_setup_f1123`, `rules_w19c`, `errors_catalogue_adr0730`, `solid_case_prisms_f1160` | 0 failed | rule 7 | 0 failed | 1 | unchanged default output |
| DE | unchanged results | `cargo test --release --lib -p rcfd-api -p rcfd-mcp` | 0 failed | rule 3; rule 7 | 0 failed | 1 | unchanged default output |
| B1 | defaults' bits | `rcfd-api`: `baseline_hashes` | 0 failed | rule 3; the tolerance table, row "Bit-identity of default output" (exact) | 0 failed | 1 | unchanged default output |
| G1 | the golden edit is that one string | a script parses the golden at the merge commit and at the head | the same but for the description of `validate_case`, which is the old text with one clause inserted | the maintainer's answer 2 | as stated | 1 | unchanged default output |
| G2 | the live tool list is the golden | `rcfd-mcp`: `project_list_f270`, `golden_every_tool_f1001`, `doc_counts_f1021`, `tool_list_f275`, `project_w48f`, `project_runs_w48f`, `build_mesh_f1088`, `import_mesh_units_f1024`, `inspect_mesh_f1023`, `inspect_mesh_list_f1023`, `solid_tools_f405`, `show_view_case_forms_f1009`, `show_view_description_f1005`, `show_view_section_f1007` | 0 failed | rule 3; rule 7 | 0 failed | 1 | unchanged default output |
| N1 | `Mesh::validate` and the quality report keep their results; no existing test edited | at the head H after the results commit: `git diff --stat 91871719c H` names only the owned files; `git diff 9a7278cef H -- crates/rcfd-mesh crates/rcfd-io crates/rcfd-fem crates/rcfd-api/tests/golden docs/roadmap.json docs/process/ledger.tsv` is empty | as stated | rule 2; rule 3; the acceptance | as stated | 1 | unchanged default output |

No row is of kind validation: the item claims no agreement with a measured case.

**Owned files, and no other:** this ADR; `crates/rcfd-api/src/validate_case.rs` (W); the new test file, its folder and its
`.mutation.patch`; `crates/rcfd-mcp/src/project.rs`, `crates/rcfd-mcp/tests/golden/tools_list_project_f270.json` and
`docs/mcp-tools.md` (G); `docs/roadmap/proposals/1251-F-1079.json`.

**The registered run**, release profile, each once on the code commits' tree: one build of the named tests, then the
binaries, those that do not depend on each other side by side. Before it: `python scripts/fmt_check.py rcfd-api rcfd-mcp`
and `cargo clippy -p rcfd-api -p rcfd-mcp --all-targets -- -D warnings`. Then the mutations. After the results commit: N1;
`cargo test -p rcfd-cli --release --test docs_site`; the proposal check; `git apply --check` of every tracked
`*.mutation.patch`; `python scripts/process_report.py --check`. No hosted gate: the lead runs one over the landed
branches.

## Negative controls and mutations (rule 16)

Negative controls: those of ADR 1082, and C1, C2 and P1 are themselves meshes on which nothing may fire. The mutations
MU1 to MU7 of ADR 1082 are run again on the merged code and two are added. Each is made on the worktree's file with no
other command running, with a guard (the old text once before), compiled, run against the two test files, and
restored by `git checkout`. This differs from ADR 1082's fresh copy per mutation in the place only, to save eight builds.

| Id | Mutation | Catcher |
|---|---|---|
| MU1 | D1: the cell and face zones not checked | T1 |
| MU2 | D2: the pinned cell gives no group a reference | T2 |
| MU3 | D5: `f` = 0 | T4 |
| MU4 | D3: `nonmanifold_edges` not counted (committed by ADR 1082) | T3 |
| MU5 | D2: the region of MG003 left out | T5 |
| MU6 | D2: the mixing-plane join left out | T6 |
| MU7 | R2: the mixing-plane exclusion of MG006 left out | T6 |
| MU8 | D2: a fixed pressure gives no group a reference | C1 |
| MU9 | W undone: `face_corners()` for every face | P1 |

MU9 is committed as `crates/rcfd-api/tests/validate_case_mesh_topology_landing_f1079.mutation.patch`.

## Decision rule

Done for F-1079 if every row of the table is met in its registered run and MU1 to MU9 are each caught by their catcher.
Partial if a row is missed, a mutation is not caught or a run is not made. For C2 a refusal of the join is not a miss: the
clause is then covered by T6's two joined generators, and the refusal is recorded.

## Not covered

MG004 and MG007's full count (follow-ups). MG003 across an overset pair: the background mesh alone is checked. A set of
prisms and other shapes in one mesh (the reader refuses it).

## Open questions for the maintainer

None.
