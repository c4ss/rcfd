# Brief: F-1443, a notice for the steady open room that swings (lead, 2026-12-26)

Branch: f1443-open-room-notice
Items: F-1443
ADR: 1580
Rules version: 8
Model: Claude Opus 5.6
Issued: 2026-12-26
Size (lead): done; 0; 5; 0; 81505

The lead gave this work in a message; the agent filed it here, because no brief file was issued. The lead gave a ceiling of 5 job hours and no other size: the rest of the Size (lead) line is the agent's.

## Reading list

- docs/process/agent-rules.md 15042
- docs/adr/1421-f1346-registration-the-pressure-mode-near-the-steep-faces-and-a-notice-during-the-run.md 24947
- docs/adr/1570-f1438-registration-why-the-steady-room-around-a-free-standing-fan-diverges.md 24310
- crates/rcfd-api/src/pressure_mode.rs 9070
- crates/rcfd-api/tests/pressure_mode_notice_f1346.rs 8136

## Task (the lead's message)

> A. F-1443 (your key open-room-notice), ADR 1580, branch f1443-open-room-notice, 5 job hours. Acceptance as in your proposal.
>
> Tests that record warnings or notices are the danger: list every existing test whose recorded text could move before you write code, and if one would need an edit, stop at that point and tell me the exact lines; that is the maintainer's decision.

The acceptance:

> Every limit not stated here is registered in the ADR before the run. The watch of ADR 1421 sees the growing pressure swing of a steady simplec case on a mesh without steep faces, and is silent. With a boundary whose pressure the program sets (opening, pressure_outlet, vent, fixed pressure) and solver.simplec_boundary_compensation false it gives a warning that names this key. On body/s1 of ADR 1548 it speaks before iteration 3100, on the box of 400 cells of ADR 1570 before the run breaks. It is silent on the same cases with the key, and on at least ten shipped or tested steady cases that come to rest. On steep faces the notice keeps its words. No result, default or recorded number changes.

## Goal

/goal A steady simplec case with a pressure that the program sets and the compensation off is warned, naming the key, before iteration 3100 on body/s1 and before the box of 400 cells breaks, and nothing is said on the same cases with the key or on ten steady cases that come to rest, in a draft pull request with green hosted checks.
