# Brief: F-1289 (lead, 2026-12-22)

Branch: f1289-carry-defect-key
Items: F-1289
ADR: 1356
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-22
Size (lead): done; 0; 0; 0; 59832

The lead gave this work in a message; the agent filed it here, word for word, because no brief file was issued. The lead gave no goal line and no size: the goal is the message's first two
sentences put in that form, and the Size (lead) line is the agent's, its last value the sum of the reading list.

## Goal

/goal The case key [mesh.sliding] carry_interface_defect meets the follow-up in docs/roadmap/proposals/1340-F-1258.json, with its accuracy check of a turning run; the carried defect together with solver.periodic_partner = "implicit" is either checked against the full ring or refused by name at the key.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
- docs/process/tolerances.md 2978
- docs/adr/1340-f1258-registration-interface-defect-carried-over-a-turning-step.md 22957
- docs/adr/1327-f1257-registration-case-key-of-the-kept-interface-flux.md 17858

## Task

Next, write only: F-1289 "The carried interface defect from the case file: [mesh.sliding] carry_interface_defect", ADR 1356, branch and worktree f1289-carry-defect-key off be2bcb4f1. The acceptance is the follow-up in docs/roadmap/proposals/1340-F-1258.json, with its accuracy check of a turning run. I add one clause: the carried defect together with solver.periodic_partner = "implicit", which you found untested, is either checked against the full ring or refused by name at the key.
Additive golden rows for a new flow-schema key and an additive inventory row are pre-approved; every other edit of an existing test goes to me as exact old and new text. Defaults bit-identical.
Order: brief filed with my words, registration alone before code, then code, tests with a negative control, mutation patches. Do not compile or run; the build queue is F-1284, F-1260, F-1254, F-1291, F-1268, F-1101, then this. No push.
