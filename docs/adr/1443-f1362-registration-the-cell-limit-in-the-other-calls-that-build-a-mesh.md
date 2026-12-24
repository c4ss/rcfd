# ADR 1443: F-1362 registration: the cell limit in the other calls that build a mesh

Status: **REGISTERED 2026-12-23, written before any code of F-1362 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief `docs/adr/briefs/f1362-cell-limit-other-routes.md` ([the brief](briefs/f1362-cell-limit-other-routes.md)), by [the rules](../process/agent-rules.md) (`docs/process/agent-rules.md`), version 7. Branch `f1362-cell-limit-other-routes` at 6d8689c6a, on top of [ADR 1439](1439-f1359-registration-the-cell-limit-is-judged-before-the-mesh-is-built.md). Scratch folder `E:/projects/cfd/w49i-work/f1362-scratch`.

Size (agent): done; 0; 0; 1; 169179

## Acceptance

From `docs/roadmap/proposals/1439-F-1359.json`; the item is not in the roadmap of this commit.

- **a1** `settings.validate`, `mesh.check` and `design_create_variant` refuse a case whose count is above `max_cells` before a mesh is built, each with a message that names both numbers, or the ADR records why one must build.
- **a2** `case.facts` no longer refuses a case with excluded zones whose run is at or below `max_cells`.
- **a3** Every reply for a case at or below the limit is equal byte for byte.
- **a4** No check builds a mesh of more than 10,000 cells.

## What was read

- `settings.validate` (`service.rs`) gives the semantic errors and then those of `Simulation::new`, as `{ok, diagnostics}`; it has no limit. Above `max_cells` it says `ok: true` for a case that `run.initialize` refuses.
- `mesh.check` reports on the mesh of `build_mesh`; it has no limit. The MCP tool `check_mesh` and the workflow task of that name call it. Its mesh is not always the run's: with the planar pair of `[mesh.sliding]` it is the plain `box_2d` (`nx` x `ny`), while `cell_estimate` counts slider and stator; with `[mesh.overset]` it is the background alone.
- `design.create_variant` builds a mesh only for a study with a build parameter ([ADR 1371](1371-f1292-registration-the-design-loop-varies-a-build-parameter.md)): `CaseEvaluator::mesh_ready`. Any other variant is only written as a file.
- `case.facts` (`facts.rs`) refuses by `cell_estimate`, which counts the cells of excluded zones; after the build it compares the right count.

## Design

**D1. The count of the checked mesh.** `mesh_preview::mesh_cells(case)` gives the cells of `build_mesh(case)`: `None` with excluded zones, `nx * ny` for the planar pair, else `cell_estimate`.

**D2. `mesh.check`** answers 1004, `mesh has N cells, limit is L`, by D1 before the build.

**D3. `settings.validate`** keeps its form: above the limit by `run_cells` it does not build and gives `ok: false` with the semantic errors and then `{path: "mesh", message: "mesh has N cells, limit is L"}`. The faults that only the build finds are not listed then.

**D4. `design.create_variant`** answers 1004 with the message when the candidate's mesh would be above `max_cells` by its recipe; no mesh and no case file is written. A variant that builds no mesh is written as today at any count: writing a case file takes no memory, and the file may be meant for a runner or another machine, which `max_cells` does not bound. The limit is `max_cells` also in a project whose studies run on the runner, since the acceptance names it and the server process builds; it is raised with `--max-cells`.

**D5. `case.facts`** does not ask the estimate for a case with excluded zones. The check after the build stays. `cell_estimate` itself is not changed.

**D6. Without a count** (excluded zones, recipe, CGNS, Exodus, CalculiX files) the first three build and answer as today.

**D7. Patches of other items.** Before the hand-back, `git apply --check` is run for every `*.mutation.patch` of the repository, and a change that breaks one is moved.

## Checks

No check asks for more than 352 cells. The canary is that of ADR 1439: `cavity_2d`, 11 x 10 cells, `mesh.wall_layers = 3`, `max_cells = 100`; an answer that names the limit and not `mesh.wall_layers` shows that the build was not entered.

Tests: `crates/rcfd-api/tests/cell_limit_other_routes_f1362.rs` (V1, C1, C2, F1), `crates/rcfd-mcp/tests/cell_limit_other_routes_f1362.rs` (D1). E1 is a script in the scratch folder. Release profile.

| Row | Claim | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| V1 | a1 | `settings.validate` on the canary, and on the canary with a semantic fault | `ok: false`; the one diagnostic of D3; with the fault, that fault and then D3's | acceptance a1, D3 | as stated | 1 | code verification |
| C1 | a1 | `mesh.check` on the canary | 1004, `mesh has 110 cells, limit is 100` | acceptance a1 | as stated | 1 | code verification |
| C2 | a1, a3 | `mesh.check` on the planar pair 20 x 16: stator 24 (run 352 cells) with limit 320, stator 16 (run 288) with limit 319 | the first gives the report, the second 1004 with 320 | acceptance a1, a3 | as stated | 1 | code verification |
| F1 | a2 | `case.facts` on a file of 7 cells with 1 excluded | limit 6 gives facts with 6 cells, limit 5 gives 1004 with 6 | acceptance a2 | as stated | 1 | code verification |
| D1 | a1, a3 | `design_create_variant` with a build parameter at 11 x 10 and 10 x 10 cells, and of the generator case at 11 x 10, `--max-cells 100` | 1004 with the message and no new file; written with its mesh; written | acceptance a1, D4 | as stated | 1 | code verification |
| E1 | a3 | The replies of `rcfd-mcp` and `rcfd serve` built before F-1362 (e261c0bc3) and at the tip for the four calls at 90 and 100 cells, faulty cases among them | equal bytes | acceptance a3 | equal | 1 | unchanged default output |

