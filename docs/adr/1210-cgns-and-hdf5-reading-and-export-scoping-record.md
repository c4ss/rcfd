# ADR 1210: CGNS and HDF5 reading and CGNS export, F-014 and F-103 (scoping record)

Status: RECORDED 2026-12-16, a scoping record. It registers no check. It splits what F-014 and F-103 still lack into
parts, each with its own brief and ADR number from 1211 to 1216 (1217 to 1219 are kept for amendments); each part's
registration fixes its limits before any code.

Written by a controller agent (Claude Opus 5.5, `claude-opus-5-5`) started by the lead on 2026-12-16 under
`w49i-work/controller-rules.md`, at main 5e699d995, from its own reading of the tree. The lead's request to the
controller is not the maintainer's word.

## What the items ask

- F-014 (partial), acceptance: "Each reader loads a sample mesh and passes F-011; round trip to internal format". Gap:
  the CGNS unstructured reader is not built (HDF5-based, needs an HDF5 reader); the OpenFOAM and Fluent readers are
  tested only on hand-built meshes, not third-party sample files.
- F-103 (partial), acceptance: "Exports open in third-party viewers". Gap: CGNS and any HDF5 reader or writer are not
  delivered; EnSight Gold export has not been opened in a third-party viewer; hexa8 node order, nfaced orientation and
  binary widths are unverified.

## What exists at 5e699d995

- No HDF5 reader. The lead's request said one exists for the Exodus work (F-1139); it does not. F-1139 (ADRs 0964,
  0987) only recognises the 8-byte HDF5 signature and refuses the file: `crates/rcfd-io/src/exodus.rs` lines 25-26
  (`HDF5_SIGNATURE`), 423-431 (`has_hdf5_signature`, at offsets 0, 512, 1024, ...) and 495-497 (the refusal naming
  ADR 0048 D7). The other HDF5 code is refusals too: `fluent.rs` 650-651, `lib.rs` 53, `rcfd-api/src/mesh_preview.rs`
  348, `rcfd-api/src/sim.rs` 725-739. No crate of the workspace reads HDF5; `Cargo.lock` has no hdf5 crate.
- ADR 0048 D7 decided not to adopt a third-party HDF5 crate and not to deliver CGNS. This record does not adopt one:
  the reader below is written in the workspace from the public specification (agent rule 5 forbids a new crate anyway).
- `miniz_oxide = "=0.9.1"` is already a dependency of `rcfd-tsstore` (`crates/rcfd-tsstore/Cargo.toml` line 21), so
  the deflate filter can use it from `rcfd-io` without a new crate in the graph (registered with `cargo deny check`).
- `crates/rcfd-io/src/registry.rs` lines 74-87 list `cgns` and `hdf5` as `NotSupported`, and the existing test
  `crates/rcfd-io/tests/w27c_registry.rs` lines 25-31 asserts that they are. Changing those rows edits an existing
  test: question 2.
- EnSight Gold export: `crates/rcfd-io/src/ensight.rs`, tests `w26c_ensight.rs` (ADR 0048).
- Mesh check of F-011: `rcfd_mesh::quality::check_mesh` (`crates/rcfd-mesh/src/quality.rs` line 247). Native mesh file
  for a round trip: `rcfd_io::native_mesh` (F-1087).

## What is on this machine (checked 2026-12-16, nothing installed)

No ParaView, VisIt, Tecplot, EnSight or other viewer under `C:/Program Files`, `C:/Program Files (x86)` or
`%LOCALAPPDATA%/Programs`; no `h5dump`, `h5ls`, `cgnscheck` on the path; the Python 3.9 interpreter has none of `h5py`,
`netCDF4`, `vtk`, `paraview`, `meshio`; the WSL Ubuntu-20.04 distribution has none of these either; Docker has no such
image. So no independent HDF5 or CGNS implementation can check a file here.

## Sources the parts read

The HDF5 File Format Specification, version 3.0, The HDF Group (public, `docs.hdfgroup.org`). The CGNS Standard
Interface Data Structures (SIDS) and the CGNS "SIDS-to-HDF5 File Mapping" (public, `cgns.github.io`). RFC 1950 and
RFC 1951 for the zlib/deflate stream. No vendor documentation, no HDF5 or CGNS library code, no linking of the HDF5 C
library. Each agent fetches and cites with section numbers.

