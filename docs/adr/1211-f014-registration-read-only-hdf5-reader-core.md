# ADR 1211: F-014 registration: a read-only HDF5 reader, core (part A of ADR 1210)

Status: **REGISTERED 2026-12-16, written before any code of F-014 and before any run of its checks.** What was done
before this text: reading (below), the download of two public sources into the scratch folder, and the reading of the
base gate run's `times.tsv` files with `awk`. No library or test code of this part is written and no check was run.
Results go in addenda at the end; nothing above them is changed after a run.

Written by Claude Opus 5.5 (`claude-opus-5-5`), a background agent started by the controller of ADR 1210. It answers
the brief `docs/adr/briefs/f014-hdf5-core.md` ([the brief](briefs/f014-hdf5-core.md)) and follows
`docs/process/agent-rules.md` ([the rules](../process/agent-rules.md)), version 6. Part A of
[ADR 1210](1210-cgns-and-hdf5-reading-and-export-scoping-record.md). Branch `f014-hdf5-core`, at the brief's commit
89a688917 (`89a688917220533a53e5e1e7fe14c430444d7550`), the base B of every comparison below. Scratch folder
`E:/projects/cfd/w49i-work/f014-hdf5-core-scratch` (S below).

Size (agent): done; 0; 0; 0; 230000

## The item and this part

F-014 (partial), acceptance, read from `docs/roadmap.json` by a script: "Each reader loads a sample mesh and passes
F-011; round trip to internal format". Its gap: the CGNS unstructured reader is not built (HDF5-based, needs an HDF5
reader); the OpenFOAM and Fluent readers are tested only on hand-built meshes. This part builds no mesh reader and so
meets no clause of that acceptance by itself: it delivers the HDF5 layer that part D (ADR 1214, the CGNS reader) reads
through. Its own clauses are those of part A in ADR 1210 and the brief, numbered here:

- **a1** superblock versions 0 to 3, the superblock found at byte 0, 512, 1024, ...;
- **a2** object headers version 1 and 2, with continuation blocks;
- **a3** old-style groups: symbol table message, version 1 B-tree of type 0, local heap, symbol table nodes;
- **a4** new-style compact groups: link info and link messages;
- **a5** the dataspace message (scalar and simple);
- **a6** the datatype message: fixed-point and floating-point of 1, 2, 4 and 8 bytes in either byte order, fixed-length
  strings;
- **a7** the data layout message with compact and contiguous storage;
- **a8** attribute messages versions 1 to 3 held in the object header;
- **a9** a path API: open from bytes, walk groups by name, list children, read an attribute, read a data set as f64,
  i64 or raw bytes with its shape;
- **a10** `hdf5/chunk.rs` and `hdf5/dense.rs` as one-function stubs returning an error that names the feature, reached
  from call sites in `mod.rs` that parts B and C need not touch;
- **a11** anything not covered is an error naming the feature and the specification section, never a panic, never
  silent garbage; every offset and length read from the file is bounds-checked (negative controls on truncated and
  corrupted bytes);
- **a12** fixtures written byte by byte from the specification by a general builder `tests/hdf5_support/mod.rs`, in
  superblock 0 (old-style groups) and superblock 2 or 3 (new-style groups); a check of the builder against the
  specification's own byte values, independent of the reader;
- **a13** defaults unchanged: the Exodus, Fluent and registry refusals of HDF5 files keep their bytes and messages.

## What was read

`AGENTS.md`, the rules (version 6), ADR 1210 and the brief, each in full, before any other work. Of the repository:
`crates/rcfd-io/src/lib.rs` lines 1 to 80, `crates/rcfd-io/Cargo.toml`, `crates/rcfd-io/src/exodus.rs` lines 20 to 30
and 420 to 432 (the signature constant and search, which this part does not touch), `crates/rcfd-core/src/error.rs`
lines 11 to 36 (`Error::Io` is the variant the readers use), `crates/rcfd-io/tests/exodus_f1036.rs` lines 1 to 30 and
`exodus_f1036.mutation.patch` lines 1 to 12 (the form of a test header and of a committed mutation),
`scripts/process_report.py` lines 485 to 600 (what it reads in a registration), `.github/workflows/gate.yml` lines 1 to
60 and 235 to 265, ADR 1143 lines 1 to 150 and its proposal file (the form), the entry of F-014 in `docs/roadmap.json`
(by a script), the headings of `docs/interchange-formats.md`.

**Sources (rule 4), opened and read in this conversation.**

