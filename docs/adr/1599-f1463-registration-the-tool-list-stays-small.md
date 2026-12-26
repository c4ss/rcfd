# ADR 1599: F-1463 registration: the tool list stays small enough to be read and found

Status: **REGISTERED 2026-12-26, written before any code of F-1463 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1463-tool-list-size.md` ([the brief](briefs/f1463-tool-list-size.md)). Rules: `docs/process/agent-rules.md`, version 8. Item F-1463 is new with ADR 1594, which waits in pull request 1404. Branch `f1463-tool-list-size` from main 84303c547.

Size (agent): partial; 0; 0; 1; 60000

## The task, by clause

(a) A test measures the tool list of the project mode and fails above a registered size. (b) Each description begins with what the tool is for, in at most a registered length. (c) It names the tool to use instead where two are near. (d) At least 60 plain requests, each with its right tool; here the list only, the runs with a model are made by hand later. (e) New kinds of object, view or study are values of an argument, not new tools, unless an ADR gives a reason.

## What was measured before

The answer of `rcfd-mcp --project` to `tools/list` on main 00097b207 (hosted run 51950736294, Ubuntu 24.04), counted by a script:

| Quantity | Today |
| --- | --- |
| tools | 75 |
| the `result` of the answer, compact JSON in UTF-8 | 98 764 bytes |
| one entry: smallest, median, mean, largest | 439, 1041, 1316, 4392 bytes |
| longest descriptions | `validate_case` 3161, `show_view` 2242, `open_window` 1319 characters |
| longest opening, to the first full stop or colon with a space or the end after it | `read_residuals` 377, `design_run_study` 232 characters |

The item speaks of 66 tools and about 82 kB; nine tools have come since.

What was read: the page "Connect Claude Code to tools via MCP" of Claude Code, section "For MCP server authors" (`https://code.claude.com/docs/en/mcp`, fetched 2026-12-26): a description is cut after 4,096 characters where the tool is loaded at the start, and critical details belong near its start. It is read as a fact about a client that loads this list, not as the source of a method.

## Design

**D1, the size: at most 99 200 bytes.** The margin of 436 bytes is smaller than the smallest entry of today, 439 bytes. So a sentence can be put right without a new record, and no new tool fits without something else becoming shorter, which is what the item asks for.

**D2, a description: at most 3 200 characters; its opening: at most 400.** Both are the longest of today, rounded up to the next hundred. 3 200 is below the 4 096 at which Claude Code cuts. Whether an opening says what the tool is for, no test can judge; it was read by eye for the 75, and each begins with the act or the thing it gives.

**D3, the limits are raised by a new record only**, which says what the room is for. The test says so where it fails.

**D4, near tools.** 23 pairs are held as near in the test. By a search in the entries of today, 6 of the 46 directions name the other tool. The rest needs new sentences in descriptions, which are in the project golden, so it is not done here: the check N1 is written, its miss is expected and recorded, and the change is a question for the maintainer.

**D5, the requests.** `crates/rcfd-mcp/tests/data/tool_choice_f1463.tsv`: one plain request for each of the 75 tools, with the right tool and, where a second is as good, that one. No request has the name of its tool. `docs/mcp-tools.md` says how the list is run by hand, with the whole list loaded and with tools searched for.

**D6, clause (e)** is a rule in the same section of `docs/mcp-tools.md`.

## Checks

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| S1 | a | bytes of `result` of `tools/list` with a project | at most 99 200 | acceptance; D1 | 98 764 | 1.004 | code verification |
| S2 | b | characters of the longest description | at most 3 200 | acceptance; D2; Claude Code cuts at 4 096 | 3 161 | 1.01 | code verification |
| S3 | b | characters of the longest opening | at most 400 | acceptance; D2 | 377 | 1.06 | code verification |
| N1 | c | of each of the 23 pairs, each names the other | 46 of 46 | acceptance | 6: a miss | none | code verification |
| R1 | d | the list of requests: 60 or more, numbered without a gap; each right tool and each second one is in the live list; no request has the name of its tool | as stated | acceptance | 75 requests | 1.25 | code verification |
| Q | all | the other tests that the pull request's check selects, unedited; rustfmt, clippy, `process_report.py --check` | 0 failed; clean | rules 3 and 7 | 0 | exact | unchanged default output |

