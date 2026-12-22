---
type: source
tags: [mesh, import, io, reference]
sources: []
origin: docs/mesh-import.md
origin_commit: d9f1af34a
created: 2026-11-22
updated: 2026-12-22
status: stable
---

# Mesh import: Fluent `.msh` / `.cas` (F-118)

**Origin:** [docs/mesh-import.md](../../docs/mesh-import.md) at d9f1af34a (first read at 2e94e5ef; the whole page re-read on 2026-12-22, the Fluent part unchanged in what it says)
**Kind:** user reference page

## Summary

rcfd imports the mesh (not the case setup) from Fluent `.msh` and `.cas` files. Binary input is unverified against real files.

## Key points

- `mesh.source = "file"` with `mesh.file = "x.msh"` (or `.cas`) accepts Fluent, Gmsh and OpenFOAM meshes; family chosen from the first byte (`(` Fluent, `$MeshFormat` Gmsh). `rcfd check-mesh` and `rcfd convert` read the same files.
- Provenance: written "from memory of a public description of the section layout; which description is not recorded"; no vendor software or source used ([[provenance]], [[clean-room]]).
- Sections read: 0/1 (ignored), 2 (dimension), 10/2010/3010 nodes, 12/2012/3012 cell zones (shapes rebuilt from faces, so polyhedra work), 13/2013/3013 faces (mixed and polygonal), 45/39 zone names.
- Zone types map to wall / inlet / outlet / symmetry; unknown types become a generic patch whose kind is guessed from its name. 2-D meshes are extruded one layer of prisms of depth 1 (`frontAndBack` empty patch).
- Unused sections are listed (`note: Fluent sections not read: ...`), "Nothing is dropped silently".
- Refused with explicit errors: periodic zones and shadow faces, hanging-node parents, axisymmetric axis zones, gzip, HDF5 (`.cas.h5`).
- Binary layout "was not tested against a Fluent-written binary file"; little-endian assumed.
- Tests: `crates/rcfd-io/src/fluent.rs`, `crates/rcfd-cli/tests/fluent.rs`, `crates/rcfd-io/tests/fluent_public.rs` reading the OpenFOAM-11 tutorial `elbow.msh` (GPL, fetched, never vendored): 537 nodes, 918 triangles; extruded volume matches the shoelace area to 5e-16.

## New since 2e94e5ef

The page now also covers Gmsh solid meshes with quadratic elements and shell groups, the native file `.rcfdmesh`, Exodus II, CalculiX decks, CGNS and the import sidecar ([[adr-thread-mesh-file-readers]], [[adr-thread-mesh-recipes-and-build-mesh]]). What each part says:

- Format choice in a flow case, in this order: OpenFOAM folder, native mesh magic, Exodus magic `CDF`, `.inp` whose first character is `*`, then Fluent and Gmsh. Exodus is told by its content, CalculiX and CGNS need both the extension and the content.
- Gmsh periodic links (F-1025): each link whose node map covers two named patches becomes a periodic pair; one that cannot be mapped is left unpaired and named in the notes. Only a library caller can ask for pairing of links with an empty node map (F-1060, tolerance `1e-8` of the bounding-box diagonal).
- Gmsh solids and shells (F-1039): Tet4, Hex8, Tet10 and Hex20 keep the file's mid-edge nodes; named surface groups become Shell3 and Shell4 blocks. A quadratic surface element in a shell group, mixed linear and quadratic volume elements, 27-node hexahedra, prisms and pyramids are refused. This part was read on the page, not checked against ADR 0991.
- Exodus II (F-1036, F-1127): linear tetrahedra and hexahedra, classic and 64-bit-offset files. netCDF-4 and CDF5 are refused.
- CalculiX (F-1037, F-1137): `C3D4` and `C3D8` and the types with the same nodes, with a note that the element formulation is not carried. Wedges `C3D6` and `C3D15` are read by library calls only (F-1159).
- CGNS (F-1232): HDF5 form, one base, one unstructured zone. It was checked "only on files this repository writes", so a third-party file is unverified.
- Sidecar (F-1024): `import_mesh` writes `meshes/<name>.import.json` with the length unit, hashes, regions and warnings. "The unit is recorded only"; no case, check or run reads the file.

## Contradictions with the wiki

> [!warning] Contradiction — who writes `.rcfdmesh`
> The page says "No command writes the file yet: the mesh-build tool is F-1088". ADR 0996 records F-1088 done, and `build_mesh` writes the file ([[adr-thread-mesh-recipes-and-build-mesh]]).

## Pages this source informs

- [[rcfd-io]]
- [[mesh-generators]]
- [[provenance]]
