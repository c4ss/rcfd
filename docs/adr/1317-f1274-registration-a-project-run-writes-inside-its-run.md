# ADR 1317: F-1274 registration: a project run writes inside its run's folder

Status: **REGISTERED 2026-12-22, written before any code of F-1274 and before any run of its checks.** Results go in addenda at the end;
nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief
`docs/adr/briefs/f1274-project-run-writes-inside.md` ([the brief](briefs/f1274-project-run-writes-inside.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1274-project-run-writes-inside`, base
1da1015d4, scratch folder `E:/projects/cfd/w49i-work/f1274-project-run-writes-inside-scratch`.

Size (agent): done; 0; 0; 0; 350000

## The acceptance (from the brief), by clause

(a) A run of a solid case started through the runner refuses, at the key and before the solve, every file of `solid_case::OUTPUT_KEYS` that
leads outside the run's output folder, on at least two seeded cases for each key such a run writes; (b) solid cases whose names stay inside, and
`rcfd-solid-run` started by hand without the option, keep their bytes. From the brief: (c) every file that a project run of a flow case can
write by a name taken from the case or its options is listed with where it can lead, and those that leave the run's folder are closed in the
same way or reported; (d) `validate_case` accepts a `mesh.file` behind a link that stays inside, as a run does; (e) `rcfd check --inputs`
lists the solid case of `inertia_from` with its mesh and superelement files, each file once, sizes and hashes as for the others, so that a
site run carries them.

## What was read

rcfd-workspace: `solid_run.rs`, `meshes.rs`. rcfd-api: `solid_case.rs` (`OUTPUT_KEYS`, `output_files`, the writers), `case.rs`, `inputs.rs`,
`inertia_from.rs`, `chain.rs`, `runctl.rs`, `fieldstore.rs`, `postproc.rs`, `motion_history.rs`, `particle_run.rs`, `sim.rs` (`Simulation::new`),
`validate_case.rs`. rcfd-cli: `main.rs` (`cmd_run`), `cmd_w19c.rs`. rcfd-runner: `runner.rs`, `site/remote.rs`, `site/agent.rs`. rcfd-mcp:
`project.rs`, `solid.rs`. Every `fs::write`, `File::create`, `OpenOptions` and `create_dir_all` of the library crates was searched. The file list and
`revisions.rs` of branch `f1034-land`. No external source.

**A solid run** writes `output.vtu` and `output.report`, each joined to `--out` and not asked. The other five keys are not written by a project
run, or the run is refused later ([ADR 0840](0840-f990-registration-structural-runs-in-a-project.md)).

**A flow run.** The runner gives `--out`, `--store-dir`, `--status-file`, the stop and pause files, all in the run's folder. With `--out`,
`output.directory` is not used. What is then written:

| File | Name from | Can it leave |
|---|---|---|
| `solution.vtu`, `monitors.json`, `.csv`, `report.html`, `chemistry.json`, `restart.rcfd`, `particle*.*`, `motions/summary.json`, `snapshots/snapshot_<n>.vtu`, `particles_<n>.vtp`, the field store | fixed, or a number | no |
| `motions/<motion>.csv` | `[motions.<name>]` | yes: joining an absolute name replaces the folder |
| `<stage>/...` of a chain (all its files) | `[chain.stages.<name>]` | yes: absolute, or `..` |
| `sample_<name>.csv` | `[postprocessing.samples.<name>]` | by `x/../../..`, if a name with dots gets through the settings tree (their paths are split at dots); the base run will say |
| `wall_<patch>.vtp` | the wall patches of the mesh, which a mesh file names | by `x/../../..` in a mesh file |
| `particles.output_file` | the key | not written by a run (library hooks only) |

## Design

**D1. The rule is about the name alone.** `rcfd_api::case::leads_outside(name)`: the name, as joined to the output folder, has a drive, a root, or a
`..` that climbs above the folder. `sub/../x.vtu` stays inside. An absolute name is always refused: the folder of a run is made at its submit, so
no case can name it. No link is asked, because the folder is new and no name in a case makes a link. So the pre-launch check, which has
no `--out`, and the run give the same answer. `../x` is refused too although it is still in `runs/<id>`: there lie the run's own records
(`status.json`, `run.json`).

**D2. No new option.** `--root` of ADR 1310 already marks a project run in `rcfd run` and `rcfd-solid-run`; it now also confines the names of the
files written. Without it nothing changes.

**D3. Solid.** `SolidCase::outputs_outside()` gives a diagnostic at the key for each of `output_files()` that leads outside, all seven keys, so a key
that a project run writes later is covered. `rcfd-solid-run` asks it in `load`, before the build.

**D4. Flow.** Under `Case::sandbox`, `Simulation::new` refuses the names of the table: `motions.<name>`, `chain.stages.<name>` (the stages of the
sequence), `postprocessing.samples.<name>` before the mesh is built, and the patches at `postprocessing.derived` once the mesh is known. The
chain of `rcfd run` asks before its first stage. The run service and `rcfd-mcp --root` set the same sandbox and refuse the same names.

**D5. The words** are "leads outside the run's output folder", not "outside the sandbox", so that the runner does not add its advice to import a mesh.

**D6. Links.** `validate_case` keeps `resolve_mesh_file`; what that refuses is accepted when the file exists, is not the project folder itself, and the
rule of a run (`outside_sandbox`) finds it inside. One function in `meshes.rs`. Other users of `resolve_mesh_file` are not changed.

**D7. Inputs.** After the present entries, `case_inputs` lists for each motion `motions.<n>.inertia_from.solid_case`, then
`motions.<n>.inertia_from.solid_case:mesh.file` and `...:superelements.<name>.file`, written relative to the flow case so that a site places them where the
solid case looks. A file already listed is not listed again. A solid case outside the sandbox is listed and not opened. `inertia_from::files_outside`
and this list use one function for the files a solid case reads.

**Where F-1034 meets this.** That branch moves `validate_case`'s `confine` from `rcfd-mcp/src/project.rs` to `rcfd-workspace/src/revisions.rs`
(`check`). The landing takes its side of `project.rs` and calls D6's function in `check` instead of `resolve_mesh_file`. It also touches `sim.rs`, elsewhere.

These choices are taken on the maintainer's standing instruction (take the recommended option).

## Checks

Test `crates/rcfd-mcp/tests/project_outputs_f1274.rs`, with a folder that holds `project/` and `outside/`; runs are started with the runner's client.

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| W1 | a | solid seeds through the runner: `output.vtu` and `output.report` each by `../`, by a longer `..` path, by `x/../../` and by absolute path; the five other keys each by `../` and absolute: `failed`, the reason names the key and "outside the run's output folder" and not `import_mesh`, no `launched` event | 18 of 18 | acceptance | met | exact | code verification |
| W2 | a, c | with `mem_mb` (no pre-launch check) one seed each of `output.vtu`, `output.report`, a motion, a stage: `failed`, the same words, step 0 | 4 of 4 | acceptance | met | exact | code verification |
| W3 | c | flow seeds, two each of a motion, a stage, a sample, a patch of a mesh file: as W1, at the keys of D4 | 8 of 8 | brief | met | exact | code verification |
| W4 | a, c | after W1 to W3 the test's folder outside `project/runs` and `.rcfd` holds the same files with the same bytes, and no refused run has a file by a name of its case | equal | acceptance | met | exact | code verification |
| L1 | d | `validate_case` on a flow `mesh.file`, a solid `mesh.file` and a superelement file behind a link that stays inside: no error at the key; the two mesh cases run to `finished`; the same three behind a link that leads outside: an error at the key | 6 of 6, 2 of 2 | brief | met | exact | code verification |
| I1 | e | `rcfd check --inputs --root` on a case with two motions that name one solid case with a mesh file and a superelement file: the three files, each once, with the hash and bytes of `filehash`; a solid case outside: exit 3 at the key and nothing of its content listed | all | brief | met | exact | code verification |
| E1 | b | solid and flow controls through the runner, names inside (plain, and `sub/../name` where Windows and Linux both take it): digest of `output/`, against the base | equal | acceptance; [tolerances](../process/tolerances.md), bit-identity | equal | exact | unchanged default output |
| E2 | b | by hand without `--root`, seeds of W1 (`output.vtu`, `output.report`) and W3 (motion, stage) that lead to a folder of the test: they write there; digest against the base | equal | acceptance | equal | exact | unchanged default output |

Test `crates/rcfd-runner/tests/site_inertia_f1274.rs`:

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| S1 | e | a run on the tests' `exec` site of a case whose `inertia_from` names a solid case with a mesh file: `finished`, and `solution.vtu` and the motion's history equal the local run's | equal bytes | brief | met | exact | code verification |

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| B1 | b | unedited: the lib tests of rcfd-api, rcfd-runner, rcfd-workspace, rcfd-mcp; `baseline_hashes`; the tests of ADR 1310, of chains, samples, motions, `inertia_from`, `validate_case`, `solid_run`, structural and project runs, run records, sites, `check --inputs` | pass, or fail the same way on the base | rule 3 | pass | exact | unchanged default output |
| Q1 | rule 7 | `fmt_check.py` and clippy `-D warnings` of the touched crates, `docs_site`, the proposal, every tracked `*.mutation.patch` applies, `process_report.py --check` (only `docs/adr/index.md` may be not current) | as stated | the rules | met | exact | code verification |

**Mutations**, on a `git archive` copy with a `CARGO_TARGET_DIR` of its own, run once:

| Id | Change | Must be caught by |
|---|---|---|
| MU1 | the solid driver does not ask for its outputs | W1 (committed as `project_outputs_f1274.mutation.patch`) |
| MU2 | the rule counts no `..` | W1, W3 |
| MU3 | the rule lets an absolute name through | W1, W3 |
| MU4 | the chain of `rcfd run` does not ask | W2 |
| MU5 | the patches are not asked | W3 |
| MU6 | `validate_case` follows no link again | L1 |
| MU7 | the files of the solid case are not listed | I1, S1 (committed as `site_inertia_f1274.mutation.patch`) |
| MU8 | a file already listed is listed again | I1 |

### The registered run

Release, `CARGO_BUILD_JOBS=2`, `CARGO_TARGET_DIR` under the scratch folder, written with `\`. The digests are recorded first, on a copy of the base,
which is also the negative control of W1 to W4, L1, I1 and S1. Then each test once, B1, Q1, the mutations, and one hosted gate read by the lead.

## Decision rule

F-1274 is **done** if every check holds in the one run and MU1 to MU8 are caught; else **partial**, with the misses named. A miss is recorded as a
miss. A faulty test set-up is amended openly without changing a limit, and the first test is kept as an ignored record.

## Not covered

Names of Windows devices (`NUL`, `COM1`) and alternate streams; two names that differ in case only; a solid case that `validate_case` accepts
although its output names lead outside the run's folder (the tool `solid_run` may write there, so it is no error of the case); files named by options that a person
gives by hand; a site whose own engine is older.

## Open questions for the maintainer

None.

## Amendment 1 (2026-12-22, before the registered run)

The tests were written and run on a copy of the base commit, for the digests and as their negative control. No limit is changed.

- **No flow name can leave the run's folder already on the base, so D4 is not built.** The names of motions, stages and samples are names of
  settings objects, and the settings refuse every such name with another character than letters, digits, `_` and `-` (`valid_name` in
  `rcfd-core/src/settings.rs`: "invalid object name"). My table above took the joins for reachable. A wall patch can have any name in a mesh file, but wall files
  exist for the incompressible solvers only, and these refuse a patch without a `boundaries` entry ("no boundary condition for mesh patch"), whose
  name follows the same rule. W3 and the flow rows of W2 stay with their 8 seeds and hold these two refusals: the key is `motions`, `chain.stages`,
  `postprocessing.samples` or `boundaries.<patch>`, and the words are those two. W2 gets a fifth row, a patch. The rest of the rows is as registered.
- So `Simulation::new`, the chain and the service are unchanged, and nothing meets F-1034 in `sim.rs`. D1's rule is private to `solid_case.rs`.
- E2: no flow name leads outside by hand either. Its four runs are `output.vtu` and `output.report`, each by `..` and by absolute path.
- E1: the stage is `st-a`, because `/` is no character of a name.
- MU2 and MU3 can be caught by W1 only. MU4 becomes: the settings accept any object name; MU5: a patch without a condition is accepted; both must be
  caught by W3. MU9 is added: a solid case outside the sandbox is opened; I1 must catch it.
- The second motion of I1 moves `stator`: two motions cannot move one region.
- On the base: 8 of 8 seeds of `output.vtu` and `output.report` write outside the output folder, 4 of them outside the project; the cases with
  `mass_properties.file` run and write no such file; L1 refuses the three files behind the inside link; `check --inputs` lists nothing for I1; the site
  run of S1 fails because the solid case is not there.
- Recorded, twice the same: E1 0x71b83afcae392b80, E2 0xdcac24429a971620.
- Found beside it, not part of this item: a chain whose last stage does not converge and is accepted (`allow_unconverged`) ends with exit 0, and the runner
  records the run as `failed` ("the solver reported 'not_converged' (exit 5) but the process exited with 0").

## Amendment 2 (2026-12-22, before the registered run)

The branch takes in f1264-project-run-sandbox at 2748ed072 (ADR 1310 addenda 2 and 3, with f1306-approved-edits): the root of a run is now the nearest folder upwards with
`rcfd-project.json`. Read against the rows, nothing built; no row and no limit changes:

- W1, W2, W4, E1: the rule of the written names is about the run's output folder and asks no root. The tests' `project/` holds a manifest, so its root is what it was; `outside/` lies beside it.
- L1: `validate_case` takes the workspace's folder, which always has the manifest, and the run now finds the same folder. The two still agree.
- I1 gives `--root` itself.
- S1: `list_inputs` takes the new root. A site places the files below `<mirror>/inputs/<id>`, inside the mirror's folder, with or without a manifest there.
- E1, E2: the added key `response` (F-565) is in reports of `[random_vibration]` only, which no control has; the two recorded digests stay.

B1 also runs `root_from_subfolder_f1264`, `validate_case_roots_f1264`, `approved_keys_f1306`, `mixing_plane_algorithm_f1306`, `feature_registry_f1230` and `solid_case_nl_transient_f1142`. Three
tests are expected to fail until the maintainer answers on the patch of ADR 1310 addendum 3: `validate_case_shell_default_bits_f1247` (b1), `validate_case_shell_normals_f1247` (e1),
`participation_checks_f1118` (e1). The hosted gate is one for F-1264, F-1265 and F-1274.

## Addendum 1: results (2026-12-22)

One registered run at c70e3cda9 (Windows, release, 2 build jobs, 3 test threads); no time limit was missed, nothing repeated.

| Id | Measured | Limit | |
|---|---|---|---|
| W1 | 18 of 18 solid seeds `failed` at the key before a launch | 18 of 18 | met |
| W2 | 5 of 5 with `mem_mb` (four and the patch of amendment 1): `failed` at step 0 | 5 of 5 | met |
| W3 | 8 of 8 flow seeds, by the settings' "invalid object name" and "no boundary condition for mesh patch" | 8 of 8 | met |
| W4 | 29 files before, 29 after, the same bytes; no file in the runs by a name of a case | equal | met |
| L1 | 3 of 3 accepted inside, 3 of 3 refused outside; 2 of 2 runs `finished` | 6 of 6, 2 of 2 | met |
| I1 | three files, each once, hash and bytes of `filehash`; outside: exit 3 at the key, one entry, not opened | all | met |
| E1 | 0x71b83afcae392b80, 7 controls | the base's | met |
| E2 | 0xdcac24429a971620, 4 runs by hand | the base's | met |
| S1 | site and local run `finished`; `solution.vtu` 102106 bytes and `motions/rotor.csv` 465 bytes equal | equal | met |
| B1 | 703 passed over the library tests, rcfd-api, rcfd-runner (all), rcfd-cli, rcfd-workspace, rcfd-mcp; 3 failed: the three tests named in amendment 2, not of this item | pass, or known | met but for those three |
| Q1 | formatting and clippy clean; `docs_site` passes; 408 of 408 mutation patches apply; `process_report.py --check` fails for `docs/adr/index.md` only | as stated | met |

**Mutations**, on a copy with its own target folder; the unchanged copy passes. 9 of 9 caught, each by the test registered for it:

| Id | Caught by |
|---|---|
| MU1 | W1 18 of 18, W2, W4 |
| MU2 | W1, the eleven seeds with `..`, W2, W4 |
| MU3 | W1, the seven absolute seeds, W4 |
| MU4 | W3 motions, stages, samples; W2, W4 (files written beside the project) |
| MU5 | W3 both patches, W2, W4 |
| MU6 | L1, the three files behind the inside link |
| MU7 | I1, S1 |
| MU8 | I1 |
| MU9 | I1, the solid case outside |

**What this changes for a person.** A solid project run whose `output.vtu` or `output.report` names a place outside its run now fails at once with the key; it wrote there before. By hand nothing
changes. `validate_case` accepts a mesh behind a link that stays inside. `rcfd check --inputs` lists the solid case of `inertia_from` and its files, and a site run carries them.

**Deviations** from the registration: amendments 1 and 2. The table of the registration is wrong where it says that flow names can leave the folder; amendment 1 has the correction. The hosted gate has not been
started; the lead says when.

**For the lead: roadmap entries.** F-1274

> Status: done, if the hosted gate shows no failure but the three tests that wait for the maintainer (ADR 1310 addendum 3).

> Note: the proposal's.

At the landing of F-1034, `check` in `rcfd-workspace/src/revisions.rs` must call `meshes::confine_as_run` instead of `resolve_mesh_file`; L1 fails if it does not.

New item, found beside this one: a chain whose last stage is not converged and accepted is recorded as `failed` (proposal, follow-up).

Size (agent), actual: done; 2; 0; 0; 500000 (the bytes read are an estimate, not a count).