### Mutations, each a committed patch

MA every entry has one more annotation: S1. MB one description is seven times as long: S2. MC one opening has no end: S3. MD a request names a tool that does not exist: R1.

## Decision rule

The item stays **partial** in any case: N1 is an expected miss, and the runs with a model are made later. This part is done when S1, S2, S3 and R1 are met and every mutation is caught.

## Not covered

The list without a project, whose golden is never changed. The runs with a model. The size in tokens, which differs from model to model.

## Addendum 1 (2026-12-26): results

Hosted runs on Ubuntu 24.04: 51954508696 (the new test, `doc_counts_f1021` and `project_list_f270`: 9 passed, 0 failed, 1 ignored) and 51958241773 (the new test with its values printed and N1 included).

| Id | Limit | Measured | Verdict |
| --- | --- | --- | --- |
| S1 | at most 99 200 bytes | 98 764, 75 tools | met |
| S2 | at most 3 200 characters | 3 161, `validate_case` | met |
| S3 | at most 400 characters | 377, `read_residuals` | met |
| N1 | 46 of 46 | 6 of 46 | **missed**, as expected; kept as the ignored test `n1_near_tools_name_each_other_known_miss` |
| R1 | 60 or more, all fitting | 75, all fitting | met |
| Q | 0 failed; clean | the two older tests of the list pass; rustfmt, clippy and `process_report.py --check` clean; the other tests and the four mutations run in the pull request's checks | open when this was written; the result stands in the pull request |

No deviation from the registration.

Size (actual): partial; 0; 0; 1; not measured

Decision by the rule: the item stays **partial**. This part is done if the pull request's checks catch the four mutations.

## The sentences that would meet part of N1

Each is put at the end of the tool's description, after one space, in `crates/rcfd-mcp/src` and in the same entry of `crates/rcfd-mcp/tests/golden/tools_list_project_f270.json`. They are 1 228 bytes and take N1 from 6 to 34 of 46. The list would then have 99 992 bytes, so D1 would need a new limit, 100 400 by the same reasoning. The other 12 directions start at tools that are also in `tools_list_default.json`, which is never changed.

| Tool | Sentence |
| --- | --- |
| `run_status` | To wait for a change use wait_run; for a status.jsonl outside the project's runs, read_status_stream. |
| `wait_run` | For the state now use run_status. |
| `read_metrics` | For the differences between runs use compare_runs. |
| `compare_runs` | For the values alone use read_metrics. |
| `field_summary` | For values at places or along a line use sample_field. |
| `sample_field` | For the extremes and the mean use field_summary. |
| `render_field` | To show the user a picture in the Studio use open_window, or show_view for several panels. |
| `show_view` | For one 3D scene in a window of its own use open_window; for a PNG of a 2D field, render_field. |
| `open_window` | For several panels use show_view; for a PNG of a 2D field, render_field; for a picture kept in the project, derive_picture. |
| `derive_picture` | To show a scene in the Studio use open_window. |
| `list_changes` | For who changed what and why use read_feed. |
| `read_feed` | For the paths alone use list_changes. |
| `validate_case` | Exit code: check_case_headless. |
| `start_run` | For a solid case file use solid_run. |
| `new_case` | For a variant of a design study use design_create_variant. |
| `check_case_mesh` | For the parts and patches of a mesh file use inspect_mesh; for a picture, preview_mesh. |
| `preview_mesh` | For the mesh quality use check_case_mesh. |
| `import_mesh` | To make a mesh use build_mesh. |
| `edit_case` | For one feature of the list use set_feature. |
| `trash_run` | To drop only the result files use trash_results. |
| `list_windows` | For the views shown use read_view. |
| `read_view` | For the named windows use list_windows. |

## Open questions for the maintainer

