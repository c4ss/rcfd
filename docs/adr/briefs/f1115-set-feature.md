# Brief: F-1115 (lead, 2026-12-22)

Branch: f1115-set-feature
Items: F-1115
ADR: 1360
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-22
Size (lead): not stated; not stated; not stated; not stated; 17578

Filed by the agent with the lead's words; the lead's message gave no size and no reading list.

## Goal

/goal Read the item's full acceptance in docs/roadmap.json and meet it: set_feature {case, feature, enabled, regions, params} writes the registry's switch and attachment keys through edit_case's rule, with one journal line and one revision, and refuses as the acceptance says. The registry is the only source of what is written: no list of features in the tool's code. Switching on and off again must give back the file's bytes where the acceptance or the format allows it; say where it cannot.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
- docs/roadmap.json 1539

## Task

F-1115 "set_feature: switch a feature on or off for a case and attach it to named regions through the MCP server", ADR 1360, branch and worktree f1115-set-feature off be2bcb4f1 (batch 13; it holds F-1034's revisions and the registry of F-1108 to F-1114).

A new tool entry in a golden is additive and pre-approved; so is an additive Studio inventory row. Any other edit of an existing test or golden comes to me as exact text. Order: brief filed with my words, registration alone before code, then code, tests with negative controls, mutation patches. Write only until my build word. One target folder per source tree. No push.
