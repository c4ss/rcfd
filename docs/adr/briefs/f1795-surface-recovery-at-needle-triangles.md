# Brief: F-1795, the surface recovery runs away at needle triangles (lead, 2027-01-01)

Branch: needle-recovery
Items: F-1795
ADR: 1851
Rules version: 10
Model: Claude Opus 5.6
Issued: 2027-01-01
Size (lead): todo; 0; 0; 0; 132118

The lead gave this work in messages; the agent filed it here, because no brief file was issued. They gave no size: the Size (lead) line is the agent's.

## Reading list

- docs/process/agent-rules.md 16513
- docs/adr/1468-f1377-registration-the-stl-surface-that-gives-no-mesh-on-linux.md 15955
- docs/adr/1760-f1676-registration-the-volume-mesher-ends-with-a-mesh.md 14442
- crates/rcfd-mesh/src/tetmesh.rs 70929
- crates/rcfd-mesh/src/tetmesh/face_angle.rs 14279

## Task (the lead's messages, shortened)

> The plan is right, including that a surface that works today keeps its mesh bit for bit. Register it: surface recovery runs away at needle triangles, general shapes only.
>
> Every step that can take longer than 10 s must write a line, and a step without headway must end with its place.

## Goal

As ADR 1851 states it.