**1. May these 22 sentences go into the descriptions and the project golden, with the limit of S1 at 100 400 bytes?** (a) Yes, after the first run of the requests with a model, so that their effect is seen (recommended). (b) Yes, now. (c) No; the descriptions stay as they are.

## For the lead: roadmap entries

> Proposed status of F-1463: partial.

> ADR 1599, 2026-12-26, partial: a test holds the tool list with a project at 99 200 bytes (75 tools, 98 764 bytes today), a description at 3 200 characters (3 161) and its opening at 400 (377); the room is smaller than the smallest entry, so a new tool replaces or shortens something. 75 plain requests, one for each tool, are kept with their right tools and the way to run them by hand. New kinds as values of an argument are a rule in docs/mcp-tools.md.

> Gap: Near tools do not name each other: 6 of 46 directions do. 22 sentences are ready in ADR 1599; they change descriptions in the project golden, which is the maintainer's to allow, and 12 directions start at tools whose text is also in the default golden, which is never changed. The requests have not been run with a model, so the share right at the first call is not known, with the whole list or with tools searched for.

> No follow-ups.

## Addendum 2 (2026-12-26): `migrate_case`, and a shorter text of `reason`

[ADR 1555](1555-f1102-registration-translator-of-a-generator-case-to-a-built-mesh.md) (F-1102) brought a 76th tool, `migrate_case`, to main. With it the list would have had 100 568 bytes, above the limit of S1. The limit stays; something else became shorter, as D1 asks.

**What changed.** The description of the argument `reason`, which stands in 28 tools of the list with a project:

- before (164 characters): "why this change is made, in a short sentence (at most 500 characters): kept with it in the project journal (.rcfd/edits.jsonl), shown in the Studio and by read_feed"
- now (65 characters): "why, in a short sentence; kept in the project journal (read_feed)"

The length limit of 500 is still in the schema as `maxLength`. The maintainer allowed this sentence in the two goldens on 2026-12-26, 16:35 UTC. It is in 22 places of `tools_list_project_f270.json` and one of `start_run_project_f1002.json`; a comparison of the parsed files found no other difference.

| Quantity | Limit | Now | How |
| --- | --- | --- | --- |
| the list, 76 tools | 99 200 bytes | 97 796 | calculated from the golden; the same calculation gives the 98 764 measured above |
| longest description | 3 200 characters | 3 161, `validate_case` | counted in the golden |
| longest opening | 400 characters | 377, `read_residuals` | counted in the golden |
| requests | 60 or more | 76, one new for `migrate_case` | counted |

The measured size is printed by S1 in the pull request's checks.

**The room is now 1 404 bytes**, not 436. That is more than the smallest entries, so the sentence of D1 that no new tool fits without something becoming shorter does not hold for a small tool until the room is used. The limit is not lowered here. The planted fault MA adds 1 596 bytes and still breaks S1, by 192.

**This changes open question 1.** With the 22 sentences the list would have 99 024 bytes, below the limit, so no new limit is needed. They would use most of the room. The question is now: may the 22 sentences go into the descriptions and the project golden? (a) Yes, after the first run of the requests with a model (recommended). (b) Yes, now. (c) No.

The entries below replace those of addendum 1.

## For the lead: roadmap entries (addendum 2)

> Proposed status of F-1463: partial.

> ADR 1599, 2026-12-26, partial: a test holds the tool list with a project at 99 200 bytes (76 tools, 97 796 bytes by calculation, after the text of the argument reason was shortened), a description at 3 200 characters (3 161) and its opening at 400 (377); a new tool of more than the 1 404 bytes left replaces or shortens something. 76 plain requests, one for each tool, are kept with their right tools and the way to run them by hand. New kinds as values of an argument are a rule in docs/mcp-tools.md.

> Gap: Near tools do not name each other: 6 of 46 directions do. 22 sentences are ready in ADR 1599 and fit the limit; they change descriptions in the project golden, which is the maintainer's to allow, and 12 directions start at tools whose text is also in the default golden, which is never changed. The requests have not been run with a model, so the share right at the first call is not known, with the whole list or with tools searched for.

> No follow-ups.