Also run: the `--lib` tests of `rcfd-api` and `rcfd-mcp`, the tests of ADR 1439, of the estimate, the exclusion, the design loop and the tools that call `mesh.check`; `docs_site`; clippy and fmt.

## Mutations

- **M1** The question before the build taken out of `mesh.check`: C1 fails. Committed as the patch of the `rcfd-api` test.
- **M2** The same in `settings.validate`: V1 fails.
- **M3** `mesh.check` asks `cell_estimate`: C2 fails.
- **M4** The guard of D5 taken out: F1 fails.
- **M5** The question taken out of `design.create_variant`: D1 fails.

## Decision rule

Done when every row is met, every mutation is caught and no existing test changes. Partial when a row misses.

## Not covered

`mesh.partition`, `mesh.inflate`, `mesh.refine` and `run.check` build without a limit before the build; so do the project tools (`check_case_mesh`, `preview_mesh`, `build_mesh`, `edit_case`). A mesh without a count is still built.

## Addendum 1: results (2026-12-24)

Release profile, Windows, 2 build jobs and 2 test threads.

| Row | Limit | Measured | Met |
|---|---|---|---|
| V1 | the diagnostic of D3, after a semantic fault if there is one | as stated, nothing of the canary's own fault | yes |
| C1 | 1004, `mesh has 110 cells, limit is 100` | as stated | yes |
| C2 | the report at 320; 1004 with 320 at 319 | as stated, for runs of 352 and 288 cells | yes |
| F1 | 6 cells at limit 6; 1004 with 6 at limit 5 | as stated | yes |
| D1 | 1004 and no new file; written with its mesh; written | as stated | yes |
| E1 | equal bytes | 48 of 48 replies of `rcfd serve`, 14 of 14 of `rcfd-mcp` and 5 of 5 case files equal; 12 and 2 of the replies are errors | yes |

Mutations: 5 of 5 caught, M1 by C1, M2 by V1, M3 by C2, M4 by F1, M5 by D1. M1 is committed as `cell_limit_other_routes_f1362.mutation.patch`.

**D7 found a fault of the first version.** The guard of D5 was first written around the question in `case_facts`, which broke `case_facts_estimate_adr0812.mutation.patch` and `case_facts_estimate_files_adr0844.mutation.patch`. It now stands before the semantic errors and leaves their lines as they were. All 538 patches of the repository apply, and the planted faults of these two are still caught (`e4_`, `n1_`). F1 and E1 above are from the final code, and so is M4.

**a4.** The rows and mutations of this ADR ask for at most 352 cells. The existing tests run beside them do not keep to 10,000: `case_facts_estimate_adr0812` builds 1500 x 1500 cells in `e2_` and `e5_`, which was not noticed before the first run. They passed, on the first version of the guard, and were left out of the run on the final code. `cancel_f1281` has a case of 96,000 cells.

Existing tests, none changed. First version: `rcfd-api` 284 passed, `rcfd-mcp` 73 passed, none failed (the new tests counted). Final code: `rcfd-api` `--lib`, the `case.facts` files (without `e2_` and `e5_`), `mesh_quality` and the tests of ADR 1439 and of this one 208 passed; five more `rcfd-mcp` files and D1 29 passed; none failed. `docs_site` passed before the last lines of documentation, and again after them. Clippy with `-D warnings` on `rcfd-api`, `rcfd-mcp` and `rcfd-workspace` and `rustfmt --check` on the changed files pass.

E1 covers `cavity_2d` and `box_2d` at 90 and 100 cells; for other cases below the limit the equality rests on the code: the question only reads. A mesh file is read once more by `mesh.check` and `settings.validate`; that time was not measured.

Not run: the whole suites of the crates, `case_facts_estimate_cgrid_adr0846`, the design files and the other `rcfd-mcp` files of the first run again on the final code (between the two only `facts.rs` changed), any run on Linux.

Size (agent), actual: done; 0; 0; 1; about 200000

### Open questions for the maintainer

1. Should `design_create_variant` also refuse a variant over `max_cells` that builds no mesh? (a) No, as built: only a case file is written, which may be meant for a runner. (b) Yes: such a file could not be written with the tool any more. Recommendation: (a).

### For the lead: roadmap entries

> Status: done.

> ADR 1443, 2026-12-24, done: settings.validate, mesh.check and, for a study with a build parameter, design_create_variant refuse a case over max_cells by its count before a mesh is built, with both numbers in the message; case.facts accepts a case with excluded zones whose run is at or below the limit; 62 replies and 5 files at or below the limit equal those of before in every byte. A variant that builds no mesh is still written at any size. Where the cells cannot be counted first (excluded zones, recipe, CGNS, Exodus and CalculiX files) the first three build as before.

> Follow-up: The mesh tools and run.check have the cell limit before they build. Deps: F-1362. Acceptance: mesh.partition, mesh.inflate, mesh.refine and run.check, and the project tools check_case_mesh, preview_mesh, build_mesh and edit_case, refuse a mesh above max_cells by its count before it is built, with both numbers in the message, or the ADR records why one must build; every reply at or below the limit is equal byte for byte; no check builds a mesh of more than 10,000 cells.
