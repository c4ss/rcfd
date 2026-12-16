//! ADR 1211, F-014: a byte builder of HDF5 files, written field by field from the public *HDF5 File Format Specification
//! Version 3.0* (The HDF Group); every section number below is of that document. It shares no code with the reader
//! `rcfd_io::hdf5`, so a fixture it writes is a check of the reader, and its own bytes are checked against the
//! specification's fixed values by `hdf5_core_f014::s1_builder_bytes_match_the_specification`.
//!
//! Parts B, C, D and E of ADR 1210 use it without editing it; they add their own builders beside it. Three levels:
//! - [`W`], a little-endian writer, and one encoder per message body ([`dataspace_v1`], [`datatype`], [`layout_v34`], ...);
//! - object header writers ([`ohdr_v1`], [`ohdr_v2`], [`ochk`]), local heap, symbol table node and version 1 B-tree
//!   writers, superblocks ([`FileBuilder`]);
//! - [`write_tree`], a whole file from a [`Node`] tree, in old style (superblock 0 or 1) or new style (2 or 3).

#![allow(dead_code)]

/// The format signature (II.A, the hexadecimal row of its table).
pub const SIGNATURE: [u8; 8] = [0x89, 0x48, 0x44, 0x46, 0x0d, 0x0a, 0x1a, 0x0a];

/// The undefined address (V: all bits set).
pub const UNDEF: u64 = u64::MAX;

/// Header message types (IV.A.2.a to IV.A.2.x).
pub mod kind {
    pub const NIL: u16 = 0x00;
    pub const DATASPACE: u16 = 0x01;
    pub const LINK_INFO: u16 = 0x02;
    pub const DATATYPE: u16 = 0x03;
    pub const FILL_VALUE: u16 = 0x05;
    pub const LINK: u16 = 0x06;
    pub const EXTERNAL: u16 = 0x07;
    pub const LAYOUT: u16 = 0x08;
    pub const GROUP_INFO: u16 = 0x0A;
    pub const FILTER_PIPELINE: u16 = 0x0B;
    pub const ATTRIBUTE: u16 = 0x0C;
    pub const CONTINUATION: u16 = 0x10;
    pub const SYMBOL_TABLE: u16 = 0x11;
    pub const MODIFICATION_TIME: u16 = 0x12;
    pub const ATTRIBUTE_INFO: u16 = 0x15;
}

/// "Size of Offsets" and "Size of Lengths" of the superblock (II.A), in bytes.
#[derive(Clone, Copy, Debug)]
pub struct Sizes {
    pub offsets: usize,
    pub lengths: usize,
}

/// Jenkins' lookup3 `hashlittle` (section I: "All checksums used in the format are computed with the Jenkins' lookup3
/// algorithm"), from lookup3.c (public domain), the byte-wise path; HDF5 checksums use initial value 0 (ADR 1211).
pub fn lookup3(key: &[u8], initval: u32) -> u32 {
    fn rot(x: u32, k: u32) -> u32 {
        (x << k) | (x >> (32 - k))
    }
    let mut a = 0xdeadbeefu32.wrapping_add(key.len() as u32).wrapping_add(initval);
    let mut b = a;
    let mut c = a;
    let mut k = key;
    let get = |k: &[u8], i: usize| -> u32 { k.get(i).copied().map_or(0, u32::from) };
    let words = |k: &[u8], at: usize| get(k, at) | get(k, at + 1) << 8 | get(k, at + 2) << 16 | get(k, at + 3) << 24;
    while k.len() > 12 {
        a = a.wrapping_add(words(k, 0));
        b = b.wrapping_add(words(k, 4));
        c = c.wrapping_add(words(k, 8));
        a = a.wrapping_sub(c);
        a ^= rot(c, 4);
        c = c.wrapping_add(b);
        b = b.wrapping_sub(a);
        b ^= rot(a, 6);
        a = a.wrapping_add(c);
        c = c.wrapping_sub(b);
        c ^= rot(b, 8);
        b = b.wrapping_add(a);
        a = a.wrapping_sub(c);
        a ^= rot(c, 16);
        c = c.wrapping_add(b);
        b = b.wrapping_sub(a);
        b ^= rot(a, 19);
        a = a.wrapping_add(c);
        c = c.wrapping_sub(b);
        c ^= rot(b, 4);
        b = b.wrapping_add(a);
        k = &k[12..];
    }
    if k.is_empty() {
        return c;
    }
    a = a.wrapping_add(words(k, 0));
    b = b.wrapping_add(words(k, 4));
    c = c.wrapping_add(words(k, 8));
    c ^= b;
    c = c.wrapping_sub(rot(b, 14));
    a ^= c;
    a = a.wrapping_sub(rot(c, 11));
    b ^= a;
    b = b.wrapping_sub(rot(a, 25));
    c ^= b;
    c = c.wrapping_sub(rot(b, 16));
    a ^= c;
    a = a.wrapping_sub(rot(c, 4));
    b ^= a;
    b = b.wrapping_sub(rot(a, 14));
    c ^= b;
    c.wrapping_sub(rot(b, 24))
}

