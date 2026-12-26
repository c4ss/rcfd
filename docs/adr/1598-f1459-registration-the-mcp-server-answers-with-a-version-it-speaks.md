# ADR 1598: F-1459 registration: the MCP server answers with a protocol version that it speaks

Status: **REGISTERED 2026-12-26, written before any code of F-1459 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1459-protocol-version.md` ([the brief](briefs/f1459-protocol-version.md)). Rules: `docs/process/agent-rules.md`, version 8. Item F-1459 is new with ADR 1594, which waits in pull request 1404. Branch `f1459-protocol-version` from main 00097b207.

Size (agent): partial; 0; 0; 1; 140000

## The task, by clause

(a) `initialize` answers with the asked version only if the server supports it, else with the newest that it supports; shown for a supported, an old and an invented version. (b) A client of the older revisions gets today's answers byte for byte. (c) The tool list has a fixed order. (d) A client of revision 2026-07-28 can use `server/discover` and call tools without a handshake: **not in this part**, by the brief.

## What was read

All pages of the specification were fetched on 2026-12-26 from `https://modelcontextprotocol.io/specification/`.

- Revision 2025-11-25, page `basic/lifecycle`, section "Version Negotiation": "If the server supports the requested protocol version, it MUST respond with the same version. Otherwise, the server MUST respond with another protocol version it supports. This SHOULD be the latest version supported by the server."
- Page `versioning`, section "Revisions": the current revision is 2026-07-28.
- Revision 2026-07-28, page `basic/versioning`, section "Terminology": revisions up to 2025-11-25 are those with a handshake ("legacy"); from 2026-07-28 on each request carries its version in `_meta`. Section "Backward Compatibility": a server that has both answers `initialize` "as specified by the negotiated legacy protocol version".
- Revision 2026-07-28, page `basic/transports/stdio`, section "Backward Compatibility": a client probes with `server/discover`; on any error that is not one of the new revision, it falls back to `initialize`. It names -32601 as a common one.
- Revision 2026-07-28, page `changelog`, "Minor changes" 3: "Servers SHOULD return tools from `tools/list` in a deterministic order".
- Revision 2025-03-26, page `basic`, section "Batching": an implementation MUST be able to receive batches; revision 2025-06-18, page `changelog`, "Major changes" 1, removed them.
- In the repository: `handle`, `tool_list` and `all_tools` in `crates/rcfd-mcp/src/lib.rs`, the goldens of the tool list and `default_f1.rs`.

**Is there a real client of 2026-07-28?** By the documentation of the official libraries, yes. The Python library, page "Protocol versions" of its version 2 (`https://py.sdk.modelcontextprotocol.io/v2/protocol-versions/`): the default mode `auto` sends `server/discover` first. The TypeScript library, page "Protocol versions" of its version 2 (`https://ts.sdk.modelcontextprotocol.io/v2/protocol-versions.md`): the same on request. Both were read through a tool that summarises, on 2026-12-26, and neither client was run here. So clause (d) can be built and recorded with a real client; that is the lead's to order.

## What happens today

`initialize` repeats whatever text is asked: 2026-07-28, `1.0.0` or an empty text. A client is then told that the server speaks a revision that it does not. Without a version in the request the answer is 2025-06-18. `server/discover` gets -32601, so a client that probes falls back to the handshake, as the specification wants it from an older server.

## Design

**D1, the versions.** The server speaks 2024-11-05, 2025-03-26, 2025-06-18 and 2025-11-25: all revisions with a handshake that the specification publishes. It uses only messages that all four have (`initialize`, `ping`, `tools/list`, `tools/call`, `notifications/cancelled`), and clients ignore the members a later revision added to a result. Clause (b) leaves no other choice: a client that asks for one of the four gets it today. 2026-07-28 is not in the list, because a server of that revision MUST have `server/discover`.

**D2, the answer.** Asked version in the list: that version. Any other text: 2025-11-25, the newest of the list. No version, or one that is no text: 2025-06-18 as today, since such a request breaks the protocol and nothing asks for a change.

**D3, the order.** The list is made from fixed tables in their written order, without a hash map, so its order is fixed already. No code changes; a test holds it over separate processes, because a hash map of Rust has another order in each process.

