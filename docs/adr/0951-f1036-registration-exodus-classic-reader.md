# ADR 0951: F-1036 registration: an Exodus II reader (netCDF classic and 64-bit offset) with element blocks, side sets and node sets

Status: **REGISTERED 2026-11-30, written before any code of F-1036 and before any run of its checks.** Before this text
nothing of F-1036 was written in the repository and nothing was run: the files and sources under "What was read" were
read. Results go in the addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), as a background agent of the lead. It answers the brief
`docs/adr/briefs/f1036-exodus-classic-reader.md` ([the brief](briefs/f1036-exodus-classic-reader.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Branch `f1036-exodus-classic-reader`,
at the brief's commit 44f006db (equal to `origin/main` when this was written). Scratch folder
`E:/projects/cfd/w49i-work/f1036-exodus-classic-reader-scratch`. Parent: the scoping proposal
[ADR 0932](0932-scoping-proposal-named-mesh-regions-and-region-setup-from-the-mcp-server.md) (key
`exodus-classic-reader`, its question 5 answered (a): Exodus II and `.inp` before CGNS and HDF5).

Size (agent): done; 0; 0; 1; 230000

## The item

The acceptance of F-1036, read from `docs/roadmap.json` with a script (the item's record only):

> rcfd-io reads an Exodus II file in netCDF classic or 64-bit-offset form: element blocks of linear tetrahedra and hexahedra (other element types refused and named) become cell zones, side sets patches and node sets named node sets, which rcfd_mesh::Mesh now carries (empty by default and outside content_hash when empty, so every existing mesh hashes as before) and rcfd_fem::convert passes on; a netCDF-4 (HDF5) file is refused with a message naming ADR 0048 D7; a solid case with mesh.file .exo or .e runs, and a hand-written cantilever sample reproduces the result of the same mesh read from Gmsh to 1e-12; import_mesh and inspect_mesh list its regions; the sources are the netCDF classic format specification and the SEACAS Exodus II description, read and located; no new crate. Every limit not stated here is registered in the ADR before the run; every new key is optional, a case without it keeps its bits and its case hash, and generator meshes give identical results.

Clauses: **c1** rcfd-io reads Exodus II in netCDF classic and in 64-bit-offset form; **c2** element blocks of linear
tetrahedra and hexahedra become cell zones, other element types are refused and named; **c3** side sets become patches;
**c4** node sets become named node sets, which `rcfd_mesh::Mesh` now carries, empty by default and outside `content_hash`
when empty, so every existing mesh hashes as before; **c5** `rcfd_fem::convert` passes them on; **c6** a netCDF-4 (HDF5)
file is refused with a message naming ADR 0048 D7; **c7** a solid case with `mesh.file` `.exo` or `.e` runs; **c8** a
hand-written cantilever sample reproduces the result of the same mesh read from Gmsh to 1e-12; **c9** `import_mesh` and
`inspect_mesh` list its regions; **c10** the sources are the netCDF classic format specification and the SEACAS Exodus II
description, read and located; **c11** no new crate; **c12** every new key is optional, a case without it keeps its bits
and its case hash, and generator meshes give identical results.

## What was read

AGENTS.md, the rules (version 6) and the brief, in full, before any other work; ADR 0932 in full (the reading list);
ADR 0944's registration form and its check table; [ADR 0048](0048-wave26c-post-catalogue-export.md) D7 (line 95: no
pure-Rust HDF5 crate adopted); the [tolerance table](../process/tolerances.md) in full. Code, at 44f006db:

- `crates/rcfd-mesh/src/mesh.rs` lines 90 to 790: `Zone`, `BoundarySpec`, `MeshTopology` (serialised, `PartialEq`),
  `Mesh` (private fields, built only in `from_topology`, line 271), `from_cell_faces` (faces keyed by sorted point set,
  boundary faces assigned to patches by key, the cell's own loop kept, leftovers in `defaultFaces`), `validate`, the
  accessors, `add_cell_zone`, `add_face_zone` and `content_hash` (lines 757 to 786: points, face arrays, patch names, starts
  and sizes, zones). The finite-volume mesh has no node sets today.
- `crates/rcfd-io/src/lib.rs` (the module list; `read_msh_with_notes` dispatches Fluent by `(`, gzip or `\x89HDF`, else
  Gmsh), `crates/rcfd-io/src/common.rs` lines 1 to 262 (`guess_kind`, `cell_face_template` with Gmsh's local node order:
  tetrahedron faces `{0,1,2}`, `{0,1,3}`, `{0,2,3}`, `{1,2,3}`; hexahedron `[0,1,2,3]`, `[4,5,6,7]`, `[0,1,5,4]`,
  `[1,2,6,5]`, `[2,3,7,6]`, `[3,0,4,7]`; `build_mesh`, whose surface faces that turn out interior become face zones),
  `crates/rcfd-io/src/gmsh.rs` lines 560 to 660 (`assemble`: points renumbered in order of first use by the cells, then by
  the surface elements; cell groups in name order through a `BTreeMap`; surface groups in order of first appearance, kind
  `None`), `crates/rcfd-io/src/fluent.rs` lines 646 to 652 (the `\x89HDF` refusal), `crates/rcfd-io/src/native_mesh.rs`
  (F-1087 keeps finite-volume node sets beside the mesh, in `NativeMesh::node_sets`; it did not add them to `Mesh`, so
  this item adds them, as the brief asks to check first), `crates/rcfd-io/Cargo.toml` (it already depends on `rcfd-fem`).
- `crates/rcfd-fem/src/convert.rs` lines 1 to 260 (`from_mesh`: one Tet4 or Hex8 block, a mixed mesh refused, surface and
  node sets per patch, element sets per zone, `all`); `crates/rcfd-fem/src/mesh.rs` lines 754 to 790 (`add_node_set`
  refuses a duplicate name and an out-of-range member).
- `crates/rcfd-api/src/solid_case.rs` lines 1180 to 1235 (`mesh.file`: `.rcfdmesh` first, then `.msh` through
  `gmsh::read_file` and `from_mesh`, any other extension refused with `'<file>': only Gmsh .msh files are read`);
  `crates/rcfd-api/src/sim.rs` lines 690 to 730 (the flow case's dispatch: OpenFOAM folder, native magic, then
  `read_msh_file`); the solid test cases `cantilever_hex8.toml` and `gmsh_uniaxial.toml`, and the test helpers of
  `crates/rcfd-api/tests/native_mesh_f1087.rs` lines 1 to 260.
- `crates/rcfd-workspace/src/meshes.rs` lines 370 to 520 (`import_mesh`: OpenFOAM folder or `read_msh_with_notes`, format
  `fluent` or `gmsh`, the file copied under `meshes/` by its name, zones and patches listed) and 610 to 650
  (`check_mesh_name`); `crates/rcfd-workspace/src/inventory.rs` in its parts 1 to 192, 287 to 475 and 752 to 875 (`Tags`,
  `file_tags`, `tag_of`, `inventory` with cell zones, patches and face zones, and the fixed `node_sets_note` that the mesh
  carries no node sets; `inspect_mesh`, `inspect_path`); `crates/rcfd-workspace/tests/mesh_f272.rs` lines 1 to 140 (how a
  test calls the workspace) and `crates/rcfd-mcp/tests/inspect_mesh_f1023.rs` lines 1 to 60.
- The tests that hold the existing hashes: `crates/rcfd-io/tests/gmsh_periodic_f1025.rs`
  (`dh_existing_samples_keep_their_hashes`, ADR 0936's table DH) and `crates/rcfd-api/tests/native_mesh_f1087.rs`
  (`h1_files_without_the_magic_keep_their_content_hash`).

Tools found on the machine: Python 3.9 with numpy 2.0.2 and the Gmsh wheel; no netCDF library, no `ncgen` or `ncdump`, no
scipy, no meshio. No open tool that writes Exodus is installed, so the samples are written by a script of this item from
the specification (D9).

## Sources read (2026-11-30)

Copies are in the scratch folder `src/`; none is vendored and no library code was read.

- **S1, the netCDF classic format specification**: Unidata, "NetCDF: Appendix B. File Format Specifications" (netCDF
  4.10.1 documentation), https://docs.unidata.ucar.edu/netcdf-c/current/file_format_specifications.html, sections "The
  Format in Detail" (the grammar: `magic = 'C' 'D' 'F' VERSION`, `\x01` classic and `\x02` 64-bit offset; `numrecs`;
  `dim_list`, `att_list`, `var_list` with the tags `\x00\x00\x00\x0A`, `\x0C`, `\x0B` and `ABSENT` = two zero words;
  `name = nelems namestring` padded to 4 bytes; `dim_length` 0 for the record dimension; `attr = name nc_type nelems
  values`; `var = name nelems [dimid ...] vatt_list nc_type vsize begin`; types 1 to 6 byte, char, short, int, float,
  double; all values big-endian; `OFFSET` a 32-bit integer for classic and a 64-bit integer for 64-bit offset; `STREAMING`
  = `\xFF\xFF\xFF\xFF`), "Note on vsize", "Note on padding", "Notes on Computing File Offsets" (record variables at
  `begin + record * recsize`, `recsize` the sum of the record variables' `vsize`, no padding when there is exactly one
  record variable), "The 64-bit Offset Format" (only `VERSION` and `OFFSET` differ) and "The NetCDF-4 Format" (a netCDF-4
  file is an HDF5 file).
- **S2, the SEACAS Exodus II description**: G. D. Sjaardema, L. A. Schoof, V. R. Yarberry, "EXODUS: A Finite Element Data
  Model", SAND2008-xxxx draft of 2023-05-22, https://sandialabs.github.io/seacas-docs/exodusII-new.pdf: section 4.8
  (element blocks: element type a string whose first three characters identify the type; connectivity with the node index
  cycling fastest; internal 1-based numbering), Table 4.1 (types `TETRA`, `HEX`, `WEDGE`, `SHELL`, ...), sections 4.9
  (node sets: a list of internal node numbers), 4.11 (side sets: element list and local side list), 4.11.4 (face nodes
  ordered with the outward normal by the right-hand rule) and **Table 4.2** "Sideset Node Ordering", page 31: TETRA sides
  1 `1,2,4`; 2 `2,3,4`; 3 `1,4,3`; 4 `1,3,2`; HEX sides 1 `1,2,6,5`; 2 `2,3,7,6`; 3 `3,4,8,7`; 4 `1,5,8,4`; 5 `1,4,3,2`;
  6 `5,6,7,8` (first-order nodes). Its Appendix A no longer lists the netCDF names; S3 and S4 do.
- **S3, the original Exodus II report**: L. A. Schoof, V. R. Yarberry, "EXODUS II: A Finite Element Data Model",
  SAND92-2137, Sandia National Laboratories, September 1994 (copy read: https://nschloe.github.io/meshio/exodus.pdf, the
  report itself, OCR text): section 3.5 (internal node and element numbers 1 to n; node sets, side set element lists and
  connectivity use them), section 3.8 (elements numbered consecutively across element blocks in file order), section 3.13
  and Table 3 (the property "ID" of element blocks, node sets and side sets), and **Appendix A** "Implementation of
  EXODUS II with netCDF", pages A-1 to A-7: attributes `title`, `version`, `api_version`, `floating_point_word_size`,
  `elem_type` (attached to `connect#`), `name` (attached to a property); dimensions `num_nodes`, `num_dim`, `num_elem`,
  `num_el_blk`, `num_el_in_blk#`, `num_nod_per_el#`, `num_side_sets`, `num_side_ss#`, `num_node_sets`, `num_nod_ns#`,
  `time_step` (unlimited), `len_string`; variables `coord (num_dim, num_nodes)`, `connect# (num_el_in_blk#,
  num_nod_per_el#)` integer, `eb_prop#`, `elem_ss#`, `side_ss#`, `ss_prop#`, `node_ns#`, `ns_prop#`, `time_whole
  (time_step)`.
- **S4, the SEACAS large-model page**: "Large model modifications to the Exodus library", Exodus 8.24 documentation,
  https://sandialabs.github.io/seacas-docs/html/large_model.html: the 64-bit offset form is the default, and the
  coordinates are stored by component as `coordx`, `coordy`, `coordz` instead of `coord`; files of either form are read.
  The pages "Exodus Formats" (`exodus_formats.html`: classic, 64-bit offset, netCDF-4 classic and non-classic on HDF5, and
  CDF5) and "Exodus Element Types" (`element_types.html`: the base topology name, optionally with the node count appended,
  for example `hex20`) of the same documentation.
- **S5, block and side set names**: the Nalu-Wind user manual, "Exodus-II File Format", section "Examining Exodus-II
  Files" (open-source project documentation; copy read:
  https://itopcuoglu.github.io/kynema-ugf/_sources/source/user/nalu_run/nalu_mesh.rst.txt): `ncdump -v eb_names,ss_names`
  shows one name per element block and per side set, as character arrays. No source read names `ns_names`; D3 reads it by
  the same form and says so.
- **S6, the HDF5 signature**: The HDF Group, "HDF5 File Format Specification Version 3.0", section II.A "Disk Format:
  Level 0A - Format Signature and Superblock" (https://support.hdfgroup.org/documentation/hdf5/latest/_f_m_t3.html): the
  signature `\211HDF\r\n\032\n`, searched at byte 0, 512, 1024, 2048 and so on.

## Design

**D1, the netCDF reader.** A private part of the new module `crates/rcfd-io/src/exodus.rs` parses the header of S1's grammar
(magic, `numrecs`, the three lists, names, attributes of the six types, variables with their dimension ids, `vsize` and
`begin`, 4 bytes for `VERSION` 1 and 8 for `VERSION` 2) and reads a non-record variable as `extsize * product(shape)`
values from `begin`, big-endian. Record variables (those whose first dimension has length 0) are listed and not read: no
mesh data of S3 is a record variable (`time_whole` is). Every count is checked against the bytes left before it is used,
so a truncated or corrupt file is refused with the byte where it ended (`exodus: truncated: ... at byte <k> of <n>`) and
never panics. Integer data of type int (4) are read as `i32`; float (5) and double (6) coordinates are both read.

**D2, which files.** `CDF\x01` and `CDF\x02` are read. `CDF\x05` (S4's CDF5) is refused naming CDF5. A file with S6's HDF5
signature at byte 0, 512, 1024, ... is refused with `netCDF-4 (HDF5) files are not read: no HDF5 reader is adopted (ADR
0048 D7); write the file in netCDF classic or 64-bit-offset form`. Any other start is refused as not a netCDF file.
`exodus::claims(path, bytes)` is true for a file starting with `CDF`, or with the extension `.exo` or `.e` (any case); the
dispatchers of D8 use it before their existing readers, so no file another reader reads today changes its path.

**D3, the Exodus mapping (S2, S3, S4, S5).** `num_dim` must be 3 (a 1- or 2-dimensional model is refused naming it).
Coordinates: `coordx`, `coordy`, `coordz` (S4) or else `coord (num_dim, num_nodes)` (S3). Element blocks `i = 1 ..
num_el_blk`: `connect<i>` with its two dimensions, its `elem_type` attribute; a block of 0 elements or without
`connect<i>` is skipped with a note. Element numbers are 1-based and consecutive across the blocks in file order (S3 3.8),
node numbers 1-based (S3 3.5); a reference out of range is refused naming the object and the entry. Node sets `j = 1 ..
num_node_sets`: `node_ns<j>`; side sets `k = 1 .. num_side_sets`: `elem_ss<k>` and `side_ss<k>`. IDs from `eb_prop1`,
`ns_prop1`, `ss_prop1` where present (S3 3.13: the property "ID"), else the index. Names from the rows of `eb_names`,
`ss_names` (S5) and `ns_names` (read by the same form; not in a source read), cut at the first NUL and trimmed; an absent
or empty name becomes `block_<id>`, `sideset_<id>` or `nodeset_<id>` (this ADR's choice). Two blocks, two side sets or two
node sets of one name are refused naming it. Distribution factors, number maps, attributes, properties beyond "ID", QA and
info records and results variables are not read; those present are listed in the notes by name.

**D4, element types.** `elem_type` compared without case: first three characters `TET` with 4 nodes per element is a
linear tetrahedron, `HEX` with 8 a linear hexahedron (S2 4.8 and Table 4.1, S4's element types page). Every other block is
refused: `exodus: block <id> ('<name>'): element type '<type>' with <n> nodes per element is not read (linear tetrahedra
TETRA/TET4 and hexahedra HEX/HEX8 only)`. A file mixing tetrahedra and hexahedra is read; the solid case then refuses it as
`from_mesh` refuses any mixed mesh today (not covered).

**D5, building the mesh.** The cell faces are `common::cell_face_template` of the element's nodes, the template the Gmsh
reader uses. Its faces are, as node sets, exactly the sides of S2's Table 4.2 for TETRA and HEX (Exodus's first-order node
order equals Gmsh's for these two shapes); a unit test checks this (U1). Points are renumbered in order of first use by
the elements in block order, as `gmsh::assemble` does; nodes no element uses are dropped with a note, and node set members
among them are dropped from their sets with a note. Each side `(e, s)` of a side set is the face of element `e` with the
nodes of Table 4.2 row `s` (a side number outside 1 to 4 or 1 to 6 is refused naming the set and the entry). The mesh is
`common::build_mesh(points, cells, surfaces, cell_groups)`: the side sets in file order as surface groups with kind `None`
(the kind guessed from the name, as for Gmsh), so a side set of interior faces becomes a face zone; the blocks as cell
groups in name order, as Gmsh's are. Then each node set is added by D6. The result of a file and of its Gmsh twin (same
nodes, elements and groups) is therefore the same `MeshTopology`, which E1 and E2 check.

**D6, node sets on `Mesh`.** A private field `node_sets: Vec<Zone>` of `Mesh` (not of `MeshTopology`, so nothing
serialised, no struct literal elsewhere and no golden changes), empty from `from_topology`; `add_node_set(name, ids)`
(sorted, deduplicated, refused when a member is not a point; same name replaces, as `add_cell_zone` does),
`node_sets()` and `node_set(name)`. `content_hash` appends, only when the list is not empty, the bytes `node_sets` and per
set its name, its length and its members, after everything it hashes today; for an empty list it writes nothing, so every
mesh that has no node set hashes as before. A mesh rebuilt through `from_topology` (transforms, partitioning) has none:
the sets are an import annotation, kept on the mesh as read.

**D7, `rcfd_fem::convert::from_mesh`.** After the patches and zones, each node set of the mesh is added to the
`SolidMesh` by `add_node_set` under its name; a name already taken (a patch's node set, `all`) is refused by the existing
duplicate-set error, not merged.

**D8, the callers.** The solid case (`solid_case.rs`, `mesh`): a `mesh.file` with the extension `exo` or `e` (any case) is
read by `exodus::read_file` and converted by `from_mesh`, with `mesh.quadratic` as for `.msh`; every other extension keeps
its path and message. `import_mesh` (`meshes.rs`) and `inspect_mesh` (`inventory.rs`, `inspect_path`): a file that
`exodus::claims` is read by the Exodus reader, its format reported as `exodus`, its notes as the reader's, and its tags
the Exodus IDs (dimension 3 blocks, 2 side sets, 0 node sets; tag source `exodus_id`). The inventory lists a mesh's node
sets after its face zones as regions of entity `node_set` (name, tag, counts of nodes, centroid as the mean of the nodes,
bounding box, radial and axial extent, no suggestions), and only for a mesh with node sets is `node_sets_note` replaced by
`node sets are listed as regions of entity node_set`; a mesh without node sets gives the same JSON as before. The flow case
is not changed (open question 1). No schema key, no tool, no tool description and no golden changes.

**D9, the samples.** `crates/rcfd-io/tests/data/gen_exodus_samples.py` (Python 3.9, standard library only) writes, from S1
to S5, each file and, where named, its Gmsh MSH 2.2 ASCII twin with the same nodes, elements and groups:

- `exodus_cantilever_hex8.exo` (`CDF\x01`): the cantilever of `cantilever_hex8.toml` at Hex8 20 x 2 x 2 (L = 2 m,
  h = 0.1 m; 189 nodes, 80 elements), one block `solid` (ID 1, `HEX8`), side sets `xmin` (ID 1, side 4 of the 4 elements
  at x = 0) and `xmax` (ID 2, side 2 of the 4 at x = L), node sets `root_n0` (ID 1, the node (0, 0, h/2)) and `root_n1`
  (ID 2, the node (0, h, h/2)); `coordx/y/z` double; `time_step` unlimited with `time_whole` and 0 records; names in
  `eb_names`, `ss_names`, `ns_names`. Twin `exodus_cantilever_hex8.msh` with physical groups `solid`, `xmin`, `xmax`.
- `exodus_cantilever_hex8_64.e` (`CDF\x02`): the same model with one record of `time_whole` (numrecs 1).
- `exodus_tet_two_blocks.exo` (`CDF\x01`): the box [0, 2] x [0, 1] x [0, 1] as 2 x 1 x 1 cubes of 6 tetrahedra each
  (Kuhn split along the main diagonal), blocks `left` (ID 10, `TETRA`) and `right` (ID 20, `TET4`), side sets `xmin` (two
  triangles at x = 0) and `mid` (the two interior triangles at x = 1), two node sets without names (IDs 10 and 20); old-form
  `coord (num_dim, num_nodes)` in float (`floating_point_word_size` 4, coordinates exact in binary). Twin
  `exodus_tet_two_blocks.msh`.
- refusal samples: `exodus_wedge6.exo` (a block `WEDGE6`), `exodus_shell4.exo` (a block `SHELL4`, 4 nodes),
  `exodus_hex20.exo` (`HEX20`), `exodus_2d.exo` (`num_dim` 2, `QUAD4`), `exodus_netcdf4_signature.exo` (S6's 8-byte
  signature followed by 56 zero bytes: no HDF5 writer is installed, so this is a file with the signature only, recorded as
  such) and `exodus_cdf5_signature.exo` (`CDF\x05` and 28 zero bytes).

**D10, the topic page.** A section "Exodus II (F-1036)" in `docs/mesh-import.md`: what is read, the names, the refusals,
what is not read.

No new crate (c11): the code is in `rcfd-io`, `rcfd-mesh`, `rcfd-fem`, `rcfd-api` and `rcfd-workspace`, which already
depend on each other as used; no new dependency of any crate.

## Checks

Every check runs in the release profile, once, as registered. Each test prints its numbers and `met` or `MISSED` before its
one assertion. "Topology equal" means `MeshTopology` equal by `==` and the coordinates equal bit for bit.

| Id | Clause | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| E1 | c1, c2, c3, c4 | `exodus_cantilever_hex8.exo` (classic) and `exodus_cantilever_hex8_64.e` (64-bit offset, one record) read by `exodus::read_file`; the twin `.msh` by `gmsh::read_file`: each Exodus mesh's topology equal to the twin's; cell zone `solid` of 80 cells; patches `xmin` and `xmax` of 4 faces each; node sets `root_n0` and `root_n1` of one node each at (0, 0, 0.05) and (0, 0.1, 0.05) bit for bit; the two Exodus meshes' node sets equal (`crates/rcfd-io/tests/exodus_f1036.rs`, `e1_cantilever_classic_and_64bit_offset`) | 0 differences | the tolerance table, row "Same discrete problem by two routes" (`<= 1e-12`), tightened to exact: the same numbers are read by two readers | 0 | 1 | code verification |
| E2 | c2, c3, c4 | `exodus_tet_two_blocks.exo` against its twin: topology equal (12 cells); cell zones `left` and `right` of 6 cells each; patch `xmin` of 2 faces; face zone `mid` of 2 faces; node sets `nodeset_10` (the node (0, 0, 0)) and `nodeset_20` (the four nodes at x = 2) (`e2_tet_blocks_float_old_form_coordinates`) | 0 differences | as E1 | 0 | 1 | code verification |
| R1 | c2, c6 | refusals, each with the stated words in its message: `exodus_wedge6.exo` (`WEDGE6`, `6 nodes`), `exodus_shell4.exo` (`SHELL4`, `4 nodes`), `exodus_hex20.exo` (`HEX20`, `20 nodes`), each also naming its block ID; `exodus_2d.exo` (`num_dim 2`); `exodus_netcdf4_signature.exo` (`netCDF-4 (HDF5)`, `ADR 0048 D7`); `exodus_cdf5_signature.exo` (`CDF5`); every proper prefix (lengths 0 to n - 1) of `exodus_cantilever_hex8.exo` refused without a panic (`r1_other_types_hdf5_and_truncated_files_are_refused`) | 6 of 6 named; n of n prefixes refused | the acceptance (c2 "refused and named", c6 "naming ADR 0048 D7") | as stated | 1 | code verification |
| N1 | c4 | node sets on `Mesh`: the cantilever twin read from Gmsh has no node sets; `add_node_set` of one point changes `content_hash`, a second mesh with the same set has the same hash; an out-of-range member is refused; members are sorted and deduplicated (`n1_mesh_node_sets_and_content_hash`) | as stated | the acceptance (c4) | as stated | 1 | code verification |
| C1 | c5 | `from_mesh` of E1's classic mesh: the `SolidMesh` has node sets `root_n0` and `root_n1` with the mesh's members; negative control: the mesh with an added node set `xmin` (a patch's name) is refused naming `xmin` (`c1_convert_passes_node_sets_on`) | equal; refused | the acceptance (c5) | equal; refused | 1 | code verification |
| U1 | D5 | unit test `exodus::tests::side_table_is_the_cell_faces`: each side of Table 4.2 (TETRA 4, HEX 6) is, as a node set, one face of `cell_face_template`, and the map is one to one | 10 of 10 | S2 Table 4.2 | 10 of 10 | 1 | code verification |
| S1 | c7, c8 | the solid case text of `cantilever_hex8.toml` (its `[output]` removed) with `[mesh] source = "file"`: A `file = "exodus_cantilever_hex8.msh"` with `root_n0` and `root_n1` given by the toml's boxes; B `file = "exodus_cantilever_hex8.exo"` and C `file = "exodus_cantilever_hex8_64.e"`, both without `[node_sets]` (the file's sets are used); each parsed with `SolidCase::parse_toml_in` in `crates/rcfd-io/tests/data`, built and run (static, direct): `max abs(u_B - u_A) / max abs(u_A)` and the same for C (`crates/rcfd-api/tests/exodus_solid_f1036.rs`, `s1_exodus_cantilever_reproduces_gmsh`) | `<= 1e-12` | the acceptance (c8) | 0 (same topology, same element order) | infinite | code verification |
| S2 | c6, c7, c12 | negative controls in the solid case: `file = "exodus_netcdf4_signature.exo"` refused at `mesh.file` naming `ADR 0048 D7`; `file = "x.vtk"` keeps `'x.vtk': only Gmsh .msh files are read`; `file = "exodus_tet_two_blocks.exo"` and its twin `.msh`, each with `[mesh] quadratic = true`, take the same path: the same outcome (both run, displacements within `1e-12` as in S1, or both refused with the same message apart from the file name) (`s2_solid_case_refusals_keep_their_paths`) | as stated | the acceptance (c6); rule 3 | as stated | 1 | code verification |
| W1 | c9 | a fresh project; `import_mesh` of `incoming/exodus_cantilever_hex8.exo` copies it to `meshes/exodus_cantilever_hex8.exo` with format `exodus`, 80 cells, zones `[solid]`, patches `xmin`, `xmax`, `defaultFaces`; `inspect_mesh` with that path lists the cell zone `solid` (tag 1, tag source `exodus_id`), the patches `xmin` (tag 1) and `xmax` (tag 2), and node sets `root_n0` and `root_n1` (entity `node_set`, 1 node each, tags 1 and 2); `import_mesh` of the twin `.msh` and `inspect_mesh` of it list no `node_set` and keep the old `node_sets_note`; `import_mesh` of `exodus_netcdf4_signature.exo` is refused naming `ADR 0048 D7` and writes nothing (`crates/rcfd-workspace/tests/exodus_import_f1036.rs`, `w1_import_and_inspect_list_exodus_regions`) | as stated | the acceptance (c9) | as stated | 1 | code verification |
| DE | c4, c12 | existing tests, unedited and passing: `--lib` of `rcfd-mesh`, `rcfd-fem`, `rcfd-io`, `rcfd-api`, `rcfd-workspace`; `rcfd-io` `gmsh_samples` and `gmsh_periodic_f1025` (with `dh_existing_samples_keep_their_hashes`, ADR 0936's table); `rcfd-api` `native_mesh_f1087` (with `h1_files_without_the_magic_keep_their_content_hash`), `sb_solid_case`, `case_hashes_w48u`, `w48v_case_hashes`; `rcfd-workspace` `mesh_f272`; `rcfd-mcp` `inspect_mesh_f1023` and `inspect_mesh_list_f1023` | 0 failed | rule 3; the tolerance table, row "Bit-identity of default output" | 0 failed | 1 | unchanged default output |
| B1 | c12 | `cargo test -p rcfd-api --release --test baseline_hashes` | pass | rule 3 | pass | 1 | unchanged default output |
| G1 | c10, c11, c12 | `git diff --stat 44f006db` names no golden, no hash table, no test file that existed before, no schema text, no `Cargo.toml` or `Cargo.lock`, and neither `docs/roadmap.json` nor `docs/adr/index.md`; the section "Sources read" above names each source with its place | none; S1 to S6 located | rule 3; rule 9; the acceptance (c10, c11) | none | 1 | unchanged default output |

S2's last clause is a check of equal paths: `mesh.quadratic` treats an Exodus mesh as it treats the same mesh from Gmsh.
The case text of that clause fixes the patch `xmin` in x, y and z and loads the patch `defaultFaces` by a traction of
(0, 0, -1e3) Pa (steel as in `cantilever_hex8.toml`, static, direct); the two cases differ only in `mesh.file`.

## Negative controls and mutations (rule 16)

Negative controls are in R1, C1, S2 and W1 (refusals, the name clash, the unchanged message, the twin without node sets).
Mutations, each run once on a `git archive` copy of the branch tip in the scratch folder with `--target-dir
target/mutation`, the diff checked with `git diff --stat` and the mutated line reached:

| Id | Mutation | Expected to be caught by |
|---|---|---|
| M1 | Table 4.2 HEX side 4 replaced by the nodes `1,2,3,4` (side 5's face) | E1 (patch `xmin` differs or is refused) |
| M2 | `OFFSET` read as 4 bytes for `VERSION` 2 too | E1 (the 64-bit file) |
| M3 | `content_hash` writes the tag `node_sets` also for an empty list | DE (`dh_existing_samples_keep_their_hashes`) |
| M4 | `from_mesh` does not pass node sets on | C1, S1 (B and C: unknown set `root_n0`) |
| M5 | the HDF5 refusal without the words `ADR 0048 D7` | R1, S2, W1 |
| M6 | the element-type test by node count only (`SHELL4` read as a tetrahedron) | R1 |
| M7 | the inventory lists no node sets | W1 |
| M8 | the `.exo` branch of the solid case removed | S1 |

M1 is committed as `crates/rcfd-io/tests/exodus_f1036.mutation.patch` (made with `git diff`), its first line `#
expect-fail: cargo test -p rcfd-io --release --target-dir target/mutation --test exodus_f1036 --
e1_cantilever_classic_and_64bit_offset`.

## Decision rule

Done for F-1036 if every clause holds in its registered run with no amendment, the defaults are bit-identical (DE, B1, G1)
and each mutation is caught by a registered check; partial otherwise.

## Not covered

- The flow case does not read `.exo` (open question 1); a mesh imported by `import_mesh` is listed, not yet usable as a
  flow case's `mesh.file`.
- A solid case on a file that mixes tetrahedra and hexahedra (`from_mesh` refuses mixed meshes); higher-order and other
  element types, 1- and 2-dimensional models, CDF5, netCDF-4 (refused), distribution factors, number maps, element
  attributes, results variables, QA and info records.
- Node sets of the native mesh file (`NativeMesh::node_sets`) are not moved onto `Mesh`; node sets are lost when a mesh is
  rebuilt through `from_topology` (D6).
- No real third-party Exodus file is read: the samples are written by this item's script from the sources, and the
  netCDF-4 sample is a signature only (no HDF5 writer is installed).
- `ns_names` is read by analogy with S5's `eb_names` and `ss_names`; no source read names it.

## Open questions for the maintainer

1. **The flow case and `.exo`.** (a) A follow-up item adds the Exodus reader to the flow case's `mesh.file` dispatch by
   `exodus::claims` and to `rcfd check-mesh` and `convert` (recommended: an imported Exodus mesh is listed by
   `import_mesh` but no flow case can use it yet, and the dispatch is by magic, so no existing file changes path); (b) keep
   Exodus for the solid case. This widens the scope of the item and is listed, not taken (rule 6).

## Addendum 1: results (2026-11-30)

Every check below ran once, in the release profile, on the code of commit 1d7acf93 (the samples, reader, callers and
tests), with no amendment and no limit changed. The commit a00debb9 after the runs only names a tuple type for clippy's
`type_complexity` lint in `import_mesh` (`type ExodusRead`); it changes no behaviour, and W1 was not run again.

| Id | Measured | Met |
|---|---|---|
| E1 | classic and 64-bit offset (one record): 80 cells, 189 points, 0 topology differences from the Gmsh twin; zone `solid` 80; `xmin` 4, `xmax` 4; `root_n0` at (0, 0, 0.05), `root_n1` at (0, 0.1, 0.05) bit for bit; the two forms' node sets equal; notes "variables not read: time_whole, eb_status, ns_status, ss_status, coor_names" | met |
| E2 | 12 cells, 0 differences from the twin; `left` 6, `right` 6; patch `xmin` 2; face zone `mid` 2; `nodeset_10` the node (0, 0, 0), `nodeset_20` the four nodes at x = 2 | met |
| R1 | 6 of 6 refused with the stated words (`block 7 ('w'): element type 'WEDGE6' with 6 nodes ...`, likewise `SHELL4` 4 and `HEX20` 20; `num_dim 2: only 3-dimensional models are read`; `netCDF-4 (HDF5) files are not read: no HDF5 reader is adopted (ADR 0048 D7) ...`; `the file is in the CDF5 (64-bit data) form ...`); 8984 of 8984 proper prefixes refused, 0 read, 0 panics | met |
| N1 | the twin has no node sets; hash f38b4cff46016913 without, ad0080f44acb70d6 with `{a: [3]}` and the same with `{a: [3, 3]}`; `[5, 1, 5]` kept as `[1, 5]`; point 189 of 189 refused | met |
| C1 | `root_n0` [4] and `root_n1` [87] in the mesh and in the `SolidMesh`; a node set `xmin` refused: "node set 'xmin' is defined twice" | met |
| U1 | `exodus::tests::side_table_is_the_cell_faces` passed in `rcfd-io --lib` (10 of 10 sides) | met |
| S1 | A (Gmsh twin): 567 displacement values, max abs 1.1265e-3 m; B (`.exo`) and C (`.e`): relative difference 0 (limit 1e-12) | met |
| S2 | netCDF-4 signature refused at `mesh.file` naming ADR 0048 D7; `x.vtk` kept `'x.vtk': only Gmsh .msh files are read`; the quadratic tetrahedral `.exo` and its twin both ran, 135 values, relative difference 0 | met |
| W1 | `import_mesh`: `meshes/exodus_cantilever_hex8.exo`, format `exodus`, 80 cells, zones `[solid]`, patches `xmin`, `xmax`, `defaultFaces`; `inspect_mesh`: `solid` tag 1, `xmin` 1, `xmax` 2, `root_n0` 1 and `root_n1` 2 (1 node each), tag source `exodus_id`, the new note; the twin: format `gmsh`, 0 node set regions, the old note; the netCDF-4 signature refused naming ADR 0048 D7, nothing written | met |
| DE | `--lib`: `rcfd-mesh` 77 passed (2 ignored before this work), `rcfd-fem` 17 (1), `rcfd-io` 33, `rcfd-api` 160 (4), `rcfd-workspace` 27; `gmsh_samples` 1; `gmsh_periodic_f1025` 6 (2 known misses ignored before this work), with `dh_existing_samples_keep_their_hashes`; `native_mesh_f1087` 8; `sb_solid_case` 8 (4); `case_hashes_w48u` 1; `w48v_case_hashes` 0 (its one test ignored before this work); `mesh_f272` 7; `inspect_mesh_f1023` 9 (4); `inspect_mesh_list_f1023` 1; 0 failed | met |
| B1 | `baseline_hashes` 3 passed, 0 failed (1 ignored before this work) | met |
| G1 | `git diff --name-status 44f006db`: added files and 7 modified (`solid_case.rs`, `convert.rs`, `rcfd-io/src/lib.rs`, `mesh.rs`, `inventory.rs`, `meshes.rs`, `docs/mesh-import.md`); no golden, hash table, existing test, schema text, `Cargo.toml`, `Cargo.lock`, `docs/roadmap.json` or `docs/adr/index.md` | met |

Mutations, each on a `git archive` copy of the branch tip with `--target-dir target/mutation`, `git diff --stat` one file
and one line each, the mutated line reached as the failure shows:

| Id | Caught by |
|---|---|
| M1 | E1 (both forms: faces, owners, patches and face zones differ from the twin; `xmin` 2 faces) |
| M2 | E1 (the 64-bit offset file is not read: the test's read fails) |
| M3 | DE, `dh_existing_samples_keep_their_hashes` (every sample's content hash differs from ADR 0936's table) |
| M4 | C1 (node sets not passed on; the clash not refused) and S1 (B and C: "node set 'root_n0' does not exist") |
| M5 | R1 (the netCDF-4 message without `ADR 0048 D7`) |
| M6 | R1 (`exodus_shell4.exo` read, not refused) |
| M7 | W1 (no `node_set` regions, the old note) |
| M8 | S1 (B and C: "only Gmsh .msh files are read") |

8 of 8 caught. Deviations: the mutation driver stopped twice before running a test (a `tar` path and a read-only file of
the copy's `.git`); no test ran in those attempts. M4 was run against both of its registered tests. fmt
(`scripts/fmt_check.py` for the five crates) and clippy (`--all-targets -- -D warnings`) pass; clippy failed once on
`type_complexity`, fixed by a00debb9.

Size (actual): done; 0; 0; 1; 260000.

Decision by the registered rule: **done**. Every clause held in its registered run with no amendment, the defaults are
bit-identical (DE, B1, G1) and each of the 8 mutations was caught by a registered check.

Open question 1 above stays open for the maintainer.

### For the lead: roadmap entries

> Status of F-1036: done.

> ADR 0951, 2026-11-30, done: rcfd_io::exodus reads Exodus II in netCDF classic and 64-bit-offset form (tetrahedral and hexahedral blocks to cell zones, side sets to patches or face zones, node sets to the new node sets of rcfd_mesh::Mesh, outside content_hash when empty, passed on by from_mesh); other types, 2D, CDF5 and netCDF-4 refused (ADR 0048 D7); a solid case reads .exo and .e and the cantilever reproduces its Gmsh twin with difference 0; import_mesh and inspect_mesh list blocks, side sets and node sets with their IDs; 8 of 8 mutations caught.

> Follow-up exodus-flow-case: "Exodus II meshes in the flow case, rcfd check-mesh and convert", deps F-1036; acceptance: Every limit not stated here is registered in the ADR before the run. The flow case's mesh.file, rcfd check-mesh and rcfd convert read an Exodus II file (netCDF classic or 64-bit offset) through rcfd_io::exodus, recognised by its CDF magic before the Fluent and Gmsh dispatch; the samples of ADR 0951 built through a flow case give the topology of their Gmsh twins bit for bit; every file another reader reads today keeps its path and its content_hash, and baseline_hashes.rs and the case and mesh hash tables pass unedited.

## Answers of the maintainer (2026-11-30), written by the lead

Taken by the lead on the maintainer's standing instruction of 2026-11-26 (go with the recommended option always): question 1, option (a), entered as F-1127. The type alias after W1's run is accepted (no behaviour change).

Merged at cad7199b.