// ---------------------------------------------------------------------------------------------------------------------
// The writer and the message encoders.

/// A little-endian byte writer (section I: "all metadata fields are stored in little-endian byte order").
#[derive(Default, Clone)]
pub struct W(pub Vec<u8>);

impl W {
    pub fn new() -> W {
        W(Vec::new())
    }
    pub fn u8(mut self, v: u8) -> W {
        self.0.push(v);
        self
    }
    pub fn u16(self, v: u16) -> W {
        self.uint(u64::from(v), 2)
    }
    pub fn u32(self, v: u32) -> W {
        self.uint(u64::from(v), 4)
    }
    pub fn u64(self, v: u64) -> W {
        self.uint(v, 8)
    }
    /// The low `n` bytes of `v`, little-endian.
    pub fn uint(mut self, v: u64, n: usize) -> W {
        self.0.extend_from_slice(&v.to_le_bytes()[..n]);
        self
    }
    /// An address of "Size of Offsets" bytes; [`UNDEF`] is written as all bits set.
    pub fn addr(self, v: u64, s: Sizes) -> W {
        self.uint(v, s.offsets)
    }
    /// A length of "Size of Lengths" bytes.
    pub fn len(self, v: u64, s: Sizes) -> W {
        self.uint(v, s.lengths)
    }
    pub fn bytes(mut self, b: &[u8]) -> W {
        self.0.extend_from_slice(b);
        self
    }
    pub fn zeros(mut self, n: usize) -> W {
        self.0.resize(self.0.len() + n, 0);
        self
    }
    /// Zero bytes up to a multiple of 8.
    pub fn pad8(self) -> W {
        let n = (8 - self.0.len() % 8) % 8;
        self.zeros(n)
    }
    pub fn done(self) -> Vec<u8> {
        self.0
    }
}

/// Dataspace message version 1 (IV.A.2.b): version, dimensionality, flags (bit 0: maximum sizes present), 5 reserved
/// bytes, the sizes, the maximum sizes. Rank 0 is a scalar.
pub fn dataspace_v1(s: Sizes, dims: &[u64], max: Option<&[u64]>) -> Vec<u8> {
    let mut w = W::new().u8(1).u8(dims.len() as u8).u8(u8::from(max.is_some())).zeros(5);
    for &d in dims {
        w = w.len(d, s);
    }
    for &d in max.unwrap_or(&[]) {
        w = w.len(d, s);
    }
    w.done()
}

/// Dataspace message version 2 (IV.A.2.b): version, dimensionality, flags, type (0 scalar, 1 simple, 2 null), sizes.
pub fn dataspace_v2(s: Sizes, kind: u8, dims: &[u64]) -> Vec<u8> {
    let mut w = W::new().u8(2).u8(dims.len() as u8).u8(0).u8(kind);
    for &d in dims {
        w = w.len(d, s);
    }
    w.done()
}

/// A datatype (IV.A.2.d) of the classes the reader decodes, or raw message bytes for any other.
#[derive(Clone, Debug, PartialEq)]
pub enum Dtype {
    /// Class 0: size 1, 2, 4 or 8 bytes, signed (bit field bit 3), byte order (bit 0), bit offset and precision.
    Int {
        size: u32,
        signed: bool,
        be: bool,
        offset: u16,
        precision: u16,
    },
    /// Class 1: byte order (bit 0), mantissa normalization 2 (bits 4-5), sign location (bits 8-15); properties: bit
    /// offset 0, precision 8 times the size, exponent location and size, mantissa location and size, exponent bias.
    Float {
        size: u32,
        be: bool,
        sign: u8,
        exponent: (u8, u8),
        mantissa: (u8, u8),
        bias: u32,
    },
    /// Class 3: padding type (bits 0-3: 0 null terminate, 1 null pad, 2 space pad), character set (bits 4-7: 0 ASCII,
    /// 1 UTF-8).
    Str { size: u32, pad: u8, utf8: bool },
    /// The message bytes as given (for classes the reader refuses).
    Raw(Vec<u8>),
}

impl Dtype {
    pub fn int(size: u32, signed: bool, be: bool) -> Dtype {
        Dtype::Int {
            size,
            signed,
            be,
            offset: 0,
            precision: 8 * size as u16,
        }
    }
    /// IEEE 754 binary16, binary32 or binary64 by size (2, 4, 8).
    pub fn ieee(size: u32, be: bool) -> Dtype {
        let (sign, exponent, mantissa, bias) = match size {
            2 => (15, (10, 5), (0, 10), 15),
            4 => (31, (23, 8), (0, 23), 127),
            _ => (63, (52, 11), (0, 52), 1023),
        };
        Dtype::Float {
            size,
            be,
            sign,
            exponent,
            mantissa,
            bias,
        }
    }
    pub fn size(&self) -> usize {
        match self {
            Dtype::Int { size, .. } | Dtype::Float { size, .. } | Dtype::Str { size, .. } => *size as usize,
            Dtype::Raw(b) => u32::from_le_bytes([b[4], b[5], b[6], b[7]]) as usize,
        }
    }
}

