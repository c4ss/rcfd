# Brief: F-1446, why a duct with a resistance outlet blows up with simplec_boundary_compensation

Branch: f1446-resistance-outlet
Items: F-1446
ADR: 1587
Rules version: 8
Model: Claude Opus 5.6
Issued: 2026-12-26
Size (lead): not given; -; -; -; 113939

The lead gave this work by message. The agent put it on record here, so that the registration has a brief to cite.

F-1446 (key resistance-outlet-with-boundary-key), ADR 1587, acceptance as in the proposal of ADR 1572.

/goal The cause of the blow-up of the duct with a resistance outlet under solver.simplec_boundary_compensation = true is named and shown by a control that removes only it, and the list of tests, records and shipped cases that the key would move as a default is complete, each by name; in a draft pull request with green hosted checks.

1. Fan runs are repeated with that key on (F-880, F-1439): say early whether other outlets whose pressure follows the flow (radial equilibrium, opening, vent, fan curve) can fail the same way.
2. If the repair is small and only acts with the key on, propose it with its cases in the record; build it only if no existing test moves. No default changes.
3. F-1444 (porous inlet) works in pressure.rs and simple.rs; keep the changes apart. Another agent has the open room.
4. Hosted only, ubuntu-24.04, 2 hosted jobs at a time, 8 job hours.

## Reading list

- docs/process/agent-rules.md 15042
- docs/adr/1572-f1428-diagnosis-the-cells-beside-an-inlet-into-a-porous-zone.md 12359
- docs/adr/0102-wave41b-simplec-boundary-compensation-forward-vent.md 26011
- docs/adr/1570-f1438-registration-why-the-steady-room-around-a-free-standing-fan-diverges.md 24310
- crates/rcfd-api/tests/duct_diagnosis.rs 20443
- crates/rcfd-api/tests/lumped.rs 15774

