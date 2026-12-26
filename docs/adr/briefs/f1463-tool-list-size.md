# Brief: F-1463, the tool list stays small enough to be read and found

Item: F-1463. ADR: 1599. Branch: `f1463-tool-list-size` from main 84303c547. Rules: `docs/process/agent-rules.md`, version 8. The lead gave this as text on 2026-12-26.

**Goal.** A test on the size of the tool list and the length of the descriptions, at today's size as measured on main, with a small margin that is justified. The sixty plain requests with a model are run by hand later: prepare the list, call no paid model.

**Limits of the task.** An existing test or golden that would have to change is a reason to stop and ask.

## Reading list

- docs/process/agent-rules.md 15042
- crates/rcfd-mcp/tests/project_golden/mod.rs 3111
- crates/rcfd-mcp/tests/doc_counts_f1021.rs 5484
- docs/mcp-tools.md 89941

The lead gave no size: the line below is the agent's own of ADR 1599, except its last value, the sum of the reading list.
Size (lead): partial; 0; 0; 1; 113578
