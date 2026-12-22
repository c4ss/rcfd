# ADR 1239: F-1231 registration: the HDF5 reader gives the fill value of an unallocated chunk

Status: **REGISTERED 2026-12-18, written before any code of F-1231 and before any run of its checks.** What was done
before this text: reading (below) and the copy of the specification's text into the scratch folder. No library or test
code of this item is written and no check was run. Results go in addenda at the end; nothing above them is changed
after a run.

Written by Claude Fable 5.2 (`claude-fable-5-2`), a background agent started by the lead. It answers the brief
`docs/adr/briefs/f1231-hdf5-fill-value.md` ([the brief](briefs/f1231-hdf5-fill-value.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 7. It extends the reader registered in
[ADR 1212](1212-f014-registration-hdf5-chunked-storage-and-filters.md) (its clause b10, blocked there, and its
question 1, option (a)). Branch `f1231-hdf5-fill-value`, base B = ff2b59210 (the brief's commit). Scratch folder
`E:/projects/cfd/w49i-work/f1231-hdf5-fill-value-scratch` (S below).

Size (agent): done; 0; 0; 2; 150000

## The item

F-1231 (todo), acceptance: "Every limit not stated here is registered in the ADR before the run. ChunkedLayout carries
the fill value message (IV.A.2.f, type 0x05, then 0x04), and a chunked data set with unallocated chunks under each index
of ADR 1212 reads with the stored fill value there, or zeros where no fill value is defined, against arrays built from
the specification; the refusal R3 of ADR 1212 is replaced by these rows with the maintainer's word on the existing test
(rule 2)."

Its clauses:

- **a1** `ChunkedLayout` carries the fill value message, type 0x05, then 0x04;
- **a2** unallocated chunks read as the stored fill value under each index of ADR 1212: the version 1 B-tree (layout
  versions 1, 2 and 3), the single chunk, implicit, fixed array, extensible array and version 2 B-tree indexes (layout
  version 4);
- **a3** zeros where no fill value is defined;
- **a4** the expected arrays are built from the specification, not by the reader;
- **a5** the refusal R3 of ADR 1212 (a row of `b6_refusals_at_the_point_they_happen`) is replaced by these rows, with
  the maintainer's word on that existing test;
- **a6** (rule 3) nothing that has no unallocated chunk changes.

## What was read

`AGENTS.md`, the rules (version 7) and the brief, each in full, before any other work; ADR 1212 in full, with both
addenda; the item in `docs/roadmap.json`. Code: `crates/rcfd-io/src/hdf5/chunk.rs` lines 1-345, 370-520 and 730-823
(`read`, `parse_layout`, the indexes and where each gives no chunk for an undefined address, `assemble`, `copy`);
`hdf5/mod.rs` lines 26-150 (`err`, the cursor) and 560-705 (`layout_bytes`, `find`, `ChunkedLayout`);
`crates/rcfd-io/tests/hdf5_chunked_f014.rs` in full; `tests/hdf5_support/chunked.rs` in full (the builder);
`tests/hdf5_support/mod.rs` lines 15-40 and 405-465 (message kinds, `msg`, the padding of version 1 header messages to
8 bytes); `hdf5_chunked_f014.mutation.patch`; `docs/roadmap/proposals/1212-F-014.json`; `docs/interchange-formats.md`
lines 75-115; `scripts/process_report.py` lines 455-595.

**Source (rule 4), read in this conversation.** *HDF5 File Format Specification Version 3.0*, The HDF Group,
`https://support.hdfgroup.org/documentation/hdf5/latest/_f_m_t3.html` ("Last Updated on 2026-12-15"), the text copy
ADR 1212 made of it (`S/spec.txt`, copied from that ADR's scratch folder), sections IV.A.2.e ("Data Storage - Fill Value
(Old) Message", type 0x0004, lines 3899-3931 of the copy) and IV.A.2.f ("The Data Storage - Fill Value Message", type
0x0005, lines 3933-4047), in full. No library source, no vendor documentation. What they give:

- IV.A.2.e: "Size (4 bytes)", then "Fill Value (optional, variable size)"; "The fill value is interpreted with the same
  datatype as the dataset. If no fill value message is present then a fill value of all zero bytes is assumed."
- IV.A.2.f, versions 1 and 2: four bytes "Version", "Space Allocation Time", "Fill Value Write Time", "Fill Value
  Defined"; then "Size (optional)" of 4 bytes and "Fill Value (optional, variable size)". Version 2: "the Size and Fill
  Value fields are only present if the Fill Value Defined field is set to 1". "If this value is 0, the fill value is
  undefined. If this value is 1, a fill value is defined".
- IV.A.2.f, version 3: "Version", "Flags", then "Size (optional)" and the value; flags bits 0-1 the space allocation
  time, 2-3 the fill value write time, bit 4 "Fill Value Undefined", bit 5 "Fill Value Defined", "Bits 4 and 5 cannot
  both be set"; Size and the value are absent when the defined flag is 0.
- Both: the message "stores a single data value which is returned to the application when an uninitialized data element
  is read from a dataset".

**Readings where the specification leaves a case open** (each stated so that a file written by the HDF5 library can
confirm or refute it):

- F1 A version 1 message always holds Size; its value is used when "Fill Value Defined" is 1 and Size is not 0. A Size
  of 0 in any version, and in the old message, means no value is stored: zeros.
- F2 "Undefined" (the defined field 0, flag bit 4, or neither bit 4 nor 5 in version 3) reads as zeros: the acceptance's
  "zeros where no fill value is defined", and IV.A.2.e's "a fill value of all zero bytes is assumed" for the absent
  message.
- F3 When a header holds both messages, 0x05 governs, whatever it says (the acceptance: "type 0x05, then 0x04";
  IV.A.2.e: the old message "is deprecated in favor of the new"). The old message is read only when there is no 0x05.
- F4 "Size" must equal the data set's element size (the value "is interpreted with the same datatype as the dataset");
  another size is an error. The value's bytes are copied as stored, as chunk bytes are.

## Design

Taken on the maintainer's standing instruction of 2026-11-11 (take the recommendation) where a choice is made below.

**`hdf5/mod.rs`** (two places): `ChunkedLayout` gains the field `fill: Option<(u16, &[u8])>`, the message type and its
data; where the struct is built, `find(msgs, 0x05)` or else `find(msgs, 0x04)` (a1, F3). Nothing else of `mod.rs`
changes; unallocated contiguous storage stays refused there (not in the acceptance; a row of `hdf5_core_f014` C8
asserts that refusal).

**`hdf5/chunk.rs`**: `assemble` no longer refuses a chunk of the extent that no index entry gave. When at least one is
missing:

1. the output size is checked against a bound, `MAX_SPARSE` = 2^30 bytes: a larger data set with unallocated chunks is
   an error naming IV.A.2.f and ADR 1239. Reason: every other path of the reader allocates no more than the file holds
   (ADR 1212, step 3: "the allocation is bounded by bytes the file really yields"); a sparse data set has no such bound,
   and a corrupted shape with no chunk would otherwise ask for memory the machine does not have, which is an abort or a
   capacity panic, not an error (ADR 1210 part A: "never a panic"). 2^30 bytes is taken as larger than any sparse array
   of a mesh file this reader is for and small enough to allocate anywhere the suite runs; a data set with every chunk
   allocated is not bounded by it;
2. the fill value message is parsed (a new function `fill_value`, readings F1 to F4): the old message is Size and the
   value; versions 1 and 2 of 0x05 skip the two time bytes and read "Fill Value Defined" (0 or 1, another value an
   error); version 3 reads the flags (bits 4 and 5 both set an error); another version is an error; then Size and the
   value where the version has them; a Size neither 0 nor the element size is an error. Every read goes through part
   A's cursor, so a message that ends early is its bounds error. Errors name IV.A.2.f, or IV.A.2.e for the old message;
3. the output, zeros as before, is first filled with the value in every element when there is one; the allocated chunks
   are then copied over it as before, clipped to the extent.

The message is parsed only when a chunk is missing, so a data set with every chunk allocated reads exactly as before
whatever its fill value message holds (a6). The filters do not touch the fill value. `chunk::read` keeps its signature.

**The builder** (`tests/hdf5_support/chunked.rs`, ADR 1212's): `Set` gains one field, `extra: Vec<(u16, Vec<u8>)>`,
header messages (type, data) appended to the data set's header after the layout and the filter pipeline; `Set::new`
sets it empty, so every existing fixture has the bytes it had (row U1). The fill value messages themselves are written
by the new test file from IV.A.2.e and IV.A.2.f, byte by byte. This is an edit of a test support file of another
registration: it is its own commit and question 2 lists it.

**The expected arrays** (a4) are made by the test: the whole array from its formula, then every element whose chunk,
by the chunk index of VII.B computed in the test from the element's coordinates, is one of the chunks left out,
replaced by the fill value's bytes or by zeros. The reader takes no part in them.

### Fixtures

Value bytes are written with the data set's byte order. "skip" lists the chunk indexes (VII.B) not written.

**F0**: superblock 0, version 1 headers, the version 1 B-tree: `v1a` layout 3, i32, [5,7], chunks [2,3] (9 chunks), 4
per leaf, skip [1,4,8] (the last an edge chunk in both dimensions; two leaves under a level-1 root remain), message 0x05
version 2 defined, value -7; `v1b` layout 1, f64, [6], chunks [4], skip [0], the old message alone, value 2.5; `v1c`
layout 2, i64 big-endian, [10], chunks [4], pipeline version 1 [shuffle, deflate, Fletcher-32], skip [1], 0x05 version 1
defined, value -2; `v1none` layout 3, u16, [3,4], one chunk, skip [0] (the B-tree address undefined), no message;
`r3` layout 3, i32, [12], chunks [4], skip [1], no message (the data set of ADR 1212's refusal R3, in a superblock 0
file here).

**F2**: superblock 2, version 2 headers, layout version 4; 0x05 version 3 defined unless stated: `single` f32 [3,4],
skip [0], value 1.5; `single_z` i32 [8], flag bit 1, pipeline version 2 [deflate], skip [0], value 77; `implicit` u8
[5,4], chunks [2,4], the address undefined, value 0xAB; `fixed` i16 [5,3,7], chunks [2,2,4] (12 chunks), skip [0,5,11],
0x05 version 2 defined, value -3; `fixed_z` f64 [9], chunks [4], client 1, width 4, pipeline [shuffle, deflate,
Fletcher-32], skip [2] (the edge chunk), value 0.125; `fixed_undef` u32 [10], chunks [4], the header address undefined,
value 0xDEADBEEF; `earray` i32 [3,4], chunks [1,4], 4 index block elements, skip [1], value 9; `earray_undef` u8 [2,10],
chunks [1,10], the header address undefined, no message; `bt2` u32 [6,6], chunks [2,2], type 10, node size 64, skip
[0,4,8], value 0x01020304; `bt2_z` i16 [4,6], chunks [2,2], type 11, width 4, node size 512, pipeline [deflate,
Fletcher-32], skip [3], value -1; `bt2_undef` u32 [6,6], chunks [2,2], the header address undefined, 0x05 version 2 not
defined.

**FM**: superblock 2, thirteen data sets, each i32 [8], chunks [4], unpaged fixed array, skip [1], V the bytes of
0x11223344 and W of 0x55667788: `m_none` no message (zeros); `m_v1` version 1, defined, Size 4, V (V); `m_v1_size0`
version 1, defined, Size 0 (zeros); `m_v1_undef` version 1, not defined, Size 4, V (zeros, F1); `m_v2` version 2,
defined, V (V); `m_v2_undef` version 2, not defined, no Size (zeros); `m_v3` version 3, flags 0x22, V (V); `m_v3_undef`
version 3, flags 0x12 (zeros); `m_v3_default` version 3, flags 0x02 (zeros); `m_old` 0x04, Size 4, V (V); `m_old_size0`
0x04, Size 0 (zeros); `m_both` the old message with W, then 0x05 version 3 with V (V, F3); `m_both_undef` the old
message with W, then 0x05 version 2 not defined (zeros, F3).

**X1 to X8**: one data set each, superblock 2, i32 [8], chunks [4], unpaged fixed array, skip [1] unless stated.

## Checks

Tests in the new file `crates/rcfd-io/tests/hdf5_fill_f1231.rs` unless stated. Each prints its numbers and `met` or
`MISSED` before its one assertion. "Exact" is equality of every byte.

| Id | Clause | Check (test) | Fixture | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|---|
| F1 | a2, a3, a4, a5 | `f1_version_1_btree_layouts_1_to_3`: `read()` of `v1a`, `v1b`, `v1c`, `v1none`, `r3` against the expected arrays; the B-tree of `v1a` has a level-1 node | F0 | bytes equal, 5 of 5; a level 1 found | the acceptance of F-1231; spec IV.A.2.e, IV.A.2.f, VII.B | equal | 1 (exact) | code verification |
| F2 | a2, a3, a4 | `f2_layout_version_4_every_index`: `read()` of the eleven data sets against the expected arrays | F2 | bytes equal, 11 of 11 | the acceptance of F-1231; spec IV.A.2.f, VII.A to VII.E | equal | 1 (exact) | code verification |
| F3 | a1, a3 | `f3_every_form_of_the_fill_value_message`: `read()` of the thirteen data sets against the expected arrays | FM | bytes equal, 13 of 13 | spec IV.A.2.e, IV.A.2.f (the three layouts and the flags); the acceptance ("0x05, then 0x04") | equal | 1 (exact) | code verification |
| F4 | a2 | `f4_refusals_at_the_point_they_happen`: the file opens, the object is found and `read()` is an `Err` holding the named words: X1 0x05 version 3 defined with Size 2 (`IV.A.2.f`, `fill value of 2 bytes`); X2 the old message with Size 8 (`IV.A.2.e`, `fill value of 8 bytes`); X3 0x05 version 0 (`IV.A.2.f`, `version 0`); X4 0x05 version 4 (`version 4`); X5 version 3 with flags 0x30 (`IV.A.2.f`, `both`); X6 version 2 with the defined field 2 (`IV.A.2.f`, `Fill Value Defined 2`); X7 version 3 defined, Size 4 and two bytes of value (`IV.A.2.f`, `runs past its end`); X8 u8 [2^30 + 1], chunks [2^20], layout 3 with the B-tree address undefined (`IV.A.2.f`, `ADR 1239`, `unallocated`) | X1 to X8 | 8 of 8 | spec IV.A.2.f ("Bits 4 and 5 cannot both be set", the versions and values listed); ADR 1210 part A ("an error that names the feature and the specification section"); the design's bound | 8 | 1 (exact) | code verification |
| F5 | a6 | `f5_the_message_is_not_read_when_every_chunk_is_allocated`: a data set as X4 (0x05 version 4) with no chunk left out reads equal to its whole array | one file | bytes equal, 1 of 1 | rule 3 | equal | 1 (exact) | unchanged default output |
| N5 | a2 | `n5_truncation_and_corruption`: as N3 and N4 of ADR 1212 on F0, F2 and FM: every prefix, and every prefix with its end-of-file address set to its length, opened and every data set read under `catch_unwind`; every byte inverted likewise | F0, F2, FM | 0 panics in all three sweeps; every plain prefix an `Err`; every end-of-file prefix shorter than the end of the last chunk an `Err`; every inversion inside a checksummed block or a chunk checked by Fletcher-32 an `Err` | ADR 1210 part A ("bounds-checked", "never a panic"); ADR 1212 rows N3 and N4 | 0 panics; all `Err` | 1 (exact) | code verification |
| U1 | a6 | (a) `git diff --stat B..H` names only: `hdf5/mod.rs`, `hdf5/chunk.rs`, `tests/hdf5_support/chunked.rs`, `tests/hdf5_fill_f1231.rs` and its `.mutation.patch`, `tests/hdf5_chunked_f014.rs` (the commit of a5 alone), this ADR, the proposal file, `docs/interchange-formats.md`; (b) the bytes of ADR 1212's fixtures K0 and K2, written by the builder at B and at H by a scratch test and compared with `cmp` | B, H | 0 files outside the list; K0 and K2 identical | rule 3; rule 2 | 0; identical | 1 (exact) | unchanged default output |
| U2 | a5, a6 | `cargo test -p rcfd-io --release --test hdf5_chunked_f014` at the reader's commit, before the commit of a5: seven tests pass and `b6` gives 9 of 10, the one R3 ("read without an error"); at H, after that commit: 8 of 8 | reader commit, H | 7 pass and b6 at 9 of 10 with R3; then 8 of 8 | the acceptance of F-1231 ("the refusal R3 ... is replaced"); rule 3 | as stated | 1 (exact) | unchanged default output |
| L1 | rule 7 | `rustfmt --check` on every tracked `.rs` file of `rcfd-io` (the brief); `cargo clippy -p rcfd-io --all-targets -- -D warnings`; `cargo test -p rcfd-io --release --lib`; `--test hdf5_fill_f1231`; `--test hdf5_core_f014`; `--test hdf5_dense_f014`; `--test cgns_reader_f014`; `--test cgns_export_f103`; `cargo test -p rcfd-cli --release --test docs_site`; `git apply --check` of every tracked `*.mutation.patch` (two known stale, the brief); `python scripts/process_report.py --check`; `python scripts/roadmap_proposals.py check` | local, H | exit status 0 each (the two stale patches apart) | rule 7; the brief | 0 | 1 (exact) | code verification |
| G1 | all | The registered run: one full gate on GitHub, `gate/f1231-hdf5-fill-value`, windows-latest, shards 4, on H | run | every test of `hdf5_fill_f1231` and of `hdf5_chunked_f014` ok in `times.tsv`; the failed set empty (main's last gate, run 50249096049 at 5c7f29c25, was green) | the brief | all ok; empty | 1 (exact) | code verification |

A failed test of G1 is this work's miss until shown otherwise, with its log lines. `baseline_hashes` is not run: no
shared solver file is touched (rules 3 and 7).

The independence of these checks is limited as ADR 1212's is: the fixtures are written by a builder from the same
specification as the reader, so a shared misreading (F1 to F4) passes them. No file written by the HDF5 library is read.

## Negative controls and mutations (rule 16)

F4, F5 and N5 are the negative controls. Each mutation is made on a scratch copy of H in S and run once against the
test named:

| Id | Mutation (in `hdf5/chunk.rs` unless stated) | Test expected to fail |
|---|---|---|
| M1 | the value is not written into the output (zeros always) | `f2_layout_version_4_every_index` |
| M2 | in `hdf5/mod.rs`, the old message looked for first | `f3_every_form_of_the_fill_value_message` |
| M3 | version 2: Size read whatever "Fill Value Defined" says | `f3_every_form_of_the_fill_value_message` |
| M4 | version 3: bit 4 taken as defined too (mask 0x30, the both-set test removed) | `f3_every_form_of_the_fill_value_message` |
| M5 | version 1: the value used whatever "Fill Value Defined" says | `f3_every_form_of_the_fill_value_message` |
| M6 | the Size test against the element size removed | `f4_refusals_at_the_point_they_happen` |
| M7 | the bound `MAX_SPARSE` removed | `f4_refusals_at_the_point_they_happen` |
| M8 | the message parsed before the chunks are counted (always) | `f5_the_message_is_not_read_when_every_chunk_is_allocated` |

M1 is committed as `crates/rcfd-io/tests/hdf5_fill_f1231.mutation.patch`, its first line
`# expect-fail: cargo test -p rcfd-io --release --target-dir target/mutation --test hdf5_fill_f1231 -- f2_layout_version_4_every_index`.

## Commits

In this order, so that each kind can be judged alone: this registration; the reader (`mod.rs`, `chunk.rs`); the
builder's field (question 2); the new test file and its mutation patch; the replacement of R3's row in
`hdf5_chunked_f014.rs` (question 1), alone; the results addendum, the proposal file and the docs page. Between the
reader's commit and the commit of a5, `b6` of `hdf5_chunked_f014` fails at R3 by design (row U2).

## Decision rule

Done if every row F1 to F5, N5, U1, U2, L1 and G1 holds with no amendment, every mutation M1 to M8 is caught by the test
named, and the maintainer has given the word on the commit of a5; partial otherwise. The maintainer's word is not this
agent's to give: the addendum proposes done on the condition of that word and says so.

## Not covered

Unallocated contiguous storage (refused in `mod.rs`, checked by `hdf5_core_f014` C8; not in the acceptance); a sparse
data set above 2^30 bytes (refused, the design's bound); a fill value for a datatype the reader refuses anyway; an
extensible array's undefined index block address with a defined header (read as no chunk since ADR 1212; no fixture
here, the builder does not write one); the narrowed cases of ADR 1212 (paged fixed arrays, extensible arrays with data
blocks) stay refused; a file written by the HDF5 library; writing. No case key and no Studio inventory row.

## Open questions for the maintainer

1. **The existing test `b6_refusals_at_the_point_they_happen`** (`hdf5_chunked_f014.rs`, ADR 1212) holds the row R3,
   which asserts the refusal this item removes. (a) remove the row, its count 10 becoming 9 (as ADR 1217 did for C8),
   the same data set being read in row F1 here (`r3`); (b) keep the row and make it expect a read of zeros inside a test
   of refusals. Recommended: (a); it is the last commit of code on the branch, alone, and waits for this word.
2. **The builder `tests/hdf5_support/chunked.rs`** (ADR 1212's support file, not a test) gains the field `extra` in its
   own commit; row U1 shows the existing fixtures keep their bytes. (a) accept it as an additive edit of a support file;
   (b) have the new tests carry a second builder instead. Recommended: (a).

## Addendum 1 (2026-12-18): results, before the registered run

Nothing above is changed. Commits, in the registered order: c487e964f the reader (`hdf5/mod.rs`, `hdf5/chunk.rs`);
c96391e10 the builder's field `extra` (question 2); ccf696ec7 the new test file; 67eb3fc70 the committed mutation M1;
58043cdaf the removal of row R3 from `hdf5_chunked_f014.rs`, alone (question 1); then the docs page, the proposal file
and this addendum. H for the code is 58043cdaf. No limit, fixture or test was changed after a run. Logs are in S
(`U2-reader-commit.log`, `L1-58043cdaf.log`, `mutations.log`, `dump-{B,H}-k{0,2}.bin`).

Deviations: the new test file was run once before its commit, without its printed lines (6 of 6 passed); `rustfmt`
then re-broke one `println!` of it, and the numbers below are from the run at 58043cdaf. The mutations and the dump of
row U1 ran on a scratch copy of ccf696ec7, whose reader, builder and new test file are those of 58043cdaf.

| Row | Limit | Measured | Result |
|---|---|---|---|
| F1 | 5 of 5 equal; a level-1 node in the B-tree of `v1a` | 5 of 5; levels [0, 0, 1] | met |
| F2 | 11 of 11 equal | 11 of 11 | met |
| F3 | 13 of 13 equal | 13 of 13 | met |
| F4 | 8 of 8 refused at read with the named words | 8 of 8 | met |
| F5 | 1 of 1 equal | 1 of 1 | met |
| N5 | 0 panics; every plain prefix and every end-of-file prefix shorter than the chunks' end an error; every inversion in a checksummed block or Fletcher-32 chunk an error | F0 2832, F2 3048 and FM 2648 bytes; 8528 prefixes twice and 8528 inversions, 0 panics, 0 and 0 reads without an error; 4839 such inversions, 0 not an error | met |
| U1 | (a) 0 files outside the list; (b) K0 and K2 identical at B and H | (a) 9 files, all in the list: `hdf5/chunk.rs`, `hdf5/mod.rs`, `hdf5_support/chunked.rs`, `hdf5_fill_f1231.rs`, its `.mutation.patch`, `hdf5_chunked_f014.rs`, this ADR, the proposal file, `docs/interchange-formats.md`; (b) K0 3112 bytes and K2 3680 bytes, `cmp` finds no difference | met |
| U2 | at the reader's commit 7 tests pass and `b6` gives 9 of 10 with R3; at H 8 of 8 | at c487e964f: 7 passed, `b6` 9 of 10, "R3 an unallocated chunk: read without an error"; at 58043cdaf: 8 passed, `b6` 9 of 9 | met |
| L1 | exit 0 each, the two stale patches apart | `rustfmt --check` of the 76 tracked `.rs` files of `rcfd-io` 0; clippy 0; `--lib` 40 passed; `hdf5_fill_f1231` 6 passed; `hdf5_chunked_f014` 8; `hdf5_core_f014` 11; `hdf5_dense_f014` 8 (1 ignored); `cgns_reader_f014` 9; `cgns_export_f103` 6; `docs_site` 2 passed; 342 patches, the two known stale ones the only ones that do not apply; `roadmap_proposals.py check` 0; `process_report.py --check` 1 failure, "generated file is not current: docs/adr/index.md", left to the lead (rules 7 and 9) | met, with that one generated file named |
| G1 | the registered run | not yet run; Addendum 2 | pending |

Mutations, each run once against the test named:

| Id | Caught by | How it failed |
|---|---|---|
| M1 | `f2_layout_version_4_every_index` | 2 of 11 equal (the two that read zeros) |
| M2 | `f3_every_form_of_the_fill_value_message` | 11 of 13 (`m_both`, `m_both_undef`) |
| M3 | `f3_every_form_of_the_fill_value_message` | 11 of 13 (the two version 2 messages not defined: a read past the message) |
| M4 | `f3_every_form_of_the_fill_value_message` | 12 of 13 (`m_v3_undef`) |
| M5 | `f3_every_form_of_the_fill_value_message` | 12 of 13 (`m_v1_undef`) |
| M6 | `f4_refusals_at_the_point_they_happen` | a panic in `chunk.rs` where the value is copied (lengths differ) |
| M7 | `f4_refusals_at_the_point_they_happen` | 7 of 8, X8 read without an error |
| M8 | `f5_the_message_is_not_read_when_every_chunk_is_allocated` | 0 of 1 |

8 of 8 caught.

Clauses: a1 met (the field, rows F3 and M2); a2 and a3 met by F1 to F3 under every index of ADR 1212; a4 met (the
expected arrays are made in the test file); a6 met by F5, U1 and U2; a5: the row is replaced (F1's `r3`, the commit
58043cdaf), and the maintainer's word on that commit is still to be given. Not run: G1 (Addendum 2); `baseline_hashes`
(no shared solver file touched). No golden, hash table or existing test other than the row of a5 is edited.

Actual size: done on the maintainer's word; 0; 0; 2; 190000

Verdict so far by the decision rule: every local row is met and every mutation caught; **done** once G1 holds and the
maintainer has given the word on 58043cdaf, partial until then. Questions 1 and 2 stand as stated, with the same
recommendations. One design choice was taken under rule 6 and is the maintainer's to change: the bound of 2^30 bytes on
a data set with unallocated chunks.

For the lead: roadmap entries (also `docs/roadmap/proposals/1239-F-1231.json`, checked with
`python scripts/roadmap_proposals.py check docs/roadmap/proposals/1239-F-1231.json`). F-014's gap still says that
unallocated chunks are refused; that sentence is no longer true once this is on main.

> F-1231 done, on the maintainer's word for the removal of row R3 from hdf5_chunked_f014. Note: "ADR 1239, 2026-12-18, done on the maintainer's word for the removal of row R3 from hdf5_chunked_f014: ChunkedLayout carries the fill value message (0x05, then 0x04) and an unallocated chunk reads as the fill value, or zeros where none is defined, under the version 1 B-tree, single chunk, implicit, fixed array, extensible array and version 2 B-tree indexes: 29 byte-built data sets read back exactly against arrays made in the test (16 under the indexes, 13 forms of the message), 8 refusals at read, no panic on 8528 truncations and 8528 corruptions; a data set with unallocated chunks above 2^30 bytes is refused; a data set with every chunk allocated reads as before."

> Follow-up, "The HDF5 reader gives the fill value of unallocated contiguous storage", deps F-1231, acceptance: "Every limit not stated here is registered in the ADR before the run. A contiguous data set whose address is undefined reads as its fill value (IV.A.2.f, type 0x05, then 0x04, by the function of ADR 1239), or zeros where none is defined, within the bound of ADR 1239, against arrays built from the specification; the row of hdf5_core_f014 C8 that asserts the refusal is replaced with the maintainer's word on the existing test (rule 2)."

## Addendum 2 (2026-12-18): the registered run

Nothing above is changed. The registered run is gate run 50278161402 (`gate/f1231-hdf5-fill-value`, windows-latest,
shards 4) on bc8b465d2, conclusion success: the four shards and the jobs `decide` and `complete` succeeded. Its
artifacts are in S (`run-50278161402`).

| Row | Limit | Measured | Result |
|---|---|---|---|
| G1 | every test of `hdf5_fill_f1231` and of `hdf5_chunked_f014` ok in `times.tsv`; the failed set empty | 6 of 6 and 8 of 8 ok; 0 rows marked FAILED in the four `times.tsv` | met |

Verdict by the decision rule: every row F1 to F5, N5, U1, U2, L1 and G1 holds with no amendment and every mutation was
caught; **done** on the maintainer's word for 58043cdaf (question 1), which is still to be given; partial until then.
The roadmap entries of Addendum 1 stand. The gate branch is deleted from origin after this reading.

## Answer of the maintainer (2026-12-22)

The maintainer's answer of 2026-12-22, third list, 2, approves the removal of row R3 of ADR 1212 from `hdf5_chunked_f014` (commit
58043cdaf). That is option (a) of question 1. The word that clause a5 and the verdict of Addendum 2 waited for is given: F-1231 is **done**. Nothing else is
approved by it, and no result above changes. Written here on the lead's request.