/// The datatype message (IV.A.2.d): class and version (version in the top 4 bits), 3 bytes of class bit field, the size,
/// the properties.
pub fn datatype(dt: &Dtype, version: u8) -> Vec<u8> {
    let head = |class: u8, bits: u32, size: u32| W::new().u8(version << 4 | class).uint(u64::from(bits), 3).u32(size);
    match dt {
        Dtype::Int {
            size,
            signed,
            be,
            offset,
            precision,
        } => head(0, u32::from(*be) | u32::from(*signed) << 3, *size)
            .u16(*offset)
            .u16(*precision)
            .done(),
        Dtype::Float {
            size,
            be,
            sign,
            exponent,
            mantissa,
            bias,
        } => head(1, u32::from(*be) | 2 << 4 | u32::from(*sign) << 8, *size)
            .u16(0)
            .u16(8 * *size as u16)
            .u8(exponent.0)
            .u8(exponent.1)
            .u8(mantissa.0)
            .u8(mantissa.1)
            .u32(*bias)
            .done(),
        Dtype::Str { size, pad, utf8 } => head(3, u32::from(*pad) | u32::from(*utf8) << 4, *size).done(),
        Dtype::Raw(b) => b.clone(),
    }
}

/// Data layout message versions 1 and 2 (IV.A.2.i): version, dimensionality, class (0 compact, 1 contiguous), 5 reserved
/// bytes, the data address (not for compact), 4-byte dimension sizes, and for compact the 4-byte size and the data.
pub fn layout_v12(version: u8, s: Sizes, dims: &[u64], storage: &Storage) -> Vec<u8> {
    let class = match storage {
        Storage::Compact(_) => 0,
        _ => 1,
    };
    let mut w = W::new().u8(version).u8(dims.len() as u8).u8(class).zeros(5);
    if let Storage::Contiguous(addr, _) = storage {
        w = w.addr(*addr, s);
    }
    for &d in dims {
        w = w.u32(d as u32);
    }
    if let Storage::Compact(data) = storage {
        w = w.u32(data.len() as u32).bytes(data);
    }
    w.done()
}

/// Data layout message versions 3 and 4 (IV.A.2.i): version, class; compact: 2-byte size and the data; contiguous:
/// address and size (size of lengths).
pub fn layout_v34(version: u8, s: Sizes, storage: &Storage) -> Vec<u8> {
    match storage {
        Storage::Compact(data) => W::new().u8(version).u8(0).u16(data.len() as u16).bytes(data).done(),
        Storage::Contiguous(addr, size) => W::new().u8(version).u8(1).addr(*addr, s).len(*size, s).done(),
    }
}

/// A chunked layout message, version 3 (IV.A.2.i, class 2): dimensionality (rank + 1), the B-tree address, 4-byte chunk
/// sizes, the 4-byte element size. Here only so that a reader's refusal of it can be checked.
pub fn layout_v3_chunked(s: Sizes, btree: u64, chunk: &[u64], element_size: u32) -> Vec<u8> {
    let mut w = W::new().u8(3).u8(2).u8(chunk.len() as u8 + 1).addr(btree, s);
    for &d in chunk {
        w = w.u32(d as u32);
    }
    w.u32(element_size).done()
}

/// Where a data set's bytes are: in the layout message, or at an address with a size.
#[derive(Clone, Debug)]
pub enum Storage {
    Compact(Vec<u8>),
    Contiguous(u64, u64),
}

/// Attribute message (IV.A.2.m), versions 1, 2 and 3: version, reserved or flags, name size (with the terminating zero),
/// datatype size, dataspace size, (version 3: name character set), then name, datatype, dataspace and data; version 1
/// pads the name, datatype and dataspace to multiples of 8.
pub fn attribute(version: u8, name: &str, dt: &[u8], space: &[u8], data: &[u8]) -> Vec<u8> {
    let mut nm = name.as_bytes().to_vec();
    nm.push(0);
    let mut w = W::new()
        .u8(version)
        .u8(0)
        .u16(nm.len() as u16)
        .u16(dt.len() as u16)
        .u16(space.len() as u16);
    if version == 3 {
        w = w.u8(0);
    }
    for part in [&nm[..], dt, space] {
        w = w.bytes(part);
        if version == 1 {
            w = w.pad8();
        }
    }
    w.bytes(data).done()
}

/// Link message (IV.A.2.g), version 1, a hard link: flags (bits 0-1 the size of the name length, bit 2 creation order
/// present), the creation order, the name length, the name, the object header address.
pub fn link_hard(s: Sizes, name: &str, addr: u64, order: Option<u64>) -> Vec<u8> {
    let n = name.len();
    let (code, width) = if n < 256 { (0, 1) } else { (1, 2) };
    let mut w = W::new().u8(1).u8(code | if order.is_some() { 4 } else { 0 });
    if let Some(o) = order {
        w = w.u64(o);
    }
    w.uint(n as u64, width).bytes(name.as_bytes()).addr(addr, s).done()
}

