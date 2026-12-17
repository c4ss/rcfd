# ADR 1213: F-014 registration: HDF5 dense groups and attributes (part C of ADR 1210)

Status: **REGISTERED 2026-12-16, written before any code of F-014 part C and before any run of its checks.** What was
done before this text: reading (below), the download of two public sources and of the base gate run's artifacts into
the scratch folder. No library or test code of this part is written and no check was run. Results go in addenda at the
end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), a background agent started by the controller of ADR 1210 (not the
maintainer, not the lead). It answers the brief `docs/adr/briefs/f014-hdf5-dense.md` ([the brief](briefs/f014-hdf5-dense.md))
and follows `docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Part C of
[ADR 1210](1210-cgns-and-hdf5-reading-and-export-scoping-record.md) and of its Addendum 1 (on the controller's branch
`ctl-f014-f103-cgns-hdf5`). Branch `f014-hdf5-dense`, made at part A's code head 162f28930
(`162f28930`, [ADR 1211](1211-f014-registration-read-only-hdf5-reader-core.md)), the base B of every comparison below;
the brief's commit 89a688917 is its ancestor. Scratch folder `E:/projects/cfd/w49i-work/f014-hdf5-dense-scratch` (S).

Size (agent): done; 0; 0; 0; 150000

## The item and this part

F-014 (partial), acceptance: "Each reader loads a sample mesh and passes F-011; round trip to internal format". This
part builds no mesh reader and meets no clause of that acceptance by itself; it fills `hdf5/dense.rs`, the stub part A
left, so that the HDF5 layer part D reads through also reads groups and attributes stored densely. Its clauses, from
the brief and ADR 1210 part C:

- **c1** the link info (IV.A.2.c) and attribute info (IV.A.2.v) messages that name a fractal heap are read;
- **c2** the fractal heap (III.G): header, direct blocks, indirect blocks (the root's and child indirect blocks);
- **c3** heap objects: managed, huge (directly and indirectly accessed, unfiltered) and tiny, as far as links and
  attributes use them;
- **c4** version 2 B-trees (III.A.2) of types 5 and 6 (links by name hash and by creation order) and 8 and 9
  (attributes), and of type 1 (indirectly accessed huge objects, which attributes larger than the managed limit use);
- **c5** the Jenkins lookup3 hash of names that records of types 5 and 8 hold, checked against each name;
- **c6** a group with more links, and an object with more attributes, than fit compact read the same as their compact
  form;
- **c7** the checksums of these structures are checked and a mismatch is an error;
- **c8** fixtures written byte by byte from the specification in `tests/hdf5_support/dense.rs`, using part A's builder
  without editing it; one fixture large enough to need an indirect block;
- **c9** anything not covered is an error naming the feature and the section, raised where the structure is parsed and
  tested there; never a panic;
- **c10** defaults unchanged.

## What was read

`AGENTS.md`, the rules (version 6), ADR 1210 (the controller's branch's copy, with Addendum 1) and the brief, each in
full, before any other work; ADR 1211 in full; part A's `crates/rcfd-io/src/hdf5/mod.rs` (all 1336 lines),
`hdf5/dense.rs`, `tests/hdf5_support/mod.rs` (all 977 lines), lines 1 to 80 of `tests/hdf5_core_f014.rs`, the head of
its mutation patch, the proposal file `docs/roadmap/proposals/1211-F-014.json`, and lines 544 to 600 and 874 to 900 of
`scripts/process_report.py`.

**Sources (rule 4), fetched and read in this conversation.**

1. *HDF5 File Format Specification Version 3.0*, The HDF Group,
   `https://support.hdfgroup.org/documentation/hdf5/latest/_f_m_t3.html` (the address part A found; saved as
   `S/dl-spec/fmt3.html`, text `S/spec.txt` by a standard-library script `S/tools/h2t.py`). Sections read in full: I
   ("all metadata fields are stored in little-endian byte order"; "All checksums used in the format are computed with
   the Jenkins' lookup3 algorithm"), III.A.2 (version 2 B-tree header, internal and leaf nodes, record layouts of types
   1 to 11), III.G (fractal heap: doubling table, header, direct block, indirect block, heap IDs of tiny, huge and
   managed objects), IV.A.2.c (link info), IV.A.2.g (link), IV.A.2.k (group info), the head of IV.A.2.m (attribute),
   IV.A.2.v (attribute info).
2. *lookup3.c*, Bob Jenkins, May 2006, public domain (`http://burtleburtle.net/bob/c/lookup3.c`, saved as
   `S/dl-lookup3/lookup3.c.txt`): lines 255 to 290 (`hashlittle`, "initval : can be any 4-byte value", and the usage
   note of line 272) and the self-test values of lines 973 to 987.

No vendor documentation, no HDF5 or CGNS library source code, no HDF5 C library.

