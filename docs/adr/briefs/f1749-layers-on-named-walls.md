# Brief: F-1749, prism layers on the named walls of a mesh that is brought (lead, 2026-12-31)

Branch: layers-on-named-walls
Items: F-1749
ADR: 1805
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-31
Size (lead): partial; 3; 0; 0; 116385

The lead gave this work in a message; the agent filed it here, because no brief file was issued. The message gave no size: the Size (lead) line is the agent's.

## Reading list

- docs/process/agent-rules.md 16513
- docs/adr/1627-f1523-registration-prism-layers-around-any-closed-surface.md 15455
- docs/adr/1623-f1497-registration-a-closed-surface-becomes-a-volume-mesh-from-the-project-tools.md 12242
- crates/rcfd-mesh/src/boundary_layers.rs 37138
- crates/rcfd-workspace/src/build/surface.rs 17163
- crates/rcfd-workspace/src/import_report.rs 17874

## Task (the lead's message, shortened)

> A user brings a finished tetrahedral mesh of a free shape with a mirror plane, an inlet and an outlet and wants prism layers on the walls only. `tetrahedralize_with_layers` gives a whole closed shell layers or none.
>
> Part 1, layers: for a mesh that is brought, first height, growth and count for each named group; the other groups stay exactly on their planes (points at the edge between a wall and a plane slide in the plane, not off it); sharp corners get lower layers or none, and the report says where and how much area has the full stack. Look first at what F-1523 offers and extend it; no new mesh builder. No new tool: an argument of what exists, and mind the limit of the tool list.
>
> Part 2, warning: import and check name a group that is nearly plane with single points off its plane, with the largest distance and the place. Decide the threshold from the group's size and the local cell size and register it. A really curved group must stay silent.
>
> Registration with limits before the code, on general shapes with known answers (a straight round pipe cut by a mirror plane, a bend, a box with a sharp step): volume kept, planes exactly plane, angle at the wall below 85 degrees, no negative cells, share of wall with the full stack, and one flow case with a known answer where layers must improve the wall friction. Part 2 may land first by itself. Planted faults that must be caught, including a point that leaves the mirror plane.

## Goal

The task, as ADR 1805 states it.
