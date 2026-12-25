# ADR 1345: F-1238 registration: the HDF5 reader gives the fill value of unallocated contiguous storage

Status: **REGISTERED 2026-12-22, written before any code of F-1238 and before any run of its checks.** What was done before this text:
reading (below) and a copy of the specification's text into the scratch folder. Results go in addenda at the end; nothing above them is
changed after a run.

Written by Claude Opus 5.6 (`claude-opus-5-6`), a background agent of the lead. There is no brief file: it answers the lead's message of
2026-12-22, whose goal is "An unallocated contiguous data set reads as its fill value or zeros within the bound of ADR 1239, and
everything else reads as before." It follows `docs/process/agent-rules.md`, version 7. It extends the reader of
[ADR 1211](1211-f014-registration-read-only-hdf5-reader-core.md) with the function of
[ADR 1239](1239-f1231-registration-hdf5-fill-value-of-unallocated-chunks.md). Branch `f1238-hdf5-contiguous-fill`, base B = 744161af5,
scratch folder `E:/projects/cfd/w49i-work/f1238-hdf5-contiguous-fill-scratch` (S below).

Size (agent): partial; 0; 0; 1; 200000

## The item

F-1238 (todo), acceptance: "Every limit not stated here is registered in the ADR before the run. A contiguous data set whose address is undefined
reads as its fill value (IV.A.2.f, type 0x05, then 0x04, by the function of ADR 1239), or zeros where none is defined, within the
bound of ADR 1239, against arrays built from the specification; the row of hdf5_core_f014 C8 that asserts the refusal is replaced with
the maintainer's word on the existing test (rule 2)."

