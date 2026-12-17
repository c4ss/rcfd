# ADR 1216: F-103 registration: CGNS/HDF5 unstructured mesh export (part E of ADR 1210)

Status: **REGISTERED 2026-12-16, written before any code of F-103 and before any run of its checks.** What was done
before this text: reading (below); the download of the HDF5 specification and of the CGNS standard's pages into the
scratch folder; one scratch program outside the repository that prints the structure of a file through this tree's
reader (`rcfd_io::hdf5`, parts A to C), run once on the public example `particles_example.cgns` (fact sheet X0 below);
the reading of the base gate run's failed tests. No library or test code of this part is written in the repository and
no check below was run. Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), a background agent started by the controller of ADR 1210 (not the
maintainer, not the lead). It answers the brief `docs/adr/briefs/f103-cgns-export.md` ([the brief](briefs/f103-cgns-export.md))
and follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Part E of
[ADR 1210](1210-cgns-and-hdf5-reading-and-export-scoping-record.md), with the controller's additions of its Addendum 1
(on the control branch `ctl-f014-f103-cgns-hdf5`). Branch `f103-cgns-export`, made by the controller at part D's code
head 558158ac4 ([ADR 1214](1214-f014-registration-cgns-unstructured-reader.md)) with part B's head 3d69cbfe3
([ADR 1212](1212-f014-registration-hdf5-chunked-storage-and-filters.md)) and part C's head fa99aecc4
([ADR 1213](1213-f014-registration-hdf5-dense-groups-and-attributes.md)) merged into it at 2757a5676, the base B of
every comparison below; the brief's commit is 89a688917, an ancestor of B. Parts A to D are read through
[ADR 1211](1211-f014-registration-read-only-hdf5-reader-core.md) and ADR 1214. Scratch folder
`E:/projects/cfd/w49i-work/f103-cgns-export-scratch` (S below).

Size (agent): done; 0; 0; 2; 330000

## The item and this part

F-103 (partial), acceptance, read from `docs/roadmap.json` by a script: "Exports open in third-party viewers". Its gap
names CGNS and any HDF5 reader or writer as not delivered. This part's clauses, from the brief and ADR 1210 part E:

- **e1** `crates/rcfd-io/src/hdf5/write.rs`: a minimal HDF5 writer from the public specification: superblock version 0,
  version 1 object headers, old-style groups (symbol table message, version 1 B-tree of type 0, local heap, symbol table
  node), contiguous data, attributes in the object header;
- **e2** `crates/rcfd-io/src/cgns_write.rs`: a writer of a `rcfd_mesh::Mesh` as an unstructured CGNS database in HDF5
  form: `CGNSLibraryVersion_t`, one `CGNSBase_t`, one `Zone_t`, `GridCoordinates_t`, and the elements;
- **e3** the elements as the standard type where every cell is one and the same of TETRA_4, PYRA_5, PENTA_6, HEXA_8
  (with the boundary faces as TRI_3 and QUAD_4 sections), else NGON_n and NFACE_n with `ElementStartOffset`;
- **e4** boundary patches as `BC_t` under `ZoneBC_t`;
- **e5** a round trip through parts A and D (`rcfd_io::cgns::read_bytes`) gives the same mesh;
- **e6** independent of A and D: the test checks the fixed fields of the written bytes against the specification (the
  signature, the superblock's fields, the group structures, and the CGNS node attributes `name`, `label`, `type` of each
  node) by offsets it derives itself;
- **e7** what the writer refuses, it refuses when it is called, by name, and writes nothing;
- **e8** F-103's clause "exports open in third-party viewers": not checkable here (ADR 1210, blocked clause 1); registered
  as not run; one hexahedral box and one mixed tetrahedron/prism mesh are written to S and named, with the steps of the
  maintainer's check in ParaView;
- **e9** defaults unchanged: export is a new function; no existing writer, reader, case key, command or message changes.

## What was read

`AGENTS.md`, the rules (version 6), ADR 1210 with its Addendum 1 (`git show ctl-f014-f103-cgns-hdf5:...`) and the brief,
each in full, before any other work. Of the repository: ADRs 1211 and 1214 in full, ADRs 1212 and 1213 (their headers,
their addenda and the lessons of their L1 rows); `crates/rcfd-io/src/cgns.rs` in full (461 lines); the public API of
`crates/rcfd-io/src/hdf5/mod.rs` (`File`, `Object`, `Value`, `Datatype`, lines 150 to 310, 808 to 930, 990 to 1010,
1148 to 1310); `crates/rcfd-io/src/lib.rs` lines 1 to 60; `crates/rcfd-mesh/src/mesh.rs` lines 1 to 50, 110 to 250 and
290 to 500 (`Mesh::from_cell_faces`, `from_face_lists`, `polygon_geometry`: the area vector of a face loop is the
right-hand normal of its order); `crates/rcfd-io/src/native_mesh.rs` lines 750 to 800 (`mesh_differences`);
`crates/rcfd-io/tests/cgns_reader_f014.rs` lines 1 to 40, its mutation patch, `tests/cgns_support/mod.rs` lines 1 to 80
(forms); `docs/interchange-formats.md` lines 95 to 135; `docs/process/tolerances.md` lines 15 to 17;
`scripts/process_report.py` lines 544 to 592; the entry of F-103 in `docs/roadmap.json` (by a script); the proposal file
`docs/roadmap/proposals/1214-F-014.json` (form).

**Sources (rule 4), fetched and read in this conversation.** Saved as HTML and as text (a 20-line standard-library
script `S/tools/h2t.py`) in `S/dl-hdf5/` and `S/dl-cgns/`.

