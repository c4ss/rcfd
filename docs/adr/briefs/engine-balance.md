# Brief: F-1528, balance and torque over the crank angle (lead, 2026-12-27)

Branch: engine-balance
Items: F-1528
ADR: 1633
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-27
Size (lead): not given; not given; not given; not given; 25411

The lead gave this work as a message; the agent filed it here. The reading list is the agent's. The item belongs to the engine programme that ADR 1628 plans; that record is not on main yet.

## Goal

> Module `balance` in the new crate crates/rcfd-engine: inertia forces, rocking moment and torque over the crank angle for 1 to 6 cylinders with any crank and firing order. Acceptance: three at 120 degrees: first- and second-order force zero, moment sqrt(3) m r w^2 a, both to 1e-12 relative; mean torque equals work per cycle over 4 pi to 1e-10; a planted fault caught.

Stacked on engine-cycle (F-1525). Tests run hosted, through the draft pull request only.

## Reading list

- docs/process/agent-rules.md 16513
- docs/adr/1630-f1525-registration-one-closed-engine-cylinder.md 8402
- crates/rcfd-engine/src/lib.rs 496
