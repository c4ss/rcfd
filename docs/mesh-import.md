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

- HDF5 `.cas.h5` (the Fluent reader is not connected to the HDF5 reader that CGNS files use); gzip.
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

Gmsh can write a surface link with an empty node map (a transfinite periodic surface does, in the hex channel samples of
ADR 0936). By default such a link is noted as a partial patch and left unpaired, as above. A library caller can ask for it
to be paired with `gmsh::read_bytes_with_options` or `gmsh::read_file_with_options` and
`GmshOptions { periodic_without_node_map: true }` (F-1060, ADR 1009): each point of the master patch is mapped through the
link's affine matrix and matched to the one point of the slave patch within `1e-8` of the mesh's bounding-box diagonal.
The node map made this way meets the same checks as one read from the file. The pair's note then ends with "matched
geometrically through the matrix (the node map is empty)". If the faces do not match, the note says so and the link stays
unpaired. Links that carry a node map are read through it, with the option on or off. The command line, the workspace and
cases do not set the option.

## Gmsh files of solids and shells (F-1039)

`rcfd_io::gmsh_solid::read_file` reads a Gmsh file (format 2.x or 4.1) straight into a finite-element solid mesh, for
library callers (ADR 0991). The volume elements become one solid block. Linear tetrahedra and hexahedra become Tet4 and
Hex8, as the solid case reads them. 10-node tetrahedra and 20-node hexahedra become Tet10 and Hex20 with the file's own
mid-edge nodes, so a curved quadratic mesh keeps its curved edges. Each mid-edge node goes to the edge whose midpoint is
nearest, so the reader does not depend on the order in which a mesher lists them. A straight-sided Tet10 file gives exactly
the mesh that `mesh.quadratic = true` makes from the same Tet4 file.

