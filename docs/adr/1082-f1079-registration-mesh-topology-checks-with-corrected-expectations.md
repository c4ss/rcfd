# ADR 1082: F-1079 registration: the mesh-topology checks of ADR 1077 with corrected expectations

Status: **REGISTERED 2026-12-05, written before any code of F-1079 under this record and before any run of its checks.**
Before this text nothing of this record was written in the repository and nothing of it was compiled or run. Results
go in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. A follow-up of a miss under rule 13:
it adds no acceptance clause and re-runs the checks of [ADR 1077](1077-f1079-registration-validate-case-mesh-topology.md)
in corrected form, as that ADR's open question 3, option (a), proposes; the lead's instruction makes it a new
registration, not an amendment of ADR 1077. It answers the brief `docs/adr/briefs/f1079-validate-case-mesh-topology.md`
([the brief](briefs/f1079-validate-case-mesh-topology.md)) and follows `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 6. Branch `f1079-validate-case-mesh-topology`, fixed base
2ef715ca1e019d8d8376982c5240bb4876a57976 (2ef715ca1, ADR 1077's results commit; never `origin/main`). Scratch folder
`E:/projects/cfd/w49i-work/f1079-validate-case-mesh-topology-scratch`, with its own `CARGO_TARGET_DIR` (`target`) and
`CARGO_BUILD_JOBS=8`. The lead's answers to ADR 1077's questions, taken on the maintainer's standing instruction of
2026-11-26 (go with the recommended option always): questions 1 and 2, option (a), MG004 and MG007's full count proposed
as follow-up items; question 3, option (a), as this registration.

Size (agent): done; 0; 0; 1; 120000

## Checks

The new test file `crates/rcfd-api/tests/validate_case_mesh_topology_corrected_f1079.rs` (header `ADR 1082`, `F-1079`)
runs the cases of ADR 1077's seed folder `crates/rcfd-api/tests/validate_case_mesh_topology_f1079/` (read, not changed)
and ADR 1077's generator cases, as ADR 1077's file does, with the expectations below. ADR 1077's file, seed folder and
known-miss records are not edited.

| Id | Clause | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| T1 | MG002 | ADR 1077 T1 (`t1_empty_patch_and_zone`) | as ADR 1077 | the acceptance | as stated | 1 | code verification |
| T2 | MG003 | ADR 1077 T2 (`t2_disconnected_component`) | as ADR 1077 | the acceptance | as stated | 1 | code verification |
| T3 | MG005 | seed `s_mg005` (`t3_non_manifold_skin_every_set`) | exactly 2 MG005, errors, regions `all` then `blade` (the order of `element_set_names`), each `nonmanifold_edges` 1 and `free_edges` 0 | the acceptance; the build's rule (R1) | 2 | 1 | code verification |
| T4 | MG006 | ADR 1077 T4 (`t4_duplicated_nodes`) | as ADR 1077 | the acceptance | as stated | 1 | code verification |
| T5 | the evaluation set | `c01`, `e_sector`, `s00` (`t5_evaluation_set`): 0 MG each; `e_cad`: exactly 1 MG, MG003, error, region `entity_3_2`, `cells` 64 (R3) | as stated; each of the 4 meshes built | the acceptance; R3 | as stated | 1 | code verification |
| T6 | generator meshes | ADR 1077 T6 with R2 (`t6_generator_meshes_are_clean`) | 0 MG; 16 of 16 built | the acceptance | 0 | 1 | code verification |
| T7 | defaults | ADR 1077 T7 (`t7_shipped_examples_are_clean`) | 0 MG | the acceptance; rule 3 | 0 | 1 | unchanged default output |
| T8 | nothing is written | ADR 1077 T8 (`t8_nothing_is_written`) | 0 changed, added or removed | the acceptance | 0 | 1 | code verification |
| E1 | unchanged results | `cargo test -p rcfd-mcp --release --test validate_case_corrected_f1032 -- --test-threads=1`, the same of `validate_case_f1032`, and `cargo test -p rcfd-api --release --test validate_case_mesh_topology_f1079 -- --test-threads=1` | 0 failed; passed and ignored as at the base (11 and 0; 6 and 4; 5 and 3) | rule 2; rule 7 | 0 failed | 1 | unchanged default output |
| DE | unchanged results | `cargo test --release --lib -p rcfd-api` | 0 failed | rule 3; rule 7 | 0 failed | 1 | unchanged default output |
| B1 | defaults' bits | `cargo test -p rcfd-api --release --test baseline_hashes` | 0 failed | rule 3; the tolerance table, row "Bit-identity of default output" (exact) | 0 failed | 1 | unchanged default output |
| N1 | Mesh::validate and the quality report keep their results | at the head H after the results commit: `git diff --stat 2ef715ca1 H` names only the owned files below; `git diff e3e65a071 H -- crates/rcfd-mesh crates/rcfd-io crates/rcfd-mcp crates/rcfd-api/tests/golden docs/roadmap.json docs/process/ledger.tsv` is empty; `git diff 2ef715ca1 H -- crates/rcfd-api/tests/validate_case_mesh_topology_f1079.rs crates/rcfd-api/tests/validate_case_mesh_topology_f1079 crates/rcfd-api/tests/validate_case_mesh_topology_f1079.mutation.patch` is empty | as stated | rule 2; rule 3; the acceptance | as stated | 1 | unchanged default output |

No row is of kind validation. MG004 and MG007's full count stay out of this record (follow-ups, below).

**Owned files, and no other:** this ADR; `crates/rcfd-api/src/validate_case.rs` (R2); the new test file and its committed
mutation patch `crates/rcfd-api/tests/validate_case_mesh_topology_corrected_f1079.mutation.patch`;
`docs/roadmap/proposals/1082-F-1079.json`.

**The registered run**, each command once, in the worktree with `CARGO_TARGET_DIR` the scratch folder's `target`,
`CARGO_BUILD_JOBS=8`, TMP and TEMP in the scratch folder. Before it, on the code commit C: `python scripts/fmt_check.py
rcfd-api` and `cargo clippy -p rcfd-api --all-targets -- -D warnings`.

1. On C: `cargo build --release -p rcfd-cli -p rcfd-runner -p rcfd-mcp`; then
   `cargo test -p rcfd-api --release --test validate_case_mesh_topology_corrected_f1079 -- --test-threads=1 --nocapture`.
2. On C: E1; DE; B1.
3. The mutations, on copies.
4. After the results commit: N1; `cargo test -p rcfd-cli --release --test docs_site`;
   `python scripts/roadmap_proposals.py check --start 1159 docs/roadmap/proposals/1082-F-1079.json`; `git apply --check`
   of every committed `*.mutation.patch`; `python scripts/process_report.py --check`.

## What was read

ADR 1077 in full with its Addendum 1; the lead's answers; `crates/rcfd-fem/src/convert.rs` lines 100 to 125
(`add_all_sets`) and 148 to 215 (`from_mesh`, which calls it after the block); `crates/rcfd-io/src/gmsh_solid.rs` lines
1 to 30 and 89 (the volume part is `from_mesh` of the gmsh read); `crates/rcfd-fv/src/pressure.rs` lines 415 to 440 (the
pressure pin); the truth file of `cad_export` (entity_3_1 the rotor zone, entity_3_2 the stator zone, "the mesh of
rotor_stator_360 written as hand-written MSH 2.2"). No published source is needed.

## Corrections

**R1, T3's expectation from the build's rule.** The gmsh solid read is `from_mesh` of the gmsh mesh
(`gmsh_solid.rs` line 89), and `from_mesh` calls `add_all_sets`, which adds the element set `all` of every element
(`convert.rs` lines 119 to 123), before the sets of the volume groups. ADR 1077 D3 checks every element set, so the
non-manifold edge of `s_mg005` is reported once for each set that holds both tetrahedra: `all` and `blade`, in the
order of `element_set_names` (a sorted map, `all` before `blade`). The code is not changed; the expectation is.

**R2, MG006 excludes the mixing-plane pair (a code change).** ADR 1077 D4 excludes a pair of points on the faces of two
partner cyclic patches because the pair is declared. The two patches of an enabled mixing plane (`mixing_plane.enabled`,
`upstream_patch`, `downstream_patch`) are declared in the same way: the mixing plane couples them by circumferential
averages (the generator text of `annulus_3d_stage`: "the same two blocks NOT connected ... for a mixing plane"), and
the generator places them at the same plane, so their points coincide by construction, not by a crack. So a pair with
one point on a face of one of the two patches and the other on a face of the other is not counted, when the case
enables the mixing plane. The same patches already join the components of MG003 (ADR 1077 D2). Nothing else changes.

**R3, e_cad keeps its MG003.** `cad_export.msh` is rotor_stator_360's two blocks with no shared face, and the registered
clean case `e_cad` names no boundary, so no patch fixes the pressure. The solver pins one cell, `p_ref`, and only when no
boundary is Dirichlet (`pressure.rs` lines 426 to 431, `if !bc.has_dirichlet()`), so the stator block's pressure equation
has only Neumann conditions and no pin: it is singular, a real ill-posed set-up. The rule of D2 is therefore not too
strict and is kept; the row now expects the one MG003 that D2 gives: the second block, region entity_3_2 (the stator
zone of the truth file), 64 cells (112 - 48, as in rotor_stator_360). This conflicts with the acceptance's "none of the
evaluation set's clean meshes" read as cases; it is open question 1. The fixtures are not edited.

## Negative controls and mutations (rule 16)

The negative controls of ADR 1077, with `annulus_3d_stage`'s coincident planes now a negative control of R2. Each
mutation by `mutate.py` (with the guard: the old text once before, the new text present after), once on a fresh `git
archive` copy of C under `E:/projects/cfd/w49i-work/f1079-validate-case-mesh-topology-scratch/copy1082_<id>` (no `tests`
in the path) with a fresh `--target-dir target/mutation`, each compiled first, the new file's tests only. One catcher
each, a check of the new file that passes on C.

| Id | Mutation | Catcher |
|---|---|---|
| MU1 | ADR 1077 D1: the cell and face zones not checked | T1 |
| MU2 | D2: the pinned cell gives no group a reference | T2 |
| MU3 | D5: `f` = 0 and the test strict | T4 |
| MU4 | D3: `nonmanifold_edges` not counted | T3 |
| MU5 | D2: the region of MG003 left out | T5 |
| MU6 | D2: the mixing-plane join left out | T6 |
| MU7 | R2: the mixing-plane exclusion of MG006 left out | T6 |

MU4 is committed as `crates/rcfd-api/tests/validate_case_mesh_topology_corrected_f1079.mutation.patch`, first line
`# expect-fail: cargo test -p rcfd-api --release --target-dir target/mutation --test validate_case_mesh_topology_corrected_f1079 t3_non_manifold_skin_every_set`.

