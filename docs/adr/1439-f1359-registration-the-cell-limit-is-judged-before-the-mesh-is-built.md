# ADR 1439: F-1359 registration: the cell limit is judged before the mesh is built

Status: **REGISTERED 2026-12-23, written before any code of F-1359 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief `docs/adr/briefs/f1359-cell-limit-before-build.md` ([the brief](briefs/f1359-cell-limit-before-build.md)), by [the rules](../process/agent-rules.md) (`docs/process/agent-rules.md`), version 7. Branch `f1359-cell-limit-before-build` at b69b25816. Scratch folder `E:/projects/cfd/w49i-work/f1359-scratch`.

Size (agent): done; 0; 0; 1; 180574

## Acceptance

F-1359 is not yet in the roadmap of this commit. The lead gave it with this text (from the addendum of ADR 1428, which is not on this base):

- **a1** In the server process `design_run_study`, `design_evaluate`, `design_run_operating_map` and `session.initialize` refuse a case whose estimate (`mesh_preview::cell_estimate`) is above `max_cells` before a mesh is built, with the message and the record they give today.
- **a2** A case of 5000 x 5000 cells on `cavity_2d`, set by a condition and by a parameter, ends with a peak memory below a registered bound.
- **a3** Where there is no estimate, the check after the build stays.
- **a4** A study on the project's runner has a limit too, or the ADR records the maintainer's decision against it.
- **a5** Every case below the limit gives equal bytes.

## What was read

- `design/case_eval.rs` `run_case_inner`: semantic errors, then `Simulation::new`, then the limit on `sim.geom.n_cells()`. The three design tools go through it in the server process. `service.rs` `initialize`: `Simulation::new`, then the limit (error 1004). Both say `mesh has N cells, limit is L`.
- `facts.rs` `case_facts` compares `cell_estimate` first ([ADR 0812](0812-f823-registration-case-facts-refuses-by-the-counts-estimate.md), [ADR 0844](0844-f989-registration-case-facts-estimate-for-mesh-files.md)). The estimate is that of `build_mesh`, not of `Simulation::new`. They differ in two places. With `[mesh.exclude]` the run has fewer cells than the file or generator, so the estimate could refuse a case below the limit. With `[mesh.overset]` the run has the cells of the component mesh as well (`n_theta` times `n_r`, an O-grid), so the message would name too few.
- `design/meshes.rs` ([ADR 1371](1371-f1292-registration-the-design-loop-varies-a-build-parameter.md)): the mesh of a candidate with a build parameter is built and written by the server process before any case is run, with no limit.
- [ADR 0189](0189-adr-0173-amendment-5-f274-registration-design-study-evaluations-on-the-runner.md) S5: `max_cells` does not bound a run on the runner. The maintainer's answers of 2026-11-06 do not speak of it, so there is no decision of the maintainer against a limit there.

## Design

**D1. One estimate of the run.** `mesh_preview::run_cells(case) -> Option<u64>` gives the cells of `Simulation::new(case)`: `None` with `[cosim]` (never run) or with excluded zones; with `[mesh.overset]` the background plus `n_theta * n_r`; else `cell_estimate`. `mesh_preview::over_limit(case, max_cells)` gives the message when that is above the limit. `cell_estimate` and `case.facts` are not changed.

**D2. Before the build.** `run_case_inner` asks it after the semantic errors and before `Simulation::new`; `initialize` asks it after the check of the paths. The answer has the code, state and message of the check after the build, which stays for every case (a3).

**D3. Order of faults.** A case above the limit that also has a fault only the build finds (an option its generator does not use) now ends with the limit, not with that fault. This cannot be otherwise: to find the fault is to build. `case.facts` does the same since ADR 0812.

**D4. Candidates with a build parameter.** `CandidateMeshes` judges the recipe's own counts with the candidate's values before it builds. Above the limit no mesh file is written; every condition fails with the same message. The record's `mesh` keeps `file` and `recipe` and gets `cells`; `content_hash` and `bytes` are absent, since there is no file. This differs from today, where the file was built first. An operating map of such a candidate has every point failed with that message, as today. `design_create_variant` keeps building without a limit: it is not in the acceptance and gives no such message today.

