# ADR 1310: F-1264 and F-1265 registration: a project run reads inside its project, solid_run writes inside its root

Status: **REGISTERED 2026-12-22, written before any code of F-1264 and F-1265 and before any run of their checks.** Results go in
addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief
`docs/adr/briefs/f1264-project-run-sandbox.md` ([the brief](briefs/f1264-project-run-sandbox.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1264-project-run-sandbox`, base
2d22d2325, scratch folder `E:/projects/cfd/w49i-work/f1264-project-run-sandbox-scratch`.

Size (agent): done; 0; 0; 0; 400000

## The acceptances (from the brief), by clause

**F-1264.** (a) A run started through the runner has the project as its `Case::sandbox`: each file key of
[ADR 1303](1303-f1261-registration-the-solid-case-of-inertia-from-stays-inside-the-project.md)'s table, with `restart.from`,
`restart.source_case` and the source of a mesh recipe behind a link, is refused at its key when it leads outside the project, on at
least two seeded cases per key; (b) `rcfd run` started by hand without the option keeps its bytes; (c) cases inside the project keep
theirs. From the brief: (d) the refusal says how to bring the file in; (e) no shipped example, evaluation case or Studio fixture depends on an
outside file, or it is listed; (f) a case that validates runs, and one that does not is refused.

**F-1265.** (g) `solid_run` refuses with 1004 at the key, before anything is written, a `mass_properties.file`,
`random_vibration.table` or `random_vibration.stress_table` that leads outside the root, on at least two seeded cases each; (h) the list
of output keys comes from one place in rcfd-api, and a test fails when an output key is missing from it; (i) files inside the root keep
their bytes.

## What was read

rcfd-runner: `runner.rs` (`estimate`, `case_dir`, `program`, `solver_cmd`, the launch, `finalize`), `store.rs`, `mesh.rs`, `client.rs`,
`site/remote.rs` (`list_inputs`), `site/agent.rs`. rcfd-cli: `main.rs` (`load_case`, `load_case_in`, `cmd_run`), `cmd_w19c.rs` (`check_inputs`, the
chain). rcfd-workspace: `solid_run.rs`, `runs.rs`, `meshes.rs`. rcfd-mcp: `solid.rs`, `project.rs`. rcfd-api: `case.rs`, `chemistry.rs`,
`exprs.rs`, `udf.rs`, `restart.rs`, `chain.rs`, `inputs.rs`, `inertia_from.rs`, `runctl.rs`, `sim.rs`, `sim/restart.rs`, `validate_case.rs`,
`solid_case.rs` and its modules. rcfd-io: `recipe.rs`, `openfoam.rs`. The diff of branch `f1034-land`. No external source.

**Where the command of a run is built.** One place: `Runner::solver_cmd`, used by the pre-launch check and by the launch. `start_run`, solid
runs (`rcfd-solid-run`), chains, sweeps, studies, reruns, continued runs, the Studio and the agent of a site all reach it. A run on a
site first lists its input files here, with `rcfd check --inputs` (`list_inputs`), before it uploads them: that is the second place that
reads. `Store::mesh_of` also hashes the mesh file when a run is submitted.

## Design

**D1. An option, `--root <dir>`** (the name `rcfd serve` and `rcfd-mcp` use), of `rcfd run`, of `rcfd check --inputs` and of
`rcfd-solid-run`. An environment variable would be a line shorter, but an older solver would ignore it without a word and read outside;
an unknown option is refused. The runner passes the absolute project folder in `solver_cmd` and in `list_inputs`. It confines what the
**case** names; files named on the command line (`--continue-from`, `--out`) are the caller's own. Without it nothing changes.

**D2. The readers under `Case::sandbox`**, each asked with `case::outside_sandbox` (ADR 1303 D1, D2) before the file is read:

| Key | Refused by | At |
|---|---|---|
| `mesh.file` of a flow case; the files of an OpenFOAM folder; `source.path` of a recipe | the mesh build | `mesh.file` |
| `chemistry.mechanism`, `.thermo`, `tables.<n>.file`, `udf.<n>.file` | their readers | the key |
| `restart.from`, `restart.source_case` | `restart::check`, at the load | the key |
| what the source case itself names (its `mesh.file`, its data files) | `Simulation::new`, before the mesh is built | `restart.source_case` |
| `motions.<n>.inertia_from.solid_case` and its files | already (ADR 1303) | the key |
| `mesh.file`, `superelements.<n>.file` of a solid case | `rcfd-solid-run`, before the build | the key |

**D3. The readers of chemistry, tables and udf refuse every `..` under a sandbox today** (`sandbox_contains`), also one that stays inside:
a case in `cases/` with `../data/x.csv` runs now and would stop (c). They change to `outside_sandbox` with their own words kept. So the service and
`validate_case` accept such a file now, which (f) needs. It is wider only for paths that stay inside the root. `sandbox_contains`
stays for its test.

**D4. How to bring the file in.** The runner appends to a reason that holds "outside the sandbox": the run reads only files inside the
project; bring the file in with `import_mesh` (a mesh) or copy it into the project, and name it there. One function, used for the
pre-launch check, the end of a run and the inputs of a site run.

**D5. The mesh hash of a submitted run** is not taken of a mesh outside the project; the path is still recorded.

**D6 (F-1265). One list.** `solid_case::OUTPUT_KEYS` names the seven output keys, and `SolidCase::output_files()` gives the key and the name
of each one the case has; `solid_run` asks `in_sandbox` for each. Seven keys: `output.vtu`, `output.report`, `reduction.file`,
`rotating.table`, `mass_properties.file`, `random_vibration.table`, `random_vibration.stress_table`.

**Where F-1034 meets this.** Its gate is in `crates/rcfd-workspace/src/runs.rs` (`start_run`, `start_solid`: `self.gate(&path, ..)`), before the
submit; this item is behind the submit, in the runner. No file of the two branches' logic is shared: `runs.rs`, `project.rs` and
`revisions.rs` are not touched here. With both, `start_run` refuses an outside `mesh.file` at the gate, and the runner refuses what comes
without a gate (reruns, sweeps, the command line, a file changed since). For this reason the test starts its runs with the runner's
client, not with the tool.

**(e), read before any run.** Over 280 tracked case files and snapshots: the six example projects name files only in `wind-tunnel` (four
cases and four snapshots in each of two copies, `../meshes/naca0012-ogrid`, inside the project). `cases/channel/profile_inlet.toml` (no project) names
a table beside it. The Studio's fixtures write `m.msh` beside the case, or generator cases. The evaluation projects of the tests name
`../meshes/..` inside their folder. None depends on an outside file; T4 holds the examples.

These choices are taken on the maintainer's standing instruction (take the recommended option).

## Checks

Test `crates/rcfd-mcp/tests/project_inputs_f1264.rs`: a folder with `project/` and `outside/`; every outside file is a good one, so only the
place can refuse it. Seeds, for each key one by `../..` and one by absolute path: `mesh.file`, `chemistry.mechanism`,
`chemistry.thermo`, `tables.t.file`, `udf.u.file`, `restart.from`, `restart.source_case`, `inertia_from.solid_case`, and of a solid case
`mesh.file`, `superelements.half.file`; for the recipe two sources behind a junction or link to a folder outside (a mesh file, a mesh
folder); for the source case also one inside whose `mesh.file` is outside. In all 23. The controls are the same cases with the files inside the project,
named through `..`, and one behind a link that leads inside.

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| T1 | a, d | the 23 seeds as runs through the runner: state `failed`; the reason names the key, "outside the sandbox", and `import_mesh`; no `launched` event | 23 of 23 | acceptance | met | exact | code verification |
| T2 | a | with `mem_mb` declared (no pre-launch check) the `../..` seeds of `mesh.file`, `restart.from`, solid `mesh.file`: `failed`, the same words, no step | 3 of 3 | acceptance | met | exact | code verification |
| T3 | a | `rcfd check --inputs --root` on the flow seeds of `mesh.file`, recipe, tables, `restart.from`, `restart.source_case`: exit 3 with the key and "outside the sandbox", no hash; the same without `--root`: exit 0 | all | D1 | met | exact | code verification |
| T4 | e | `rcfd check --inputs --root <its project>` on every case of the example projects | exit 0 for all | acceptance | met | exact | code verification |
| V1 | f | tool `validate_case` on the 23 seeds: an error for each; on the controls whose files are not behind a link: no error for a missing or outside file, and their runs end `finished` | all | brief | met | exact | code verification |
| E1 | c | the controls through the runner: digest of `residuals.jsonl` without times and of the files in `output/` that repeat on the base, against the base | equal | acceptance; [tolerances](../process/tolerances.md), bit-identity | equal | exact | unchanged default output |
| E2 | b | `rcfd run` and `rcfd-solid-run` by hand without `--root` on the `../..` seeds: they run; digest of their output files as in E1, against the base | equal | acceptance | equal | exact | unchanged default output |

Test `crates/rcfd-mcp/tests/solid_outputs_f1265.rs`:

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| O1 | g | the three keys by `../..` and by absolute path, and the four older keys by `../..`: 1004, the message names the key, no file or folder is made in or outside the root | 10 of 10 | acceptance | met | exact | code verification |
| O2 | h | every string key of the public schemas of the solid case is an output key of `OUTPUT_KEYS`, one of the two input keys, or in the test's list of names that are no file; the list and the schemas agree both ways | all | acceptance | met | exact | code verification |
| O3 | h | every `fs::write(` and part-file write in the sources of the solid case names, in its statement or its function, only keys of `OUTPUT_KEYS`, and each of the seven is written somewhere | all | acceptance: keys read outside the schema | met | exact | code verification |
| O4 | i | runs with the seven keys inside the root: accepted; the files found are the names of the list; their digest against the library's own run on the base | equal | acceptance | equal | exact | unchanged default output |

Both:

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| B1 | b, c, i | unedited: `baseline_hashes`, the lib tests of rcfd-api, rcfd-runner, rcfd-workspace, rcfd-mcp; the tests of tables, udf, chemistry, F-1261, the service's folder, chains and restarts; of the runner W47b, wfix, run records, sites, continued runs; in rcfd-mcp of `validate_case`, `solid_run`, structural runs, project runs, recipes, run records, sites; `solid_run_f990`, `solid_run_shells_f1040` | pass, or fail the same way on the base | rule 3 | pass | exact | unchanged default output |
| Q1 | rule 7 | `fmt_check.py` and clippy `-D warnings` of the touched crates, `docs_site` (once before the run, once in it), both proposals, every tracked `*.mutation.patch` applies, `process_report.py --check` (only `docs/adr/index.md` may be not current) | as stated | the rules | met | exact | code verification |

**Mutations**, each on a `git archive` copy with a `CARGO_TARGET_DIR` of its own, run once:

| Id | Change | Must be caught by |
|---|---|---|
| MU1 | `solver_cmd` passes no root | T1, T2 (committed as `project_inputs_f1264.mutation.patch`) |
| MU2 | the mesh build does not ask | T1 |
| MU3 | the source of a recipe is not asked for | T1 |
| MU4 | `restart::check` does not ask | T1 |
| MU5 | the files of the source case are not asked for | T1 |
| MU6 | the tables' reader refuses every `..` again | E1 or V1 |
| MU7 | the solid driver does not ask | T1 |
| MU8 | `list_inputs`' command ignores the root (`check --inputs` drops it) | T3 |
| MU9 | `mass_properties.file` is missing from the list | O1, O2 (committed as `solid_outputs_f1265.mutation.patch`) |
| MU10 | `random_vibration.table` is missing from the list | O3 |

Additive golden edits, in one commit of their own: the rows of `apps/studio-web/capabilities/inventory.json` (and the counts and the report made
from it) for the option's help lines.

### The registered run

Release, `CARGO_BUILD_JOBS=2`, `CARGO_TARGET_DIR` under the scratch folder. The digests are recorded first, on a copy of the base. Then each test
once, B1, Q1, the mutations, and one hosted gate read by the lead.

## Decision rule

F-1264 is **done** if T1 to T4, V1, E1, E2, B1 and Q1 hold in the one run and MU1 to MU8 are caught; F-1265 if O1 to O4, B1 and Q1 hold and MU9 and
MU10 are caught; else **partial**, with the misses named. A miss is recorded as a miss. A faulty test set-up is amended openly without changing a
limit, and the first test is kept as an ignored record.

## Not covered

Hard links; a link changed between the check and the reading; a case file submitted from outside the project (its text is copied into the
run, and its input files are refused like any other outside file); links that lead inside, which a run accepts and `validate_case` refuses for
`mesh.file` (`resolve_mesh_file` follows none); the solid case of `inertia_from`, which `check --inputs` does not list, so a site run
does not carry it; where a project run of a solid case **writes** (its output names are joined to the run's folder and not asked);
a site whose own runner is older. The runs on a site are tested through the command they use, not on a site.

## Open questions for the maintainer

None.

## Amendment 1 (2026-12-22, before the registered run)

The tests were written and run on a copy of the base commit, for the digests and as their negative control. No limit is changed.

- On the base every seed of T1 and T2 runs to its end or reads the file, T3 and T4 end with exit 2 (an older `rcfd` refuses the unknown
  `--root`, as D1 says), and the six seeds of the three keys of O1 are run and write outside.
- V1 on the base: `validate_case` accepts the outside `restart.from`, `restart.source_case` (and its mesh) and recipe sources, and refuses
  the chemistry, table and udf files named through `..` inside the project, though these cases run. Both sides of D3 are seen.
- The table of the test is `tables.lid`; `t` is not a table name.
- The case with a reduced part is not run in a project ([ADR 0840](0840-f990-registration-structural-runs-in-a-project.md)), so there is no control run of it; its two seeds are.
- Steady cases stop at their iteration limit: exit 5 by hand, state `finished` in the runner.
- E1 and E2 are over every file of `output/` (E1 with `residuals.jsonl` as it is): all repeated in three runs of the base. Recorded: E1
  0x277c983ef3ba9467, E2 0x888912d724e3f85b, O4 0x250795d2988dc780.

## Addendum 1: results, 2026-12-22

The one registered run, on f6da823b9, release:

| Id | Result | Limit | Verdict |
|---|---|---|---|
| T1 | 23 of 23 seeds `failed` before a launch; the reason names the key, "outside the sandbox" and `import_mesh` | 23 of 23 | met |
| T2 | 3 of 3 with `mem_mb`: `failed` at step 0 with the same words | 3 of 3 | met |
| T3 | 11 of 11 flow seeds: exit 3 at the key, no hash; without `--root` exit 0 | all | met |
| T4 | 26 cases of the six example projects: exit 0 | all | met |
| V1 | 23 of 23 seeds have an error in `validate_case`; 10 of 10 controls have none; 11 of 11 control runs end `finished` | all | met |
| E1 | 0x277c983ef3ba9467 | the base's | met |
| E2 | 0x888912d724e3f85b | the base's | met |
| O1 | 10 of 10 seeds 1004 at the key; 11 entries before and after | 10 of 10 | met |
| O2 | 34 string keys, none unknown; no key of the list without a schema but the two raw ones | all | met |
| O3 | 15 writes, all at listed keys; each of the seven is written | all | met |
| O4 | 7 of 7 run; 0x250795d2988dc780 | the base's | met |
| B1 | all pass but one: `run_records_adr0734`, `l1_l4_l6_launch_record_replay_and_rerun`, line 205, which fails the same way on the base | pass, or fail the same way on the base | met |
| Q1 | formatting, clippy, `docs_site`, 404 mutation patches; the process report fails on `docs/adr/index.md` only; the proposals: below | as stated | met but for the proposals |

**The failing test of B1** compares the solver's path as text, and `CARGO_TARGET_DIR` was given with `/` here. Because it stops before
the test replays the recorded command, it was run once more after the registered run, with the same folder written with `\`: 2 of 2 pass, and
the replayed command, now with `--root`, gives the same bytes.

**The proposals of Q1.** `roadmap_proposals.py check` reports `stale-base` for both: the items are not in the roadmap of the base commit. In a scratch
repository whose roadmap holds the two items, both proposals pass. The lead must repeat the check when the items are entered.

Mutations: MU0 (none) passes; MU1 fails T1 and T2; MU2 T1, T2 and V1; MU3 and MU4 T1, T3 and V1 (MU4 also T2); MU5 T1 and V1; MU6 V1 and E1; MU7 T1 and
T2; MU8 T3; MU9 O1 to O4; MU10 O1, O3 and O4. 10 of 10 caught.

**Changed for users.** A project run whose case reads a file outside the project stops with the refusal above; none of the shipped cases
does. Under a sandbox, chemistry, table and udf files may now be named through `..` when they stay inside, also in the service. A run by hand is
as before. `run.json` has no `mesh_hash` for a mesh outside the project.

**Additive golden edit**, in its own commit: `cli:rcfd check --root` and `cli:rcfd run --root` in
`apps/studio-web/capabilities/inventory.json`, with the counts there and in `docs/studio-coverage.md`.

**Reported, not changed** (by reading): `rcfd-solid-run` joins `output.vtu` and `output.report` to the run's folder and does not ask where
they lead, so a project run of a solid case can write outside; a follow-up is proposed.

**Not run**: a run on a site, and the integration suites as a whole, which are left to the hosted gate; its result is read by the lead. The Studio's own
tests were not run here.

Size (agent), actual: done; 0; 0; 0; 450000 (the bytes read are an estimate, not a count).

**Decision by the registered rule**: F-1264 **done**, F-1265 **done**, with the check of the proposals to be repeated by the lead.

## For the lead: roadmap entries

F-1264:

> Status: done
> Note: ADR 1310, 2026-12-22, done: the runner starts every run with --root <project>; an input outside is refused at its key with how to bring it in, 23 of 23 seeds. Runs by hand and cases inside keep their bytes; validate_case now takes chemistry, table and udf files named through .. inside. 8 of 8 mutations caught. Open: the names a solid project run writes are not asked; validate_case refuses links that stay inside.

F-1265:

> Status: done
> Note: ADR 1310, 2026-12-22, done: solid_run asks the sandbox for each output file of the one list solid_case::OUTPUT_KEYS (7 keys) and refuses with 1004 at the key before it writes, 10 of 10 seeds. Tests hold the list against every string key of the solid schemas and every write in the solid case's sources; files inside keep their bytes. 2 of 2 mutations caught.

Follow-up, deps F-1264, F-1265: A project run of a solid case writes its files inside its run folder.

> Every limit not stated here is registered in the ADR before the run. A run of a solid case started through the runner refuses, at the key and before the solve, every file of solid_case::OUTPUT_KEYS that leads outside the run's output folder, on at least two seeded cases for each key such a run writes; solid cases whose names stay inside, and rcfd-solid-run started by hand without the option, keep their bytes.

## Addendum 2: two existing tests that F-1264 fails, and the roots of the real callers (2026-12-22, registered before its code and its runs)

The joint run of batch 10 fails two tests that addendum 1 does not name, because B1's list did not hold them:
`validate_case_shell_default_bits_f1247` (`b1_reports_of_clean_cases_keep_their_bytes`, the last of five digests) and
`validate_case_shell_normals_f1247` (`e1_the_shipped_meshes_have_none`, 26 of 33 built). Both call `validate_case::validate` with a `root` that does not hold
the meshes: `crates/rcfd-api` for the example projects, and the folder `cases` for cases that name `../meshes/...`. `root` is documented as the
project's folder.

**The callers, read.**

| Caller | Root it gives | Smaller than the project? |
|---|---|---|
| `rcfd-mcp`: `validate_case`, and the set-up check of a coupled analysis (`analysis_setup`) | `Workspace::root`, the folder of `--project`, which must hold `rcfd-project.json`; `--root` does not change it | no |
| the workspace (`start_run`, `edit_case`, `new_case`, plans, facts, `inspect_mesh`, the views) | the same | no |
| the service (`rcfd serve --root`, `rcfd-mcp --root` with the session tools) | the folder of the option, none by default | the person's choice, but `Service::sandbox_path` has refused every `mesh.file` with `..` or outside that folder since before F-1264: no mesh is newly refused |
| the Studio's engine | `--root` only from `RCFD_STUDIO_SERVICE_ROOT`, else none; its project server gets `--project` | as the service |
| `rcfd run`, `rcfd check --inputs`, `rcfd-solid-run` | none without `--root` | no |
| the runner (`solver_cmd`, `list_inputs`) | the runner's project: of the workspace, the open project; **of the command `rcfd-runner`, `--project` or the current folder, with no manifest asked** | **yes** |

So `rcfd-runner start rotor.toml` typed in `<project>/cases` makes `cases` the root, and a valid case with `../meshes/...`, which ran before F-1264, is refused.
That is a fault of F-1264.

**Correction.** `rcfd_runner::project_root` gives the nearest folder, from the runner's project upwards, that holds `rcfd-project.json`; without one the
runner's folder as before. Where the runs are kept does not change.

**Checks** (limits from the acceptance and from the coordinator's order of the day). New file `crates/rcfd-api/tests/validate_case_roots_f1264.rs`: copies of the two
tests with only the root changed to the project's folder.

| Id | Check | Limit |
|---|---|---|
| R1 | the copy of B1: the five recorded digests of `validate_case_shell_default_bits_f1247`, unchanged | 5 of 5 |
| R2 | the copy of E1 | 33 of 33 built, no MG004 |
| R3 | negative control, the roots of the two tests as they are: each case that names a mesh in `../meshes` has VC110 at `mesh.file`, no other case | all |

New file `crates/rcfd-runner/tests/root_from_subfolder_f1264.rs`:

| Id | Check | Limit |
|---|---|---|
| R4 | `rcfd-runner start` in `<project>/cases`, of a case with `../meshes/..`: `finished`; the same case with a mesh outside the project: `failed` at `mesh.file`, "outside the sandbox"; in a folder without a manifest above it, a mesh above the folder: `failed` as before this correction | 3 of 3 |
| R5 | every test of rcfd-mcp, rcfd-workspace, rcfd-runner and rcfd-cli, and every test of rcfd-api that gives a root, a sandbox or a project | none fails that passes on the base, but the two |

Mutation MU11: `project_root` gives the folder itself; R4 must catch it (committed as `root_from_subfolder_f1264.mutation.patch`). The two existing tests are not edited; the patch
for them is given to the coordinator for the maintainer.

## Amendment 2: the set-up of R4, and O4 after F-565 (2026-12-22, before the corrected run)

The first run of addendum 2, at b2d5674db, was stopped after the workspace's tests (all passed) because the branch then took in f1306-approved-edits. It gave R1 5 of 5, R2 33 of 33,
R3 14 refusals and no other, and R4 2 of 3: `in.toml` was no longer refused, but its mesh was not found, since `rcfd convert <file> <folder>` writes `<folder>/polyMesh`
and the case named `<folder>`. A fault of the test. `r4_a_run_started_in_a_subfolder_reads_the_whole_project` stays as an ignored record; the same test with the mesh at `foam/polyMesh` is
`r4_corrected_a_run_started_in_a_subfolder_reads_the_whole_project`, limits unchanged. In the same run `runner_w47b` failed at `s1_concurrency_never_exceeds_max_runs` and
`s6_pause_resume_is_bitwise_identical`, both at the checks of their own set-up (runs too short against the sampling); R5 asks whether they do so without F-1264 too.

**O4.** The joint run gives the digest 0x70c447beaff178cc against 0x250795d2988dc780 recorded here. Expected cause: f1306-approved-edits (474e6296d, decision 13, F-565) adds `response` to the
report of `[random_vibration]`, and the value was recorded before. O4 changes, a test of this ADR that is on no released branch: each of the seven cases runs a second time with the plain name
`named.bin`, and every file of the two runs is equal; no recorded number. What the number held is shown here once, with the seven cases run at the same absolute path in three trees:

| Id | Check | Limit |
|---|---|---|
| O4 | seven keys, `../o/named.bin` against `named.bin`: the same files with the same bytes | 7 of 7 |
| O5 | every output file of O4, the merged code with F-1264/F-1265 against the merged code without (2d22d2325 merged with 474e6296d) | all equal |
| O6 | the merged code without them against the old base 2d22d2325 | only the reports of the two `random_vibration` cases differ, only by the key `response` |

Everything of R1 to R5 is run on the merged code. The mutation of `solid_outputs_f1265` stays as it is.

## Amendment 3: the comparison of O4, and a third test with a small root (2026-12-22, before the corrected runs)

**O4** missed in six of seven cases: `outputs` of the report names each file as the case wrote it (`o\../o/named.bin` against `o\named.bin`). A fault of the comparison.
The test stays as an ignored record; `o4_corrected_files_inside_the_root_keep_their_bytes` reads the first of the two spellings as the second and compares as before, limit unchanged.

**R6.** The hosted gate (run 51060070817, 3d2a14b33, every test of the repository) fails three tests: the two of addendum 2 and `participation_checks_f1118`
(`e1_clean_cases_keep_their_reports`), whose `whole_report` gives the folder of the case as the root. New check in `validate_case_roots_f1264.rs`: its copy, with only the root of the
example cases changed to their project. Limit: its three recorded digests (dc8c198d6) unchanged. The two test files of rcfd-api that give a root and are in no list yet
(`mixing_plane_algorithm_f1306`, `revolved_sector_w45b`, found by searching for the calls instead of for names) are run too.

## Addendum 3: results of addendum 2 and of amendments 2 and 3 (2026-12-22)

Runs on the branch merged with 474e6296d, at 9cd983602 (all of R1 to R5, O4 to O6) and c8ab6f559 (O4 corrected, R6, the two test files left out).

| Id | Measured | Limit | |
|---|---|---|---|
| R1 | the five digests of `validate_case_shell_default_bits_f1247`, unchanged | 5 of 5 | met |
| R2 | 33 of 33 built, 0 MG004 | 33 of 33, 0 | met |
| R3 | 14 refusals VC110 at `mesh.file`, on every case with `../meshes` and no other (7 cases, 2 roots) | all | met |
| R4, first set-up | 2 of 3, the mesh was named wrongly in the test (amendment 2) | 3 of 3 | MISSED, ignored record |
| R4 corrected | `finished`; `failed` outside; `failed` without a manifest | 3 of 3 | met |
| R5 | rcfd-runner 109, rcfd-workspace 120, rcfd-cli 176 passed, none failed; rcfd-mcp 372 passed, O4 failed (amendment 3); rcfd-api (library and the files below) 593 passed, the three tests with a small root failed | none but the known | met with the third test, R6 |
| R6 | the three digests of `participation_checks_f1118`, unchanged | 3 of 3 | met |
| O4, first comparison | 1 of 7 (amendment 3) | 7 of 7 | MISSED, ignored record |
| O4 corrected | no file differs | 7 of 7 | met |
| O5 | 22 files with and 22 without F-1264/F-1265 on the merged code, no byte differs | all equal | met |
| O6 | against 2d22d2325 only `report.json` of the two `random_vibration` cases differs, only by the added key `response` | those two, that key | met |

Before the correction R4's first case was refused, the fault that addendum 2 found by reading. `s1` and `s6` of `runner_w47b`, which failed once at the checks of their own set-up, passed in the full run and in three more.
The hosted gate 51060070817 ran every test of the repository on 3d2a14b33; it failed the three tests with a small root and no other. The merge and the correction since then have had no hosted gate.

**Mutations**, on a copy with its own target folder: MU11 caught by R4 corrected; the committed mutation of `solid_outputs_f1265` still caught by O1, O2 and O3. O4 corrected does not catch it, nor would it catch a change
that alters both spellings alike: that was the recorded number's part, and O5 shows it once.

**Deviations.** R1 to R3 passed in the stopped run at b2d5674db too, so they were run twice. The first attempt at the mutations ran on an empty copy (a wrong `tar` call) and says nothing; it was repeated.

**Test files of rcfd-api run**, taken from the calls that give a root and from the names: `analysis_setup_f1123`, `baseline_hashes`, `case_facts_adr0737`, `case_facts_estimate_adr0812`, `case_facts_estimate_cgrid_adr0846`, `case_facts_estimate_files_adr0844`, `case_hashes_w48u`, `chain_w19c`, `chemistry`, `cosim_case_f444`, `cosim_service_f360`, `data_service_f447`, `data_units_adr0738`, `decomposition`, `des_tree`, `errors_catalogue_adr0730`, `f260_default_bits`, `f706_private_markers`, `f733_restart_second_function`, `f885_check_h_outer_record`, `f885_outer_fixed_points`, `f885_outer_stall`, `feature_registry_f1109`, `feature_registry_f1109_restore`, `feature_registry_f1110`, `feature_registry_f1111`, `feature_registry_f1112`, `feature_registry_f1113`, `feature_registry_f1140`, `feature_registry_f1230`, `inertia_inside_project_f1261`, `inflate_report`, `interpolate`, `mesh_preview_adr0732`, `mesh_quality`, `mixing_plane_algorithm_f1306`, `motion_outcomes_f1072`, `participation_checks_f1118`, `particle_run`, `physics_service`, `planar_pair_defaults_f1147`, `planar_pair_tools_f1147`, `postprocessing`, `restart_w19c`, `revolved_sector_w45b`, `rotor_walls_f1250`, `schema_defaults_f834`, `service_base_dir_w48j`, `service_poll_f834`, `service_tcp`, `session_journal_adr0735`, `settings_cas_adr0736`, `setup_warnings_w49j`, `sgs_tree`, `si_fan_rotor_f406`, `sliding_deforming_case_f1044`, `sliding_turned_axis_f1209`, `solid_case_cauchy_stress_f1011`, `solid_case_load_only_combined_f1122`, `solid_case_load_only_f1122`, `solid_case_load_only_rigid_f1122`, `solid_case_rigid_region_f1121`, `solid_case_shell_sections_f1040`, `solid_rigid_modes_f1080`, `sv301_service_w48z`, `tables`, `turb_models`, `udf`, `ui_byte_identity_adr0730`, `validate_case_faulty_cells_f1248`, `validate_case_mesh_topology_corrected_f1079`, `validate_case_mesh_topology_f1079`, `validate_case_mesh_topology_landing_f1079`, `validate_case_roots_f1264`, `validate_case_shell_default_bits_f1247`, `validate_case_shell_normals_corrected_f1247`, `validate_case_shell_normals_f1247`, `w35b_steady_guard`, `w48t_cylinder_spokes`, `workflow`, `zone_sources`.

**For the maintainer.** The three existing tests are not edited. With this patch on a copy all of their tests that are not ignored pass, with the recorded numbers as they are. Until it is applied they fail wherever F-1264 lands.

```diff
diff --git a/crates/rcfd-api/tests/participation_checks_f1118.rs b/crates/rcfd-api/tests/participation_checks_f1118.rs
index 27fb7387f..cc16ca9ef 100644
--- a/crates/rcfd-api/tests/participation_checks_f1118.rs
+++ b/crates/rcfd-api/tests/participation_checks_f1118.rs
@@ -906,7 +906,7 @@ const GENERATORS: [&str; 16] = [
     "box_3d",
 ];
 
-fn whole_report(text: &str, base: &Path, is_json: bool) -> Report {
+fn whole_report(text: &str, base: &Path, root: &Path, is_json: bool) -> Report {
     let v: Option<Value> = if is_json {
         serde_json::from_str(text).ok()
     } else {
@@ -917,7 +917,7 @@ fn whole_report(text: &str, base: &Path, is_json: bool) -> Report {
         is_json,
         solid: v.is_some_and(|v| v.get("materials").is_some()),
         base_dir: base,
-        root: base,
+        root,
         confine: &|_, _| Ok(()),
     })
 }
@@ -951,7 +951,8 @@ fn e1_clean_cases_keep_their_reports() {
     cases.sort();
     let of = |c: &PathBuf| {
         let json = c.extension().is_some_and(|x| x == "json");
-        whole_report(&std::fs::read_to_string(c).unwrap(), c.parent().unwrap(), json)
+        let base = c.parent().unwrap();
+        whole_report(&std::fs::read_to_string(c).unwrap(), base, base.parent().unwrap(), json)
     };
     let examples: Vec<Report> = cases.iter().map(of).collect();
     let seeds = here.join("tests/validate_case_mesh_topology_f1079");
@@ -960,7 +961,7 @@ fn e1_clean_cases_keep_their_reports() {
         .iter()
         .map(|n| {
             let text = std::fs::read_to_string(seeds.join(format!("cases/{n}.toml"))).unwrap();
-            whole_report(&text.replace("../meshes/", ""), &data, false)
+            whole_report(&text.replace("../meshes/", ""), &data, &data, false)
         })
         .collect();
     let generators: Vec<Report> = GENERATORS
@@ -969,7 +970,7 @@ fn e1_clean_cases_keep_their_reports() {
             let plane =
                 "\n[mixing_plane]\nenabled = true\nupstream_patch = \"plane_out\"\ndownstream_patch = \"plane_in\"\n";
             let more = if *g == "annulus_3d_stage" { plane } else { "" };
-            whole_report(&format!("[mesh]\ngenerator = \"{g}\"\n{more}"), &here, false)
+            whole_report(&format!("[mesh]\ngenerator = \"{g}\"\n{more}"), &here, &here, false)
         })
         .collect();
     let mut out = Vec::new();
diff --git a/crates/rcfd-api/tests/validate_case_shell_default_bits_f1247.rs b/crates/rcfd-api/tests/validate_case_shell_default_bits_f1247.rs
index 4ab1286b5..293601a28 100644
--- a/crates/rcfd-api/tests/validate_case_shell_default_bits_f1247.rs
+++ b/crates/rcfd-api/tests/validate_case_shell_default_bits_f1247.rs
@@ -118,7 +118,10 @@ fn b1_reports_of_clean_cases_keep_their_bytes() {
     cases.sort();
     let examples: Vec<Report> = cases
         .iter()
-        .map(|c| report(&std::fs::read_to_string(c).unwrap(), c.parent().unwrap(), &here))
+        .map(|c| {
+            let base = c.parent().unwrap();
+            report(&std::fs::read_to_string(c).unwrap(), base, base.parent().unwrap())
+        })
         .collect();
     println!("B1 {} example cases", examples.len());
     got.push(digest(&examples));
diff --git a/crates/rcfd-api/tests/validate_case_shell_normals_f1247.rs b/crates/rcfd-api/tests/validate_case_shell_normals_f1247.rs
index 50a113ca1..1ab98ad79 100644
--- a/crates/rcfd-api/tests/validate_case_shell_normals_f1247.rs
+++ b/crates/rcfd-api/tests/validate_case_shell_normals_f1247.rs
@@ -515,7 +515,7 @@ fn e1_the_shipped_meshes_have_none() {
     }
     let (mut built, mut found) = (0, 0);
     for (name, text, base) in &cases {
-        let r = report(text, base, base);
+        let r = report(text, base, base.parent().unwrap());
         let mesh = |d: &&Value| {
             let at = d["path"] == "mesh" || d["path"] == "mesh.file";
             at && (d["code"] == "VC110" || d["code"] == "VS110" || d["code"] == "VC100" || d["code"] == "VS100")
```

**For the lead: roadmap entries.** F-1264

> Status: done, with the three tests above waiting for the maintainer.

> Note: the proposal's, brought up to date with the correction.

F-1265

> Status: done, note unchanged.

Size (agent), actual: done; 1; 0; 0; 600000 (the bytes read are an estimate, not a count).
