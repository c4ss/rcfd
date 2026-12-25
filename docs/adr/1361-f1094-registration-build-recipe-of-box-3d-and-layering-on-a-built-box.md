# ADR 1361: F-1094 registration: the build recipe of box_3d with its sections, and layering on a built box by its recorded layer stack

Status: **REGISTERED 2026-12-22, written before any code of F-1094 and before any run of its checks.** Files were read; nothing was compiled or run.
Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief `docs/adr/briefs/f1094-box-3d-recipe.md` ([the brief](briefs/f1094-box-3d-recipe.md)) and under
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1094-box-3d-recipe`; the base B is de7514402 (F-1285's tip a7917533a with batch 13, be2bcb4f1). Scratch folder
`E:/projects/cfd/w49i-work/f1094-scratch`, with a target folder of this source tree alone.

Size (agent): done; 0; 0; 1; 250000

## Acceptance, in clauses

From `docs/roadmap.json`, F-1094:

- **a1** `build_mesh` takes `box_3d` with `section` = box, rectangles or triangles and records the layer stack (layers, axis, piston patch) as a provided structure.
- **a2** `dynamic_mesh.deformation = "layering"` accepts a mesh file that provides a layer stack when the stack rebuilt from the recorded recipe gives the file's mesh bit for bit (the `same_mesh` check).
- **a3** It refuses any other mesh file with a located message naming the missing structure. The lead's words add: a record that does not fit the mesh in its file (wrong axis, wrong layer count, wrong patch) is refused, not believed.
- **a4** The generator path keeps its refusal texts.
- **a5** E1 to E3 of [ADR 0942](0942-retiring-the-mesh-generator-enumeration-build-tools-feature-toggles-and-region-roles-plan.md) for every option of the family and every case of the inventory that uses it. A difference is a known miss with a diagnosis, never a tolerance.
- **a6** Defaults keep their bits; `baseline_hashes.rs` and the case and mesh hash tables pass unedited.

## What the code says

- The generator (`sim.rs`) builds `gen::box_mesh` for `box` and `ExtrudedStack::uniform(...).mesh()` for `rectangles` and `triangles`. Its keys are `mesh.nx`, `ny`, `nz`, `lx`, `ly`, `lz` and `mesh.box_3d.section`; an absent table means `box`. The extruded forms need `nx >= 2`.
- `Layers::from_case` (`dynmesh.rs`) builds the stack from the case's keys and compares its mesh with the case's by `same_mesh`: the content hash, the patch names and the point bits. Neither the content hash nor `same_mesh` looks at a patch's kind or periodic partner. On the generator path no key can change those; on a mesh file `mesh.periodic_pairs` can.
- The native file has had a place for a stack since F-1087, `provided/layer_stack` (the planes, `h0`, the two thresholds and the cross-section). It names no axis and no piston patch, and nothing writes or reads it yet but `inspect_mesh`.
- `rcfd_api::built::of` (F-1099) turns a recorded recipe into a generator case again.
- `check_layering` refuses every mesh file at `mesh.source`, and with `piso` / `pimple` every case without `mesh.box_3d.section` = rectangles or triangles, a table that a mesh file may not have.
- The feature registry holds the same two refusals as conditions on the settings alone (`ly_file`, `ly_section`), and `validate_case` reports them (VC250). Unchanged, they would refuse a built box there.

## Design

- **D1, the family.** `box_3d` joins `build.rs`'s families: `lx`, `ly`, `lz`, `nx`, `ny`, `nz`, `section`; counts `nx`, `ny`, `nz`. `section` is the case key `mesh.box_3d.section`; left out it is recorded as `"box"`, tagged default. The mesh is the generator's, through `rcfd_api::sim::build_mesh`.
- **D2, the record.** A box with at least 2 layers is written with `provided/layer_stack` (the planar or the extruded stack, as F-1087 stores it) and a small new section `provided/layering`, JSON `{"axis": "x", "layers": nx, "piston_patch": "xmax"}`. The existing section and its Rust type keep their shape, because existing tests build
  them. A build of today that does not know the new section keeps it, as F-1087 D5 says. A box with `nx = 1` has no stack and gets neither section. The reply and `inspect_mesh` give `axis` and `piston_patch` within `provided.layer_stack`.
- **D3, reading.** `rcfd_api::layer_record` makes the record of a generator case and reads the one of a mesh file, by seeking over the large sections, inside the case's sandbox.
- **D4, not believed.** The stack a run uses is always the one rebuilt from the recipe. The file's two sections must equal the record made from the recipe, field by field (axis, layers, piston patch, then the stack with every bit); that is a static check. At the start of a run the rebuilt mesh must be the case's
  mesh by `same_mesh` and also by `native_mesh::mesh_differences`, which compares kinds, partners and zones. So a changed record, recipe or mesh is refused, and so is a scaled, transformed, paired or cut mesh.
- **D5, the messages.** For a mesh file, at `mesh.source`: today's sentence, then `, or a mesh file that provides its layer stack: ` and what is wrong with this one: the name of the missing section, or the field with both values. The text starts as today because the registry's parity test looks for it.
  With `piso` / `pimple` the section asked for is the recipe's; without a record it is the case's, as today.
- **D6, the registry.** `ly_file` fires on a mesh file only where `mesh.file` is empty, and `ly_section` not on a case that names a file. What a file holds is no setting; `check_layering` decides it, and `validate_case` reports that check. No condition is added or removed. The catalogue's sentence on layering's mesh names the built box.
- **D7** `built::of` maps `section`, so `refine_case_mesh` and the cell estimates of F-1099 take a built box without code of their own.

No new numerical method, so no published source is needed (rule 4); no vendor document was read.

## Set-ups

Meshes, each as a generator case and as a file from `build_mesh`:

- **M1 to M3**: {nx 5, ny 3, nz 2, lx 1.5, ly 0.6, lz 0.4} with `section` box, rectangles, triangles. **M4**: no parameter at all. **M5**: {nx 1, ny 4, nz 3}, box.
- Flow for M1 to M5: a lid (`ymax`, velocity (1, 0, 0)) over five walls, SIMPLEC, upwind, `nu` 0.1, 60 iterations.
- **P1 to P3**: ADR 0191's compressible piston, {nx 10, ny 1, nz 1, lx 1, ly 0.1, lz 0.1}, period 4, end time 8 (compressed to 0.4 of its length and back), the three sections.
- **P4 to P7**: ADR 0257's `piso` channel, {nx 20, ny 2, nz 2, lx 1, ly 0.2, lz 0.2}, `dt` 0.005, end time 0.6, piston at -t^2 and +t^2, sections rectangles and triangles.
- **I**: the inventory. By a search of the files `case_hashes_w48u.rs` reads and of `baseline_hashes.rs`, the only case is the piston block of `docs/dynamic-mesh.md` (40 x 2 x 2); the test walks the documents again and counts. `bench/large/l3_cube100_simple.toml` is in neither list.

## Checks

T is `crates/rcfd-mcp/tests/build_mesh_box_3d_f1094.rs`. "Bit" is the row "Bit-identity of default output" of the [tolerance table](../process/tolerances.md).

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| B1 | a1 | M1 to M5: the recipe's parameters and tags, the counts, `provided/layer_stack` against a stack the test builds itself, `provided/layering` against the text written in the test, the reply and `inspect_mesh`; M5 has no record and `layer_stack` null | as stated, 5 of 5 | the acceptance (a1) | as stated | 1 | code verification |
| B2 | a1 | refused builds: `section` "hexagons" at `/params/section`; rectangles with `nx` 1 at `/params/nx`; `grading` 2 at `/params/grading`; each with the generator path's message, no file written | 3 of 3 | the acceptance (a1); ADR 0988 D5 | as stated | 1 | code verification |
| B3 | a1 | `verify` of M1 to M5 is equal; with `section` changed in M2's recipe it is not | 5 of 5, and unequal | ADR 0988 D8 | as stated | 1 | code verification |
| E1 | a5 | M1 to M5, P1 to P7, I: the file read back against the generator's mesh by `mesh_differences`, and the content hash of the case on the file | no difference, 13 of 13 | the acceptance (a5); Bit | equal | 1 | code verification |
| E2 | a5 | the same: face centres, area vectors, cell centres and volumes | 0 differing bits, 13 of 13 | the acceptance (a5); Bit | 0 | 1 | code verification |
| E3 | a5 | M1 to M5 and I for 60 iterations: the hash of `baseline_hashes.rs` (ux, uy, p, T, flux), file against generator | equal, 6 of 6 | the acceptance (a5); Bit | equal | 1 | code verification |
| E4 | a2, a5 | P1 to P7 to their end time, file against generator: the number of steps, the cells after every step, and the bits of rho, ux, uy, uz, p, T (those the case has) and the flux; each run changes its layers at least once, P1 to P3 in both directions | equal, 7 of 7 | the acceptance (a2, a5); Bit | equal | 1 | code verification |
| L1 | a3 | no record: a built `cavity_2d`, M5, M1 without either section, M1 without `provided/layering`, M1 without its recipe, a Gmsh name that does not exist; `dynmesh::check` and `Simulation::new` | refused at `mesh.source` by both, the message naming what is missing, 6 of 6 | the acceptance (a3) | as stated | 1 | code verification |
| L2 | a3 | planted in M1's file, the mesh untouched: axis "y"; layers 4; piston patch "xmin"; piston patch "ymax"; a stack of 4 layers; `h0` one bit larger; M2's extruded stack; a recipe with `nx` 4 and its count | refused at `mesh.source` by both, naming the field, 8 of 8 | the acceptance (a3) and the lead's words | as stated | 1 | code verification |
| L3 | a2, a3 | record and recipe fit each other but not the mesh: the mesh of a box one bit longer; `ymin` renamed; `mesh.scale` 2; `mesh.periodic_pairs` on ymin and ymax; `mesh.transform` moving nothing but by 360 degrees is accepted or refused as on the generator path | the first four refused at `mesh.source` by `Simulation::new`; the fifth the same outcome on both paths | the acceptance (a2) | as stated | 1 | code verification |
| L4 | a4 | generator path: `box_2d`; `piso` with `box`; `nx` 1; and on a file the table `mesh.box_3d` with triangles | the texts of B, written out in the test, 4 of 4 | the acceptance (a4) | equal | 1 | unchanged default output |
| L5 | a3 | `piso` on M1's file (section box) | the text of B at `dynamic_mesh.deformation` | the acceptance (a3) | equal | 1 | code verification |
| V1 | a2, a3 | `validate_case` of P1 and P4 on their files; the same on a file without the record | no error; an error at `mesh.source` naming the structure | D6 | as stated | 1 | code verification |
| R1 | a1 | `refine_case_mesh` of P5 on its file (triangles): the new file against the generator with every count doubled; its record has 40 layers; layering accepts it | no difference; as stated | ADR 1343 D2; D7 | as stated | 1 | code verification |
| D1 | a4, a6 | `rcfd-api`: `baseline_hashes`, `case_hashes_w48u`, `w48v_case_hashes`, `layering_ale_f259`, `tree_wiring_f259`, `native_mesh_f1087`, `feature_registry_f1111`, `case_schema_page`; `rcfd-cli`: `layering_ale_f259`, `tree_wiring_f259`, `remeshing_tree_f305` | 0 failed, files unedited | the acceptance (a6); rule 3 | 0 | 1 | unchanged default output |
| D2 | a6 | `rcfd-mcp`: `build_mesh_f1088`, `build_mesh_2d_blocks_f1090`, `build_mesh_annulus_pipe_f1091`, `refine_built_mesh_f1099`, `coarse_pipe_sweep_f1285`, `inspect_mesh_recipe_f1089`, `list_features_f1075`, `inspect_mesh_families_f1158`; `rcfd-workspace`: `build_mesh_axial_fan_f1096`, `build_mesh_solid_f1097` | 0 failed but for `k0_the_families_built_are_every_build_family`, until the edit below is approved | the acceptance (a6); rule 3 | as stated | 1 | unchanged default output |

**The registered run**: T once with `--nocapture`, then D1 and D2 once each, release profile, `CARGO_BUILD_JOBS=2`, few test threads, on the commit that holds code and test, after the lead's build word. Beside it, by rule 7: `rustfmt --check` on the changed files, clippy of the changed crates with `-D warnings`,
`git apply --check` of every `*.mutation.patch`, `docs_site`, the proposal check and `process_report.py --check`. A compile error of T is mended before its run; that is not a run.

## Negative controls and mutations

L1 to L3 and the changed recipe of B3 are the controls. E4's two paths share the stack's code, so it cannot see a fault of `layering.rs`; ADR 0191 and ADR 0257 check that against library runs, and D1 runs them. Mutations, each on a scratch copy, run once against T:

| Id | Mutation | Caught by |
|---|---|---|
| MU1 (committed) | the axis, the layers and the patch of the file are not compared with the recipe's | L2 |
| MU2 | the rebuilt mesh is not compared with the case's on a mesh file | L3 |
| MU3 | the record names `xmin` as the piston | B1 |
| MU4 | `built::of` drops `section` | E4, R1 |
| MU5 | `ly_file` as at B | V1 |

## Existing tests

One file asserts the families of B, `crates/rcfd-mcp/tests/inspect_mesh_families_f1158.rs`. It is not edited here; the text needed, for the lead:

1. In `flow_builds`, after the row `a1`, two lines: `// ADR 1361: the box of F-1094` and `("x1", "box_3d", json!({"nx": 4, "ny": 3, "nz": 2, "section": "rectangles"})),`.
2. In K0: `built.len() == 19` becomes `built.len() == 20`.
3. In F1: `pv["layer_stack"].is_null()` becomes `pv["layer_stack"].is_null() == (family != "box_3d")`, and `nm.provided.layer_stack.is_none()` becomes `nm.provided.layer_stack.is_none() == (family != "box_3d")`.
4. In F1: `flow_builds().len() == 18` and `assert_eq!(flow_builds().len(), 18, ...)` become 19.
5. In F3: `origins_ok == 22 && want.len() == 22`, and "22 origins" in its text, become 23.