/// Link message (IV.A.2.g), version 1, a soft link (bit 3: link type present, type 1): name and a 2-byte length and value.
pub fn link_soft(name: &str, value: &str) -> Vec<u8> {
    W::new()
        .u8(1)
        .u8(8)
        .u8(1)
        .u8(name.len() as u8)
        .bytes(name.as_bytes())
        .u16(value.len() as u16)
        .bytes(value.as_bytes())
        .done()
}

/// Link info message (IV.A.2.c), version 0, flags 0: the fractal heap address and the name index B-tree address
/// ([`UNDEF`] both for compact storage).
pub fn link_info(s: Sizes, heap: u64, btree: u64) -> Vec<u8> {
    W::new().u8(0).u8(0).addr(heap, s).addr(btree, s).done()
}

/// Group info message (IV.A.2.k), version 0, flags 0.
pub fn group_info() -> Vec<u8> {
    vec![0, 0]
}

/// Attribute info message (IV.A.2.v), version 0, flags 0: fractal heap address and name index B-tree address.
pub fn attribute_info(s: Sizes, heap: u64, btree: u64) -> Vec<u8> {
    W::new().u8(0).u8(0).addr(heap, s).addr(btree, s).done()
}

/// Symbol table message (IV.A.2.r): the version 1 B-tree address and the local heap address.
pub fn symbol_table(s: Sizes, btree: u64, heap: u64) -> Vec<u8> {
    W::new().addr(btree, s).addr(heap, s).done()
}

/// Object header continuation message (IV.A.2.q): the block's address and length.
pub fn continuation(s: Sizes, addr: u64, len: u64) -> Vec<u8> {
    W::new().addr(addr, s).len(len, s).done()
}

/// Object modification time message (IV.A.2.s): version 1, 3 reserved bytes, seconds after the epoch.
pub fn modification_time(seconds: u32) -> Vec<u8> {
    W::new().u8(1).zeros(3).u32(seconds).done()
}

// ---------------------------------------------------------------------------------------------------------------------
// Object headers.

/// One header message: type, flags, data.
#[derive(Clone, Debug)]
pub struct Message {
    pub kind: u16,
    pub flags: u8,
    pub data: Vec<u8>,
}

pub fn msg(kind: u16, data: Vec<u8>) -> Message {
    Message { kind, flags: 0, data }
}

/// The messages of a version 1 object header or continuation block (IV.A.1.a): type (2), size (2, including the
/// padding), flags (1), 3 reserved bytes, the data padded with zeros to a multiple of 8.
pub fn v1_messages(msgs: &[Message]) -> Vec<u8> {
    let mut w = W::new();
    for m in msgs {
        let padded = m.data.len().div_ceil(8) * 8;
        w = w
            .u16(m.kind)
            .u16(padded as u16)
            .u8(m.flags)
            .zeros(3)
            .bytes(&m.data)
            .zeros(padded - m.data.len());
    }
    w.done()
}

/// A version 1 object header (IV.A.1.a): version 1, reserved, the total number of messages (those of continuation
/// blocks included), reference count 1, the header size, 4 reserved bytes, the messages.
pub fn ohdr_v1(msgs: &[Message], total: usize) -> Vec<u8> {
    let body = v1_messages(msgs);
    W::new()
        .u8(1)
        .u8(0)
        .u16(total as u16)
        .u32(1)
        .u32(body.len() as u32)
        .zeros(4)
        .bytes(&body)
        .done()
}

/// The optional parts of a version 2 object header (IV.A.1.b, flags).
#[derive(Clone, Copy, Debug, Default)]
pub struct V2 {
    /// Bit 2: attribute creation order tracked; every message then has a 2-byte creation order.
    pub order: bool,
    /// Bit 4: the two attribute phase change values (2 bytes each).
    pub phase: Option<(u16, u16)>,
    /// Bit 5: access, modification, change and birth times (4 bytes each).
    pub times: Option<[u32; 4]>,
    /// Bits 0-1: the size of "Size of Chunk #0" as a code 0 to 3 (1, 2, 4, 8 bytes); None picks the smallest that fits.
    pub width: Option<u8>,
    /// Bytes of gap after the messages (fewer than a message prefix).
    pub gap: usize,
}

/// The messages of a version 2 object header or continuation block (IV.A.1.b): type (1), size (2), flags (1), the
/// creation order (2) if tracked, the data unpadded.
pub fn v2_messages(msgs: &[Message], order: bool) -> Vec<u8> {
    let mut w = W::new();
    for (i, m) in msgs.iter().enumerate() {
        w = w.u8(m.kind as u8).u16(m.data.len() as u16).u8(m.flags);
        if order {
            w = w.u16(i as u16);
        }
        w = w.bytes(&m.data);
    }
    w.done()
}

