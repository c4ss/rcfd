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
