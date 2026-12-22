---
type: source
tags: [interface, io, formats]
sources: []
origin: docs/interchange-formats.md
origin_commit: d9f1af34a
created: 2026-11-22
updated: 2026-12-22
status: draft
---

# Interchange formats, registers and GLB validation

**Origin:** [docs/interchange-formats.md](../../docs/interchange-formats.md) at `origin/main` 2e94e5ef (F-119, F-124, F-117, F-280; ADR 0011, ADR 0184) Re-read at d9f1af34a on 2026-12-22: the difference since the last reading, in full; the unchanged text was not read again.
**Kind:** reference page

## Summary

The interchange formats rcfd converts, reads and writes, their library entry points, and what is not done or not verified; also registers, the GLB checker, the format registry and the Nastran-style structural load deck. See [[interchange-formats]].

## Key points

- Hostile-input rules of ADR 0011 section 1 for all parsers: no panic on any byte sequence (every prefix plus 3000 deterministic mutations); no allocation sized from an untrusted header count; hard caps "file 1 GiB, 50 million items, 4096 blocks"; located errors (`line N`, `byte offset N` / `record N`, JSON pointers). Caps in `crates/rcfd-io/src/guard.rs`.
- `rcfd convert <in> <out>`: mesh -> STL, STL -> STL, mesh -> Tecplot `.dat`, mesh -> XDMF `.xmf` (+ raw `.bin`), Plot3D grid -> mesh.
- Surface readers OBJ and glTF 2.0 (F-280, ADR 0184): length unit is a required argument and never guessed; boundary types never guessed; no case key or CLI uses them yet; "Blender and FreeCAD output is untested".
- Not done: no HDF5 heavy data in the XDMF writer (F-119, stays `partial`); ~~CGNS/HDF5 (F-103) not delivered~~ (see the two new sections below); EnSight Gold writer not reachable from `rcfd convert` and its `hexa8` node order and binary widths "are from memory ... and unverified"; Tecplot polyhedral and binary `.plt` unsupported. Third-party checks with VTK 9.6.2 via `scripts/check_interchange.py`.
- Registers (F-124): named boolean cell masks; library statistics; "there is no mesh adaption (refinement) in rcfd yet".
- GLB validation (F-117): `rcfd_post::glb_check::validate_glb`, rules G1-G8 of ADR 0011 section 4; `scripts/validate_glb.js` runs the Khronos validator.
- Format registry: 14 supported formats with a conformance round trip; cgns and hdf5 registered `NotSupported`.
- Fluent reader: "written from memory of a public description ... its source is UNVERIFIED"; checked as a black box against `elbow.msh`.
- Nastran-style deck: bit-exact round trip; PLOAD4 and TEMP layouts verified from pyNastran pages; GRID order, element node orders, CHEXA continuation and PLOAD4 sign "Unverified (recalled)"; `RCFDQ` is the repository's own heat-flux card. "No third-party solver has read these decks."

- **HDF5, a read-only core** (F-014, ADR 1211): `rcfd_io::hdf5` reads HDF5 files from the public specification, with no HDF5 library: superblock versions 0 to 3, object headers 1 and 2, old-style and compact groups, fixed and floating numbers, fixed-length strings, compact and contiguous storage. Checksums are verified; every address is checked against the file size, so a cut or corrupted file gives an error and no panic. "No case key, command or import route uses it yet", and no file written by the HDF5 library was read by its checks.
- **CGNS, unstructured, in HDF5 form** (F-014, ADR 1214): `rcfd_io::cgns::read_file` reads one base with one unstructured zone: tetrahedra, pyramids, wedges, hexahedra, MIXED, NGON_n with NFACE_n, and boundary conditions as patches. Structured zones, several zones and higher-order elements are refused by name. The numbers of the element types are derived from the order of a list in the standard, "a derivation that no file written by the CGNS library has yet confirmed".
- **CGNS export** (F-103, ADR 1216): `rcfd_io::cgns_write` writes one zone through a small private HDF5 writer; read back by the reader above, "not yet opened in a third-party viewer".
- F-014 and F-103 are partial for that reason: no file of the CGNS library has been read, and none written here has been opened elsewhere ([[adr-thread-mesh-file-readers]]).

## Contradictions with the wiki

> [!warning] Contradiction (within the repo docs)
> The HDF5 section says chunked storage and filters (ADR 1212) and dense groups (ADR 1213) are refused "for now", and the CGNS section repeats it. The gap of F-014 in `docs/roadmap.json` lists "compact and dense groups and attributes, contiguous, chunked and filtered data; ADRs 1211 to 1213" as built. The code has them: `crates/rcfd-io/src/hdf5/chunk.rs` reads chunked storage and its filters, `dense.rs` beside it dense groups and attributes, and the same section of the page describes how unwritten chunks read (line 84). So the "refused" sentences (lines 87 and 112) are stale. ADRs 1212 and 1213 are not ingested yet.

> [!warning] Contradiction (within the repo docs)
> "there is no mesh adaption (refinement) in rcfd yet" (registers section) vs. [[doc-case-schema-mesh-generators]], whose `[mesh.adapt]` table (F-342, ADR 0262) runs a solution-adaptive refinement loop. The registers sentence predates F-342.

## Pages this source informs

- [[interchange-formats]], [[rcfd-io]], [[rcfd-post]], [[unverified]], [[provenance]]
- [[adr-thread-cgns-and-hdf5]] (the ADRs of the HDF5 and CGNS sections)
