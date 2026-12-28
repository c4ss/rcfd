# ADR 1699: F-1616 registration: the surfaces of a solid run have their names

Status: **REGISTERED 2026-12-27, written before any code of F-1616 and before any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. Brief: `docs/adr/briefs/f1616-names-of-solid-surfaces.md` ([the brief](briefs/f1616-names-of-solid-surfaces.md)). Rules: `docs/process/agent-rules.md`, version 10.

Size (agent): done; 0; 0; 1; 95000

## What was read

`solid_run.rs`, `derive.rs`, the windows with their probes, readings and stage, `Mesh::from_cell_faces`, `SolidCase::mesh_with_sets`, the runner's record of the mesh, and the Studio's `scene/load.ts`.

**The cause.** The windows never read `result.vtu`. They read the field store, `runs/<id>/fields/store.rts`. `cell_mesh` in `solid_run.rs` makes the store's mesh from the elements and hands over no boundary (`from_cell_faces(points, &cells, &[])`), so every outer face falls into `defaultFaces`. The surface sets are in the model at that moment and are dropped.

**Beside it.** `cell_mesh` takes the first four nodes of every face of a wedge, also of its triangles, which have three. A static project run with `mesh.prisms` cannot write its store so. The line is replaced here.

## Design

**D1, a new run.** The store's mesh gets the surface sets of the model. A set is matched to faces by corner nodes, so a second-order face counts as its corners and its mid-edge nodes play no part. Only outer faces count: a face between two elements is no surface that can be shown, and a set with none but such faces has no name here. Sets of a case with several bodies come by whatever name the model has, `<body>.<set>` with F-1576, without more code.

**D2, a face in several sets.** The patches of a mesh cannot overlap. The sets are taken from the smallest to the largest, equal ones by name. A set none of whose faces is taken yet becomes a patch. A set that meets an earlier one is kept in full as a face zone `surface:<name>` of the store. So every name always means all of its faces, and none is silently cut short. No flow mesh has such a zone, so nothing changes for flow.

**D3, a face in no set.** It stays in `defaultFaces`. A face that only sets of the second kind hold is there too. A set that is itself called `defaultFaces`, which a mesh reader makes of the faces without a name, is not given twice.

**D4, one place for the names.** `surfaces::names` and `surfaces::faces` give the patches and then the zones of D2. The objects of a scene, a probe on a patch, a mean over a patch, a place to go to and the edges ask there. The lists in refusals (`possible`) come from it.

**D5, a picture of what is no patch.** The Studio reads the outer surface from the store and picks a patch by its number. For a zone, and for the runs of D6, the object says `derive: {kind: "patch", patch, field, edges}` and the Studio lets the engine make the triangles, as it does for a cut. `patch` is a kind for the windows only, as `edges` is: `derive_picture` does not offer it and refuses it as before.

**D6, a run that is there already.** Its store has nothing but `defaultFaces` and is not rewritten. When it is read, the names are found again from `case.snapshot` and the mesh file, and only if all of this holds:

- the snapshot has the hash in `run.json`;
- the case reads a mesh file, `run.json` has its hash, and the file has that hash now;
- the file lies in the project: the path in `run.json` is project-relative and passes `resolve_in`, which refuses links and ways out, as F-1603 has it. Nothing else is opened;
- the mesh made of it now is the stored one to the last bit.

A case that makes its mesh itself (`box`, `fan_blade`) has no mesh file and so no hash of one; its whole recipe is the snapshot, whose hash is recorded, and the fourth point must hold. That is not a guess.

Else the run keeps `defaultFaces` alone, and the refusal of a name says why: the mesh file has changed since the run, is gone, lies outside the project, or no hash was recorded for it. The bodies of F-1576 have several files and the record has no hash for them: that is said too.

In such a run every set is a zone and `defaultFaces` stays what the store has: the whole outer surface. The names stay while the project is open, also if the file changes later, since they were true of the run. A refusal is looked at again when the file changes.