/// A version 2 object header (IV.A.1.b): `OHDR`, version 2, flags, the optional times and phase values, the size of
/// chunk 0, the messages and the gap, then the checksum of everything before it.
pub fn ohdr_v2(opt: V2, msgs: &[Message]) -> Vec<u8> {
    let mut body = v2_messages(msgs, opt.order);
    body.resize(body.len() + opt.gap, 0);
    let code = opt.width.unwrap_or(match body.len() {
        0..=0xff => 0,
        0x100..=0xffff => 1,
        _ => 2,
    });
    let flags =
        code | u8::from(opt.order) << 2 | u8::from(opt.phase.is_some()) << 4 | u8::from(opt.times.is_some()) << 5;
    let mut w = W::new().bytes(b"OHDR").u8(2).u8(flags);
    if let Some(t) = opt.times {
        for v in t {
            w = w.u32(v);
        }
    }
    if let Some((a, b)) = opt.phase {
        w = w.u16(a).u16(b);
    }
    w = w.uint(body.len() as u64, 1 << code).bytes(&body);
    let sum = lookup3(&w.0, 0);
    w.u32(sum).done()
}

/// A version 2 continuation block (IV.A.2.q): `OCHK`, the messages, a gap, the checksum of everything before it.
pub fn ochk(order: bool, msgs: &[Message], gap: usize) -> Vec<u8> {
    let w = W::new().bytes(b"OCHK").bytes(&v2_messages(msgs, order)).zeros(gap);
    let sum = lookup3(&w.0, 0);
    w.u32(sum).done()
}

// ---------------------------------------------------------------------------------------------------------------------
// The file: blocks at addresses, the superblock written last.

/// The file being written. Addresses are relative to the superblock (II.A, "Base Address"); a user block of
/// `userblock` bytes (0 or 512, 1024, ...) comes before it.
pub struct FileBuilder {
    pub s: Sizes,
    pub bytes: Vec<u8>,
    pub version: u8,
    pub base: usize,
    sb_len: usize,
    /// Absolute byte ranges covered by a checksum (superblock 2 and 3, version 2 headers, `OCHK` blocks).
    pub checksummed: Vec<(usize, usize)>,
    /// Group leaf node K and group internal node K (II.A; the defaults 4 and 16).
    pub leaf_k: usize,
    pub internal_k: usize,
}

impl FileBuilder {
    pub fn new(version: u8, s: Sizes, userblock: usize) -> FileBuilder {
        let sb_len = match version {
            0 | 1 => 8 + 8 + 4 + 4 + if version == 1 { 4 } else { 0 } + 4 * s.offsets + 2 * s.offsets + 24,
            _ => 8 + 4 + 4 * s.offsets + 4,
        };
        let mut bytes = vec![0u8; userblock + sb_len];
        bytes.resize(bytes.len().div_ceil(8) * 8, 0);
        FileBuilder {
            s,
            bytes,
            version,
            base: userblock,
            sb_len,
            checksummed: Vec::new(),
            leaf_k: 4,
            internal_k: 16,
        }
    }

    /// Append a block at the next multiple of 8 and return its address.
    pub fn append(&mut self, block: &[u8]) -> u64 {
        self.bytes.resize(self.bytes.len().div_ceil(8) * 8, 0);
        let at = self.bytes.len();
        self.bytes.extend_from_slice(block);
        (at - self.base) as u64
    }

    /// Append a block whose last 4 bytes are a checksum of the rest, and record its range.
    pub fn append_checked(&mut self, block: &[u8]) -> u64 {
        let a = self.append(block);
        let at = self.base + a as usize;
        self.checksummed.push((at, at + block.len()));
        a
    }

    /// A local heap (III.D) holding the names (offset 0 is the empty string), and the offset of each name; the data
    /// segment is a separate block. Names are 8-byte aligned ("Objects within a local heap should be aligned on an
    /// 8-byte boundary").
    pub fn local_heap(&mut self, names: &[&str]) -> (u64, Vec<u64>) {
        let mut seg = vec![0u8; 8];
        let mut offs = Vec::new();
        for n in names {
            offs.push(seg.len() as u64);
            seg.extend_from_slice(n.as_bytes());
            seg.push(0);
            seg.resize(seg.len().div_ceil(8) * 8, 0);
        }
        let data = self.append(&seg);
        let s = self.s;
        let free = if s.lengths == 8 {
            UNDEF
        } else {
            (1u64 << (8 * s.lengths)) - 1
        };
        let heap = W::new()
            .bytes(b"HEAP")
            .u8(0)
            .zeros(3)
            .len(seg.len() as u64, s)
            .len(free, s)
            .addr(data, s)
            .done();
        (self.append(&heap), offs)
    }

    /// A symbol table node (III.B): `SNOD`, version 1, reserved, the number of symbols, then 2K entries (K the group
    /// leaf node K), the unused ones zero. An entry (III.C): name offset, object header address, cache type (4 bytes),
    /// 4 reserved bytes, 16 bytes of scratch-pad (cache type 0: nothing cached).
    pub fn symbol_node(&mut self, entries: &[(u64, u64)]) -> u64 {
        let s = self.s;
        let mut w = W::new().bytes(b"SNOD").u8(1).u8(0).u16(entries.len() as u16);
        for &(name, obj) in entries {
            w = w.addr(name, s).addr(obj, s).u32(0).u32(0).zeros(16);
        }
        let unused = (2 * self.leaf_k).saturating_sub(entries.len());
        w = w.zeros(unused * (2 * s.offsets + 24));
        self.append(&w.done())
    }

