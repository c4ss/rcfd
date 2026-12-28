# Interchange formats, registers and GLB validation

This page lists the interchange formats rcfd converts, reads and writes, the library entry points for them, and what is not
done or not verified for each. It also covers related library features: registers (named cell sets), the GLB checker, the
format registry and a structural load-deck writer. Roadmap items and decisions: F-119, F-124, F-117, F-280; ADR 0011, ADR 0184.

It is for people who move meshes and results between rcfd and other tools, or call the readers and writers from Rust. Some
formats are only partly delivered; the section "What is NOT done or not verified" comes right after the conversion table. For
importing a mesh into a case, see [mesh import](mesh-import.md); for the case keys that use registers, see the
[case schema](case-schema.md).

All parsers share the hostile-input rules of ADR 0011 section 1:

* no panic on any byte sequence (tested with every prefix of a valid file plus 3000 deterministic mutations);
* no allocation sized from an untrusted header count (counts are checked against the bytes that remain before anything is
  reserved);
* hard caps (file 1 GiB, 50 million items, 4096 blocks);
* located errors (`line N` for text, `byte offset N` / `record N` for binary, JSON pointers for GLB).

`crates/rcfd-io/src/guard.rs` holds the caps and the fuzz helper.

## `rcfd convert <in> <out>`

| Direction | Extension | Notes |
| --- | --- | --- |
| mesh -> STL | `.stl` | boundary patches only: `--patch a,b` (default: all non-empty, non-cyclic patches); binary unless `--ascii`; polygonal faces are fan-triangulated outward-wound |
| STL -> STL | `.stl` | re-encode only (ASCII <-> binary, vertex weld); an STL surface is not a volume mesh and cannot be converted to one |
| mesh -> Tecplot | `.dat` | ASCII FE zone (tri, quad, tet, brick; pyramids and prisms as degenerate bricks), `BLOCK` packing, mesh geometry only (no fields from the CLI; the library writes cell-centred variables); cells with more than 6 faces or faces with more than 4 nodes are refused with the cell number |
| mesh -> XDMF | `.xmf` | XML plus raw little-endian `Float64` / `Int64` `.bin` files next to it; mixed topology (triangle, quad, tet, pyramid, wedge, hex); polyhedra refused with the cell number |
| Plot3D grid -> mesh | `.x` `.xyz` `.p3d` `.grd` | `--block n` (1-based, default 1); the block becomes a hexahedral mesh with patches `imin ... kmax` |

Library entry points:

* `rcfd_io::stl`;
* `rcfd_io::tecplot` (also a reader for FE and ordered zones, BLOCK and POINT packing, `VARLOCATION`);
* `rcfd_io::plot3d` (multi-block, ASCII and Fortran-unformatted binary, single / double precision, either byte order, iblank,
  function files, headerless C-binary single-grid files via `read_grid_raw`);
* `rcfd_io::xdmf` (writer).

## Surface readers: OBJ and glTF (F-280, ADR 0184)

`rcfd_io::obj` and `rcfd_io::gltf` read a triangulated surface for meshing. Both return
`rcfd_io::common::SurfaceImport { surface, patches, notes }`: an `rcfd_mesh::surface::TriSurface` in metres whose triangle
tag `k` is patch `patches[k]`, and notes that count what was ignored or changed. `SurfaceImport::patch_names()` gives the
map that `TetMesh::to_mesh` takes. `rcfd shape` ([shape report](shape-report.md)) reads them; no case key does yet (M-FAN-B,
[design](designs/m-fan-b.md)).

* **Units.** The length unit is a required argument (`"m"`, `"mm"`, `"in"`, ...; anything that is not a length is an
  error). It is never guessed, for glTF too. `"m"` leaves coordinates bit-identical.
* **Patches and boundary types.** OBJ: one patch per `o` object; faces before the first `o` go to `default`; a repeated
  name adds to the same patch; `ObjOptions { patches: ObjPatches::Groups }` uses `g` groups instead. glTF: one patch per
  node that has a mesh, named by the node, else the mesh, else `mesh<i>`. Boundary types are never guessed.
* **Welding.** Vertices with bitwise-equal coordinates are merged and unused vertices dropped, so a glTF cube split at its
  face seams arrives as a closed surface.
