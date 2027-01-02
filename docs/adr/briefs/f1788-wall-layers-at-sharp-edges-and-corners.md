# Brief: F-1788, wall layers at sharp edges and corners (lead, 2027-01-01)

Branch: layers-library
Items: F-1788
ADR: 1844
Rules version: 10
Model: Claude Opus 5.6
Issued: 2027-01-01
Size (lead): todo; 0; 0; 0; 152545

The lead gave this work in a message; the agent filed it here, because no brief file was issued. The message gave no size: the Size (lead) line is the agent's.

## Reading list

- docs/process/agent-rules.md 16513
- docs/adr/1805-f1749-registration-prism-layers-on-the-named-walls-of-a-brought-mesh.md 28281
- docs/adr/1627-f1523-registration-prism-layers-around-any-closed-surface.md 15455
- crates/rcfd-mesh/src/boundary_layers.rs 66630
- crates/rcfd-workspace/src/build/surface.rs 25666

## Task (the lead's message, shortened)

> A full layer at sharp edges, or a clear refusal there, matters more than speed.
>
> Shapes for the rows, all general: a step in a duct (an edge that sticks into the flow), a groove (an inner edge), a cone on a cylinder with a sharp rim, and a corner of three faces, with opening angles from 30 to 330 degrees. For each: share of the wall with the full count, least height, steepest angle, y+ at the edge in a small flow, continuity at rest.
>
> Ways to weigh: one direction per face side at an edge with cells filling the fan between them; heights that shrink step by step towards the point; nothing else silently.
>
> Until the cure is there, and for whatever it cannot do: a key for the user, `"incomplete": "stop"` as the default, which refuses the mesh and names every place (group, coordinates, reason, size), and a second value that lets the mesh through with a warning. This part is small and comes first, as an addition to the layers request.

## Goal

Both parts, as ADR 1844 states them.