1. *HDF5 File Format Specification Version 3.0*, The HDF Group, the page
   `https://support.hdfgroup.org/documentation/hdf5/latest/_f_m_t3.html` ("Last Updated on 2026-12-15"; the address the
   brief names, `docs.hdfgroup.org/hdf5/develop/_f_m_t3.html`, answers 404 now). Saved as HTML in `S/dl-spec/` and as
   text `S/spec.txt` by a 20-line standard-library script `S/tools/h2t.py`. Sections read in full: I and I.A (field
   sizes; all metadata little-endian; "All checksums used in the format are computed with the Jenkins' lookup3
   algorithm"), II.A (superblock versions 0 to 3), III.A.1 (version 1 B-trees), III.B (symbol table nodes), III.C
   (symbol table entry), III.D (local heaps), IV.A.1.a and IV.A.1.b (object header prefixes version 1 and 2), IV.A.2
   (shared message encodings), IV.A.2.b (dataspace), IV.A.2.c (link info), IV.A.2.d up to the compound class (datatype
   classes 0 to 5), IV.A.2.g (link), IV.A.2.i (data layout, versions 1 to 4), IV.A.2.k (group info), IV.A.2.m
   (attribute, versions 1 to 3), IV.A.2.q (continuation), IV.A.2.r (symbol table message), IV.A.2.s, IV.A.2.t, IV.A.2.u,
   IV.A.2.v (attribute info), IV.B (data storage, C order), V (undefined address: all bits set).
2. *lookup3.c*, Bob Jenkins, May 2006, public domain (`http://burtleburtle.net/bob/c/lookup3.c`, saved as
   `S/dl-lookup3/lookup3.c.txt`): lines 68 (`rot`), 114 to 122 (`mix`), 149 to 158 (`final`), 255 to 290 and 410 to 449
   (`hashlittle`, its byte-wise path and the last-block switch, which returns `c` without `final` for length 0), and the
   self-test values of lines 973 to 987: `hashlittle("Four score and seven years ago", 30, 0) = 0x17770551`, with
   initial value 1 `0xcd628161`; `hashlittle2("", 0)` gives `c = 0xdeadbeef` for the zero seeds. This is the
   algorithm's own publication, not HDF5 code. The specification names the algorithm but not its initial value; this
   part takes 0, the initial value of the first hash in Jenkins' usage note (lookup3.c line 272,
   `for (i=0, h=0; i<n; ++i) h = hashlittle( k[i], len[i], h);`). Whether a file written by the HDF5 library agrees is
   not checked here (no such file and no independent implementation on this machine, ADR 1210); a disagreement would
   show as a checksum error on every version 2 superblock and version 2 object header of such a file.

No vendor documentation, no HDF5 or CGNS library source code, no HDF5 C library. The specification gives no worked
example of a file with its bytes; the byte values it gives are the format signature table of II.A
(`89 48 44 46 0d 0a 1a 0a`), the ASCII signatures `TREE`, `SNOD`, `HEAP`, `OHDR`, `OCHK` and the undefined address of
V. Check S1 below uses those, at offsets taken from the layout tables by hand.

**The base gate run.** Run 49802544622 at c7260ba40 (the brief): its four `gate-windows-latest-*` artifacts downloaded
to `S/base-run/`; their `times.tsv` hold 8769 rows: 6847 ok, 1917 ignored, 5 FAILED:
`write_new_f998::n3_negative_control_a_shared_plain_write_is_read_partially` (shard 1),
`sa_beam_opt_ins_default_f672_bits::b_m_the_record_of_main` (shard 2),
`feature_registry_f1113::z3c_solid_files_accepted_and_no_violation` and
`feature_registry_f1112::z3c_solid_files_accepted_and_no_violation` (shard 3),
`rcfd_workspace::view::pictures::tests::u2_f1006_a_mesh_picture_is_drawn` (shard 4). This is the base failed set F0.

## Design

### Files

`crates/rcfd-io/src/hdf5/mod.rs` (the reader), `hdf5/chunk.rs` and `hdf5/dense.rs` (stubs), the line `pub mod hdf5;`
and one line of the module list in the doc comment of `crates/rcfd-io/src/lib.rs`. Tests in
`crates/rcfd-io/tests/hdf5_core_f014.rs`, the builder in `crates/rcfd-io/tests/hdf5_support/mod.rs`. No new crate, no
unsafe code, no change to any other file of the crate. Nothing calls the module yet: no existing path reaches it, so
every existing output keeps its bytes by construction (check U1).

### The reader (`hdf5/mod.rs`)

Every error is `rcfd_core::Error::Io("hdf5: <what> (HDF5 File Format Specification 3.0, section <s>)")`. All reads go
through one bounds-checked accessor: an address and a length are added with overflow checks and compared with the
file's length before any slice is taken; every count read from the file that sizes an allocation is first bounded by
the bytes that could hold it (an element count times the element size must not exceed the bytes of the storage, which
lie inside the file). Walks over B-trees and continuation chains carry a visited set of addresses and a depth limit of
64, so a cycle in a corrupted file is an error, not a loop.

