# Brief: F-1573, a named surface is reshaped by a few numbers (lead, 2026-12-31)

Branch: f1573-reshape
Items: F-1573
ADR: 1757
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-31
Size (lead): not given; not given; not given; not given; 114588

The lead gave this work as a message; the agent filed it here.

## Goal

The rest of F-1573 (its acceptance is in the roadmap) on the common part of F-1662. Also:

- a move that would spoil a cell names the place and the largest share of the move that still works;
- where it can, the move is spread over more cells before it is given up;
- for flow meshes and solids; patch names and prism layers at walls live through it.
- Registration first, planted faults, no existing test edited, no test on the machine of the project.

## Reading list

- crates/rcfd-mesh/src/reshape.rs 17319
- crates/rcfd-mesh/src/transform.rs 10463
- crates/rcfd-api/src/mesh_transform.rs 13452
- crates/rcfd-api/src/mesh_exclude.rs 7456
- crates/rcfd-mesh/src/quality.rs 19216
- crates/rcfd-api/src/solid_case/growth/shape.rs 17756
- docs/adr/1665-f1524-plan-shapes-flow-through-still-parts-and-solid-parts.md 12624
- docs/adr/1744-f1662-registration-a-surface-grows-where-the-stress-is-high.md 16302