1. *HDF5 File Format Specification Version 3.0*, The HDF Group,
   `https://support.hdfgroup.org/documentation/hdf5/latest/_f_m_t3.html` (the address ADR 1211 found in place of the
   brief's `docs.hdfgroup.org` one). Sections read: II.A (superblock versions 0 and 1: the field table and the format
   signature `89 48 44 46 0d 0a 1a 0a`; Group Leaf Node K "Each leaf node of a group B-tree will have at least this many
   entries but not more than twice this many. If a group has a single leaf node then it may have fewer entries"; the
   free-space and driver addresses undefined; End of File Address), III.A.1 (version 1 B-tree nodes: `TREE`, node type,
   level, entries used, siblings, "2K+1 keys with 2K child pointers"; for type 0 a key is a heap offset and "the object
   described by key[i] is the greatest object contained in child[i-1]", key[0] "points to offset zero in the heap,
   which is always the empty string"), III.B (symbol table node `SNOD`, version 1, "There are 2K entries in each group
   node, where K is the Group Leaf Node K value"), III.C (symbol table entry, cache types 0 and 1 and the scratch-pad
   of B-tree and heap addresses), III.D (local heap `HEAP`, version 0, data segment size, free-list head "or the
   undefined address if there is no free block", "Objects within a local heap should be aligned on an 8-byte
   boundary"), IV.A.1.a (version 1 object header: version, reserved, message count, reference count, header size, 4
   reserved bytes; "Header messages are aligned on 8-byte boundaries"; each message type, size, flags, 3 reserved bytes,
   data padded to a multiple of 8), IV.A.2.b (dataspace, version 1), IV.A.2.d (datatype: classes 0, 1 and 3, version 1,
   the bit fields and properties), IV.A.2.e and IV.A.2.f (fill value: the new message 0x0005 "Required for dataset
   objects"; version 2 with the value undefined has no size and no value), IV.A.2.i (data layout version 3, contiguous:
   address and size), IV.A.2.m (attribute message version 1: name, datatype and dataspace each padded to a multiple of
   8), IV.A.2.r (symbol table message), V (the undefined address: all bits set).
