# ADR 1809: F-1753 registration: edit_case adds tables and entries, and a refusal names only what cannot be written

Status: **REGISTERED 2027-01-01, written before any code of F-1753 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Rules: [agent-rules.md](../process/agent-rules.md), version 10. Base: 0aa8bebe6 of main with the branch of F-1613 (ADR 1696) merged in; the two items land in one request.

Size (agent): done; 0; 0; 0; 90000

Read: ADR 0830, 0834, 0835, 1360, 1596 and 1696; `write.rs`, `edit_solid.rs`, `set_feature.rs` and `unread.rs` of `rcfd-workspace`; `case.rs`, `case_text.rs` and `feature_toggle.rs` of `rcfd-api`; `settings.rs` of `rcfd-core`.

## The problem

A user wanted to add two reports and the table `solver.wall_loads` to a finished case, together with new plain values. What main does, by reading the code:

| `set` | main |
| --- | --- |
| `reports.new.type`, `reports.new.patches`: the fields one by one | works; the table goes to the end of the file |
| `reports.new = {...}` | refused: "settings path not found" |
| `solver.wall_loads.stress` | works; the table goes to the end of the file |
| `solver.wall_loads = {...}` | works, as an inline table on one line of `[solver]` |
| `reports = {...}`, the entries that are there and a new one | refused; the message names every setting of the call, without saying which one is the obstacle |

Nothing tells the user of the first row.

## Design

- **D1, a new entry as one value.** `reports.new = {...}` makes the entry, as its fields one by one do. The schema decides whether the table takes named entries and whether the name and the fields are allowed.
- **D2, own tables.** A table given as a value that the file does not have is written as `[a.b]` with one line for each setting; a table in it becomes a table of its own.
- **D3, the place.** A new table goes behind the last table of its nearest kin: below the same parent, else below the same grandparent, and so on. With no kin it goes to the end of the file, as now. A comment block directly above the next header stays with that header. This also holds for the fields one by one.
- **D4, the rest of the file** is the same byte for byte. A new table has the line ends of the file.
- **D5, a table that is there.** A table given as a value is compared with the file's: only settings that differ are written, new ones are added. If the value leaves out a setting that the file has, it is refused, since that would take the setting out. A table written inline on one line is replaced on its line, as now.
- **D6, the refusal.** Each setting is tried by itself. The message names only the settings that cannot be written, each with its reason, the line, and what would work where something does. It says that nothing was written, and which of the other settings could be. All or nothing, as now. `data.settings` has the refused ones, `data.reasons` the reasons, `data.writable` the others. Several settings that the schema refuses are all named; one alone gives the message it gives now.
- **D7, lines inside a value** written over several lines are not read as headers or settings. Until now a row of numbers in a list could pass for a header, and the edit of another setting was then refused.
- **D8, told.** `new_entries` of ADR 1696 (D10) is given for flow cases too, when an edit makes an entry. Without one the reply is as it was.
- **D9, solid cases** use the same code for D1 to D8. The check of `validate_case` decides before the write (ADR 1696, D3). A flow case is checked as now: it is read and its settings are checked together.
- **D10, a repair of F-1613.** Its branch is older than ADR 1596 (E4) and ADR 1688. An edit of a solid case now asks before it replaces an unread change of the person, and does not name a new file outside the project.
- **D11.** The description of the tool stays as it is. The hints are in the answers.

## Checks

New test files `case_place_f1753.rs` in `rcfd-api` and `edit_case_new_entries_f1753.rs` in `rcfd-workspace`. The expected files are written out in the tests.

| Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- |
| A one call on a flow case with comments: two new reports and `solver.wall_loads` as values, the title and the iterations | the file is the text written out; `new_entries` names both reports and those that were there | the complaint; D1 to D4, D8 | equal | exact | code verification |
| B the whole table `reports` as a value with the entries of the file and a new one; the same with one of its numbers changed | the text written out | D5 | equal | exact | code verification |
| C the fields one by one give the same file as the value | equal | D1, D3 | equal | exact | code verification |
| D refused, every file of the project unchanged: a value over several lines with two plain ones; a table that leaves out an entry; a setting in an inline table; a null inside a table | 1003; `data.settings` has only the refused ones, the message their reasons and the names of the others, and "nothing was written" | D6 | met | exact | input refusal |
| E refused by the schema: an unknown field in a new entry, a name that is not allowed, an entry in a table without named entries, two bad settings at once | 1003, each named; the files unchanged | D1, D6 | met | exact | input refusal |
| F a solid case: a new load, a new constraint and a plain value in one call; the same load on a set that does not exist | the text written out, `new_entries`; 1003 at the key, the files unchanged | D9 | equal | exact | code verification |
| G places: no kin; only a grandparent; a comment block above the next header; a file without a last line end; line ends of Windows; a list over several lines with rows in the table | the texts written out | D3, D4, D7 | equal | exact | code verification |
| H 400 edits of generated files with comments, in a fixed order of random numbers: the lines of the old file without the changed ones are all in the new file, in their order; the document is the one wanted | all | D4 | all | exact | code verification |
| I an unread change of the person in a solid case | refused as for a flow case | D10 | met | exact | input refusal |
| J the tests of ADR 1696 and every existing test, unedited | 0 failed | rule 3 | 0 | exact | unchanged default output |

Planted faults: a new table also rewrites a line elsewhere in the file (it loses the comment of the first setting), which the comparison of documents cannot see: A must fail. The refusal names every setting of the call: D must fail.

**Decision rule.** Done when A to J hold on every system the pull request runs on and both faults are caught; partial otherwise.

## Not covered

- Taking an entry out. The lines of a table are easy to find, but not which comments belong to it, and the tool has no word for it: `null` is not a value of TOML. The refusal says so.
- Settings that the file writes with dotted keys (`a.b = 1`) get no neighbour; the refusal says so.
- A new boundary with a name that the mesh does not have is written, as now with its fields one by one; `validate_case` and the start of a run say it.

For the lead: roadmap entries

- F-1753: the proposal is `docs/roadmap/proposals/1809-F-1753.json`, F-1613 that of ADR 1696; they hold only after the checks have run in the pull request.

## Amendment 1, 2027-01-01: check D of ADR 1696 asked for something else than it says

Written after the runs 53063170489 (Windows) and 53065978404 (planted faults) on cc67369c4. Of 154 tests one failed, `d_an_edit_that_makes_an_error_is_refused_with_key_and_line` of F-1613, which had never run before; it stopped the second run before any fault was planted.

- **Cause:** the third part of that test turned the bar, whose mesh is made from `element`, `lengths` and `divisions`, into one that reads a file outside the project. Those three keys do not go with a file, and the check says so first, each with its key and line. The edit was refused and no file changed, but not because of the place of the file. F-1613's own base has the same code, so neither this item nor the merge of main is the cause.
- **Changed:** only this part of the test. It now starts from a case that reads its mesh from a file, and asks for the refusal at `mesh.file`, its line and the reason. The limit of D in ADR 1696 stays.
- **Found with it, not covered:** `edit_case` cannot turn a made mesh into one from a file, since that takes settings out.

## Addendum 1, 2027-01-01: results

On 0fec8a41c, which has main 7744426ae: 53070133752 (Windows) and 53070136639 (Linux), 27 test files with the two new ones, that of F-1613 and those of the tools that write cases; 53070139599 (Windows) for the planted faults.

| Check | Limit | Windows | Linux |
| --- | --- | --- | --- |
| A to I | as registered | met | met |
| J the tests of ADR 1696 and the existing tests of these files | 0 failed | 0 of 154, 18 ignored as before | 0 of 154, 18 ignored as before |

The three faults are caught, each by the line that is meant for it: a comment lost elsewhere in the file by the comparison of the whole text in A; a refusal that names every setting by `data.settings` in D; a solid case written without its check by the refusal that does not come in D of ADR 1696.

**Partial** until the pull request has run the whole list (J).