- **Superblock (II.A).** The signature is searched at 0, 512, 1024, ... The offset where it is found is the base address
  of every other address (II.A, "Base Address": when the stored base does not match the superblock's offset the
  contents are taken as moved). Versions 0 and 1: sizes of offsets and lengths (each 2, 4 or 8), the root group symbol
  table entry (III.C); version 1 has the 4 bytes of "Indexed Storage Internal Node K" and its reserved field before the
  base address. Versions 2 and 3: the root object header address, and the checksum over the bytes before it (lookup3,
  initial value 0) is verified. The end-of-file address must not lie beyond the file ("used to determine whether a file
  has been accidentally truncated"): a shorter file is an error. Version 4 or more is an error naming II.A. The
  superblock extension (II.C) holds only optional metadata and is not read.
- **Object headers (IV.A.1).** Version 1: version 1, reserved, message count (2 bytes), reference count (4), header size
  (4), 4 reserved bytes; then messages of type (2), size (2), flags (1), 3 reserved bytes and the data padded to a
  multiple of 8. Version 2: `OHDR`, version 2, flags, the four times if bit 5, the two attribute phase values if bit 4,
  the size of chunk 0 in 1, 2, 4 or 8 bytes by bits 0-1; messages of type (1), size (2), flags (1) and a 2-byte creation
  order if bit 2; a gap smaller than a message prefix is skipped; the checksum after the chunk is verified. Continuation
  messages (IV.A.2.q, type 0x10: an address and a length) are followed: version 1 blocks are plain message lists,
  version 2 blocks begin `OCHK` and end with a checksum over the block before it. A message with flag bit 1 (shared)
  is an error naming IV.A.2. An unknown message type is ignored, unless its flag bit 7 is set ("should always fail to
  open this object if it does not understand the message's type"), which is an error.
- **Old-style groups (III.A.1, III.B, III.C, III.D, IV.A.2.r).** The symbol table message gives the B-tree and the local
  heap. A B-tree node: `TREE`, type (must be 0), level, entries used N, left and right siblings, then N+1 keys of the
  size of lengths interleaved with N child addresses. A node of level > 0 points to nodes of level one less; a node of
  level 0 points to symbol table nodes: `SNOD`, version 1, reserved, the number of symbols, then that many entries
  (name offset, object header address, cache type (4), reserved (4), 16 bytes of scratch-pad). The local heap: `HEAP`,
  version 0, reserved (3), data segment size, free-list offset, data segment address; a name is the bytes from its
  offset to the first zero inside the segment. Cache type 2 (a symbolic link) is listed among the children and is an
  error when followed.
- **New-style compact groups (IV.A.2.c, IV.A.2.g).** A link info message whose fractal heap address is undefined means
  compact storage: the children are the link messages of the header (version 1, flags, the optional link type, creation
  order and character set, the name length in 1, 2, 4 or 8 bytes, the name, the address of a hard link). A defined
  fractal heap address calls `dense::links` (below). A soft or external link is listed and is an error when followed.
- **Dataspace (IV.A.2.b).** Versions 1 (with its 5 reserved bytes; rank 0 is scalar) and 2 (type 0 scalar, 1 simple,
  2 null). Maximum sizes are skipped; permutation indices (version 1, flag bit 1) are an error naming IV.A.2.b. The shape
  is the list of dimension sizes; the element count is their product, checked for overflow.
- **Datatype (IV.A.2.d).** Class 0, fixed-point: byte order bit 0, signed bit 3, bit offset and precision; the value is
  taken from the element's bytes in its order, shifted right by the offset, masked to the precision and sign-extended
  when signed; sizes 1, 2, 4, 8. Class 1, floating-point: byte order from bits 0 and 6 (VAX order is an error), sign
  location, exponent location and size, mantissa location and size, exponent bias; mantissa normalization 2 (implied
  leading bit) only, others an error. A value is decoded from these fields as `(-1)^s (1 + m/2^M) 2^(e-bias)` for
  `0 < e < 2^E - 1`, `(-1)^s (m/2^M) 2^(1-bias)` for `e = 0`, and infinity or NaN for `e = 2^E - 1`, with the power of two
  formed exactly from bits, so a 4- or 8-byte IEEE value converts to the same f64 as `f32::from_bits`/`f64::from_bits`
  (checked in C4). Sizes 1, 2, 4, 8. Class 3, string: padding type 0 (null terminate), 1 (null pad), 2 (space pad);
  character set ASCII or UTF-8; a value is cut at the first zero (types 0 and 1) or has trailing spaces removed (type
  2). Every other class (time, bit field, opaque, compound, reference, enumerated, variable-length, array, complex) is an
  error naming the class and IV.A.2.d.
- **Data layout (IV.A.2.i).** Versions 1 and 2: dimensionality, class, 5 reserved bytes, the data address unless compact,
  4-byte dimension sizes, the 4-byte compact data size and the data when compact. Versions 3 and 4: class 0 compact
  (2-byte size and the data), class 1 contiguous (address and size). An undefined contiguous address (storage not
  allocated) is an error naming IV.A.2.i and the fill value message IV.A.2.f. Class 2 (chunked) in any version calls
  `chunk::read` (below); class 3 (virtual) is an error. A data set with an external data files message (IV.A.2.h) is an
  error naming it. The bytes read are exactly element count times element size; fewer stored bytes are an error.
- **Attributes (IV.A.2.m).** Version 1: name, datatype and dataspace each padded to a multiple of 8; versions 2 and 3:
  not padded, version 3 with the name's character set byte. Flag bits 0 or 1 (shared datatype or dataspace) are an
  error. An attribute info message (IV.A.2.v) with a defined fractal heap address calls `dense::attributes`.
- **Path API.** `File::from_bytes(Vec<u8>)`, `File::open(path)`, `File::root()`, `File::object(path)` (components split
  on `/`), on an `Object`: `is_group`, `is_dataset`, `children()` (names in stored order: B-tree order for old-style
  groups, message order for compact groups), `child(name)`, `attribute_names()`, `attribute(name)`, `read()`. Both
  `attribute` and `read` give a `Value` with `shape()`, `bytes()` (the raw element bytes in C order), `to_f64()`,
  `to_i64()` and `to_strings()`. Conversions are exact or refused: `to_i64` of a floating-point value or of an unsigned
  value above `i64::MAX` is an error; `to_f64` of an integer whose magnitude exceeds 2^53 is an error; `to_strings` of a
  number is an error.

### The stubs (a10)

`hdf5/chunk.rs`: `pub(crate) fn read(file: &File, layout: &ChunkedLayout) -> Result<Vec<u8>>`, where
`ChunkedLayout { message, shape, element_size, filters }` carries the whole layout message bytes, the data set's shape,
its element size and the filter pipeline message bytes if the header has one (type 0x0B). The stub returns
"hdf5: chunked storage is not supported yet (HDF5 File Format Specification 3.0, section IV.A.2.i; ADR 1212)".
`hdf5/dense.rs`: `pub(crate) fn links(file: &File, link_info: &[u8]) -> Result<Vec<Link>>` and
`pub(crate) fn attributes(file: &File, attribute_info: &[u8]) -> Result<Vec<Attribute>>`, both returning an error naming
dense storage, IV.A.2.c or IV.A.2.v and ADR 1213. `mod.rs` gives them, `pub(crate)`: the bounds-checked accessors of
`File`, the decoding of a link message and of an attribute message, and `lookup3`. Parts B and C replace the bodies of
these files and do not touch `mod.rs`. (ADR 1210 names "one-function stubs"; `dense.rs` has two functions because two
call sites reach dense storage, links and attributes.)

### The builder (`tests/hdf5_support/mod.rs`, a12)

General and documented field by field with its section: a `Sizes { offsets, lengths }`; encoders of each message body
(dataspace versions 1 and 2, datatype classes 0, 1 and 3 with every field a parameter, layout versions 1 to 4 compact
and contiguous and a chunked stub body, attribute versions 1 to 3, link info, link (hard, soft), symbol table,
continuation, group info, and a raw message of any type and flags); object header writers of version 1 (8-byte
alignment) and version 2 (`OHDR`, every optional field selectable, creation order, a gap, the checksum) with the
messages split into a first chunk and continuation blocks at a given index; local heap, symbol table node and version 1
B-tree node writers; an old-style group writer that spreads its entries over several symbol table nodes under a
two-level B-tree; superblocks of versions 0 to 3; `lookup3` (its own implementation, separate from the reader's); and a
`FileBuilder` that appends blocks at 8-byte aligned addresses, reserves the superblock and writes it last, with an
optional user block (the superblock at byte 512). A fixture is a tree description (groups, data sets with type, shape,
values, layout, attributes) written by the builder in either style; the expected result of a read is printed from that
description, not from the reader.

Fixtures: **X0** superblock 0, offsets and lengths 8, version 1 headers, old-style groups, the root's B-tree of two
levels over three symbol table nodes, the root's header split by a continuation; **X1** superblock 1, offsets and
lengths 4; **X2** superblock 2, offsets and lengths 8, version 2 headers, compact new-style groups, a continuation
(`OCHK`), creation order and times stored; **X3** superblock 3, offsets 4 and lengths 8; **X0u** X0 behind a 512-byte
user block. X0 to X3 hold one tree T: nested groups three deep; data sets of every fixed-point width 1, 2, 4, 8, signed
and unsigned, little- and big-endian; floating-point of 1 byte (sign at bit 7, exponent at bit 3 of 4 bits, mantissa
at bit 0 of 3 bits, bias 7), 2, 4 and 8 bytes in both byte orders, with values exactly representable in each (signed
zero, a subnormal, the largest finite value); fixed-length strings of the three padding types; a scalar, a
one-dimensional and a three-dimensional data set; compact and contiguous layouts of layout versions 1 to 4 (versions 1
and 2 in X0 and X1, versions 3 and 4 in X2 and X3); attributes of versions 1 and 2 (X0, X1) and 3 (X2, X3) on groups
and data sets, numeric and string.

## Checks

Tests in `crates/rcfd-io/tests/hdf5_core_f014.rs` unless stated. Each prints its numbers and `met` or `MISSED` before
its one assertion. "Exact" means equality of every value, name, shape and byte: there is no tolerance in a reader of
stored bits.

| Id | Clause | Check (test) | Fixture | Limit | Source of the limit | Estimate | Margin | Kind |
|---|---|---|---|---|---|---|---|---|
| C1 | a1, a2, a5 to a8 | `c1_every_fixture_reads_to_the_written_tree`: the printed tree of the reader (names, kinds, shapes, values by `to_f64`/`to_i64`/`to_strings`, raw bytes, attributes) | X0, X1, X2, X3, X0u | equal to the tree printed from the description, for all five | spec II.A, IV.A.1, IV.A.2.b, d, i, m, IV.B | equal | 1 (exact) | code verification |
| C2 | a2, a3 | `c2_old_style_group_two_level_btree_and_continuation`: X0's root lists its children in B-tree order across three symbol table nodes under a level-1 node; a member written after the continuation is found | X0 | every name, in order; the member present | spec III.A.1, III.B, III.C, III.D, IV.A.2.q, IV.A.2.r | equal | 1 (exact) | code verification |
| C3 | a2, a4 | `c3_new_style_compact_group_v2_headers_and_ochk`: X2's groups list their links in message order; a link stored after an `OCHK` continuation, a soft link listed and refused when followed | X2 | every name, in order; the soft link an error naming IV.A.2.g | spec IV.A.1.b, IV.A.2.c, IV.A.2.g, IV.A.2.q | equal | 1 (exact) | code verification |
| C4 | a6 | `c4_datatypes_every_width_and_byte_order`: each fixed-point and floating-point data set of T, and each 4- and 8-byte float against `f32::from_bits`/`f64::from_bits` of the same bits; strings of the three padding types | X0, X2 | every value bit-equal (f64 bits compared, NaN by its class) | spec IV.A.2.d (classes 0, 1, 3) | equal | 1 (exact) | code verification |
| C5 | a7 | `c5_layout_versions_1_to_4_compact_and_contiguous`: the bytes `read()` gives for each layout version and class | X0, X1, X2, X3 | equal to the written bytes | spec IV.A.2.i | equal | 1 (exact) | code verification |
| C6 | a8 | `c6_attribute_messages_versions_1_to_3`: every attribute's name, shape and value | X0 (v1), X1 (v2), X2 (v3) | equal | spec IV.A.2.m | equal | 1 (exact) | code verification |
| C7 | a9 | `c7_path_api`: `File::open` of X2 written to a file in the test's temporary folder equals `File::from_bytes`; `object("/g1/g2/x")`; `children`; `attribute`; `read` with shape; the refusals of inexact conversions (i64 of a float, i64 of a u64 above `i64::MAX`, f64 of an i64 above 2^53, strings of a number) and of a missing name | X2 | every value equal; each refusal an error | the brief (path API), spec IV.B | equal; 4 errors | 1 (exact) | code verification |
| C8 | a10, a11 | `c8_unsupported_features_are_errors_naming_the_section`: a chunked layout (calls the stub), dense links, dense attributes, a variable-length string, a compound type, VAX float order, mantissa normalization 1, a shared datatype message, an external data files message, an unknown message with flag bit 7, superblock version 4, a permutation index, an unallocated contiguous address | builder variants of X0 and X2 | every one an `Err` whose text holds the feature's section (`IV.A.2.i`, `IV.A.2.c`, `IV.A.2.v`, `IV.A.2.d`, `IV.A.2`, `IV.A.2.h`, `II.A`, `IV.A.2.b`, `IV.A.2.f`), and the three stubs their ADR number | ADR 1210 part A ("an error that names the feature and the specification section") | 13 of 13 | 1 (exact) | code verification |
| N1 | a11 | `n1_every_truncation_is_an_error_without_a_panic`: every prefix of X0 and X2 (lengths 0 to len-1), opened and walked in full under `catch_unwind` | X0, X2 | 0 panics; every prefix an `Err` | ADR 1210 part A ("bounds-checked against the file size"; "never a panic"); spec II.A (end of file address) | 0 panics, all `Err` | 1 (exact) | code verification |
| N2 | a11 | `n2_every_corrupted_byte_is_handled`: for every byte of X0 and X2, the file with that byte inverted (xor 0xff), opened and walked in full under `catch_unwind`; and for X2, every inverted byte inside a checksummed range (superblock, `OHDR` chunk, `OCHK` block) | X0, X2 | 0 panics; every checksummed-byte inversion an `Err` | ADR 1210 part A ("never a panic and never silent garbage"); spec I ("All checksums ... lookup3") | 0 panics; all `Err` | 1 (exact) | code verification |
| S1 | a12 | `s1_builder_bytes_match_the_specification`: bytes 0 to 7 of X0, X2 and bytes 512 to 519 of X0u equal `89 48 44 46 0d 0a 1a 0a`; superblock version bytes; in X0, read by hand at the offsets of the layout tables (root entry at byte 56, its scratch-pad at 80), `TREE` at the B-tree address and `HEAP` at the heap address, the free-space and driver addresses all `0xff`; in X2, the root address at byte 36 points at `OHDR`; and the builder's `lookup3` gives the self-test values of lookup3.c lines 984 to 987 (`0x17770551`, `0xcd628161`) and `0xdeadbeef` for the empty key | X0, X0u, X2 | every byte and value equal | spec II.A signature table, III.A.1, III.D, IV.A.1.b, V; lookup3.c lines 973 to 987 | equal | 1 (exact) | code verification |
| S2 | a11 | `hdf5::tests::lookup3_self_test` (unit test in `mod.rs`): the reader's `lookup3` gives the same three values | none | equal | lookup3.c lines 973 to 987 | equal | 1 (exact) | code verification |
| U1 | a13 | `git diff --stat B..H` (H the head of the registered run) names no file outside the brief's list of owned files; the diff of `lib.rs` is two added lines; `exodus.rs`, `fluent.rs`, `registry.rs`, `w27c_registry.rs`, `baseline_hashes.rs` and every golden unchanged | B, H | 0 files outside the list | rule 3; the brief ("they keep their bytes and messages") | 0 | 1 (exact) | unchanged default output |
| L1 | rule 7 | `cargo fmt -p rcfd-io --check`; `cargo clippy -p rcfd-io --all-targets -- -D warnings`; `cargo test -p rcfd-io --release --lib`; `cargo test -p rcfd-io --release --test hdf5_core_f014` | local, H | exit status 0 each | rule 7 | 0 | 1 (exact) | code verification |
| G1 | all | The registered run: one full gate on GitHub, `gate/f014-hdf5-core`, windows-latest, shards 4, on H | run | every test of `hdf5_core_f014` and `hdf5::tests::lookup3_self_test` in its `times.tsv` as ok; its failed set contains no test outside F0 (the five above) | the brief, task 4 | all ok; failed set within F0 | 1 (exact) | code verification |

A failed test of G1 outside F0 is this work's miss until shown otherwise, with the evidence (the brief). Main has moved
past c7260ba40 to B; a failure that the run shows in a file this work did not change is reported with its log lines,
still as a miss of G1.

`baseline_hashes` is not run: no shared solver file is touched (rule 3, rule 7). `docs_site` is run by the gate; the
links of this ADR were checked by a script against the files they name before the commit.

## Negative controls and mutations (rule 16)

N1 and N2 are the negative controls. Mutations, each made on a scratch copy of the head in S, each run against the one
test named:

| Id | Mutation (in `hdf5/mod.rs` unless stated) | Test expected to fail |
|---|---|---|
| M1 | the base address taken as 0 instead of the signature's offset | `c1_every_fixture_reads_to_the_written_tree` (X0u) |
| M2 | a B-tree node of level > 0 read as a level-0 node (its children taken as symbol table nodes) | `c2_old_style_group_two_level_btree_and_continuation` |
| M3 | the big-endian bit of the floating-point class ignored | `c4_datatypes_every_width_and_byte_order` |
| M4 | version 1 header messages not padded to a multiple of 8 | `c1_every_fixture_reads_to_the_written_tree` |
| M5 | the bounds check of the accessor removed (the slice taken unchecked) | `n1_every_truncation_is_an_error_without_a_panic` |
| M6 | checksum verification skipped | `n2_every_corrupted_byte_is_handled` |
| M7 | fixed-point sign extension removed | `c4_datatypes_every_width_and_byte_order` |
| M8 | space padding not removed from strings of padding type 2 | `c4_datatypes_every_width_and_byte_order` |
| M9 | in the builder, the version 2 superblock's checksum taken over one byte less | `s1_builder_bytes_match_the_specification` is not expected to fail (it does not recompute checksums); `c1_every_fixture_reads_to_the_written_tree` is (the reader refuses X2) |

M2 is committed as `crates/rcfd-io/tests/hdf5_core_f014.mutation.patch`, its first line
`# expect-fail: cargo test -p rcfd-io --release --target-dir target/mutation --test hdf5_core_f014 -- c2_old_style_group_two_level_btree_and_continuation`.

## Decision rule

Done for this part if every row C1 to C8, N1, N2, S1, S2, U1, L1 and G1 holds in the registered gate run (G1) and the
local runs, with no amendment, and every mutation M1 to M9 is caught by the test named; partial otherwise. F-014 stays
partial in any case: this part delivers no mesh reader. The proposal file says what F-014 still lacks: chunked storage
and filters (part B, ADR 1212), dense groups and attributes (part C, ADR 1213), the CGNS reader (part D, ADR 1214);
the export (part E, ADR 1216) is F-103's.

## Not covered

Chunked storage, filters, dense storage (parts B and C); variable-length data and the global heap; compound, array,
enumerated, reference, opaque, bit field, time and complex types; shared and committed messages and the shared message
table; soft and external links followed; external data files; the superblock extension; the file's free space;
virtual data sets; fill values of unallocated storage; writing. A file written by the HDF5 library or another
independent implementation: none can be made on this machine (ADR 1210), so agreement with one, including the
checksum's initial value, is not checked. Reading netCDF-4 Exodus files and the `cgns`/`hdf5` registry rows (ADR 1210,
"Not in scope"). No case key and no Studio inventory row.

## Amendment 1 (2026-12-16), written before any run of a check

Written after the code was drafted and compiled, before any test of this registration or any mutation was run. Three
corrections of the set-up; no limit is changed.

1. **M4.** As registered ("version 1 header messages not padded to a multiple of 8") it has no code to mutate: the
   reader takes each message's size from its size field, which already includes the padding (IV.A.1.a, "The size
   includes padding bytes to make the message a multiple of eight bytes"), and adds no padding itself. M4 becomes: *the
   4 reserved bytes after the version 1 header's size field not skipped*; expected to fail
   `c1_every_fixture_reads_to_the_written_tree`.
2. **N1 and M5.** The end-of-file check of II.A refuses every truncated prefix of X0 and X2 before any other read, so
   N1 as registered never reaches the bounds checks behind it, and M5 (the bounds check of the accessor removed) could
   not fail N1. N1 gains a second set in the same test: each prefix with its end-of-file address set to the prefix's
   length (X0 at byte 40; X2 at byte 28, the superblock checksum at 44 written again by the builder's `lookup3`), opened
   and walked under `catch_unwind`; limit 0 panics. In that set a prefix may read without an error (one that drops only
   the trailing padding of the last block reads whole), so "every prefix an `Err`" applies to the first set only, as
   registered. M5 stays expected to fail N1.
3. **C8, the section of each case**, matched as the text `section <s>)`: chunked layout IV.A.2.i and "ADR 1212"; dense
   links IV.A.2.c and "ADR 1213"; dense attributes IV.A.2.v and "ADR 1213"; variable-length string, compound, VAX byte
   order and mantissa normalization 1 IV.A.2.d; shared datatype message IV.A.2; external data files IV.A.2.h; unknown
   message with flag bit 7 IV.A.1.a (where that flag is defined; the registered list of sections left it out);
   superblock version 4 II.A; permutation index IV.A.2.b; unallocated contiguous storage IV.A.2.i with the text
   "IV.A.2.f".

## Amendment 2 (2026-12-16), after the local run of L1 and before its correction

L1 was run once on 7ea919707: `cargo test -p rcfd-io --release --test hdf5_core_f014` passed (11 of 11), `cargo test
-p rcfd-io --release --lib` passed (40 of 40, `hdf5::tests::lookup3_self_test` among them), `cargo fmt -p rcfd-io
--check` exit 0, and `cargo clippy -p rcfd-io --all-targets -- -D warnings` **exit 101**: one error,
`clippy::manual_rotate` ("there is no need to manually implement bit rotation") at
`crates/rcfd-io/tests/hdf5_support/mod.rs:50`, the builder's `rot`. **L1 is missed as registered and stays missed**: by
the decision rule this part is partial whatever G1 gives.

The gate runs clippy with `-D warnings` before its tests, so without a correction G1 could not run this work's tests.
The correction, committed after this amendment: the builder's `rot` becomes `x.rotate_left(k)` (the same function,
lookup3.c line 68). No test, limit or other line changes. Clippy is then run once on the corrected head and reported
beside the miss; that run is a record of the corrected code, not a replacement of L1.

## Addendum 1: results (2026-12-16)

Head of the registered run H = 162f28930 (`162f28930c3ee72d9820464ec95cf4d5c112389c`). Local runs in release with
`CARGO_BUILD_JOBS=2` and the target folder `S/target`; logs in S.

| Id | Limit | Measured | Met |
|---|---|---|---|
| C1 | 5 of 5 fixtures print equal to their descriptions | X0 (8000 bytes), X1 (6160), X2 (4080), X3 (3032), X0u (8512): 57, 57, 58, 58, 57 lines, all equal | met |
| C2 | B-tree level 1 over 2 leaves and 3 symbol table nodes; names in order; member behind the continuation | level 1, 2, 3; 23 of 23 names in order; reached | met |
| C3 | links in message order; after `OCHK`; soft link refused naming IV.A.2.g | 24 of 24; reached; 1 `OCHK`; refused, section IV.A.2.g | met |
| C4 | every value bit-equal | 48 data sets, 0 differ (4- and 8-byte floats also equal to `from_bits`) | met |
| C5 | bytes and shape equal | 96 reads, 0 differ | met |
| C6 | every attribute equal | 18 attributes of versions 1, 2, 3, 0 differ | met |
| C7 | API values equal, 4 refusals | 13 of 13 | met |
| C8 | 13 of 13 errors with their section (Amendment 1) | 13 of 13 | met |
| N1 | 0 panics, every prefix `Err`; with the end-of-file address set, 0 panics | 12080 prefixes: 0 panics, 0 read; 12080 with the address set: 0 panics | met |
| N2 | 0 panics; every inversion in checksummed bytes `Err` | 12080 files, 0 panics; 3771 inversions in checksummed bytes of X2, 0 not an error | met |
| S1 | every byte and value equal | 15 of 15 | met |
| S2 | the three lookup3.c values | equal (`--lib`, 40 of 40 passed) | met |
| U1 | no file outside the owned list; `lib.rs` +2 lines | `git diff --stat 89a688917 162f28930`: 10 files, 3989 insertions, 0 deletions, all owned (the 3 `hdf5/` files, `lib.rs` +2, the test file, its patch, the builder, this ADR, the HDF5 section of `docs/interchange-formats.md`, the proposal file); `exodus.rs`, `fluent.rs`, `registry.rs`, `w27c_registry.rs`, `baseline_hashes.rs` and every golden unchanged | met |
| L1 | exit 0 each, on 7ea919707 | test file 11 of 11, `--lib` 40 of 40, fmt exit 0, **clippy exit 101** (`clippy::manual_rotate` in the builder, Amendment 2) | **missed** |
| G1 | every test of this work ok; failed set within F0 | run **49896658234** (workflow_dispatch, `gate/f014-hdf5-core` at H, windows-latest, 4 shards): conclusion success, every job success (fmt and clippy steps included); `times.tsv` 6964 ok, 1936 ignored, **0 FAILED** (the empty set lies within F0); the 11 tests of `hdf5_core_f014` and `rcfd_io::hdf5::tests::lookup3_self_test` ok (each `test <name> ... ok` in the shards' `test.log`) | met |

After the correction of Amendment 2, on 0bfc30d7d: clippy exit 0, fmt exit 0 (a record of the corrected code; L1 stays
missed). The gate branch was deleted from origin after the run was read (`git push origin --delete`; `git ls-remote`
finds it no more).

**Mutations** (on a `git archive` copy of 0bfc30d7d in `S/mut`, target `S/target-mut`, log `S/mutations.log`):

| Id | Test named | Result |
|---|---|---|
| M1 | c1 | caught (4 of 5 fixtures: X0u differs) |
| M2 | c2 | caught; committed as `hdf5_core_f014.mutation.patch` |
| M3 | c4 | caught (8 data sets: the big-endian floats) |
| M4 (Amendment 1) | c1 | caught (2 of 5 fixtures) |
| M5 | n1 | **not caught** |
| M6 | n2 | caught (1921 checksummed inversions read without an error) |
| M7 | c4 | caught (10 signed data sets) |
| M8 | c4 | caught (the two space-padded string sets) |
| M9 | c1 | caught (3 of 5: X2 and X3 refused) |

**Diagnosis of M5.** The builder writes a group's object header after its members, so the root's header is the last
block of every fixture. Any truncation cuts the root's header first, and the walk ends at a bounds-checked cursor read
(`Cur::take`) before it reaches `File::bytes`, the accessor M5 strips; N1 cannot see M5 even with the end-of-file
address set. Run once more as a diagnosis only (not a replacement of the registered result), M5 against N2 gives 231
panics: the corruption control catches it, and the check M5 removes is needed. A remedy would be a truncation fixture
whose root header is not last.

**The lookup3 initial value, checked by an independent writer.** The registration left open whether files written by
the HDF5 library agree with the initial value 0. Part D's registration, ADR 1214, section "R0: an independent file read
by part A" (commit 0e89fc145 of `f014-cgns-reader`; the check the controller asked for in ADR 1210, Addendum 1), read
two public CGNS/HDF5 files from the CGNS site, both superblock version 2, with this reader: both superblock checksums
matched, as did every object header checksum the walk verified (the files hold 209 and 870 `OHDR` and 257 and 1294
`OCHK` blocks). Initial value 0 is confirmed. The same record shows the reader refusing their dense groups by name
(IV.A.2.c, ADR 1213), as designed.

**Deviations.** The first launch of the mutation script stopped at its own assertion before any mutation ran (M1's text
pattern did not match the code as rustfmt laid it out); the pattern was corrected to the same mutation and the set was
run once. G1 ran on 162f28930; this addendum and the proposal note are committed after it (documents only). Not run:
`baseline_hashes` (no shared solver file touched) and `docs_site` locally (it ran in G1, ok).

**Size (actual):** partial; 0; 0; 0; 210000 (registered: done; 0; 0; 0; 230000).

**Decision by the registered rule: partial.** Every clause row (C1 to C8, N1, N2, S1, S2, U1, G1) is met, but L1 missed
(clippy on 7ea919707) and M5 was not caught by the test named. Both are diagnosed above; neither is a defect of the
reader's output. F-014 stays partial in any case.

## Open questions for the maintainer

None. The lookup3 initial value, the one uncertainty of the registration, is settled by ADR 1214 R0.

## For the lead: roadmap entries

> Status of F-014: partial.

> ADR 1211, 2026-12-16, partial: a read-only HDF5 core reader (rcfd_io::hdf5, superblocks 0 to 3, old and compact groups, numbers of 1 to 8 bytes, strings, compact and contiguous data, attributes 1 to 3) read back exactly from five byte-built fixtures and survived 24160 truncations and 12080 corruptions without a panic in gate run 49896658234; partial because clippy missed on the first head and mutation M5 was not caught by N1 (caught by N2).

> Gap: The CGNS unstructured reader is not built. Its HDF5 layer reads superblocks 0 to 3, groups, compact and contiguous data and attributes (ADR 1211; two public library-written files open through it, ADR 1214 R0), but not chunked or filtered data (ADR 1212) or dense groups and attributes (ADR 1213); the CGNS reader is ADR 1214. The OpenFOAM and Fluent readers have only been tested on hand-built sample meshes, not third-party sample files.
