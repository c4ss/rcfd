# ADR 1681: F-1596 registration: a window shows a mesh, its making, and then the run

Status: **REGISTERED 2026-12-27, written before any code of F-1596 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1596-mesh-window.md` ([the brief](briefs/f1596-mesh-window.md)). Rules: `docs/process/agent-rules.md`, version 10. Branch `mesh-window` from main 56ed41d39, with the branches of F-1521 (pull request 1497) and F-1580, F-1581 (1525) merged locally.

Size (agent): partial; 1; 0; 2; 400000

## The gap, read from the code

| Asked | Today |
|---|---|
| a scene of a mesh | `check_scene` and `check_object` (`windows.rs`) read everything through `stored_at`, which opens the field store of a run. Without a run nothing can be shown |
| a mesh as a store | there is one already: `mesh.preview` (ADR 0732) writes a store with a mesh and no snapshot to `.rcfd/previews/<mesh hash>/`, for the case editor |
| colours for a mesh | `cell_measure` (`meshes.rs`) gives non-orthogonality, skewness and aspect ratio for each cell |
| whole cells in a cut | a cut is the plane's section through the cells (`derive.rs`, `slice`), in triangles |
| edges | none: a scene has triangles and streamlines (ADR 1667 names the gap) |
| the stages of a mesh | `import_mesh` and `build_mesh` answer at their end and leave no trace before. The chain of F-1497 (pull request 1505) goes through surface, tetrahedra and quality inside one call |
| the person sees it meanwhile | yes, in principle: the Studio reads the windows through an engine process of its own, so it is not held up while Claude waits for the tool |

## Design

**D1. A mesh is read as a store with one snapshot.** `scene` takes `mesh` in place of `run`: a mesh file as `list_meshes` names it, or a case file, whose mesh is the one a run of it starts on. The engine writes it once to `.rcfd/scenes/<mesh hash>/`: the mesh and the three measures as fields of the cells. Surface, cut, camera, picking, range and opacity then go the way they go for a run. The window file names the store by its hash only, 16 hexadecimal digits, and the Studio reads no other form. The eight stores used last are kept, and those that an open window shows. A case whose mesh is over the cell limit of the server is refused before it is built, as today.

**D2. What can be drawn of it.** `surface` and `cut`. `field` is `patch` (surface only; each patch one colour, its name in the legend), or one of the three measures; without it `patch` for the surface and `non_orthogonality` for the cut. `iso`, `streamlines` and probes are refused with the reason. A mesh of solid elements is refused by name; see "Not covered".

**D3. The cut of a mesh shows whole cells:** every cell with a corner on or below the plane and a corner on or above it, and at least one that is not on it. Its faces towards cells outside this set are drawn. For a run a cut stays the section, with its bytes of today.

**D4. Edges.** `edges: true` or `false` on `surface` and `cut`, `true` by default for a mesh and `false` for a run. Drawn are the sides of the cells' faces, each once; not the diagonals of the triangles a face is drawn with. On the section of a run they are the lines where the plane meets the faces. More than 2 000 000 segments are not drawn and the legend says so; the surface is.

**D5. The making.** `import_mesh` and `build_mesh` write `.rcfd/making/<mesh name>.json` when they begin, at each stage and at the end: tool, process, start, and for each stage its state (`waiting`, `now`, `done`, `not made`, `failed`), its seconds and the numbers known. The stages are:

| Stage | Numbers | Picture |
|---|---|---|
| surface | triangles, area, regions | the surface with its edges, when it is ready |
| inside | cells and points, when it is ready; before that only the time it has taken | none until it is ready, and the window says "no picture of this stage", with the surface left on the screen |
| layers | layers and cells in them; `not made` for a tool that makes none | none of its own |
| quality | the largest and the mean of each measure, faces above 70 degrees | the mesh coloured by its measure |

A tool that does not go through a stage says `not made`; an import has only "read" in place of surface and inside. No percentage is given, because none of the methods knows one. The record of a process that no longer lives reads as "ended without a result". Writing it can never fail the build: an error is dropped, with a note in the answer.

**D6. The window may be opened first.** `mesh` may name a mesh file of `meshes/` that is not there yet. The window then says that it waits, and follows a making of that name. The camera is worked out from the first picture and is left alone after that; when the person holds it, it is never moved.

**D7. The run.** A window of a mesh goes on with the newest run started after the window was opened whose case is the scene's case, or whose `mesh_hash` is that of the scene's mesh file, as soon as that run has stored a snapshot. The objects, their edges and the camera stay. `patch` and the measures give way to `speed`, else to the first field the run stores, and the legend says so. The cut becomes the section. `follow: false` in the scene keeps the mesh. A run without a field store leaves the mesh and the window says why.

**D8. No new tool or argument** ([ADR 1599](1599-f1463-registration-the-tool-list-stays-small.md)). One text is added to the description of `open_window`, 286 bytes, after "The last stored snapshot is shown.":

> In place of run, mesh: a mesh file of the project or a case shows the mesh itself, surface and cut coloured by patch, non_orthogonality, skewness or aspect_ratio; the window follows the mesh while it is made and then a run on it. edges: true on a surface or cut draws the cells' edges.

**D9. No page worked by hand is changed.** Everything is in the window of a scene.

## Checks

| Id | What | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| M1 | the scene of a mesh file and of a case, box of 4 x 3 x 2 cells: patches, triangles, box, one colour for each patch | 6 patches, 104 triangles, the box exact | counted: 52 outer faces, two triangles each | equal | exact | code verification |
| M2 | whole cells: the same box cut through the middle of a layer, and on a plane between two layers | 6 cells and 12 cells (layers of 3 x 2), whole | counted by D3 | equal | exact | code verification |
| M3 | edges of its surface, and of a surface of triangles | 104 and 1.5 for each triangle, each once, no diagonal | counted: a closed surface of 52 four-sided faces has 104 sides | equal | exact | code verification |
| M4 | edges on a run at rest and on one whose mesh moves (F-1581), at three times | the end points are points of that time's mesh, equal after rounding to `f32` | the lead's task; ADR 1667 W1 | equal | exact | code verification |
| M5 | the measures in the store against `cell_measure` | equal bits | the same function | equal | exact | code verification |
| M6 | the stages: a build held at each stage by the test; the window's words and picture at each | as D5, and never a picture or a number that is not known | the lead's task | as stated | exact | code verification |
| M7 | a build that is refused, and one whose process ends | "failed" with the refusal; "ended without a result" | D5 | as stated | exact | code verification |
| M8 | a window opened before the mesh is there; then the mesh; then a run of its case, in the packaged Studio | one window, three pictures in this order, and the camera the person has turned stays, bit for bit | the lead's task | as stated | exact | code verification |
| M9 | the delay from a written stage to the window | 15 s on a hosted machine | the bound of the older window tests (ADR 1625 K5) | 2 s | 7 | code verification |
| M10 | wrong scenes: `mesh` with `run`, `iso`, a probe, a path outside the project, a case over the cell limit, a changed hash in the window file | refused at its key; nothing written, nothing read | ADR 1533 | as stated | exact | code verification |
| M11 | the tool list | at most 286 bytes more, and at most 99 200 with what has landed by then | ADR 1599 S1 | 286 | exact | unchanged default output |
| M12 | bytes of the meshes that `build_mesh` and `import_mesh` write; pictures and window files of scenes without the new keys | equal | rule 3 | equal | exact | unchanged default output |
| M13 | the existing tests, but for the lines below; clippy, fmt, type checks, `process_report.py --check` | pass | rules | pass | exact | unchanged default output |

**Planted faults,** committed: the diagonals of the triangles drawn as edges (M3); a stage that has not ended called done (M6).

**Existing files that must change,** with the maintainer's word. Until then the code is written and these are left out:

1. `crates/rcfd-mcp/tests/golden/tools_list_project_f270.json`, `open_window`: the text of D8, and the same in the code.
2. `crates/rcfd-mcp/tests/windows_f1421.rs`, line 558: `list(&["show", "run", "field", "range", "opacity", "patch"])` becomes `list(&["show", "run", "field", "range", "opacity", "patch", "edges"])`.
3. The same file, line 528: `list(&["version", "run", "objects", "camera"])` becomes `list(&["version", "run", "objects", "camera", "mesh", "follow"])`. F-1532 (pull request 1511) adds `"chart"` to the same list; whoever lands second keeps both.

## Decision rule

**Done** if M1 to M13 are met and both faults are caught. **Partial** if the stages of F-1497's chain are not in it because its pull request has not landed, or if a row is missed. **Todo** if M1, M2 or M8 fails.

## Not covered

The mesh of a solid case. A picture of the tetrahedra while they are being made. STEP and prism layers (F-1534, F-1523): their stages have a place in D5 and are filled when those items land. Meshes made by a program outside rcfd, which are seen from their import on. A mesh over the cell limit. Films.

## Open questions for the maintainer

1. May the three changes above be made? (a) Yes, exactly as written (recommended). (b) No: a scene of a mesh then works, but nothing tells Claude of it and two existing tests fail, so it cannot land.
