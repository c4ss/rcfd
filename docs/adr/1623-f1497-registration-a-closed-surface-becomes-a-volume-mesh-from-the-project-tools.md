# ADR 1623: F-1497 registration: a closed surface with named regions becomes a volume mesh from the project tools and the command line

Status: **REGISTERED 2026-12-27, written before any code of F-1497 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Rules: `docs/process/agent-rules.md`, version 10. Brief: `docs/adr/briefs/f1497-surface-to-volume.md` ([the brief](briefs/f1497-surface-to-volume.md)), the lead's message. The item is not on the roadmap on main yet.

Size (agent): done; 0; 0; 0; 90000

## The acceptance

Accepted by the lead on 2026-12-27, not yet on the roadmap:

> 1. The cylinder-in-box STL gives the mesh of the library chain bit for bit; regions become patches; an open surface is refused by place and nothing is written; a rebuild gives equal bytes.
> 2. Claude can go from an STL, an OBJ or a glTF in the project folder to a run without writing a file by hand.
> 3. The answer names the cells, the quality and where the surface is open or bad.
> 4. No new tool; the tool list stays below 99 200 bytes.
> 5. Layers and a size field can be appended later as options of the same recipe step.

## What there is, from the code

The parts exist and no tool joins them: the readers (`rcfd_io::stl`, `obj`, `gltf`), `surface_remesh::remesh`, `tetmesh::tetrahedralize`, `TetMesh::to_mesh`, and the native file with its recipe that `build_mesh` writes (ADR 0988). The chain runs only in tests, such as `crates/rcfd-io/tests/stl_cylinder_in_box.rs`. The faults of a surface are counted (`surface::diagnose`) but not placed. `import_mesh` of a surface file ends in an error of the Gmsh reader.

## Design

**D1. A family `surface` of `build_mesh`.** It is no generator: it has no shape of its own, only a file of the project. Its parameters:

| Parameter | Meaning | Default |
|---|---|---|
| `file` | the surface, a path in the project: `.stl`, `.obj`, `.gltf`, `.glb` | none, required |
| `unit` | the length unit of the file, as the OBJ reader takes it (`m`, `mm`, `in`, ...). No surface format states it safely, so it is never guessed | none, required |
| `size` | the longest edge wanted, m | none, required |
| `size_min` | the shortest edge the curvature may ask for, m | `size / 10` |
| `curvature_angle` | the angle one edge may span on a curved surface, rad | 0.5 |
| `feature_angle` | edges with a sharper angle are kept, degrees | 40 |

These are the numbers of the library chain (`SizeField::Curvature`, `RemeshOptions`, `TetOptions`), with one option on: `refuse_collinear` (ADR 1477), which changes nothing where no such triangle arises.

**D2. The regions.** An ASCII STL gives one region for each `solid`, OBJ and glTF one for each object, as their readers do. Solids of one name are one region; a binary STL, or a solid without a name, is the region `surface`. A region becomes the patch of its name. Vertices are joined where their coordinates are equal bit by bit.

**D3. Orientation.** Which side of a shell is the fluid follows from how the shells lie in each other: a shell inside an even number of others must point outward, inside an odd number inward. CAD programs write a body outward, also where the flow is around it. A shell that points the wrong way is turned, and the answer says which. Whether a shell lies in another follows from the winding number, the sum of the solid angles of its triangles over 4 pi, with the function that `crates/rcfd-mesh/src/overset.rs` already has.

**D4. A bad surface is refused by place.** Error 1003 with one entry for each fault: each open loop (edges, centre, extent, regions beside it), and edges with more than two triangles, neighbours that point different ways, and vertices where two sheets touch (count, first place, extent, regions). At most 20 entries, and the message says how many there are. Nothing is repaired without a word, and nothing is written. An error of the mesher is given with its own text.

**D5. Quality.** 85 degrees between the face normal and the line of cell centres is the hard limit, that of `check_mesh`: a mesh above it is refused with the worst face and not written. The share of the internal faces above 70 degrees is reported in every answer. **Both are the lead's decision of 2026-12-27.** The 70 degrees of ADR 0112 were set for the structured passage meshes; no mesh of tetrahedra from this mesher was ever held to them.

**D6. The answer** is that of the other families, with `surface` (file, hash, unit, triangles, area, volume, extent in metres, shells turned, notes of the reader) and `quality` (largest and mean angle, faces and share above 70 degrees, largest skewness, smallest cell volume).

