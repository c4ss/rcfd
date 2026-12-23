# ADR 1371: F-1292 registration: the design loop varies a build parameter, with a mesh of its own for each candidate

Status: **REGISTERED 2026-12-22, written before any code of F-1292 and before any run of its checks.** Files were read; nothing was compiled or run.
Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief `docs/adr/briefs/f1292-design-build-parameter.md` and under
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1292-design-build-parameter` from 52b616a47 (the base B), the tip of F-1101
([ADR 1355](1355-f1101-registration-a-study-over-a-build-parameter.md)); it lands after F-1099 and F-1101. Scratch folder `E:/projects/cfd/w49i-work/f1292-design-build-parameter-scratch`.

Size (agent): done; 0; 0; 1; 430000

## The acceptance, in clauses

- **c1** A parameter target of a design study may be `recipe:<mesh>.<param>`.
- **c2** Each candidate's mesh file is built through `study::VariantMeshes` and named in the candidate's case, in process and in the `--set` entries of its run on the project's runner, which a repeated call adopts as today.
- **c3** A candidate whose mesh is not built is a failed evaluation that names the mesh file and the parameter, and is never run on another mesh.
- **c4** A design study of the cavity over `nx` on built meshes gives, per candidate, the bits of the same study over `mesh.nx` on the generator path.
- **c5** Studies without such a target keep their entries, stores and results byte for byte; `baseline_hashes.rs` and the case and mesh hash tables pass unedited.

The lead's goal adds:

- **g1** A small fan passage whose build parameters are design variables over at least two generations, a mesh of its own for each candidate, equal to the generator path bit for bit.
- **g2** A candidate whose mesh does not build or fails the mesh checks is recorded as failed by name and never scored.
- **g3** A ledger entry names the recipe and the mesh hash, so that a design can be built again from the ledger alone.
- **g4** What happens with disk space for many meshes, and what may be cleaned up.

## What was read

ADR 1355, the [design loop](../design-loop.md) and [studies](../studies.md); of `rcfd-api` `study.rs`, `study/variant.rs`, `built.rs`, `fan_case.rs`, and in `design/` `case_eval.rs`, `study.rs`, `store.rs`, `study_ledger.rs`, `ledger.rs`, `tools.rs`, `nsga2.rs`; of `rcfd-workspace` `design.rs`, `build.rs`,
`build/variant.rs`, `build/fan.rs`; `quality.rs` of `rcfd-mesh`; the tests of F-274, F-288, F-1096 and F-1101. What the code says:

- A target's path is any text; `design.create_study` finds a bad one by building each condition's case once. A run on the runner is the base case file with `--set` entries, whose tree is checked against the candidate's case before it is queued. A run is adopted when its entries and seven other items are equal.
- `run_case` checks a mesh (`quality::check_mesh`) before the run, and `rcfd run` does so too; the message does not name the mesh. A failed record has the worst fitness, and is in neither `best` nor `pareto`.
- An entry of the design ledger has `geometry_hash` and `settings`; a study leaves the first empty. No design tool writes a study's evaluations to a ledger: the sink of ADR 0623 is a library call, since it needs a unit for every quantity.
- `Record`, `CondResult`, `Evaluator` and `entries` are used by existing tests as they are.

## Design

- **D1, the target.** `path` (or `targets[].path`) `recipe:<mesh>.<param>`, with `scale` and `offset`. The name rules are those of ADR 1355 D1, and the same code. A whole number for a parameter recorded as an integer becomes an integer; any other number for such a parameter is refused by `build_mesh`, so that candidate fails by name.
  `create_study` refuses, before it writes: a base case without such a mesh file, another mesh name, an unknown parameter, a target or a condition that sets `mesh`, `mesh.file` or `mesh.source` beside it, and a condition that sets a `recipe:` path (a condition is not a design).
- **D2, the candidate's case.** The other targets are applied, then `mesh.file` naming the candidate's file, then the generator hook, then the condition. A base case that holds a parametric study of its own also gets `study.parameters` emptied (ADR 1355 D6). The evaluator in the server process, the entries on the runner and the
  settings of a map all take these settings from one function, and the check of the entries against the case stays.
- **D3, the build.** `design::meshes::CandidateMeshes` holds the base case, the step of its recipe and a `VariantMeshes`. Before the first condition of a candidate runs, its mesh is built (or, if the file exists, verified as in ADR 1355 D4), read, and checked by `quality::check_mesh`. This is done once per file and call.
  `EvaluatorSource` gets a method that gives the builder, `None` by default; the project's source gives `ProjectMeshes`. A call without a builder (a server without a project) is refused before the store is opened.
- **D4, a failure.** If the mesh does not build or fails the check, every condition of the candidate is `failed` with a message that has the mesh file, each `recipe:` target with its value, and the reason. No case is run and no run is queued. The record is stored as any failed one, so it has the worst fitness and is never best or on the front.
- **D5, what is recorded.** The record's line in `evaluations.jsonl` gets one more key, `mesh`: `file`, `recipe` (`family` and `params` as the file records them, each with `value` and `default`), `content_hash`, `cells` and `bytes`. Of a mesh that was not built, `recipe` is what was asked for and the last three are absent. The tools'
  record output shows it. Lines of studies without a `recipe:` target have no such key.
- **D6, the ledger.** An entry of such a record has `geometry_hash` = `content_hash` and `settings.mesh` = the value of D5. To build a design again: `build_mesh` with that family and the parameters whose `default` is false, then compare `content_hash`. `ConditionModel` gives the same hash, so `rerun_check` compares it.
  Which parameter values were asked for is in `params`, as before.
- **D7, the signature.** The store's signature of a study with a `recipe:` target includes the family and parameters of the base mesh's recipe: the base case's fingerprint has only the file's name, and another base mesh under that name gives other candidates. Signatures of other studies do not change.
- **D8, maps and variants.** `design.run_map` and `design.create_variant` with a study's `dir` build the candidate's mesh too and are refused by name when it fails. A variant is refused outside the base case's folder, since `mesh.file` is relative.
- **D9, disk space.** Each distinct set of build parameters leaves one `meshes/<mesh>_v<hash>.rcfdmesh` and its `.recipe.json`; candidates or conditions that differ in other settings share it. Nothing is removed by the program. The store and the ledger do not need the files: a resumed study reads its records, and a mesh is built again
  only for a candidate that is evaluated. So the files of a study may be deleted once none of its runs is queued or running and no case file names them. They come back with the same name and bytes when they are needed. A rerun of an old run does need its file. The base mesh must stay. `bytes` of the records gives the sum. The page
  [design loop](../design-loop.md) says this.

No tool's schema changes, no golden and no existing test. Nothing here is numerical; no published source is needed and no vendor document was read.

## Set-ups

All in fresh projects; the "twin" is the same study of the generator case over the generator's own keys.

- **S1**, the cavity: lid 1, `nu` 0.1, SIMPLEC, `tolerance_u` 1e-6, at most 2000 iterations; reports: volume average and maximum of the speed; the base mesh `cavity` is `cavity_2d` {nx 8, ny 8, lx 1, ly 1}. Parameter `nx` from 4 to 16, `factorial` with 3 levels (4, 10, 16); conditions `base` and `slow` (lid 0.5), chained; objective: least mean speed.
- **S2**, the fan: `cases/axial_fan_sector` with its shipped mesh controls (13332 cells), tolerances 1e-5, and two more reports: the area average of the pressure at the inlet and the moment of the blade about the axis. Parameters: `hub_stagger` 32 to 38 degrees and `tip_chord` 0.065 to 0.075 m. `nsga2`, population 4, budget 12 (three generations), seed 1;
  objectives: least inlet pressure (the outlet is fixed, so the largest pressure rise) and the largest moment (the least shaft power). The twin's targets are `mesh.fan.hub_stagger` and `mesh.fan.tip_chord`. The case is laminar at a chord Reynolds number of about 5: this checks the loop, not a fan.
- **S3**, a mesh that does not build: S1 with one condition and `nx` 0 to 8, 3 levels (0, 4, 8).
- **S4**, a mesh that fails the check: `nozzle_2d` {nx 16, ny 8, lx 1, ly 0.5, throat_height 0.3} over `lx` 0.01 to 1, 2 levels. With `lx` 0.01 the wall rises by up to 0.02 per 0.000625: a worst angle of 89.05 degrees between face normal and centre line, worked out beforehand from the wall's formula; the check's limit is 85. With `lx` 1 it is 30.4.

## Checks

T is `crates/rcfd-mcp/tests/design_build_parameter_f1292.rs`; it runs the real `rcfd-mcp --project`, `rcfd-runner` and `rcfd`. "Bit" is the tolerance table's row "Bit-identity of default output". A record is compared by its parameters, `ok`, and per condition label, status, iterations, metrics and message.

| # | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| V1 | c1, c2, c4 | S1 on the runner against its twin: records, and `solution.vtu` of each run | equal, 3 of 3 records and 6 of 6 runs; all ok | the acceptance (c4); Bit | equal | 1 | code verification |
| V2 | c2 | the `--set` entries of S1's runs: `mesh.file` names the file whose recipe has the candidate's `nx`; no entry has `recipe:` | 6 of 6 | the acceptance (c2) | 6 | 1 | code verification |
| V3 | c2, c4 | S1 in process (`CaseEvaluator` with `ProjectMeshes`) against its twin in process | equal records, 3 of 3 | the acceptance (c2, c4); Bit | equal | 1 | code verification |
| V4 | c2 | S1 called again: nothing evaluated. Then with its store removed (a server that stopped before it wrote): 0 runs submitted, 6 adopted, no new `mesh_built` line, the store's bytes as before | as stated | the acceptance (c2); ADR 0201 | as stated | 1 | code verification |
| V5 | g1 | S2 against its twin, both on the runner: the study is complete, at least 5 records (a second generation), all ok; per record equal parameters and results, and the candidate's mesh against the generator's (`mesh_differences`); one new mesh file per record; the same best and front | equal and 0 differences for every record | the lead's goal (g1); Bit | 9 to 12 records, equal | 1 | code verification |
| V6 | g3 | the ledger of S2's store: every line read alone, its mesh built in an empty project by `build_mesh`: `content_hash` and the bytes of file and recipe | equal for every line | the lead's goal (g3); Bit | equal | 1 | code verification |
| V7 | g3 | S1 in process with the sink attached from the start: entries equal to those reconciled from its store; `rerun_check` passes, and fails by `geometry_hash` when one digit of it is changed | as stated | the lead's goal (g3); ADR 0623 | as stated | 1 | code verification |
| V8 | c1 | `design_run_operating_map` with S1's `dir` and `nx` 10 over two values of `physics.nu`, against the twin's map: rows; `design_create_variant` of `nx` 10: beside the base case it names the candidate's file, in another folder it is refused and writes nothing | equal rows, 2 of 2; as stated | D8; Bit | equal | 1 | code verification |
| V9 | g4 | S1's variants deleted: the study called again evaluates 0 and builds 0; with its store removed too, it builds 3 with the names and bytes of before and adopts 6 runs. The bytes of S1's and S2's meshes are printed | as stated; the bytes have no limit | the lead's goal (g4); D9 | as stated | 1 | code verification |
| N1 | c3, g2 | negative control, S3: record 0 failed; its message has its mesh file, `recipe:cavity.nx = 0` and `/params/nx`; the file does not exist; no run has its variant; its `f` is null, it is neither best nor on the front; records 1 and 2 are ok and equal the twin's | as stated | the acceptance (c3); the lead's goal (g2) | as stated | 1 | code verification |
| N2 | g2 | negative control, S4: record 0 failed; its message has its mesh file, `recipe:nozzle.lx = 0.01`, "fails the mesh checks" and the check's text; the file exists; no run has its variant; not scored; record 1 ok | as stated | the lead's goal (g2) | as stated | 1 | code verification |
| N3 | c3 | negative control, S3 over 4 and 8 with a file already at the name of candidate 4: the mesh and recipe of 16 cells. Record 0 failed by name, no run, the planted files unchanged; record 1 ok | as stated | the acceptance (c3); ADR 1355 D4 | as stated | 1 | code verification |
| N4 | c1 | refusals that write nothing: another mesh name, an unknown parameter, a generator case, a second target on `mesh.file`, a condition on `mesh.file`, a condition on `recipe:cavity.ny`; and `design_run_study` on a server without a project | 7 of 7 | D1, D3 | 7 | 1 | code verification |
| N5 | c1 | `design_evaluate` at `nx` 4.5: failed by name, no run; and the base mesh replaced by one with `ny` 6 under the same name: the study is refused as another definition, its store unchanged | as stated | D1, D7 | as stated | 1 | code verification |
| B1 | c5 | two studies without such a target (`mesh.nx` by 3 levels with two chained conditions; `physics.nu` by `nelder_mead`, 8 evaluations) and a map, by the servers of B and of the branch: `study.json`, `evaluations.jsonl`, `map.json`, `map.csv`, and of every run its case, variant, condition, entries and launch settings | equal bytes, 3 of 3 | the acceptance (c5); Bit | equal | 1 | unchanged default output |
| B2 | c5 | `rcfd-api`: `baseline_hashes`, `case_hashes_w48u`, `mesh_transform_w48u`, `design_opmap_w32c`, `design_e2e_w32c`, `--lib` | 0 failed, files unedited | the acceptance (c5); rule 3 | 0 | 1 | unchanged default output |
| B3 | c5 | `rcfd-mcp`: `design_f249`, `design_f260`, `design_f297`, `design_runner_f274`, `design_runner_f287`, `adopt_f288`, `design_journal_f274`, `tool_list_f275`, `tool_list_adr0730`, `project_list_f270`; `rcfd-workspace`: `design_f274`, `design_f287`, `design_journal_f274`, `adopt_f288`, `--lib`; `rcfd-cli`: `study_build_parameter_f1101` | 0 failed, files unedited | the acceptance (c5); rule 3 | 0 | 1 | unchanged default output |

**The registered run**, when the lead gives the word: T once, B1 once (the servers of B in their own copy and target folder), B2 and B3 once each; release, `CARGO_BUILD_JOBS=2`, two test threads, on the commit that holds code and tests, `rcfd` and `rcfd-runner` built first. Beside it `rustfmt --check` on every tracked file,
clippy of `rcfd-api`, `rcfd-workspace` and `rcfd-mcp` with `-D warnings`, `docs_site`, the proposal check, every committed mutation patch with `git apply --check`, and `process_report.py --check`. A compile error of T is mended before its run; that is not a run.

## Negative controls and mutations

N1 to N5 are the controls. Mutations, each on a scratch copy with its own target folder, once against T:

| Id | Mutation | Caught by |
|---|---|---|
| MU1 (committed) | the entries of a run leave the candidate's `mesh.file` out, and the check of the entries against the case is skipped, so the run uses the base mesh | V1, V2 |
| MU2 | a mesh that is not built is not a failure: the base mesh's file takes its place | N1, N3 |
| MU3 | the mesh check of a candidate is skipped | N2 |
| MU4 | the entry's `geometry_hash` stays empty | V6, V7 |
| MU5 | the signature leaves the base recipe out | N5 |

## Decision rule

**Done** if every row is met in its one run and every mutation is caught; **partial** if a row is missed with its cause known; **todo** otherwise. A difference in V1, V3, V5, V6 or B1 is a known miss with a diagnosis, never a tolerance.

## What is not covered

Fan performance: S2 is a coarse laminar passage. Fan objectives, the surrogate and the fidelity driver (library only), whose evaluators are their own. A remote site: the design loop runs on the project's own runner. The server's `max_cells` does not bound a built candidate on the runner, as it bounds no run there. Two servers that build one candidate at the same moment.
A program that deletes meshes.

## Existing tests and goldens

None needs an edit.

## Open questions for the maintainer

1. **The ledger from the tools.** `design_run_study` writes no ledger entries, with or without build parameters; the record in the store has the recipe and the hash, and the library sink puts them into the ledger. A `ledger` argument of the tool, with a unit for each parameter and metric, would change the pinned tool lists. (a) A new item adds it, since the fan's design record
   should not depend on a library call (recommended); (b) the store and `design_ledger_append` are enough.

## Amendment 1: the commit of the remaining rows (2026-12-22)

T ran once at fac9e5c34. Clippy then named one line of `study_ledger.rs`, a `..Default::default()` in a struct literal that has every field, which
changes nothing. I had started T before I read clippy's output. The line is removed in the commit of this amendment, and B1, B2, B3 and the
mutations run on that commit. T is not run again for its own sake; each mutant's run compiles the changed file, and rows its mutation does not touch
are then T's rows on the new commit. No limit changes.

## Addendum 1: results (2026-12-23)

T ran on fac9e5c34, every other row on 770e3a517 (amendment 1). The code compiled at the first try.

| # | Limit | Measured | |
|---|---|---|---|
| V1 | equal, 3 of 3 and 6 of 6, all ok | 3 of 3 records, 6 of 6 `solution.vtu`, all ok | met |
| V2 | 6 of 6 | 6 of 6 | met |
| V3 | equal, 3 of 3 | 3 of 3 | met |
| V4 | as stated | nothing evaluated; then 0 submitted, 6 adopted, store and journal unchanged | met |
| V5 | equal and 0 differences for every record, at least 5 | 11 records, all equal and ok; 0 differences in 11 meshes of 13332 cells; 11 mesh files; same best and front | met |
| V6 | equal for every line | 11 of 11 lines: hash, mesh bytes and recipe bytes | met |
| V7 | as stated | 6 entries, live equal to reconciled; the rerun check passes, and names `geometry_hash` when one digit is changed | met |
| V8 | equal rows, 2 of 2; as stated | 2 of 2; the variant names the file of 10 cells; the other folder is refused | met |
| V9 | as stated | 0 evaluated, 0 built; then 3 built with the same names and bytes, 6 adopted | met |
| N1 | as stated | failed by name (`/params/nx: 0`), no file, no run, not scored; records 1 and 2 equal the twin's | met |
| N2 | as stated | failed by name (89.1 degrees, limit 85.0), file kept, no run, not scored; record 1 ok | met |
| N3 | as stated | failed by name ("another variant's: it was built with nx = 16, not 4"), no run, planted files unchanged | met |
| N4 | 7 of 7 | 7 of 7 | met |
| N5 | as stated | 4.5 cells failed by name, no run; the other base mesh refused, store unchanged | met |
| B1 | equal bytes, 3 of 3 | 3 of 3: 7 files, 16 runs on each side | met |
| B2 | 0 failed | 0 failed: 3, 1, 13, 1, 1 and `--lib` 169 | met |
| B3 | 0 failed | 0 failed: `rcfd-mcp` 32, `rcfd-workspace` 10 and `--lib` 35, `rcfd-cli` 6 | met |

**Mutations**: five of five caught, each by every row named for it. MU1: V1, V2, and V5 and N1. MU2: N1, N3, and N5. MU3: N2. MU4: V6, V7. MU5: N5.

**Disk space, measured.** S1: 70198 bytes for three meshes of 32, 80 and 128 cells with their recipes. S2: 30371728 bytes for eleven meshes of 13332 cells, 2.8 MB each. So a study of 200 candidates on a passage of a million cells leaves about 40 GB of meshes, if the size grows with the cells; D9 says what may be deleted.

Beside the run: `docs_site` 2 passed; rustfmt 0 differences on every tracked `.rs` file; clippy of the three crates clean with `-D warnings` on 770e3a517; every committed mutation patch applies; `process_report` names only the two generated pages, which the lead writes. The proposal check needs F-1292 in the roadmap, where this branch does not have it yet.

**What the rows do not show.** S2 checks the loop on a coarse laminar passage, not a fan. The ignored tests of B2 and B3 (6 and 1) were ignored before this item; among them is `rotating_channel` of `baseline_hashes`. V6 and V7 write the ledger through the library, not through a tool (question 1).

**Deviations.** (1) Amendment 1: T ran before clippy's finding was read, on the commit before the line was dropped. The mutants' runs of T are on the later commit, and the rows no mutation touches are met there. (2) B1 took three attempts, by faults of its driver script, none of which compared anything: the first stopped on an argument name before any study was made; the second ended after
the base side, because the project's runner had not been told to stop and held the folder, so the branch side did not start; the third ran the branch side. The base side's files are those of the second attempt. The logs of the void attempts are kept.

Not run: nothing else.

Size (actual): done; 0 further registrations, 1 amendment; 0 heavy runs; 1 new question; about 120000 bytes of diff over F-1101.

**Decision**, by the registered rule: **done**. Every row is met and every mutation is caught. It lands after F-1101.

**Question 1** is decided by the lead: (a), a new item, F-1302 "The design tools write to the ledger".

### For the lead: roadmap entries

- Status: `done`.
- Note and follow-up F-1302: as in `docs/roadmap/proposals/1371-F-1292.json`. The form takes no number as a key, so F-1302 stands there as `design-tools-ledger`.
