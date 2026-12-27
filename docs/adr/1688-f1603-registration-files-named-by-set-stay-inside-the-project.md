# ADR 1688: F-1603 registration: a file that a `set` entry names stays inside the project

Status: **REGISTERED 2026-12-27, written before any code of F-1603 and before any run of its checks.** Results and changes go in
dated amendments at the end.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. It answers the brief
`docs/adr/briefs/f1603-set-files-inside-the-project.md` ([the brief](briefs/f1603-set-files-inside-the-project.md)) and follows `docs/process/agent-rules.md`
([the rules](../process/agent-rules.md)), version 10. Branch `set-files-confined`, base 56ed41d39. It is security work on the project
tools of this repository: a check that is added, none that is loosened.

Size (agent): done; 0; 0; 1; 300000

## The hole

`start_run` checks the case **file** before a run is queued (F-1034, [ADR 1250](1250-f1034-registration-landing-case-revisions-and-the-start-run-gate.md)): a
`mesh.file` outside the project is refused. Its `set` entries are applied later, by the solver, and nobody asks where they lead. So
`set: ["mesh.source=file", "mesh.file=\"../../other/secret.msh\""]` passes the check; the submission opens and hashes that file, `run.json`
holds its path, and the run reads it. [ADR 1303](1303-f1261-registration-the-solid-case-of-inertia-from-stays-inside-the-project.md) lists the keys that name files
and reports that a run started by the runner has no sandbox; it does not speak of `set`.

## Every key of a flow case that names a file or folder

From the schema (`crates/rcfd-api/src/schema.rs` and the modules it calls):

| Key | Read or written | In the rule |
|---|---|---|
| `mesh.file` | read when `mesh.source = "file"` | yes; for a `.recipe.json` also the recipe's `source.path` |
| `restart.from`, `restart.source_case` | read | yes (the second only when `restart.from` is set) |
| `chemistry.mechanism`, `chemistry.thermo` | read | yes |
| `tables.<name>.file`, `udf.<name>.file` | read | yes |
| `motions.<name>.inertia_from.solid_case` | read | yes |
| `solid.case` | read by the library entry; `rcfd run` refuses the case | yes |
| `output.directory` | written | yes; the runner gives `--out`, so a project run does not use it today |
| `particles.output_file` | written by library hooks only | yes |
| `chain.stages.<name>.set` | entries that may name any of the above | yes, each stage |

There are no include files and no keys for external surfaces in a flow case. Keys that end in `_profile`, `profile`, `plugin`, `_udf`
or `_table` hold names, not paths. A solid case takes no `set` (`start_run` refuses it).

## Every way in

| Way | What is asked |
|---|---|
| `start_run` with `case`, `new_case`, `dry_run`, a site | the entries of the call, before the case is checked, written or queued |
| `start_run` with `from_run` | the entries of the record, against its case snapshot, before the cost is estimated |
| `edit_case` | the settings of its `set`, before the file is written |
| `validate_case` and the check of `start_run` | the stages of a chain in the case file |
| studies: `design_create_study`, `design_evaluate`, `design_run_study`, `design_create_variant`, `design_run_operating_map` | parameters, the `set` of a condition, overrides and the points of a map, when the service has a root |
| `rcfd-runner start --set`, `rerun`, and everything above once more | `FsStore::write_run`, the one place where a run folder is made, before anything is hashed or written |

`rcfd run --set`, `rcfd check --set` and `rcfd study` by hand have no project and stay as they are. So does a service without a root.

## The rule

**D1. One place.** A module `files` of `rcfd-runner`, the lowest crate that all ways in share (`rcfd-api` and `rcfd-workspace` use it). It
holds the table above and one function: given the settings before and after the entries, the case's folder and the project's root, it
returns each file that the entries bring in and that lies outside, with its key and the reason.

**D2. "Brings in"** means: the value differs from that of the case as it was, or the key was not in use and now is (`mesh.source=file` over
a generator case that carries a `mesh.file`). What the case file itself names is left to the check of the case file; F-1264 (a run started
by the runner gets the project as its sandbox, ADR 1310, on a branch of its own) asks for all of it when the solver reads. The two do not
overlap: this rule refuses before anything is queued, F-1264 inside the run. Neither relies on the other.

