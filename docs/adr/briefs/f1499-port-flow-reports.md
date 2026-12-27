# Brief: F-1499, port-flow reports in the case file on any mesh (lead, 2026-12-27)

Branch: engine-port-reports
Items: F-1499
ADR: 1624
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-27
Size (lead): not given; not given; not given; not given; 182000

The lead gave this work as two messages; the agent filed it here after the registration. The reading list and its total are the agent's.

## Goal

The acceptance of the first message:

> `mesh.generator = "valve_axisym"` and the report types `discharge_coefficient` (compressible and incompressible form, both reference states named by the user, none guessed), `flow_coefficient`, `tumble_ratio` and `swirl_ratio` run from a case file and equal the library to 1e-12; a set-up that has no meaning is refused by name before the run (missing reference area or pressure, an axis that is zero, a report on a patch that carries no flow); a small shipped example case of a valve at fixed lift (coarse, stated as a demonstration and not as a validation) so that Claude can set up and read a port flow through the assistant tools without new tools; cases of today keep text, hash and bits; a planted fault is caught.

The second message, before the registration, takes the generator out: mesh builders are to go completely. The report types stay, on any mesh by named patches, regions and cell zones, above all on imported meshes. The tests use a mesh file with named regions, built by plain library calls or an existing fixture. No example that needs a valve builder; without a fitting imported fixture the example is left out and that is said.

## Reading list

- docs/process/agent-rules.md 17000
- docs/adr/1220-engine-milestone-scoping-record.md 30000
- docs/adr/1222-engine-e2-registration-port-flow-metrics.md 17000
- crates/rcfd-post/src/port_flow.rs 8000
- crates/rcfd-api/src/sim.rs 60000
- crates/rcfd-api/src/schema.rs 30000
- crates/rcfd-api/src/case.rs 20000
