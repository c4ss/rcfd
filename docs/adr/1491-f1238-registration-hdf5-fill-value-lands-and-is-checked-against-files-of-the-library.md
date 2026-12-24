# ADR 1491: F-1238 registration: the fill value of ADR 1345 lands on today's base and is checked against files that the HDF5 library wrote

Status: **REGISTERED 2026-12-24, written before any code, any test file and any run of its checks.** Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead, on the brief `docs/adr/briefs/f1238-hdf5-fill-value.md` ([the brief](briefs/f1238-hdf5-fill-value.md)), by [the rules](../process/agent-rules.md) (`docs/process/agent-rules.md`), version 7. Base aabbc2e36. Dependency: F-1231 (done, [ADR 1239](1239-f1231-registration-hdf5-fill-value-of-unallocated-chunks.md)).

Size (agent): done; 0; 0; 2; 111480

## What exists already

F-1238 was built on 2026-12-22 as ADR 1345 on the branch `f1238-hdf5-contiguous-fill`: the reader's change, its tests, seven mutations. Every row but one of process was met. It did not land, because a row of `c8_unsupported_features_are_errors_naming_the_section` in `hdf5_core_f014.rs`, a test on `origin/main`, asserts the refusal that the item removes. The lead's list of the maintainer's answer of 2026-12-23 has the removal of that row as item 14. The work is also on `approved-stack-1223`, which is not merged, for other reasons.

So the reader is not written again. What ADR 1345 names as missing is added: "no file written by the HDF5 library is read". Two branches:

- `f1238-hdf5-fill-value`: ADR 1345's commits, this ADR and the new files. C8 fails on it at that one row.
- `f1238-approved-row`, one commit more: the approved removal of the row. The lead merges this one if the recorded answer is enough.

## Design

**D1.** The commits of ADR 1345 (520156ad3 with its predecessors, e3c0f1511, 631e1436c) and its text as on `approved-stack-1223`. Nothing in them is changed.

**D2. Files of an independent writer.** h5py (BSD licence, from the Python Package Index) with the HDF5 library that its package holds. It is installed in a folder of its own outside the repository. Only its public functions are called; no source of h5py or of the library is opened. The script `crates/rcfd-io/tests/data/gen_hdf5_fill_samples.py` writes two files, one with the oldest and one with the newest format that the package offers, each with these data sets, and none is written to unless stated:

| Name | Type, shape | Fill value | Reads as |
|---|---|---|---|
| `i32` | i32 [5,7] | -7 | -7 |
| `f64` | f64 [6] | 2.5 | 2.5 |
| `i64be` | i64 big-endian [10] | -2 | -2 |
| `str3` | strings of 3 bytes [4] | "abc" | "abc" |
| `scalar` | f64, rank 0 | 0.125 | 0.125 |
| `default` | u16 [3,4] | never set | 0 |
| `undefined` | u32 [10] | set to undefined | 0, by the item's "zeros where none is defined" |
| `written` | i32 [3], written | 9 | 1, 2, 3 |
| `chunked` | i32 [8], chunks of 4, the first written | 9 | 1, 2, 3, 4, 9, 9, 9, 9 |
| `large` | u8 [2^30 + 1] | 5 | refused, the bound |

The script stops if the library says that a data set of the first seven has storage. It reads each of them back with the library and prints what it gets. The expected arrays in the Rust test are typed from this table.

**D3. Undefined.** The lead asks for a refusal where a value cannot be known. The item's acceptance asks for zeros "where none is defined", and so does ADR 1239 for chunks, on the main line since then. The specification keeps two cases apart: a value never set, and a value marked "undefined". For the first the old message's section says "a fill value of all zero bytes is assumed". For the second it gives nothing. The acceptance rules here, so both read as zeros. What the library itself does with the second is recorded (row L4), as the ground of question 2.

## Checks

| Row | Claim | Check | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| L1 | the value, on foreign files | `hdf5_library_files_f1238.rs`: the first nine data sets of both files, bytes and shape | 18 of 18 equal | D2 | 18 | exact | validation |
| L2 | the bound, on a foreign file | `large` of both files: an error with `IV.A.2.f` and `unallocated` | 2 of 2 | ADR 1239 | 2 | exact | validation |
| L3 | negative control | the same test with the base's reader | the seven unallocated data sets of each file are refused, `written` and `chunked` are read | D2 | as stated | exact | validation |
| L4 | what the library does | the library's own reading of the first seven; for `undefined` its answer, whatever it is | recorded; the six others equal to the table | D3 | none for `undefined` | none | validation |
| K1 | ADR 1345 on this base | `hdf5_contiguous_fill_f1238` | 7 of 7 tests pass | ADR 1345 | pass | exact | code verification |
| K2 | files that read today keep their bytes | `hdf5_chunked_f014`, `hdf5_dense_f014`, `hdf5_fill_f1231`, `cgns_reader_f014`, `cgns_export_f103`, unit tests of `rcfd-io` | pass, unedited | rule 3 | pass | exact | unchanged default output |
| K3 | the one row | `hdf5_core_f014` on the first branch and on the second | only C8 fails, at that row only; all pass | acceptance | as stated | exact | unchanged default output |
| K4 | process | `rustfmt`, clippy with warnings as errors for `rcfd-io`; `docs_site`; all mutation patches apply; proposal check | pass | rule 7 | pass | exact | code verification |

