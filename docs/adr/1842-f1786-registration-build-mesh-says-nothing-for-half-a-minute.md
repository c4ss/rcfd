# ADR 1842: F-1786 registration: build-mesh says nothing for half a minute

Status: **REGISTERED 2027-01-01, before any measurement for F-1786 and before any code.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1786-build-mesh-says-nothing-for-half-a-minute.md` ([the brief](briefs/f1786-build-mesh-says-nothing-for-half-a-minute.md)). Rules: `docs/process/agent-rules.md`, version 10.

Size (agent): todo; 0; 0; 0; 33795

## What was found

`rcfd project build-mesh --family surface` with an STL file of half a pipe, 14,336 triangles, took 31 to 33 s in run 53108415645 of F-1779 and wrote nothing meanwhile. Each refinement of the volume took 0.1 s of it. With 8,064 triangles it took 9 to 10 s, with 3,584 about 3 s. The time grows a little faster than the square of the number of edges along a side.

Which step takes the time is not known. Candidates are the remesher of the surface, the search for triangles that cross, the repair of steep faces after the refinement, and the search for the faults of the surface.

## Plan

1. One profile of the release program with `perf` on that surface, `ubuntu-24.04`.
2. If the time is in a loop over all pairs, it gets a search by place. The meshes stay equal to the last bit.
3. Otherwise the step writes a line to the log every 10 s, as the refinement does (ADR 1835 H5).

| Row | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| B1 | the share of each step in the time, from the profile | none, reported | a diagnosis | unknown | | code verification (measured only) |
| B2 | after a repair: the meshes of the three pipes, straight and turned, and those of the existing tests | equal to the last bit | the lead's request | equal | exact | unchanged default output |
| B3 | after a repair: the time of the pipe of 14,336 triangles; or, with lines of progress, the longest silence | at most 10 s | the lead's request in F-1779, no step silent for more than about 10 s | unknown | | code verification |

The design of the repair and its planted fault come in an amendment after B1.

## Decision rule

**Done** if B2 and B3 hold and the planted fault is caught.
