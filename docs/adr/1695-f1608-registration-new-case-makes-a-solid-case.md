# ADR 1695: F-1608 registration: new_case makes a solid case

Status: **REGISTERED 2026-12-27, written before any code of F-1608 and before any run of its checks.** Results go in addenda at the end.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: [f1608-new-solid-case](briefs/f1608-new-solid-case.md). Rules: [agent-rules.md](../process/agent-rules.md), version 10. Base: 94df1923e (origin/main).

Size (agent): done; 0; 0; 0; 200000

Read: the files of the brief's reading list, `validate_case.rs` (the solid check) and `cases.rs` (`create_by`).

## Where it stands

`prepare_case` reads every source as a flow case. The project already tells the two kinds apart by one rule, `rcfd_runner::mesh::solid_case`: a TOML text with a table of materials, which no flow case has. So a text that this rule names is refused today in every case, and taking it changes no call that succeeds now.

## Design

- **D1.** For `toml` and `copy`, a text that the rule names is checked by `revisions::check`, the check of `validate_case` and of `start_run`, as the file it would become. With an error-level diagnostic the call is refused (1003) and nothing is written: the message names code, path and text of the first ten, `data.diagnostics` has them as `validate_case` gives them. Warnings do not refuse.
- **D2.** Writing, the refusal of a taken name, the journal line `case_created` and the kept revision are the code of the flow cases. The answer has `kind: "solid"` beside its other keys. The answer of a flow case has no new key.
- **D3.** `start_run` with a `new_case` that is solid goes on as `start_run` with a solid case file does: no plan, and refused with `set`, `store` `plan`, `run_time`, `dry_run`, `continue_from`, `max_steps` or `site`, before anything is written. The check of D1 is the one that is stored with the revision; it is made once. In a project with a budget the run is admitted before the case is written, as for a flow case.
- **D4.** Out: `settings`, because a solid case file is TOML only and its reader takes no JSON; `example` and `template`, because none of the shipped ones is a solid case. None of the three is free.
- The texts of the tools stay. "TOML text" and "a copy of a project case" are true of both kinds.

## Checks

New file `crates/rcfd-mcp/tests/new_solid_case_f1608.rs`, through the `rcfd-mcp` program with the real runner, in the pull request. The limits are those of the brief's acceptance.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| A `new_case` with the TOML of a static bar | the file has the bytes of the text; the answer is the seven values written out in the test, `kind` one of them; the journal line has the keys of a flow case's line; `validate_case` of the file says solid and ok | acceptance 1 | met | exact | code verification |
| B a second case of that name; a name taken in another letter case | refused with 1004, the file unchanged | acceptance 1 | met | exact | input refusal |
| C `copy` of that case | the same bytes under the new name, `from` names the source, `kind` solid | acceptance 2 | met | exact | code verification |
| D seeds: an unknown key; a constraint on a set that does not exist; `mesh.file` outside the project; a copy of a file with an error | 1003; a diagnostic at the key, the same list as `validate_case` gives for the file; the files of the project are the same before and after | acceptance 1 and 2 | met | exact | input refusal |
| E `start_run` with `new_case` | the run finishes, its report equals the library's own but for paths, `list_runs` has it with the case, the answer's `created` is that of `new_case` | acceptance 3 | met | exact | code verification |
| F `start_run` with `new_case` and `set`, and with an error in the case | refused, the files of the project unchanged | acceptance 2 and 3 | met | exact | input refusal |
| G a flow case by `toml` | the whole answer as text is the one written out in the test, without `kind`; the file has the bytes of the text | acceptance 4 | met | exact | unchanged default output |
| H the existing tests of `new_case` and `start_run` and the golden of the tool list, unedited, in the pull request | 0 failed | acceptance 4 | 0 | exact | unchanged default output |

Mutation: the errors of the check are not asked before the case is written. D must fail. Committed as a patch (acceptance 5).

## Decision rule

**done** when A to H hold in the pull request on every system it runs on and the mutation is caught; **partial** otherwise.

## Not covered

A solid text whose materials table is missing: it is read as a flow case, as in the other tools. `edit_case` of a solid case.

For the lead: roadmap entries

- F-1608: the proposal is `docs/roadmap/proposals/1695-F-1608.json`; its status holds only after A to H and the mutation have run in the pull request.
