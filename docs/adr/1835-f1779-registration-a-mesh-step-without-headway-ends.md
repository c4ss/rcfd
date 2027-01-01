# ADR 1835: F-1779 registration: a mesh step without headway ends with a message

Status: **REGISTERED 2027-01-01, before any measurement for F-1779.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1779-a-mesh-step-without-headway-ends.md` ([the brief](briefs/f1779-a-mesh-step-without-headway-ends.md)). Rules: `docs/process/agent-rules.md`, version 10.

Size (agent): todo; 0; 0; 0; 45020

## What was found

Run 53098290000 of F-1749 made the tetrahedral mesh of half a straight pipe, 14,336 triangles, with `tetrahedralize` and its defaults, without layers. It had not ended after 1400 s and had said nothing. The same pipe turned in space took 118.5 s together with writing and reading the file and had 120,538 cells.

**The cause is not known.** The fillings with layers of F-1749 were slow because the first refinement added points until its limit, 100 for each point of the surface, and the second one with spaced points gave the mesh (ADR 1805, amendment 5). That may be so here; no measurement says it yet.

## What is known from reading the code

- `tetrahedralize` and the volume part of the family `surface` (`volume_mesh`) use the same refinement and the same limit of points. What F-1676 bounded there is the recovery of the surface, not the refinement. So a user of `build_mesh` or `rcfd project build-mesh` with a surface file **can probably reach it**, and up to eight more tries with finer edges may follow. The family makes the surface again with even triangles first, which may avoid it. Row D3 decides.
- With a Gmsh script the mesh is Gmsh's own; this mesher does not run. `rcfd` has no command `mesh`; its commands that make a mesh of a surface are those two.
- A case with `[dynamic_mesh.remeshing]` fills a box with it once, at the start.
- Nothing is written while it runs.

## Measurements

A program on a branch for runs only, `ubuntu-24.04`, one thread, each case at most 600 s. The mesher gets lines for this branch that print, and change no result.

| Row | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| D1 | half a pipe, straight and turned, with 32, 40, 48 and 64 edges round and steps along in proportion: for the first and the second try the time, the rounds, the points and the cells still bad, about every 5 s | none, reported | a diagnosis | unknown | | code verification (measured only) |
| D2 | where the last 1000 points before the end of a try lie: the smallest box around them, the shortest distance to the nearest point before them, and why their cells were split (radius over shortest edge, or size) | none, reported | a diagnosis | unknown | | code verification (measured only) |
| D3 | the same surfaces as an STL file through `rcfd project build-mesh --family surface`, with a size equal to their edges: time, and which try gave the mesh | none, reported | a diagnosis | unknown | | code verification (measured only) |
| D4 | where the time of a round goes: the search for bad cells, the insertion, the sorting of cells into inside and outside | none, reported | a diagnosis | unknown | | code verification (measured only) |

**What would show which cause.** Points that grow evenly while the bad cells do not fall, in a small box with ever shorter distances: a refinement that runs away at a place. Points all over the volume: a size that cannot be met. Few points and much time: a search that is slow, so not a question of headway at all.

## What is wanted, not yet designed

1. A step that makes no headway ends, with a message that names the place and the reason.
2. No step of the mesher is silent for more than about 10 s.
3. Meshes that are made today stay as they are to the bit. A smaller default limit of points would change that, so it is the maintainer's decision; the first thing to design is a limit on headway.

The repair gets its design, rows and planted faults in an amendment, after the lead has seen the numbers.

## Decision rule

This registration is **todo** until the repair is done. The measurements decide the rank only: first if D3 shows that a user reaches it, later if not.
