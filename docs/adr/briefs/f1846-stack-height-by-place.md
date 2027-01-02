# Brief: F-1846, the height of the wall layers by place, and a table of what was reached (lead, 2027-01-02)

Branch: stack-by-place
Items: F-1846
ADR: 1902
Rules version: 10
Model: Claude Opus 5.6
Issued: 2027-01-02
Size (lead): todo; 0; 0; 0; 80513

The lead gave this work in a message; the agent filed it here, because no brief file was issued. They gave no size: the Size (lead) line is the agent's.

## Reading list

- docs/process/agent-rules.md 16513
- docs/adr/1805-f1749-registration-prism-layers-on-the-named-walls-of-a-brought-mesh.md 30000
- docs/adr/1844-f1788-registration-wall-layers-at-sharp-edges-and-corners.md 34000

## Task (the lead's message, shortened)

> One stack height does not suit a part with narrow places: in a groove or a bore much less of the wanted height is reached, and the free cells there are then many times the last layer, which nobody sees without a script of their own.
> Part 1, small, first: after a build with layers, and in inspect/check of a mesh that has layers, a table by wall group: height wanted, height reached (smallest, tenth, middle and largest share by area), layers reached, and the size of the free cell over the last layer (middle and worst, with the place); a warning above a limit you fix beforehand with its reason.
> Part 2: the height may differ by wall group and by place: where there is less room the whole stack shrinks (first height kept, growth or count adapted as the user says), passing over smoothly, with a registered limit on how fast the height may change along the wall, and at the edge between two groups without a step. Look first at what is there, and write what is missing; don't build a second way beside it.
> General shapes only: pipe with a groove, step in a bore, two walls that close in on each other.

## Goal

As ADR 1902 states it.
