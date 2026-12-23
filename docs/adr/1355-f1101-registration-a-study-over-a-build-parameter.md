# ADR 1355: F-1101 registration: a study over a build parameter builds the mesh file of each variant

Status: **REGISTERED 2026-12-22, written before any code of F-1101 and before any run of its checks.** Files were read; nothing was compiled or run.
Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief `docs/adr/briefs/f1101-study-build-parameter.md` and under
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1101-study-build-parameter`: be2bcb4f1 (the base B) with `f1099-refine-built-mesh` (ea92c45a3,
[ADR 1343](1343-f1099-registration-refine-coarse-pre-solve-and-cell-estimates-from-the-build-recipe.md)) merged as 42e992ba3. It lands after F-1099. Scratch folder `E:/projects/cfd/w49i-work/f1101-study-build-parameter-scratch`.

Size (agent): done; 0; 0; 1; 330000

## The acceptance, in clauses

- **c1** A study of `crates/rcfd-api/src/study.rs` may name a build parameter of a case's recipe, `recipe:<mesh>.<param>`, as a variable.
- **c2** Each variant builds its mesh file through `build_mesh` and names it in the variant's case.
- **c3** A mesh-convergence study of the cavity over `nx` on built meshes gives, per variant, the bits of the same study over `mesh.nx` on the generator path.
- **c4** A study over generator keys keeps its results.
- **c5** Defaults keep their bits: a case, mesh or call that does not use the new capability gives the bytes it gave before; `baseline_hashes.rs` and the case and mesh hash tables pass unedited.
- **c6** (the lead's goal) A failed build of a variant is reported by name and never uses another variant's mesh; a negative control checks it.

"Variant" is read as a design point of such a study. The title also says "design variants"; see question 1.

## What was read

[ADR 0942](0942-retiring-the-mesh-generator-enumeration-build-tools-feature-toggles-and-region-roles-plan.md), [ADR 1343](1343-f1099-registration-refine-coarse-pre-solve-and-cell-estimates-from-the-build-recipe.md), ADR 0034, the [tolerance table](../process/tolerances.md), [studies](../studies.md);
`study.rs`, `built.rs`, `case.rs`, `runctl.rs` and `design/case_eval.rs` of `rcfd-api`; `build.rs` with its submodules, `meshes.rs` and `design.rs` of `rcfd-workspace`; `cmd_study.rs`, `cmd_project.rs`; `read_recipe` in `rcfd-io`; the tests of F-095 and F-1099. What the code says:

- `rcfd study` is the only caller of `run_study`. It reads a case file; it does not open a project. `rcfd-api` is below `rcfd-workspace`, where `build_mesh` is; `rcfd-cli` depends on both.
- The static check of every case (`Case::semantic_errors`) plans its study, so a path it does not know is refused when the case is read.
- A point's row has the fingerprint of its settings; `--resume` keeps an `ok` row whose fingerprint equals the planned one. The planned fingerprint is made before anything runs.
- `build_mesh` never replaces a file. With `verify` it rebuilds a file from its recipe and compares the bytes.

## Design

- **D1, the variable.** `path = "recipe:<mesh>.<param>"`. `<mesh>` is the name of the case's mesh file without folder and extension (the name given to `build_mesh`); `<param>` follows the last dot and is a parameter the file's recipe records. Planning reads the recipe by
  seeking (`built::step`, split out of F-1099's `built::of`), with no mesh loaded. All sweep kinds and `grid` and `zip` work as for a settings path. A whole number for a parameter recorded as an integer becomes an integer, as for a settings path. Refused at
  `study.parameters.<n>.path`, before anything is written: a case without such a mesh file, another mesh name, a parameter the recipe does not have (the valid ones are listed), and `mesh.file` or `mesh.source` swept in the same study.
- **D2, the variant's file.** The variant's parameters are the recorded ones with the point's values put in. Its file is `meshes/<mesh>_v<16 hex digits>.rcfdmesh`, the digits being the FNV-1a hash of the family and all these parameters. So the name is known before the build (resume needs it), it changes with any
  parameter, and points that differ in other settings only have one file. `mesh.file` keeps its folder part.
- **D3, the build.** `rcfd-api` gets the trait `study::VariantMeshes` (`place`: the name; `build`: the file) and `run_study_with`, which takes it; `run_study` refuses a study with such a variable. `rcfd-workspace` implements it for the project the case lies in, by calling `Workspace::build_mesh` itself, so the
  files, the recipe beside the mesh and the `mesh_built` journal line are those of the tool. As in F-1099's refinement, a parameter recorded as a default stays one unless the default has changed since; that code is shared. Every flow family of `build_mesh` is taken, also those F-1099 leaves out (the fan and the registry families).
- **D4, never another mesh.** If the file exists, `build_mesh` with `verify` must find it equal to its recipe. Then, for a new file and an old one, the recipe inside the mesh file must record exactly the variant's family and parameters. Otherwise the point fails. A file that is not the variant's is neither used nor replaced.
- **D5, a failure.** A variant that is not built gives a failed row with exit code 3, no report values, and a message with the mesh file's name, each `recipe:` variable with its value, and the refusal of `build_mesh`. The point is not run. The other points are. The case of a point is checked before its mesh is built.
- **D6, the point's case.** It is the base case with the other values applied, `mesh.file` naming the variant's file, and no study parameters: `recipe:<mesh>` names the base's mesh and would be refused in a case that names another. The fingerprint leaves the study out already.
- **D7, the command.** `rcfd study` looks for the project folder above the case file only when a variable needs it, and refuses, writing nothing, when there is none or the mesh file is not directly in the project's `meshes` folder. `--list` needs no project. Builds are made one at a time; runs stay parallel.

No key, no schema text, no help text and no golden changes. Nothing here is numerical; no published source is needed and no vendor document was read.

## Set-ups

- **S1**, the convergence study: a cavity, lid 1, `nu` 0.1, SIMPLEC, `tolerance_u` 1e-6, at most 2000 iterations; reports: volume average and maximum of the speed. The base mesh `cavity` is `build_mesh` of `cavity_2d` {nx 8, ny 8, lx 1, ly 1}. Variables `recipe:cavity.nx` and `recipe:cavity.ny`, values 4, 8, 16, `zip`.
  Its twin has the generator and `mesh.nx`, `mesh.ny`.
- **S2**: S1 with `nx` alone, 4, 8, 16, and `physics.nu` 0.1, 0.2, `grid`: 6 points, 3 meshes.
- **S3**: S2's `nx` with 4, 0, 8. **S4**: the same with 4, 8.
- **S5**, families, built and not run: `box_2d` {nx 8, ny 10, lx 2, ly 1, grading 2} over `grading` by `linspace` 1 to 2, 3 values; `pipe_sweep` {nx 5, ny 3, nz 4, r_out 0.5, lz 1} over `nz` 4, 6; `registry_cavity_2d` {n 4, size 1} over `size` 1, 2; `axial_fan_sector` with the shipped h_slit controls over `n_blades` 5, 7.

## Checks

T is `crates/rcfd-cli/tests/study_build_parameter_f1101.rs`. "Bit" is the tolerance table's row "Bit-identity of default output".

| # | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| V1 | c1, c3 | S1 against its twin: per point the parameter values, status, exit code, state, iterations and report values of `table.json`, and the bytes of `solution.vtu` and `monitors.csv` | equal, 3 of 3; all `ok` | the acceptance (c3); Bit | equal | 1 | code verification |
| V2 | c2 | S1: each variant's file against the generator's mesh (`mesh_differences`) and against `build_mesh` of the parameters under another name (bytes of file and recipe) | 0 differences and equal bytes, 3 of 3 | the acceptance (c2); Bit | 0 | 1 | code verification |
| V3 | c2 | S2: 3 new mesh files with recipes, 3 `mesh_built` lines, the base mesh and the case file unchanged; reports equal to the twin over `mesh.nx` | as stated, 6 of 6 rows | the acceptance (c2, c3); D2 | as stated | 1 | code verification |
| V4 | c2 | S5 through `VariantMeshes`: each file's mesh against `build_mesh` of the parameters given directly | 0 differences, 9 of 9 | the acceptance (c2); Bit | 0 | 1 | code verification |
| V5 | c1 | S2 with `--parallel 3` in a second project, and S2 stopped after 2 points and resumed in a third: `table.json` and `table.csv` against V3's | equal bytes; the resume runs 4 and skips 2, and no `mesh_built` line is repeated | ADR 0034 (S3, S5); Bit | equal | 1 | code verification |
| N1 | c6 | negative control, S3: point 1 failed, exit 3, all reports null, the message has its mesh file's name, `recipe:cavity.nx = 0` and `/params/nx`; that file does not exist; points 0 and 2 equal the rows of S4 except the point number; the study exits with 3 | as stated | the lead's goal (c6); D5 | as stated | 1 | code verification |
| N2 | c6 | negative control, S4 with a file already at the name of the 8-cell variant: (i) the 4-cell variant's mesh and recipe, which agree with each other, (ii) its mesh file with the last byte changed, (iii) the mesh without its recipe. Each time point 1 fails by name with null reports, point 0 is `ok`, and the planted files keep their bytes. After they are removed, `--resume` gives the table of S4 | as stated, 3 of 3 | the lead's goal (c6); D4 | as stated | 1 | code verification |
| N3 | c1 | refusals at `study.parameters.<n>.path` with exit 3 and no file written: another mesh name, an unknown parameter, a generator case, a mesh file without a recipe, `mesh.file` swept too; and at the run: a case outside a project, `run_study` without a builder | 7 of 7 | D1, D7; ADR 0034 (static errors write nothing) | 7 | 1 | code verification |
| B1 | c4, c5 | the slab study of `study_w20c.rs` (`GRID`), the twin of S1 and a study with strings and JSON values, each run by `rcfd` of B and of the branch: every file of the output folder but `report.html` | equal bytes, 3 of 3 | the acceptance (c4, c5); Bit | equal | 1 | unchanged default output |
| B2 | c4, c5 | `rcfd-cli`: `study_w20c`, `python_w20c`; `rcfd-api`: `baseline_hashes`, `case_hashes_w48u`, `w48v_case_hashes`, `mesh_transform_w48u` | 0 failed, files unedited | the acceptance (c5); rule 3 | 0 | 1 | unchanged default output |
| B3 | c5 | `rcfd-mcp`: `refine_built_mesh_f1099`, `build_mesh_f1088`; `rcfd-workspace`: `build_mesh_axial_fan_f1096`, `build_mesh_registry_f1098`; `--lib` of `rcfd-api` and `rcfd-workspace` | 0 failed, files unedited | rule 3; rule 7 | 0 | 1 | unchanged default output |

**The registered run**, when the lead gives the word: T once, B1 once (it needs one build of `rcfd` at B in its own target folder), then B2 and B3 once each; release, `CARGO_BUILD_JOBS=2`, few test threads, on the commit that holds code and tests. Beside it `cargo fmt --check`, clippy of `rcfd-api`,
`rcfd-workspace` and `rcfd-cli` with `-D warnings`, `docs_site`, the proposal check and `process_report.py --check`. A compile error of T is mended before its run; that is not a run.

## Negative controls and mutations

N1, N2 and N3 are the controls. Mutations, each on a scratch copy, once against T:

| Id | Mutation | Caught by |
|---|---|---|
| MU1 (committed) | the recipe inside the file is not compared with the variant's parameters (D4) | N2 (i) |
| MU2 | a failed build falls back to the base case's mesh file | N1 |
| MU3 | the point's case keeps the base's `mesh.file` | V1 |
| MU4 | an existing file is used without `verify` | N2 (ii) |
| MU5 | the name's hash leaves the point's values out, so all variants have one name | V1, N1 |

## Decision rule

**Done** if every row is met in its one run and every mutation is caught; **partial** if a row is missed with its cause known; **todo** otherwise. A difference in V1, V2, V4 or B1 is a known miss with a diagnosis, never a tolerance.

## What is not covered

The design loop (question 1). A case whose mesh is a region recipe over a built mesh, whose steps would have to be applied again, and the solid families, which no flow case names. Two `rcfd study` processes that build the same variant at the same moment: neither uses a wrong mesh, but one may report a failure, and `--resume` mends
it. The variants' files are not removed after the study. A changed base mesh gives other names, so old variants' files stay.

## Existing tests and goldens

None needs an edit. The schema text of `study.parameters.*.path` ("Settings path the parameter overrides (as for --set)") does not name the new form; changing it would move the schema goldens, so [studies](../studies.md) has it instead.

## Open questions for the maintainer

1. **Design variants of the design loop** (`crates/rcfd-api/src/design`, `design_run_study`). Its parameter targets are settings paths too, but its runs go through the runner as `rcfd run --set` entries, are adopted by those entries, and have a store of their own. The acceptance names `study.rs` only, so this item does not touch them, though the title may
   be read to include them. (a) A new item gives the design loop the same variable, on `VariantMeshes` (recommended); (b) F-1101 stays partial until it has it.

## Amendment 1 (2026-12-22, before any code, compilation or run): the changed byte of N2 (ii)

The last byte of a native file lies in its recipe section, whose checksum the recipe check reads too, so MU4 would not be caught by it. In N2 (ii) the byte changed is the one in the middle of the file, which lies in the mesh sections. The planted file is then the 8-cell variant's own file with that byte
changed, beside its right recipe: the recipe inside it reads and agrees, and only `verify` can tell. The limit does not change.

## Amendment 2 (2026-12-22, before any compilation and any run): the fan of S5

Seven blades of the shipped h_slit chords and staggers on its hub radius are closer together than in any case of the repository, and the generator may refuse them. S5 takes `n_blades` 4 and 5 instead; the shipped case has 5. The library code is written and committed (adfdf04f6), not compiled. The limit of V4 does not change.

## Amendment 3 (2026-12-22, before any compilation and any run): the registry family's `n` in S5

The registry's cavity takes `n` as a list, one count per level. S5 builds `registry_cavity_2d` with {n [4], size 1}. Nothing else changes.

## Amendment 4 (2026-12-22, before any compilation and any run): question 1 decided by the lead; the schema text; a correction

**Question 1: (a). The lead decided this; it is not an answer of the maintainer.** The acceptance names `study.rs` only, so the decision rule stands. The design loop becomes F-1292. After the run, both paragraphs go into `docs/roadmap/proposals/1355-F-1101.json`. The first sentence of F-1101's note will be:

> The design loop (design_run_study) is not covered: only studies run by rcfd study take a build parameter, and F-1292 adds it to the design loop.

> Follow-up F-1292 (number given by the lead): Design variants of the design loop (design_run_study) that vary a build parameter build the mesh file of each variant. Deps: F-1101. Acceptance: Every limit not stated here is registered in the ADR before the run. A parameter target of a design study may be recipe:<mesh>.<param>; each candidate's mesh file is built through the builder interface of F-1101 (study::VariantMeshes) and named in the candidate's case, in process and in the --set entries of its run on the project's runner, which a repeated call adopts as today; a candidate whose mesh is not built is a failed evaluation that names the mesh file and the parameter, and is never run on another mesh; a design study of the cavity over nx on built meshes gives, per candidate, the bits of the same study over mesh.nx on the generator path. Studies without such a target keep their entries, stores and results byte for byte; baseline_hashes.rs and the case and mesh hash tables pass unedited.

**The schema text, for the maintainer.** Not edited here. `crates/rcfd-api/src/study.rs`, the doc of `study.parameters.*.path`. Now:

> Settings path the parameter overrides (as for --set)

Proposed:

> Settings path the parameter overrides (as for --set), or recipe:<mesh>.<param>, a build parameter of the case's built mesh

**Goldens it moves: none found.** "Existing tests and goldens" above says that the change would move the schema goldens. That was written without looking, and it is wrong. The text was searched for in every tracked file: apart from this ADR it is in `study.rs` only. The callers of `case_schema()`, `settings.schema` and `rcfd schema` in the
tests of the crates were read:

- The digests over a schema (`solid_case_nl_transient_f1142.rs`, `solid_case_nonlinear_default_bits_f973.rs`, `solid_node_set_selectors_f1028.rs`, `solid_rigid_modes_f1080.rs`, `solid_case_elastic_bbar_f1010.rs`, `solid_keys_in_schema_f1074.rs`, `f616_superelement_case_default_bits.rs`) are of the solid schemas, which have no `study`.
- `sliding_deforming_case_f1044.rs` no longer has its digest of the flow schema (the maintainer's answer of 2026-12-22).
- `ui_cli_adr0730.rs` and `ui_byte_identity_adr0730.rs` compare with the live export. The Studio inventory holds the key's name and type, not its text.

What does change is the output of `rcfd schema` and the reply of `settings.schema`, by this one text. That is why it still waits for the maintainer: (a) the text goes in with the next batch of approved text edits, and `case_schema_page`, the two `ui_*_adr0730` tests and `baseline_hashes` run with it (recommended); (b) it stays, and `docs/studies.md` alone
describes the form.

## Amendment 5 (2026-12-22, before any compilation and any run): the schema text is edited, by the lead's decision

**The lead decided this; it is not an answer of the maintainer.** No existing test or golden was found that holds the text, so option (a) of amendment 4 is taken now: the doc of `study.parameters.*.path` in `study.rs` has the proposed wording, in the commit that adds this amendment. The design's sentence that no schema text changes no longer holds for this one text.

Row B2 gets these suites beside its own; `baseline_hashes` is in it already:

| # | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| B2 (added) | c5 | `rcfd-api`: `case_schema_page`, `ui_byte_identity_adr0730`, `ui_metadata_adr0730`; `rcfd-cli`: `ui_cli_adr0730` | 0 failed, files unedited | the acceptance (c5); rule 3 | 0 | 1 | unchanged default output |

If one of them, or any other existing test, holds the old text, the edit is taken back and reported; the test is not edited. The output of `rcfd schema` and the reply of `settings.schema` change by this text.

## Amendment 6 (2026-12-22, before any compilation and any run): target folders

Every source tree has a `CARGO_TARGET_DIR` of its own: this branch, the copy of B and the copy of each mutation. The run script refuses a folder that another tree has used. No row changes.

## Addendum 1: results (2026-12-22)

One run, on 54e1e1de4; no amendment after it. The code compiled at the first try and clippy of `rcfd-api`, `rcfd-workspace` and `rcfd-cli` (`-D warnings`) was clean, so no fix came between registration and run.

| # | Limit | Measured | |
|---|---|---|---|
| V1 | equal, 3 of 3, all `ok` | 3 of 3; 83, 88 and 88 iterations, `solution.vtu` and `monitors.csv` equal | met |
| V2 | 0 differences, equal bytes, 3 of 3 | 0, equal, 3 of 3 | met |
| V3 | 6 of 6 rows | 6 of 6; 3 new meshes with recipes, 3 `mesh_built` lines, base mesh and case file unchanged | met |
| V4 | 0 differences, 9 of 9 | 0, 9 of 9 (16 to 13332 cells) | met |
| V5 | equal bytes; 4 run, 2 skipped | parallel and resumed equal; 4 and 2; each mesh built once | met |
| N1 | as stated | exit 3, the message has the mesh file, `recipe:cavity.nx = 0` and `/params/nx`; no file; the other points equal | met |
| N2 | 3 of 3 | 3 of 3; planted files kept, `--resume` gives the table | met |
| N3 | 7 of 7 | 7 of 7 | met |
| B1 | equal bytes, 3 of 3 | 3 of 3: 56, 11 and 14 files | met |
| B2 with its added suites | 0 failed | 0 failed: `study_w20c` 12, `python_w20c` 1, `ui_cli_adr0730` 6, `baseline_hashes` 3, `case_hashes_w48u` 1, `case_schema_page` 2, `mesh_transform_w48u` 13, `ui_byte_identity_adr0730` 5, `ui_metadata_adr0730` 7 | met |
| B3 | 0 failed | 0 failed: 9 and 11; 8 and 5; `--lib` 169 and 35 | met |

**Mutations**: five of five caught, each by every row named for it. MU1: N2. MU2: N1, N2. MU3: V1, V3/V5. MU4: N2. MU5: V1, N1, and all others but N3.

Beside the run: `docs_site` 2 passed; every committed mutation patch applies; `process_report` names only the two generated pages, which the lead writes.

**What the rows do not show.** `w48v_case_hashes`, named in B2, holds one test, an ignored tool that prints hashes: it checked nothing. The case hashes rest on `baseline_hashes` and `case_hashes_w48u`. In the study with strings and JSON values of B1 the two `simple` points diverge, in B and in the branch alike (exit 6); the two `simplec` points
converge. The files are equal in all four.

**Deviation.** `cargo fmt --check` cannot run on this workspace under Windows (the command line gets too long). `rustfmt --check`, edition 2021, on every tracked `.rs` file took its place: 0 differences.

Not run: nothing else.

Size (actual): done; 0 further registrations, 6 amendments; 0 heavy runs; 1 new question; about 83000 bytes of diff over the merge of F-1099.

**Decision**, by the registered rule: **done**. Every row is met in its one run and every mutation is caught. It lands after F-1099.

### For the lead: roadmap entries

- Status: `done`.
- Note: as in `docs/roadmap/proposals/1355-F-1101.json`; its first sentence is the one of amendment 4.
- Follow-up: F-1292, as in amendment 4. The form of the proposals takes no number as a key, so it stands there as `design-loop-build-parameter`; the note names F-1292.
