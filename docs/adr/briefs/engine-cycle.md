# Brief: F-1525, one closed cylinder (lead, 2026-12-27)

Branch: engine-cycle
Items: F-1525
ADR: 1630
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-27
Size (lead): not given; not given; not given; not given; 71143

The lead gave this work as a message; the agent filed it here. The reading list is the agent's. The item is the first of the engine programme that ADR 1628 plans; that record is not on main yet.

## Goal

> New workspace crate `crates/rcfd-engine`, no third-party crate, library only. One closed cylinder: slider-crank volume, first law, burnt and unburnt zone, Wiebe heat release, wall heat by a published correlation. Acceptance: no heat and constant properties: p V^gamma constant to 1e-6; all heat at top dead centre: efficiency 1 - r^(1-gamma) to 1e-6; first law over a cycle to 1e-8; order of the time integration shown; same input same bits; a planted fault caught.

The next items build on it: valves between the cylinder and two given pressures (F-1530), then the first torque curve of one bore (F-1531). Tests run hosted, through the draft pull request only.

## Reading list

- docs/process/agent-rules.md 16513
- docs/architecture.md 3968
- crates/rcfd-reactor/src/mech.rs 35079
- crates/rcfd-reactor/src/equil.rs 10026
- crates/rcfd-reactor/src/pollutants.rs 2612
- crates/rcfd-cli/tests/workspace_graph.rs 2945
