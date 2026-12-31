# Brief: F-1616, the surfaces of a solid run have their names

Branch: solid-surface-names
Items: F-1616
ADR: 1699
Rules version: 10
Model: Claude Opus 5.6
Issued: 2026-12-27
Size (lead): not given; -; -; -; 137023

The lead gave this work by message. The agent put it on record here, so that the registration has a brief to cite.

/goal The points below, written and committed locally, on top of Studio batch 44.

1. The surfaces of a solid run appear with the names of the mesh, and of the bodies (`<body>.<set>`) when those are there, everywhere a flow run's patches do: `open_window`, colour on one surface, hide and show, and the lists Claude reads.
2. Faces in several sets, faces in no set, second-order faces, and a mesh file that was changed or removed since the run: each has a stated behaviour.
3. Runs that exist already gain the names if the mesh is unchanged, by the hash recorded at the start. If none is recorded, that is said and nothing is guessed.
4. `result.vtu` and `report.json` keep every byte. A flow run is untouched. No new page, no new tool, no changed tool text.
5. Mesh files stay confined to the project, as F-1603 has it.

## Reading list

- docs/process/agent-rules.md 16513
- docs/adr/1533-f1421-registration-named-windows-each-with-one-scene.md 17578
- docs/adr/1681-f1596-registration-a-window-shows-a-mesh-and-its-making.md 18221
- crates/rcfd-workspace/src/solid_run.rs 18001
- crates/rcfd-workspace/src/windows.rs 66710
