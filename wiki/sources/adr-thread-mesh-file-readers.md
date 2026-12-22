---
type: source
tags: [adr-thread, mesh, import, exodus, calculix, cgns, gmsh]
sources: []
origin: docs/adr/ (ADR list below)
origin_commit: d9f1af34a
created: 2026-12-22
updated: 2026-12-22
status: draft
---

# ADR thread: reading meshes made elsewhere (Exodus II, CalculiX, CGNS, units and periodic links)

**Origin:** the ADRs in the table below, `docs/adr/` at d9f1af34a, and [docs/mesh-import.md](../../docs/mesh-import.md) (summary: [[doc-mesh-import]]).
**Kind:** ADR thread (registrations with result addenda), 2026-11-30 to 2026-12-18. The ADRs that only repeat a check are named in the text.
**How read:** the result sections of the ADRs of the second table were read in full. The ADRs of the first table were read by a script-made digest only (its opening, the start of its design, its decision lines, result addenda and lead notes, each cut to a length), so a detail missing here may still be in the ADR. The section of docs/mesh-import.md on each format was read in full.

ADR 0932 scoped a flexible mesh import: which formats rcfd reads, which names it keeps, and which tools show them. It put Exodus II and CalculiX before CGNS.

## Current state

| Format | Flow case, `check-mesh`, `convert` | `import_mesh`, `inspect_mesh` | Solid case | Not read |
|---|---|---|---|---|
| Exodus II, classic or 64-bit offset (`.exo`, `.e`) | yes, by the first bytes (F-1127 done, ADR 0958) | yes (F-1036 done, ADR 0951) | yes | netCDF-4 files, which are HDF5: refused with the reason (F-1139 done, ADR 0987) |
| CalculiX `.inp` | yes (F-1137 done, ADR 0962) | yes (F-1037 done, ADR 0957) | yes | wedges by default; the opt-in library entry `read_file_with_prisms` reads them (F-1159 done, ADR 1087) |
| CGNS on HDF5 (`.cgns`) | yes, by extension and first bytes (F-1232 done, ADR 1242) | yes | not stated in ADR 1242 | several HDF5 layouts (roadmap gap of F-014) |

- **CGNS has no outside check.** The reader (F-014 partial, ADR 1214, [[adr-thread-cgns-and-hdf5]]) and the writer (F-103 partial, ADR 1216) were tested on files this repository made: "no file written by the CGNS library has built a mesh", and no written file has been opened in a third-party viewer. The registry rows `cgns` and `hdf5` stay `NotSupported`.
- **Length unit at import** (F-1024 done, ADR 0992): `import_mesh` takes `length_unit` and stores it with the source hash and the region inventory in `meshes/<name>.import.json`. It does not set `mesh.scale`. Rule RP101 of `validate_case` reads this file ([[adr-thread-validate-case-diagnostics]]).
- **Gmsh `$Periodic` links** are read into translational and rotational pairs (F-1025 done, ADR 1006).
- **Region roles.** An evaluation set of four meshes with known roles and a scorer (F-1022 done, first ADR 0935) measures how well names and shapes suggest a role.

## ADRs

| ADR | Date | Kind | Item | Question | Outcome | Superseded by |
|---|---|---|---|---|---|---|
| [0932](../../docs/adr/0932-scoping-proposal-named-mesh-regions-and-region-setup-from-the-mcp-server.md) | 2026-11-30 | scoping record | F-1021 to F-1037 | Flexible mesh import | items entered; Exodus and CalculiX before CGNS |  |
| [0935](../../docs/adr/0935-f1022-registration-region-role-eval-set-and-scorer.md) | 2026-11-30 | registration | F-1022 | Evaluation set and scorer | partial | 0939 |
| [0939](../../docs/adr/0939-f1022-registration-adr-0935-checks-run-unamended.md) | 2026-11-30 | registration (re-run) | F-1022 | ADR 0935 run unamended | done |  |
| [0951](../../docs/adr/0951-f1036-registration-exodus-classic-reader.md) | 2026-11-30 | registration | F-1036 | Exodus II reader | done |  |
| [0958](../../docs/adr/0958-f1127-registration-exodus-flow-case.md) | 2026-11-30 | registration | F-1127 | Exodus in the flow case and the command line | done |  |
| [0987](../../docs/adr/0987-f1139-registration-adr-0964-checks-run-again-unamended.md) | 2026-12-04 | registration (re-run) | F-1139 | The refusal of HDF5 Exodus files | done |  |
| [0957](../../docs/adr/0957-f1037-registration-calculix-decks-with-every-face-label.md) | 2026-11-30 | registration | F-1037 | CalculiX decks with every face label | done |  |
| [0962](../../docs/adr/0962-f1137-registration-calculix-flow-case.md) | 2026-11-30 | registration | F-1137 | CalculiX decks in the flow case | done |  |
| [1087](../../docs/adr/1087-f1159-registration-calculix-wedges-opt-in.md) | 2026-12-05 | registration | F-1159 | CalculiX wedges, opt-in | done |  |
| [0992](../../docs/adr/0992-f1024-registration-adr-0990-checks-run-again-unamended.md) | 2026-12-04 | registration (re-run) | F-1024 | Length unit, sidecar and warnings at import | done |  |
| [1006](../../docs/adr/1006-f1025-registration-adr-0936-checks-run-unamended.md) | 2026-12-05 | registration (re-run) | F-1025 | Gmsh periodic links | done |  |
| [1146](../../docs/adr/1146-f1138-registration-exodus-suffixes-in-help.md) | 2026-12-16 | registration | F-1138 | `.exo` and `.e` in the help text | done |  |
| [1214](../../docs/adr/1214-f014-registration-cgns-unstructured-reader.md) | 2026-12-16 | registration | F-014 | CGNS unstructured reader | partial: no public sample file |  |
| [1216](../../docs/adr/1216-f103-registration-cgns-hdf5-unstructured-export.md) | 2026-12-16 | registration | F-103 | CGNS export | partial: one gate check missed; no outside check |  |
| [1242](../../docs/adr/1242-f1232-registration-cgns-import-routes.md) | 2026-12-18 | registration | F-1232 | `.cgns` in the case, the command line and the import tools | done; 13 of 13 comparisons bit for bit |  |

