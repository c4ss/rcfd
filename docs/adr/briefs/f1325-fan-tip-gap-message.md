# Brief: F-1325, a message with a value that fits when the wall layers do not fit the tip gap (lead, 2026-12-23)

Branch: f1325-fan-tip-gap-message
Items: F-1325
ADR: 1399
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-23
Size (lead): done; 0; 0; 0; 59336

The lead gave this work in a message; the agent filed it here, because no brief file was issued. The lead gave no size: the Size (lead) line is the agent's, and its last value is the sum of the reading list.

## Reading list

- docs/process/agent-rules.md 14341
- docs/adr/1381-f1312-registration-first-flow-of-the-computer-fan.md 25898
- crates/rcfd-api/src/fan_case.rs 19097

## Task (the lead's message)

F-1325, "mesh.fan names the key and a value that fit when the wall layers do not fit the tip gap", ADR 1399. Acceptance (follow-up of docs/roadmap/proposals/1381-F-1312.json): with the default keys of mesh.fan and a tip clearance of 1 mm the error names first_cell_height and n_bl and a first cell height that fits, and the case with that value builds; no mesh that builds today changes. This is what a user meets on the default 120 mm fan, so read ADR 1381 for how it showed.
Register also: the proposed value builds over a small table of clearances and layer counts, not only 1 mm; when no first cell height fits with the given n_bl, the message says that and names the largest n_bl that does; the message says what the proposed value means for the wall treatment (y+ range) if the case has what is needed to estimate it, otherwise nothing; `rcfd check` gives the same words at the key before a mesh is built, if the check can know it. Do not change a default. At least two mutations. If an existing test pins today's message, stop with the exact text.
Base lead-batch19-1223, new branch f1325-fan-tip-gap-message; brief and registration alone before code. The machine is at full load: 2 jobs, 2 test threads, smallest meshes that show it, no builds in a Studio phase that I announce. Run `bash E:/projects/cfd/w49i-work/checkbatch.sh <worktree>` before you report.

## Goal

/goal ADR 1399 with addendum 1 and the proposal file are committed on f1325-fan-tip-gap-message, and every registered check has a result.
