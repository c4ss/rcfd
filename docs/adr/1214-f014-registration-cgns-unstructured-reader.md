# ADR 1214: F-014 registration: a CGNS/HDF5 unstructured mesh reader (part D of ADR 1210)

Status: **REGISTERED 2026-12-16, written before any code of F-014 and before any run of its checks.** What was done
before this text: reading (below); the download of the CGNS standard's pages and of seven example files into the scratch
folder; the controller's first task of 2026-12-16 (check R0 below), which read two of those files with part A's reader
from a scratch program outside the repository; the reading of the base gate run's artifacts. No library or test code
of this part is written in the repository and no check below was run. Results go in addenda at the end; nothing above
them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), a background agent started by the controller of ADR 1210. It answers
the brief `docs/adr/briefs/f014-cgns-reader.md` ([the brief](briefs/f014-cgns-reader.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Part D of
[ADR 1210](1210-cgns-and-hdf5-reading-and-export-scoping-record.md), with the controller's additions of its Addendum 1
(on the control branch `ctl-f014-f103-cgns-hdf5`). It reads through part A,
[ADR 1211](1211-f014-registration-read-only-hdf5-reader-core.md). Branch `f014-cgns-reader`, made by the controller at
part A's code head 162f28930 (`162f28930c3ee72d9820464ec95cf4d5c112389c`), the base B of every comparison below; the
brief's commit is 89a688917, an ancestor of B. Scratch folder `E:/projects/cfd/w49i-work/f014-cgns-reader-scratch`
(S below).

Size (agent): partial; 0; 0; 2; 420000

## The item and this part

F-014 (partial), acceptance, read from `docs/roadmap.json` by a script: "Each reader loads a sample mesh and passes
F-011; round trip to internal format". Its gap names the CGNS unstructured reader as not built. This part's clauses, from
the brief and ADR 1210 part D:

- **d1** `rcfd_io::cgns` reads an unstructured CGNS database in HDF5 form through part A's `rcfd_io::hdf5` into an
  `rcfd_mesh::Mesh`: `CGNSLibraryVersion_t`, the `CGNSBase_t`, an unstructured `Zone_t`, `GridCoordinates_t`
  (`CoordinateX/Y/Z`), `Elements_t`;
- **d2** element types TETRA_4, PYRA_5, PENTA_6, HEXA_8 and boundary TRI_3 and QUAD_4, each with the node order of the
  SIDS;
- **d3** MIXED, and NGON_n with NFACE_n, through `ElementStartOffset`;
- **d4** `ZoneBC_t`/`BC_t` with `PointList` or `PointRange` as patches;
- **d5** refused by name: a structured zone, more than one base, more than one zone, higher-order elements, an unknown
  element type; each refusal tested where it happens (the call that opens and parses the file);
- **d6** F-014's acceptance on each sample: the mesh passes F-011 (`rcfd_mesh::quality::check_mesh`), and a round trip
  through the internal format (`rcfd_io::native_mesh` write and read) gives the same mesh;
- **d7** samples written byte by byte with part A's builder through `tests/cgns_support/mod.rs`, one per element family,
  each with a known volume and face count derived in the test;
- **d8** a public CGNS example file in HDF5 form: committed only if its licence allows redistribution, it is under
  1 MB and it needs no HDF5 feature outside part A; else the sub-clause is recorded as blocked with what was found;
- **d9** defaults unchanged: nothing that does not call the new module changes its bytes, output or messages (the
  Exodus, Fluent and registry refusals of HDF5 files included);
- **d10** the import wiring (`.cgns` in the case tree, CLI, Studio mesh import) proposed as a follow-up item, not built.

## What was read

`AGENTS.md`, the rules (version 6), ADR 1210 with its Addendum 1 (`git show ctl-f014-f103-cgns-hdf5:...`) and the brief,
each in full, before any other work. Of the repository: ADR 1211 in full; `crates/rcfd-io/src/hdf5/mod.rs` in full
(1336 lines; the API this part uses: `File::from_bytes`, `File::open`, `File::root`, `Object::children`, `child`,
`is_group`, `is_dataset`, `attribute_names`, `attribute`, `read`, and `Value::to_f64`, `to_i64`, `to_strings`,
`bytes`, `dtype`); `crates/rcfd-io/tests/hdf5_support/mod.rs` lines 1 to 60, 180 to 240 and 700 to 977 (the builder's
`write_tree`, `Group`, `Data`, `Attr`, `Dtype`, `Style`, `Sizes`); `crates/rcfd-io/tests/hdf5_core_f014.rs` lines 1 to
30 and its mutation patch lines 1 to 12 (forms); `crates/rcfd-mesh/src/mesh.rs` lines 1 to 500 (`Mesh::from_cell_faces`,
`BoundarySpec`, `PatchKind`); `crates/rcfd-mesh/src/quality.rs` lines 240 to 260 and the fields of `QualityReport` with
`is_ok`; `crates/rcfd-io/src/native_mesh.rs` lines 1 to 120, 495, 619 and 750 to 760 (`NativeMesh`, `to_bytes`,
`from_bytes`, `mesh_differences`); `crates/rcfd-io/Cargo.toml`; `crates/rcfd-io/src/lib.rs` lines 16 to 47;
`docs/interchange-formats.md` lines 70 to 95; `docs/process/tolerances.md` in full; `scripts/process_report.py` lines
463 to 600 and 776 to 900 (what it reads in a registration); the entries of F-014 and F-103 in `docs/roadmap.json` (by a
script); A's proposal file `docs/roadmap/proposals/1211-F-014.json`.

**Sources (rule 4), opened and read in this conversation.** All from the CGNS standard's site, `https://cgns.org/`
(`cgns.github.io` answers 301 to it), whose pages carry the line "Dedicated to the public domain with CC0 1.0". Saved as
HTML and as text (by a 20-line standard-library script `S/h2t.py`) in `S/src-cgns/`.

1. *CGNS/HDF5 - An HPC implementation* (`/standard/hdf5.html`), the SIDS-to-HDF5 file mapping, read in full. Sections
   "The CGNS Node Mapping" (table "Basic Node": a node is an HDF5 group with the attributes `name` U8LE[33], `label`
   U8LE[33], `type` U8LE[3] and ` order`, and an optional data set ` data`; "All the children groups of a node are
   understood as SLL children nodes of this node unless the group name starts with a space character"; table "Root
   Node": name `HDF5 MotherNode`, label `Root Node of HDF5 File`, type `MT`, attributes ` version`, ` format`), "The
   Data Type" (table "Data Types": I4 H5T_NATIVE_INT32, I8 H5T_NATIVE_INT64, R4 H5T_NATIVE_FLOAT, R8
   H5T_NATIVE_DOUBLE, C1 H5T_NATIVE_CHAR, MT no data set, LK a link), "The link mechanism" (a link is an HDF5 soft link),
   "CGNS Databases" and "Internal Organization of a CGNS Database" (the `CGNSBase_t` node directly below the root, and
   `CGNSLibraryVersion_t` beside it).
2. *CGNS/SIDS*, section 6 (`/standard/SIDS/hierarchy.html`), sections 6.2 (`CGNSBase_t`: CellDimension and
   PhysicalDimension; "a CGNS tree can contain more than one base") and 6.3 (`Zone_t`: `ZoneType_t := Enumeration(
   ZoneTypeNull, ZoneTypeUserDefined, Structured, Unstructured )`; VertexSize, CellSize, VertexSizeBoundary; "The
   original grid coordinates should have the name GridCoordinates"; IndexDimension 1 for an unstructured zone).
3. *CGNS/SIDS*, section 7 (`/standard/SIDS/grid.html`), sections 7.1 and 7.2.3 (`GridCoordinates_t`, unstructured:
   one-dimensional `CoordinateX`, `CoordinateY`, `CoordinateZ` of VertexSize values), 7.3 (`Elements_t`: ElementRange,
   ElementType, ElementConnectivity, ElementStartOffset "required only for MIXED, NGON_n and NFACE_n"; the enumeration
   `ElementType_t := Enumeration( ElementTypeNull, ElementTypeUserDefined, NODE, BAR_2, BAR_3, TRI_3, TRI_6, QUAD_4,
   QUAD_8, QUAD_9, TETRA_4, TETRA_10, PYRA_5, PYRA_14, PENTA_6, PENTA_15, PENTA_18, HEXA_8, HEXA_20, HEXA_27, MIXED,
   PYRA_13, NGON_n, NFACE_n, BAR_4, TRI_9, TRI_10, QUAD_12, QUAD_16, TETRA_16, TETRA_20, PYRA_21, PYRA_29, PYRA_30,
   PENTA_24, PENTA_38, PENTA_40, HEXA_32, HEXA_56, HEXA_64 )`; elements numbered globally from 1 across the sections of
   a zone; MIXED: each element is its type then its nodes, `ElementStartOffset[n] = ElementStartOffset[n-1] +
   NPE[Etype_n] + 1`; NGON_n: the nodes of each face, offsets by node counts; NFACE_n: signed face numbers, positive
   outward, offsets by face counts) and 7.4.1 to 7.4.4 (the four examples).
4. *CGNS/SIDS*, section 3.3 (`/standard/SIDS/convention.html`), "Unstructured Grid Element Numbering Conventions",
   3.3.2 (2-D elements: the normal is (N2 - N1) x (N3 - N1)) and 3.3.3.1.1, 3.3.3.2.1, 3.3.3.3.1, 3.3.3.4.1 with the
   figures `tetra_4.png`, `pyra_5.png`, `penta_6.png`, `hexa_8.png` (`/_images/`, saved in `S/src-cgns/img/` and looked
   at). The face tables of those figures, "faces oriented so that the cross product ... is oriented outward":
   TETRA_4 F1 (N1, N3, N2), F2 (N1, N2, N4), F3 (N2, N3, N4), F4 (N3, N1, N4); PYRA_5 F1 (N1, N4, N3, N2), F2 (N1, N2,
   N5), F3 (N2, N3, N5), F4 (N3, N4, N5), F5 (N4, N1, N5); PENTA_6 F1 (N1, N2, N5, N4), F2 (N2, N3, N6, N5), F3 (N3,
   N1, N4, N6), F4 (N1, N3, N2), F5 (N4, N5, N6); HEXA_8 F1 (N1, N4, N3, N2), F2 (N1, N2, N6, N5), F3 (N2, N3, N7, N6),
   F4 (N3, N4, N8, N7), F5 (N1, N5, N8, N4), F6 (N5, N6, N7, N8). The node positions of the figures: TETRA_4 N1 N2 N3 a
   base triangle, N4 the apex; PYRA_5 N1 to N4 the base quadrilateral, N5 the apex; PENTA_6 N1 N2 N3 the lower
   triangle, N4 N5 N6 above them in the same order; HEXA_8 N1 to N4 the lower quadrilateral, N5 to N8 above them.
5. *CGNS/SIDS*, section 9 (`/standard/SIDS/boundary.html`), sections 9.2 (`ZoneBC_t`), 9.3 (`BC_t`: "GridLocation is
   optional; if absent its default value is Vertex"; "One of PointRange or PointList must be specified but not both";
   the table of GridLocation against CellDimension: for CellDimension 3, Vertex gives vertices and FaceCenter gives
   faces; "For unstructured grids, edge and face elements are indexed using their element numbering as defined in the
   Elements_t data structures") and 9.7 (`BCType_t`, its names).
6. *Detailed CGNS Node Descriptions* (`/standard/FMM/nodes.html`), the node attribute tables of `CGNSBase_t` (I4, 1
   dimension of 2: CellDimension, PhysicalDimension), `Zone_t` (cgsize_t, 2 dimensions IndexDimension by 3: VertexSize,
   CellSize, VertexSizeBoundary), `ZoneType_t` (C1, "Structured or Unstructured"), `Elements_t` (I4, 1 dimension of 2:
   "ElementType value, ElementSizeBoundary"), `IndexRange_t` (cgsize_t, IndexDimension by 2: ElementRange, PointRange),
   `IndexArray_t` (cgsize_t, IndexDimension by the list length: PointList), `GridLocation_t` (C1, one of `Vertex`,
   `CellCenter`, `FaceCenter`, `IFaceCenter`, `JFaceCenter`, `KFaceCenter`, `EdgeCenter`), `BC_t` (C1, "BCType value"),
   `ZoneBC_t`, `CGNSLibraryVersion_t` (R4, 1 value), `DataArray_t`.
7. *General Remarks* and *List of enumerated values* (`/standard/MLL/api/general_remarks.html`, `/standard/MLL/api/
   enums.html`), section "Typedefs": the enumerations are C enumerations of the keywords, listed in the same order as
   SIDS 7.3, and "xxxNull and xxxUserDefined" are "numerically equivalent" to CG_Null and CG_UserDefined.

**The integer of each element type.** No page read states the number stored for an element type; SIDS 7.3 and the
enumeration page give the order, and the general remarks say the types are C enumerations. A C enumeration without
explicit values numbers its members from 0 upward in order (ISO/IEC 9899, section 6.7.2.2, paragraph 3, the rule this
derivation relies on; the standard itself was not opened here). The reader takes each type's number as its 0-based
position in the list of SIDS 7.3: NODE 2, BAR_2 3, TRI_3 5, QUAD_4 7, TETRA_4 10, PYRA_5 12, PENTA_6 14, HEXA_8 17,
MIXED 20, NGON_n 22, NFACE_n 23, up to HEXA_64 39. This is a derivation, not a value read; the one file that could
confirm it independently (R0, `particles_example.cgns`, "Unstructured mesh") keeps its zone behind dense link storage,
which part A refuses. The confirmation is asked of the controller when part C is merged (question 2).

No vendor documentation, no HDF5 or CGNS library source code, no HDF5 C library, no new crate.

**The base gate run.** Run 49802544622 at c7260ba40: its four `gate-windows-latest-*` artifacts downloaded to
`S/base-run/`; their `progress.log` files name 5 failed tests, the base failed set F0:
`write_new_f998::n3_negative_control_a_shared_plain_write_is_read_partially`,
`sa_beam_opt_ins_default_f672_bits::b_m_the_record_of_main`,
`feature_registry_f1112::z3c_solid_files_accepted_and_no_violation`,
`feature_registry_f1113::z3c_solid_files_accepted_and_no_violation`,
`rcfd_workspace::view::pictures::tests::u2_f1006_a_mesh_picture_is_drawn` (the same five ADR 1211 lists).

## R0: an independent file read by part A (the controller's first task, done before this registration)

The controller asked, before the registration, for a public CGNS example file in HDF5 form written by the real HDF5
library, read with part A's reader as an independent check of A, including its lookup3 initial value of 0.

**Where.** The CGNS site's page "Examples" (`https://cgns.org/current/examples.html`, reached from `cgns.github.io`).
Its terms, as stated at the source: the introduction says "These files are provided to assist CGNS users in testing
their implementations" and "They have been submitted by users "as is" and are not certified by anyone other than the
sender as being CGNS compliant"; the page footer, as on every page of the site, says "Dedicated to the public domain with
CC0 1.0" (linked to `https://creativecommons.org/publicdomain/zero/1.0/`). No file carries its own licence. Whether the
site's footer dedicates files that users submitted is not stated; the terms are therefore not clear enough to commit a
file (the controller's condition), and none is committed.

**What.** Seven files under 1 MB compressed were fetched with `curl` into the new empty folder `S/dl-cgns-examples/`
and unpacked with `gzip -dk` (data only, nothing run). Five are ADF files (signature `@(#)ADF Database`): `5blocks`,
`HeatingCoil`, `MovingTransient`, `StaticMixer`, `tut21`. Two are HDF5, both superblock version 2:

| File | Source | Uncompressed bytes | SHA-256 of the uncompressed file |
|---|---|---|---|
| `particles_example.cgns` ("Box with Particles", contact Alexandre Minot, posted 2024-07-10; "Unstructured mesh with particles in two ParticleZones") | `https://cgns.org/_downloads/729caab58d829307bcbab6041faf8899/particles_example.cgns.gz` | 567144 | `d24a239c4551d995b5a34192f8b45a374fbc995cf2a47b104bd89d11c95ba36b` |
| `sqnz_s.hdf.cgns` ("Constricting channel", contact Marc Poinot, revised 2016-01-25; "Structured, 12 block") | `https://cgns.org/_downloads/ec174e1efabe2bd691be3950720dd536/sqnz_s.hdf.cgns.gz` | 1777496 | `a86eb8b782de96ee3e5855115febd84a483157e09d20a5b40aabad54d864202b` |

**How.** A scratch program `S/walk/src/main.rs` (a crate outside the workspace with a path dependency on this tree's
`rcfd-io` at B, built with its own target folder) opened each file with `rcfd_io::hdf5::File::open`, walked every group
from the root, listed attributes, decoded `name`, `label` and `type` as strings and read every data set. Logs:
`S/walk-particles_example.log`, `S/walk-sqnz_s.hdf.log`.

**Result (one-time check, not repeated in the gate: the files are not committed and a fetch from cgns.org in the
hosted run is not reproducible).**

- Both files open: the version 2 superblock checksum (lookup3 over the 44 bytes before it, initial value 0) matches
  (`particles_example`: stored `10 7b b9 3f`; `sqnz_s`: `f5 38 f5 e3`). Every object header the walk reached is
  version 2 (the files hold 209 and 870 `OHDR` and 257 and 1294 `OCHK` signatures) and each checksum the reader
  verified on the way matched. A's initial value 0 is confirmed by an independent writer.
- `particles_example`: 40 data sets read, 0 read errors, 0 attribute errors, 1 refusal: `/STREAM_00/Zone`, "hdf5: dense
  link storage is not supported yet (ADR 1213) (HDF5 File Format Specification 3.0, section IV.A.2.c)". Read
  correctly as far as can be judged: the root's `name` `HDF5 MotherNode`, `label` `Root Node of HDF5 File`, `type` `MT`
  (as the mapping's table "Root Node"); `CGNSLibraryVersion` R4 4.5; the base `STREAM_00`, I4 data starting 3; 5004
  particle coordinates and solution values as R4.
- `sqnz_s`: 3 data sets read, 1 refusal: the base `/SQNZ`, dense link storage (IV.A.2.c, ADR 1213).
  `CGNSLibraryVersion` R4 3.21. The file also holds 220 `TREE` signatures, which part A does not reach behind the dense
  base; whether they are chunk indexes (part B) is not known from A's errors.
- Two facts of real files used by this part's design: character data (C1) is stored as 1-byte signed integers
  (`H5T_NATIVE_CHAR`), not as an HDF5 string type, while the `name`, `label` and `type` attributes are strings; and
  the nodes carry a `flags` attribute and no ` order` attribute, although the mapping's table lists ` order` as required.
  The reader does not depend on ` order`.

No failure on a feature of part A: not a finding on A. Features needed: part C's dense link storage for both files
(named by A's error, IV.A.2.c). The controller re-checks both on C's head (and B's for `sqnz_s`).

**d8 is blocked**: no example file has clear redistribution terms, and the one unstructured HDF5 example needs part C.

## Design

### Files

`crates/rcfd-io/src/cgns.rs` (the reader), the line `pub mod cgns;` and one line of the module list in the doc comment of
`crates/rcfd-io/src/lib.rs`; tests `crates/rcfd-io/tests/cgns_reader_f014.rs` with its mutation patch, the sample
builder `crates/rcfd-io/tests/cgns_support/mod.rs` (it uses `tests/hdf5_support/mod.rs` unchanged); a CGNS section in
`docs/interchange-formats.md`; this ADR; `docs/roadmap/proposals/1214-F-014.json`. Nothing under `hdf5/`, no other
file. Nothing existing calls the new module, so every existing output keeps its bytes by construction (U1).

### The reader (`cgns.rs`)

API: `pub fn read_file(path) -> Result<Mesh>` and `pub fn read_bytes(Vec<u8>) -> Result<Mesh>`; the HDF5 file is opened
and the whole tree parsed and checked inside the call, so every refusal comes from it. Errors are
`Error::Io("cgns: <what> (CGNS SIDS section <s>)")` or the HDF5 layer's own error, passed through unchanged.

- **Nodes (source 1).** A CGNS node is an HDF5 group; its CGNS children are its child groups whose names do not start
  with a space; its label is the string attribute `label`, its name the link name; its data the data set ` data` when
  present. C1 data is read as a string from either a fixed-length HDF5 string or 1-byte integers (R0); I4 and I8 data by
  `to_i64`; R4 and R8 by `to_f64`. A child that is an HDF5 soft link (an LK node) is refused by part A when followed.
  Dimension order of a node's data is not used: every array this part reads has IndexDimension 1, so it is read flat
  and its element count is checked.
- **Base and zone (sources 2, 6).** The root's children labelled `CGNSBase_t`: none is an error, more than one is refused
  ("more than one CGNSBase_t (n): one base is read"). `CGNSLibraryVersion_t`, if present, must be one R4 or R8 value.
  The base's data must be CellDimension 3 and PhysicalDimension 3, else refused (a surface or 2-D mesh is not read). The
  base's children labelled `Zone_t`: none is an error, more than one refused by name. The zone's `ZoneType_t` child:
  `Structured` refused by name, anything but `Unstructured` an error. The zone's data: 3 values, VertexSize, CellSize,
  VertexSizeBoundary.
- **Coordinates (source 3, 7.1).** The zone's child `GridCoordinates` (label `GridCoordinates_t`), its children
  `CoordinateX`, `CoordinateY`, `CoordinateZ`, each VertexSize values, else an error.
- **Elements (source 3, 7.3; the numbers above).** Every child labelled `Elements_t`, its data [type, boundary count],
  its `ElementRange` [start, end] with 1 <= start <= end, `ElementConnectivity`, and `ElementStartOffset` for MIXED,
  NGON_n and NFACE_n (its absence an error naming it; first value 0, non-decreasing, ElementSize + 1 values, last value
  the connectivity's length). Element numbers of two sections must not overlap. A fixed-type section has ElementSize x
  NPE connectivity values. Node numbers lie in 1..VertexSize and are shifted to 0-based. Types read: TRI_3 (3) and
  QUAD_4 (4) as faces, TETRA_4 (4), PYRA_5 (5), PENTA_6 (6), HEXA_8 (8) as cells; MIXED of any of these six; NGON_n
  as faces of any number (at least 3) of nodes; NFACE_n as cells of signed NGON_n face numbers (sign dropped: the mesh
  orients faces itself). Refused by name: TRI_6, QUAD_8, QUAD_9, TETRA_10, PYRA_14, PENTA_15, PENTA_18, HEXA_20,
  HEXA_27, PYRA_13, BAR_4, TRI_9, TRI_10, QUAD_12, QUAD_16, TETRA_16, TETRA_20, PYRA_21, PYRA_29, PYRA_30, PENTA_24,
  PENTA_38, PENTA_40, HEXA_32, HEXA_56, HEXA_64 ("higher-order element type ..."); NODE, BAR_2, BAR_3 ("element type
  ... is not read"); ElementTypeNull, ElementTypeUserDefined and any number outside 0..39 ("unknown element type n").
  A cell is the list of its faces as node loops, from the face tables of source 4; an NFACE_n cell's faces are the
  NGON_n loops of its face numbers (a number that names no NGON_n face is an error). Cells are ordered by element
  number; their count must equal CellSize.
- **Patches (source 5).** The zone's `ZoneBC_t` child, its `BC_t` children, taken in order of name (HDF5 gives no order
  of children, source 1, "The Child Table"; R0 found no ` order` attribute). Each: the BC type from its data (a string);
  `GridLocation` (default `Vertex`); exactly one of `PointRange` (2 values, first <= last) and `PointList`, else an
  error. `FaceCenter`: the numbers are face elements (TRI_3, QUAD_4, faces of MIXED, NGON_n); a number that is not one is
  an error. `Vertex`: the patch's faces are the boundary faces of the cells (faces of exactly one cell, in the order
  the cells first meet them) whose nodes all lie in the set. Other locations are refused by name. Patch kind from the BC
  type (source 5, 9.7): `BCWall*` Wall, `BCInflow*` and `BCTunnelInflow` Inlet, `BCOutflow*` and `BCTunnelOutflow`
  Outlet, `BCSymmetryPlane` Symmetry, every other Generic. The mesh is built by `Mesh::from_cell_faces(points, cells,
  patches)`, which matches faces by their node sets, orients them and puts boundary faces that no patch names into a
  last patch `defaultFaces`; a face named by two patches is an error there.

### Samples (`tests/cgns_support/mod.rs`, d7)

A tree writer on part A's builder: a CGNS node is an `hdf5_support::Group` with `name`, `label` (33-byte null-padded
strings) and `type` (3-byte) attributes and a ` data` data set; C1 data written as 1-byte integers (as R0 found); I4
or I8 integers, R8 coordinates; the root with ` format` and ` hdf5version` data sets and `CGNSLibraryVersion` R4. Each
sample is written in new style (superblock 2, version 2 headers, compact groups) unless stated, as R0's files are. The
geometry, counts and volumes are written out in the test and derived there by hand:

- **K1, TETRA_4**: the unit cube, 8 vertices, 6 tetrahedra around the diagonal from (0,0,0) to (1,1,1); a TRI_3 section
  of the 2 triangles of z = 0 with a `FaceCenter` BC `bottom` by `PointList`, and a `Vertex` BC `top` by `PointList` of
  the 4 vertices of z = 1. Volume 1; faces: 24 cell faces, 12 on the boundary, so 6 internal and 18 in all; patches
  `bottom` 2, `top` 2, `defaultFaces` 8.
- **K2, PYRA_5**: the unit cube with a ninth vertex at its centre, 6 pyramids on its faces. Volume 1; 6 boundary quads,
  12 internal triangles, 18 faces; one `Vertex` BC `walls` (BCWall) by `PointRange` over vertices 1 to 8 (all corners),
  6 faces, kind Wall, and no `defaultFaces` patch.
- **K3, PENTA_6**: the unit cube cut along the plane through its edges x = y, 2 prisms. Volume 1; 2 x 5 = 10 cell
  faces, 1 internal quad, 8 boundary faces (4 triangles, 4 quads), 9 faces; written in old style (superblock 0) to
  read the same reader path through old-style groups.
- **K4, HEXA_8**: [0,2]^3 cut into 8 unit cubes, 27 vertices numbered x fastest, then y, then z; a QUAD_4 section of
  the 4 quads of z = 0 with a `FaceCenter` BC `inlet` (BCInflow) by `PointRange`, and a `Vertex` BC `outlet`
  (BCOutflow) by `PointRange` over vertices 19 to 27 (the plane z = 2). Volume 8; 48 cell faces, 24 boundary, 12
  internal, 36 faces; patches `inlet` 4, `outlet` 4, `defaultFaces` 16; kinds Inlet and Outlet.
- **K5, MIXED**: one section holding a hexahedron [0,1]^3, two prisms filling [1,2] x [0,1] x [0,1] (cut along the
  diagonal from (1,0) to (2,1)), a pyramid on the hexahedron's top face with apex (0.5, 0.5, 1.5), a tetrahedron on the
  top triangle of the prism with corners (1,0), (2,0), (2,1), apex (5/3, 1/3, 1.5), and a QUAD_4 element, the
  hexahedron's face z = 0, named by a `FaceCenter` BC `floor`. Volume 1 + 1 + 1/6 + 1/12 = 9/4; 6 + 10 + 5 + 4 = 25
  cell faces, 4 internal (hexahedron-prism, prism-prism, hexahedron-pyramid, prism-tetrahedron), 17 boundary, 21
  faces; 5 cells; patches `floor` 1, `defaultFaces` 16.
- **K6, NGON_n and NFACE_n**: two cells stacked, [0,1]^2 x [0,1] and [0,1]^2 x [1,2], the top face of the upper one
  split into 4 quads around a vertex at (0.5, 0.5, 2) (with mid-edge vertices), so the upper cell has 9 faces and is no
  standard type. NGON_n holds the 14 distinct faces; NFACE_n gives the lower cell its 6 face numbers and the upper cell
  its 9, the shared face negative in the upper cell (source 3, 7.3). A `FaceCenter` BC `lid` by `PointRange` over the
  4 top quads (consecutive NGON_n numbers). Volume 2; 15 cell faces, 1 internal, 13 boundary, 14 faces; patches `lid`
  4, `defaultFaces` 9.
- **R1 to R6, refusals**: K1 with `ZoneType` `Structured`; K1 with a second `CGNSBase_t`; K1 with a second `Zone_t`;
  K1 with its TETRA_4 section relabelled TETRA_10 (type 11) and 10 nodes per element; K1 with element type 99; K1 with
  element type 1 (ElementTypeUserDefined).

## Checks

Tests in `crates/rcfd-io/tests/cgns_reader_f014.rs`. Each prints its numbers and `met` or `MISSED` before its one
assertion. Counts, names and kinds are integers or strings and are compared exactly. The volume limit is the tolerance
table's row "Agreement with a closed form", `<= 1e-9` relative, the closed form (the volumes above) being exact for the
discrete problem (straight-sided cells).

| Id | Clause | Check (test) | Fixture | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|---|
| K1 | d1, d2, d4, d6, d7 | `k1_tetra_4_cube_with_tri_3_and_vertex_patches`: `read_bytes`; `check_mesh(&m).is_ok()`; cells, faces, internal faces, patch names, sizes and kinds; total volume; native round trip `mesh_differences` empty | K1 | cells 6, faces 18, internal 6, patches as listed; volume within 1e-9 of 1; F-011 ok; 0 differences | F-014 acceptance; tolerance table row "Agreement with a closed form" | equal; 1e-15 | 1 (exact); 1e6 | code verification |
| K2 | d2, d4, d6, d7 | `k2_pyra_5_cube_of_six_pyramids`, the same measures | K2 | cells 6, faces 18, internal 12, `walls` 6 Wall; volume 1 | as K1 | as K1 | as K1 | code verification |
| K3 | d2, d6, d7 | `k3_penta_6_two_prisms`, the same measures | K3 (superblock 0) | cells 2, faces 9, internal 1, `defaultFaces` 8; volume 1 | as K1 | as K1 | as K1 | code verification |
| K4 | d2, d4, d6, d7 | `k4_hexa_8_grid_with_quad_4_and_point_ranges`, the same measures | K4 | cells 8, faces 36, internal 12, `inlet` 4 Inlet, `outlet` 4 Outlet, `defaultFaces` 16; volume 8 | as K1 | as K1 | as K1 | code verification |
| K5 | d3, d6, d7 | `k5_mixed_section`, the same measures | K5 | cells 5, faces 21, internal 4, `floor` 1, `defaultFaces` 16; volume 9/4 | as K1 | as K1 | as K1 | code verification |
| K6 | d3, d4, d6, d7 | `k6_ngon_n_and_nface_n_polyhedra`, the same measures | K6 | cells 2, faces 14, internal 1, `lid` 4, `defaultFaces` 9; volume 2 | as K1 | as K1 | as K1 | code verification |
| R | d5 | `r_refusals_by_name_at_read`: `read_bytes` of R1 to R6 | R1 to R6 | each an `Err` whose text holds, in turn, `Structured`, `CGNSBase_t`, `Zone_t`, `higher-order element type TETRA_10`, `unknown element type 99`, `unknown element type 1` | ADR 1210 part D ("refused by name") | 6 of 6 | 1 (exact) | code verification |
| N1 | d1 | `n1_not_cgns_and_malformed_trees_are_errors`: bytes with no HDF5 signature; an HDF5 file with no `CGNSBase_t`; K6 with the `ElementStartOffset` of its NGON_n section removed; K4 with a node number VertexSize + 1; K1 with both `PointRange` and `PointList` in a BC; K1 with `GridLocation` `CellCenter` in a BC | variants | each an `Err` (no panic), its text holding `II.A`, `CGNSBase_t`, `ElementStartOffset`, `node`, `PointRange`, `CellCenter` in turn | ADR 1210 part A ("never a panic"); SIDS 7.3, 9.3 | 6 of 6 | 1 (exact) | code verification |
| N2 | d1 | `n2_every_truncation_of_k4_is_an_error_without_a_panic`: every prefix of K4's bytes (0 to len - 1), `read_bytes` under `catch_unwind` | K4 | 0 panics; every prefix an `Err` | ADR 1210 part A ("never a panic"); HDF5 spec II.A (end-of-file address) | 0; all `Err` | 1 (exact) | code verification |
| U1 | d9 | `git diff --stat B..H` (H the head of the registered run) names no file outside the brief's list of owned files; the diff of `lib.rs` is two added lines; nothing under `crates/rcfd-io/src/hdf5/` or `crates/rcfd-io/tests/hdf5_support/` changed; `exodus.rs`, `fluent.rs`, `registry.rs`, `w27c_registry.rs`, `baseline_hashes.rs` and every golden unchanged | B, H | 0 files outside the list | rule 3; the brief ("keeps its bits, its output and its messages") | 0 | 1 (exact) | unchanged default output |
| L1 | rule 7 | `cargo fmt -p rcfd-io --check`; `cargo clippy -p rcfd-io --all-targets -- -D warnings`; `cargo test -p rcfd-io --release --lib`; `cargo test -p rcfd-io --release --test cgns_reader_f014` | local, H | exit status 0 each | rule 7 | 0 | 1 (exact) | code verification |
| G1 | all | The registered run: one full gate on GitHub, `gate/f014-cgns-reader`, windows-latest, shards 4, on H | run | every test of `cgns_reader_f014` in its test log as ok; its failed set holds no test outside F0 | the brief, task 4 | all ok; failed set within F0 | 1 (exact) | code verification |

A failed test of G1 outside F0 is this work's miss until shown otherwise, with the evidence (the brief). Main has moved
past c7260ba40; a failure in a file this work did not change is reported with its log lines, still as a miss of G1.
`baseline_hashes` is not run: no shared solver file is touched. `docs_site` is run by the gate; the links of this ADR are
checked by a script against the files they name before the commit. R0 is recorded above as a one-time check made
before this registration; it is not a row of the decision rule.

## Negative controls and mutations (rule 16)

R, N1 and N2 are the negative controls. Mutations, each on a scratch copy of H in S, each run against the one test named:

| Id | Mutation (in `cgns.rs`) | Test expected to fail |
|---|---|---|
| M1 | PENTA_6 face F1 taken as (N1, N2, N4, N5) instead of (N1, N2, N5, N4) | `k3_penta_6_two_prisms` |
| M2 | the number of HEXA_8 taken as 18 instead of 17 | `k4_hexa_8_grid_with_quad_4_and_point_ranges` |
| M3 | node numbers not shifted to 0-based | `k1_tetra_4_cube_with_tri_3_and_vertex_patches` |
| M4 | a `Vertex` patch takes faces with any node in the set instead of all | `k1_tetra_4_cube_with_tri_3_and_vertex_patches` |
| M5 | MIXED offsets advanced by NPE instead of NPE + 1 | `k5_mixed_section` |
| M6 | NFACE_n face numbers used with their sign (a negative number not matched) | `k6_ngon_n_and_nface_n_polyhedra` |
| M7 | the refusal of a second zone removed (the first zone read) | `r_refusals_by_name_at_read` |
| M8 | PYRA_5 face F1 taken as (N1, N2, N3, N5) | `k2_pyra_5_cube_of_six_pyramids` |

M1 is committed as `crates/rcfd-io/tests/cgns_reader_f014.mutation.patch`, its first line
`# expect-fail: cargo test -p rcfd-io --release --target-dir target/mutation --test cgns_reader_f014 -- k3_penta_6_two_prisms`.

## Decision rule

Done for this part if every row K1 to K6, R, N1, N2, U1, L1 and G1 holds in the registered gate run (G1) and the local
runs, with no amendment, the defaults are bit-identical (U1) and every mutation M1 to M8 is caught by the test named;
partial otherwise. d8 is blocked (R0), so this part is partial whatever the rows give: the expected outcome is partial.
F-014 stays partial: besides d8, the third-party samples of the OpenFOAM and Fluent readers (ADR 1210 question 3) are
missing.

## Not covered

ADF-format CGNS files; structured zones; more than one base or zone; 2-D and surface meshes (CellDimension below 3);
higher-order elements; NODE and BAR elements; rind; `ParentElements`; `VertexSizeBoundary` and `ElementSizeBoundary`
(read, not used); BC data sets, families and `FamilySpecified` BCs resolved through `Family_t`; grid connectivity
between zones; flow solutions; links to other files; moved grids (only `GridCoordinates` is read). The HDF5 features
of parts B and C: a real file whose nodes need dense groups or chunked data is refused by part A's error until they are
merged. The import route (d10, the follow-up below). No case key and no Studio inventory row.

## Open questions for the maintainer

1. **The CGNS example files.** The site's footer dedicates its pages to the public domain (CC0 1.0); the files were
   "submitted by users 'as is'" and carry no licence of their own. Commit `particles_example.cgns` (567144 bytes, under
   1 MB, unstructured) with a README naming its source and the site's CC0 line once part C is merged (a), ask the
   contributors or the CGNS steering committee for written terms first (b), or keep d8 blocked (c)? Recommended: (b),
   then (a) on a yes: the controller's condition is terms that clearly allow redistribution, and the footer does not say
   it covers submitted files.
2. **The integers of the element types** are derived from the order of the enumeration (above), not read. Confirm them
   on `particles_example.cgns` when part C is merged, by reading its zone with this reader in a scratch program (a), or
   accept the derivation (b)? Recommended: (a); it is a one-time check that needs no committed file.

## Amendment 1 (2026-12-16), after the local run of L1 and before its correction

L1's commands were run once on the code of 54813af61 (the working tree just before that commit, the same bytes), after
`cargo fmt -p rcfd-io` had formatted it: `cargo test -p rcfd-io --release --test cgns_reader_f014` passed (9 of 9; run
first without and then once with `--nocapture` to record the printed rows, both 9 of 9), `cargo test -p rcfd-io
--release --lib` passed (40 of 40), `cargo clippy -p rcfd-io --all-targets -- -D warnings` exit 0, and `cargo fmt -p
rcfd-io --check` **exit 1**: one diff, in `crates/rcfd-io/src/cgns.rs` at line 172, the error of `text()` whose format
string is longer than the line width; `cargo fmt` writes it in one form and `--check` asks for the other (rustfmt does
not reach a fixed point on that statement). **L1 is missed as registered and stays missed**; by the decision rule this
part is partial in any case (d8).

The gate runs `cargo fmt --check` before its tests, so without a correction G1 could not run. The correction, committed
after this amendment: the message of that error is shortened so the statement fits the line width; no behaviour, test,
limit or other line changes. fmt is then run once on the corrected head and reported beside the miss as a record of the
corrected code, not as a replacement of L1.

## Addendum 1: results (2026-12-17)

The registered run G1: run 49915457561 on `gate/f014-cgns-reader` at H = 558158ac4, windows-latest, shards 4,
conclusion success; its four `gate-windows-latest-*` artifacts read in `S/gate-run/`.

| Id | Limit | Measured | Met |
|---|---|---|---|
| K1 | cells 6, faces 18, internal 6, patches `bottom` 2 Wall, `top` 2 Outlet, `defaultFaces` 8; volume within 1e-9; F-011 ok; 0 round-trip differences | as the limit; volume 0.9999999999999999, relative error 1.1e-16 | met |
| K2 | cells 6, faces 18, internal 12, `walls` 6 Wall; volume 1 | as the limit; relative error 0 | met |
| K3 | cells 2, faces 9, internal 1, `defaultFaces` 8; volume 1 (superblock 0) | as the limit; relative error 1.1e-16 | met |
| K4 | cells 8, faces 36, internal 12, `inlet` 4, `outlet` 4, `defaultFaces` 16; volume 8 | as the limit; relative error 1.1e-16 | met |
| K5 | cells 5, faces 21, internal 4, `floor` 1, `defaultFaces` 16; volume 9/4 | as the limit; relative error 0 | met |
| K6 | cells 2, faces 14, internal 1, `lid` 4, `defaultFaces` 9; volume 2 | as the limit; relative error 1.1e-16 | met |
| R | 6 of 6 refusals with their text | 6 of 6 | met |
| N1 | 6 of 6 errors with their text, no panic | 6 of 6 | met |
| N2 | 0 panics, every prefix an `Err` | 8192 prefixes, 0 panics, 0 read | met |
| U1 | no file outside the owned list; `lib.rs` two added lines; nothing under `hdf5/`, `hdf5_support/`, the Exodus, Fluent and registry files, `w27c_registry.rs`, `baseline_hashes.rs`, goldens | `git diff --stat 162f28930..558158ac4`: 8 owned files, 1729 insertions, 0 deletions; `lib.rs` +2; 0 files of the protected list | met |
| L1 | fmt, clippy, `--lib`, the test file, exit 0 each | fmt exit 1 on 54813af61 (Amendment 1); clippy 0, `--lib` 40 of 40, test file 9 of 9; after the correction fmt 0 and clippy 0 on H | **missed** |
| G1 | every `cgns_reader_f014` test ok; failed set within F0 | 9 of 9 ok in `progress.log`; 0 failed tests in all four shards (F0's five passed too); doc-tests exit 0 | met |

Mutations, each on a scratch copy of H against the one test named (`S/mutations.log`, `S/mut-M*.log`): M1 caught by
`k3_penta_6_two_prisms` (degenerate face), M2 by `k4_...` (type 17 then unknown), M3 by `k1_...` (point out of
range), M4 by `k1_...` (`top` 10 faces), M5 by `k5_mixed_section` (a HEXA_8 with 7 nodes), M6 by `k6_...` (face -6
names no face), M7 by `r_refusals_by_name_at_read` (two zones read), M8 by `k2_...` (inconsistent orientation): 8 of 8.
M1 is committed as the patch.

R0 (before the registration, one-time): part A read the two HDF5 examples of cgns.org with matching lookup3 checksums;
both stop at dense link storage (part C). Nothing is committed (terms not clear), no fetch script either: a fetch from
cgns.org in the hosted gate is not reproducible, and d8 stays blocked.

Deviations: Amendment 1 (L1). Not run: `baseline_hashes` (no shared solver file), the reading of an independent CGNS
file by this reader (needs part C), the confirmation of the element type numbers (question 2).

Size (actual): partial; 0; 0; 2; 600000

Decision by the registered rule: **partial** (d8 blocked; L1 missed). Every other row met in the registered run, the
defaults bit-identical, every mutation caught.

### For the lead: roadmap entries

> F-014 status: partial

> ADR 1214, 2026-12-16, partial (part D of ADR 1210): a CGNS/HDF5 unstructured mesh reader rcfd_io::cgns (one base, one zone; TETRA_4, PYRA_5, PENTA_6, HEXA_8, TRI_3, QUAD_4, MIXED, NGON_n/NFACE_n; BC_t by PointList or PointRange as patches) reads six byte-built samples that pass F-011 and round-trip exactly; no redistributable public sample.

> F-014 gap: No third-party CGNS sample is committed: the cgns.org examples in HDF5 form have no clear redistribution terms and need dense groups (ADR 1213); the element type numbers are derived from the SIDS 7.3 order, not yet confirmed on a library-written file. The OpenFOAM and Fluent readers are tested only on hand-built meshes, not third-party sample files.

> Follow-up F-1209, CGNS mesh import route: .cgns in the case tree, the command line and the Studio mesh import; deps F-014; acceptance: every limit not stated here is registered in the ADR before the run; a .cgns file named as a case's mesh, given to the command line's mesh import and opened by the Studio's mesh import is read by rcfd_io::cgns into the same mesh, bit for bit, as read_file gives; a refusal of the reader reaches each route with its text; cases and meshes that do not use .cgns keep their bytes and hashes.

The same entries are in `docs/roadmap/proposals/1214-F-014.json`.
