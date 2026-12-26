# Brief: F-1459, the MCP server answers with a protocol version that it speaks

Item: F-1459. ADR: 1598. Branch: `f1459-protocol-version` from main 00097b207. Rules: `docs/process/agent-rules.md`, version 8. The lead gave this as text on 2026-12-26.

**Goal.** `initialize` answers with the asked protocol version only if the server supports it, else with the newest that it supports, shown for a supported, an old and an invented version; the tool list has a fixed order; sessions of the older revisions stay the same byte for byte.

**Limits of the task.** The acceptance delivers its first sentence alone as long as no real client of revision 2026-07-28 exists. Read the published specification for what it asks and name the page and the date; do not build `server/discover` on a guess. An existing test or golden that would have to change is a reason to stop and ask.

## Reading list

- docs/process/agent-rules.md 15042
- crates/rcfd-mcp/src/lib.rs 64452
- crates/rcfd-mcp/src/tests.rs 15129
- crates/rcfd-mcp/tests/default_f1.rs 4433
- crates/rcfd-mcp/tests/project_golden/mod.rs 3111

The lead gave no size: the line below is the agent's own of ADR 1598, except its last value, the sum of the reading list.
Size (lead): partial; 0; 0; 1; 102167