2. *CGNS/HDF5 - An HPC implementation*, `https://cgns.org/standard/hdf5.html` (cgns.org pages carry "Dedicated to the
   public domain with CC0 1.0"): "The CGNS Node Mapping" (table "Basic Node": attributes `name` U8LE[33], `label`
   U8LE[33], `type` U8LE[3], ` order`, the data set ` data`; "In the case of a node without data (i.e. MT type), the
   dataset does not exist"; table "Root Node": name `HDF5 MotherNode`, label `Root Node of HDF5 File`, type `MT`),
   "The Data Type" (I4 `H5T_NATIVE_INT32`, R4 `H5T_NATIVE_FLOAT`, R8 `H5T_NATIVE_DOUBLE`, C1 `H5T_NATIVE_CHAR`; native
   format `IEEE_LITTLE_64` for `H5T_IEEE_F64LE`), "The Node Name" ("A CGNS Name can contain any printable ASCII character
   except the slash "/" and the dot "." when this dot is the first character of the name"; the name a 32-byte field),
   "The Child Table" (no order among children), "The Data Type" under General HDF5 Mapping Concepts ("For all integer
   data specified by the SIDS, I4 provides sufficient precision"), "CGNS Databases" (the `CGNSBase_t` node directly below
   the root), "The CGNSLibraryVersion_t Node".
3. *CGNS/SIDS* section 7 (`https://cgns.org/standard/SIDS/grid.html`): 7.3 (`Elements_t`; ElementRange numbered globally
   from 1 across the sections of a zone; `ElementType_t`'s enumeration; NGON_n: "the nodes making up each face",
   `ElementStartOffset = 0, Nnodes1, ...`; NFACE_n: the face elements of each cell, "If the face number is positive, the
   face normal is directed outward; if it's negative, the face normal is directed inward", the normal "constructed as
   defined by the convention for 2-D elements"), 7.4.1 and 7.4.2 (the examples: NGON_n numbered 1 to 10 before NFACE_n
   11 to 13).
4. *CGNS/SIDS* section 3.3 (`https://cgns.org/standard/SIDS/convention.html`): 3.3.2 (a 2-D element's normal is
   (N2 - N1) x (N3 - N1)), 3.3.3.1.1 ("The cross product of a vector going from N1 to N2, with a vector going from N1 to
   N3, must result in a vector oriented from face F1 toward N4"), 3.3.3.2.1 (the same toward N5), and the figures
   `tetra_4.png`, `pyra_5.png`, `penta_6.png`, `hexa_8.png` (`https://cgns.org/_images/`, saved in `S/dl-cgns/img/` and
   looked at), whose face tables, "oriented so that the cross product ... is oriented outward", are: TETRA_4 F1 (N1, N3,
   N2), F2 (N1, N2, N4), F3 (N2, N3, N4), F4 (N3, N1, N4); PYRA_5 F1 (N1, N4, N3, N2), F2 (N1, N2, N5), F3 (N2, N3, N5),
   F4 (N3, N4, N5), F5 (N4, N1, N5); PENTA_6 F1 (N1, N2, N5, N4), F2 (N2, N3, N6, N5), F3 (N3, N1, N4, N6), F4 (N1, N3,
   N2), F5 (N4, N5, N6); HEXA_8 F1 (N1, N4, N3, N2), F2 (N1, N2, N6, N5), F3 (N2, N3, N7, N6), F4 (N3, N4, N8, N7), F5
   (N1, N5, N8, N4), F6 (N5, N6, N7, N8). These are the tables ADR 1214 read.
5. *CGNS/SIDS* section 9 (`https://cgns.org/standard/SIDS/boundary.html`): 9.2 (`ZoneBC_t`; "each boundary-condition
   patch must be represented by a single BC_t entity"), 9.3 (`BC_t`: "One of PointRange or PointList must be specified
   but not both"; "For 3-D grids, when GridLocation is set to FaceCenter ... then PointRange/List refer to face
   elements"; the names a BC_t's children must not take), 9.7 (`BCType_t`'s names: BCTypeUserDefined, BCGeneral,
   BCInflow, BCOutflow, BCSymmetryPlane, BCWall, ...).
6. *Detailed CGNS Node Descriptions* (`https://cgns.org/standard/FMM/nodes.html`): the node attribute tables of
   `CGNSLibraryVersion_t` (R4, 1 dimension of 1), `CGNSBase_t` (I4, 1 dimension of 2: CellDimension,
   PhysicalDimension), `Zone_t` (cgsize_t, 2 dimensions IndexDimension by 3), `ZoneType_t` (C1, "Structured or
   Unstructured"), `GridCoordinates_t` (MT, name `GridCoordinates`), `DataArray_t`, `Elements_t` (I4, 1 dimension of 2:
   "ElementType value, ElementSizeBoundary"), `IndexRange_t` (cgsize_t, 2 dimensions IndexDimension by 2:
   `ElementRange`, `PointRange`), `IndexArray_t` (cgsize_t, 2 dimensions IndexDimension by the list length:
   `PointList`), `ZoneBC_t` (MT, name `ZoneBC`), `BC_t` (C1, "BCType value"), `GridLocation_t` (C1, name
   `GridLocation`); and the integer arrays ("The cgsize_t data type is used wherever there is the potential of exceeding
   the size limit for a 32-bit integer (I4)").

No vendor documentation, no HDF5 or CGNS library source code, no HDF5 C library, no new crate.

**The integer of each element type** is taken as ADR 1214 derived it, its 0-based position in the list of SIDS 7.3
(TRI_3 5, QUAD_4 7, TETRA_4 10, PYRA_5 12, PENTA_6 14, HEXA_8 17, NGON_n 22, NFACE_n 23), the reader's own table; the
confirmation on a library-written file is ADR 1214's question 2 and is attempted in X1 below.

**The base gate run.** Run 49802544622 at c7260ba40: its four `gate-windows-latest-*` artifacts, downloaded by part D to
`E:/projects/cfd/w49i-work/f014-cgns-reader-scratch/base-run/`, read here: their `times.tsv` and `progress.log` name 5
FAILED tests, the base failed set F0: `write_new_f998::n3_negative_control_a_shared_plain_write_is_read_partially`,
`sa_beam_opt_ins_default_f672_bits::b_m_the_record_of_main`,
`feature_registry_f1112::z3c_solid_files_accepted_and_no_violation`,
`feature_registry_f1113::z3c_solid_files_accepted_and_no_violation`,
`rcfd_workspace::view::pictures::tests::u2_f1006_a_mesh_picture_is_drawn`.

## X0: the structure of a library-written file (read before this registration)

The controller's addition allows a comparison with the structure of `particles_example.cgns` (SHA-256
`d24a239c4551d995b5a34192f8b45a374fbc995cf2a47b104bd89d11c95ba36b`, 567144 bytes, the cgns.org example "Box with
Particles" that ADR 1214's R0 fetched; it is read in place in part D's scratch folder, not copied and not committed). Its
redistribution terms are not clear (ADR 1214), so it serves only as a fact sheet: what a file written by the HDF5 and
CGNS libraries holds. A scratch program `S/dump/` (a crate outside the workspace, path dependency on this tree's
`rcfd-io` at B, which reads dense groups since part C is merged) printed every node's attributes (name, datatype,
shape, raw bytes) and its data's datatype and shape: `S/dump-particles.log`, 727 lines, no read error. What this
design takes from it:

- **X0.1** The root group has the attributes `name`, `label`, `type` only, with the mapping's values, and two data sets
  of 1-byte signed integers: ` format` of shape [15] holding `IEEE_LITTLE_32` and a zero, and ` hdf5version` of shape
  [33] holding `HDF5 Version 1.12.0` and zeros. The mapping's table "Root Node" names ` version` and ` format`
  attributes instead; the file is followed.
- **X0.2** Every other node has four attributes: `name` and `label`, fixed-length strings of size 33, padding type 0
  (null terminate), ASCII, scalar (rank 0); `type`, the same of size 3; `flags`, a 4-byte signed little-endian integer
  of shape [1], value 1 in every node. No node has ` order` (as ADR 1214 found). The bytes after a string's first zero
  are not cleared in that file; this writer writes zeros.
- **X0.3** C1 data (`ZoneType_t`, `GridLocation_t`, `BC_t`) are 1-byte signed integers holding the text without a zero
  (`Unstructured` [12], `FaceCenter` [10], `BCDirichlet` [11]).
- **X0.4** The shapes of the data sets (HDF5 order, slowest first): `CGNSBase_t` [2]; `Zone_t` [3, 1]; `Elements_t`
  [2]; `ElementRange` [2]; `ElementConnectivity` and `ElementStartOffset` one dimension; `PointList` [n, 1];
  `DimensionalUnits_t` [5, 32]. So a node's dimensions (SIDS order, (IndexDimension, 3), (32, 5)) are written in reverse
  as the HDF5 shape, and `ElementRange` is written with one dimension. This writer uses these shapes.
- **X0.5** The zone's element sections are `CELL_FACES`, data [22, 0], range [1, 2583], and `CELLS`, data [23, 0],
  range [2584, 2893], with `ElementStartOffset` and negative face numbers in `CELLS`: a library-written file that
  stores NGON_n as 22 and NFACE_n as 23, numbers the faces before the cells, and signs face numbers. This confirms two of
  the element type numbers ADR 1214 derived (its question 2), not the others.
- **X0.6** cgsize_t data (`Zone_t`, `ElementRange`, `ElementConnectivity`, `ElementStartOffset`, `PointList`) are I8 in
  that file; `CGNSBase_t` and `Elements_t` data I4; coordinates R4; `CGNSLibraryVersion` R4 4.5. The mapping allows I4
  for every SIDS integer (source 2); this writer writes I4 and R8.

## Design

### Files

`crates/rcfd-io/src/hdf5/write.rs` and its line `pub(crate) mod write;` in `hdf5/mod.rs`;
`crates/rcfd-io/src/cgns_write.rs`, its line `pub mod cgns_write;` and one line of the module list in the doc comment of
`crates/rcfd-io/src/lib.rs`; the test `crates/rcfd-io/tests/cgns_export_f103.rs` and its mutation patch; one paragraph
under the CGNS section of `docs/interchange-formats.md`; this ADR; `docs/roadmap/proposals/1216-F-103.json`. Nothing
existing calls the new modules, so every existing output keeps its bytes and messages by construction (U1). The HDF5
writer is crate-private: the one new public API is `rcfd_io::cgns_write::write_bytes(&Mesh) -> Result<Vec<u8>>` and
`write_file(path, &Mesh) -> Result<()>`.

### The HDF5 writer (`hdf5/write.rs`, source 1)

A tree of nodes in memory, each a group (attributes, named children) or a data set (attributes, a datatype, a shape,
the raw bytes in C order), written in one pass into a byte vector: the superblock's 96 bytes are reserved at byte 0 and
written last; every other block is appended at an 8-byte aligned address, children before their parent, so every
address is known when it is written. Sizes of offsets and lengths 8; all metadata little-endian (I.A).

- **Superblock version 0 (II.A).** Signature; versions 0 of superblock, free space, root entry and shared header; sizes
  8 and 8; Group Leaf Node K = max(4, ceil(n / 2)) where n is the most children of any group, so that every group's
  children fit one symbol table node (II.A: a single leaf node may hold up to 2K); Group Internal Node K 16; consistency
  flags 0; base address 0; free-space address undefined; end-of-file address the file's length; driver address
  undefined; the root's symbol table entry (III.C) with cache type 1 and its B-tree and heap addresses.
- **A group** (III.A.1, III.B, III.D, IV.A.2.r). A local heap: `HEAP`, version 0, the data segment right after the
  32-byte header, beginning with 8 zero bytes (offset 0, the empty string) and then each child's name, zero-terminated and
  padded to a multiple of 8; the free-list head undefined (no free block). One symbol table node: `SNOD`, version 1,
  the number of children, their entries sorted by the bytes of the name (the order the B-tree's keys describe, III.A.1),
  room for 2K entries, unused ones zero. Each entry: the name's heap offset, the child's object header address, cache
  type 1 with the child's B-tree and heap addresses if it is a group, else 0. One B-tree node: `TREE`, type 0, level 0,
  1 entry (0 when the group has no child, with no symbol table node), siblings undefined, key 0 = 0, the child the
  symbol table node, key 1 = the heap offset of its last (greatest) name; room for 2 x 16 children and 2 x 16 + 1 keys.
  The group's object header holds the symbol table message and its attributes.
- **Object header version 1 (IV.A.1.a).** Version 1, message count, reference count 1, header size (the sum of the
  messages), 4 reserved bytes; each message type, size (padded to a multiple of 8), flags, 3 reserved bytes, data.
- **A data set.** Its raw data is appended first; its header holds the dataspace message (version 1, rank and each
  dimension, no maximum sizes), the datatype message (flag bit 0, constant), the fill value message (version 2, space
  allocation time 2 (late), write time 2 (if set by the user), undefined: 4 bytes), the layout message (version 3, class
  1, the data's address and size) and its attributes.
- **Attributes (IV.A.2.m, version 1).** Name with its zero, datatype and dataspace each padded to a multiple of 8,
  then the data; a scalar dataspace is version 1 with rank 0.
- **Datatypes (IV.A.2.d, version 1).** I4 and C1: class 0, little-endian, signed (bit 3), offset 0, precision 32 or 8,
  size 4 or 1. R4 and R8: class 1, little-endian, mantissa normalization 2 (bits 4-5), sign at bit 31 or 63, offset 0,
  precision 32 or 64, exponent at 23 of 8 bits or at 52 of 11 bits, mantissa at 0 of 23 or 52 bits, bias 127 or 1023
  (the IEEE single and double layouts, each field as the specification names it). Fixed-length string: class 3, padding
  type 0 (null terminate), ASCII, size the attribute's.

### The CGNS writer (`cgns_write.rs`, sources 2 to 6 and X0)

The tree: the root (attributes `name` `HDF5 MotherNode`, `label` `Root Node of HDF5 File`, `type` `MT`; the data sets
` format`, [15], `IEEE_LITTLE_32` and a zero, and ` hdf5version`, [33], `HDF5 Version 1.8.0` and zeros, in X0.1's form:
the text is a form the CGNS library writes, not a claim that an HDF5 library wrote this file, and whether a reader
checks it is not known here); `CGNSLibraryVersion` (`CGNSLibraryVersion_t`, R4, 4.5, the version of the one
library-written unstructured file read, X0); `Base` (`CGNSBase_t`, I4 [3, 3]); `Base/Zone` (`Zone_t`, I4 VertexSize,
CellSize, 0); its children `ZoneType` (`ZoneType_t`, C1 `Unstructured`), `GridCoordinates` (`GridCoordinates_t`, MT)
with `CoordinateX`, `CoordinateY`, `CoordinateZ` (`DataArray_t`, R8, the points), the element sections and `ZoneBC`
(`ZoneBC_t`, MT). Every node but the root a group with the four attributes of X0.2 (`flags` = 1), its data in
` data`, none for MT. Integers are written as I4 (source 2, "I4 provides sufficient precision"); a mesh whose element
count, connectivity length or any number written exceeds `i32::MAX` is refused (e7). C1 data as 1-byte signed integers
of the string's bytes, no terminator (X0.3). Shapes as X0.4: `Zone_t` [3, 1], `PointList` [n, 1], every other one
dimension.

- **Standard types (e3).** Each cell's faces are taken outward (the mesh's face loop for the owner, reversed for the
  neighbour). A cell is TETRA_4 (4 triangles), PYRA_5 (1 quadrilateral, 4 triangles), PENTA_6 (2 triangles, 3
  quadrilaterals) or HEXA_8 (6 quadrilaterals) by its faces. Its nodes in SIDS order (source 4): the base face (the
  first triangle for TETRA_4 and PENTA_6, the quadrilateral for PYRA_5, the first quadrilateral for HEXA_8) gives N1, N2,
  ... in the reverse of its outward loop, so that (N2 - N1) x (N3 - N1) points into the cell, toward N4 or N5 (3.3.3.1.1,
  3.3.3.2.1, and F1 of each table, which lists the base outward); the apex of TETRA_4 and PYRA_5 is the one node not in
  the base; for PENTA_6 and HEXA_8 the node above base node Ni is the one joined to Ni by an edge of the cell's faces
  that is not a base edge. The ordering is then checked: the faces of the type's table, built from these nodes, must
  equal the cell's faces as sets of nodes; a cell that fails is not of the type. When every cell is one and the same
  type, the zone has one section of that type, numbered 1 to CellSize in cell order, then a TRI_3 section of the
  boundary triangles and a QUAD_4 section of the boundary quadrilaterals, in face order, each face as its stored loop
  (outward from the domain); else the NGON_n path. Section names are the type names (`HEXA_8`, `TRI_3`, ...).
- **NGON_n and NFACE_n (e3).** `NGON_n` holds every face of the mesh in face order, numbered 1 to the face count, each its
  stored loop; `NFACE_n` the cells in order, numbered after the faces, each its faces in the mesh's cell-face order,
  positive where the cell owns the face (the stored loop's right-hand normal points out of the owner, from owner to
  neighbour) and negative where it is the neighbour (source 3, 7.3). Each section has `ElementRange` (`IndexRange_t`),
  `ElementConnectivity` and `ElementStartOffset` (`DataArray_t`), and data [type, 0] (ElementSizeBoundary 0: "not
  sorted").
- **Patches (e4).** Each patch with at least one face becomes a `BC_t` child of `ZoneBC` named as the patch, its data the
  BC type: Wall `BCWall`, Inlet `BCInflow`, Outlet `BCOutflow`, Symmetry `BCSymmetryPlane`, Generic `BCGeneral`, Empty
  and Cyclic `BCTypeUserDefined` (SIDS 9.7 has no type for them; a cyclic patch's partner and rotation are not
  written); children `GridLocation` (`GridLocation_t`, C1 `FaceCenter`) and `PointList` (`IndexArray_t`, I4, the
  element numbers of the patch's faces in face order). A patch of no face is not written (a `PointList` of length 0
  would be a data set of no bytes). `ZoneBC` is written only when there is a patch.
- **Refused at the call (e7)**, with nothing written: a patch name that is empty, longer than 32 bytes, holds `/` or a
  byte outside printable ASCII, starts with `.` or with a space (source 2, "The Node Name"; a leading space hides a child,
  "The CGNS Node Mapping"); two patch names equal (`Mesh` does not admit it, so it is not tested); a number above
  `i32::MAX` (not tested: no fixture of that size is built). Errors are `Error::Io("cgns export: <what> (<source
  section>)")`.

What "the same mesh" (e5) means, fixed now. The reader rebuilds a mesh through `Mesh::from_cell_faces`, which orders
internal faces by (owner, neighbour), puts patches in the order of their names (ADR 1214) and boundary faces in the
`PointList` order, and, on the standard-type path, builds each face from the type's table, so its loop may start at
another node of the same cycle. Hence: on the NGON_n path, "the same" is `native_mesh::mesh_differences(original, read)`
empty, bit for bit, for meshes whose patches are in the order of their names, of kinds Wall, Inlet, Outlet, Symmetry
or Generic, none empty, and whose internal faces are in (owner, neighbour) order (every mesh `from_cell_faces` builds);
on the standard-type path, "the same" is the canonical form: the points bit for bit; the same number of cells, faces
and internal faces; for every face, by its sorted node set, the same owner, the same neighbour or the same patch, and
the same loop up to a cyclic rotation (the same orientation); the same patch names, kinds, starts and sizes.

### Samples for the viewer (e8)

A scratch program (`S/sample/`, a crate outside the workspace with a path dependency on this tree's `rcfd-io`) writes
`S/samples/box_hexa_8.cgns` (the box H1 below, the HEXA_8 path) and `S/samples/tet_prism_mixed.cgns` (the mesh M1 below,
the NGON_n/NFACE_n path), reads each back through `rcfd_io::cgns::read_file`, and prints their SHA-256. The maintainer's
check in ParaView: open each file (File, Open; ParaView offers its CGNS reader for `.cgns`), press Apply, colour by
nothing and show Surface With Edges; the box should show 8 cubes in [0, 2]^3 (27 points, 8 cells), the mixed mesh 3 cells
(2 prisms filling the unit cube and a tetrahedron on top, 7 points); the Information panel's cell and point counts are the
numbers to record, with the patches (`inlet`, `outlet`, `walls`; `base`, `walls`) listed under the reader's boundary
selection if it shows them.

## Fixtures (built in the test by `Mesh::from_cell_faces`, faces given by the SIDS tables of source 4)

- **H1**, HEXA_8: [0, 2]^3 cut into 8 unit cubes, 27 points numbered x fastest, then y, then z; patches `inlet` (x = 0,
  4 faces, Inlet), `outlet` (x = 2, 4, Outlet), `walls` (the other 16, Wall). Cell volumes 1.
- **T1**, TETRA_4: the unit cube, 8 points, 6 tetrahedra around the diagonal from (0, 0, 0) to (1, 1, 1) (ADR 1214's K1
  cells); one patch `box` (12 triangles, Wall). Volumes 1/6.
- **W1**, PENTA_6: the unit cube cut along the plane x = y into 2 prisms (K3 of ADR 1214); patch `box` (8 faces,
  Symmetry). Volumes 1/2.
- **Y1**, PYRA_5: the unit cube with a ninth point at its centre, 6 pyramids on its faces (K2); patch `box` (6 quads,
  Generic). Volumes 1/6.
- **P1**, polyhedra: two cells, [0, 1]^2 x [0, 1] and [0, 1]^2 x [1, 2], the upper one's top split into 4 quadrilaterals
  around (0.5, 0.5, 2) with mid-edge points (K6 of ADR 1214), so the upper cell has 9 faces and is no standard type;
  patches `bottom` (1, Inlet), `lid` (4, Outlet), `sides` (8, Wall). Volumes 1 and 1.
- **M1**, mixed: W1's two prisms and a tetrahedron on the top triangle (0, 0, 1), (1, 0, 1), (1, 1, 1) of the first prism,
  apex (2/3, 1/3, 2); patches `base` (z = 0, 2 triangles, Symmetry), `walls` (the other 9 boundary faces, Generic).
  Volumes 1/2, 1/2, 1/6. Not one standard type, so the NGON_n path.

## Checks

Tests in `crates/rcfd-io/tests/cgns_export_f103.rs`. Each prints its numbers and `met` or `MISSED` before its one
assertion. Counts, names, kinds, bytes and bit patterns are compared exactly. The one tolerance, of the volumes in E1,
is the tolerance table's row "Agreement with a closed form", `<= 1e-9` relative: the closed forms above are exact for
straight-sided cells.

| Id | Clause | Check (test) | Fixture | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|---|
| E1 | e1, e2, e3, e4, e5 | `e1_ngon_n_nface_n_round_trip_is_bit_identical`: `write_bytes`, then `cgns::read_bytes`; `mesh_differences`; `check_mesh(&read).is_ok()`; the file's sections (through `rcfd_io::hdf5`) are `NGON_n` and `NFACE_n`; for each cell, the volume from the signed `NFACE_n` faces, sum of sign x (face centre . area vector) / 3 over its faces, against the closed form | P1, M1 | 0 differences; F-011 ok; types 22 and 23; every volume within 1e-9 relative of the closed form and positive | F-103 part E (ADR 1210: "a round trip through parts A and D gives the same mesh"); SIDS 7.3 (the sign); tolerance table row "Agreement with a closed form" | 0; 1e-16 | 1 (exact); 1e7 | code verification |
| E2 | e1, e2, e3, e4, e5 | `e2_standard_element_types_round_trip`: `write_bytes`, `cgns::read_bytes`; the canonical form above; `check_mesh(&read).is_ok()`; the first section's type and the boundary sections' types read from the file | H1, T1, W1, Y1 | canonical forms equal; F-011 ok; types 17, 10, 14, 12, with QUAD_4 (H1), TRI_3 (T1), TRI_3 and QUAD_4 (W1, Y1) | ADR 1210 part E; SIDS 3.3.3 | equal | 1 (exact) | code verification |
| E3 | e1, e2, e6 | `e3_written_bytes_match_the_specification`: the test's own walk of the bytes, written from source 1 without `rcfd_io::hdf5`: signature at 0; superblock bytes 8 to 15 (versions 0, sizes 8 and 8), leaf K and internal K at 16 and 18, base address 0 at 24, undefined addresses at 32 and 48, end-of-file address at 40 equal to the length; the root entry at 56; for every group: the object header version 1, a symbol table message, at its B-tree address `TREE` type 0 level 0 with key 0 = 0 and key 1 the offset of the last name, at its heap address `HEAP` version 0, the `SNOD` version 1 with names strictly increasing; for every node the attributes `name`, `label`, `type` (class 3, sizes 33, 33, 3, the value the test expects from the mesh, zeros after it) and, but on the root, `flags` (class 0, size 4, signed, shape [1], value 1, X0.2); for every ` data`: a dataspace with the dimensions the test expects, the datatype class and size of the node's `type`, a fill value message, a layout message version 3 class 1 whose address and size lie in the file with size = elements x element size; the set of node paths equal to the set the test derives from the mesh | H1, P1 | 0 mismatches; path sets equal | source 1 (II.A, III.A.1 to III.D, IV.A.1.a, IV.A.2.b, d, f, i, m, r, V); source 2 ("Basic Node", "Root Node"); source 6 | 0 | 1 (exact) | code verification |
| R | e7 | `r_refusals_at_write`: `write_bytes` of H1 with its patch `walls` renamed in turn `a/b`, 33 `x`, ` lead`, `.dot`, the empty name, `tab\t` | H1 variants | each an `Err` whose text holds the reason (`/`, `32`, `space`, `.`, `empty`, `printable`) | source 2 ("The Node Name"); the brief (e7) | 6 of 6 | 1 (exact) | code verification |
| N1 | e6 | `n1_the_byte_walk_finds_planted_defects`: E3's walk on copies of H1's bytes with, in turn, signature byte 1 changed, the end-of-file address less 1, one byte of a `label` attribute value changed, a `SNOD` entry's two names swapped (heap offsets exchanged), the `type` attribute's datatype size made 2 | H1 | each copy at least 1 mismatch | negative control (rule 16) | 5 of 5 | 1 (exact) | code verification |
| X1 | e2, e6 | one-time local check in S, not a test (X0's file is not committed): the scratch dump of `S/samples/tet_prism_mixed.cgns` against X0: the set of attribute names of every node, the datatype (class, size, signedness) and shape of each of `name`, `label`, `type`, `flags`, the root's data sets (names, datatype, shape), and, for every label present in both files, the class and size of ` data` and its rank | samples, X0 | 0 differences outside those X0 already lists as allowed (I4 against I8 for cgsize_t) | X0 (a file written by the HDF5 and CGNS libraries) | 0 | 1 (exact) | code verification |
| V1 | e8 | the maintainer opens the two samples in ParaView | samples | **not run** here (ADR 1210 blocked clause 1: no viewer on this machine) | F-103 acceptance | not run | not run | validation |
| U1 | e9 | `git diff --stat B..H` (H the head of the registered run) names no file outside the brief's list of owned files; `lib.rs` two added lines, `hdf5/mod.rs` one added line, nothing else under `src/hdf5/` changed but the new `write.rs`; `cgns.rs`, `exodus.rs`, `fluent.rs`, `registry.rs`, `w27c_registry.rs`, `baseline_hashes.rs`, every existing test and every golden unchanged | B, H | 0 files outside the list | rule 3; the brief ("Defaults keep their bits") | 0 | 1 (exact) | unchanged default output |
| L1 | rule 7 | `cargo fmt -p rcfd-io --check`; `cargo clippy -p rcfd-io --all-targets -- -D warnings`; `cargo test -p rcfd-io --release --lib`; `cargo test -p rcfd-io --release --test cgns_export_f103` | local, H | exit status 0 each | rule 7 | 0 | 1 (exact) | code verification |
| G1 | all | the registered run: one full gate on GitHub, `gate/f103-cgns-export`, windows-latest, shards 4, on H | run | every test of `cgns_export_f103` in its test log as ok; its failed set holds no test outside F0 | the brief, task 4 | all ok; within F0 | 1 (exact) | code verification |

A failed test of G1 outside F0 is this work's miss until shown otherwise, with the evidence (the brief). Main has moved
past c7260ba40; a failure in a file this work did not change is reported with its log lines, still as a miss of G1.
`baseline_hashes` is not run: no shared solver file is touched. `docs_site` is run by the gate; the links of this ADR
are checked by a script against the files they name before the commit. E3's walk shares no code with `rcfd_io::hdf5` or
with `hdf5/write.rs`; it is written from the specification's layout tables in the test file. It is not an independent
implementation in the sense of ADR 1210 (the same agent read the same specification for both): the only checks of this
part against bytes written by the HDF5 library are X0 and X1, on a file that is not committed.

## Negative controls and mutations (rule 16)

R and N1 are the negative controls. Mutations, each on a scratch copy of H in S, each run against the one test named:

| Id | Mutation | Test expected to fail |
|---|---|---|
| M1 | `hdf5/write.rs`: the symbol table node's entries in reverse name order | `e3_written_bytes_match_the_specification` |
| M2 | `cgns_write.rs`: every `NFACE_n` face number positive | `e1_ngon_n_nface_n_round_trip_is_bit_identical` |
| M3 | `cgns_write.rs`: the nodes above the base taken one place on (N5 above N2, ...) | `e2_standard_element_types_round_trip` |
| M4 | `hdf5/write.rs`: the end-of-file address written as the length less 1 | `e3_written_bytes_match_the_specification` |
| M5 | `hdf5/write.rs`: the `type` attribute's string size 2 | `e3_written_bytes_match_the_specification` |
| M6 | `cgns_write.rs`: the two dimensions of `Zone_t` data in the other order | `e3_written_bytes_match_the_specification` |
| M7 | `cgns_write.rs`: Inlet written as `BCOutflow` | `e1_ngon_n_nface_n_round_trip_is_bit_identical` |
| M8 | `hdf5/write.rs`: the contiguous layout address written 8 bytes past the data | `e1_ngon_n_nface_n_round_trip_is_bit_identical` |

M3 is committed as `crates/rcfd-io/tests/cgns_export_f103.mutation.patch`, its first line
`# expect-fail: cargo test -p rcfd-io --release --target-dir target/mutation --test cgns_export_f103 -- e2_standard_element_types_round_trip`.

## Decision rule

Done for this part if every row E1 to E3, R, N1, X1, U1, L1 and G1 holds in the registered gate run (G1) and the local
runs, with no amendment, the defaults are bit-identical (U1) and every mutation M1 to M8 is caught by the test named;
partial otherwise. V1 is registered as not run and is not a row of this part's rule (the brief: F-103 is done only when
its whole acceptance is met). F-103 stays partial whatever this part gives: the viewer check (ADR 1210 blocked clauses 1
and 2) and the EnSight items of its gap remain.

## Not covered

Solution fields; more than one base or zone; structured zones; MIXED sections; standard sections for a mesh of more than
one cell type (written as NGON_n/NFACE_n); `ParentElements`; `ElementSizeBoundary` other than 0; families; BC data sets;
cell zones, face zones and node sets of the mesh; the partner and rotation of cyclic patches; empty patches; I8 data;
links; ADF; HDF5 beyond e1 (no new-style groups, chunking, compression, dense storage, or superblock 2 or 3). An HDF5 or
CGNS library check of the written files (none on this machine). The import route of ADR 1214's follow-up. No case key,
no command, no Studio inventory row.

## Open questions for the maintainer

1. **The viewer check (V1).** Open the two samples named in the results addendum in ParaView and record what it shows
   (a), or install a viewer or the HDF5 tools on this machine or in CI for an automated check (b)? Recommended: (a) now,
   (b) as a follow-up item; it is ADR 1210's question 4.
2. **The registry rows** `cgns` and `hdf5` (`registry.rs` lines 74 to 87, asserted `NotSupported` by the existing test
   `w27c_registry.rs` lines 25 to 31) are not changed here; ADR 1210's question 2 stands.

## Amendment 1 (2026-12-16), written before any run of a check

Written while the test was being written, before any test, check or mutation of this registration was run. Two
corrections of the set-up's text; no limit's source or kind changes.

1. **E2, the boundary sections of Y1.** Y1's six pyramids stand on the six faces of the cube, so its boundary is 6
   quadrilaterals and no triangle: the written file has a QUAD_4 section and no TRI_3 section. E2's limit reads, for
   the boundary sections: QUAD_4 (H1, Y1), TRI_3 (T1), TRI_3 and QUAD_4 (W1).
2. **M1's patch `walls`** has 8 faces, not 9: the two prisms have 8 boundary faces, the tetrahedron's base covers one
   of them and adds 3, so 10 boundary faces, 2 in `base` and 8 in `walls`. No limit names the number.

## Addendum 1: results (2026-12-17)

Code head H = e42c50ab9 (code at 60217e4c2, the M3 patch at e42c50ab9); base B = 2757a5676. The test file was run once
in development before the code commit 60217e4c2; it passed on that first run and nothing was changed after it.

| Row | Limit | Measured | Met |
|---|---|---|---|
| E1 | P1, M1: 0 differences; F-011 ok; sections 22/23; volumes within 1e-9 relative, positive | 0 and 0 differences; F-011 ok; `NGON_n` 22, `NFACE_n` 23; worst relative error 0 (P1), 3.3e-16 (M1); all positive | met |
| E2 | H1, T1, W1, Y1: canonical forms equal; F-011 ok; sections as Amendment 1 | equal; ok; `HEXA_8`+`QUAD_4`, `TETRA_4`+`TRI_3`, `PENTA_6`+`QUAD_4`+`TRI_3`, `PYRA_5`+`QUAD_4` | met |
| E3 | 0 mismatches of the byte walk | H1 (35528 bytes, 49 paths) 0; P1 (37728 bytes, 53 paths) 0 | met |
| R | 6 of 6 refused naming the reason | 6 of 6 | met |
| N1 | 5 of 5 planted defects found | 5 of 5 | met |
| X1 | 0 differences from X0 but I4 for I8 | 0; I4 for I8 at `Zone_t`, `IndexRange_t`, `IndexArray_t` | met |
| U1 | 0 files outside the list | 8 files, all owned; `lib.rs` +2, `hdf5/mod.rs` +1, `interchange-formats.md` +8 | met |
| L1 | exit 0 each, on 60217e4c2 | fmt 0; clippy `-D warnings` 0; `--lib` 40 passed; the test file 5 passed | met |
| G1 | every `cgns_export_f103` test ok; no failed test outside F0 | run 49930144240 at e42c50ab9, conclusion failure: the five tests ok (shards 1, 3, 4); failed set {`hdf5_core_f014::c8_unsupported_features_are_errors_naming_the_section`}, not in F0 | **missed** |
| V1 | not run | not run | not run |

G1's miss, with the evidence. The one failed test is part A's c8 (shard 2, `hdf5_core_f014.rs:1133`, 10 of 13). Its
three missed cases are "chunked layout", "dense links" and "dense attributes", which expect the refusal text of the
stubs that parts B and C replaced; the other ten cases are met. This work changes no line of `hdf5/chunk.rs`,
`hdf5/dense.rs` or `hdf5_core_f014.rs` (`git diff --stat 2757a5676..e42c50ab9` on them is empty); the failure comes
with base B, the scratch merge of B, C and D. The registered rule counts it as a miss of G1 all the same. c8 is not
changed here: its edit is the maintainer's. None of the five tests of F0 failed in this run.

Mutations, each on a scratch copy against its one test: M1 E3, M2 E1, M3 E2, M4 E3, M5 E3, M6 E3, M7 E1 caught at their
assertions; M8 caught by E1 at the read (part D refused the file: "CellDimension and PhysicalDimension [262145, 1]").
8 of 8.

Samples for V1 (scratch, not committed): `samples/box_hexa_8.cgns` (H1, 8 cells, 27 points, SHA-256 72733ed2...) and
`samples/tet_prism_mixed.cgns` (M1, 3 cells, **9** points, SHA-256 8a986e2d...), under
`E:/projects/cfd/w49i-work/f103-cgns-export-scratch/`. The registration's ParaView step says 7 points for the mixed
sample; that is a slip of the text, M1 has 9. X1's match is by node label, so an I4 `DataArray_t` of the written file
matched an I4 `DataArray_t` already in X0, not the I8 connectivity of X0's sections.

Deviation of process: the conversation was summarised once before the code; the reading of AGENTS.md, the rules, ADR
1210 and the brief in full that goal step 1 asks after a summary was made only after the gate run, not before the code.

Size (actual): partial; 0; 0; 2; about 400000 (an estimate, not counted).

Decision by the registered rule: **partial** (G1 missed). F-103 stays partial.

### For the lead: roadmap entries

> status: partial

> note: ADR 1216, 2026-12-17, partial (part E of ADR 1210; G1 missed on part A's c8, inherited from B and C): rcfd_io::cgns_write writes a Mesh as unstructured CGNS in HDF5 form (standard sections or NGON_n/NFACE_n, BC_t patches) through a minimal HDF5 writer, read back bit-identical or canonically equal by parts A and D and checked against the specification's fixed fields by an independent byte walk.

> gap: No written CGNS file has been opened in a third-party viewer or checked by the HDF5 or CGNS library (samples wait for the maintainer in ParaView). EnSight Gold export has not been opened in a viewer; its hexa8 node order, nfaced orientation and binary widths are unverified. The registry rows cgns and hdf5 stay NotSupported (ADR 1210 question 2).