* **OBJ.** `v` (extra values such as colours ignored), `f` with `v`, `v/vt`, `v//vn`, `v/vt/vn`, negative (relative)
  indices, `\` line continuation. Polygons are ear-clipped in the plane of their Newell normal; a polygon with no ear
  becomes a fan, with a note. Texture, normal, material, smoothing, line and curve statements are ignored with a note;
  `surf` is refused. Non-convex polygons above 1024 vertices are refused.
* **glTF 2.0.** `.gltf` with base64 data URIs or sidecar files, and `.glb`. `gltf::read_file` resolves sidecar files in
  the document's folder and refuses absolute paths, `..` and other URI schemes; `gltf::read_bytes` takes a resolver
  closure. Primitive modes 4, 5 and 6, indexed by unsigned 8, 16 or 32 bit integers or not indexed; points and lines are
  skipped with a note. Node transforms are applied; a mirroring transform reverses the triangle order. Refused:
  `extensionsRequired` (Draco, meshopt, quantization), sparse accessors, versions other than 2.x, primitive-restart index
  values. Positions are `f32` in the format.
* **Checks** (`crates/rcfd-io/tests/j4_surface_readers.rs`, R1 to R12 of ADR 0184): cubes, polygons, negative indices,
  ignored attributes, several objects, seven glTF layouts against the OBJ cube, node transforms, located errors for 43
  malformed inputs, no panic on every prefix plus 3000 mutations per format, round trips through `TriSurface` and STL.
  `crates/rcfd-post/tests/j4_glb_reader_cross.rs` reads GLB files written by the F-117 exporter. No third-party exporter's
  files were read: Blender and FreeCAD output is untested.

## HDF5, read-only core (F-014, ADR 1211)

`rcfd_io::hdf5` reads HDF5 files from the public HDF5 File Format Specification Version 3.0, with no HDF5 library. It is
the layer the CGNS reader of ADR 1210 builds on; cases, commands and imports use it only through that reader.

* **API.** `File::from_bytes(Vec<u8>)` or `File::open(path)`; `File::root()`, `File::object("/a/b")`; on an `Object`:
  `is_group`, `is_dataset`, `children()` (stored order), `child(name)`, `attribute_names()`, `attribute(name)`, `read()`.
  A `Value` has `shape()`, `bytes()` (raw elements, C order) and `to_f64()`, `to_i64()`, `to_strings()`, which are exact
  or an error (no float as an integer, no unsigned value above `i64::MAX`, no integer above 2^53 as f64).
* **Read.** Superblock versions 0 to 3 at byte 0, 512, 1024, ...; object headers version 1 and 2 with continuation
  blocks; old-style groups (symbol table, version 1 B-tree, local heap), compact new-style groups (link messages) and
  dense groups and attributes (fractal heap, version 2 B-tree; ADR 1213); scalar, simple and null dataspaces;
  fixed-point and floating-point numbers of 1, 2, 4, 8 bytes in either byte order (any sign, exponent and mantissa
  layout with an implied leading bit), fixed-length strings; compact, contiguous and chunked storage (layout message
  versions 1 to 4), chunks with the deflate, shuffle and Fletcher-32 filters (ADR 1212); attribute messages versions 1
  to 3. Checksums of version 2 structures are verified (Jenkins' lookup3, initial value 0). A chunk of a chunked data
  set that was never written reads as the data set's fill value (messages 0x05, then 0x04), or zeros where none is
  defined; a data set with such chunks above 2^30 bytes is refused (ADR 1239). A contiguous data set whose storage was
  never allocated (an undefined address, layout message versions 2 to 4) reads the same way, with the same bound (ADR 1345).
  Zeros also stand for a fill value that the file marks as *undefined*; the HDF5 library itself gives no value there
  (ADR 1491).
* **Refused, with the specification section in the message.** Any other filter; filtered fractal heaps; variable-length,
  compound, array, enumerated, reference, opaque, bit field, time and complex types; shared messages; external data
  files; virtual data sets; an undefined address in a version 1 layout message; soft and external links when followed. Every address and
  length is checked against the file size: truncated and corrupted files give an error, not a panic.
* **Checks** (`crates/rcfd-io/tests/hdf5_core_f014.rs`): five fixture files written byte by byte by
  `tests/hdf5_support/mod.rs` from the specification, read back exactly; every prefix and every single-byte corruption
  of two of them. No file written by the HDF5 library or another independent implementation was read: none can be made
  on the machine this was written on (ADR 1210).

## CGNS, unstructured, HDF5 form (F-014, ADR 1214)

`rcfd_io::cgns::read_file(path)` or `read_bytes(Vec<u8>)` reads a CGNS database in HDF5 form into a `Mesh`, through
`rcfd_io::hdf5`, from the public CGNS standard (the SIDS and the SIDS-to-HDF5 file mapping, cgns.org). A flow
case, `rcfd` and the project mesh import read `.cgns` files through it (F-1232, see [mesh import](mesh-import.md)).

* **Read.** One `CGNSBase_t` (CellDimension 3, PhysicalDimension 3) with one unstructured `Zone_t`; `GridCoordinates`
  (`CoordinateX/Y/Z`, R4 or R8); `Elements_t` sections of TETRA_4, PYRA_5, PENTA_6, HEXA_8 (faces from the SIDS 3.3.3
  face tables), TRI_3 and QUAD_4 faces, MIXED, NGON_n with NFACE_n (`ElementStartOffset`); `ZoneBC_t`/`BC_t` with
  `PointRange` or `PointList` at `Vertex` (the boundary faces whose nodes all lie in the set) or `FaceCenter` (face
  element numbers) as patches, in order of name, the kind from the BC type (wall, inflow, outflow, symmetry plane, else
  generic); boundary faces no BC names go to `defaultFaces`. Character data is read from HDF5 strings or 1-byte
  integers, integers as I4 or I8.
* **Refused, by name.** A structured zone; more than one base or zone; higher-order element types; NODE and BAR
  elements; unknown type numbers; `GridLocation` other than `Vertex` and `FaceCenter`; and whatever the HDF5 layer
  refuses (above). The number of each element type is its position in the SIDS 7.3 list, a derivation that no file
  written by the CGNS library has yet confirmed.
* **Checks** (`crates/rcfd-io/tests/cgns_reader_f014.rs`): six samples written byte by byte by
  `tests/cgns_support/mod.rs`, one per element family, each read, passed through `check_mesh` (F-011), compared with
  its hand-derived cell, face and patch counts and volume, and round-tripped through the native mesh file; the
  refusals; every truncation of one sample. Two public example files of cgns.org in HDF5 form were opened by the HDF5
  layer (ADR 1214, R0); both need dense groups, and none is committed (their redistribution terms are not clear).
* **Export (F-103, ADR 1216).** `rcfd_io::cgns_write::write_bytes(&Mesh)` or `write_file(path, &Mesh)` writes one base
  and one unstructured zone through a minimal crate-private HDF5 writer (superblock 0, old-style groups, contiguous
  data): one TETRA_4, PYRA_5, PENTA_6 or HEXA_8 section when every cell is that type, with TRI_3 and QUAD_4 sections of
  the boundary faces, else NGON_n and NFACE_n; each patch with faces a `BC_t` at `FaceCenter` by `PointList` (cyclic and
  empty patches as `BCTypeUserDefined`, no periodic data; empty patches, zones, node sets and fields not written).
  Node attributes and data shapes follow a library-written file (ADR 1216, X0). Checked by reading back through this
  reader and by a byte walk of the specification's fixed fields in `tests/cgns_export_f103.rs`; not yet opened in a
  third-party viewer.

## What is NOT done or not verified

* No HDF5 heavy data: the XDMF writer uses raw binary data items only. The title of F-119 ("XDMF/HDF5 writer") is
  therefore not met and the item stays `partial`.
* EnSight Gold (wave 26C, ADR 0048): `rcfd_io::ensight` writes the case, geometry and per-node / per-element scalar and
  vector variable files, ASCII (`%10d`, `%12.5e`) and C Binary, one part, `hexa8` for hexahedra and `nfaced` for every other
  cell, time series as a time set with `*` wildcard file names. Not reachable from `rcfd convert`. Verified only by a
  hand-written reader in the tests and a stdlib-Python reader of the files; no third-party viewer or library was available.
  The `hexa8` node order, the outward `nfaced` face orientation and the 4-byte little-endian binary widths are from memory
  (the public page read does not state them) and unverified. Structured parts, ids, ghost data and ASCII reals beyond five
  digits are not written.
* CGNS (the section above) is checked only on files this crate writes, and HDF5 is read only as the layer of the CGNS reader;
  no file is claimed to be CGNS or HDF5 valid.
* Tecplot polyhedral zones and binary `.plt` are not supported.
* Verification against third-party readers was done with VTK 9.6.2 (`vtkSTLReader`, `vtkTecplotReader`,
  `vtkXdmfReader`, `vtkMultiBlockPLOT3DReader`) through `scripts/check_interchange.py` (meshio is installed but not used
  by the checks); no commercial viewer was available. VTK's Tecplot reader stores float32 coordinates, so a hand-built
  mixed mesh reads back with a volume 3.2e-9 relative off (script tolerance 1e-7).
* Plot3D function files and ASCII Plot3D were only checked against rcfd's own writer and VTK on small generated files.
* The public sample `bluntfinxyz.bin` (NASA blunt fin, hosted in the pyvista vtk-data repository; see
  `validation-data/manifest.json` and `docs/reference-data.md`) is read by `read_grid_raw` with the same block size
  and bounds as VTK. Turning it into a mesh with `block_to_mesh` is refused ("degenerate face": the grid has a
  collapsed edge), which is a recorded limitation.
* VTK's XDMF reader gives negative cell volumes for wedges listed in the VTK/Exodus node order unless the triangle
  winding is reversed, so the writer emits wedges as `[v0, v2, v1, v3, v5, v4]`; this was found by running the
  reader and is covered by the external check.

## Registers (F-124)

A register is a named boolean cell mask (`rcfd_post::registers::Register`) built from

* `type = "box"`: cell centres in `[box_min, box_max]` (inclusive; every component of `box_max` must exceed `box_min`),
* `type = "expression"`: `above <= expression(x, y, z) <= below` at the cell centre (limits inclusive, `+-1e300` means
  unbounded; lengths need units, for example `(x - 0.5 [m])*(x - 0.5 [m])`),
* `type = "boundary_adjacent"`: cells owning a face on the listed `patches`, grown to `layers` face-neighbour layers,
* `type = "cell_zone"`: a mesh cell zone,
* `type = "combine"`: `operation` union / intersection / difference (first operand minus the others) / complement over
  the registers named in `operands` (cycles are diagnosed),

then optionally dilated by `grow` and eroded by `shrink` layers with `neighbours = "faces"` (cells sharing a face) or
`"points"` (cells sharing a vertex). A 10^3 block grows to 1600 cells with face neighbours and to 12^3 = 1728 with point
neighbours.

Use in the settings tree:

* `sources.<n>.zone = "register"` with `register = "<name>"` restricts a momentum source to the register;
* `initial.patches.<n>` with `register`, `variable` (velocity, pressure, temperature) and `value` (3 numbers for velocity,
  1 otherwise) overwrites the initial field inside the register, in name order, after the uniform and expression
  initialisation; cells outside the register are not touched;
* every register is built against the mesh when the simulation is created, so a bad register is reported even when
  nothing uses it.

Post-processing in the library (not yet exposed as case reports):

* `stats` / `stats_component` / `stats_magnitude` give count, volume, min, max, volume-weighted mean and integral of a cell
  field over a register (`None` for an empty register, never NaN);
* `Register::interface_area` is the area of internal faces between the register and the rest;
* `face_jump_indicator` is the largest absolute face jump of a field per cell;
* `mark_by_jump(values, tau, within)` marks cells with indicator `>= tau` (optionally only inside a register) and reports the
  count and the marked volume fraction.

These marks are adaption-style flags only: there is no mesh adaption (refinement) in rcfd yet.

## GLB validation (F-117)

`rcfd_post::glb_check::validate_glb` implements rules G1-G8 of ADR 0011 section 4 (container, accessor and bufferView
bounds and alignment, exact min / max of position data, index range and primitive-restart values, normal length, colour
types, reference ranges, hostile input) with a JSON pointer in every error; `gltf::check_glb` delegates to it.
`scripts/validate_glb.js` runs the Khronos `gltf-validator` (npm, run with node) on exported files.

## Format registry and structural load deck (F-237, ADR 0051)

`rcfd_io::registry` lists every format with its direction and a conformance case: `registry::run_all()` writes a small
known data set per supported format, reads it back where a reader exists, and checks the values. Supported (14): vtu, vtp,
vtk_legacy, openfoam, ensight, stl, tecplot, xdmf, plot3d, gmsh, fluent, nastran_deck, obj, gltf. Registered as `NotSupported` with a
reason: cgns and hdf5 (checked only on files this crate writes). A tampered data value makes the case fail with the format name.

Fluent `.msh` / `.cas` (reader `rcfd_io::fluent`): no public specification document is named for this format in the record. The
reader was written from memory of a public description of the section layout, so its source is UNVERIFIED; it was checked only as a
black box against the public `elbow.msh` sample (OpenFOAM tutorial, GPL, fetched, never committed). See
[mesh import](mesh-import.md) and the [provenance record](provenance.md).

`rcfd_io::nastran::Deck` writes and parses a free-field (comma separated) Nastran-style load deck in full double
precision (`{:?}` formatting, so the round trip is bit-exact): `GRID`, `CTRIA3`, `CQUAD4`, `CHEXA` (second line `,G7,G8`),
`PLOAD4,SID,EID,P1..P4` (blank P2..P4 = uniform), `TEMP,SID,G1,T1,G2,T2,G3,T3`. Parse errors carry `line N`.

Verified (pyNastran documentation pages, read): the PLOAD4 and TEMP field layouts. Unverified (recalled): GRID field order,
element node orders, CHEXA continuation form, free-field syntax in a given solver, and the PLOAD4 sign convention (here a
positive value is fluid pressure pressing on the structure). No third-party solver has read these decks; acceptance by
one cannot be tested here and is not claimed.

Heat-flux loads (F-237, ADR 0244): `RCFDQ,SID,EID,Q`, the repository's own card, not a vendor card: `SID` a positive load set
id, `EID` a `CQUAD4` or `CTRIA3` defined in the deck, `Q` the heat flux per unit area [W/m^2] uniform over the element (written
with `{:?}`, bit-exact), positive from the fluid into the structure; at most one card per `(SID, EID)`, placed before `ENDDATA`.
`nastran::write_with_heat_flux` and `nastran::parse_with_heat_flux` write and read it (`line N` errors); with no heat-flux loads
the text is byte-identical to `Deck::to_string_checked`, and `Deck::parse` still rejects the card as unknown. No third-party
solver reads `RCFDQ`; which vendor heat-flux card it corresponds to is open (no specification of one is in the repository).
`rcfd_post::structural::{wall_heat_flux, map_heat_flux_conservative, shell_heat_flux, deck_heat_rate}` map the fluid wall heat
flux onto the shells (consistent, or conservative in the heat rate) and sum the imported heat rate.

Point loads (ADR 0120): `FORCE,SID,G,CID,F,N1,N2,N3` and `MOMENT` (same fields, load = F N; written with CID 0 and F 1.0, any
other CID is refused on read). The field layout is recalled and unverified. `rcfd_post::rotordyn::load_deck` uses them for the
bearing and mount loads of a rotor-dynamics response: two static load sets per harmonic (real and imaginary part).

`rcfd_post::structural` maps wall pressure by conservative parameter-space overlap (x,y for planes, theta,z for cylinders
with 2 pi periodicity) and temperature through `remap` followed by a linear nodal recovery.

`rcfd_post::solid_loads` (ADR 0436) applies a deck to an `rcfd-fem` solid: `shell_from_surface_set` builds the shell the export
writes onto from a surface set of 4-node faces (same nodes, outward normal of the solid = toward the fluid);
`deck_pressure_loads` turns the uniform `PLOAD4` cards of a set into the consistent nodal loads of the matched faces (for
`solve_static_with`); `deck_temperature_load` turns the `TEMP` cards into `Load::temperature` with one value per solid node.
Grids are matched by coordinates within an absolute tolerance; a grid or element that matches nothing, a corner-varying
`PLOAD4` and a card whose normal points into the solid are refused by their id.

## Where to go next

- [Mesh import](mesh-import.md): reading external mesh files into a case.
- [Case schema](case-schema.md): the register and initial-patch keys of the case file.
- [Reference data](reference-data.md): where the public grid sample read above comes from.
- [Co-simulation protocol](cosimulation-protocol.md): the two-way exchange of wall displacement and force with a structural
  solver, as opposed to the one-way load deck above.
