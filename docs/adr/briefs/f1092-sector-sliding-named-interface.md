# Brief: F-1092, sector sliding on a named interface pair

Written by the lead on 2026-12-17, after the work: this item was issued on 2026-12-16 by a message to its agent and no
brief file was committed then. This file records what that message asked, so the registration (ADR 1231) has a brief to cite.

Size (lead): partial; 1; 0; 1; 16039

/goal Meet the acceptance of the roadmap item as written in docs/roadmap.json on branch f1092-sector-sliding-named-interface, registering ADR 1231 first and alone, and hand back with a hosted gate result.

- Base: batch 4's head 58195c682 (stacked on an unmerged batch, the first items issued that way).
- Task: Run F-711's periodic sector sliding on a named pair of mesh.interfaces; defaults bit-identical; no existing test, golden or hash edited; one hosted gate.
- Rules: AGENTS.md and docs/process/agent-rules.md in full; registration first and alone; push only the gate branch; merge nothing.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