## Decision rule

Done for F-1079 if every check of this record (T1 to T8, E1, DE, B1, N1) is met in its registered run with no amendment
of this record and each mutation MU1 to MU7 is caught by its catcher; partial otherwise. A mutation that does not
compile, or a run not made, is not a run and makes the item partial. MG004 and MG007's full count are follow-up items
(the lead's answer), so they do not enter this rule; the lead's reading of question 1 may.

## Not covered

As ADR 1077, without its questions 1 to 3 (answered). MG004 and MG007's full count are proposed as follow-up items.

## Open questions for the maintainer

1. **e_cad and "none of the evaluation set's clean meshes".** The mesh is clean, but the case `e_cad` (no boundary, two
   blocks, no declarable interface) is ill-posed and MG003 fires on it, correctly by R3. Options: (a) read the clause as
   meshes under a well-posed case: a new case on cad_export with c01's boundaries under the entity names, added as a new
   row in a later record, no fixture edited (recommended: the clause is about the mesh, and MG003 is a property of mesh
   and case together); (b) accept T5 as registered here (MG003 expected on e_cad) as meeting the clause; (c) treat it as
   a miss of the clause.

## Addendum 1: results (2026-12-05)

Written by Claude Opus 5.5 (`claude-opus-5-5`). Nothing above this addendum is changed. Commits, in order: d684516be
this registration, alone; 86dfcc285 the code (C: R2 in `validate_case.rs`) and the new test file; 931705aec the committed
mutation (MU4); then the results commit (this addendum and the proposal file). Before the run, on C's tree:
`python scripts/fmt_check.py rcfd-api` clean (after one `rustfmt` of the two changed files before the commit) and
`cargo clippy -p rcfd-api --all-targets -- -D warnings` clean. Step 1 ran on C after `cargo build --release -p rcfd-cli
-p rcfd-runner -p rcfd-mcp` (exit 0); each command once (logs `s1082-test.log`, `e1082a.log`, `e1082b.log`,
`e1082c.log`, `de1082.log`, `b1082.log`, `mutations1082.log` in the scratch folder).

| Id | Limit | Measured | Met |
|---|---|---|---|
| T1 | as ADR 1077 | 2 MG002: `boundaries.spare` (spare), `mesh` (void) | met |
| T2 | as ADR 1077 | 1 MG003, error, `mesh`, stator, 64 cells | met |
| T3 | exactly 2 MG005, all then blade, each non-manifold 1, free 0 | 2: all, blade; each 1 and 0 | met |
| T4 | as ADR 1077 | 1 MG006, warning, left, count 4 | met |
| T5 | each built; c01, e_sector, s00 0 MG; e_cad one MG003 at entity_3_2, 64 cells | 4 of 4 built; 0, 0, 0; e_cad 1 MG003 at entity_3_2, 64 cells | met |
| T6 | 0 MG; 16 of 16 built | 16 of 16 built, 0 MG (annulus_3d_stage 0) | met |
| T7 | 0 MG | 13 example cases, 0 MG | met |
| T8 | 0 | 24 calls, 0 changed, 0 added, 0 removed | met |
| E1 | 0 failed; as at the base | corrected_f1032 11 passed; validate_case_f1032 6 passed, 4 ignored; ADR 1077's file 5 passed, 3 ignored | met |
| DE | 0 failed | 160 passed, 5 ignored | met |
| B1 | 0 failed | 3 passed, 1 ignored | met |

N1, `docs_site`, the proposal check, the patch check and `process_report --check` run on the results commit, as step 4
registers; their output is in the report to the lead.

Mutations, each once on a fresh `git archive` copy of C under `copy1082_<id>` with a fresh `target/mutation`, guarded,
each compiled first (exit 0 for all seven): MU1 caught by T1 (1 MG002); MU2 by T2 (2 MG003, rotor 48 and stator 64);
MU3 by T4 (0 MG006); MU4 by T3 (0 MG005); MU5 by T5 (e_cad's region null; T2 also missed); MU6 by T6 (1 MG); MU7 by T6
(1 MG). 7 of 7 caught by their catcher, each of which passes on C.

Deviations: none from the registered run. Not run: `npm` (no Studio file changed).

Size (actual): done; 0; 0; 1; 110000.

Decision by the registered rule: **done**. Every check of this record was met in its registered run with no amendment,
and MU1 to MU7 were each caught by their catcher. Question 1 below (e_cad against the clause "none of the evaluation set's
clean meshes") is the lead's reading; MG004 and MG007's full count are the follow-ups below, by the lead's answer to ADR
1077's questions 1 and 2.

### Open questions for the maintainer

Question 1 above, unchanged: recommended (a), a well-posed case on cad_export in a later record.

### For the lead: roadmap entries

> Status: done.

> Note: ADR 1082, 2026-12-05, done: ADR 1077's checks re-run under rule 13 with corrected expectations (T3 counts the gmsh build's set all, MG006 excludes the mixing-plane pair as it does a cyclic pair, e_cad's ill-posed set-up keeps its MG003); MG002, MG003, MG005, MG006 fire on their seeds at the expected regions, none on the generator meshes or the 13 examples, defaults and existing tests unchanged, nothing written, 7 of 7 mutations caught.

> Follow-up: title "validate_case MG004: inconsistent normals on shell element sets and coupling surfaces"; deps F-1079; acceptance "Every limit not stated here is registered in the ADR before the run. Once a solid case reads shell groups or a case names a coupling surface, validate_case reports MG004 (error) with the misoriented_edges count of rcfd_mesh::surface::diagnose for each shell element set and coupling surface; it fires on a seeded set with one flipped element at that set and on none of the evaluation set's meshes, the generator meshes or the shipped examples; defaults bit-identical; nothing is written."

> Follow-up: title "validate_case MG007: every faulty cell of Mesh::validate counted"; deps F-1079; acceptance "Every limit not stated here is registered in the ADR before the run. Where a mesh read fails Mesh::validate, the readers give the topology read before the build, rcfd-mesh gives the fault of every cell by validate's own checks, and validate_case reports MG007 with the count and the first cells; on seeded meshes with a registered number of faulty cells the count equals it; Mesh::validate's result and message and the quality report are unchanged; defaults bit-identical; nothing is written."