### Earlier runs and small follow-ups

| ADR | Date | Kind | Item | Question | Outcome | Superseded by |
|---|---|---|---|---|---|---|
| [0936](../../docs/adr/0936-f1025-registration-gmsh-periodic-sections-into-periodic-pairs.md) | 2026-11-30 | registration | F-1025 | Gmsh periodic links | partial: the hexahedral channel samples held no node map | 1006 |
| [0954](../../docs/adr/0954-f1037-registration-calculix-inp-reader.md) | 2026-11-30 | registration | F-1037 | CalculiX decks with every face label | partial: mutation M6 not caught | 0957 |
| [0959](../../docs/adr/0959-f1135-registration-calculix-same-shape-names.md) | 2026-11-30 | registration | F-1135 | CalculiX element labels C3D8R, C3D8I, F3D8, DC3D8, F3D4 and DC3D4 read as linear shapes | done; a test edit (R1) approved after the fact on 2026-12-04 |  |
| [0961](../../docs/adr/0961-f1136-registration-calculix-surface-elements.md) | 2026-11-30 | registration | F-1136 | CalculiX 2D elements as surface groups | done; it stopped at an existing test and went on with the maintainer's answer of 2026-12-04 |  |
| [0964](../../docs/adr/0964-f1139-registration-exodus-hdf5-refusal.md) | 2026-11-30 | registration | F-1139 | The refusal of HDF5 Exodus files | partial: K3 and G1 amended | 0987 |
| [0990](../../docs/adr/0990-f1024-registration-import-mesh-length-unit-sidecar-and-warnings.md) | 2026-12-04 | registration | F-1024 | Length unit and sidecar at import | partial: C2, C7 and G1 met only after amendments | 0992 |
| [1009](../../docs/adr/1009-f1060-registration-gmsh-periodic-links-paired-geometrically.md) | 2026-12-05 | registration | F-1060 | Periodic patches without a node map in the file | done, opt-in | 1061 (repeat) |
| [1061](../../docs/adr/1061-f1060-registration-adr-1009-checks-run-again-unamended.md) | 2026-12-05 | registration (re-run) | F-1060 | ADR 1009 again | done, the same result |  |
| [1073](../../docs/adr/1073-f1157-registration-type-13-refusal-text-without-a-run-of-spaces.md) | 2026-12-05 | registration | F-1157 | The refusal text for a wedge in the Gmsh solid reader | done |  |
| [1091](../../docs/adr/1091-f1159-registration-adr-1087-checks-run-again-on-the-final-code.md) | 2026-12-05 | registration (re-run) | F-1159 | ADR 1087 again | done; 4 of 4 comparisons bit-equal |  |
| [1237](../../docs/adr/1237-f1229-registration-inp-suffix-in-help.md) | 2026-12-18 | registration | F-1229 | `.inp` in the help lines | done; hosted gate run 50276426185 |  |

- **Periodic patches without a node map** (F-1060): `GmshOptions.periodic_without_node_map`, read through `read_file_with_options`. The largest offset error is 0 and check G3 gives 4.154e-16; 42 of 42 rows of K1 hold.
- **ADR 0959:** 5 of 5, 2 of 2 and 64 of 64 cases, 7 of 7 mutations caught.

## Open questions

- A CGNS file written by the CGNS library, with terms that allow it in the repository (F-014).
- The element type numbers of CGNS follow the order of the standard's text and are "not yet confirmed on a library-written file" (ADR 1214). ADR 1210 Addendum 3 has since confirmed two of them, `NGON_n` and `NFACE_n`.

## Related

- [[adr-thread-cgns-and-hdf5]] (the HDF5 layer below the CGNS reader)
- [[doc-mesh-import]], [[doc-interchange-formats]], [[rcfd-io]], [[mesh-generators]]
- [[adr-thread-mesh-recipes-and-build-mesh]], [[adr-thread-validate-case-diagnostics]], [[adr-thread-mcp-tools]]
- [[adr-thread-early-meshing]] (the first readers), [[adr-thread-tet-mesher-output-checks]]
- [[roadmap-meshing-and-mesh-formats]]
