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
