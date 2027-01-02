# Brief: F-1838, a surface that is not closed or not turned alike is refused at the first try (lead, 2027-01-02)

Branch: surface-faults-first
Items: F-1838
ADR: 1894
Rules version: 10
Model: Claude Opus 5.6
Issued: 2027-01-02
Size (lead): todo; 0; 0; 0; 30955

The lead gave this work in a message; the agent filed it here, because no brief file was issued. They gave no size: the Size (lead) line is the agent's.

## Reading list

- docs/process/agent-rules.md 16513
- docs/adr/1760-f1676-registration-the-volume-mesher-ends-with-a-mesh.md 14442

## Task (the lead's message, shortened)

> `volume_mesh` tries 9 times with smaller edges (108 s and 247 s in a hosted run) on a surface whose triangles are not turned alike, and then advises a smaller size, which can never help. It should run `surface_faults` first, refuse at the first try, name the place and the number of edges, and say what to do (turn the piece). Same for open and doubled edges if they end the same way. Look at the callers: where they check already, nothing may be said twice. Words of existing messages that tests compare stay.

## Goal

As ADR 1894 states it.
