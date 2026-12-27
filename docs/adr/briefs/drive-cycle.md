# Brief: F-1529, a car on the WLTC speed trace with a given engine map (lead, 2026-12-27)

Branch: drive-cycle
Items: F-1529
ADR: 1634
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-27
Size (lead): not given; not given; not given; not given; 26874

The lead gave this work as messages; the agent filed it here. The reading list is the agent's. The item belongs to the engine programme that ADR 1628 plans; that record is not on main yet.

## Goal

> Module `drive_cycle`: a car (mass, road load, gearbox, idle) on the WLTC class 3b speed trace on a given engine map. Acceptance: 1800 s and 23 266 m from the tables of the law, to 1 m; constant speed against the closed form to 1e-10; a constant map returns its own g/km. The speed trace is from the EU or UNECE legal text that you open yourself; record regulation, annex and table, and whether it may be reproduced; if that is not clear, fetch it when needed instead of committing it.

> The car's data are inputs with stated defaults for a 1250 kg hatchback; the result is fuel in g/km and l/100 km and, where the map has them, emissions in g/km; cold start is not covered and every result says so; the limits of Euro 6 are only shown beside a calculated value with the margin, never "compliant".

Stacked on engine-cycle (F-1525). Tests run hosted, through the draft pull request only.

## Reading list

- docs/process/agent-rules.md 16513
- docs/adr/1630-f1525-registration-one-closed-engine-cylinder.md 9865
- crates/rcfd-engine/src/lib.rs 496