**D7. The cell limit** is judged twice. Before the mesh is made: a surface of area A cut in edges no longer than 4/3 of `size` (the length at which the remesher splits) has at least A / (sqrt(3)/4 (4/3 size)^2) triangles, and a tetrahedron has 4 faces, so a quarter of that is a lower bound of the cells. This stops a wrong unit at once. Then on the mesh itself, before anything is written.

**D8. Verify** reads the parameters from the recipe and the surface from the project, compares the hash of each file read (a glTF may have a `.bin` beside it), and refuses a changed one by name.

**D9. The command line:** `rcfd project build-mesh <dir> <name> [--family <f>] [--param <key>=<value>]... [--verify] [--reason <text>]`, the twin of the tool for every family.

**D10. How Claude finds it.** `import_mesh` of a surface file says that it is a surface and gives the call to make. The refusal of an unknown family lists the names, as today. The text of `build_mesh` in the tool list is a golden and stays; a sentence for it is prepared as a patch for the maintainer.

### The interface for what comes later

The recipe step, all of it:

```json
{"form": 1, "steps": [{
  "kind": "build", "family": "surface",
  "params": {
    "file": {"value": "geometry/duct.stl", "default": false},
    "unit": {"value": "mm", "default": false},
    "size": {"value": 0.01, "default": false},
    "size_min": {"value": 0.001, "default": true},
    "curvature_angle": {"value": 0.5, "default": true},
    "feature_angle": {"value": 40.0, "default": true}
  },
  "sources": [{"path": "geometry/duct.stl", "hash": "fnv64:..."}],
  "rcfd_version": "..."
}]}
```

- **An option that is added later is a parameter that is recorded only when it is given.** So a recipe of today, its file and its verify keep their bytes. This is the one difference from the rule that every default is written.
- Two names are kept free and refused as unknown until their items bring them: **`layers`** (prism layers on named regions; an object) and **`regions`** (sizes inside the volume, F-1527; a list of boxes with a size each).
- In the library the chain is one function, `rcfd_mesh::surface_volume::volume_mesh(&TriSurface, names, &VolumeOptions) -> Volume`. `VolumeOptions::new(size)` fills the rest, so a new field breaks no caller. The order is: faults, orientation, remesh, **(layers may shrink the surface here)**, fill, solver mesh, **(or add cells here)**. The layers belong to this function and not to the tool.
- The tool reads an option in `crates/rcfd-workspace/src/build/surface.rs`, in one place, `options()`.

## Checks

Surfaces: **C**, the cylinder in a box of `stl_cylinder_in_box.rs` (size 1.0, two regions); **D**, a duct 2 x 1 x 1 m with the regions `inlet`, `outlet` and `walls`, size 0.25. Both are written by the tests.

