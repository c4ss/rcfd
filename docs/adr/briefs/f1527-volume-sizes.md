# Brief: F-1527, large surfaces and sizes inside the volume (lead, 2026-12-27)

Branch: volume-sizes
Items: F-1527
ADR: 1631
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-27
Size (lead): not given; not given; not given; not given; 93000

The lead gave this work as messages; the agent filed them here. The reading list is the agent's.

## Goal

> Size field inside the volume and the search tree, on a branch stacked on surface-to-volume. Requested sizes met in a box region; one million cells within a registered hosted time; today's meshes keep their bits. Put the biggest hindrance first: the run time that grows with the square of the triangle count, since real shapes have 50 000 to 500 000 triangles. Two more things: (a) flow around a body needs the outer box in the file: a simple box option (size around the body, named sides) or several surface files in one call would save every user a CAD step; propose which, smallest first, and put it into F-1527 or its own item; (b) nearly touching vertices are not joined: a stated tolerance option, off by default, with a count in the answer.

## Reading list

- docs/process/agent-rules.md 17000
- docs/adr/1623-f1497-registration-a-closed-surface-becomes-a-volume-mesh-from-the-project-tools.md 15000
- crates/rcfd-mesh/src/surface_remesh.rs 36000
- crates/rcfd-mesh/src/tetmesh.rs 25000