**The hash's initial value (the controller's request).** The specification names the algorithm for the name hash
(III.A.2, "Fields: Version 2 B-tree, Type 5 Record Layout": "The hash value is the Jenkins' lookup3 checksum algorithm
applied to the link's name"; the same words for type 8, "applied to the attribute's name") and for checksums (section
I), and gives no initial value anywhere: the text holds no `initval`, "initial value" or "seed" (searched in
`S/spec.txt`). lookup3.c line 260 says the initial value "can be any 4-byte value"; its usage note (line 272) starts the
first hash at 0. This part takes **0**, the same as part A (`hdf5/mod.rs` line 35, ADR 1211 source 2), and so agrees
with it. It is a reading, not a fact checked against a file written by the HDF5 library: **every test file of this part
is written by this part's own builder (on part A's) from the same specification as the reader; nothing here has been
read from a file written by the real HDF5 library.** That limits every check below to agreement between two readings of
one text by one agent. Part D looks for a public file as the independent check (ADR 1210 Addendum 1).

**The base gate run.** Run 49802544622 at c7260ba40, its four `gate-windows-latest-*` artifacts downloaded to
`S/base-run/` and read with `awk`: 8769 rows, 6847 ok, 1917 ignored, 5 FAILED:
`write_new_f998::n3_negative_control_a_shared_plain_write_is_read_partially` (shard 1),
`sa_beam_opt_ins_default_f672_bits::b_m_the_record_of_main` (shard 2),
`feature_registry_f1113::z3c_solid_files_accepted_and_no_violation` and
`feature_registry_f1112::z3c_solid_files_accepted_and_no_violation` (shard 3),
`rcfd_workspace::view::pictures::tests::u2_f1006_a_mesh_picture_is_drawn` (shard 4). This is the base failed set F0.

## Design

### Files