The caller names the physical surface groups that are shells. Their linear triangles and quadrilaterals become Shell3 and
Shell4 blocks with an element set and a node set of the group's name. Every other surface group gives the surface and node
sets the solid case gives it. A shell node is the solid's node where the file uses the same tag or the same position, so
shells and solids that touch share their nodes. The reader sets no block properties (thickness, layup): in a solid case
they come from [`[shell_sections.<name>]`](solid-case-file.md#shell-sections) (F-1040). With shell groups named, these are refused, each with the group and the count:

- a quadratic surface element in a shell group;
- an element in no physical group;
- a physical name used for both a surface group and a volume group;
- a surface element in two shell groups.

Mixed linear and quadratic volume elements, 27-node hexahedra and pyramids are refused too, and so are prisms unless the
solid case sets `mesh.prisms = true` (6- and 15-node prisms, F-1160) or `mesh.element_order = "file"` (F-1651). A solid case with
`[shell_sections.<name>]` tables uses this reader, with the element sets of the tables as the shell groups. A solid case
without them, the flow case and the command line read Gmsh files as before; the solid case warns where that leaves out nodes
of the file's cells ([second-order cells](solid-case-file.md#a-mesh-file-with-second-order-cells), F-1651).

## The native mesh file `.rcfdmesh` (F-1087)

A `.rcfdmesh` file stores a mesh exactly as rcfd holds it in memory, so that a mesh built once can be read back bit for bit
(ADR 0944). It is the native container of F-015 (the same magic and checksummed sections as a saved case) with a `meta`
section of format `rcfd-mesh`, major version 1, and optional sections for the finite-volume mesh with its patches (kinds,
periodic partners and rotations) and zones, node sets of that mesh, a finite-element solid mesh (node coordinates, element
blocks including the mid-edge nodes of Tet10, node, element and surface sets), the structures some features need (an
adaptation lattice, a layer stack, the two blocks of a rotor-stator interface, the counts of the recipe) and the build
recipe as JSON. Coordinates are stored as raw IEEE-754 bits. A flow case reads it with `mesh.source = "file"` and
`mesh.file` naming it: the file is recognised by its magic before the Fluent and Gmsh dispatch, and any other file is read
as before. A solid case reads the solid mesh of a `mesh.file` with the extension `.rcfdmesh`; other extensions keep the
rule that only Gmsh `.msh` files are read. A file of a newer major version, a truncated file and a container of another
format are refused with a message that names the file and the byte or section. Block properties and shell orientation
references of a solid mesh are not stored in version 1; they come from the case. The project
tool `build_mesh` writes the file (F-1088, ADR 0988).

## Exodus II (F-1036)

rcfd reads Exodus II meshes stored in netCDF classic or 64-bit-offset form (files that start with `CDF` and the version
byte 1 or 2), written from the netCDF classic format specification and the Exodus II descriptions listed in ADR 0951. Each
element block of linear tetrahedra (`TETRA`, `TET4`) or hexahedra (`HEX`, `HEX8`) becomes a cell zone, each side set a patch
(or a face zone where its faces are interior), and each node set a named node set of the mesh. Names come from `eb_names`,
`ss_names` and `ns_names`; an object without a name is called `block_<id>`, `sideset_<id>` or `nodeset_<id>` by its ID.
A solid case reads a `mesh.file` with the extension `.exo` or `.e`; its node sets can be named by constraints and loads like
the case's own. The project tools `import_mesh` and `inspect_mesh` read the file and list its blocks, side sets and node sets
with their IDs as tags. Other element types (wedges, pyramids, shells, quadratic elements) and 2D models are refused with
the block and the type named. A netCDF-4 file, which is an HDF5 file, is refused because the Exodus reader is not connected
to rcfd's HDF5 reader, and so is the CDF5 form; write the file in classic or 64-bit-offset form instead. Distribution factors, number maps,
element attributes and results variables are not read; the reader's notes name them. Flow cases and the command line read
Exodus files too (next section).

## Exodus II in the flow case and the CLI (F-1127)

A flow case's `mesh.file` is read by the Exodus reader when the file starts with the netCDF magic `CDF`, checked after an
OpenFOAM folder and the native mesh magic and before the Fluent and Gmsh readers (ADR 0958). The test is by the magic, not
the name: a Gmsh file named `.e` or `.exo` is still read by Gmsh, and an Exodus file named `.msh` is read as Exodus. No file
another reader reads changes its reader, since the Fluent and Gmsh readers refuse every file that starts with `CDF`. The mesh
is the one the reader builds, so ADR 0951's samples give exactly the topology and coordinates of their Gmsh twins; it keeps
its node sets, which the flow solver does not use. `rcfd check-mesh` and `rcfd convert` read a file with the extension
`.exo` or `.e` (any letter case), or any other file with the netCDF magic that is not a Plot3D grid or a case file, through
the same reader, and print its notes as `note:` lines; a netCDF-4 file so named is refused naming ADR 0048 D7. In a flow
case a netCDF-4 file keeps the Fluent reader's HDF5 refusal.

## CalculiX input decks (F-1037)

rcfd reads the mesh part of a CalculiX input deck (`.inp`), following the CalculiX ccx user manual 2.22 (sections 7.49,
7.53, 7.95, 7.100 and 7.128; ADR 0954 lists the places). `*NODE` gives the nodes; `*ELEMENT` of type `C3D4` (linear
tetrahedra) and `C3D8` (linear hexahedra) the cells; every element set (`*ELSET`, or `ELSET=` on `*ELEMENT`) becomes a
cell zone, every node set (`*NSET`, or `NSET=` on `*NODE`) a named node set of the mesh, and every element-face surface
(`*SURFACE` with labels `S1` to `S6` or `S1` to `S4`) a patch, or a face zone where its faces are interior. `GENERATE`
ranges, references to sets defined earlier, sets reopened under the same name and names in any letter case are read as the
manual describes; a name keeps the spelling of its first definition. Comment lines (`**`) and blanks are ignored. The
types the manual gives the same nodes and faces, `F3D4` and `DC3D4` (as `C3D4`) and `C3D8R`, `C3D8I`, `F3D8` and `DC3D8`
(as `C3D8`), are read as those linear shapes, with a note per type that the element formulation is not carried (F-1135,
ADR 0959). The 2D elements `S3`, `CPS3`, `S4` and `CPS4` (the `CPS3` elements Gmsh writes for a physical surface) are read
as faces when their nodes form faces of the 3D elements: each element set that holds them becomes a surface group of its
name, the sets given by `*ELSET` taking a face before those named only on `*ELEMENT` lines (so Gmsh's physical name wins
over its `Surface1`), and a 2D element that is no face of a 3D element is refused naming it (F-1136, ADR 0961). Other
element types (including `C3D10`, `S4R`, `S8` and `CPS6`) are refused with the type and the line named. Every other keyword (materials, sections, steps, loads, `*INCLUDE`), every parameter
the reader does not use and every surface of `TYPE=NODE` is named in the reader's notes as not read. A solid case reads a
`mesh.file` with the extension `.inp`, and its node sets can be named by constraints and loads; `import_mesh` and
`inspect_mesh` read the deck and list its sets and surfaces (without integer tags: `.inp` sets have names only). Flow
cases and the command line read decks too (next section).

Wedges are read on request only (F-1159, ADR 1087): `calculix::read_file_with_prisms` and `read_str_with_prisms` also read
`C3D6` and `C3D15` (the manual's Figures 64 and 65, the wedge faces `S1` to `S5` of its Figure 157) and give the
finite-element mesh, Wedge6 or Wedge15, the deck's mid-edge nodes matched to their edges by geometry; a deck of prisms gives
the mesh `gmsh_solid::read_file_with_prisms` gives for the Gmsh file of the same prisms. The default reader refuses `C3D6`
and `C3D15` as before, and no case or tool calls the new entry yet.

## CalculiX decks in the flow case and the CLI (F-1137)

A flow case's `mesh.file` is read by the CalculiX reader when the file has the extension `.inp` (any letter case) and its
first character that is not blank is `*` (a keyword line or a `**` comment), checked after the Exodus magic and before the
Fluent and Gmsh readers (ADR 0962). Both tests are needed: a Gmsh or Fluent file named `.inp` is still read by its own
reader, an Exodus file named `.inp` is read as Exodus, and a deck named `.msh` is refused as before. No file another reader
reads changes its reader, since the Fluent and Gmsh readers refuse every file whose first character is `*`. The mesh is
the one the reader builds, so the decks of ADR 0954 give exactly the topology and coordinates of their Gmsh twins; it keeps
the deck's node sets, which the flow solver does not use, and the reader's notes are not shown. `rcfd check-mesh` and
`rcfd convert` read the same files through the same reader and print its notes as `note:` lines; an `.inp` file that is
not a deck by that test keeps the message `cannot tell the mesh format`.

## CGNS in the flow case, the CLI and the project's mesh import (F-1232)

A file with the extension `.cgns` (any letter case) whose first 8 bytes are the HDF5 signature is read by the CGNS reader
`rcfd_io::cgns` (F-014, ADR 1214: one base, one unstructured zone of linear or polyhedral cells) as a flow case's
`mesh.file`, by `rcfd check-mesh` and `rcfd convert`, and by the project tools `import_mesh` and `inspect_mesh`, which is
how the Studio brings a mesh in (ADR 1242). Each route gives the mesh `rcfd_io::cgns::read_file` gives and shows the
reader's refusal with its text, for example a structured zone or a higher-order element. Both tests are needed: every such
file was refused before, a Gmsh or Fluent file named `.cgns` is still read by its own reader in a case and by
`import_mesh`, and an HDF5 file under another name keeps its message. CGNS in ADF form is not read. The reader has been
checked only on files this repository writes: no file written by the CGNS library has built a mesh yet, so treat a
third-party `.cgns` file as unverified.

## Import sidecar, length unit and warnings (F-1024)

The project tool `import_mesh` takes an optional `length_unit` (`m`, `cm`, `mm`, `in` or `unknown`, default `unknown`) and,
when it copies a mesh into `meshes/`, writes beside it `meshes/<name>.import.json`: the unit, the source's path and hash,
the format, the files, the region inventory that `inspect_mesh` lists for the mesh (about the axis `[0, 0, 1]` through the
origin), the reader's notes and the import warnings. The warnings are also in the tool's result:

- `no_physical_groups`: a Gmsh file of which no element is in a physical group;
- `msh2_untagged_elements`: a MSH 2 file with elements that carry no physical tag (counted, with the file's total);
- `dropped_elements`: elements of a Gmsh file the reader does not read (lines and points), counted by type;
- `name_in_two_dimensions`: a region name used in two dimensions (cell zone, patch or face zone, node set, or a Gmsh
  physical name of any dimension);
- `fallback_name`: each region of a Gmsh file named `entity_<dim>_<tag>` because its entity has no physical name;
- `nearly_plane_group`: a boundary group of which most points lie on one plane and single points a little off it (F-1749,
  [ADR 1805](adr/1805-f1749-registration-prism-layers-on-the-named-walls-of-a-brought-mesh.md)), with `points` (how many
  are off), `of`, the largest `distance`, its `place` and the `normal`. A mirror plane has to be plane. A group that is
  curved, stepped or chamfered is not named, nor is a point that is off by more than a fifth of the edges at it.
  `check_case_mesh` gives the same object in the list `nearly_plane`, which is there only when there is such a group.

The unit is recorded only: `mesh.scale` keeps its meaning, nothing writes it from the unit, and no case, check or run
reads the sidecar, so a mesh without one behaves as before. A sidecar is written only with the mesh, never replaced, and
not listed by `list_meshes`. The decisions and checks are in
[ADR 0990](adr/0990-f1024-registration-import-mesh-length-unit-sidecar-and-warnings.md).

## Surface files (F-1497)

An STL, OBJ or glTF file is a surface and has no cells; the same holds for a STEP or IGES file. `import_mesh` refuses it and names the call that makes a mesh of it: `build_mesh` with the family `surface`
([meshing](meshing.md), "A volume mesh from any closed surface"; [ADR 1623](adr/1623-f1497-registration-a-closed-surface-becomes-a-volume-mesh-from-the-project-tools.md)).

## Watching a mesh being made (F-1596)

A window of the Studio can show a mesh: `open_window` with a scene that has `mesh` in place of `run`, `meshes/<name>` or a
case, also before that mesh is there. `import_mesh` and `build_mesh` then say their stages in it by themselves. A script
outside rcfd says them with `rcfd project mesh-making <dir> <mesh>`, where `<mesh>` is the name the mesh will have in
`meshes/`, with its extension:

```python
import os, subprocess, gmsh

PROJECT = "C:/work/duct"   # the project folder

def say(*what):
    # a refusal is exit code 1 and changes nothing: the script goes on
    subprocess.run(["rcfd", "project", "mesh-making", PROJECT, "duct.msh", *what, "--pid", str(os.getpid())])

say("--stage", "surface", "--state", "now", "--tool", "gmsh")
gmsh.option.setNumber("Mesh.StlOneSolidPerSurface", 2)   # one solid for each physical surface
gmsh.model.mesh.generate(2)
os.makedirs(os.path.join(PROJECT, "imports"), exist_ok=True)
gmsh.write(os.path.join(PROJECT, "imports", "duct.stl"))
say("--stage", "surface", "--state", "done", "--surface", "imports/duct.stl")
say("--stage", "inside", "--state", "now")
gmsh.model.mesh.generate(3)
gmsh.write(os.path.join(PROJECT, "imports", "duct.msh"))
say("--end", "done")
```

- The stages are `surface`, `inside`, `layers` and `quality`, the states `now`, `done`, `failed` and `not-made`.
  `--triangles`, `--cells` and `--points` give numbers, `--reason` says why something failed.
- `--surface` is an STL file inside the project, given as a path from the project folder: at most 128 MiB, 2 000 000
  triangles and 256 solids. Its solids are the regions. The window shows it with its edges while the inside is filled; a
  picture of a half-filled inside does not exist, and the window says so.
- `--pid` is the number the operating system gives the script (in Git Bash that is not `$$`). With it, a script that dies
  is shown as "ended without a result". Without it the window only says when the last word came.
- `import_mesh` on the finished file goes on with the same record. The same window then shows the mesh, and after that the
  first run on it that has stored a snapshot; `"follow": false` in the scene keeps the mesh.

What a script gives is not trusted: names, sizes and paths are checked, and nothing is written outside `.rcfd/making` and
`.rcfd/scenes` ([ADR 1681](adr/1681-f1596-registration-a-window-shows-a-mesh-and-its-making.md)). The pictures in
`.rcfd/scenes` are made by a server that may write, after each of its writing calls and when it lists the windows; the
oldest of no window are removed. A server started with `--read-only`, as the Studio's own is, shows what is there and says
when a picture is missing.

## Where to go next

- [Mesh quality](mesh-quality.md): the quality report that the mesh check prints for an imported mesh.
- [Interchange formats](interchange-formats.md): converting meshes to and from other formats.
