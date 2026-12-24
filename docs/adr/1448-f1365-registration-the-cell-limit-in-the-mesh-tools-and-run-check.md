# ADR 1448: F-1365 registration: the cell limit in the mesh tools and run.check

Status: **REGISTERED 2026-12-24, written before any code of F-1365 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief `docs/adr/briefs/f1365-cell-limit-remaining-routes.md` ([the brief](briefs/f1365-cell-limit-remaining-routes.md)), by [the rules](../process/agent-rules.md) (`docs/process/agent-rules.md`), version 7. Branch `f1365-cell-limit-remaining-routes` at 9cddc3546, on top of [ADR 1443](1443-f1362-registration-the-cell-limit-in-the-other-calls-that-build-a-mesh.md). Scratch folder `E:/projects/cfd/w49i-work/f1365-scratch`.

Size (agent): done; 0; 0; 1; 166296

## Acceptance

From `docs/roadmap/proposals/1443-F-1362.json`; the item is not in the roadmap of this commit.

- **a1** `mesh.partition`, `mesh.inflate`, `mesh.refine` and `run.check`, and the project tools `check_case_mesh`, `preview_mesh`, `build_mesh` and `edit_case`, refuse a mesh above `max_cells` by its count before it is built, with both numbers in the message, or the ADR records why one must build.
- **a2** Every reply at or below the limit is equal byte for byte.
- **a3** No check builds a mesh of more than 10,000 cells.

## What was read

- `mesh.partition`, `mesh.inflate` and `run.check` have no limit. `mesh.refine` builds the case's own mesh, only to count it, and compares after that; it never builds the refined mesh and says in `over_limit` when that would be above the limit ([ADR 0737](0737-f837-proposal-case-facts-and-a-dry-run-start-a-mesh-refine-and-saving-a-case-outside-a-project.md)).
- The project tools work on a `Workspace`, which has no limit and does not know the server's. `rcfd-mcp --max-cells` therefore does not reach them. The CLI opens the same type and has no limit either.
- `edit_case` builds a mesh only when a `mesh.*` setting changes, to check it before the file is written.
- `build_mesh` makes four kinds of mesh: a generator of the case (`build_family`), the fan sector, a recipe of the benchmark registry, and a solid mesh of finite elements. With `verify` it builds from the recorded recipe.

## Design

**D1. Which count.** Each route compares the count of the mesh it is about to build, by `mesh_cells` of ADR 1443 where that is a case's mesh.

- `mesh.partition`: the case's mesh, after the call's overrides.
- `mesh.inflate`: two meshes are built. The case's mesh is judged before it is built. The result's count is the sum of that mesh's cells and layers x faces of the patch; the faces are not known before the first mesh, so the result is judged after the first build and before the second.
- `mesh.refine`: the case's own mesh, the only one built, now before the build and with today's words (`the mesh has N cells, more than the limit L`). The result is not built, so a result above the limit stays an answer with `over_limit`: Studio shows it to the user, and a refusal would take that away.
- `edit_case`: the mesh of the edited case. `refine_case_mesh` ends in `edit_case` and gets the limit for the case's own mesh and for the refined one.
- `build_mesh`: the mesh of the family with the call's parameters, or with the recorded ones for `verify`.

**D2. The replies.** 1004 and `mesh has N cells, limit is L`; the project tools put the case file or `build_mesh` in front. `run.check` answers 1004 too, not an event: the event carries the exit code of `rcfd run --check-only`, which has no limit. Where the settings alone are faulty, `run.check` builds nothing and answers as today.

**D3. The project's limit.** `Workspace` gets a limit, none by default. `McpServer::with_project` sets it to the service's `max_cells` (2,000,000 unless `--max-cells` is given). No tool gets an argument, and the tool lists do not change. The CLI stays without a limit.

**D4. Confinement first.** The count reads a mesh file, so the project tools ask for it only after the file is known to lie in the project.

**D5. Consequence.** `edit_case` in a server can no longer write a mesh setting whose mesh is above `max_cells`, even for a case meant for the runner; `--max-cells` raises the limit. It cannot write without the check, since the check is what it promises (ADR 0187 M7).

**D6. Without a limit by design.** The solid families of `build_mesh` (`box`, `fan_blade`) make finite elements. `max_cells` is a limit of finite-volume cells; no solid tool has one, and no count of elements is made before a build. They stay as they are.

**D7. Without a count** (excluded zones, recipe, CGNS, Exodus, CalculiX files) the routes build and answer as today.