Sample files: only files a part's agent writes byte by byte from the specification in its own test code, or a public
CGNS example file whose licence allows redistribution in this AGPL-3.0 repository, committed with its source URL and
licence named. A clause that has neither is blocked.

## The parts

| Part | ADR | Branch | Starts from | Owns |
|---|---|---|---|---|
| A. HDF5 core reader | 1211 | `f014-hdf5-core` | control head | `crates/rcfd-io/src/hdf5/mod.rs`, `hdf5/chunk.rs` and `hdf5/dense.rs` as one-function stubs that return a "not supported" error, the `pub mod hdf5;` line of `lib.rs`, `crates/rcfd-io/tests/hdf5_core_f014.rs`, `crates/rcfd-io/tests/hdf5_support/mod.rs` (the byte builder) |
| B. Chunked storage and filters | 1212 | `f014-hdf5-chunked` | A's head | `hdf5/chunk.rs`, the `miniz_oxide` line of `crates/rcfd-io/Cargo.toml` and the lock file entry, `tests/hdf5_chunked_f014.rs`, `tests/hdf5_support/chunked.rs` |
| C. Dense groups and attributes | 1213 | `f014-hdf5-dense` | A's head | `hdf5/dense.rs`, `tests/hdf5_dense_f014.rs`, `tests/hdf5_support/dense.rs` |
| D. CGNS unstructured reader | 1214 | `f014-cgns-reader` | A's head | `crates/rcfd-io/src/cgns.rs`, its `pub mod` line, `tests/cgns_reader_f014.rs`, `tests/cgns_support/mod.rs`, `tests/data/cgns/` (only a sample whose licence allows it) |
| E. CGNS/HDF5 export | 1216 | `f103-cgns-export` | D's head (with B and C merged into it if they are finished) | `crates/rcfd-io/src/hdf5/write.rs`, `crates/rcfd-io/src/cgns_write.rs`, their `mod` lines, `tests/cgns_export_f103.rs` |

ADR 1215 is not issued (see "Not in scope": import wiring). Every part also owns its ADR, its proposal file
`docs/roadmap/proposals/<ADR>-<item>.json` and its committed mutation patch. `docs/interchange-formats.md`: A adds
an HDF5 section and D a CGNS section; B, C and E state their additions in their ADRs only (B, C and D run at once).
D may add `tests/cgns_support/mod.rs`; A's `tests/hdf5_support/mod.rs` is used, not edited, by B, C, D and E.

A. Read-only HDF5, the parts of the format a small file written today uses: superblock versions 0 to 3 with the
driver-less layout; object headers version 1 and 2 with continuation blocks; old-style groups (symbol table message,
version 1 B-tree of type 0, local heap, symbol table nodes) and new-style compact groups (link info and link messages);
the dataspace (scalar and simple), datatype (fixed-point and floating-point of 1, 2, 4, 8 bytes in either byte order,
fixed-length strings) and data layout messages with compact and contiguous storage; attribute messages versions 1 to
3 held in the object header. A path API (`open`, `group`, `children`, `attribute`, `read as f64/i64/bytes`). Anything
else is an error that names the feature and the specification section, never a panic and never silent garbage; every
offset and length read from the file is bounds-checked against the file size. Size: the main part.

B. Chunked storage: layout message version 3 with the version 1 B-tree of type 1, and version 4 with the indexes the
specification lists (single chunk, implicit, fixed array, extensible array, version 2 B-tree); filter pipeline message
with deflate (through `miniz_oxide`), shuffle and Fletcher-32. An unknown filter is an error naming its id.

C. Dense storage: link info and attribute info messages pointing at a fractal heap and version 2 B-trees (types 5, 6,
8, 9) for groups with more links, and objects with more attributes, than fit compact.

D. CGNS/HDF5 reader on A: a node is an HDF5 group with the attributes `name`, `label`, `type` (and `flags`), its data
in the data set the mapping names. Reads `CGNSLibraryVersion_t`, the first `CGNSBase_t`, unstructured `Zone_t`,
`GridCoordinates_t` (`CoordinateX/Y/Z`), `Elements_t` sections of the standard 3D types (TETRA_4, PYRA_5, PENTA_6,
HEXA_8) and their boundary faces (TRI_3, QUAD_4), NGON_n and NFACE_n with `ElementStartOffset`, MIXED, and
`ZoneBC_t`/`BC_t` with `PointList` or `PointRange` as patches. Into `rcfd_mesh::Mesh`; the F-011 check passes; a
round trip through the native mesh file gives the same mesh. Node orders from SIDS read in this conversation, not from
memory. A structured zone, a second base or zone, and higher-order elements are refused by name. The samples are
built with A's byte builder (and B's or C's if D starts from their merged heads); if a public CGNS example file is
licensed for redistribution, one small file (under 1 MB) is added with its source and licence, else that sub-clause
is recorded as blocked.

