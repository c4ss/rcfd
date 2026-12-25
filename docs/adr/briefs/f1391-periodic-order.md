# Brief f1391-periodic-order: the order in time on periodic faces with the central convection in the matrix

Branch: f1391-periodic-order
Items: F-1391
ADR: 1497
Rules version: 7
Model: Claude Opus 5.6
Issued: 2026-12-24
Size (lead): not stated; not stated; not stated; not stated; 115695

Filed by the agent with the lead's words; the lead's message gave no size and no reading list. The last value of the size is the sum of the reading list, which the agent wrote.

## Goal

/goal Meet the acceptance of F-1391 as it stands under Task.

## Reading list

- docs/process/agent-rules.md 14341
- docs/adr/1471-f1380-registration-bdf2-with-central-convection.md 18342
- docs/adr/0675-f754-registration-rhie-chow-ddt-correction-on-coupled-faces.md 27520
- docs/adr/0687-f757-registration-rhie-chow-ddt-correction-on-coupled-faces-in-the-fractional-step-and-with-bdf2.md 36959
- crates/rcfd-fv/tests/bdf2_central_f1380.rs 18533

## Task

F-1391, ADR 1497: "Order in time on periodic faces with the central convection in the matrix"; proposed in docs/roadmap/proposals/1471-F-1380.json, deps F-1380.

Acceptance: Every limit not stated here is registered in the ADR before the run. On a periodic box of 32 x 32 cells the last measured order in time of BDF2 falls to 1.4 to 1.8 with solver.central_implicit, against 1.7 to 2.0 without and 1.96 between walls (ADR 1471). The term that causes it is isolated by switching one at a time, the Rhie-Chow flux of coupled faces first. Either it is corrected behind an option to at least 1.9, or the docs name the cause. Defaults keep their bits.

The lead's additions: small boxes, light on the machine. Read the notes of the items it names first. Brief and registration alone first, one thing switched at a time, defaults keep their bits, no edit of an existing test, golden or mutation patch, a miss stays on record, all patches checked, two mutations per code change, proposal JSON, hand-back with tip and what is not proven. Local machine: 1 build job, 2 test threads. No push to main.
