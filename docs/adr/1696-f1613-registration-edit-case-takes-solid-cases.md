# ADR 1696: F-1613 registration: edit_case takes solid cases

Status: **REGISTERED 2026-12-27, written before any code of F-1613 and before any run of its checks.** Results go in addenda at the end.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: [f1613-edit-solid-case](briefs/f1613-edit-solid-case.md). Rules: [agent-rules.md](../process/agent-rules.md), version 10. Base: the branch of F-1608 at e636c3c07 (D1 of ADR 1695), which stands on 94df1923e of main.

Size (agent): done; 0; 0; 0; 68246

Read: the files of the brief's reading list, the solid part of `validate_case.rs` and `SolidCase::parse_toml_in`.

## Where it stands

`edit_case` parses every file as a flow case, so a solid case is refused today whatever is set. `set_feature` already edits both kinds in the file's own lines.

## Design

- **D1.** A `.toml` file that `rcfd_runner::mesh::solid_case` names goes its own way after the common part (path, `base_hash`, empty `set`). Every other file goes the way it went.
- **D2.** The settings are placed by `case_text::apply_sets`, as for a flow case. The document of the new text must equal the document of the old one with the settings set; otherwise the edit is refused (1003) and the file is to be edited by hand.
- **D3.** The new text is checked by the check of `validate_case` (`check_revision`, as `new_case` does since F-1608). An error-level diagnostic refuses the edit with 1003. The message gives code, key, line and text of the first ten; `data.diagnostics` has them all within the text budget. The line is that of the edited text, which differs from the file only below a line that the edit adds.
- **D4.** Where the check says that a setting is unknown, the diagnostic and the message also give the three nearest names of that table. At the top level these include the tables that a solid case reads outside its first schema.
- **D5.** The file itself need not be valid before the edit, unlike a flow case: an edit may be what repairs it. A mesh file outside the project is refused by the check with 1003, not with 1004.
- **D6.** The reply has the keys of a flow case's and `kind: "solid"`. `values` and the journal's `changes` give the settings as the case reads them (a unit string in SI), or as written where the first schema does not hold them. There is no `mesh` object: the check has built the model. The accepted text is kept as one revision with its check.
- A name that is new under a table of named entries (`materials.stel`) makes a new entry, as it does in a flow case. If the check then refuses, the message says that the entry is new and names those that were there.
- The texts of the tool stay: ".toml or .json case file" is true, and "validated as set_setting does" was never exact for a file.

## Checks

New file `crates/rcfd-workspace/tests/edit_solid_case_f1613.rs`, in the pull request. The limits are those of the acceptance.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| A `materials.steel.youngs_modulus`, a load's vector and a setting not yet in the file, set in one call in a file with comments | the file is the text written out in the test, comments and other lines the same; `values` and `changes` give the old and new values; `validate_case`'s check says no error | acceptance | met | exact | code verification |
| B one edit | one new journal line of kind `edit` with the keys of a flow case's; one new revision with the file's bytes | acceptance | met | exact | code verification |
| C `dry_run`; a stale `base_hash` | `written` false with the hash that the real edit gives; 1200; the files of the project unchanged by both | acceptance | met | exact | code verification |
| D a wrong type, a constraint on a set that does not exist, a mesh file outside the project | 1003; a diagnostic at the key with the line written out in the test, both in the message; the files of the project unchanged | acceptance | met | exact | input refusal |
| E unknown settings: `materials.steel.youngs_modulu`, `nonlinea.steps`; a misspelt entry `constraints.clmp.set` on a set that does not exist | 1003; the nearest names begin with `youngs_modulus` and `nonlinear`; the message names `clamp`; the files unchanged | acceptance | met | exact | input refusal |
| F a flow case | the whole reply as text is the one written out in the test, without `kind`; the existing tests of `edit_case`, unedited, in the pull request: 0 failed | acceptance | met | exact | unchanged default output |
| G a file with an error, and the edit that repairs it | written | D5 | met | exact | code verification |

Mutation: the errors of the check are not asked before the file is written. D must fail. Committed as a patch.

## Decision rule

**done** when A to G hold in the pull request on every system it runs on and the mutation is caught; **partial** otherwise.

## Not covered

Removing a setting. A solid file whose materials table is missing: it is read as a flow case, as in the other tools. A misspelt entry name that makes a valid case is accepted.

For the lead: roadmap entries

- F-1613: the proposal is `docs/roadmap/proposals/1696-F-1613.json`; its status holds only after A to G and the mutation have run in the pull request.

## Amendment 1 (2026-12-27, before any run)

The lead read the code and accepted three choices, which are decisions now:

- **D7.** An edit may repair a solid file that is not valid before it.
- **D8.** A mesh file outside the project is refused with 1003 by the check, not with 1004.
- **D9.** The reply has `kind: "solid"` and no `mesh` object.

One addition:

- **D10.** An accepted edit, and a dry run, that makes an entry of a table of named entries gives `new_entries`: a line for each with its path and the names that were there. Without a new entry the key is absent. Which tables have named entries is read from the schemas, so the first entry of a table is told too.

The reason given was that `materials.stel.youngs_modulus` would leave an unused second material. By reading the code it is refused already, because a new material lacks its Poisson ratio, and a complete second material on the same elements is an overlap. The refusal names the new entry, and H checks that. `new_entries` is for the edits that pass.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| H `materials.stel.youngs_modulus` alone | 1003 with a diagnostic at `materials.stel.poisson_ratio`; the message says that `materials.stel` is new and the file has steel; the files unchanged | the lead's message | met | exact | input refusal |
| I a wanted new load, as a dry run and written; then an edit of that load | `new_entries` is the line written out in the test in both; absent in the third reply | the lead's message | met | exact | code verification |

**Done** needs H and I as well.