E. CGNS/HDF5 export: a minimal HDF5 writer (superblock version 0, old-style groups, contiguous data, attributes in the
object header) and a CGNS unstructured writer of a `rcfd_mesh::Mesh` (NGON_n and NFACE_n, or standard element types
where every cell is one) with boundary patches as `BC_t`. Verified by reading back through A and D, and by a separate
check of the bytes against the specification's fixed fields written in the test. The acceptance clause "exports open
in third-party viewers" is not checked here (blocked, see below).

Order and concurrency (at most three agents at once): A alone first. When A is finished, B, C and D start at once from
A's head (three agents; they own different files). E starts when D is finished. Each part registers one full gate on
GitHub (`gate/<branch>`, windows-latest, shards=4) after its local runs; the base for its failed set is run
49802544622 at c7260ba40 (completed 2026-12-16, all four shards failed), the latest completed Windows gate of main at
or before 5e699d995.

## Blocked clauses

1. "Exports open in third-party viewers" (F-103), for EnSight and for E's CGNS files: no viewer is on this machine
   and none is installed here. The maintainer's to check; E writes a small sample file to its scratch folder and names
   it for that check.
2. EnSight hexa8 node order, nfaced orientation and binary widths (F-103 gap): the only description of EnSight Gold is
   the vendor's, which is not a source (agent rule 4). Blocked on a viewer, as 1.
3. Third-party sample files for the OpenFOAM and Fluent readers (F-014 gap): the OpenFOAM tutorials are GPL-3.0 and no
   licence-free public Fluent mesh is known to the controller; the choice of files is the maintainer's (question 3).
4. A CGNS/HDF5 file written by an independent implementation: none can be made here; only a public example file with a
   redistribution licence, if part D finds one, stands in.

## Not in scope

- Reading netCDF-4 Exodus files through A (F-1139 keeps its refusal; a change would move existing tests).
- Wiring `.cgns` into the case tree, the command line and the Studio's mesh import (ADR 1215 left unissued): F-014's
  acceptance asks for a reader, not an import route. Proposed as a follow-up item by D.
- An HDF5 writer beyond what E needs; XDMF with HDF5 heavy data; ADF-format CGNS; structured CGNS zones; solution
  fields in the CGNS export (F-103 asks for export of the mesh to open; fields can follow).
- The `cgns` and `hdf5` rows of the format registry (question 2).

## Questions for the maintainer

1. The lead's premise that an HDF5 reader exists is wrong (see "What exists"). Build the read-only HDF5 reader in the
   workspace from the specification as parts A to C (a), or keep ADR 0048 D7 and leave CGNS undelivered (b)?
   Recommended: (a). It adds no crate; D7 refused a young third-party crate, not a reader from the specification.
   The controller starts A on this recommendation; the lead may stop it.
2. Turning the registry's `cgns` and `hdf5` rows to `Supported` with conformance cases needs an edit of the existing
   test `w27c_registry.rs` lines 25-31, which asserts they are not. Approve that edit after D and E (a), keep the rows
   as they are (b), or add new rows under other names (c)? Recommended: (a); (c) leaves two contradictory rows.
3. Third-party samples for the OpenFOAM and Fluent readers: the maintainer supplies files he may redistribute (a),
   GPL-3.0 OpenFOAM tutorial meshes are committed with their licence (b), or the sub-clause stays open (c)?
   Recommended: (a) for Fluent and (b) for OpenFOAM if the maintainer agrees GPL-3.0 data may sit in this AGPL-3.0
   repository.
4. Viewer: the maintainer opens E's sample file and the EnSight sample in ParaView and records the result (a), or a
   viewer is installed on this machine or in CI for an automated check (b)? Recommended: (a) now, (b) as a follow-up.

## Addendum 1 (2026-12-16): the maintainer's word as the lead relayed it, and the start of B, C and D