**D3. Where a path leads** is judged by `case::outside_sandbox` (ADR 1303 D2, ADR 1374). Its body moves to `rcfd_project::paths::outside` without
a change, because `rcfd-runner` cannot call `rcfd-api`; the old name stays and calls it. So `..` is allowed when it stays inside, links and
junctions count where they lead, letter case is that of the file system, a missing file is judged by its folder, and a network or device
name is refused without being opened. The project folder itself is not a file, but naming it opens nothing outside and is not refused here.

**D4. Entries are read as widely as possible.** `mesh.file=x`, ` mesh.file = "x" `, `"mesh.file"="x"`, `mesh."file"=x`, `mesh={"source":"file","file":"x"}`
and a value that is not JSON all count as naming the file. Some of them the solver refuses as malformed; the rule does not depend on it.

**D5. The refusal** is code 1004 (refused) with `data.diagnostics[]`, `path` = the key (`chain.stages.<name>.set.<i>` for a stage), and a message
that names the file as the entry wrote it. It does not say whether the file exists. In the store it is an `InvalidData` error with the same
words, so `rcfd-runner start` ends with an error and no run folder. Studies report it as they report any setting that is refused.

## Checks, registered before the run

| Id | Part | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| S1 | a | `start_run` with `case`: every key of the table, named as `..`, as an absolute path and through a link: refused with 1004 at its key | all seeds | the task | all | none | CV |
| S2 | a | `mesh.file` in other letter case of an absolute path (Windows), quoted key, half-quoted key, white space, whole table, `mesh.source` alone, a recipe with an outside source | all seeds | the task | all | none | CV |
| S3 | a | for each seed of S1 and S2 the list of files of the project is the same before and after, `runs/` too | equal | the task | equal | none | CV |
| S4 | b | the same `mesh.file` with `new_case`, with `dry_run`, in a chain stage of an entry, and by `from_run` from a record changed by hand: refused, no new file | all seeds | the task | all | none | CV |
| S5 | b | `edit_case` with an outside `restart.from`: 1004, the case file keeps its bytes; `validate_case` of a case whose chain stage names an outside mesh: an error at the stage's entry | both | the task | both | none | CV |
| S6 | b | a condition, an override and a map point that name an outside mesh: an error that names `mesh.file`, and no study, variant or map file | all seeds | the task | all | none | CV |
| S7 | b | `FsStore::create_run` with the seeds of `mesh.file`: an error, and no `runs/` folder | all seeds | the task | all | none | CV |
| C1 | c | controls: files inside the project by `..`, by an absolute path and in other letter case (Windows); entries that name no file; an outside `mesh.file` of the case that an unrelated entry does not touch, in the store | none refused | D2, D3 | none | none | CV |
| C2 | c | the table against the schema: every string key of the flow schema whose name or description says file, folder, path or directory is in the table or in a list of exceptions with its reason | none missing | the table | none | none | CV |
| M1 | all | a planted fault: the store and `start_run` skip the rule; S1 fails | fails | the task | fails | none | CV |

Existing tests that hold the replies of `start_run`, the records of runs, `edit_case` and `validate_case` must pass without a change.

**Decision.** F-1603 is done when every row is met on the hosted runners on Windows and on Linux. A row that misses is reported with its
seed; no limit is changed.

## Not covered

- What a case **file** names, other than the entries of its chain: `restart.*` in a case file is still open until F-1264. So are the files that
  an inside `solid_case` or `source_case` names in turn.
- A link that is changed between the check and the reading; hard links.
- Sessions of the service (`settings.set`), which have their own check of `mesh.file` and `output.directory`.
- The file names a **solid** case writes (F-1265, F-1274).

## Follow-up of its own: a study does not notice that the contents of `mesh.file` changed

The fingerprint of a study holds the case's settings, so it holds the **name** of the mesh file and not what is in it. After the file is
replaced, a study with stored evaluations goes on as if nothing had changed. Adding the contents would change the stored fingerprint of every
present study with a file mesh, so it is not done here. A form that keeps them: `study.json` gains an optional `mesh_hash` beside `base.fingerprint`,
written for new studies only; a study that has it and finds another hash is refused with both; a study without it runs as today and says
that its mesh was not compared. Runs already record `mesh_hash`, so the adoption of a run by a study can compare it at once without any stored
fingerprint.

