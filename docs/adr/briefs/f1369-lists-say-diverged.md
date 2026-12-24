# Brief: F-1369 (lead, 2026-12-24)

Branch: f1369-lists-say-diverged
Items: F-1369
ADR: 1456
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-24
Size (lead): done; 0; 0; 0; 145802

The lead gave this work in a message; the agent filed it here word for word, because no brief file was issued. The Size (lead) line is the agent's, its last value the sum of the reading list.

## Goal

The lists of sessions and runs say that a run diverged, and the Studio's lists show it.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
- docs/process/tolerances.md 2978
- docs/adr/1436-f1357-registration-the-service-reports-a-diverged-run-as-diverged.md 11898
- docs/adr/1451-f1367-registration-the-studio-says-that-a-run-diverged.md 11862
- docs/service-protocol.md 23537
- docs/mcp-tools.md 79488

## Task

F-1367 is taken in as done and merging into batch 20; I looked at the pictures, they are fine. The missing inventory row for --runner-max-cells is on the batch since F-1354's merge. Next item, small: your follow-up lists-say-diverged, now F-1369, ADR 1456: session.list and list_runs say that a run diverged, and the Studio's session list and command palette show it (acceptance in docs/roadmap/proposals/1451-F-1367.json). Additive field only, left out when false, so that every present reply for a run that ends well stays byte-identical; if a tool's golden pins the reply's shape and needs more than an additive entry, give file, line, old and new text and stop there. Include in the same item: a steady run without monitors that diverged must not say "diverged before it recorded any" when it would never have recorded one. New branch f1369-lists-say-diverged in a new worktree from your tip merged with lead-batch20-1223, own node_modules. Same rules as before (registration alone first, reading list limit, no existing test edited, mutations, all patches checked, proposal JSON, hand-back with tip and what is not proven). At most 2 build jobs and 2 test threads. No push.

The acceptance of the proposal: Every limit not stated here is registered in the ADR before the run. session.list and list_runs give the state word only, so the Studio's session list and command palette say failed for a run that diverged. Both answers have diverged: true for such a run and are unchanged for every other; the two lists of the Studio say it. Existing tests are not changed. At least one mutation.