    /// A version 1 B-tree node of type 0 (III.A.1): `TREE`, type 0, level, entries used, left and right siblings
    /// (written undefined), then keys (size of lengths: heap offsets) interleaved with child addresses, room for 2K
    /// children (K the group internal node K). `keys` has one more entry than `children`.
    pub fn btree_node(&mut self, level: u8, keys: &[u64], children: &[u64]) -> u64 {
        let s = self.s;
        let mut w = W::new()
            .bytes(b"TREE")
            .u8(0)
            .u8(level)
            .u16(children.len() as u16)
            .addr(UNDEF, s)
            .addr(UNDEF, s);
        for (i, &c) in children.iter().enumerate() {
            w = w.len(keys[i], s).addr(c, s);
        }
        w = w.len(keys[children.len()], s);
        let unused = (2 * self.internal_k).saturating_sub(children.len());
        w = w.zeros(unused * (s.lengths + s.offsets));
        self.append(&w.done())
    }

    /// An old-style group's B-tree and local heap for `entries` (name, object header address), sorted by name: symbol
    /// table nodes of at most `per_node` entries, level-0 B-tree nodes over at most `per_leaf` of them, and a level-1
    /// root when there is more than one level-0 node. The key before child i is the heap offset of the last name in
    /// child i-1 (III.A.1: "the object described by key[i] is the greatest object contained in child[i-1]"); key 0 is
    /// offset 0, the empty string. Returns (B-tree address, heap address).
    pub fn old_group(&mut self, entries: &[(String, u64)], per_node: usize, per_leaf: usize) -> (u64, u64) {
        let mut e: Vec<&(String, u64)> = entries.iter().collect();
        e.sort_by(|a, b| a.0.cmp(&b.0));
        let names: Vec<&str> = e.iter().map(|x| x.0.as_str()).collect();
        let (heap, offs) = self.local_heap(&names);
        let idx: Vec<usize> = (0..e.len()).collect();
        let mut nodes = Vec::new(); // (address, last name offset)
        for part in idx.chunks(per_node.max(1)) {
            let list: Vec<(u64, u64)> = part.iter().map(|&i| (offs[i], e[i].1)).collect();
            nodes.push((self.symbol_node(&list), offs[*part.last().unwrap()]));
        }
        let mut leaves = Vec::new();
        for part in nodes.chunks(per_leaf.max(1)) {
            let mut keys = vec![0];
            keys.extend(part.iter().map(|n| n.1));
            let children: Vec<u64> = part.iter().map(|n| n.0).collect();
            leaves.push((self.btree_node(0, &keys, &children), part.last().unwrap().1));
        }
        if nodes.is_empty() {
            leaves.push((self.btree_node(0, &[0], &[]), 0));
        }
        let root = if leaves.len() == 1 {
            leaves[0].0
        } else {
            let mut keys = vec![0];
            keys.extend(leaves.iter().map(|n| n.1));
            let children: Vec<u64> = leaves.iter().map(|n| n.0).collect();
            self.btree_node(1, &keys, &children)
        };
        (root, heap)
    }

