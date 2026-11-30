# Mesh import: Fluent `.msh` / `.cas` (F-118)

rcfd imports the mesh from Fluent `.msh` and `.cas` files; it does not read the case setup. Binary input is unverified
against real files; see "Not done" before you rely on it.

This page lists which sections of these mesh and case files the reader uses, how their zones become patches, what it reports or
refuses, and what is not done. It is for people who bring an existing mesh in this format into an rcfd case. For the other
interchange formats and the convert command, see [interchange formats](interchange-formats.md); for the mesh keys of a case, see
the [case schema](case-schema.md).

`mesh.source = "file"` with `mesh.file = "x.msh"` (or `x.cas`) accepts Fluent files as well as Gmsh and
OpenFOAM meshes; the family is chosen from the first byte (`(` means Fluent, `$MeshFormat` Gmsh).
`rcfd check-mesh` and `rcfd convert` read the same files.

The reader was written from memory of a public description of the section layout; which description is not recorded (see
the [provenance record](provenance.md)). No vendor software or source code was used; the tests read a public
Fluent-written sample file distributed with an OpenFOAM tutorial (see "Tests").

## What is read

| Section | Use |
|---|---|
| 0, 1 | comments and header, ignored by design |
| 2 | dimension, 2 or 3 |
| 10 / 2010 / 3010 | nodes (ASCII, single and double precision binary) |
| 12 / 2012 / 3012 | cell zones (ids and names; shapes are rebuilt from the faces, so polyhedra work) |
| 13 / 2013 / 3013 | faces, uniform or mixed (`face type 0`, polygonal `5`), with the two neighbour cells |
| 45, 39 | zone names and boundary type names |

Zones map to patches by the type name in section 45 (or the numeric type id when no name is given):

| Zone type | Becomes |
|---|---|
| `wall` | wall |
| `velocity-inlet`, `pressure-inlet`, `mass-flow-inlet`, `inlet-vent`, `intake-fan` | inlet |
| `pressure-outlet`, `outflow`, `outlet-vent`, `exhaust-fan` | outlet |
| `symmetry` | symmetry |
| interior zones | no patch |
| any other type (for example `pressure-far-field`, `interface`) | a generic patch whose kind is guessed from its name |

Cell zones become cell zones.

The reader extrudes 2D meshes (dimension 2, two-node faces) into one layer of prisms of depth 1 (Fluent's planar default;
`fluent::Options::thickness` changes it for library users). Front and back form the `frontAndBack` empty patch, as the
rcfd 2D generators do. `mesh.scale` applies to all three directions.

## What is reported or refused

- The reader skips and lists the sections it does not use (the setup sections of a `.cas` file: variables, materials, zone
  conditions and so on): `rcfd check-mesh` and `rcfd convert` print `note: Fluent sections not read: 33 x1, ...`
  on stderr; library users get `Report::ignored_sections`. Nothing is dropped silently.
- The reader refuses these with an explicit error: periodic zones and shadow faces (section 18, boundary types periodic and
  periodic-shadow), hanging-node parent faces, axisymmetric axis zones, a face that does not belong to a cell, cells that
  are not closed polygons (2D), gzip-compressed files (decompress first), and HDF5 files (`.cas.h5`).

## Not done

- HDF5 `.cas.h5` (the HDF5 container is not implemented); gzip.
- Periodic boundaries, hanging nodes, axisymmetric meshes, multi-region interfaces (non-conformal).
- Reading the case setup (materials, boundary values, models) from a `.cas`; only the mesh is imported.
- The binary section layout is implemented from memory of the public description and was not tested against a
  Fluent-written binary file (none was found among public sources); the tests use binary sections written by the
  test itself. Treat binary input as unverified until a real file has been read. Binary data are read as
  little-endian.

## Tests

- `crates/rcfd-io/src/fluent.rs` unit tests: 3D ASCII uniform and mixed faces, 2D extrusion, binary single and double,
  skipped-section report, unsupported input.
- `crates/rcfd-cli/tests/fluent.rs`: check-mesh, convert and a laminar run on a Fluent 2D channel.
- `crates/rcfd-io/tests/fluent_public.rs` reads the real Fluent-written `elbow.msh` (OpenFOAM-11 tutorial, GPL, fetched with
  `validation-data/fetch.py`, never vendored; the test skips when it is absent). The result has 537 nodes and 918 triangles
  as declared and five boundary zones plus `frontAndBack`. It passes the mesh quality check, and the extruded volume equals
  thickness times the shoelace area computed independently from the file's boundary edges (relative difference 5e-16).

## Gmsh periodic sections (F-1025)

The Gmsh reader reads the `$Periodic` section of MSH 2.2 and 4.1 files, ASCII and binary, by the layout of the Gmsh
reference manual, chapter 10 (ADR 0936). Each surface link whose node map covers two named patches becomes a periodic pair:
a translation through `Mesh::set_periodic` on both patches, a rotation through `Mesh::set_periodic_rotation`, with the
axis, origin and angle recovered from the link's affine matrix and checked against its node map. A link that cannot be
mapped (a patch the node map covers only in part, a matrix that is neither a translation nor a rotation, an entity without
a physical group, both sides in one physical group, a section that cannot be parsed) is left unpaired and named in the
reader's notes, which `rcfd check-mesh` and the workspace's mesh import show. A file without the section reads as before.
Using such a pair from a case is not yet a case key.

## Where to go next

- [Mesh quality](mesh-quality.md): the quality report that the mesh check prints for an imported mesh.
- [Interchange formats](interchange-formats.md): converting meshes to and from other formats.