## Open questions for the maintainer

None.

## Amendment 1 (2026-12-27, with the code, before any run)

- `FILE_KEYS` in `crates/rcfd-runner/src/files.rs` is the table. The tests are `set_files_f1603.rs` in `rcfd-mcp` (S1 to S6, C1), `rcfd-runner`
  (S7, C1) and `rcfd-api` (C2). The planted fault is one patch: the rule gives no refusal at all, for all ways in, because the store alone
  would still stop a run.
- A recipe is opened (inside the project) to read its `source.path`; nothing outside is opened.
- A map with one point that names an outside file is refused as a whole, before any point runs. Until now such a point ran.
- An older run whose record holds an outside file in `set` is no longer rerun; the refusal names the key.

## Amendment 2 (2026-12-27, before its code and before any test ran)

**The hole, found by the review of pull request 1536.** The rule judged only the settings after all entries, and it reads an entry more widely
than the reader that hashes the mesh (`mesh::case_mesh`), which obeyed only the keys `mesh.source` and `mesh.file` written exactly so. With

    ["mesh.source=file", "mesh.file=../../out/m.msh", "mesh..file=../meshes/m.msh"]

the rule saw the inside file, and the store opened and hashed the outside one and wrote its path and hash into `run.json`. A later
`mesh={"source":"generator"}` and a key with quotes or white space hid it in the same way. The solver refuses some of these entries, but only
afterwards.

**D6. Every state counts.** The rule is asked after each entry, in the call and in the stages of a chain. An outside file that a later entry
replaces is refused too. A file is reported once at its key.

**D7. One reading.** The mesh path and hash of a run come from the same reading of the entries as the rule (`files::apply`), so the two cannot
differ again. For entries that the solver accepts the mesh of a record is what it was, except after `mesh={...}`, which the record ignored
and the solver obeyed.

**The other direction: what a reader obeys and the rule did not see.** The readers are `case_mesh` (the store and the estimate of the cost),
`chain::apply_set` (the solver, the plans, the dry run) and `Case::set` of the design tools. This was looked at by reading the code.

| Looked at | Found |
|---|---|
| an index into a list, `chain.stages.a.set.0=...` and `chain.sequence.0=...` | **a second hole**: the solver changes the element; the rule replaced the list by a table and then saw no stage. The rule now takes an index as the solver does |
| the format of the case text | **a third one**, for a case submitted by hand: the solver takes a text that starts with `{` as JSON and any other as TOML; the rule went by the file's ending, so a case it could not read counted as empty and `mesh.source=file` over an outside name of its own passed. It now tries the other format too |
| a recipe named with a trailing `/.` | **a fourth one**: the hash went by the last name of the path, the rule by the end of the text. Both now ask one function |
| duplicate keys in the JSON of a value | none: one parser, the last one counts for both. In TOML they are an error for both |
| keys in other letter case | none: every reader compares exactly; the solver refuses `Mesh.file` as unknown |
| a table name with a dot | none: the solver refuses the name, in a path, in a value and in the case file; the rule compares such a name as a whole |
| a whole table as a value | none: absent keys are the defaults for both, `mesh.source` is then not `file` |
| the design tools | none: they compare the settings trees themselves, before and after, and read files only of the last one |

New rows, registered now:

| Id | Part | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| S8 | a | in `start_run`: an outside `mesh.file` hidden by a later `mesh..file`, by a later `mesh={...}`, by a later key with quotes, by one with white space and by a plain later entry; a stage's entry changed by its index; an outside file of a stage replaced by the next entry | all refused at the key, each file once, no file changed | D6 | all | none | CV |
| S9 | b | the same five ways in the store; a TOML text in a `.json` case and a JSON text in a `.toml` case that name an outside mesh, with `mesh.source=file` | all refused, no `runs/` | D6 | all | none | CV |
| S10 | b | `case_mesh` after each of the five entries | the state of the rule | D7 | equal | none | CV |
| S11 | b | a recipe of an outside mesh named with a trailing `/.` | refused | D7 | refused | none | CV |
| M2 | all | planted fault: only the last state is judged; S8 fails | fails | the review | fails | none | CV |
