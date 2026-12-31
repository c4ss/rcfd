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

## Amendment 1 (2026-12-27, before any code): meshes made outside rcfd, and four points the code needs

The lead accepted this registration with one addition. The complaint came from a mesh that a script makes with Gmsh, and by "Not covered" the window would show nothing until `import_mesh`. That sentence of "Not covered" is withdrawn. Read for this: the script of the design loop, which calls `generate(3)` once, writes one `.msh` file and ends.

**A1. One command for a script,** and no MCP tool:

```
rcfd project mesh-making <dir> <mesh> --stage <surface|inside|layers|quality> --state <now|done|failed|not-made>
    [--surface <file.stl>] [--triangles <n>] [--cells <n>] [--points <n>] [--tool <text>] [--pid <n>] [--reason <text>]
rcfd project mesh-making <dir> <mesh> --end <done|failed> [--reason <text>]
```

`<mesh>` is the name the mesh will have in `meshes/`, with its extension. The command writes the record of D5. The first call for a name, a call after an end and a call with another `--pid` begin a new record. `--surface` goes with `--stage surface --state done`: a surface in STL, text or binary, as Gmsh writes it after `generate(2)`. Its solids are the regions. The window then shows that surface with its edges while the script fills it. The page `docs/mesh-import.md` gets a section with a script.

**A2. All of it is untrusted input.**

| Given | Limit |
|---|---|
| mesh name | the rule of `import_mesh` (`check_mesh_name`): one component of letters, digits, `-`, `_`, `.`; so no name leaves `.rcfd/making/` |
| surface | a file inside the project by `rcfd_project::paths` (no link, no drive or stream syntax), `.stl`, at most 128 MiB and 2 000 000 triangles, finite coordinates, at most 256 solids. It is read once and drawn from a copy in `.rcfd/scenes/<hash>/`; the file itself is not shown or kept open |
| texts | at most 200 characters, control characters taken out; shown as data, never as words of the Studio |
| numbers | whole, 0 to 2^53 |
| `--pid` | a process that lives now; its name is looked up and kept with it, so another process with the same number does not count as the script |
| the record, when it is read | at most 64 KiB, only the known keys in their form; anything else reads as no record |

**A3. A script that dies.** With `--pid` the record reads "ended without a result" once that process is gone. Without it the window says when the last word came, and does not say that the script still works. A script that ended well while its mesh is not in `meshes/` yet reads "made; not imported yet". A refusal changes nothing and has exit code 1, so that a script can go on.

**A4. Where the surface is kept.** A mesh needs closed cells, and a surface of several regions has none. So the picture of a surface is one GLB file in `.rcfd/scenes/<hash>/`, with triangles and edges by region. `rcfd post derive` gives it to the Studio, which checks the hash as in D1.

**A5. The run (D7), made exact.** A run cannot colour a surface by `speed`. So `patch` and the measures give way to `p`, else the first stored field, on a surface; and to `speed`, else the same, on a cut. If an object cannot be drawn from the run (a patch it does not have), the window stays with the mesh and says why.

**A6. The quality stage (D5)** costs a pass over the mesh. `build_mesh` and `import_mesh` make it only when an open window shows this mesh, and say `not made` otherwise. Neither the answer nor its time changes for anyone who has no such window.

**A7. Probes in a window of a mesh** are refused also after it has gone on to a run; the refusal names the run, and a window of that run takes them. (F-1597 changed this: D8 of [ADR 1682](1682-f1597-registration-the-person-sees-and-follows-what-claude-reads.md).)

| Id | What | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| M14 | a script's stages through the command, with a surface and a mesh recorded from Gmsh: the words and the picture at each stage, then `import_mesh`, in one window | regions, triangles and edges as counted in the recorded file (three sides for two triangles); the window goes from surface to mesh | A1 | equal | exact | code verification |
| M15 | wrong input: names with `/`, `\`, `..`, a drive, a device name; a surface outside the project, not STL, cut short, with a number that is not finite, over 2 000 000 triangles by its header; a text of 201 characters; a dead `--pid`; a record with a foreign key or a path for a hash | refused, or read as no record; no file made or changed outside `.rcfd/making` and `.rcfd/scenes` | A2 | as stated | exact | code verification |
| M16 | a script that is ended after "inside: now" | "ended without a result", and the surface still shown; without `--pid` no claim that it works | A3 | as stated | exact | code verification |

Gmsh is not used in hosted tests. The two files are recorded once from a box with three named surfaces and kept beside the test, with the script that made them. The decision rule is as before, with M14 to M16 among the rows.

## Answer of the maintainer (2026-12-27)

Question 1: yes, exactly as written. The lead relayed it with its record (points 50 to 52, approved 2026-12-27 18:16 UTC). The three changes are a commit of their own, before the code. Amendment 1 adds no words to the tool list.

## Amendment 2 (2026-12-27, before any code): when a tool writes a making

Existing tests list every file that `build_mesh` changes (`build_bladed_rotor_blade_f1083.rs` line 187 among them), and a record for a project that has never had a window helps nobody. So `import_mesh` and `build_mesh` write the record of D5 only in a project that has a folder `.rcfd/windows`; it is looked for at each stage, so a window opened during a build finds the record at the next stage. Until then that window says that it waits, which is what it knows. The command of A1 always writes, because a script calls it for this purpose. A refused build in a project with windows leaves a record "failed" with the refusal, and no other file.

## Amendment 3 (2026-12-27, before its code, after the engine and the page were written and before any run): a read-only server writes nothing

The code as written made the store of D1 in `list_windows`, also in a server started with `--read-only`, as the Studio's own is. No rule allows that, and the lead refused it. `preview_mesh` keeps its picture in the answer, not in the project.

**R1.** A read-only server neither makes nor removes a folder of `.rcfd/scenes`. It draws what is there. If the picture of the mesh as it is now is missing, the window keeps a script's surface or shows no mesh, and says that this server only reads the project and which call makes the picture. A run on that mesh is followed as before.

**R2.** So that the person's window does not wait, the writers make it. After each call of a tool that is not a read tool and was not refused, a server that may write makes the missing pictures of the meshes in open windows, and `rcfd project mesh-making --end done` does the same. Without a window of a mesh this reads the window files and nothing else. With one, and only when its mesh or case has changed, the answer comes after the picture. `list_windows` of a server that may write makes it too. A file put into `meshes/` by hand has its picture after the next such call.

| Id | What | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| M17 | a mesh file put in place by hand, listed by a read-only server; then a write tool of the other server; the same with a changed file and with a build | no file made, changed or removed by the first; it says why; after the second the first shows the mesh | R1, R2 | as stated | exact | code verification |
| M18 | a scene with `mesh` and `chart` | refused at `scene.mesh`, nothing written | ADR 1637 D1 | as stated | exact | code verification |