**D5. The runner (a4).** `ServiceConfig::runner_max_cells: Option<usize>`, set by `rcfd-mcp --runner-max-cells N`. When set, a condition of a study or a point of a map above it fails with the same message before a run is submitted, and D4 uses it for the candidates' meshes. When not set, nothing changes: a study of more than 2,000,000 cells on the runner works today, and `max_cells` applied there would stop it. There is no check after the build, which another process makes. Taken on the maintainer's standing instruction of 2026-11-11 (take the recommendation). Whether a limit should apply by default is put to the maintainer.

**D6. Cost.** For a mesh file the header or element list is read once more, as a stream.

## Checks

Safety: no check builds a mesh of more than 10,000 cells. The **canary** is `cavity_2d` with 11 x 10 cells, `mesh.wall_layers = 3` and `max_cells = 100`: the case is type-valid, and `Simulation::new` refuses it by name (`check_mesh_options`) before it makes a mesh. The limit's message on the canary therefore proves that the estimate answered and that `Simulation::new` was not entered. S3 makes its 5000 x 5000 calls only after the canary has passed through every route in the same process, so on broken code they are not made.

Tests: `crates/rcfd-api/tests/cell_limit_before_build_f1359.rs` (S1, S3, S4, S5), `crates/rcfd-mcp/tests/cell_limit_before_build_f1359.rs` (R1, R2, B1). E1 is a script in the scratch folder that sends the same requests to `rcfd-mcp` built at b69b25816 and at the tip. Release profile.

| Row | Claim | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| S1 | a1 | The canary through six routes: `design.run_study` by a condition and by a parameter, `design.evaluate`, `design.run_map` by a point and by overrides, `session.initialize` | 6 of 6 give `mesh has 110 cells, limit is 100` (code 1004 for the session) | acceptance a1 | 6 | 1 | code verification |
| S3 | a2 | Peak working set of a process that makes the six calls with 5000 x 5000 cells and the default limit | below 300,000,000 bytes; 6 of 6 give `mesh has 25000000 cells, limit is 2000000` | acceptance a2; half of the 600,000,000 bytes that the cell centres alone take (25,000,000 x 3 x 8) | 3e7 | 10 | code verification |
| S4 | a1, a5 | `run_cells` equals `Simulation::new(case).geom.n_cells()` for small cases of every generator that has an estimate and runs, the planar and the annulus sliding pair, `[mesh.adapt]`, `[mesh.overset]` and a mesh file; `None` with excluded zones | equal in every case | acceptance a1 (the message of today) | equal | 1 | code verification |
| S5 | a3, a5 | A case with an excluded zone: whole mesh above the limit and run below it; then the run above it too | the first runs; the second gives today's message with the run's count | acceptance a3, a5 | as stated | 1 | code verification |
| E1 | a1, a5 | Replies and files of base and tip: a study over 9, 10 and 11 x 10 cells with `max_cells = 100`, an evaluation, a map and sessions, without project | equal bytes, but for time stamps and folder names | acceptance a1, a5 | equal | 1 | unchanged default output |
| R1 | a4, a5 | A study on the runner over 10 x 10 and 11 x 10 cells and a map, with `--max-cells 100` alone | all run | ADR 0189 S5 | all run | 1 | unchanged default output |
| R2 | a4 | The same with `--runner-max-cells 100` | 11 x 10 fails with the message and has no run; 10 x 10 runs with the result of R1 | acceptance a4 | as stated | 1 | code verification |
| B1 | a1 | A candidate whose build parameter gives 11 x 10 cells, on the runner with the limit 100 and in the server process | the message, no mesh file written, `cells` 110 in the record; the map of it has every point failed with the message | acceptance a1, D4 | as stated | 1 | code verification |

Also run: the `--lib` tests of `rcfd-api`, `rcfd-mcp` and `rcfd-workspace`; the existing tests of the design loop, the estimate and the exclusion; `docs_site`; clippy and fmt.

## Mutations

All on small cases, S3's big calls being guarded by the canary.