| Id | Clause | Check | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| B1 | 1 | C as STL through the tool against the chain written out in the test as in `stl_cylinder_in_box.rs`: points, faces, owners, neighbours, patches | equal bits | the acceptance | equal | exact | code verification |
| R1 | 1 | D: patch names; area of each patch against the exact one; volume against 2 m^3 | names equal; 1e-12 relative | flat regions; round-off | 1e-15 | 1000 | code verification |
| F1 | 1, 3 | D with one triangle of `walls` left out; one turned; a fin on an edge; two boxes that touch in a vertex | 1003; the place within 1e-12 m of the exact one; the region named; the project folder unchanged | the acceptance | as stated | exact | code verification |
| F2 | 1 | `file` missing, outside the project, of another type; `unit` missing or unknown; `size` 0, negative, or below `size_min`; an unknown parameter; `layers`; `regions` | 1003 at `/params/<key>`, folder unchanged | D1 | as stated | exact | code verification |
| O1 | 1 | C with the cylinder written outward; D written inside out | volume equals that of the surface with the right signs to 1e-10; the answer names the turned region | S2 of ADR 0093 | 1e-14 | 1e4 | code verification |
| V1 | 1 | verify of C and D; then with a changed surface | equal bytes; refused with the file named | the acceptance | equal | exact | code verification |
| S1 | 2 | D as STL, OBJ, glTF with a `.bin`, and GLB, vertices in one order; D in mm with `unit` `mm` | equal bits for the four; the volume to 1e-6 for mm | ADR 0184; the glTF coordinates of D are exact in 32 bit | equal | exact | code verification |
| Q1 | 3 | C and D: largest angle; share of the internal faces above 70 degrees; the answer against the same numbers counted in the test | 85 degrees; **2 %**; equal | D5; 2 % is my own bound, no record gives one | 80; 0.5 % | 4 | solution verification |
| L1 | 3 | a limit of 100 cells: D with size 0.01 (stopped before the mesh) and 0.25 (after it) | 1004, folder unchanged | ADR 1448 | as stated | exact | code verification |
| W1 | 2 | by the tools of the MCP server alone: `build_mesh`, `new_case`, `check_case_mesh`, `validate_case`; then the case runs, laminar, inlet 1 m/s, nu 0.1 | no error; the flow that leaves equals the flow that enters to 1e-6 | the acceptance | 1e-9 | 1000 | code verification |
| W2 | 2 | by the command line: the files of `build-mesh` against those of the tool; `rcfd run` of the case | equal bytes; exit status 0 | the acceptance | equal | exact | code verification |
| W3 | 2 | `import_mesh` of the STL | refused; the text names `build_mesh`, `surface` and the three required parameters | D10 | as stated | exact | code verification |
| T1 | 4 | `tool_list_size_f1463`, `project_list_f270`, unedited | pass | the acceptance | 97 796 bytes | 1.01 | unchanged default output |
| N1 | rule 3 | `build_mesh_f1088`, `build_mesh_box_3d_f1094`, `cell_limit_mesh_tools_f1365`, `mesh_f272`, `migrate_case_f1102` (3 crates), `stl_cylinder_in_box`, unedited | pass | rule 3 | pass | exact | unchanged default output |
| G1 | rule 7 | the hosted checks of the pull request; `process_report.py --check` | pass | rule 7 | pass | exact | code verification |

The tests run on ubuntu-24.04 and Windows. Bits are compared inside one run, not between systems.

**Mutation,** committed: the orientation of D3 is left out. O1 must fail. **Planted, not committed:** the region tag is dropped in the STL reader; R1 must fail.

**Tests:** `crates/rcfd-workspace/tests/surface_volume_f1497.rs` (B, R, F, O, V, S, Q, L), `crates/rcfd-mcp/tests/surface_volume_f1497.rs` (W1, W3), `crates/rcfd-cli/tests/build_mesh_f1497.rs` (W2). **Pages:** `docs/meshing.md`, `docs/mesh-import.md`, `docs/mcp-tools.md`.

## Decision rule

**Done** if every row holds and both faults are caught. **Partial** if only the 2 % of Q1 misses: then the measured share is reported and the bound stays. A miss of 85 degrees, B1, F1 or V1 is **not done**.

## Not covered

- Layers and sizes inside the volume, which are the next items. Without layers a turbulent wall flow on such a mesh is not to be trusted.
- The time for large surfaces: the remesher searches every triangle for every point (F-1527). Meshes here have a few thousand cells.
- Closing gaps, joining vertices that nearly touch, surfaces that cut themselves (the mesher refuses them, without a place), a box around a body as an option, STEP and IGES.
- Boundary types: every patch is of kind wall in the file, as `to_mesh` makes it, and the case gives the condition.

## Cost

About 1 of 4 job hours, my own bound; the lead gave none.

## Addendum 1 (2026-12-28): the checks on Windows

Pull request check [52201793940](https://github.com/c4ss/rcfd/actions/runs/52201793940) of batch 41 (pull request 1534, commit `4b0ade3cd`), Windows, release. The check as a whole is red because of three tests in two other files; one of them, `inspect_mesh_families_f1158` F3, comes from this item: the new family brings the test project to 53 meshes and the list gives 50 when no number is asked for. An edit of that test is with the maintainer. The list itself is right.

- B1, R1, F1, F2, O1, V1, S1, Q1, L1, W1, W2 and W3 pass (12 tests). Q1 prints no numbers in this log, so only its limits are known to hold: 85 degrees and 2 %.
- T1 passes. N1 passes: `build_mesh_f1088`, `build_mesh_box_3d_f1094`, `cell_limit_mesh_tools_f1365`, `mesh_f272`, `migrate_case_f1102`, `stl_cylinder_in_box`, unedited.
- The committed mutation makes O1 fail, as registered.

**Open:** the same tests on ubuntu-24.04, which that check does not run; the planted fault of R1, which nobody has run; G1, with the edit named above. No row that has a result is missed but G1.
