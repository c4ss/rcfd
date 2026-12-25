# ADR 1343: F-1099 registration: refine_case_mesh, the coarse pre-solve and the cell estimates of a built mesh from its recipe

Status: **REGISTERED 2026-12-22, written before any code of F-1099 and before any run of its checks.** Files were read; nothing was compiled or run.
Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief `docs/adr/briefs/f1099-refine-built-mesh.md` and under
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1099-refine-built-mesh` at 744161af5 (the base B), scratch folder
`E:/projects/cfd/w49i-work/f1099-scratch`.

Size (agent): partial; 0; 0; 1; 450000

(Expected partial for one reason, under "What cannot be met as written".)

## The acceptance, in clauses

- **c1** `refine_case_mesh` of a case whose `mesh.file` is a built mesh builds a new mesh file from the recorded recipe with every count of `count_keys` doubled, and edits `mesh.file` through `edit_case`'s rule.
- **c2** `initial.method = "coarse"` builds its coarse mesh in memory from the recipe with the counts divided.
- **c3** The cell estimates of `plan.rs` (it is `crates/rcfd-workspace/src/plan.rs`) and `mesh_preview.rs` read the recipe counts.
- **c4** On built cavity, annulus and pipe cases the refined file equals the generator's mesh at doubled counts bit for bit.
- **c5** On the same cases the coarse pre-solve gives the generator path's bits.
- **c6** A mesh file without a recipe keeps today's refusal texts; generator cases keep their results and texts.
- **c7** Defaults keep their bits; `baseline_hashes.rs` and the case and mesh hash tables pass unedited.

## What was read

[ADR 0942](0942-retiring-the-mesh-generator-enumeration-build-tools-feature-toggles-and-region-roles-plan.md), [ADR 1257](1257-f1090-registration-landing-of-the-2d-block-families-on-main.md),
ADRs 0988, 1008, 1029 and 1020 for the recipes, the [tolerance table](../process/tolerances.md); `refine.rs`, `init.rs`, `mesh_preview.rs`, `facts.rs`, `sim.rs` (`build_untransformed_mesh`, `Simulation::new`,
`apply_initial_method`), `native_mesh.rs`, `recipe.rs`, `container.rs`; `build.rs` with its three submodules, `facts.rs`, `plan.rs`, `runs.rs` and `write.rs` of `rcfd-workspace`; the tests of F-1090, F-1091 and ADR 0737.

What the code says:

- A native file holds the recipe in its section `recipe` (the last one, the sections are sorted) and the counts in `provided/recipe_counts`. A recipe records every parameter with its value and whether it was a default. For the
  12 flow families the family name is the generator name and the parameters are the `mesh` keys, with `nu` for `physics.nu`.
- Today a file case is refused by `count_refinement` (1009), by `init::check` and by `init::coarse_case`; `estimate` gives none; `cell_estimate` tries the Gmsh reader on the native file and gives none; `Plan::of` gives no cells.
- After a mesh file is read, `mesh.scale`, `mesh.periodic_pairs` and `mesh.interfaces` act on it, then `mesh.exclude` and `mesh.transform`. The coarse mesh of a built case must go through the same steps, or it covers another domain.

## Design

- **D1, the recipe of a case.** A new module `rcfd_api::built`: `of(case)` gives the family and the mesh-only generator case of the recipe, or none. None when the source is not a file, the file is outside the case's sandbox, is not
  a native file, holds no recipe of form 1 with the single step `build`, names a family without `count_keys` (the fan, the solid and the registry families), does not read as a case, or when the recipe's counts and `recipe_counts` differ.
  Where it gives none, everything goes today's way. `rcfd_io::native_mesh::read_recipe` reads the two sections by seeking over the others, so an estimate does not load the mesh.
- **D2, refine.** `refine::built_refinement` runs `count_refinement`, unchanged, on the recipe's case and takes the cells from the case's own mesh. `refine_case_mesh` checks the base hash, builds the refined mesh with `build_family` (the
  counts doubled; a parameter recorded as a default stays one, unless the default has changed since), writes `meshes/<stem>_x2.rcfdmesh` and its recipe as `build_mesh` writes them, and sets `mesh.file` with `edit_case`. A second refinement
  makes `_x4`, not `_x2_x2`. The tool gets no new argument. If both files exist with the same bytes they are used again (two cases on one mesh); with other bytes the call is refused, 1004. If the edit is refused, the files this call wrote are
  removed, so a refusal leaves nothing. One `mesh_built` journal line is written after the edit, by `refine_case_mesh`.
  The reply has today's keys; `edits` holds the one edit of `mesh.file`, and `counts` and `mesh` {`path`, `recipe`, `family`, `reused`} are added.
- **D3, the coarse pre-solve.** `coarse_case` divides the recipe's counts by the generator path's own code and keeps `mesh.file`; the coarse mesh is built from the divided recipe, taken through the file path's steps (the function that does
  them is split out of `build_untransformed_mesh`) and given to the simulation in memory. The families are `COARSENABLE`, as today.
- **D4, estimates.** `estimate`, `cell_estimate` and `Plan::of` count the recipe's case. With `mesh.exclude` zones the estimate of a built mesh is none, because the run has fewer cells. The limit text of `mesh.preview` names the family.
- **D5, not changed.** `mesh.refine` of the service and `rcfd check --refine` keep 1009 for every mesh file: they edit a session or print, and have no project folder to build in. No case key, no schema text and no tool description changes.

Nothing here is numerical; no published source is needed and no vendor document was read.

## What cannot be met as written

**c5 for the pipe.** The generator path refuses `initial.method = "coarse"` for `pipe_sweep`: it is not in `COARSENABLE`. There are no bits to compare with, and adding it would turn a text of a generator case into a result, which c6 forbids. The built
pipe is refused at the same key (row C3). By rule 8 the clause is not met, so the outcome is partial until question 1 is answered.

## Set-ups

- **M1 to M13** (family, parameters given): `cavity_2d` {nx 6, ny 5, lx 1, ly 0.8}; `box_2d` with R1 of ADR 1257; `box_2d` with its R2 (`target_y_plus`, `nu`); `channel_2d` with its R5; `channel_2d_interface` with its R7; `wedge_2d`
  {nx 12, ny 6}; `nozzle_2d` {nx 12, ny 6}; `cylinder_ogrid`, `annulus_3d`, `annulus_3d_interface`, `annulus_3d_stage`, `annulus_3d_sector` and `pipe_sweep` with R1, R2, R3, R4, R6 and R7 of ADR 1008.
- **The generator at n times the counts**: the case of the parameters given with every key of `count_keys` multiplied (a `_right` count of 0 stays 0), built by `rcfd_api::sim::build_mesh`.
- **Coarse cases**, factor 2, 20 coarse iterations, 5 fine iterations, steady: K1 cavity 8 x 8 (lid, walls), K2 the same with the energy equation, K3 `box_2d` 8 x 8 with `grading` 2, K4 `channel_2d_interface` {6, 4, 8, 6}, K5 `annulus_3d` {16, 4, 4},
  K6 `annulus_3d_interface` {16, 4, 4, ny_right 8, nz_right 4}, K7 `cylinder_ogrid` {24, 8}. Each as a generator case and as the same case on the built file. Hashed: the bits of ux, uy, uz, p, T where present, and the flux, before and after the fine iterations.
- **K8**: cavity 8 x 8 of side 1 on the file with `mesh.scale = 2`, against the generator of side 2. Lengths times 2 are exact in binary. **K9**: K1 with `mesh.transform` 30 degrees on both sides.
- **Files with crafted sections**: a 2 x 2 cavity mesh whose recipe and counts say 2000 x 2000 (nothing that large is built), one whose counts differ from its recipe, one without a recipe.

## Checks

T is `crates/rcfd-mcp/tests/refine_built_mesh_f1099.rs`. Kinds: d = unchanged default output, v = code verification. "Bit" is the tolerance table's row "Bit-identity of default output".

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| R1 | c1, c4 | M1 to M13 refined by the tool: the new file's mesh against the generator at 2 times the counts (`mesh_differences`, and the bits of face centres, areas, cell centres, volumes) | 0 differences, 13 of 13 | the acceptance (c4); Bit | 0 | 1 | v |
| R2 | c1 | the new file and its recipe against those `build_mesh` writes for the given parameters with doubled counts | equal bytes, 13 of 13 | the acceptance (c1); Bit | equal | 1 | v |
| R3 | c1 | the case text changes in its `mesh.file` value alone; `cells`, `cells_after` (4 or 8 times) equal the meshes; one `mesh_built` line and one edit line, both with the reason | as stated | the acceptance (c1); ADR 0737 P3 | as stated | 1 | v |
| R4 | c1 | refined again: `_x4`, equal to the generator at 4 times; a second case on the first mesh reuses the file | as stated, 0 bytes of the mesh changed | the acceptance (c1); Bit | as stated | 1 | v |
| R5 | c1 | refusals: a stale hash 1200; a taken name with other bytes 1004; a count over its maximum 1004; factor 3 -32602; a case whose `mesh` is an inline table, which `edit_case` cannot edit, 1003 | 5 of 5, 0 files changed | ADR 0737 P3; ADR 0988 D5 | 5 | 1 | v |
| C1 | c2, c5 | K1 to K7: file against generator | equal hashes, 7 of 7 | the acceptance (c5); Bit | equal | 1 | v |
| C2 | c2 | K8, K9 | equal hashes | the acceptance (c2); Bit | equal | 1 | v |
| C3 | c5 | `pipe_sweep`, `annulus_3d_sector` and `annulus_3d_stage`: both paths refuse at `initial.method`; a count the factor does not divide: both at `initial.coarse_factor` | as stated | `COARSENABLE`; c6 | as stated | 1 | v |
| E1 | c3 | M1 to M13: `estimate`, `cell_estimate` and `Plan::of(..).cells` on the file equal those of the generator case; `cell_estimate` equals the built cells | 13 of 13 | the acceptance (c3) | 13 | 1 | v |
| E2 | c3 | the crafted 2000 x 2000 file: 4 000 000 from both estimates; `mesh.preview` without `force` and `case_facts` with a limit refuse by it, the preview naming `cavity_2d` | as stated | the acceptance (c3); `ESTIMATE_LIMIT` | as stated | 1 | v |
| N1 | c6 | no recipe, differing counts, a Gmsh file, a region recipe over a built mesh, a built fan: refine gives 1009 and the coarse method its refusal, both texts written out in the test from B; no estimate, but for the count of the Gmsh file | 5 of 5 equal texts, 0 files changed | the acceptance (c6) | equal | 1 | d |
| N2 | c6 | a built file through `mesh.refine` and `rcfd_api::refine::count_refinement`: 1009 with today's text | equal text | D5; c6 | equal | 1 | d |
| N3 | c2 | K1 without the coarse method | hash differs from K1's | negative control of C1 | differs | 1 | v |
| D1 | c7 | `rcfd-api`: `baseline_hashes`, `case_hashes_w48u`, `w48v_case_hashes`, `case_facts_adr0737`, `init_methods`, `case_facts_estimate_files_adr0844`, `case_facts_estimate_cgrid_adr0846`, `native_mesh_f1087`, `planar_pair_tools_f1147`, `periodic_pairs_f1029`, `mesh_interfaces_f1030` | 0 failed, files unedited | the acceptance (c7); rule 3 | 0 | 1 | d |
| D2 | c6, c7 | `rcfd-mcp`: `case_facts_adr0737`, `build_mesh_f1088`, `build_mesh_2d_blocks_f1090`, `build_mesh_annulus_pipe_f1091`, `inspect_mesh_families_f1158`, `project_list_f270`, `tool_list_f275`; `rcfd-workspace`: `build_mesh_axial_fan_f1096`, `build_mesh_registry_f1098`, `build_mesh_solid_f1097`; `--lib` of `rcfd-io`, `rcfd-api`, `rcfd-workspace` | 0 failed, files unedited | rule 3; rule 7 | 0 | 1 | d |

**The registered run**: T once with `--nocapture`, then D1 and D2 once each, release profile, `CARGO_BUILD_JOBS=2`, few test threads, on the commit that holds code and test. It starts when the lead says the machine is free. Beside it, by rule 7:
`rustfmt --check` on the changed files, clippy of `rcfd-io`, `rcfd-api`, `rcfd-workspace` and `rcfd-mcp` with `-D warnings`, `git apply --check` of every `*.mutation.patch`, `docs_site`, the proposal check and `process_report.py --check`.
A compile error of T is mended before its run; that is not a run.

## Negative controls and mutations

N1 to N3 and R5 are the controls. Mutations, each on a scratch copy, run once against T:

| Id | Mutation | Caught by |
|---|---|---|
| MU1 (committed) | the coarse mesh of a built case skips the file path's steps | C2 (K8) |
| MU2 | the refined build doubles `nx` only | R1, R2 |
| MU3 | `of` does not compare the counts | N1 |
| MU4 | `Plan::of` reads the case, not the recipe | E1 |
| MU5 | the files stay when the edit is refused | R5 |

## Decision rule

**Done** if every row is met in its one run, every mutation is caught and question 1 is answered with (a); **partial** if only c5 for the pipe is open, or a row is missed with its cause known; **todo** otherwise. A difference in R1, C1 or C2 is a known miss with a
diagnosis, never a tolerance.

## Not covered

The fan, the solid and the registry families (no `count_keys`); a region recipe over a built mesh, whose steps would have to be applied again on the finer mesh; `mesh.refine` and `rcfd check --refine` (D5); factors other than 2; the Studio.

## Open questions for the maintainer

1. **The pipe's coarse pre-solve.** (a) The same refusal on both paths counts as the clause met (recommended: it is the reading that keeps every generator text). (b) A new item adds `pipe_sweep` to `COARSENABLE` for generator and built cases; one refusal text of a
   generator case becomes a result.
2. **Texts that are true but no longer whole** (existing goldens, not edited here): the description of `refine_case_mesh` says "1009 for a mesh file", and the schema doc of `initial.coarse_factor` says "the cell counts of the generator". (a) Both get the built mesh in
   the next batch of approved text edits (recommended); (b) they stay.

## Amendment 1 (2026-12-22, before any compilation and any run)

The kinds in the table of checks were abbreviated to letters the process report does not know. In full, with nothing else changed:

| Id | Kind |
|---|---|
| R1 | code verification |
| R2 | code verification |
| R3 | code verification |
| R4 | code verification |
| R5 | code verification |
| C1 | code verification |
| C2 | code verification |
| C3 | code verification |
| E1 | code verification |
| E2 | code verification |
| N3 | code verification |
| N1 | unchanged default output |
| N2 | unchanged default output |
| D1 | unchanged default output |
| D2 | unchanged default output |

## Addendum 1 (2026-12-22, before any compilation and any run): the lead's decisions

**On question 1, the lead decides; this is not an answer of the maintainer.** The same refusal on both paths does not meet the pipe clause of c5. F-1099 therefore stays partial whatever its run gives, and "Done" in the decision rule above can no longer be reached
by option (a). Option (b) becomes the item F-1285, the coarse pre-solve for `pipe_sweep` on the generator path and on a built pipe (ADR 1344).

**On question 2,** the two texts go to the maintainer with the next list. They are not edited here. The exact wording:

1. `crates/rcfd-mcp/src/project.rs`, the description of `refine_case_mesh`, and its copy in `crates/rcfd-mcp/tests/golden/tools_list_project_f270.json`. Now:

   > Refine x2 (ADR 0737): double every cell count of the case's generator mesh (mesh.nx, mesh.ny, mesh.nz and the second block's _right counts), written through edit_case's rule (only if the file still has base_hash, else error 1200; comments kept). Refused with the reason, nothing written: 1009 for a mesh file; 1004 for a generator counted by other settings (axial_fan_sector) and a count over its maximum. Returns the edits, cells before and after, the runner's memory estimate after, and edit_case's result.

   Proposed:

   > Refine x2 (ADR 0737): double every cell count of the case's generator mesh (mesh.nx, mesh.ny, mesh.nz and the second block's _right counts), written through edit_case's rule (only if the file still has base_hash, else error 1200; comments kept). For a case on a mesh build_mesh wrote (ADR 1343), build the mesh again from its recipe with every count doubled, as meshes/<name>_x2.rcfdmesh with its recipe, and set mesh.file to it. Refused with the reason, nothing written: 1009 for any other mesh file; 1004 for a generator counted by other settings (axial_fan_sector) and a count over its maximum. Returns the edits (for a built mesh also counts and mesh), cells before and after, the runner's memory estimate after, and edit_case's result.

2. `crates/rcfd-api/src/schema.rs`, the doc of `initial.coarse_factor`. Now:

   > method = coarse: the cell counts of the generator are divided by this factor for the pre-solve

   Proposed:

   > method = coarse: the cell counts of the generator, or of the recipe of a built mesh file, are divided by this factor for the pre-solve

## Amendment 2 (2026-12-22, before any compilation and any run): the pipe leaves row C3

The lead decided this; it is not an answer of the maintainer. The pipe clause of c5 is left to F-1285 (addendum 1), so the `pipe_sweep` row is taken out of C3. The test file is unmerged and has never been compiled or run. Row C3 now reads:

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| C3 | c5 | `annulus_3d_sector` and `annulus_3d_stage`: both paths refuse at `initial.method`; the cavity with a count the factor does not divide: both at `initial.coarse_factor` | as stated | `COARSENABLE`; c6 | as stated | 1 | code verification |

F-1099 then has no check of the coarse method on a pipe; the refusal of the 5, 3, 4 pipe at `initial.coarse_factor` is in row A4 of ADR 1344. The test is changed in the next commit. From F-1099's first run on, it counts as an existing test.

## Amendment 3 (2026-12-22, after the registered run on dbe29cd98, before the corrected runs): two defective set-ups

The registered run was made once: T 10 of 11, D1 0 failed, D2 one failed. Both failures are kept; the full results go in the addendum. No limit and no library code changes. By rule 2:

- **R5, the test.** The call with factor 3 was refused with -32602 and no file changed, which is the registered limit. The test also asked for the words "only 2" in the message, which row R5 does not register and which was a wrong guess: the argument check of the server refuses the value
  before the tool sees it, with `'factor' must be one of [Number(2)]`. The other four refusals passed. Corrected test: `r5_corrected_refusals_write_nothing`, the same five calls with the same codes, and `'factor' must be one of` as the expected words of that one. The old
  test keeps its body and its expectation and becomes an ignored record.
- **D2, the build.** `c2_dry_run_writes_nothing_and_its_set_is_the_runs` of `crates/rcfd-mcp/tests/case_facts_adr0737.rs` stopped in its first lines, before any call: it needs `rcfd` and `rcfd-runner` beside `rcfd-mcp`, and the run did not build them. Corrected:
  `cargo build --release -p rcfd-cli -p rcfd-runner` first, then that test file once. Its limit stays 0 failed, file unedited.

The corrected runs are the whole of T once (the ignored record stays out) and `case_facts_adr0737` once. The mutations run against the corrected T; MU5 is to be caught by the corrected R5.

## Addendum 2 (2026-12-22): results

Registered run on dbe29cd98 (once); corrected runs of amendment 3 on 8b355d5e0; release, `CARGO_BUILD_JOBS=2`, two test threads. The library code is that of c3031d483 throughout: it compiled at the first try without warnings and was not changed after.

| Id | Limit | Measured | Met |
|---|---|---|---|
| R1 | 0 differences, 13 of 13 | 0 differences and 0 geometry values, 13 of 13 | yes |
| R2 | equal bytes, 13 of 13 | file and recipe equal, 13 of 13 | yes |
| R3 | as stated | the `mesh.file` value alone changed; 30 to 120 and 256 to 2048 cells; one mesh line and one edit line | yes |
| R4 | as stated | `_x4` equal to the generator at 4 times; the second case reused the file, 0 bytes changed | yes |
| R5 | 5 of 5, 0 files changed | registered run: the five codes and 0 files as registered, but the test failed on words it wrongly asked for; corrected test: 5 of 5 | yes, by the corrected test |
| C1 | equal hashes, 7 of 7 | 7 of 7, at the start and after 5 iterations | yes |
| C2 | equal hashes | K8 and K9 equal | yes |
| C3 (amendment 2) | as stated | 3 of 3 at the same key on both paths | yes |
| E1 | 13 of 13 | 13 of 13 | yes |
| E2 | as stated | 4 000 000 from both estimates; preview and facts refuse by it | yes |
| N1 | 5 of 5 equal texts, 0 files changed | 5 of 5, 0 files | yes |
| N2 | equal text | equal, library and service | yes |
| N3 | hash differs | both hashes differ | yes |
| D1 | 0 failed, files unedited | 11 files, 0 failed (`baseline_hashes` 3 passed) | yes |
| D2 | 0 failed, files unedited | registered run: one failed for want of `rcfd` and `rcfd-runner` beside `rcfd-mcp`; with them built, `case_facts_adr0737` 3 of 3; everything else 0 failed in the registered run | yes, by the corrected run |

**Mutations**, on a scratch copy of 8b355d5e0, against the corrected T; each failed only the tests named: MU1 by C2 (K8); MU2 by R1, R2 and R4; MU3 by N1 (the file with differing counts); MU4 by E1 (4 of 13); MU5 by the corrected R5 (the inline table). 5 of 5 caught.

**Clippy** of `rcfd-io`, `rcfd-api`, `rcfd-workspace` and `rcfd-mcp`, all targets, `-D warnings`: clean. `cargo fmt -p <crate> --check`: clean for `rcfd-io`, `rcfd-workspace` and `rcfd-mcp`; for `rcfd-api` its command line is too long for Windows, so `rustfmt --check` was run on the crate's root and the changed files: clean. `docs_site`: 2 of 2 passed, with this addendum in the page.

**Deviations**: the two of amendment 3. No timing limit was registered and none was missed.

**Not run**: the coarse method on a pipe, F-1285's by the lead's decision; the hosted full gate.

Actual size: partial; 0 further registrations (F-1285 is an item of its own); 0 heavy runs; 1 question for the maintainer (the two texts of addendum 1); the bytes read were not measured.

**Decision by the rule: partial.** Every row is met and every mutation caught, but the pipe clause of c5 is open and left to F-1285 (addendum 1).

### For the lead: roadmap entries

Proposed status: partial.

> ADR 1343, 2026-12-22, partial: for a case on a mesh that build_mesh wrote, refine_case_mesh builds the mesh again from its recipe at twice the counts (equal to the generator's mesh bit for bit on 13 of 13 set-ups) and edits mesh.file, initial.method = coarse gives the generator path's bits on 7 of 7 cases, and the plan and preview estimates read the recipe (13 of 13); mesh files without a recipe keep today's texts, defaults keep their bits, 5 of 5 mutations caught; the coarse method on a pipe is left to F-1285.

> Gap: The coarse pre-solve of a built pipe has no generator bits to equal, because the generator path refuses initial.method = coarse for pipe_sweep; F-1285 adds it on both paths. The description of refine_case_mesh and the schema doc of initial.coarse_factor do not yet name built meshes; their wording is in ADR 1343, addendum 1, for the maintainer.

> Follow-up F-1285 (number given by the lead): The coarse pre-solve (initial.method = coarse) for pipe_sweep, on the generator path and on a built pipe. Deps: F-1099. Acceptance: Every limit not stated here is registered in the ADR before the run. initial.method = "coarse" with pipe_sweep divides mesh.nx, mesh.ny and mesh.nz by initial.coarse_factor, as for the other families, and starts the run from the interpolated solution on that mesh; a count that the factor does not divide into at least 2 is refused at initial.coarse_factor. On a periodic and an open pipe, a mesh built by build_mesh gives the generator path's bits at the start and after iterations. Every other case keeps its bits and its texts; baseline_hashes.rs and the case hash tables pass unedited.

## Note (2026-12-23): the approved edit is in

Approved by the maintainer's answer of 2026-12-23, item 15, and applied in 9727b03b9: the description of `refine_case_mesh` and its golden, as in addendum 1. The answer names no other text, so the doc of `initial.coarse_factor` in `schema.rs` is not changed. The pipe clause of c5 is met by F-1285 (ADR 1344). Status: **partial** until the lead decides on it with that text.
