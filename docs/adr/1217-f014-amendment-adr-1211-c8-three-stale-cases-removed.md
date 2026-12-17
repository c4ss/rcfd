# ADR 1217: ADR 1211 amendment, F-014: three stale cases removed from the existing test C8

Status: RECORDED 2026-12-17, an amendment of [ADR 1211](1211-f014-registration-read-only-hdf5-reader-core.md) written
before the edit it records. It registers no new check and changes no limit. Written by the controller of
[ADR 1210](1210-cgns-and-hdf5-reading-and-export-scoping-record.md) (Claude Opus 5.5, `claude-opus-5-5`) on the branch
`f014-hdf5-core` at ad80f9aba.

## Why

ADR 1211's row C8 (`crates/rcfd-io/tests/hdf5_core_f014.rs`, test
`c8_unsupported_features_are_errors_naming_the_section`) asserts that 13 features of HDF5 that part A did not read are
refused with an error naming their specification section. Three of them are read by the later parts: chunked storage by
part B (ADR 1212), dense links and dense attributes by
part C (ADR 1213). Once B and C are merged, those three
cases are read instead of refused and C8 fails; part E's gate run 49930144240 recorded that miss (ADR 1216, Addendum 1).

The test exists, so agent rule 2 leaves its edit to the maintainer. The lead wrote to the controller on 2026-12-17 that
the maintainer approved that day ("yes to ... the CGNS test edits") exactly this edit: remove the three stale cases, 13
cases to 10, and nothing else in the file.

## Old and new

Old (at ad80f9aba, lines 1006 to 1036): the cases "chunked layout" (read of `/d` stored chunked, wanting "section
IV.A.2.i)" and "ADR 1212"), "dense links" (`children()` of a root with `dense_links: Some(8)`, wanting "section
IV.A.2.c)" and "ADR 1213") and "dense attributes" (`attribute_names()` of a root with `dense_attrs: Some(8)`, wanting
"section IV.A.2.v)" and "ADR 1213"); C8 then holds 13 cases.

New: those three `cases.push` blocks and the two `Group` values they use are removed; the other ten cases, their
wanted texts and the assertion `met == cases.len()` are unchanged, so C8 holds 10 cases, each still required to be
refused naming its section. The reads that the three cases used to refuse are checked by B's and C's own tests (ADR 1212
rows B1 to B4, ADR 1213 rows C1 to C3).

The edit is its own commit on `f014-hdf5-core`, the lowest branch of the stack that holds the test, and reaches parts
B, C, D and E and the control branch by merges.