- **a1** the value is that of message 0x05, else 0x04, by `fill_value` of ADR 1239;
- **a2** zeros where none is defined;
- **a3** the bound of ADR 1239: more than 2^30 bytes is refused;
- **a4** the expected arrays are built from the specification, not by the reader;
- **a5** the row of C8 is replaced, with the maintainer's word;
- **a6** (rule 3, the lead's message) a file the reader accepts today gives the same bytes.

## What was read

The item in `docs/roadmap.json`; the rules; ADR 1239 in full. Code: `crates/rcfd-io/src/hdf5/mod.rs` lines 1-150, 540-760 and 920-1010,
`chunk.rs` lines 1-24 and 730-888, `write.rs` lines 160-185; `tests/hdf5_support/mod.rs` in full; `tests/hdf5_core_f014.rs` lines 880-1105;
`tests/hdf5_fill_f1231.rs` in full; `docs/interchange-formats.md` lines 75-115.

**Source (rule 4), read in this conversation.** *HDF5 File Format Specification Version 3.0*, The HDF Group, the text copy of ADR 1212
(`S/spec.txt`), sections IV.A.2.e and IV.A.2.f (lines 3897-4047) and IV.A.2.i (lines 4253-4422). No code of the HDF5 library. What IV.A.2.i gives:

- versions 1 and 2, "Data Address": "If the version for this message is greater than 1, the address may have the undefined address value, to indicate
  that storage has not yet been allocated for this array";
- versions 3 and 4, contiguous "Address": "The address may have the undefined address value, to indicate that storage has not yet been
  allocated for this array"; "Size": "This field contains the size allocated to store the raw data, in bytes."

**Readings**, beside F1 to F4 of ADR 1239, which hold here too:

- G1 In a version 1 layout message the specification gives the undefined address no meaning. It stays refused, as today.
- G2 The Size of unallocated storage is not compared with what the data set needs: nothing is allocated, so 0 is as right as the full size.
  For allocated storage the comparison stays.

## Design

Choices are taken on the maintainer's standing instruction of 2026-11-11.

**`hdf5/mod.rs`**, `layout_bytes`: the choice of the fill value message (0x05, else 0x04) is made once, for both storage classes. In the
contiguous case an undefined address is an error for version 1 (IV.A.2.i) and otherwise returns `chunk::unallocated`. The branches of allocated
contiguous, compact and chunked storage are not changed, so the message is not read for them (a6).

**`hdf5/chunk.rs`**: a new function `unallocated(file, n, elem, fill)`: more than `MAX_SPARSE` bytes is an error naming IV.A.2.f and ADR 1239, before the
message is read and before anything is allocated; then `fill_value`; then `n` zero bytes, each element overwritten by the value where there is one.
`assemble` and `fill_value` are not changed.

A CGNS file goes through the same reader, so an array in unallocated storage, refused until now, is read there as its fill value.

### Fixtures

Written by `tests/hdf5_support/mod.rs` (ADR 1211) without an edit of it: `Place::Unallocated` writes the undefined address, `Data::extra` takes the messages,
`Style::layouts` the layout version. The messages are written in the new test file byte by byte. The expected array is the value's bytes once per
element, or zeros. S88 means offsets and lengths of 8 bytes.

- **G0**: superblock 0, version 1 headers, layout version 2, S88: `a` i32 [5,7], 0x05 version 2 defined, -7; `b` f64 [6], the old message, 2.5; `c` i64
  big-endian [10], 0x05 version 1 defined, -2; `full` i16 [3] allocated, no message; `none` u16 [3,4], no message; `scalar` f64, rank 0,
  0x05 version 3, 0.125.
- **G2**: superblock 2, version 2 headers, layout versions 3 and 4 in turn, S88: `f3` f32 [3,4], 0x05 version 3, 1.5; `b4` u8 [5,4], 0xAB; `s3` strings of 3
  bytes [4], "abc"; `u4` u32 [10], 0x05 version 2 not defined; `size0` i32 [8], Size 0 in the layout message, value 9; `zero` i32 [0,3], value 5
  (no element).
- **G4**: superblock 2, offsets and lengths of 4 bytes: `h3` i16 [2,3], 0x05 version 3, -3; `d4` f64 big-endian [3], the old message, 1.25.
- **GM**: superblock 2, layout version 4, thirteen data sets i32 [8] with the thirteen forms of the message of ADR 1239's fixture FM.

## Checks

Tests in the new file `crates/rcfd-io/tests/hdf5_contiguous_fill_f1238.rs` unless stated. "Equal" is equality of every byte and of the shape.

| Id | Clause | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| C1 | a1, a2, a4 | `c1_layouts_2_to_4_and_both_address_sizes`: `read()` of the 14 data sets of G0, G2 and G4 | 14 of 14 equal | the acceptance; spec IV.A.2.e, f, i | 14 | 1 (exact) | code verification |
| C2 | a1, a2 | `c2_every_form_of_the_message`: `read()` of the 13 of GM | 13 of 13 equal | spec IV.A.2.e, IV.A.2.f; the acceptance | 13 | 1 (exact) | code verification |
| C3 | a3 | `c3_the_bound_is_inclusive`: u8 [2^30] with no message reads; length, and the first, middle and last byte | 2^30 bytes; 0, 0, 0 | ADR 1239 ("at most 2^30 bytes are filled") | as stated | 1 (exact) | code verification |
| R1 | a1, a3 | `r1_refusals_at_the_point_they_happen` (negative control): the file opens, the object is found, `read()` is an error with the named words: X1 value of 2 bytes for 4 (`IV.A.2.f`, `fill value of 2 bytes`); X2 old message of 8 bytes (`IV.A.2.e`, `fill value of 8 bytes`); X3 message version 4 (`IV.A.2.f`, `version 4`); X4 u8 [2^30 + 1] with a message of version 4 too (`IV.A.2.f`, `ADR 1239`, `unallocated`); X5 layout version 1 (`IV.A.2.i`, `version 1`); X6 an external files message (`IV.A.2.h`) | 6 of 6 | ADR 1239 F4 and design; readings G1; ADR 1211 C8 | 6 | 1 (exact) | code verification |
| A1 | a6 | `a1_allocated_storage_does_not_read_the_message` (negative control): allocated i32 [8] with a message of version 4 under layouts 1, 2, 3 and 4, and compact under 3, read as their stored bytes; allocated storage whose Size is too small is still refused (`holds fewer`) | 5 of 5 equal; 1 refused | rule 3; the lead's message | as stated | 1 (exact) | unchanged default output |
| N1 | a1 | `n1_truncation_and_corruption`: G0, G2 and GM: every prefix, and every prefix with its end-of-file address set to its length, opened and every data set read under `catch_unwind`; every byte inverted likewise | 0 panics; every plain prefix an error; every end-of-file prefix at least 8 bytes short an error; every inversion inside a checksummed block an error | ADR 1210 part A ("never a panic"); ADR 1239 N5 | 0; all | 1 (exact) | code verification |
| U1 | a6 | `git diff --stat B..H` names only `hdf5/mod.rs`, `hdf5/chunk.rs`, the new test file and its patch, this ADR, the proposal, `docs/interchange-formats.md` | 0 other files | rule 3 | 0 | 1 (exact) | unchanged default output |
| U2 | a5, a6 | existing tests, unedited: `hdf5_chunked_f014`, `hdf5_dense_f014`, `hdf5_fill_f1231`, `cgns_reader_f014`, `cgns_export_f103`, `--lib` of `rcfd-io`; `hdf5_core_f014` | all pass; in `hdf5_core_f014` only C8 fails, and there only the row "unallocated contiguous storage" | the acceptance; rule 3 | as stated | 1 (exact) | unchanged default output |
| L1 | rule 7 | `rustfmt --check` of the tracked files of `rcfd-io`; clippy of `rcfd-io` with `--all-targets -- -D warnings`; `docs_site`; `git apply --check` of every tracked `*.mutation.patch`; `roadmap_proposals.py check`; `process_report.py --check` | exit 0 each, `docs/adr/index.md` apart | rule 7 | 0 | 1 (exact) | code verification |

The independence is limited as in ADR 1239: builder and reader follow the same specification, and no file written by the HDF5 library is
read. `baseline_hashes` is not run: no solver file is touched.

## Mutations (rule 16)

Each on a scratch copy with a target folder of its own, once, against the test named.

| Id | Mutation | Test expected to fail |
|---|---|---|
| M1 | `unallocated` does not write the value (zeros always) | `c1_layouts_2_to_4_and_both_address_sizes` |
| M2 | the old message looked for first | `c2_every_form_of_the_message` |
| M3 | the bound removed from `unallocated` | `r1_refusals_at_the_point_they_happen` (X4 gives the error of the message instead) |
| M4 | the bound exclusive (`>=`) | `c3_the_bound_is_inclusive` |
| M5 | version 1 accepted | `r1_refusals_at_the_point_they_happen` |
| M6 | the Size compared for unallocated storage too | `c1_layouts_2_to_4_and_both_address_sizes` (`size0`) |
| M7 | the message parsed for allocated contiguous storage too | `a1_allocated_storage_does_not_read_the_message` |

M1 is committed as `crates/rcfd-io/tests/hdf5_contiguous_fill_f1238.mutation.patch`.

## Decision rule

**Done** if every row holds with no amendment, M1 to M7 are caught by the tests named, and the maintainer has given the word on the row of C8 and it
is replaced. **Partial** if only that word is missing, or a row is missed. **Todo** if the run cannot be made. A library fault found by the
run is a miss.

The run waits for the lead's word: the machine is full. Until then nothing of this item is compiled.

## Not covered

An undefined address in a version 1 layout message (G1); more than 2^30 bytes; data in external files; the value of a datatype the reader
refuses; a file written by the HDF5 library; writing. No case key and no Studio inventory row.

## Open questions for the maintainer

1. **`c8_unsupported_features_are_errors_naming_the_section`** in `crates/rcfd-io/tests/hdf5_core_f014.rs`, lines 1086 to 1090, holds the row
   "unallocated contiguous storage", which asserts the refusal this item removes.
   - (a) Remove the five lines. The count is `cases.len()`, so nothing else of the test changes; the same form of data set is read in C1. **Recommended**,
     as the maintainer approved for ADR 1212's row R3 (the answer of 2026-12-22, third list, 2).
   - (b) Keep the row with layout version 1, which stays refused. The support file writes that version only for an old-style file, so the row would need another
     call and other words.

## Amendment 1 (2026-12-22, before any build or run)

**A datatype of size 0.** The lead asked whether `chunks_exact_mut(elem)` in `chunk::unallocated`, which panics for `elem` = 0, can be reached with a
damaged file. It cannot, for two reasons that do not depend on each other:

- `Datatype::parse` runs before the layout is read and refuses size 0 in every class it decodes: a fixed-point or floating-point number whose
  size is not 1, 2, 4 or 8 ("a number of 0 bytes"), a string of size 0 ("size 0"). Every other class is refused by name.
- `fill_value` gives a value only where its Size is not 0 and equals `elem`. So with `elem` = 0 there is never a value, and the line is not run.

The same holds for the same line in `assemble` (ADR 1239). No library code changes. The inversions of N1 turn a size byte into its
complement and never into 0, so the case gets a row of its own:

| Id | Clause | Check (test) | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|
| Z1 | a1 | `z1_a_datatype_of_size_0_is_refused` (negative control): unallocated data sets [8] with a fixed-point, a floating-point and a string datatype of size 0, each with a defined value of 0 and of 4 bytes, read under `catch_unwind` | 6 of 6 an error naming `IV.A.2.d`; 0 panics | the lead's message of 2026-12-22; ADR 1210 part A ("never a panic") | 6; 0 | 1 (exact) | code verification |

The decision rule takes Z1 as one of its rows.

## Addendum 1: results (2026-12-22)

One registered run, release profile, on 631e1436c, with `CARGO_BUILD_JOBS=2` and 2 test threads. Logs are in S (`run1.log`). No limit, test or
source file changed after it.

| Row | Limit | Measured | Result |
|---|---|---|---|
| C1 | 14 of 14 equal | 14 | met |
| C2 | 13 of 13 equal | 13 | met |
| C3 | 2^30 bytes; 0, 0, 0 | 1073741824; 0, 0, 0 | met |
| R1 | 6 of 6 | 6 | met |
| A1 | 5 of 5 equal; 1 refused | 5; 1 | met |
| Z1 | 6 of 6; 0 panics | 6; 0 | met |
| N1 | 0 panics; all errors | 3976 prefixes twice and 3976 inversions: 0 panics; 0 and 0 prefixes read; 2102 inversions in checksummed blocks, 0 not an error | met |
| U1 | 0 other files | 6 files, all in the list; the proposal is the seventh | met |
| U2 | all pass; in `hdf5_core_f014` only C8 fails, at one row | `--lib` 40, `hdf5_chunked_f014` 8, `hdf5_dense_f014` 8, `hdf5_fill_f1231` 6, `cgns_reader_f014` 9, `cgns_export_f103` 6 passed; `hdf5_core_f014` 10 passed, C8 failed with 9 of 10, the one row "unallocated contiguous storage: no error" | met |
| L1 | exit 0 each, `docs/adr/index.md` apart | rustfmt 0; clippy 0; `docs_site` 2 passed; every patch applies; `process_report.py --check` names two things more | **missed** |

**L1.** `process_report.py --check` says "registration cites no brief file": there is none for this item, as the head of this ADR says. A brief is the
lead's to write. It also says that `docs/reference-data.md` is not current; no file of this branch is one of its sources, and it is generated on
main by the lead.

**Mutations: 7 of 7 caught by the tests named.** M1 also failed C2; M6 also failed C3, R1 and N1. M3 needed a second start: in the first the process
ended before R1 had printed, because without the bound a damaged size in N1 asks for 119789322380 bytes and the allocation aborts. Started
alone, R1 fails at X4 as registered. So the bound is what keeps a damaged file from ending the program.

**Option (a) of question 1, on a scratch copy**: without lines 1086 to 1090 `hdf5_core_f014` passes 11 of 11, C8 with 9 of 9, and `rustfmt --check`
is clean. The file on the branch is not edited.

Clauses: a1 to a4 and a6 are met. a5 waits for the maintainer.

**Decision** by the registered rule: **partial**. Two things are open: the maintainer's word on the row of C8, with its removal, and the missed
row L1, which needs a brief file, an amendment that cites it and the command once more. No numerical or reading row is open. With both
settled, done is proposed.

Size (actual): partial; 0; 0; 1; about 200000

## For the lead: roadmap entries

The proposal is `docs/roadmap/proposals/1345-F-1238.json`.

> F-1238: partial.

> ADR 1345, 2026-12-22, partial: a contiguous HDF5 data set with an undefined address reads as its fill value (0x05, then 0x04) or zeros, up to 2^30 bytes: 14 data sets over layout versions 2 to 4 and 13 forms of the message equal the arrays built from the specification, 6 refusals, no panic on 3976 truncations and 3976 corruptions; allocated, compact and chunked data read as before. An undefined address in a version 1 layout message stays refused (IV.A.2.i).

> gap: The row "unallocated contiguous storage" of C8 in hdf5_core_f014.rs (lines 1086 to 1090) still asserts the old refusal; its removal needs the maintainer's word (ADR 1345 question 1). The registration cites no brief file, which process_report.py asks for.

## Amendment 2 (2026-12-22, after the registered run)

**The brief.** The lead's messages were the brief of this item. On the lead's order they are now filed word for word in
[docs/adr/briefs/f1238-hdf5-contiguous-fill.md](briefs/f1238-hdf5-contiguous-fill.md), after the registration, the code and the registered run.
This corrects the sentence "There is no brief file" at the head. The brief is one more file of this branch, outside the list of U1; it is a
document, and U1's result above is that of the run.

**L1.** The result of addendum 1 stays as it is: missed. The lead decided on 2026-12-22: `docs/adr/index.md` and `docs/reference-data.md` are
stale on the base, the lead regenerates both at the merge and runs `process_report.py --check` there, and L1 is judged on that result.
The text that `docs/reference-data.md` lacks is the F-028 section of ADR 1331.

No limit, test or source file changes. The decision stays **partial**. Done needs the maintainer's word on question 1 with the row of C8 replaced,
and L1 passing at the merge. The gap of the proposal now reads:

> gap: The row "unallocated contiguous storage" of C8 in hdf5_core_f014.rs (lines 1086 to 1090) still asserts the old refusal; its removal needs the maintainer's word (ADR 1345 question 1). Row L1 is judged on process_report.py --check at the merge.

## Note (2026-12-23): the approved edit is in

Approved by the maintainer's answer of 2026-12-23, item 14, and applied in a0d870a7b: the row "unallocated contiguous storage" is out of C8 in `hdf5_core_f014.rs` (11 passed). L1 is judged at the merge, as the lead decided: `process_report.py --check` has 0 failures on the merged branch. With the edit on the branch the decision rule gives **done**.