- **M1** The question before the build taken out of `run_case_inner`: S1 fails. Committed as the patch of the `rcfd-api` test.
- **M2** The same in `initialize`: S1 fails.
- **M3** `over_limit` with `>=` for `>`: E1 or R2 fails at 10 x 10.
- **M4** The component's cells left out of `run_cells`: S4 fails.
- **M5** The guard for excluded zones taken out: S5 fails.
- **M6** The limit taken out of `CandidateMeshes`: B1 fails.
- **M7** The runner's limit not passed on: R2 fails.

## Decision rule

Done when S1, S3, S4, S5, E1, R1, R2 and B1 are met, every mutation is caught and no existing test changes. Partial when a row misses. The default of D5 is open to the maintainer in either case.

## Not covered

- A mesh without an estimate (a recipe file, a native file without a count recipe, CGNS, Exodus, CalculiX, excluded zones) is still built before the check.
- `settings.validate`, `mesh.check` and `design_create_variant` build without a limit, as today. `start_run` and `rcfd run` have none.
- A case below the limit in cells can still need more memory than the machine has.
- `case.facts` can refuse a case with excluded zones whose run is below the limit, since it asks `cell_estimate`; found here, not changed.

## Amendment 1 (2026-12-23): set-up of S1, S3, S4 and S5

Written after a first run of `cell_limit_before_build_f1359` in `rcfd-api` that failed by its set-up, and before the corrected run. No limit changes. The first run gave no verdict on any row, and its canary kept S3 from making the 5000 x 5000 calls.

- The service has no method `session.initialize`; the acceptance's name stands for the method `run.initialize` (and the calls that initialise by themselves: `run.start`, `run.headless`, `step`), which all go through `Service::initialize`. S1, S3 and S5 use `run.initialize`.
- A factorial study with one level takes the middle of the range, not its lower end (240 cells in place of 110). The range is now centred on the wanted count.
- `mesh.sliding.rotor_walls` has the values `rotating` and `rest`; S4's planar pair now has `rest`.

## Amendment 2 (2026-12-23): set-up of S4

Written after S1, S3 and S5 gave their results on the set-up of amendment 1 (they stand and are not run again for a verdict) and before the corrected run of S4, which gave no verdict: 18 of its 22 cases did not make a simulation, and the other 4 were equal. No limit changes.

- The generator cases have no boundary conditions. Every patch that needs one becomes a wall.
- The two fan cases keep their own `n_gap`, which the wall layers of the tip clearance need; `n_span` stays 5.
- The overset case has `solver.convection = "central"`.

## Amendment 3 (2026-12-23): set-up of R1 and R2

Written after B1 gave its result (met, both evaluators) and before the corrected run of R1 and R2, which gave no verdict: `design_create_study` tries the middle of a parameter's range, and `mesh.nx` = 10.5 is not a whole number. The study is now over 9, 10 and 11 x 10 cells, so that R1 makes 3 runs for the study and 2 for the map, and R2 makes 2 and 1. No limit changes.

## Addendum 1: results (2026-12-23)

Release profile, Windows, 2 build jobs and 2 test threads. The largest mesh any check built had 6996 cells (S4, the fan).

| Row | Limit | Measured | Met |
|---|---|---|---|
| S1 | 6 of 6 | 6 of 6 give the limit's message on the canary, `run.initialize` with code 1004 | yes |
| S3 | peak below 300,000,000 bytes, 6 of 6 | 10,616,832 bytes, 6 of 6 | yes |
| S4 | equal in every case | 22 of 22 equal; `None` with an excluded zone, where `cell_estimate` gives 7 for a run of 6 | yes |
| S5 | the first runs, the second refused with the run's count | limit 6 runs, limit 5 gives `mesh has 6 cells, limit is 5` | yes |
| E1 | equal but for time stamps and folder names | 14 of 14 replies and 11 of 11 files equal in every byte, nothing taken out; 4 replies hold the limit's message | yes |
| R1 | all run | 5 of 5 runs, 110 cells with `--max-cells 100` | yes |
| R2 | 110 cells refused without a run, 100 cells as in R1 | 3 runs; the records up to the limit equal those of R1 | yes |
| B1 | the message, no file, `cells` 110, every map point failed | as stated, on the runner and in the server process | yes |