`crates/rcfd-io/src/hdf5/dense.rs` (its two functions' bodies and their helpers), `crates/rcfd-io/tests/hdf5_dense_f014.rs`,
`crates/rcfd-io/tests/hdf5_support/dense.rs`, the mutation patch `crates/rcfd-io/tests/hdf5_dense_f014.mutation.patch`,
this ADR and `docs/roadmap/proposals/1213-F-014.json`. Not `hdf5/mod.rs` (part A's), not `hdf5/chunk.rs` (part B's),
not `tests/hdf5_support/mod.rs` (used, not edited). The signatures of A's stubs are kept:
`links(file: &File, link_info: &[u8]) -> Result<Vec<Link>>` and
`attributes(file: &File, attribute_info: &[u8]) -> Result<Vec<Attribute>>`. Only `mod.rs`'s dense branches reach them,
and those returned an error before; nothing else changes its bytes.

### The reader (`hdf5/dense.rs`)

Errors are A's form, `hdf5: <what> (HDF5 File Format Specification 3.0, section <s>)`, through A's `err`, with every read
through A's bounds-checked `Cur`, `File::bytes` and `File::cur`. Each walk keeps a set of visited addresses and a depth
limit of 64, so a loop in a corrupted file is an error.

- **Link info (IV.A.2.c).** Version 0; flags; the maximum creation index (8 bytes) when bit 0; the fractal heap address;
  the name index B-tree address; the creation order index B-tree address when bit 1 (read as present on bit 1, the rule
  IV.A.2.v states for its own field). **Attribute info (IV.A.2.v).** Version 0; flags; the maximum creation index (2
  bytes) when bit 0; heap; name index B-tree; creation order B-tree when bit 1.
- **Order of the result.** When a creation order index is present (bit 1 and a defined address) the links or attributes
  are given in its order (ascending creation order); otherwise in the name index's order (ascending hash). The name index
  is always walked: every record's hash is compared with lookup3 (initial value 0) of the name decoded from the heap
  object (the link name of IV.A.2.g; the attribute name of IV.A.2.m without its terminating zero), and a mismatch is an
  error naming III.A.2. Records must ascend (hash for types 5 and 8, creation order for 6 and 9; equal hashes allowed),
  else an error. When both indexes exist their record counts must agree.
- **Heap objects.** A link object is decoded by A's `parse_link`, an attribute object by A's `parse_attribute` (the heap
  holds them in the message encodings, IV.A.2.c and IV.A.2.v). A type 8 or 9 record whose message flags have bit 1
  (shared) set is an error naming IV.A.2.
- **Version 2 B-trees (III.A.2).** Header `BTHD`, version 0, type (must be the one expected, else an error), node size
  (4), record size (2, must equal the type's: 11 for 5, 15 for 6, 17 for 8, 13 for 9, O+2L for 1), depth (2), split and
  merge percent, root address, records in the root (2), total records (L), checksum over the bytes before it. Leaf
  `BTLF`, internal `BTIN`: version 0, type equal to the header's, the records, and for an internal node at depth d the
  N+1 child pointers (address; number of records in the child in w1 bytes; the total of the child's subtree in w2 bytes
  when d > 1); then the checksum over the bytes before it, read directly after the last record or pointer (the layouts
  place it there; the rest of a node of "Node Size" is unused). Records are visited in order: child 0, record 0, child 1,
  ..., child N. The widths, from the field descriptions: maxrec(0) = (node size - 10) / record size (10 = signature,
  version, type, checksum); for d >= 1, maxrec(d) = (node size - 10 - p(d)) / (record size + p(d)) with
  p(d) = O + w1(d) + w2(d), w1(d) = bytes(maxrec(d-1)), w2(d) = bytes(T(d-1)) for d > 1 and 0 for d = 1, where
  T(0) = maxrec(0) and T(e) = T(e-1) * maxrec(e) ("Multiplying these two values together ... This process is continued
  up to any level"), and bytes(v) the least n >= 1 with v < 2^(8n). The number of records read from a child comes from
  its parent's pointer (the root's from the header); the sum over the whole tree must equal the header's total.
- **Fractal heap header (III.G).** `FRHP`, version 0 (else an error), heap ID length (2), I/O filters' encoded length (2;
  above 0 is a filtered heap: an error naming III.G, since filters are part B's), flags (1), maximum size of managed
  objects (4), next huge object ID (L), huge-object B-tree address (O), free space (L), free-space manager (O), managed
  space (L), allocated managed space (L), allocation iterator offset (L), managed objects (L), huge size (L), huge count
  (L), tiny size (L), tiny count (L), table width (2), starting block size (L), maximum direct block size (L), maximum
  heap size (2, in bits), starting rows (2), root block address (O), current rows (2), checksum over the bytes before it.
  Width, starting and maximum direct block sizes must be powers of two, the maximum not below the starting size, and the
  maximum heap size at most 64 bits; else an error.
- **Heap IDs.** Byte 0: version in bits 6-7 (must be 0), type in bits 4-5. Type 0 managed: offset in ceil(bits/8) bytes
  (bits the maximum heap size; "the minimum number of bytes necessary to encode the Maximum Heap Size value", read as the
  bytes of an offset below 2^bits, the rule the block offset field states), length in bytes(min(maximum direct block
  size, maximum managed object size)) bytes. Type 1 huge: directly accessed when the heap ID length is at least 1 + O +
  L (address O, length L in the ID; "whether the IDs for a heap are large enough to hold the object's retrieval
  information"), else indirectly accessed: the key is the ID's bytes after byte 0, at most L of them, little-endian,
  looked up in the type 1 B-tree (records address O, length L, ID L). Type 2 tiny: the normal form when the heap ID
  length is at most 18 (length = bits 0-3 + 1, data from byte 1), the extended form otherwise (length = (bits 0-3 << 8 |
  byte 1) + 1, data from byte 2). Type 3 is an error naming III.G.
- **The doubling table (III.G).** Width w, starting block size s; the blocks of row 0 and row 1 have size s, of row r > 1
  size s 2^(r-1); a row spans w times its block size, so rows 0 to r-1 span w s 2^(r-1) for r >= 1. Rows below
  maxd = log2(maximum direct block size) - log2(s) + 2 hold direct blocks, the rest indirect blocks. A root with 0 current
  rows is one direct block of size s at heap offset 0; otherwise the root is an indirect block of "current rows" rows
  at offset 0. An indirect block of n rows holds min(n, maxd) w direct block addresses and max(0, n - maxd) w indirect
  block addresses, then the checksum over the bytes before it (no filtered-size fields: the heap is unfiltered). **Two
  readings where the text does not close by itself:** (i) the spec's "N = K - (max_dblock_rows * Table Width)" with
  "K = MIN(nrows, max_dblock_rows) * Table Width" cannot be positive, so N is read as the count of the rows beyond maxd,
  (n - maxd) w; (ii) the spec's "nrows = (log2(iblock_size) - log2(<Starting Block Size>)) + 1" makes a child indirect
  block of rows 0 to nrows-1 span w s 2^(nrows-1), which equals the block size of the entry it fills only when w = 1
  (its own example, 1024 and 256, gives 3 rows spanning 1024 for w = 1 and 4096 for w = 4); so a child in an entry of
  block size b is read as having log2(b) - log2(w s) + 1 rows, the count for which its rows exactly fill the entry
  (b must be at least w s, else an error). Reading (ii) is registered as mutation M2.
- **Blocks.** A direct block: `FHDB`, version 0, heap header address (must equal the heap's), block offset
  (ceil(bits/8) bytes, must equal the offset the table gives), the checksum when the header's flag bit 1 is set, the
  object data. Its bytes on disk are exactly its block size ("The size of direct blocks on disk is exactly the size of
  the block in the doubling table"), so the block's bytes map one to one onto its range of the heap's address space,
  its prefix included; a managed object at heap offset o of length n lies at o - (block offset) in the block, wholly
  after the prefix and inside the block, else an error. **Reading (iii):** "This is the checksum for the direct block"
  is read as lookup3 (initial value 0) of the whole block with the 4 bytes of the checksum field taken as zero (the
  field cannot cover itself, and the block runs on after it). An indirect block: `FHIB`, version 0, heap header address,
  block offset (both checked), the addresses, the checksum. An undefined block address where an object points is an
  error.

Readings (i) to (iii), the hash's initial value and the B-tree width rule are where a file of the HDF5 library could
disagree with this reader; none can be checked here (ADR 1210, no independent implementation on this machine).

### The builder (`tests/hdf5_support/dense.rs`)

Written from the same sections, sharing no code with the reader; it uses part A's `W`, `Sizes`, `FileBuilder`, `ohdr_v2`,
`msg`, `kind`, the message encoders and `lookup3` (A's, initial value 0). It writes: the link info and attribute info
messages with every flag; a fractal heap from a list of objects and its parameters (width, starting and maximum direct
block sizes, maximum heap size, maximum managed object size, heap ID length, the direct-block checksum flag), placing
managed objects in heap-offset order block by block (an object never straddles two blocks) through as many root rows,
and child indirect blocks, as they need, objects above the managed limit as huge (directly accessed when the ID can
hold address and length, else through a type 1 B-tree), and objects that fit the ID as tiny; the header is reserved
first and written last, since its blocks name it. Version 2 B-trees of any type from sorted records and a node size,
of the least depth whose capacity holds them, nodes written children first. It reports the facts a test needs about what
it wrote (addresses, root rows, child indirect blocks, B-tree depths, checksummed ranges).

Fixtures (sizes of offsets and lengths O/L):

- **D1** superblock 2, O/L 8/8. The root group, version 2 header with attribute phase change values (8, 6), a group info
  message with link phase change values (8, 6), links dense with creation order tracked and indexed (types 5 and 6, one
  leaf each), its heap a single checksummed direct root block (starting size 1024, width 4); 12 links: 10 data sets of
  distinct values and types (fixed-point and floating-point, compact layout), one with a name of 300 characters (a
  2-byte name length), and one compact new-style subgroup holding one data set. The root has 11 dense attributes with
  creation order indexed (types 8 and 9), numeric and string, among them one of 64 f64 values (512 bytes of data) above
  the heap's maximum managed object size 256, so stored huge and indirectly accessed through a type 1 B-tree. The data
  set `d00` has 9 dense attributes without a creation order index (type 8 only). **D1c** the same tree written compact
  by part A's `write_tree` (superblock 2).
- **D2** superblock 2, O/L 8/8. The root group with 200 links `member_<i>` plus 0 to 6 further characters, each to its
  own compact scalar i64 data set of value 7i - 300, creation order tracked and indexed; its heap of width 2, starting
  block 256, maximum direct block 512, maximum heap size 32 bits, checksummed direct blocks: the links need a root
  indirect block with rows beyond maxd = 3, so at least one child indirect block (the builder's estimate: 5 root rows,
  4 child indirect blocks). Name index of node size 64 (depth at least 2), creation order index of node size 128.
  **D2c** the same tree compact.
- **D3** superblock 3, O/L 2/2. The root group with 4 dense links, of which those whose link message fits in 6 or 7
  bytes (names of 1 and 2 characters) are tiny objects and the others managed (heap ID length 7, maximum heap size 16
  bits, width 4, starting and maximum direct block 256, direct blocks **not** checksummed); 2 dense attributes without
  creation order, one managed and one of 16 f64 above the managed maximum 32, a directly accessed huge object (heap ID
  8 >= 1 + 2 + 2). **D3c** the same tree compact (superblock 3, O/L 2/2).

The expected reads are those of the compact twins through part A's reader (checked by A's own rows) and the
descriptions; a dense read is compared with its twin's by a printed dump: every path, its children in order, each
attribute's name, shape, datatype and bytes in order, each data set's shape, datatype and bytes. For an object whose
dense attributes or links have no creation order index (`d00`'s attributes in D1, all of D3) the dump lists them sorted
by name in both files, since the name index orders by hash.

## Checks

Tests in `crates/rcfd-io/tests/hdf5_dense_f014.rs`. Each prints its numbers and `met` or `MISSED` before its one
assertion. "Exact" is equality of every byte, name, shape and order: a reader of stored bits has no tolerance.

| Id | Clause | Check (test) | Fixture | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|---|
| C1 | c1, c2, c3, c4, c6 | `c1_dense_links_and_attributes_read_as_their_compact_form`: the dump of D1 equals the dump of D1c | D1, D1c | equal (exact) | the brief ("read the same as their compact form"); spec III.A.2, III.G, IV.A.2.c, IV.A.2.v | equal | 1 (exact) | code verification |
| C2 | c2, c4, c6, c8 | `c2_indirect_blocks_and_deep_btrees`: the dump of D2 equals that of D2c; the builder reports a root indirect block with at least one child indirect block and a name index of depth at least 2 | D2, D2c | equal; at least 1 child indirect block; depth at least 2 | the brief ("one fixture large enough to need an indirect block"); spec III.G, III.A.2 | equal; 4; 3 or more | 1 (exact) | code verification |
| C3 | c3, c6 | `c3_tiny_and_directly_accessed_huge_objects`: the dump of D3 equals that of D3c; the builder reports at least one tiny link and one directly accessed huge attribute | D3, D3c | equal; 1 and 1 at least | spec III.G (heap IDs) | equal | 1 (exact) | code verification |
| C4 | c5 | `c4_name_hashes_are_checked`: variants of D1: one type 5 record's hash plus 1; one type 8 record's hash plus 1; every type 5 hash computed with initial value 1 (checksums kept valid); `children()` or `attribute_names()` of the object each an `Err` holding `section III.A.2)` | D1 variants | 3 of 3 `Err` | spec III.A.2 (types 5 and 8: "the Jenkins' lookup3 checksum algorithm applied to the ... name"); the brief | 3 | 1 (exact) | code verification |
| C5 | c9 | `c5_refusals_where_dense_storage_is_parsed`: variants of D1, each opened (`File::from_bytes` is `Ok`: it does not read dense storage) and refused at the first call that parses the structure, `children()` or `attribute_names()` of the root: a filtered heap (I/O filters' encoded length 8) `III.G`; heap version 1 `III.G`; a heap ID of type 3 `III.G`; a B-tree header of type 8 where type 5 is expected `III.A.2`; a B-tree header total one too many `III.A.2`; a type 8 record with message flag bit 1 `IV.A.2`; a leaf node of version 1 `III.A.2` | D1 variants | 7 of 7: open `Ok`, the call an `Err` holding `section <s>)` | ADR 1210 part A ("an error that names the feature and the specification section"); ADR 1210 Addendum 1 item 4 | 7 | 1 (exact) | code verification |
| N1 | c9 | `n1_every_truncation_is_an_error_without_a_panic`: every prefix of D1 and D3 (plain: each an `Err` at open or in the walk), and every prefix of D1, D2 and D3 with its end-of-file address set to its length and its superblock checksum written again, opened and walked under `catch_unwind` (D1, D3: the full dump; D2: the root's `children()` and `attribute_names()`) | D1, D2, D3 | 0 panics; every plain prefix an `Err` | ADR 1210 part A ("never a panic"); ADR 1211 Amendment 1 item 2 (the second set) | 0; all | 1 (exact) | code verification |
| N2 | c7, c9 | `n2_every_corrupted_byte_is_handled`: every byte of D1, D2 and D3 inverted (xor 0xff), opened and walked as in N1 under `catch_unwind`; every inverted byte inside a range the builder reports as covered by a checksum of this part's structures (`FRHP`, `FHIB`, checksummed `FHDB`, `BTHD`, `BTLF`, `BTIN`) gives an `Err` | D1, D2, D3 | 0 panics; every such inversion an `Err` | the brief ("Checksums of these structures are checked and a mismatch is an error"); spec I | 0; all | 1 (exact) | code verification |
| S1 | c8 | `s1_dense_builder_bytes_match_the_specification`: at the addresses the builder reports, D1 holds `FRHP`, `FHDB`, `BTHD`, `BTLF` each followed by version 0, the `BTHD` type bytes 5, 6, 8, 9 and 1 at offset 5; D2 holds `FHIB` and `BTIN`; the first byte of a managed ID is 0x00, of a huge ID 0x10, of a tiny ID 0x2N with N its length less one; each type 5 record's hash in D1 equals A's `lookup3` of the name with initial value 0 | D1, D2, D3 | every byte equal | spec III.A.2, III.G (signature and ID fields) | equal | 1 (exact) | code verification |
| U1 | c10 | `git diff --stat B..H` (H the head of the registered run) names no file outside this part's owned files; `hdf5/mod.rs`, `hdf5/chunk.rs`, `tests/hdf5_support/mod.rs`, `exodus.rs`, `fluent.rs`, `registry.rs`, `w27c_registry.rs`, `baseline_hashes.rs` and every golden unchanged | B, H | 0 files outside the list | rule 3; the brief | 0 | 1 (exact) | unchanged default output |
| L1 | rule 7 | `cargo fmt -p rcfd-io --check`; `cargo clippy -p rcfd-io --all-targets -- -D warnings`; `cargo test -p rcfd-io --release --lib`; `cargo test -p rcfd-io --release --test hdf5_dense_f014` | local, H | exit status 0 each | rule 7 | 0 | 1 (exact) | code verification |
| G1 | all | The registered run: one full gate on GitHub, `gate/f014-hdf5-dense`, windows-latest, shards 4, on H | run | every test of `hdf5_dense_f014` in its `times.tsv` as ok; its failed set holds no test outside F0 (the five above) | the brief, task 4 | all ok; within F0 | 1 (exact) | code verification |

A failed test of G1 outside F0 is this work's miss until shown otherwise, with the evidence (the brief). Main has moved
past c7260ba40; a failure in a file this work did not change is reported with its log lines, still as a miss of G1.
`baseline_hashes` is not run: no shared solver file is touched. `docs_site` is run by the gate; the links of this ADR
were checked by a script against the files they name before the commit.

## Negative controls and mutations (rule 16)

C4, C5, N1 and N2 are the negative controls. Mutations, each on a scratch copy of the head in S, each run against the
one test named (all in `hdf5/dense.rs`):

| Id | Mutation | Test expected to fail |
|---|---|---|
| M1 | the comparison of a record's hash with lookup3 of the name removed | `c4_name_hashes_are_checked` |
| M2 | a child indirect block's rows by the specification's literal formula, log2(b) - log2(s) + 1 (reading ii undone) | `c2_indirect_blocks_and_deep_btrees` |
| M3 | the creation order index ignored (always the name index's order) | `c1_dense_links_and_attributes_read_as_their_compact_form` |
| M4 | the direct block checksum not verified | `n2_every_corrupted_byte_is_handled` |
| M5 | the subtree-total field of child pointers never read (w2 taken as 0 at every depth) | `c2_indirect_blocks_and_deep_btrees` |
| M6 | a tiny object's length taken without the +1 | `c3_tiny_and_directly_accessed_huge_objects` |
| M7 | a managed object taken at its heap offset from the block's start, without subtracting the block offset | `c2_indirect_blocks_and_deep_btrees` |

M2 is committed as `crates/rcfd-io/tests/hdf5_dense_f014.mutation.patch`, its first line
`# expect-fail: cargo test -p rcfd-io --release --target-dir target/mutation --test hdf5_dense_f014 -- c2_indirect_blocks_and_deep_btrees`.

## Decision rule

Done for this part if every row C1 to C5, N1, N2, S1, U1, L1 and G1 holds in the registered gate run (G1) and the local
runs, with no amendment, the defaults are bit-identical (U1) and every mutation M1 to M7 is caught by the test named;
partial otherwise. F-014 stays partial in any case: this part delivers no mesh reader. The proposal file says what
F-014 still lacks after this part: chunked storage and filters (part B, ADR 1212), the CGNS reader (part D, ADR 1214),
the export (part E, ADR 1216, F-103's), and a file written by an independent HDF5 implementation.

## Not covered

Filtered fractal heaps and filtered huge objects (huge B-tree types 2 and 4: an error, they need part B's filters);
heap free-space managers (III.H, only for writing); shared object header messages and the shared message table (III.I);
links of dense groups followed beyond hard links (soft and external links are listed and refused when followed, as A
does); a by-name lookup through the hash index in `Object::child` (A's `child` scans the list `dense::links` returns;
changing it is a line of `mod.rs`, see the open question); writing. Agreement with a file of the HDF5 library (the
hash's and checksums' initial value, readings i to iii, the B-tree width rule): not checkable here. No case key, no
Studio inventory row. Per the brief, no docs page is edited: the HDF5 section of `docs/interchange-formats.md` (part A's)
should gain one paragraph: "Dense groups and attributes (fractal heap, version 2 B-trees of types 1, 5, 6, 8 and 9,
names checked against their lookup3 hash) are read (ADR 1213); filtered heaps are refused."

## Open questions for the maintainer

1. `Object::child` in part A's `mod.rs` finds a name by scanning every link; with dense storage it could instead look the
   name's hash up in the type 5 index (lines 870-871 of `hdf5/mod.rs` at B). Leave the scan (a), or let part A's owner
   change those lines to a hash lookup (b)? Recommended: (a); the scan is correct, and a group of CGNS nodes holds few
   links. Taken on the maintainer's standing instruction of 2026-11-11 (take the recommendation): no change.

## Amendment 1 (2026-12-16), after the local run of L1 and before its correction

L1 was run once on cb395fa26 (log `S/l1.log`): `cargo fmt -p rcfd-io --check` exit 0; `cargo test -p rcfd-io --release
--lib` exit 0 (40 of 40); `cargo clippy -p rcfd-io --all-targets -- -D warnings` **exit 101**, three errors in
`tests/hdf5_dense_f014.rs`: `clippy::unnecessary_cast` (line 90, `k as i32` where `k` is already `i32`) and
`clippy::type_complexity` (lines 608 and 645, the fixture arrays of N1 and N2); `cargo test -p rcfd-io --release --test
hdf5_dense_f014` **exit 101**, 7 of 8: C1, C2, C3, C5, N1, N2 and S1 met, **C4 missed (2 of 3 refused)**. **L1 and C4
are missed as registered and stay missed**: by the decision rule this part is partial whatever G1 gives.

Diagnosis of C4. D1's root has **11** links, not the 12 the registration's fixture text says: the name of 300
characters is one of the 10 data sets, not a further link (C5's own output shows it: "the B-tree ... holds 11 records,
its header says 12"). The first case of C4 adds 1 to the u32 at `leaf + 6 + 11 * 11`, the place of a twelfth record,
which in an 11-record leaf is the leaf's checksum field; `resum` then writes the checksum again, so the file is
unchanged and reads without an error. The reader was never given a wrong hash in that case: a defect of the test's
set-up, not of the reader. The other two cases (a type 8 hash plus 1; every type 5 hash with initial value 1) were
refused naming III.A.2.

Corrections, committed after this amendment, before any further run:

1. Clippy: the cast removed (`0..=k`), and the two fixture array types named by a `type` alias. No behaviour changes.
2. C4: the test `c4_name_hashes_are_checked` stays unchanged as an ignored record (rule 2, "the old test stays as an
   ignored record"), its ignore reason naming this amendment. A corrected test
   `c4b_name_hashes_are_checked_corrected` runs the same three cases with the same limit (3 of 3 `Err` holding
   `section III.A.2)`), the record index of the first case taken from D1's tree (the last of its links) instead of a
   written 12. It is row C4b of G1 and of the local run below.
3. M1 is run against `c4b_name_hashes_are_checked_corrected` instead of the ignored test.

After the corrections: clippy and fmt are run once on the corrected head and reported beside the miss, and C4b is run
once; these are records of the corrected code, not replacements of L1 or C4.

## Amendment 2 (2026-12-16), after the corrected head did not compile

The corrections of Amendment 1 were committed as d61963c40; on it `cargo fmt -p rcfd-io --check` gave exit 0 and
`cargo clippy -p rcfd-io --all-targets -- -D warnings` exit 101 with one compile error, E0689 at
`tests/hdf5_dense_f014.rs:90` (removing the cast left `k`'s integer type ambiguous, so `to_le_bytes` could not be
called); C4b could not be built and did not run (log `S/l1b.log`). Correction, committed after this amendment: the
closure's argument is typed `|i: i32|`. Nothing else changes; clippy, fmt and C4b are then run once on that head, as
Amendment 1 says.

## Addendum 1: results (2026-12-16), local runs; G1 follows in Addendum 2

| Check | Limit | Measured | Met |
|---|---|---|---|
| C1 | D1 dump equals D1c's | equal, 44 lines each (D1 10576 bytes; links heap a direct root block; root attributes 10 managed, 1 huge indirectly accessed) | met |
| C2 | equal; at least 1 child indirect block; name index depth at least 2 | equal, 401 lines; 5 root rows, 4 child indirect blocks, 24 direct blocks; name index depth 4, creation order index depth 3 | met |
| C3 | equal; at least 1 tiny link, 1 directly accessed huge attribute | equal; links tiny, tiny, managed, managed; attributes managed, huge direct | met |
| C4 | 3 of 3 refused naming III.A.2 | 2 of 3 (set-up defect, Amendment 1) | **missed** |
| C4b | 3 of 3 refused naming III.A.2 (Amendment 1) | 3 of 3, on 2ae107571 | met |
| C5 | 7 of 7: open `Ok`, refused at the parsing call naming its section | 7 of 7 | met |
| N1 | 0 panics; every plain prefix an `Err` | 41200 prefixes (D1 10576, D2 29248, D3 1376), 0 panics, 0 plain prefixes read | met |
| N2 | 0 panics; every inversion in a checksummed range of this part an `Err` | 41200 inversions, 0 panics; 22132 bytes in such ranges, 0 read without an error | met |
| S1 | every byte equal | 0 mismatches | met |
| U1 | no file outside the owned list | `git diff --stat 162f28930..2ae107571`: 5 files, all owned (`hdf5/dense.rs`, the test, its patch, `hdf5_support/dense.rs`, this ADR); `mod.rs`, `chunk.rs`, `hdf5_support/mod.rs`, `exodus.rs`, `fluent.rs`, `registry.rs`, `w27c_registry.rs`, `baseline_hashes.rs` unchanged; no golden touched | met |
| L1 | exit 0 each, on the head of the run | cb395fa26: fmt 0, `--lib` 0 (40 of 40), clippy 101, test file 101 (C4) | **missed** |

Records of the corrected code, not replacements (Amendments 1 and 2): on d61963c40 clippy 101 (E0689, did not compile);
on 2ae107571 fmt 0, clippy 0, C4b 3 of 3.

Mutations, each on a scratch copy of 2ae107571 (`S/mut/tree`, log `S/mutations.log`), each against its one test:
M1 caught by `c4b_name_hashes_are_checked_corrected` (moved from C4 by Amendment 1); M2 caught by
`c2_indirect_blocks_and_deep_btrees` (the dense read fails: 0 dump lines); M3 caught by
`c1_dense_links_and_attributes_read_as_their_compact_form` (order differs); M4 caught by
`n2_every_corrupted_byte_is_handled` (7645 checksummed bytes read without an error); M5 and M7 caught by
`c2_indirect_blocks_and_deep_btrees`; M6 caught by `c3_tiny_and_directly_accessed_huge_objects`. 7 of 7 caught.

Deviations: the fixture text of the registration says D1 has 12 links; it has 11 (Amendment 1). The test C4 is kept as
an ignored record (`#[ignore]` with a reason naming Amendment 1), the form rule 2 gives a defective set-up; no other
test is ignored. Not run: `baseline_hashes` (no shared solver file), `docs_site` (the gate runs it).

Actual size: partial; 0; 0; 1; about 140000 bytes read.

Decision by the registered rule: **partial**: L1 and C4 missed as registered (Amendment 1), whatever G1 gives.

### For the lead: roadmap entries

> F-014 status: partial.

> F-014 note: ADR 1213, 2026-12-16, partial (part C of ADR 1210; L1 and C4 missed and corrected by amendment): rcfd_io::hdf5 reads dense groups and attributes (fractal heap with direct and indirect blocks, managed, tiny and huge objects, version 2 B-trees of types 1, 5, 6, 8 and 9, name hashes checked) the same as their compact twins on three byte-built fixtures, no panic on 41200 truncations and 41200 corruptions.

> F-014 gap: The CGNS unstructured reader is not built (ADR 1214); its HDF5 layer reads groups (compact and dense), attributes, compact and contiguous data (ADRs 1211, 1213) but not chunked or filtered data (ADR 1212). No file written by the HDF5 library was read, so lookup3's initial value 0 and three readings of III.G are unconfirmed. The OpenFOAM and Fluent readers are tested only on hand-built meshes, not third-party sample files.

The same entries are in `docs/roadmap/proposals/1213-F-014.json`, checked with
`python scripts/roadmap_proposals.py check --start 1209` ("F-014: partial -> partial; gap set; note + 405 characters").

## Addendum 2: G1 (2026-12-17)

Run 49915478180 on `gate/f014-hdf5-dense` at fa99aecc4, windows-latest, shards 4, conclusion failure: fmt and clippy
passed in every shard; only the test step of shard 3 failed. Its `times.tsv` files hold 8909 rows: 6971 ok, 1937
ignored, 1 FAILED. Every test of `hdf5_dense_f014` is ok (c1, c2, c3, c4b, c5, n1, n2, s1; c4 ignored as Amendment 1
says); none of the five tests of F0 failed. The one failed test is outside F0:
`hdf5_core_f014::c8_unsupported_features_are_errors_naming_the_section` (part A's, ADR 1211), 11 of 13: its cases
"dense links" and "dense attributes" expect the error of the stub this part replaced (sections IV.A.2.c and IV.A.2.v,
"ADR 1213"); with the stub gone the reader reads the link info and attribute info messages, follows A's fixture's heap
address 8, finds no heap there and answers "hdf5: no FRHP signature at 8 (... section III.G)". **G1 is missed**, a miss
of this work: replacing the stub changes what that existing test asserts. My local checks missed it because L1 ran only
this part's test file and the `--lib` tests, not `hdf5_core_f014`, the existing test file that exercises the code I
changed (rule 7 names such files; the registration did not). Making it pass needs either an edit of part A's existing
test (not mine to make, rule 2) or an error text in this part that names IV.A.2.c and ADR 1213 for a heap that is not
there (a change of behaviour made to fit a test); neither is made. Stopped and reported (open question 2). The flaky
tests of main the lead named (`runner_w47b::s1_concurrency_never_exceeds_max_runs`,
`w49j_warnings::ls_cli_sv301_comes_from_the_settled_step`) did not fail. `gate/f014-hdf5-dense` deleted from origin
after this run was read.

Decision by the registered rule: **partial** (L1, C4 and G1 missed).

## Open questions for the maintainer (2)

2. Part A's test `hdf5_core_f014::c8` asserts that dense links and dense attributes are refused by the stub (sections
   IV.A.2.c, IV.A.2.v, text "ADR 1213"); this part replaces the stub, so those two of its 13 cases fail. Options: (a)
   approve an edit of A's test so that those two cases expect what a dense read of A's fixture now gives (an error
   naming III.G, since the fixture points at no heap) or move them to a feature still refused, such as a filtered heap;
   (b) keep A's test as it is and mark those two cases as a known miss of ADR 1213; (c) make this part's error name the
   message section too. Recommended: (a); the cases tested a stub that ADR 1210 planned to replace, and (c) would shape
   the reader's text to a stale test.