The lead wrote to the controller on 2026-12-16 that the maintainer said that day: "continue the CGNS swarm past part
A". The controller did not hear it from the maintainer; it records the lead's message. The lead's account of part A at
that time: run 49896658234 on `gate/f014-hdf5-core` at 162f28930 was in progress, the local verdict partial (L1, clippy,
missed on the first code commit and corrected after it; mutation M5 not caught by N1 because the root object header is
written last, caught by N2 as a diagnosis). A's commits after 162f28930 touch only its ADR and proposal.

What the controller does on it, by the lead's instructions of that message:

1. Parts B, C and D start now from part A's code head 162f28930, not from A's finished head; three agents, no shared
   files, as planned above. E starts from D's finished head.
2. Every test file so far is written by the part's own byte builder from the same specification as the reader, so no
   file written by the real HDF5 library has been read. Part D's first task is to find a public CGNS/HDF5 example file
   whose licence allows a script to fetch it, and to read it with the reader as an independent check, including the
   lookup3 initial value of 0 that A uses for checksums (`hdf5/mod.rs` line 35), which no independent file has
   confirmed. The file is committed only if its terms clearly allow redistribution, with the terms named as stated at
   the source. A failure there is reported to the controller at once, since it bears on A, B and C. Features of the file
   that need B or C are named by D and checked again on their heads when they are finished.
3. Part B adds, as a new test in its own test file, a truncation and corruption check on a file whose root object
   header is not the last thing written, so that a mutation of M5's kind is reached. A's tests are not edited.
4. A refusal that happens when a file is opened or parsed is tested at that point, not only at a later read.
5. Each part runs its one registered gate only after all its local checks and mutations are done, and hands back
   WAITING ON GATE; the lead watches the hosted runs.

Questions 2, 3 and 4 above (the edit of `w27c_registry.rs` lines 25-31, GPL-3.0 OpenFOAM sample meshes, the viewer
check) are not answered by this word and stay open. Question 1 is answered in practice by the word to continue.

## Addendum 2 (2026-12-16): part A read by the controller

Part A (ADR 1211, branch `f014-hdf5-core`) ends at ad80f9aba. The controller checked: `git status --short` empty; the
only files changed after the gated head 162f28930 are `docs/adr/1211-f014-registration-read-only-hdf5-reader-core.md`
and `docs/roadmap/proposals/1211-F-014.json`; `gate/f014-hdf5-core` is gone from origin; run 49896658234 concluded
`success` at 162f28930. Verdict partial by its registered rule, accepted as such: L1 missed (clippy on 7ea919707,
corrected at 0bfc30d7d) and M5 not caught by N1, its registered test.

M5's gap needs no follow-up item. Part B's new test `n3_truncation_with_the_root_header_written_early`
(`crates/rcfd-io/tests/hdf5_chunked_f014.rs`, ADR 1212 row N3) truncates files whose root object header is not last,
and B's mutation MB5, the length test of `File::bytes` removed (M5's kind), was caught by it with 4102 panics (ADR 1212,
Addendum 1). The gap closes when B merges; B's own gate is still in progress.

Independent evidence for A: the two public CGNS/HDF5 files of ADR 1214 R0 (`particles_example.cgns`, SHA-256
d24a239c..., and `sqnz_s.hdf.cgns`, a86eb8b7...) read with every checksum reached matching on A alone, and with 0 errors
(97 and 408 data sets) on a scratch merge of B's 3d69cbfe3 and C's fa99aecc4, run by the controller.

## Addendum 3 (2026-12-17): part D read by the controller, and its reader on the two public files

Part D (ADR 1214, branch `f014-cgns-reader`) ends at 2930855c6. The controller checked: `git status --short` empty;
the only file changed after the gated head 558158ac4 is `docs/adr/1214-f014-registration-cgns-unstructured-reader.md`;
`gate/f014-cgns-reader` is gone from origin; run 49915457561 concluded `success` at 558158ac4. Verdict partial by its
registered rule, accepted as such: d8 blocked (no public sample may be committed) and L1 missed (fmt on the first code
commit).

On the lead's request, the controller read the two cgns.org files of ADR 1214 R0 through `rcfd_io::cgns::read_file` on
a scratch merge of B's 3d69cbfe3, C's fa99aecc4 and D's 558158ac4 (2757a5676, the base of part E), with scratch
programs in `w49i-work/ctl-f014-f103-scratch/` (`probe-d`, `probe-d2`, `ana.py`); nothing of it is committed.

