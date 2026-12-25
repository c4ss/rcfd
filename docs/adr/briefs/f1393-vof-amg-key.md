# Brief: F-1393 (lead, 2026-12-24)

Branch: f1393-vof-amg-key
Items: F-1393
ADR: 1499
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-24
Size (lead): done; 0; 0; 0; 77154

The lead gave this work in a message; the agent filed it here, because no brief file was issued. The Size (lead) line is the agent's, its last value the sum of the reading list.

## Goal

A case file can switch the AMG of the VOF pressure solve on or off; without the key nothing changes.

## Reading list

- AGENTS.md 1698
- docs/process/agent-rules.md 14341
- docs/process/tolerances.md 2978
- docs/adr/1482-f1227-registration-cost-of-the-cavitation-re-linearisations.md 22325
- docs/adr/1493-f1387-registration-stall-of-the-cavitation-coupling.md 17470
- docs/adr/1471-f1380-registration-bdf2-with-central-convection.md 18342

In part: `crates/rcfd-api/src/vof.rs` (schema, checks, `VofState::new`), `crates/rcfd-api/src/linsolver.rs`, `crates/rcfd-api/tests/central_implicit_f1380.rs` and `mixture_cavitation_tree.rs`.

## Task

F-1393, ADR 1499, first and small, branch f1393-vof-amg-key: a case key that switches the AMG of the VOF pressure solve on or off; absent = today's rule (on above 2000 cells), so default bits and case hashes stay; located errors for wrong use; schema, docs with your numbers, one Studio inventory row (then `python scripts/studio_counts.py --write`); checks: key absent bit-identical, key off equals the library setting bit for bit, the wedge venturi from a case file within a time you register. Rules as before: brief and registration alone first, one thing switched at a time, defaults keep their bits, no edit of an existing test, golden or mutation patch, a miss stays on record, all patches checked, at least two mutations, proposal JSON, hand-back with tip and what is not proven. The machine is at about 90 %: 1 build job, 2 test threads. No push to main.
