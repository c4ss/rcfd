# ADR 1212: F-014 registration: HDF5 chunked storage and filters (part B of ADR 1210)

Status: **REGISTERED 2026-12-16, written before any code of F-014 part B and before any run of its checks.** What was
done before this text: reading (below), the download of five public sources and of the base gate run's artifacts into
the scratch folder, and two standard-library scripts there that turn the specification's HTML into text and print its
layout tables with their column spans. No library or test code of this part is written and no check was run. Results go
in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), a background agent started by the controller of ADR 1210. It answers
the brief `docs/adr/briefs/f014-hdf5-chunked.md` ([the brief](briefs/f014-hdf5-chunked.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Part B of
[ADR 1210](1210-cgns-and-hdf5-reading-and-export-scoping-record.md), on the reader of part A
([ADR 1211](1211-f014-registration-read-only-hdf5-reader-core.md)). Branch `f014-hdf5-chunked`, made by the controller
at part A's code head 162f28930 (`162f28930`, the base B of every comparison below; the brief's commit is 89a688917,
and the commits between it and B are part A's). Scratch folder `E:/projects/cfd/w49i-work/f014-hdf5-chunked-scratch`
(S below).

Size (agent): partial; 1; 0; 2; 700000

## The item and this part

F-014 (partial), acceptance: "Each reader loads a sample mesh and passes F-011; round trip to internal format". This
part builds no mesh reader and meets no clause of that acceptance by itself; it extends the HDF5 layer that part D
(ADR 1214, the CGNS reader) reads through. Its clauses, from part B of ADR 1210, the brief and the controller's
additions of 2026-12-16 (ADR 1210 Addendum 1, on the controller's branch `ctl-f014-f103-cgns-hdf5`):

- **b1** chunked storage in data layout messages versions 1, 2 and 3, indexed by the version 1 B-tree of type 1, of any
  number of levels;
- **b2** layout version 4, the single chunk index (VII.A), unfiltered and filtered;
- **b3** layout version 4, the implicit index (VII.B);
- **b4** layout version 4, the fixed array index (VII.C);
- **b5** layout version 4, the extensible array index (VII.D);
- **b6** layout version 4, the version 2 B-tree index (VII.E) with records of types 10 and 11, of any depth;
- **b7** the filter pipeline message versions 1 and 2 (IV.A.2.l) with deflate (id 1, through `miniz_oxide = "=0.9.1"`),
  shuffle (id 2) and Fletcher-32 (id 3, the checksum checked, a mismatch an error); the per-chunk filter mask; partial
  edge chunks left unfiltered when the layout's flag bit 0 says so;
- **b8** an unknown filter is an error naming its id;
- **b9** edge chunks (chunks that reach past the data set's extent) give only their part inside it;
- **b10** the fill value where a chunk is not allocated;
- **b11** one deflate stream written by hand from RFC 1951 (a stored block) in an RFC 1950 wrapper, read as a check
  independent of the crate;
- **b12** (ADR 1210 Addendum 1, item 3) a truncation and a corruption check on files whose root object header is not
  the last thing written, so that a mutation of the kind of part A's M5 (a bounds check removed) is reached and caught;
- **b13** (ADR 1210 Addendum 1, item 4) a refusal is tested at the point where it happens;
- **b14** defaults unchanged: nothing that does not read a chunked data set changes; part A's files and tests are not
  edited;
- **b15** the new dependency line: `cargo deny check`.

Two clauses cannot be met in full here, and this registration says so before any code:

- **b10 is blocked.** `chunk::read` receives A's `ChunkedLayout { message, shape, element_size, filters }`
  (`crates/rcfd-io/src/hdf5/mod.rs` lines 696-704, filled at lines 627-638); it carries no fill value message (IV.A.2.f,
  type 0x05, or IV.A.2.e, type 0x04), and `mod.rs` is part A's file, which the brief forbids this part to edit ("if you
  need a change in `mod.rs`, stop and report the lines"). Returning zeros for an unallocated chunk would be silent
  garbage for a data set with a user-defined fill value. So this part refuses an unallocated chunk with an error naming
  IV.A.2.f and ADR 1212, checks that refusal (row B6), and reports the lines a fill value needs (question 1). The rest
  of the part does not depend on it and goes on; the brief's "stop" is applied to this clause.
- **b5 and the paged part of b4 are narrowed.** Section VII.D gives the fields of the extensible array's header, index
  block, secondary blocks, data blocks and pages, but not how many data block and secondary block addresses an index
  block holds, how the width of "Block Offset" is found, or which array elements a data block or secondary block holds;
  VII.C does not give the layout of a paged fixed array's bitmap and pages. Nothing read here gives them. This part
  reads an extensible array whose chunks are all held as elements of its index block (the header's "Num Data Blks" and
  "Num Secondary Blks" both 0), and a fixed array that is not paged; the other cases are errors naming VII.D or VII.C
  (row B6). Question 2 asks for a source.

## What was read

`AGENTS.md`, the rules (version 6), ADR 1210 (on this branch and, with its Addendum 1, on `ctl-f014-f103-cgns-hdf5`),
the brief, each in full, before any other work; ADR 1211 in full. Part A's code: `crates/rcfd-io/src/hdf5/chunk.rs`
and `dense.rs` (the stubs), `hdf5/mod.rs` lines 1-330 (error helper, `lookup3`, the cursor `Cur`, `File` and its
accessors `bytes`, `tail`, `cur`, `sizes`) and 560-710 (`layout_bytes`, the call of `chunk::read`, `ChunkedLayout`),
the outline of the rest; `crates/rcfd-io/tests/hdf5_support/mod.rs` in full (the builder this part uses without
editing); `crates/rcfd-io/tests/hdf5_core_f014.rs` lines 1-60, 597-645 and 1140-1215 (its dump, walk, N1 and N2, the
form of a test and of `with_eof`); `hdf5_core_f014.mutation.patch`; `docs/roadmap/proposals/1211-F-014.json`;
`crates/rcfd-io/Cargo.toml`; `crates/rcfd-tsstore/Cargo.toml` line 21 and `src/lib.rs` lines 492 and 506 (its use of
`miniz_oxide`); `Cargo.lock` lines 170-183 (both `miniz_oxide` versions); `miniz_oxide` 0.9.1
`src/inflate/mod.rs` lines 159-245 (the signatures of `decompress_to_vec_zlib` and
`decompress_to_vec_zlib_with_limit`, and that the latter allocates at most `max_output_size`) and `src/deflate/mod.rs`
line 143 (`compress_to_vec_zlib`); `deny.toml` lines 1-40; `.github/workflows/gate.yml` (its steps by grep) and
`ci.yml` lines 92-99 (the `cargo deny` job); `scripts/gate_limits.tsv` lines 1-5; `scripts/process_report.py` lines
455-595 (what it reads in a registration).

**Sources (rule 4), opened and read in this conversation.** No vendor documentation, no HDF5 or CGNS library source
code, no HDF5 C library.

1. *HDF5 File Format Specification Version 3.0*, The HDF Group, `https://support.hdfgroup.org/documentation/hdf5/latest/_f_m_t3.html`
   ("Last Updated on 2026-12-15"), saved as `S/dl-spec/fmt3.html`, as text `S/spec.txt` by `S/tools/h2t.py`, its layout
   tables printed with column spans by `S/tools/tables.py`. Read in full: III.A.1 (version 1 B-trees, the type 1 key:
   chunk size 4 bytes, filter mask 4 bytes, D+1 offsets of 8 bytes, "the chunk described by key[i] is the least chunk in
   child[i]"); III.A.2 (version 2 B-tree header, internal and leaf nodes with their widths of "Number of Records" and
   "Total Number of Records", record types 10 and 11); IV.A.2.e and IV.A.2.f (fill value messages); IV.A.2.i (data
   layout versions 1 to 4, the chunked property descriptions, the version 4 flags, the five index types and their
   index information); IV.A.2.l (filter pipeline versions 1 and 2, the filter description, ids 1 to 6, the name length
   absent below id 256 in version 2, the padding of an odd client data count in version 1); IV.B (C order); V (the
   undefined address); VII.A to VII.E (the five indexes; the chunk index formula of VII.B with its worked example
   `curr_dims [4,5]`, `chunk_dims [3,2]`, offset `[3,4]` gives index 5; the fixed array header, data block, page and
   elements; the extensible array header, index block, secondary block, data block, page and elements).
2. *RFC 1950*, ZLIB Compressed Data Format Specification 3.3 (`S/dl-rfc1950/rfc1950.txt`), sections 2.1 and 2.2: CMF
   (CM 8, CINFO up to 7), FLG (FCHECK makes CMF·256+FLG a multiple of 31, FDICT), the Adler-32 sums s1 and s2 modulo
   65521, stored most significant byte first.
3. *RFC 1951*, DEFLATE Compressed Data Format Specification 1.3 (`S/dl-rfc1951/rfc1951.txt`), sections 3.1 (multi-byte
   numbers least significant byte first), 3.1.1 (packing into bytes), 3.2.3 (BFINAL, BTYPE), 3.2.4 (stored blocks: LEN,
   NLEN its one's complement, the literal bytes).
4. *RFC 1146*, TCP Alternate Checksum Options (`S/dl-rfc1146/rfc1146.txt`), appendices I and II: Fletcher's algorithm,
   two one's-complement accumulators A and B, initially zero, `A := A + D[i]`, `B := B + A`; the 16-bit form with 16-bit
   quantities D[i] and an odd octet count padded with a zero octet, giving a 32-bit checksum.
5. *lookup3.c*, Bob Jenkins, as ADR 1211 cites it: part A's `lookup3` (initial value 0) is used for every checksum of a
   structure here; this part adds no implementation of it.

**What the specification does not give, and the reading this part takes.** Each is stated so that a file written by
the HDF5 library (part D's search, ADR 1210 Addendum 1, item 2) can confirm or refute it:

- R1 "Dimensionality" of the chunked layout (versions 1 to 4) counts the dimension size fields, one more than the data
  set's rank (IV.A.2.i, versions 1 and 2: "1 greater than the number of dimensions in the dataset's dataspace"); this
  part reads the last of those fields as the "Dataset Element Size" the layout tables name, so a layout holds rank+1
  fields in all, and requires that last field to equal the datatype's size.
- R2 The single chunk index's "Size of filtered chunk" and "Filters for chunk" are present when flag bit 1
  (SINGLE_INDEX_WITH_FILTER) is set; the sentence under the table names bit 0, which the table defines as
  DONT_FILTER_PARTIAL_BOUND_CHUNKS. The table is followed.
- R3 The width of a filtered element's "Chunk Size" ("variable size; at most 8 bytes"): the fixed array's and the
  extensible array's "Entry Size"/"Element Size" minus the size of offsets minus 4; a type 11 record's size minus the
  size of offsets, 4 and 8 per dimension. It must be 1 to 8.
- R4 The fixed array's and the extensible array's element i is the chunk of index i by the formula of VII.B (the only
  formula given for "the chunk index associated with the offset"), computed with the data set's current dimensions
  (`ChunkedLayout` has no maximum dimensions). A fixed array is paged when "Max Num Entries" exceeds 2^"Page Bits"
  (VII.C: "divided into multiple pages if the number of entries exceeds a threshold"; Page Bits: "the number of bits
  needed to store the maximum number of entries in a data block page"); "Max Num Entries" must equal the number of
  chunks of the current extent.
- R5 An extensible array's index block holds "Index Blk Elmts" elements, then data block and secondary block address
  slots whose number VII.D does not give, then the checksum. With no data blocks and no secondary blocks every slot
  holds the undefined address; this part finds the checksum as the first 4-byte field after the elements, at a slot
  boundary, that equals the lookup3 checksum of the bytes before it, every slot before it being undefined.
- R6 A version 2 B-tree leaf's checksum follows its records; an internal node's follows its child pointers. The
  overhead of a node is 10 bytes (signature 4, version 1, type 1, checksum 4). "Number of Records in Child Node" has the
  least number of bytes that holds the maximum number of records of a child node; "Total Number of Records" (only in
  nodes of depth 2 or more) the least that holds the maximum total of a child, computed as III.A.2 says: the leaf
  maximum (node size − 10) / record size; at each level above, (node size − 10 − one pointer) / (record size + one
  pointer); the maximum total of a level-1 child is the product of the level-1 and the leaf maximum, and of a level-l
  child the level-l maximum times the maximum total of level l−1 ("Multiplying these two values together"). The total
  of records found must equal the header's "Total Number of Records in B-tree".
- R7 The filters of a pipeline are undone in the reverse of their order in the message (III.A.1: "starting at 0, with
  the first filter to apply"); filter i is skipped for a chunk whose mask has bit i set.
- R8 Deflate (IV.A.2.l: "GZIP deflate compression", without the framing): this part reads the zlib format of RFC 1950
  section 2.2 (CM 8, CINFO at most 7, FCHECK, no preset dictionary, Adler-32 checked by `miniz_oxide`'s
  `decompress_to_vec_zlib_with_limit`); another framing is an error naming RFC 1950.
- R9 Shuffle (IV.A.2.l: "Data element shuffling", no algorithm given): for n elements of s bytes, the filtered stream
  holds s planes of n bytes, plane j holding byte j of every element in order; undoing it puts byte j of element i at
  i·s + j. A stream whose length is not a multiple of s is an error. The element size is the layout's (R1).
- R10 Fletcher-32 (IV.A.2.l: "Fletcher32 checksum", no algorithm given): RFC 1146 appendix II over the chunk's bytes taken
  as 16-bit quantities, each the first byte times 256 plus the second, an odd final byte padded with a zero octet,
  one's-complement addition (end-around carry); the filter's output is the data followed by 4 bytes holding
  B·65536 + A, least significant byte first (section I's byte order). Undoing it checks and removes those 4 bytes.

**The base gate run.** Run 49802544622 at c7260ba40 (the brief): its four `gate-windows-latest-*` artifacts downloaded to
`S/base-run/`; the rows of their `times.tsv` marked FAILED are five, the base failed set F0:
`write_new_f998::n3_negative_control_a_shared_plain_write_is_read_partially` (shard 1),
`sa_beam_opt_ins_default_f672_bits::b_m_the_record_of_main` (shard 2),
`feature_registry_f1113::z3c_solid_files_accepted_and_no_violation` and
`feature_registry_f1112::z3c_solid_files_accepted_and_no_violation` (shard 3),
`rcfd_workspace::view::pictures::tests::u2_f1006_a_mesh_picture_is_drawn` (shard 4).

## Design

### Files

Owned by this part (the brief): `crates/rcfd-io/src/hdf5/chunk.rs` (A's stub, filled), the line
`miniz_oxide = "=0.9.1"` of `crates/rcfd-io/Cargo.toml` and the change it makes to `Cargo.lock` (the dependency list of
`rcfd-io` gains `miniz_oxide 0.9.1`, already in the lock for `rcfd-tsstore`), `crates/rcfd-io/tests/hdf5_chunked_f014.rs`
and `hdf5_chunked_f014.mutation.patch`, `crates/rcfd-io/tests/hdf5_support/chunked.rs` (included by the test file with
`#[path]`, so part A's `hdf5_support/mod.rs` is not edited), this ADR and `docs/roadmap/proposals/1212-F-014.json`.
Nothing else. No public signature changes: `chunk::read` keeps A's `pub(crate)` signature.

### The reader (`hdf5/chunk.rs`)

All reads go through part A's accessors (`File::bytes`, `File::cur`, the cursor's bounds-checked `take`), so a bounds
check is not duplicated here (and a mutation of A's check is reached, b12). Every error is part A's form, `hdf5: <what>
(HDF5 File Format Specification 3.0, section <s>)`. Steps of `read`:

1. **Parse** the layout message (versions 1 and 2: version, dimensionality, class, 5 reserved bytes, the B-tree address,
   4-byte sizes; version 3: version, class, dimensionality, the B-tree address, 4-byte sizes; version 4: version, class,
   flags, dimensionality, the encoded length 1 to 8, the sizes in that length, the index type 1 to 5, its index
   information, the address), checking R1, every chunk size at least 1, and the products for overflow. Parse the
   filter pipeline (versions 1 and 2, at most 32 filters); a filter id other than 1, 2 or 3 is an error `filter <id> is
   not supported` naming IV.A.2.l (b8), given before any chunk is looked up. A filtered implicit index is an error
   naming VII.B ("no filter applied to the dataset").
2. **Look up the chunks** (offset, address, stored size, filter mask) by the index: the version 1 B-tree (`TREE`, type 1,
   level, entries, siblings, keys and children; level > 0 children are nodes one level down; a visited set and a depth
   limit of 64 as in part A); single chunk (the address, R2); implicit (base + chunk bytes × index); fixed array
   (`FAHD` and `FADB`, version 0, client id 1 exactly when there are filters, R3, R4, both checksums verified); extensible
   array (`EAHD` and `EAIB`, R3, R4, R5, checksums verified); version 2 B-tree (`BTHD`, `BTIN`, `BTLF`, type 10 without
   filters and 11 with, R3, R6, every checksum verified, a visited set). An undefined index address means no chunk is
   allocated. A key's offset must be a multiple of the chunk size inside the extent, and a chunk may not appear twice.
3. **Unfilter** each chunk (R7 to R10): deflate with an output limit of the chunk's bytes plus 4 per filter, shuffle,
   Fletcher-32; a chunk of a layout with flag bit 0 that reaches past the extent is taken unfiltered. Each result must
   be exactly the chunk's bytes (product of the chunk sizes times the element size). Every chunk is decoded before the
   output is allocated, so the allocation is bounded by bytes the file really yields.
4. **Assemble** in C order (IV.B): each chunk's rows along the last dimension are copied, clipped to the extent (b9).
   A chunk of the extent that no index entry gave is unallocated: an error naming IV.A.2.f and ADR 1212 (b10, blocked).

### The builder (`tests/hdf5_support/chunked.rs`)

Written from the same sections, sharing no code with the reader: encoders of the chunked layout (versions 1 to 4), the
filter pipeline (versions 1 and 2), the version 1 B-tree of type 1 (with a level-1 root over several leaves), the
fixed array header and data block, the extensible array header and index block (with spare undefined slots, R5), the
version 2 B-tree header, internal and leaf nodes (a tree of the least depth that holds the records, by R6), shuffle,
Fletcher-32 (R10), Adler-32 (RFC 1950 2.2) and a zlib stream of stored blocks written by hand (RFC 1950 2.2, RFC 1951
3.2.3 and 3.2.4); deflate streams otherwise from `miniz_oxide::deflate::compress_to_vec_zlib`. It uses part A's `W`,
`Sizes`, `lookup3`, `FileBuilder`, header and message encoders. A file is written in the order superblock, (old style:
the root group's local heap, symbol table node and B-tree), root object header, data set headers, index structures,
chunk data: the root header is not the last thing written and the chunk data is (b12). Addresses that point forward
are filled by writing the file twice (every block's length is independent of the addresses in it) and checking that
both passes give the same addresses. A chunk's bytes are cut from the whole array in C order, the part past the
extent filled with 0xEE, so a reader that does not clip shows it. The expected value of every data set is the whole
array, made by the test from its formula, not by the reader.

### Fixtures

**K0**: superblock 0, offsets and lengths 8, old-style root group, version 1 object headers, dataspace version 1:
`a` layout 3, i32 little-endian, shape [5,7], chunks [2,3] (9 chunks, edges in both dimensions), a version 1 B-tree of
two levels (three leaves under a level-1 root); `b` layout 1, f64, [6], chunks [4] (an edge chunk), one leaf; `c`
layout 2, i64 big-endian, [10], chunks [4], pipeline version 1 [shuffle, deflate, Fletcher-32], the middle chunk with
mask 0b010 (deflate skipped); `d` layout 3, u16, [3,4], one chunk, pipeline version 1 [deflate], its stream written by
hand (b11).

**K2**: superblock 2, offsets and lengths 8, new-style root group, version 2 object headers, dataspace version 2, all
layout version 4: `single` f32 [3,4] unfiltered; `single_z` i32 [8], flag bit 1, pipeline version 2 [deflate]; `implicit`
u8 [5,4], chunks [2,4]; `fixed` i16 [5,3,7], chunks [2,2,4] (12 chunks, edges in all three dimensions), page bits 10;
`fixed_z` f64 [9], chunks [4], client 1, chunk size width 4, pipeline version 2 [shuffle, deflate, Fletcher-32];
`fixed_edge` u32 [10], chunks [4], flag bit 0, client 1, width 2, pipeline [deflate, Fletcher-32], the edge chunk stored
unfiltered; `earray` i32 [3,4], chunks [1,4], client 0, 4 index block elements (the fourth undefined), 3 spare undefined
slots; `earray_z` u8 [2,10], chunks [1,10], client 1, width 8, pipeline [deflate]; `bt2` u32 [6,6], chunks [2,2], type
10, node size 64 (a tree of depth 2 by R6: leaf maximum 2, level-1 maximum 1, level-2 maximum 1); `bt2_z` i16 [4,6],
chunks [2,2], type 11, width 4, node size 512 (depth 0), pipeline [deflate, Fletcher-32].

**R1 to R10**: small superblock 2 files, one data set each, for the refusals of row B6.

## Checks

Tests in `crates/rcfd-io/tests/hdf5_chunked_f014.rs` unless stated. Each prints its numbers and `met` or `MISSED` before
its one assertion. "Exact" is equality of every byte: there is no tolerance in a reader of stored bits.

| Id | Clause | Check (test) | Fixture | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|---|
| B1 | b1, b9 | `b1_layout_versions_1_to_3_with_the_version_1_btree`: `read()` of `a`, `b` | K0 | bytes equal to the whole array, both | spec III.A.1, IV.A.2.i, IV.B | equal | 1 (exact) | code verification |
| B2 | b2 to b6, b9 | `b2_layout_version_4_every_index`: `read()` of `single`, `implicit`, `fixed`, `earray`, `bt2`, and the index of each confirmed by the signature or form at its address (`FAHD`, `EAHD`, `BTHD` with depth 2) | K2 | bytes equal, all five; the three signatures and the depth found | spec IV.A.2.i, VII.A to VII.E, III.A.2 | equal | 1 (exact) | code verification |
| B3 | b2, b4 to b7, b9 | `b3_filters_deflate_shuffle_fletcher32`: `read()` of `c`, `single_z`, `fixed_z`, `fixed_edge`, `earray_z`, `bt2_z` | K0, K2 | bytes equal, all six | spec IV.A.2.l, III.A.1 (mask), IV.A.2.i (flags); RFC 1950 2.2; RFC 1146 app. II | equal | 1 (exact) | code verification |
| B4 | b11 | `b4_hand_written_deflate_stream`: `read()` of `d`, whose only chunk is the hand-written stream | K0 | bytes equal | RFC 1950 2.2, RFC 1951 3.2.3, 3.2.4 | equal | 1 (exact) | code verification |
| B6 | b8, b10, b13, b4, b5, b7 | `b6_refusals_at_the_point_they_happen`: for R1 to R10, `File::from_bytes` and `File::object` succeed and `read()` is an `Err` whose text holds the named words: R1 filter id 32000 (`filter 32000`, `IV.A.2.l`), with no chunk allocated (the refusal is the parse's, not a chunk's); R2 szip, id 4 (`filter 4`); R3 an unallocated chunk (`IV.A.2.f`, `ADR 1212`); R4 a Fletcher-32 mismatch (`Fletcher-32`); R5 a filtered implicit index (`VII.B`); R6 a paged fixed array (`VII.C`); R7 an extensible array with a data block (`VII.D`); R8 a version 2 B-tree of type 5 (`III.A.2`); R9 a layout whose last size is not the element size (`IV.A.2.i`); R10 a deflate stream whose header fails FCHECK (`RFC 1950`) | R1 to R10 | 10 of 10 | ADR 1210 part B ("an unknown filter is an error naming its id"); ADR 1210 part A ("an error that names the feature and the specification section"); ADR 1210 Addendum 1, item 4 | 10 | 1 (exact) | code verification |
| N3 | b12 | `n3_truncation_with_the_root_header_written_early`: the builder's facts first (the root header's address lies before every chunk, the last chunk ends the file's data); every prefix of K0 and K2 opened and walked in full (every data set read) under `catch_unwind`, and every prefix again with its end-of-file address set to its length (as ADR 1211 Amendment 1) | K0, K2 | the facts hold; plain prefixes: 0 panics, every one an `Err`; end-of-file prefixes: 0 panics, every one shorter than the end of the last chunk an `Err` | ADR 1210 Addendum 1, item 3; ADR 1210 part A ("bounds-checked", "never a panic") | 0 panics; all `Err` | 1 (exact) | code verification |
| N4 | b12, b7 | `n4_corruption_with_the_root_header_written_early`: every byte of K0 and K2 inverted (xor 0xff), opened and walked in full under `catch_unwind` | K0, K2 | 0 panics; every inversion inside a checksummed block (superblock 2, version 2 headers, `FAHD`, `FADB`, `EAHD`, `EAIB`, `BTHD`, `BTIN`, `BTLF`) or inside a chunk checked by Fletcher-32 is an `Err` | ADR 1210 Addendum 1, item 3; spec I ("All checksums ... lookup3"); IV.A.2.l (Fletcher-32) | 0 panics; all `Err` | 1 (exact) | code verification |
| S3 | b11, b1 to b6 | `s3_builder_bytes_match_the_specifications`: at the addresses the builder reports, `TREE` with node type 1, `FAHD`, `FADB`, `EAHD`, `EAIB`, `BTHD`, `BTIN`, `BTLF`; the hand-written stream: CMF 0x78 (CM 8, CINFO 7), CMF·256+FLG a multiple of 31, block header byte 0x01 (BFINAL 1, BTYPE 00), NLEN the one's complement of LEN, and `miniz_oxide::inflate::decompress_to_vec_zlib` of it gives the original bytes (the builder's Adler-32 accepted by the crate); the first two bytes of every crate-made stream pass the same header check | K0, K2 | every byte and value equal | spec III.A.1, III.A.2, VII.C, VII.D; RFC 1950 2.2; RFC 1951 3.2.3, 3.2.4 | equal | 1 (exact) | code verification |
| U1 | b14 | `git diff --stat B..H` (H the head of the registered run) names only the owned files above; the diff of `Cargo.toml` is one added line; the diff of `Cargo.lock` adds one dependency line to `rcfd-io`; `hdf5/mod.rs`, `hdf5/dense.rs`, `lib.rs`, `hdf5_support/mod.rs`, `hdf5_core_f014.rs`, `exodus.rs`, `fluent.rs`, `registry.rs`, `w27c_registry.rs`, `baseline_hashes.rs` and every golden unchanged | B, H | 0 files outside the list | rule 3; the brief (owned files) | 0 | 1 (exact) | unchanged default output |
| D1 | b15 | `cargo deny check` in the worktree at H, with `E:/projects/cfd/w49i-work/tools/bin/cargo-deny.exe` (0.22.3) | local, H | no finding that names `miniz_oxide` or `rcfd-io` | the brief ("run `cargo deny check` and register the reason"); `deny.toml` | 0 | 1 (exact) | code verification |
| L1 | rule 7 | `cargo fmt -p rcfd-io --check`; `cargo clippy -p rcfd-io --all-targets -- -D warnings`; `cargo test -p rcfd-io --release --lib`; `cargo test -p rcfd-io --release --test hdf5_chunked_f014` | local, H | exit status 0 each | rule 7 | 0 | 1 (exact) | code verification |
| G1 | all | The registered run: one full gate on GitHub, `gate/f014-hdf5-chunked`, windows-latest, shards 4, on H | run | every test of `hdf5_chunked_f014` in its `times.tsv` as ok; its failed set holds no test outside F0 (the five above) | the brief, task 4 | all ok; failed set within F0 | 1 (exact) | code verification |

A failed test of G1 outside F0 is this work's miss until shown otherwise, with the evidence (the brief). Main has moved
past c7260ba40; a failure in a file this work did not change is reported with its log lines, still as a miss of G1.

The reason for the dependency (D1, the brief): deflate needs an inflater; writing one would be a second implementation
of RFC 1951 in the workspace, and `miniz_oxide 0.9.1` is already in the lock and the licence review through
`rcfd-tsstore`, so the line adds no crate to the graph (rule 5).

The independence of these checks is limited, as part A's: every fixture is written by this part's own builder from the
same specification as the reader, so a shared misreading (R1 to R10 above) passes them; no file written by the HDF5
library or another implementation is read. Only b11's stream is independent of the crate, and only of the crate.
Part D looks for a public file as the independent check (ADR 1210 Addendum 1, item 2).

`baseline_hashes` is not run: no shared solver file is touched (rules 3 and 7). `docs_site` is run by the gate; the
links of this ADR were checked by a script against the files they name before the commit.

## Negative controls and mutations (rule 16)

B6, N3 and N4 are the negative controls. Each mutation is made on a scratch copy of H in S and run against the one test
named, once:

| Id | Mutation (in `hdf5/chunk.rs` unless stated) | Test expected to fail |
|---|---|---|
| MB1 | a version 1 B-tree node of level > 0 read as a leaf (its children taken as chunks) | `b1_layout_versions_1_to_3_with_the_version_1_btree` |
| MB2 | the copied extent along the last dimension not clipped to the data set | `b1_layout_versions_1_to_3_with_the_version_1_btree` |
| MB3 | shuffle not undone | `b3_filters_deflate_shuffle_fletcher32` |
| MB4 | the filter mask ignored (every filter undone for every chunk) | `b3_filters_deflate_shuffle_fletcher32` |
| MB5 | in `hdf5/mod.rs` (part A's, scratch copy only), the length test of `File::bytes` removed (part A's M5 kind) | `n3_truncation_with_the_root_header_written_early` |
| MB6 | an unknown filter skipped instead of refused | `b6_refusals_at_the_point_they_happen` |
| MB7 | the Fletcher-32 comparison skipped (the 4 bytes removed unchecked) | `n4_corruption_with_the_root_header_written_early` |
| MB8 | the chunk index of VII.B with the dimensions taken fastest first | `b2_layout_version_4_every_index` |
| MB9 | the "Total Number of Records" field of nodes of depth 2 or more not read | `b2_layout_version_4_every_index` |
| MB10 | the checksums of the fixed array, extensible array and version 2 B-tree blocks not verified | `n4_corruption_with_the_root_header_written_early` |
| MB11 | flag bit 0 ignored (filters undone on a partial edge chunk) | `b3_filters_deflate_shuffle_fletcher32` |

MB3 is committed as `crates/rcfd-io/tests/hdf5_chunked_f014.mutation.patch`, its first line
`# expect-fail: cargo test -p rcfd-io --release --target-dir target/mutation --test hdf5_chunked_f014 -- b3_filters_deflate_shuffle_fletcher32`.

## Decision rule

Done for this part if every row B1, B2, B3, B4, B6, N3, N4, S3, U1, D1, L1 and G1 holds in the local runs and the
registered gate run with no amendment, the defaults are bit-identical, every mutation MB1 to MB11 is caught by the test
named, and every clause b1 to b15 is met in full; partial otherwise. As registered, b10 is blocked and b4/b5 are
narrowed, so the expected outcome is partial. F-014 stays partial in any case: the proposal file says what it still
lacks (the fill value of unallocated chunks, the extensible array's data blocks and the fixed array's pages; dense
storage, part C, ADR 1213; the CGNS reader, part D, ADR 1214; the export, part E, ADR 1216, is F-103's).

## Not covered

The fill value of unallocated chunks (b10, blocked, question 1); extensible arrays with data blocks, secondary blocks or
pages and paged fixed arrays (question 2); maximum dimensions larger than the current ones for the implicit and fixed
array indexes (R4: `ChunkedLayout` has no maximum dimensions; a fixed array whose "Max Num Entries" differs from the
current chunk count is refused); szip, n-bit, scale-offset and every other filter (refused by id); a deflate stream
with a preset dictionary; virtual storage; writing. A file written by the HDF5 library: none is read here (above).
No case key and no Studio inventory row. The docs page is not edited (part D edits it at the same time); the HDF5
section of `docs/interchange-formats.md` should gain, after this part: "chunked data sets (layout versions 1 to 4; the
version 1 B-tree, single chunk, implicit, unpaged fixed array, extensible array held in its index block and version 2
B-tree indexes) with the deflate, shuffle and Fletcher-32 filters; unallocated chunks are refused (ADR 1212)".

## Questions for the maintainer (stated now; repeated with any change in the results addendum)

1. **The fill value of an unallocated chunk** needs the fill value message in `ChunkedLayout`, which is part A's
   `hdf5/mod.rs`: a field `fill: Option<&'a [u8]>` in the struct (lines 699-704) and `fill: find(msgs, 0x05)` (with
   0x04, the old message, as a second choice) where it is built (lines 630-637). Let the lead or a follow-up registered
   under F-014 add those lines and the fill value in `chunk.rs` (a), or keep unallocated chunks refused (b)?
   Recommended: (a); sparse chunked data sets are common in files written by the library.
2. **The extensible array's data and secondary blocks and the fixed array's pages** are not laid out in the
   specification read here. Allow a further public source that describes them, such as a paper the structure follows,
   read and cited under rule 4 (a); or keep them refused until part D's independent file shows one (b)?
   Recommended: (b) now and (a) if part D's file holds such an index.

## Addendum 1 (2026-12-16): local results, before the registered run

Nothing above is changed. Code commit 88eec15c5 (`chunk.rs`, the dependency line, the builder `hdf5_support/chunked.rs`
and `hdf5_chunked_f014.rs`); dbbee3dba, the committed MB3 patch; then the proposal file and this addendum. Before the
first run of any check, a review of the reader added two guards in `chunk.rs` (the implicit index's whole chunk array is
looked up in the file before it is walked; the edge test of a chunk offset uses a saturating sum), and clippy's three
lints in `chunk.rs` and two in the builder were fixed. No limit, test or fixture was changed after a run; each check
below ran once at 88eec15c5. Logs are in S (`run-tests-88eec15c5.log`, `L1-88eec15c5.log`, `deny-88eec15c5.log`,
`deny-base-162f28930.log`, `mutations.log`).

| Row | Limit | Measured | Result |
|---|---|---|---|
| B1 | 2 of 2 data sets equal; the B-tree of `a` has a level-1 node | 2 of 2; levels [0, 0, 0, 1] | met |
| B2 | 5 of 5 equal; FAHD, EAHD, BTHD found; depth 2 | 5 of 5; found; depth 2 | met |
| B3 | 6 of 6 equal | 6 of 6 | met |
| B4 | 1 of 1 equal, its chunk deflated by the hand-written stream | 1 of 1; 1 stream | met |
| B6 | 10 of 10 refused at read with the named words, the file and object opened | 10 of 10 | met |
| N3 | facts hold; 0 panics and 0 reads without error over the plain and the end-of-file prefixes | K0 3112 bytes, root header at 1040, chunks 2672 to 3107; K2 3680 bytes, root header at 48, chunks 2640 to 3676; 6792 + 6792 prefixes, 0 panics, 0 reads without error | met |
| N4 | 0 panics; every inversion in a checksummed block or Fletcher-32 chunk an error | 6792 files, 0 panics; 2881 such inversions, 0 not an error | met |
| S3 | 0 differences | 44 structures and streams, 0 differences | met |
| U1 | 0 files outside the owned list; one line each in `Cargo.toml` and `Cargo.lock` | 8 files, all owned; +1 and +1 | met |
| D1 | no finding that names `miniz_oxide` or `rcfd-io` | missed: `advisories FAILED`, 3 errors and 11 warnings; the duplicate warning for `miniz_oxide` (0.8.9 through `png`, 0.9.1 through `flate2`) now also lists `rcfd-io` under 0.9.1, and the three `serde_json` advisories (RUSTSEC-2026-0649, -0650, -0659) list `rcfd-io` in their trees | missed |
| L1 | exit 0 each | fmt 0; clippy 0; `--lib` 40 passed, exit 0; the test file 8 passed, exit 0 | met |
| G1 | the registered run | not yet run; Addendum 2 | pending |

D1 is a miss by the words registered. For the record, not to change it: the same `cargo deny check` on B's manifest and
lock (`deny-base-162f28930.log`) gives the same 3 errors, the same 11 warnings and the same advisory ids; the duplicate
`miniz_oxide` warning is there at B, because 0.9.1 was already in the lock. What this work adds is one more line in that
warning, `rcfd-io` as a user of 0.9.1. No new crate, licence or advisory. The registered limit was worded too widely
for a graph where `rcfd-io` already sits under `serde_json`; that is this registration's fault, not a finding.

Mutations, each on a scratch copy of 88eec15c5 in S, run once against the test named:

| Id | Caught by | How it failed |
|---|---|---|
| MB1 | `b1_layout_versions_1_to_3_with_the_version_1_btree` | `a`: a chunk reported unallocated |
| MB2 | `b1_layout_versions_1_to_3_with_the_version_1_btree` | a slice out of range in `copy` (a panic, the test failed) |
| MB3 | `b3_filters_deflate_shuffle_fletcher32` | `c` and `fixed_z` different |
| MB4 | `b3_filters_deflate_shuffle_fletcher32` | `c`: the masked chunk's bytes read as a zlib stream and refused |
| MB5 | `n3_truncation_with_the_root_header_written_early` | 4102 panics among the end-of-file prefixes |
| MB6 | `b6_refusals_at_the_point_they_happen` | R1 and R2 refused for an unallocated chunk, not for the filter: 8 of 10 |
| MB7 | `n4_corruption_with_the_root_header_written_early` | 88 inversions not an error |
| MB8 | `b2_layout_version_4_every_index` | `fixed` different |
| MB9 | `b2_layout_version_4_every_index` | `bt2`: a node's checksum read at the wrong place |
| MB10 | `n4_corruption_with_the_root_header_written_early` | 217 inversions not an error |
| MB11 | `b3_filters_deflate_shuffle_fletcher32` | `fixed_edge`: the unfiltered edge chunk's Fletcher-32 refused |

11 of 11 caught. MB10 as written leaves the extensible array index block's check in place: R5 finds that block's
checksum by scanning for the slot whose lookup3 matches, so the check cannot be removed there without also breaking the
read. The headers, the fixed array data block and the version 2 B-tree nodes are not verified under MB10.

Clauses: b1, b2, b3, b6 to b9 and b11 to b14 met by the rows above; b4 met except the paged fixed array and b5 met for
the index block only (narrowed before any code, refused with VII.C and VII.D); b10 blocked (refused, question 1); b15
run and its row missed. Not run here: G1 (Addendum 2), `baseline_hashes` (no shared solver file touched). No shared
file or public signature changed: `chunk::read` keeps the signature `mod.rs` calls.

Verdict so far by the decision rule: **partial** (b10 blocked, b4 and b5 narrowed, D1 missed), whatever G1 gives.
Questions 1 and 2 stand as stated above, with the same recommendations.

For the lead, roadmap entries (also `docs/roadmap/proposals/1212-F-014.json`, checked with
`python scripts/roadmap_proposals.py check --start 1209`):

> F-014 stays partial. Note: "ADR 1212, 2026-12-16, partial (part B of ADR 1210): the HDF5 reader reads chunked data
> sets (layouts 1 to 4; the version 1 B-tree, single chunk, implicit, unpaged fixed array, extensible array in its index
> block and version 2 B-tree indexes) with deflate, shuffle and Fletcher-32, from 14 byte-built data sets read back
> exactly; 10 refusals at read; no panic on 6792 truncations and 6792 corruptions."

> New item F-1209, "The HDF5 reader gives the fill value of an unallocated chunk", depends on F-014; its acceptance is in
> the proposal file (question 1, option a).

## Addendum 2 (2026-12-17): the registered run

Nothing above is changed. The registered run is gate run 49917479826 (`gate/f014-hdf5-chunked`, windows-latest, shards 4)
on H = 3d69cbfe3, conclusion failure. Shards 1, 2 and 4 passed; shard 3 failed in its tests. Its artifacts are in S
(`run-49917479826`). The 8 tests of `hdf5_chunked_f014` are ok in `times.tsv`.

The failed set holds one test: `hdf5_core_f014::c8_unsupported_features_are_errors_naming_the_section`, part A's. None of
F0's five tests failed in this run, and neither did the two tests known to be flaky on main
(`runner_w47b::s1_concurrency_never_exceeds_max_runs`, `w49j_warnings::ls_cli_sv301_comes_from_the_settled_step`).

| Row | Limit | Measured | Result |
|---|---|---|---|
| G1 | every test of `hdf5_chunked_f014` ok; failed set within F0 | 8 of 8 ok; failed set {`hdf5_core_f014::c8_unsupported_features_are_errors_naming_the_section`}, outside F0 | missed |

The log lines (shard 3):

    C8 chunked layout: io error: hdf5: the chunk at [0] is not allocated; its fill value is not read (IV.A.2.f, ADR 1212) (HDF5 File Format Specification 3.0, section IV.A.2.f): MISSED
    C8: 12 of 13 errors name their section: MISSED
    assertion `left == right` failed  left: 12  right: 13

Cause: c8's case "chunked layout" builds a layout version 3 chunked data set whose B-tree address is undefined (no
chunk allocated) and asserts the words of part A's stub in `chunk.rs` ("section IV.A.2.i)", "ADR 1212"). This part
replaces that stub, as ADR 1210 planned, so the case now reaches this part's refusal of an unallocated chunk (R3, b10
blocked), which names IV.A.2.f. It is the same kind as part C's failure: a refusal case of part A that this part now
handles. The other 12 cases of c8 are unchanged and met. The local checks missed it because L1 runs only `--lib` and
this part's test file; part A's `hdf5_core_f014` was not in this registration's local rows. That was a gap in this
registration.

Nothing is changed for it: c8 is an existing test (rule 2, the maintainer's word), and changing the error text to fit
it would change behaviour. Question 3 for the maintainer: (a) restate c8's chunked case to expect "section IV.A.2.f)"
and "ADR 1212" now (it would fail again when F-1209 reads the fill value); (b) remove the chunked case from c8, with its
count 13 becoming 12, since chunked storage is read now and the refusal of an unallocated chunk is checked by this
part's B6 R3 at its own section; (c) make `chunk.rs` cite IV.A.2.i for an unallocated chunk (not recommended: the
section that governs it is IV.A.2.f). Recommended: (b).

Verdict by the decision rule: **partial**. b10 is blocked, b4 and b5 are narrowed, and D1 and G1 are missed. Every
mutation was caught. The gate branch is deleted from origin after this reading.
