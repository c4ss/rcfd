# Brief: F-1537, burnt gas in chemical equilibrium (lead, 2026-12-27)

Branch: burnt-equilibrium
Items: F-1537
ADR: 1642
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-27
Size (lead): not given; not given; not given; not given; 85454

The lead gave this work as a message; the agent filed it here. The reading list is the agent's. The branch stands on engine-cycle (F-1525).

## Goal

> Dissociation of the burnt gas: burnt-gas properties at equilibrium by pressure and temperature, from what rcfd-reactor already has (F-112), as an option beside the frozen gas, checked against published equilibrium values the agent opens itself, cost per cycle stated.

The first torque curve (F-1531) uses the option and states the difference in torque with and without it.

## Reading list

- docs/process/agent-rules.md 16513
- docs/adr/1630-f1525-registration-one-closed-engine-cylinder.md 9865
- crates/rcfd-engine/src/cycle.rs 9447
- crates/rcfd-engine/src/gas.rs 4524
- crates/rcfd-reactor/src/equil.rs 10026
- crates/rcfd-reactor/src/mech.rs 35079