**D8.** `git apply --check` for every `*.mutation.patch` before the hand-back; a change that breaks one is moved.

## Checks

No check asks for a mesh of more than 400 cells to be built. The canary is a case or a set of parameters just above a small limit with a fault that only the build finds; a reply that names the limit shows that the build was not entered. Seen in the program of 9cddc3546: `cavity_2d` with `mesh.wall_layers = 3`; for `build_mesh`, `box_2d` with `wall_layers = 3` alone, a registry family with a negative length, and the fan with `tip_chord = 5`.

Tests: `crates/rcfd-api/tests/cell_limit_mesh_tools_f1365.rs` (S1, S2, S3), `crates/rcfd-mcp/tests/cell_limit_mesh_tools_f1365.rs` (P1, P2, P3). E1 is a script in the scratch folder. Release profile.

| Row | Claim | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| S1 | a1 | `mesh.partition`, `mesh.inflate`, `mesh.refine`, `run.check` on the canary of 110 cells, `max_cells = 100` | 4 of 4: 1004 with 110 and 100 | acceptance a1 | as stated | 1 | code verification |
| S2 | a1 | `mesh.inflate` of a 9 x 10 cavity, patch `lid`, 1 and 2 layers, `max_cells = 99` | 99 cells answered; 1004 with 108 | acceptance a1, D1 | as stated | 1 | code verification |
| S3 | a2 | `mesh.refine` of 10 x 10 cells at 100; `run.check` of the canary with a fault of a setting | an answer with `over_limit` 100; today's event with that fault | acceptance a2, D1, D2 | as stated | 1 | code verification |
| P1 | a1 | `check_case_mesh`, `preview_mesh`, `edit_case` with the canary, and `refine_case_mesh` of 10 x 10 cells, `--max-cells 100` | 4 of 4: 1004 with both numbers; the case files unchanged | acceptance a1 | as stated | 1 | code verification |
| P2 | a1 | `build_mesh` on the canaries of a generator, the fan and the four registry families; `verify` of a file of 110 cells in a server with limit 100 | 7 of 7: 1004 with both numbers; no new file | acceptance a1 | as stated | 1 | code verification |
| P3 | a1, a2 | The registry families built at a limit equal to the cells of the built mesh, and at one less | built; refused with that count | acceptance a1, a2 | 4 of 4 | 1 | code verification |
| E1 | a2 | The replies of `rcfd serve` and `rcfd-mcp --project` built at 9cddc3546 and at the tip for the eight routes at 90 and 100 cells with limit 100 (the service of `rcfd serve`: its default), faulty calls among them, and the case and mesh files | equal bytes but for time stamps, process ids and folder names | acceptance a2 | equal | 1 | unchanged default output |

Also run: the files left out after the last change of F-1362 (`case_facts_estimate_cgrid_adr0846`, the design files of `rcfd-api`, the `rcfd-mcp` files of that item), the `--lib` tests of `rcfd-api`, `rcfd-workspace` and `rcfd-mcp`, and the tests that call the eight routes; `docs_site`; clippy and fmt. The tests `e2_` and `e5_` of `case_facts_estimate_adr0812` build 2,250,000 cells and are not run.

## Mutations

- **M1** The question taken out of `mesh.partition`: S1 fails. **M2** Out of `mesh.inflate` before the first build: S1 fails. **M3** Out of `mesh.inflate` before the second: S2 fails. **M4** Out of `mesh.refine` before the build: S1 fails. **M5** Out of `run.check`: S1 fails.
- **M6** Out of the project's case meshes: P1 fails. **M7** Out of `build_mesh`: P2 fails. **M8** Out of `verify`: P2 fails. **M9** The server does not give its limit to the project: P1 fails.
- **M10** The cells of `registry_backward_step` counted with the block below the inlet: P3 fails.

M6 is committed as the patch of the `rcfd-mcp` test, M1 as that of the `rcfd-api` test.

## Decision rule

Done when every row is met, every mutation is caught and no existing test changes. Partial when a row misses.

## Not covered

`mesh.preview` has its own limit before the build and, with `force`, compares after it. The views of the project (`show_view`, `inspect_mesh`, `define_region`), `case_facts` and `validate_case` of the project, the dry run of `start_run`, and the solid tools keep today's behaviour. So does `today_says`, which builds a default mesh to explain an unknown parameter.

## Amendment 1 (2026-12-24, before the corrected run of E1)