Until then K0 fails, because `box_3d` is listed and not built there; the other tests of the file loop over their own rows. No golden changes: the tool's description names no family.

## Decision rule

**Done** if every row is met in its one run, every mutation is caught and the edit above is approved and made; **partial** if a row is missed with its cause known, or the edit is open; **todo** otherwise.

## Not covered

- What [F-259](0191-f259-registration-case-tree-and-cli-wiring-of-layering-and-compressible-ale.md) leaves open and this item does not use: the mesh-speed step as the default, the layer thresholds as keys (0.4 and 1.6 stay), the sections in the Studio's lists (F-293).
- Another axis or piston patch than x and `xmax`: the record names them so that a later item can add them; today any other value is refused. A stack that is not uniform or not a `box_3d` recipe is refused too.
- A mesh file whose keys `mesh.nx` or `mesh.generator` are written by hand: they are ignored for the stack, but `mesh.nx = 1` is refused as today.
- Remeshing (F-305) and adaptation (F-1095) on a built box, and `initial.method = "coarse"`, which `box_3d` does not take on the generator path either.
- The translator of legacy cases, which does not exist yet; with E1 to E4 met it may enable the family.

## Open questions for the maintainer

1. **The edit of `inspect_mesh_families_f1158.rs` above.** (a) Approve it as written (recommended: the test's rule is that every build family is built there, and the item adds one). (b) Leave K0 failing; the item stays partial.

## Amendment 1 (2026-12-22, before any compilation and any run): the sixth file of L1

L1 names "a Gmsh name that does not exist". `Simulation::new` reads the mesh before it looks at the motion, so such a case stops at `mesh.file` and cannot test this item's refusal there. The sixth file is instead a Gmsh mesh that exists,
`cad_export.msh` of the test data that `inspect_mesh_families_f1158.rs` uses. The missing name stays covered on the static path by `layering_ale_f259.rs` and `tree_wiring_f259.rs` (row D1). The limit, 6 of 6, does not change.

## Amendment 2 (2026-12-22, after the registered run on 1316770ad, before the corrected run): the helper that reads a case

The registered run is made. B1, B2, B3, V1, R1 and D1 met their limits, and D2 did as stated (K0 fails, nothing else). E1 to E4 and L1 to L5 stopped in their set-up, all at one line of the test's helper `on_mesh`, before any quantity of theirs was measured: it reads the physics of the case alone, without a mesh section,
and reading a case runs the static checks, so a layering case was refused there with the generator path's text for `cavity_2d`, the default generator. The same reading would also have stopped the cases of L1, L2 and L4, which the static check has to refuse, before the test could ask it.

By rule 2 the set-up is corrected and the old tests stay as ignored records:

- The physics is read together with a valid box ({nx 20, section rectangles}), whose mesh table is then replaced by the case's own; the settings are put into the case without the static checks (`Case::tree`), which the test calls itself.
- The seven tests keep their names, now ignored, with the old helper. The corrected tests have the same bodies with the new helper and names that begin with `corrected_`. The registered run of E1 to E4 and L1 to L5 is made once more, with these alone.
- The committed mutation patch names `corrected_l2_a_planted_record_is_refused_not_believed`.

No library code, row or limit changes.

## Amendment 3 (2026-12-22, after the corrected run on eea22d90d, before the run of its correction): the periodic pair of L3

In the corrected run E1 to E4, L1, L2, L4 and L5 met their limits. L3 gave 3 of 4: the case with `mesh.periodic_pairs` was refused, but at `mesh` with "patch 'ymin' is periodic; the compressible solver has no periodic boundaries". That is an older refusal of the compressible solver, which comes before the motion is built.
The row's pair was put into the compressible piston case, so it could not reach this item's comparison: a defective set-up, not a finding about it. (The diagnosis printed the case's refusals once in the scratch copy.) The three other meshes and the turned one did as registered.

The pair is therefore made in a case whose solver takes periodic patches: the file of P4 (20 x 2 x 2, section rectangles) with the `piso` channel, without its tables for `ymin` and `ymax`, and `offset` [0, 0.2, 0]. The limit stays: the four cases refused at `mesh.source` by `Simulation::new` with the text of the comparison, the fifth the same outcome on both paths.
The test `corrected_l3_...` becomes an ignored record, and `corrected2_l3_a_mesh_that_the_recipe_does_not_build_is_refused` is run once, alone. No library code changes.

## Addendum 1 (2026-12-22): results

Registered run on 1316770ad, the corrected run of E and L on eea22d90d (amendment 2), the run of L3's correction on d34af3ad0 (amendment 3); release, `CARGO_BUILD_JOBS=2`, at most two test threads, in a target folder of this worktree alone. The build log names `rcfd-io`, `rcfd-api`, `rcfd-workspace` and `rcfd-mcp`, compiled from this worktree without a warning.
The library code is the same in all three.

| Id | Limit | Measured | Met |
|---|---|---|---|
| B1 | 5 of 5 | 5 of 5; M5 (one layer) has no record | yes |
| B2 | 3 of 3 | 3 of 3 | yes |
| B3 | 5 of 5, and unequal | 5 of 5 equal, unequal with another section | yes |
| E1 | no difference, 13 of 13 | no difference, 13 of 13; `baseline_hashes.rs` has no `box_3d` case | yes (amendment 2) |
| E2 | 0 differing bits, 13 of 13 | 0, 13 of 13 | yes (amendment 2) |
| E3 | equal, 6 of 6 | equal, 6 of 6 | yes (amendment 2) |
| E4 | equal, 7 of 7 | equal, 7 of 7; 852, 852, 1217 and four times 120 steps; P1 to P3 remove 6 layers and add 6, P4 and P5 remove 7, P6 and P7 add 7 | yes (amendment 2) |
| L1 | 6 of 6 | 6 of 6 (the sixth file by amendment 1) | yes (amendment 2) |
| L2 | 8 of 8 | 8 of 8, and the untouched file is taken | yes (amendment 2) |
| L3 | four refused, the fifth the same on both paths | 4 of 4; the fifth taken on both paths | yes (amendment 3; 3 of 4 before it) |
| L4 | 4 of 4 | 4 of 4 | yes (amendment 2) |
| L5 | the text of B | the text of B | yes (amendment 2) |
| V1 | as stated | P1 and P4 without error; without the record an error at `mesh.source` | yes |
| R1 | no difference; as stated | no difference, 40 layers, layering starts | yes |
| D1 | 0 failed, files unedited | 11 programs, 0 failed; `baseline_hashes` 3 passed. `w48v_case_hashes` holds one ignored printing tool, so it checked nothing | yes |
| D2 | 0 failed but for K0 | 10 programs; K0 failed, nothing else | yes |

**Mutations**, on a scratch copy with a target folder of its own; each log names `rcfd-api` as compiled there:
MU1 by L2 (3 of 8 left); MU2 by L3 (0 of 4); MU3 by B1, and by L2 and R1; MU4 by E4 (1 of 7) and R1, and by V1 and L3; MU5 by V1 (0 of 2 taken). 5 of 5 caught, each by the rows named before the run. The restored copy passes 12 of 12.

**The edit of `inspect_mesh_families_f1158.rs`** was made in the scratch copy only, exactly the five changes of "Existing tests" (`rustfmt` puts the new row on five lines): 9 passed, 0 failed, the one ignored record as before. The file of this branch is unedited and its K0 fails until the maintainer approves the edit.

**Beside it**: clippy of `rcfd-io`, `rcfd-api`, `rcfd-workspace` and `rcfd-mcp`, all targets, `-D warnings`: clean after one needless borrow in T was removed (after the runs; T then passed again, 12 of 12); `rcfd-api --lib` 169 passed and `rcfd-io --lib` 40 passed, 0 failed; `rustfmt --check` of the changed files: clean; every `*.mutation.patch` of the repository applies; `docs_site`: 2 of 2 passed, with this addendum in the page.

**Deviations**: two defective set-ups of the test (amendments 2 and 3), each corrected before its run, the eight old tests kept as ignored records; the scratch copy's first build, the one of the edit's proof, ran without the limit of two jobs.

**Not run**: the hosted full gate.

Actual size: partial; 0 further registrations; 0 heavy runs; 1 question for the maintainer; the bytes read were not measured.

**Decision by the rule: partial.** Every row is met and every mutation is caught, but the edit of the existing test is open. With the edit approved and made as proven, the item is done.

### For the lead: roadmap entries

Proposed status: partial (done once the edit is approved and made).

> ADR 1361, 2026-12-22, partial: build_mesh takes box_3d with section = box, rectangles or triangles and records its layer stack (layers, axis x, piston patch xmax) in the mesh file; dynamic_mesh.deformation = layering takes a built box when the stack rebuilt from the recipe fits the record and gives the case's mesh bit for bit, and refuses any other file at mesh.source, naming what is missing or wrong (6 of 6 without the record, 8 of 8 planted, 4 of 4 changed meshes); 13 built meshes equal the generator's, 6 steady runs and 7 layering runs give the generator path's bits, defaults keep theirs, 5 of 5 mutations caught. Open: the maintainer's word on five additions to inspect_mesh_families_f1158.rs, proven in a scratch copy (9 passed); with them the item is done.

## Note (2026-12-23): the approved edit is in

Approved by the maintainer's answer of 2026-12-23, item 23, and applied in 50c197295: the five additions to `inspect_mesh_families_f1158.rs` (9 passed). With the edit on the branch the decision rule gives **done**.