S4 and R1/R2 gave no verdict in their first runs, and S1, S3 and S5 none in theirs, by their set-up (amendments 1 to 3).

Mutations: 7 of 7 caught. M1 and M2 by S1 (1 and 5 of 6 routes; the canary then names its own fault, so nothing was built), M3 by R2 (100 cells refused), M4 by S4, M5 by S5 (7 cells named for a run of 6), M6 by B1 (a second mesh file), M7 by R2 (5 runs). M1 is committed as `cell_limit_before_build_f1359.mutation.patch`. No mutation run asked for a large case.

E1 covers the generator `cavity_2d` through seven tools, up to, at and above the limit. For other cases below the limit the equality rests on the code: the question reads the case and its files and changes nothing. A mesh file is read once more; the time of that was not measured.

Differences from today above the limit, both registered: D3 (the limit is named before a fault that only the build finds) and D4 (the record of a candidate that was not built has no `content_hash` and no `bytes`).

Existing tests, none changed: `rcfd-api` `--lib` and the files of the design loop, the estimate, the preview and the exclusion 229 passed; `rcfd-workspace` `--lib` and its design files 44 passed; `rcfd-mcp` `--lib` and its design files 118 passed; none failed (these counts hold the new tests as well). `docs_site`, clippy with `-D warnings` on the three crates and `rustfmt --check` on the changed files pass; `cargo fmt -p rcfd-api` does not start here (os error 206, the command line is too long).

Not run: the whole suites of the crates, any run on Linux, a real case of more than 2,000,000 cells on the runner.

Size (agent), actual: done; 0; 0; 1; about 330000 (three amendments of set-up)

### Open questions for the maintainer

1. Should the runs of a design call on the project's runner have a cell limit by default? (a) No, as built: `--runner-max-cells` sets one, and nothing changes without it. (b) Yes, 2,000,000 as in the server process: a study with larger meshes, which runs today, would be refused until the option is given. Recommendation: (a). The memory budget of the runner (`mem_budget_mb`) is a bound of its own kind there.

### For the lead: roadmap entries

> Status: done.

> ADR 1439, 2026-12-23, done: design_run_study, design_evaluate, design_run_operating_map and the initialisation of a session refuse a case over max_cells by its count before a mesh is built; six calls with 5000 x 5000 cells end at a peak of 10.6 MB (bound 300 MB), and replies and files up to and above the limit are equal byte for byte to those of before on the compared cavity cases. A candidate whose mesh a recipe parameter would build is refused before the build, too. Runs on the project's runner get a limit only with the new option --runner-max-cells; the default is a question for the maintainer. Where the cells cannot be counted first (excluded zones, recipe, CGNS, Exodus and CalculiX files) the check stays after the build.

> Follow-up: The other calls that build a mesh in the server process have the cell limit. Deps: F-1359. Acceptance: settings.validate, mesh.check and design_create_variant refuse a case whose count is above max_cells before a mesh is built, each with a message that names both numbers, or the ADR records why one must build; case.facts no longer refuses a case with excluded zones whose run is at or below max_cells; every reply for a case at or below the limit is equal byte for byte; no check builds a mesh of more than 10,000 cells.

## Addendum 2 (2026-12-23): the place of the runner's check

The check of D5 in `RunnerEvaluator::prepare` stood after `check_tree`, inside the context of `design_build_parameter_f1292.mutation.patch`, which therefore no longer applied. It now stands directly after the case is built, before the mesh settings and the comparison of the settings trees; the last lines of `prepare` are again those of before F-1359. With `--runner-max-cells`, a condition above the limit that also has a fault in its mesh settings or its settings tree now ends with the limit, not with that fault. Without the option nothing changes.

Run again on this code: R1, R2, B1 and S1 are met; the check taken out of `prepare` is caught by R2 (4 runs for 3); the 9 tests of F-1292 pass, and with its planted fault V1 fails as it must (0 of 3 records equal). `git apply --check` passes for all 537 mutation patches of the repository; before, it was not run for the patches of other items, which is why this was missed.