The first run of E1 gave 80 of 80 replies of `rcfd serve`, 48 of 49 of `rcfd-mcp` and 23 of 23 files equal. The one that differs is `build_mesh` of the fan with `r_tip = 0.001`: its default counts make 138,192 cells, so in a server with limit 100 it is not a call at or below the limit, and the tip names the limit where the base names the fault (as D1 and P2 say). The script is at fault, not the row. That call is now made in a server without `--max-cells`, where 138,192 is below the limit of 2,000,000; the fault stops it before a mesh is built. The limit of the row stays.

## Addendum 1: results (2026-12-24)

Release profile, Windows, 2 build jobs and 2 test threads.

| Row | Limit | Measured | Met |
|---|---|---|---|
| S1 | 4 of 4: 1004 with 110 and 100 | 4 of 4, the canary's own fault not named | yes |
| S2 | 99 cells answered; 1004 with 108 | as stated | yes |
| S3 | an answer with `over_limit` 100; today's event with the fault | as stated, 400 cells after the refinement | yes |
| P1 | 4 of 4: 1004 with both numbers; the case files unchanged | 4 of 4, no file changed | yes |
| P2 | 7 of 7: 1004 with both numbers; no new file | 7 of 7, no new file | yes |
| P3 | 4 of 4 | 4 of 4: 36, 12, 24 and 35 cells | yes |
| E1 | equal bytes but for time stamps, process ids and folder names | 80 of 80 replies of `rcfd serve`, 52 of 52 of `rcfd-mcp --project` and 23 of 23 files equal, nothing taken out; 54 and 16 of the replies hold an error | yes, in the run after amendment 1 |

Mutations: 10 of 10 caught: M1, M2, M4 and M5 by S1, M3 by S2, M6 and M9 by P1, M7 and M8 by P2, M10 by P3. M1 and M6 are committed. Their files held the whole uncommitted change at first, which was seen by `git apply --check` and corrected with amendment 1.

**a3.** No check of this ADR built a mesh of 200 cells or more; the largest are inflated ones of E1. P2 and E1 name the fan with its default counts (138,192 cells) and a fault that stops the generator before a mesh; it was built in none of them, nor in M7.

Tests, none failed, no existing one changed (the new ones counted): `rcfd-api` 263 (`--lib`, the files left out after F-1362, namely `case_facts_estimate_cgrid_adr0846` and the design files, and those of the routes), `rcfd-workspace` 144 (its whole suite), `rcfd-mcp` 273 (`--lib` and 45 files, all of F-1362's first run among them), `rcfd-cli` 5 (`docs_site`, `serve_cancel_f1281`, `serve_relative_root_f1306`). `e2_` and `e5_` of `case_facts_estimate_adr0812` were left out by name. Clippy with `-D warnings` on `rcfd-api`, `rcfd-mcp` and `rcfd-workspace` and `rustfmt --check` on the changed files pass. All mutation patches of the repository apply.

Not shown: E1 covers cavities, boxes and the families it names; for other meshes below the limit the equality rests on the code, which only reads. The refusal of `refine_case_mesh` on a built mesh file (its own mesh or the refined one) has no test of its own. A mesh file is read once more by the project's case tools; the time was not measured. Not run: the whole suites of `rcfd-api`, `rcfd-mcp` and `rcfd-cli`, any run on Linux.

Size (agent), actual: done; 0; 0; 1; about 200000 (one amendment)

### Open questions for the maintainer

1. Should `edit_case` refuse a mesh setting above `max_cells`, as built (D5)? (a) Yes: a case for the runner above 2,000,000 cells needs a server with a higher `--max-cells`, or an edit of the file by hand. (b) No: write it and say that the mesh was not checked. Recommendation: (a), since the tool promises a checked mesh.
2. Should the solid families of `build_mesh` have a limit of elements? (a) No, as built (D6). (b) Yes, as an item of its own, with a count of elements before the build and a limit for the solid tools too. Recommendation: (a) until a large solid mesh is a problem.

### For the lead: roadmap entries

> Status: done.

> ADR 1448, 2026-12-24, done: mesh.partition, mesh.inflate, mesh.refine and run.check, and the project tools check_case_mesh, preview_mesh, edit_case, refine_case_mesh and build_mesh (also verify), refuse a mesh over max_cells by its count before it is built, with both numbers in the message; the project tools now have the server's --max-cells. mesh.inflate also judges its result before building it; mesh.refine builds no refined mesh and still answers with over_limit. 132 replies and 23 files at or below the limit equal those of before in every byte. The solid families of build_mesh have no cell limit by design, and a mesh whose cells cannot be counted first is built as before.
