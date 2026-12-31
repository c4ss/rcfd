# Brief: F-1605, reports over a part of the volume (lead, 2026-12-27)

Branch: engine-port-reports
Items: F-1605, F-1499
ADR: 1690
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-27
Size (lead): not given; not given; not given; not given; 187000

The lead gave this work as a message; the agent filed it here together with the registration. The reading list and its total are the agent's.

## Goal

From the message:

> Reports over a part of the volume. A region, given as a box, a cylinder (axis, two ends, radius) or a cell zone, for: the volume mean of a stored field, the mass weighted mean, and angular_momentum. The reports run during the run like every other, so the Studio draws them, and a stop criterion on a report's change must work with them if one exists for reports.
>
> Decide and register: how a cell on the edge of the region counts (centre inside, or the cut part of its volume; say what each costs in accuracy on a coarse mesh, with a limit), a moving mesh (region fixed in space, cells enter and leave), a region with no cell (refused at build time), runs on several parts and threads (sum independent of the split).
>
> Checks on general cases by hand: solid-body rotation, linear fields, a region cut by cells, the split.

The complaint behind it, from a design session: the mean pressure in one part of a vessel and the turning of the gas in another part had to be made by a script from the written solution, so they existed only for the last state and nobody could see whether they had settled.

The same message asks for amendment 1 of ADR 1624, which takes the words of one application out of F-1499.

## Reading list

- docs/process/agent-rules.md 17000
- docs/adr/1624-f1499-registration-port-flow-reports-in-the-case-file-on-any-mesh.md 14000
- crates/rcfd-post/src/port_flow.rs 8000
- crates/rcfd-post/src/surfaces.rs 30000
- crates/rcfd-post/src/integrals.rs 28000
- crates/rcfd-api/src/sim.rs 40000
- crates/rcfd-api/src/schema.rs 30000
- crates/rcfd-api/src/decomp.rs 20000
