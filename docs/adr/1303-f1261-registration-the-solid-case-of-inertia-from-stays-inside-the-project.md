# ADR 1303: F-1261 registration: the solid case of a motion's inertia_from stays inside the project

Status: **REGISTERED 2026-12-22, written before any code of F-1261 and before any run of its checks.** Results go in addenda at
the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief
`docs/adr/briefs/f1261-inertia-inside-project.md` ([the brief](briefs/f1261-inertia-inside-project.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. Branch `f1261-inertia-inside-project`, base
590cd5763, scratch folder `E:/projects/cfd/w49i-work/f1261-inertia-inside-project-scratch`.

Size (agent): done; 0; 0; 1; 250000

## The acceptance (from the brief), by clause

With a sandbox set (`Case::sandbox`): (a1) `motions.<name>.inertia_from.solid_case`, (a2) the mesh file and (a3) the superelement files of
that solid case are refused at the key when they lie outside the project, (b1) in `validate_case` and (b2) in a run, on at least two
seeded cases each; (c) the refusal does not quote the file's content; (d) a case inside the project, and a case without a sandbox, keep
their bytes.

## What was read

`crates/rcfd-api/src`: `case.rs` (`sandbox_contains`), `inertia_from.rs`, `motions.rs` (`system`), `solid_case.rs` and its modules (every
file read and write), `chemistry.rs`, `exprs.rs`, `udf.rs`, `restart.rs`, `chain.rs`, `inputs.rs`, `sim.rs` (the mesh file), `rotor_rules.rs`,
`analysis_setup.rs`, `service.rs` (`sandbox_path`, `check_case_paths`), `validate_case.rs` and its `participation_checks.rs`;
`crates/rcfd-io/src/recipe.rs`; `crates/rcfd-mcp/src/project.rs`, `solid.rs`; `crates/rcfd-workspace/src/meshes.rs`, `runs.rs`;
`crates/rcfd-runner/src/runner.rs`; [ADR 0128](0128-audit-fixes-runner-claude-project-tsstore-render-api.md) finding 16; [ADR 1301](1301-f1118-registration-checks-of-region-participation.md). No
external source.

## Every file key a flow or solid case can name

| Key | Read or written by | Confined by | State |
|---|---|---|---|
| `mesh.file` of a flow case | the mesh build | the callers: `Service::check_case_paths`, `Input::confine`, `resolve_mesh_file` | confined |
| `source.path` of a mesh recipe named there | `recipe::build` | plain components below the recipe's folder | confined by name; a link in that folder is followed (open) |
| the sidecar `<mesh.file>.import.json` | `rotor_rules` | `Input::confine` | confined |
| `chemistry.mechanism`, `chemistry.thermo`, `tables.<n>.file`, `udf.<n>.file` | their readers | `case::sandbox_contains` | confined (any `..` is refused) |
| `restart.from`, `restart.source_case` | `restart::apply_case` | nothing | open in the library; its only callers are `rcfd run` and its chain, which have no sandbox |
| `output.directory` | written | `Service::check_case_paths` | confined |
| **`motions.<n>.inertia_from.solid_case`** | `inertia_from::resolve` | nothing | **open: this item** |
| **`mesh.file`, `superelements.<n>.file` of that solid case** | `SolidCase::build` | nothing (VC264 confines the mesh for its own reading) | **open: this item** |
| `mesh.file`, `superelements.<n>.file` of a solid case itself | `SolidCase::build` | `Input::confine`; `in_sandbox` of the tools `solid_check`, `solid_run` | confined |
| `output.vtu`, `output.report`, `reduction.file`, `rotating.table` of a solid case | written by `solid_run` | `in_sandbox` | confined |
| `mass_properties.file`, `random_vibration.table`, `.stress_table` of a solid case | written by `solid_run` | nothing | open: a write, in another tool and other code; reported |
| the case files of a set-up file | `analysis_setup::check` | `Input::confine` | confined |

A project run (`start_run`) is the process `rcfd run` started by the runner, which sets no sandbox for any key. The acceptance is
about `Case::sandbox`; that a runner's process has none is reported, not changed.

## Design

**D1. One function.** `case::outside_sandbox(root, base, file) -> Option<String>`, beside `sandbox_contains`, gives the reason of a refusal.
`sandbox_contains` cannot serve as it is: it refuses every `..`, and a solid case in `cases/` names its mesh as `../meshes/x`, inside the
project, which works today and must keep its bytes (d). It also counts a missing file as inside, so its answer tells whether a file
outside exists. Its three users keep it and their bytes (its test holds it).

**D2. Path kinds**, decided by where the path leads:

| Kind | Decision |
|---|---|
| `..` | allowed when the path stays in the project, refused when it leaves it |
| absolute path | allowed inside the project, else refused |
| symbolic link or junction | its target decides: a link to a place outside is refused, one to a place inside is allowed |
| UNC, device and other verbatim prefixes (`\\server\share`, `\\.\`, `\\?\GLOBALROOT`) | refused by name, without opening them, unless the project lies on the same share |
| a path that differs only in case | what the file system says: the same file on Windows, another one where names are case-sensitive |
| a missing file | decided by its nearest existing folder, so inside it is the reader's "cannot read", and outside the refusal is the same as for a file that exists |
| a root that cannot be resolved | refused (as `sandbox_contains`) |

**D3. Reading.** `inertia_from::linked_case(dir, sandbox, file)` asks D1 for the solid case, loads it, and asks D1 for its `mesh.file` (when
`mesh.source` is `file`) and each `superelements.<n>.file`, before the build reads them. `resolve_in` is `resolve` with a sandbox;
`resolve` keeps its signature and passes none. `motions::system` passes `Case::sandbox`. VC264's `linked_solid` uses `linked_case` with the
project root, after its `confine`, which the older test of P9 holds.

**D4. The reply.** Each refusal is one diagnostic at `motions.<n>.inertia_from.solid_case`, the only key of the flow case that leads there: in
`validate_case` VC120, in a run the error of `Simulation::new`. Its message names the solid case, for its files the key in it, and the path
as the case writes it: `rotor.toml: mesh.file: file '../../x.msh' is outside the sandbox`. Nothing of a refused file is read.

**D5.** `docs/case-schema.md` gets one sentence at `inertia_from`.

These choices are taken on the maintainer's standing instruction (take the recommended option).

## Checks

Test `crates/rcfd-api/tests/inertia_inside_project_f1261.rs`: a folder with `project/` (`cases`, `solids`, `meshes`) and `outside/`. The flow case
is a solved rotor on the cylindrical-interface annulus. The seeds, two or more for each key: S1 the solid case by `../..`; S2 by
absolute path; S3 a file outside that is not TOML and holds a marker word; S4 the mesh by `../..`; S5 by absolute path; S6 a broken
mesh with the marker; S7 the superelement by `../..`; S8 by absolute path; S9 a broken part file with the marker.
The mutations and the base copy are the negative controls.

| Id | Clause | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| C1 | a1 to a3, b1, c | S1 to S9 in `validate_case`: exactly one error, VC120 at `motions.rotor.inertia_from.solid_case`, "outside the sandbox"; the marker nowhere in the report | 9 of 9; 0 | acceptance | met | exact | code verification |
| C2 | a1 to a3, b2, c | S1 to S9 in `Simulation::new` with `Case::sandbox`, and through the service with a root (`run.initialize`, error 1003): the same path, text and no marker | 9 of 9 each; 0 | acceptance | met | exact | code verification |
| C3 | D2 | path kinds: accepted: `..` inside, absolute inside, a junction or link to a folder inside, on Windows another case; refused: a link to a folder outside, a missing file outside with the text of one that exists, on Windows UNC with `\` and with `/` and `\\.\`; a missing file inside is "cannot read"; a root that does not resolve is refused | all | D2 | met | exact | code verification |
| C4 | D3 | VC264 with a `confine` that accepts all: S4 with an excluded set: 0; the same inside the project: 1 | 0; 1 | D3 | met | exact | code verification |
| E1 | d | three cases inside the project (solid case in the same folder; `../solids` with `../meshes`; with a superelement): digest of the `validate_case` reports, and of the fields and angle after 2 steps, against the digests recorded on the base | equal | acceptance; [tolerances](../process/tolerances.md), bit-identity | equal | exact | unchanged default output |
| E2 | d | without a sandbox, S1, S2, S4, S5, S7, S8 run and S3, S6, S9 are refused as before: digest of the inertia's effect (angle after 2 steps) and of the error texts, the folder's name taken out, against the base | equal | as E1 | equal | exact | unchanged default output |
| B1 | d | unedited: `baseline_hashes`, rcfd-api lib tests, the tests of F-1068, F-1069, F-1070, F-1118, F-616, F-1032's and F-405's in rcfd-mcp | pass | rule 3 | pass | exact | unchanged default output |
| Q1 | rule 7 | `fmt_check.py`, clippy `-D warnings` of rcfd-api, `docs_site` (once before the run, once in it), `roadmap_proposals.py check`, every tracked `*.mutation.patch` applies, `process_report.py --check` (only `docs/adr/index.md` may be not current) | as stated | the rules | met | exact | code verification |

**Mutations**, each on a `git archive` copy with a `CARGO_TARGET_DIR` of its own, run once:

| Id | Change | Must be caught by |
|---|---|---|
| MU1 | `motions::system` passes no sandbox | C1, C2 (committed as `inertia_inside_project_f1261.mutation.patch`) |
| MU2 | the solid case's mesh is not asked for | C1, C2 |
| MU3 | its superelements are not asked for | C1, C2 |
| MU4 | a missing file counts as inside | C3 |
| MU5 | any `..` is refused | C3, E1 |
| MU6 | `linked_solid` passes no sandbox | C4 |

That a UNC path is refused without being opened is not tested: the refusal looks the same either way.

### The registered run

Release, `CARGO_BUILD_JOBS=2`, `CARGO_TARGET_DIR` under the scratch folder. The digests of E1 and E2 are recorded first, on a copy of the base.
Then each test once, B1, Q1, the mutations, and one hosted gate read by the lead.

## Decision rule

**Done** if every row holds in the one run and every mutation is caught; else **partial**, with the misses named. A miss is recorded as a miss.
A faulty test set-up is amended openly without changing a limit, and the first test is kept as an ignored record.

## Not covered

Hard links; a link that is changed between the check and the reading; the open rows of the key table; a `region_motion` of a
dynamic mesh is not seeded, it takes the inertia through the same `motions::system`.

## Open questions for the maintainer

None.

## Addendum 1: results, 2026-12-22

The one registered run, on f6eea0227. `docs_site` had passed once before it.

| Id | Value | Limit | Verdict |
|---|---|---|---|
| C1 | 9 of 9 seeds: one error, VC120 at the key; marker 0 times | 9; 0 | met |
| C2 | `Simulation::new` 9 of 9, service (1003) 9 of 9; marker 0 times | 9 each; 0 | met |
| C3 | 6 kinds accepted, 7 refused, the 3 single statements hold | all | met |
| C4 | VC264: 0 outside, 1 inside | 0; 1 | met |
| E1 | 3 reports and 3 runs of 2 steps: digests equal to the base; 0 errors | equal | met |
| E2 | 6 run, 3 refused: digests of the runs and of the texts equal to the base | equal | met |
| B1 | `baseline_hashes` 3 passed, 1 ignored; rcfd-api lib 167 passed; 5 more rcfd-api and 3 rcfd-mcp test files pass; all unedited | pass | met |
| Q1 | formatting, clippy, `docs_site`, proposal, every tracked mutation patch applies; the process report fails on `docs/adr/index.md` only | as stated | met |

On the base copy the same test file shows the gap: the six readable seeds S1, S2, S4, S5, S7 and S8 ran with the file from outside, in
`validate_case` and in a run, and S6 quoted a word of the refused file. Before the digests were recorded, the flow mesh of the test was
changed (48 and 40 cells around, 3 radially), because the first one was refused by the interface check of ADR 0112; no limit changed. The
digests of the runs are asserted on Windows, where they were recorded, and only printed elsewhere.

Mutations: MU0 (none) passes; MU1 fails C1, C2 and C3; MU2 C1, C2 and C4; MU3 C1 and C2; MU4 C3; MU5 C3, C4 and E1; MU6 C4. 6 of 6 caught.

**Reported, not changed** (found by reading, not by a run): `solid_run` writes `mass_properties.file`, `random_vibration.table` and
`.stress_table` without asking the sandbox; a project run has no sandbox for any file key; `restart.*` is not confined in the library.

**Not run**: the integration suites as a whole, which are left to the hosted gate; its result is read by the lead.

Size (agent), actual: done; 0; 0; 0; 300000 (the bytes read are an estimate, not a count).

**Decision by the registered rule**: F-1261 **done**.

## For the lead: roadmap entries

F-1261:

> Status: done
> Note: ADR 1303, 2026-12-22, done: with Case::sandbox set, the solid case of motions.<n>.inertia_from, its mesh file and its superelement files are refused at inertia_from.solid_case when they lead outside the project, 9 of 9 seeds in validate_case (VC120) and in a run, no content quoted. Paths with .. or links that stay inside keep working; cases inside and cases without a sandbox keep their bytes. 6 of 6 mutations caught. Open: files solid_run writes, and project runs, which have no sandbox.

Follow-up, deps F-1261: solid_run asks the sandbox for every file it writes.

> Every limit not stated here is registered in the ADR before the run. The tool solid_run refuses with 1004 at the key, before anything is written, a mass_properties.file, random_vibration.table or random_vibration.stress_table that leads outside the root, on at least two seeded cases each; the list of output keys comes from one place in rcfd-api, and a test fails when an output key is missing from it; files inside the root keep their bytes.

Follow-up, deps F-1261: A project run keeps the files its case reads inside the project.

> Every limit not stated here is registered in the ADR before the run. A run started through the runner (start_run) has the project as its Case::sandbox: each file key of ADR 1303's table, with restart.from, restart.source_case and the source of a mesh recipe behind a link, is refused at its key when it leads outside the project, on at least two seeded cases per key; `rcfd run` started by hand without the option and cases inside the project keep their bytes.

## Addendum 2: correction to row Q1, 2026-12-22

The proposal check was run after Addendum 1 was written and does not pass yet: its one finding is `unknown-item: ADR 1303: F-1261 is not in
the roadmap`. The brief says that the lead enters the item under this number later. That part of Q1 is open until then and must be
repeated by the lead; every other part of Q1 is met as stated.