## Mutations

- **M1** (committed with ADR 1345): the value is not written. L1 must fail too.
- **M2**: the old message is looked for first. The test of ADR 1345 C2 must fail; whether L1 fails is recorded, since it depends on what the library writes.
- **M3**: the Size of unallocated storage is compared with the data. L1 must fail, if the library writes size 0; otherwise ADR 1345 C1.
- **M4**: the bound is removed. L2 must fail.

## Decision rule

Done with the merge of `f1238-approved-row` if every row with a limit is met. Partial until then, or if a row is missed. A miss of L1 is a fault of the reader or of a reading of ADR 1239, and is recorded as such.

## Not covered

Files of other writers, or of other versions of the library; a data set with external files; the fill value write time, which the reader does not use; writing.

## Addendum 1: results (2026-12-24)

| Row | Limit | Measured | Met |
|---|---|---|---|
| L1 | 18 of 18 equal | 18 | yes |
| L2 | 2 of 2 | 2 | yes |
| L3 | seven refused, two read, in each file | as stated; `large` refused too | yes |
| L4 | the six others equal to the table | equal, in both files; `undefined`: an error, "read failed: dataset doesn't exist, no data can be read" | yes |
| K1 | 7 of 7 | 7 | yes |
| K2 | pass, unedited | unit tests 40, `hdf5_chunked_f014` 8, `hdf5_dense_f014` 8, `hdf5_fill_f1231` 6, `cgns_reader_f014` 9, `cgns_export_f103` 6 | yes |
| K3 | only C8, at one row; all pass on the second branch | first branch: 10 of 11 pass, C8 has 9 of 10 rows, "unallocated contiguous storage: no error" | yes, second branch in addendum 2 |

**The files.** HDF5 2.0.0 through h5py 3.16.0. The oldest format gives superblock 0, the newest superblock 3. Their hashes are in `docs/reference-data.d/1491-F-1238.part`. The unallocated data sets have layout messages of version 3 in the newest file; version 4 stands there for `chunked` alone.

**Undefined, beyond the registered rows.** A second probe, a chunked data set with an undefined fill value: with no chunk written the library gives the same error. With one chunk written it reads that chunk and leaves the caller's memory for the other as it was. So the library never gives a value there. This reader gives zeros, for chunks since ADR 1239 and now for contiguous storage.

**Mutations.** M1 failed L1, and C1 and C2 of ADR 1345. M2 failed C2; L1 passes with it. M3 failed C1 and R1 of ADR 1345; L1 passes with it, since the library does not write a size below that of the data. M4 failed L2 and R1. So on the library's files L1 shows the value, and only the built files of ADR 1345 show the order of the two messages and the size 0.

**Not shown by a foreign file:** layout versions 2 and 4 for unallocated contiguous storage, the old fill value message on its own, and addresses of 4 bytes. ADR 1345 has them on files built from the specification.

## Open questions for the maintainer

1. The removal of the row "unallocated contiguous storage" of C8 (`hdf5_core_f014.rs`, commit a0d870a7b). The lead's list has it as approved on 2026-12-23, item 14. Options: (a) merge `f1238-approved-row` on that answer; (b) ask again. Recommendation: (a). The row asserts the refusal that this item removes.
2. A fill value marked **undefined** reads as zeros, as the acceptance of F-1231 and of this item says. The library refuses, and the specification gives no value. Options: (a) keep the zeros, named in the documentation, as done; (b) refuse with an error that names IV.A.2.f, for chunks and contiguous storage alike. (b) changes the acceptance of both items and existing rows of `hdf5_fill_f1231.rs`. Recommendation: (b), as an item of its own: a reader should not invent data that its source marks as unknown. A value never set stays zero in both; there the library reads zeros too.

## For the lead: roadmap entries

> Status: partial until `f1238-approved-row` is merged, then done.

The note is in `docs/roadmap/proposals/1491-F-1238.json`.

## Addendum 2: results on `f1238-approved-row` (2026-12-24)

| Row | Limit | Measured | Met |
|---|---|---|---|
| K3, second branch | all pass | `hdf5_core_f014` 11 of 11; C8 has 9 of 9 rows | yes |
| K4 | pass | format, clippy and `docs_site` pass; 608 patches apply on both branches; the proposal check passes | yes |

ADR 1345 is here as it stands on `approved-stack-1223`. Its proposal `1345-F-1238.json` is not; 1491-F-1238.json takes its place, and the other has to go when that branch is merged.

Size (agent), actual: done; 0; 0; 2; 111480 (the reading list; other reading was not counted)

Decision by the registered rule: **done** once this branch is merged.