**D7, what does not change.** `result.vtu` and `report.json`; the store of a flow run; the store of a solid run whose mesh has no surface set; tool names, arguments and texts. In the store of a solid run with sets the outer faces stand in another order and its mesh hash differs. Points, cells, field values and the inner faces are the same.

## Checks

"Hosted" is as in ADR 1533. S: `crates/rcfd-mcp/tests/solid_surfaces_f1616.rs`, with the real runner. The mesh is a box of 4 x 2 x 2 blocks of second-order tetrahedra. The expected faces are found in the test from the coordinates of the stored mesh, not from the sets. U: `solid-surfaces-f1616.spec.ts`, unit.

| Check | What | Limit | Source | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|
| S1 | a new run: the names in the refusal of an unknown one | the sets of the mesh with outer faces, and `defaultFaces` | D1, D4 | equal | none | code verification |
| S2 | triangles and box of each name, also of two sets that overlap | those of the faces found from the coordinates | D1, D2 | equal | none | code verification |
| S3 | faces in no set; a set of inner faces only | in `defaultFaces`; no name | D1, D3 | equal | none | code verification |
| S4 | the engine's picture of a zone: triangles, values, edges | the faces of S2, the stored values of their cells | D5 | equal | none | code verification |
| S5 | the same run with the store as it was written before: the names, and every file of the run | as S1 and S2; every byte kept | D6 | equal | none | code verification |
| S6 | the mesh file changed; removed; no hash in `run.json`; a path out of the project | no names, `defaultFaces` still shown, and the reason of D6 | D6 | all four | none | code verification |
| S7 | a mean over a zone and a probe on it | area by hand; the point lies on it | D4 | 1e-12 relative | none | code verification |
| S8 | `result.vtu` and `report.json` of S1 against `rcfd solid` | every byte, but for the folder named in the report | bounds | equal | none | unchanged default output |
| U1 | the arguments of the new kind, and what is refused | those of D5 | D5 | all | none | code verification |
| U2 | what decides that an object is read again | another surface reads again | D5 | all | none | code verification |
| T1 | existing tests and goldens, those of flow runs with them | pass, none edited | bounds | pass | none | unchanged default output |
| T2 | type checks, clippy, `process_report.py --check`, the planted faults apply | pass | rules | pass | none | unchanged default output |

**Planted faults**, each a patch beside its test: the hash of the mesh file not compared (S6); a set that meets another one cut to its free faces (S2).

## Decision

`done` if S1 to S8, U1, U2, T1 and T2 are met and both planted faults are caught; else `partial` with the misses named.

## Not covered

- Runs without a field store: every analysis but the static one, and cases with shell sections.
- Overlapping groups of a `.msh` file: its reader gives a shared face to one group before the solid case sees it.
- An existing run on a mesh whose rebuilding takes long: the names are found once for the server and once for each picture of a zone.
- The old field view, which shows the whole surface.

## Addendum 1 (2026-12-28): the first hosted runs

Selected gate on Windows, on the merge with batches 41 and 42; 16 test files, chosen by name.

| Run | Commit | fmt, clippy, feature isolation | Tests |
|---|---|---|---|
| 52255880538 | 5a282d010 | pass | 123 passed, 4 failed, 1 ignored |
| 52259332936 | 6d20ddecf | pass | 126 passed, 1 failed, 1 ignored |

**S1 to S8 are met** in the second run. In the first, S5 and S6 passed and the test of the others stopped in S4: it read the refusal of `patch` in `derive_picture` as an answer of the tool, but the schema refuses it before, as a JSON-RPC error (-32602). The test now reads it so. S7 and S8 ran for the first time in the second run. Nothing in the program was changed between the two.

The other failures of the first run were not of this item: a directory link in the set-up of `attach_f1595.rs`, and a line end after the tool list golden. Both are repaired.

**T1 is open.** The existing tests of the selection pass but one: `v1` of `value_state_f1456.rs` reads the mesh of a run whose mesh moves as one mesh for the whole run, which F-1580 refuses. The test and the field store are the same as in batch 42. The full gate has not run on this merge.

**Also open:** U1 and U2 (Studio unit tests, not part of these runs), and the planted faults, which are only known to apply. So there is no verdict yet.