## Checks

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
| --- | --- | --- | --- | --- | --- | --- | --- |
| V1 | a, b | the program, with and without a project, asked for each of the four | the whole answer is the text of today with that version, byte for byte | acceptance; lifecycle page, "Version Negotiation" | equal | exact | unchanged default output |
| V2 | a | asked for 2026-07-28, the old 2024-10-07, and the invented 2025-06-19, 2099-01-01, `1.0.0` and the empty text | 2025-11-25 each time | the same | equal | exact | code verification |
| V3 | b | no version, and the number 3 | 2025-06-18 | today's answer | equal | exact | unchanged default output |
| B1 | b | after the handshake, for each of the four: `ping`, an unknown method, `server/discover`, an unknown tool, a call without a name, a tool call, `tools/list`, a line that is no JSON | equal bytes in all four sessions; the short answers equal the texts written in the test | acceptance | equal | exact | unchanged default output |
| O1 | c | `tools/list` twice in each of 5 processes, with a tool call between, with and without a project | one text each; the names in the order of the goldens | acceptance; changelog page, "Minor changes" 3 | equal | exact | code verification |
| C | a, b | control: the same tests on the code of main | V1, V3, B1 and O1 pass, V2 fails | D2 | as stated | exact | code verification (negative control) |
| Q | all | the other tests of `rcfd-mcp` that the pull request's check selects, unedited; rustfmt, clippy, `process_report.py --check` | 0 failed; clean | rules 3 and 7 | 0 | exact | unchanged default output |

### Mutations, each a committed patch

MA the asked version is repeated, the code of main: V2. MB the answer to an unknown version is 2025-06-18: V2. MC the list goes through a hash map: O1.

## Decision rule

The first sentence and the fixed order are **done** when every row is met and each mutation is caught. The item stays **partial** for clause (d). An existing test or golden that would have to change stops the work.

## Not covered

Clause (d). A batch (an array of requests), which revision 2025-03-26 says a server must take: the server gives no answer to it, today and after this change. The names of the four are not checked against the published list by a test.

## Amendment 1 (2026-12-26): the golden of the project mode has the names, not the order; before any run

Row O1 asks for the names in the order of the goldens. Without a project that stands. With a project the golden keeps the tools that came later at its end (ADR 0998, D1), so its order is not that of the live list. O1 asks there for the same **set** of names as the golden, and for one text in all ten answers of five processes, as before.

## Addendum 1 (2026-12-26): results

Hosted runs on Ubuntu 24.04: this branch 51950718996; the control, the same test on the code of main 00097b207, 51950736294.

| Id | Limit | Measured | Verdict |
| --- | --- | --- | --- |
| V1 | today's text with the asked version | equal for the four, without and with a project | met |
| V2 | 2025-11-25 | for all six | met |
| V3 | 2025-06-18 | for both | met |
| B1 | equal bytes in four sessions; the short answers as written | equal | met |
| O1 | one text each; the names of the goldens (amendment 1) | one text in ten answers; 38 tools and 37 529 bytes without a project, 75 tools and 98 798 bytes with one | met |
| C | on main V1, V3, B1 and O1 pass, V2 fails | as stated; main answers 2026-07-28 with 2026-07-28 | met |
| Q | 0 failed; clean | `default_f1` and `tool_list_f275` pass; rustfmt, clippy and `process_report.py --check` clean; the other tests and the three mutations run in the pull request's checks | open when this was written; the result stands in the pull request |

**Deviations.** Amendment 1, before any run. In V1 with a project the text of the instructions is taken from the answer itself, since `tool_list_f275.rs` holds it; the rest of the line is written in the test.

Size (actual): partial; 0; 0; 1; not measured

Decision by the rule: the first sentence and the fixed order are done, the item is **partial** for clause (d).

## Open questions for the maintainer

**1. Should the second part, `server/discover` and calls without a handshake, be built now?** The acceptance waits for a real client of revision 2026-07-28. By their documentation there are two, the official Python library (by default) and the TypeScript one (on request); see "What was read". (a) Yes, with a recorded session of the Python library as the proof (recommended): the specification is published, so nothing is guessed. (b) Wait until Claude Code or the Studio needs it: both work today by the handshake.

## For the lead: roadmap entries

> Proposed status of F-1459: partial.

> ADR 1598, 2026-12-26, partial: initialize answers with the asked protocol revision only if the server speaks it (2024-11-05, 2025-03-26, 2025-06-18, 2025-11-25), else with 2025-11-25, shown for each of the four, for 2026-07-28, for the old 2024-10-07 and for four invented ones. Sessions of the four are byte for byte those of the code before, and the tool list has one order in ten answers of five processes, with and without a project. server/discover and calls without a handshake are not built.

> Gap: A client that speaks only revision 2026-07-28 cannot use the server: there is no server/discover and no version per request. A client that knows both falls back to the handshake by the specification; that was not tried with a real one. By their documentation the official Python and TypeScript client libraries speak the new revision, so the second part can be built and recorded. A batch of requests, which 2025-03-26 asks a server to take, gets no answer.

> No follow-ups.