    /// Write the superblock (II.A) and return the file. Versions 0 and 1: versions of free space, root entry and shared
    /// header format 0, sizes, group leaf and internal node K, flags 0, (version 1: indexed storage K 32 and 2 reserved
    /// bytes), base address 0, free-space address undefined, end-of-file address, driver block undefined, and the root
    /// group symbol table entry (name offset 0, the root's header, cache type 1 with the B-tree and heap addresses when
    /// `root_cache` is given). Versions 2 and 3: sizes, flags 0, base 0, extension undefined, end of file, the root's
    /// header, the checksum. Gives the bytes and the checksummed ranges.
    pub fn finish(mut self, root: u64, root_cache: Option<(u64, u64)>) -> Written {
        self.bytes.resize(self.bytes.len().div_ceil(8) * 8, 0);
        let s = self.s;
        let eof = (self.bytes.len() - self.base) as u64;
        let mut w = W::new().bytes(&SIGNATURE).u8(self.version);
        if self.version < 2 {
            w = w.u8(0).u8(0).u8(0).u8(0).u8(s.offsets as u8).u8(s.lengths as u8).u8(0);
            w = w.u16(self.leaf_k as u16).u16(self.internal_k as u16).u32(0);
            if self.version == 1 {
                w = w.u16(32).u16(0);
            }
            w = w.addr(0, s).addr(UNDEF, s).addr(eof, s).addr(UNDEF, s);
            w = w.addr(0, s).addr(root, s);
            w = match root_cache {
                Some((bt, heap)) => w.u32(1).u32(0).addr(bt, s).addr(heap, s).zeros(16 - 2 * s.offsets),
                None => w.u32(0).u32(0).zeros(16),
            };
        } else {
            w = w.u8(s.offsets as u8).u8(s.lengths as u8).u8(0);
            w = w.addr(0, s).addr(UNDEF, s).addr(eof, s).addr(root, s);
            let sum = lookup3(&w.0, 0);
            w = w.u32(sum);
            self.checksummed.push((self.base, self.base + w.0.len()));
        }
        let sb = w.done();
        assert_eq!(sb.len(), self.sb_len, "superblock length");
        self.bytes[self.base..self.base + sb.len()].copy_from_slice(&sb);
        Written {
            bytes: self.bytes,
            checksummed: self.checksummed,
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// Whole files from a tree.

/// An attribute: name, type, shape (empty: scalar) and raw element bytes.
#[derive(Clone, Debug)]
pub struct Attr {
    pub name: String,
    pub dt: Dtype,
    pub shape: Vec<u64>,
    pub raw: Vec<u8>,
}

/// How a data set's bytes are stored.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Place {
    Compact,
    Contiguous,
    /// A contiguous layout with an undefined address (storage not allocated).
    Unallocated,
    /// A chunked layout (version 3) with an undefined B-tree address.
    Chunked,
}

/// A data set.
#[derive(Clone, Debug)]
pub struct Data {
    pub dt: Dtype,
    pub shape: Vec<u64>,
    pub raw: Vec<u8>,
    pub place: Place,
    pub attrs: Vec<Attr>,
    /// Flags of the datatype message (bit 1: shared).
    pub dt_flags: u8,
    /// The dataspace message bytes as given, instead of the encoded shape.
    pub space: Option<Vec<u8>>,
    /// Further messages of the header.
    pub extra: Vec<Message>,
}

impl Data {
    pub fn new(dt: Dtype, shape: Vec<u64>, raw: Vec<u8>, place: Place) -> Data {
        Data {
            dt,
            shape,
            raw,
            place,
            attrs: Vec::new(),
            dt_flags: 0,
            space: None,
            extra: Vec::new(),
        }
    }
}

/// A group.
#[derive(Clone, Debug, Default)]
pub struct Group {
    pub attrs: Vec<Attr>,
    pub children: Vec<(String, Node)>,
    /// Soft links: name and value (new style only).
    pub soft: Vec<(String, String)>,
    /// New style: a link info message that names a fractal heap (dense storage) at this address.
    pub dense_links: Option<u64>,
    /// An attribute info message that names a fractal heap at this address.
    pub dense_attrs: Option<u64>,
    /// Put the messages from this index on into a continuation block.
    pub split: Option<usize>,
}

/// A node of a tree.
#[derive(Clone, Debug)]
pub enum Node {
    Group(Group),
    Data(Data),
}

/// The form of a file written by [`write_tree`].
#[derive(Clone, Debug)]
pub struct Style {
    /// 0 or 1: old-style groups, version 1 headers, dataspace version 1; 2 or 3: new-style compact groups, version 2
    /// headers, dataspace version 2.
    pub superblock: u8,
    pub sizes: Sizes,
    pub userblock: usize,
    /// The layout message versions, used in turn by the data sets in the order they are written (1 or 2 for old
    /// style, 3 or 4 for new style).
    pub layouts: Vec<u8>,
    /// The attribute message version (1 to 3).
    pub attribute: u8,
    /// Version 2 header options (new style).
    pub v2: V2,
    /// Old style: entries per symbol table node and symbol table nodes per level-0 B-tree node.
    pub per_node: usize,
    pub per_leaf: usize,
    /// The datatype message version.
    pub datatype: u8,
}

impl Style {
    pub fn old(superblock: u8, sizes: Sizes) -> Style {
        Style {
            superblock,
            sizes,
            userblock: 0,
            layouts: vec![1, 2],
            attribute: 1,
            v2: V2::default(),
            per_node: 8,
            per_leaf: 2,
            datatype: 1,
        }
    }
    pub fn new(superblock: u8, sizes: Sizes) -> Style {
        Style {
            superblock,
            sizes,
            userblock: 0,
            layouts: vec![3, 4],
            attribute: 3,
            v2: V2::default(),
            per_node: 8,
            per_leaf: 2,
            datatype: 1,
        }
    }
    fn old_style(&self) -> bool {
        self.superblock < 2
    }
}

/// The written file and the facts a test needs about it.
pub struct Written {
    pub bytes: Vec<u8>,
    /// Absolute byte ranges covered by a checksum.
    pub checksummed: Vec<(usize, usize)>,
}

/// Write a whole file whose root group is `root`.
pub fn write_tree(root: &Group, style: &Style) -> Written {
    let mut fb = FileBuilder::new(style.superblock, style.sizes, style.userblock);
    let mut turn = 0usize;
    let (addr, cache) = write_group(&mut fb, root, style, &mut turn);
    fb.finish(addr, if style.old_style() { cache } else { None })
}

fn attr_messages(attrs: &[Attr], style: &Style) -> Vec<Message> {
    let s = style.sizes;
    attrs
        .iter()
        .map(|a| {
            let space = if style.attribute == 1 || style.old_style() {
                dataspace_v1(s, &a.shape, None)
            } else {
                dataspace_v2(s, u8::from(!a.shape.is_empty()), &a.shape)
            };
            msg(
                kind::ATTRIBUTE,
                attribute(
                    style.attribute,
                    &a.name,
                    &datatype(&a.dt, style.datatype),
                    &space,
                    &a.raw,
                ),
            )
        })
        .collect()
}

/// Write an object header with `msgs`, the ones from `split` on in a continuation block. Returns its address.
fn write_header(fb: &mut FileBuilder, mut msgs: Vec<Message>, split: Option<usize>, style: &Style) -> u64 {
    let s = fb.s;
    let total = msgs.len();
    if let Some(at) = split.filter(|&at| at < msgs.len()) {
        let rest = msgs.split_off(at);
        let (addr, len) = if style.old_style() {
            let block = v1_messages(&rest);
            (fb.append(&block), block.len())
        } else {
            let block = ochk(
                style.v2.order,
                &rest,
                style.v2.gap.min(if style.v2.order { 5 } else { 3 }),
            );
            (fb.append_checked(&block), block.len())
        };
        msgs.push(msg(kind::CONTINUATION, continuation(s, addr, len as u64)));
    }
    if style.old_style() {
        fb.append(&ohdr_v1(&msgs, total + usize::from(split.is_some())))
    } else {
        fb.append_checked(&ohdr_v2(style.v2, &msgs))
    }
}

fn write_data(fb: &mut FileBuilder, d: &Data, style: &Style, turn: &mut usize) -> u64 {
    let s = fb.s;
    let lv = style.layouts[*turn % style.layouts.len()];
    *turn += 1;
    let storage = match d.place {
        Place::Compact => Some(Storage::Compact(d.raw.clone())),
        Place::Contiguous => Some(Storage::Contiguous(fb.append(&d.raw), d.raw.len() as u64)),
        Place::Unallocated => Some(Storage::Contiguous(UNDEF, d.raw.len() as u64)),
        Place::Chunked => None,
    };
    let layout = match &storage {
        Some(st) if lv <= 2 => layout_v12(lv, s, &d.shape, st),
        Some(st) => layout_v34(lv, s, st),
        None => layout_v3_chunked(s, UNDEF, &d.shape, d.dt.size() as u32),
    };
    let space = d.space.clone().unwrap_or_else(|| {
        if style.old_style() {
            dataspace_v1(s, &d.shape, None)
        } else {
            dataspace_v2(s, u8::from(!d.shape.is_empty()), &d.shape)
        }
    });
    let mut msgs = vec![
        msg(kind::DATASPACE, space),
        Message {
            kind: kind::DATATYPE,
            flags: d.dt_flags,
            data: datatype(&d.dt, style.datatype),
        },
        msg(kind::LAYOUT, layout),
    ];
    msgs.extend(d.extra.iter().cloned());
    msgs.extend(attr_messages(&d.attrs, style));
    write_header(fb, msgs, None, style)
}

/// Returns the group's header address and, for an old-style group, its (B-tree, heap) addresses.
fn write_group(fb: &mut FileBuilder, g: &Group, style: &Style, turn: &mut usize) -> (u64, Option<(u64, u64)>) {
    let s = fb.s;
    let mut entries = Vec::new();
    for (name, node) in &g.children {
        let a = match node {
            Node::Group(c) => write_group(fb, c, style, turn).0,
            Node::Data(d) => write_data(fb, d, style, turn),
        };
        entries.push((name.clone(), a));
    }
    let mut msgs = Vec::new();
    let mut cache = None;
    if style.old_style() {
        let (bt, heap) = fb.old_group(&entries, style.per_node, style.per_leaf);
        cache = Some((bt, heap));
        msgs.extend(attr_messages(&g.attrs, style));
        msgs.push(msg(kind::SYMBOL_TABLE, symbol_table(s, bt, heap)));
    } else {
        let heap = g.dense_links.unwrap_or(UNDEF);
        msgs.push(msg(kind::LINK_INFO, link_info(s, heap, heap)));
        msgs.push(msg(kind::GROUP_INFO, group_info()));
        let order = |i: usize| if style.v2.order { Some(i as u64) } else { None };
        for (i, (name, a)) in entries.iter().enumerate() {
            msgs.push(msg(kind::LINK, link_hard(s, name, *a, order(i))));
        }
        for (name, value) in &g.soft {
            msgs.push(msg(kind::LINK, link_soft(name, value)));
        }
        msgs.push(msg(kind::MODIFICATION_TIME, modification_time(1_765_000_000)));
        msgs.extend(attr_messages(&g.attrs, style));
    }
    if let Some(h) = g.dense_attrs {
        msgs.push(msg(kind::ATTRIBUTE_INFO, attribute_info(s, h, h)));
    }
    (write_header(fb, msgs, g.split, style), cache)
}
