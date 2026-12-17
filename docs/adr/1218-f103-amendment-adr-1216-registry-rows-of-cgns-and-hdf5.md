# ADR 1218: ADR 1216 amendment, F-103: the registry rows of CGNS and HDF5 supported, and the existing test R1 edited

Status: RECORDED 2026-12-17, an amendment of [ADR 1216](1216-f103-registration-cgns-hdf5-unstructured-export.md)
written before the code and the test edit it records. It changes no limit of an earlier ADR. Written by the controller
of [ADR 1210](1210-cgns-and-hdf5-reading-and-export-scoping-record.md) (Claude Opus 5.5, `claude-opus-5-5`) on the
branch `f103-cgns-export` at 4cd155faa (parts A to E merged).

## Why

The format registry (`crates/rcfd-io/src/registry.rs`, F-237, ADR 0051) lists `cgns` and `hdf5` as `NotSupported`
(ADR 0048 D7). With parts A to E (ADRs 1211 to 1214 and 1216) the crate reads HDF5 and reads and writes unstructured
CGNS in HDF5 form, so those rows are stale. The existing test `crates/rcfd-io/tests/w27c_registry.rs`, lines 25 to 31
(in `r1_every_supported_format_has_a_passing_conformance_case`), asserts that the two rows are not supported; ADR 1210
question 2 asked the maintainer to approve its edit. The lead wrote to the controller on 2026-12-17 that the maintainer
approved that day ("yes to ... the CGNS test edits") exactly that edit, and nothing else in any existing test, golden
or hash table.

## The code

- `cgns`: `Supported`, direction `ReadWrite`, extension `.cgns`, conformance case `case_cgns`: the registry's tiny
  mesh (`box_mesh` 2 x 1 x 1) written by `cgns_write::write_bytes` and read by `cgns::read_bytes`; cell, face and
  internal-face counts equal, points equal exactly, every patch kept with its face count, total volume within 1e-12
  (the same comparisons and limits as the registry's OpenFOAM case, ADR 0051). Tampered: the second byte of the HDF5
  signature is changed, and the read must fail.
- `hdf5`: `Supported`, direction `Read` (the HDF5 writer is crate-private, so the crate offers HDF5 reading only),
  extensions `.h5`, `.hdf5`, conformance case `case_hdf5`: the bytes of the same CGNS file opened by `hdf5::File`; the
  root group lists `CGNSLibraryVersion`, and its data set ` data` reads as the one value 4.5 that the writer stores.
  Tampered: as for `cgns`.

These cases check the crate against itself, as every case of the registry does (its module comment); they do not show
acceptance by third-party software (ADR 1210, blocked clause 1).

## The test edit: old and new

Old (`w27c_registry.rs` lines 25 to 31): for `cgns` and `hdf5`, the status must be `NotSupported` with a reason, and
`conformance_for(n)` must fail naming `n`.

New: for `cgns` and `hdf5`, the status must be `Supported` and `conformance_for(n)` must succeed. The rest of the file
is unchanged; the loop over `run_all()` above it already requires every supported case to pass. The edit is its own
commit, whose message names the maintainer's approval.

## Checks, run once on the top of the stack after the code

| Check | Limit | Source of the limit | Kind |
|---|---|---|---|
| `w27c_registry` R1 as edited, with the new rows | passes | the edited test; ADR 0051 R1 | code verification |
| a scratch mutation of `case_cgns` (the face-count comparison inverted) | R1 fails | agent rule 16 | code verification |
| `j4_surface_readers` R12 and `w27c_registry` R1-tampered, unedited | pass | ADR 0051, F-280 | unchanged default output |

The mutation is run on a scratch copy and not committed: the edited test file is not this ADR's to add a patch beside.