- `sqnz_s.hdf.cgns` (SHA-256 a86eb8b7...): refused, "cgns: more than one Zone_t (12): one zone is read (CGNS SIDS
  section 6.3)". All 12 zones have `ZoneType` "Structured" and the file has no `Elements_t` node, so it exercises no
  element type.
- `particles_example.cgns` (SHA-256 d24a239c...): one base (cell and physical dimension 3, 3), one zone of `ZoneType`
  "Unstructured", zone data (I8) 1114 vertices and 310 cells. Two `Elements_t` sections: `CELL_FACES` stores the
  ElementType value 22 with ElementRange 1 to 2583 and node lists of 3 to 14 nodes into 1..1114; `CELLS` stores 23 with
  ElementRange 2584 to 2893 and signed face numbers into 1..2583. So the file's own values agree with part D's table for
  NGON_n (22) and NFACE_n (23), and their contents are a face list and a cell list as SIDS 7.3 describes. Its
  `ElementRange`, `ElementConnectivity` and `ElementStartOffset` are 64-bit integers and are read. `read_file` refuses it:
  "mesh error: cell 31 has a degenerate face", raised by the mesh build (`crates/rcfd-mesh/src/mesh.rs` line 334)
  after the reader has parsed the sections. The file holds the cause: 50 of its 2583 faces have zero area by the
  shoelace sum over the coordinates as read, and cell 31's face 104 has nodes 269 and 206 at one point and 405 and 230
  at another; 83 groups of coincident points exist. No mesh was built from either file, so `check_mesh` was not reached.
- Element types exercised by a file of the real library: NGON_n and NFACE_n only. TRI_3, QUAD_4, TETRA_4, PYRA_5,
  PENTA_6, HEXA_8 and MIXED are not. The same cgns.org page holds unstructured files with `Elements_t` sections in ADF
  form (HeatingCoil.cgns, MovingTransient.cgns, StaticMixer.cgns, tut21.cgns), which this reader does not read; an HDF5
  copy of one of them, made with the CGNS library's converter where it is installed, would exercise the standard types.

## Addendum 4 (2026-12-17): the one gate run of the stack with the two approved test edits

Gate run 50032857856 (gate.yml, windows-latest, 4 shards) at 53b2bd0fd, the control branch with parts A to E merged
after ADR 1217 (C8, 13 cases to 10) and ADR 1218 (registry rows and `w27c_registry` R1): concluded `success`, every job
`success`. Its `times.tsv` files hold 6994 tests ok, 1937 ignored and none failed, so its failed set is empty and within
the five failures of base run 49802544622. This work's binaries: `hdf5_core_f014` 11 ok, `hdf5_chunked_f014` 8 ok,
`hdf5_dense_f014` 8 ok and 1 ignored (C's c4 record), `cgns_reader_f014` 9 ok, `cgns_export_f103` 5 ok,
`w27c_registry` 4 ok, `j4_surface_readers` 14 ok. The gate branch is deleted after this reading. Every part stays
partial as registered: no file written by the CGNS library has built a mesh.

## Addendum 5 (2026-12-17): the registry rows back to not supported (ADR 1218, Amendment 1), local runs

The maintainer decided on 2026-12-17, by the lead's message, that the `cgns` and `hdf5` rows are not to be listed as
supported until a file written by the CGNS library has built a mesh. The registry has no partial status. The lead took
option (a). On part E: ADR 1218 Amendment 1 (22bb96432); a revert of the test edit (de5eab7fb), after which
`git diff origin/main -- crates/rcfd-io/tests/w27c_registry.rs` is empty; and b73ac6730. That commit puts both rows back
to `NotSupported` with reasons naming the limit and this ADR, removes the two cases from `registry.rs`, and keeps their
checks as test `x1_registry_round_trips_kept_from_adr_1218` in `cgns_export_f103.rs`. The change is merged into the
control branch at b3b018fa3. The original `w27c_registry` R1 passes with the rows not supported, so the approved edit
was not needed in the end.

Local runs at b3b018fa3 (release, `CARGO_BUILD_JOBS=2`): fmt of `rcfd-io` exit 0; clippy `-p rcfd-io --all-targets
-D warnings` exit 0; `--lib` 40 passed; `hdf5_core_f014` 11, `hdf5_chunked_f014` 8, `hdf5_dense_f014`
8 (plus 1 ignored), `cgns_reader_f014` 9, `cgns_export_f103` 6, `w27c_registry` 4 and `j4_surface_readers` 14
passed, none failed. No second gate was run for this change, as the lead instructed.
