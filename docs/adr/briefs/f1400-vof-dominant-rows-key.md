# Brief: F-1400 (lead, 2026-12-24)

Branch: f1400-vof-dominant-rows-key
Items: F-1400
ADR: 1509
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-24
Size (lead): done; 0; 0; 0; 45101

The lead gave this work in a message; the agent filed it here, because no brief file was issued. The Size (lead) line is the agent's, its last value the sum of the reading list.

## Goal

A case file can ask for the pressure hierarchy that leaves dominant rows out (F-1386); without the key nothing changes.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
- docs/process/tolerances.md 2978
- docs/adr/1492-f1386-registration-the-hierarchy-leaves-out-dominant-rows.md 17061
- docs/adr/1499-f1393-registration-case-key-for-the-amg-of-the-vof-pressure-solve.md 9023

## Task

F-1400, ADR 1509: a case key for `amg_dominant_rows_out` (F-1386), chained on f1393-vof-amg-key. Tests run hosted, in the draft pull request of the item, not on the local machine. Rules as before: brief and registration alone first, defaults keep their bits, no edit of an existing test, golden or mutation patch, a miss stays on record, all patches checked, at least two mutations, proposal JSON, hand-back with tip and what is not proven.
