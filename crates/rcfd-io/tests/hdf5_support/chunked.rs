//! ADR 1212, F-014: a byte builder of chunked HDF5 data sets, written field by field from the public *HDF5 File Format
//! Specification Version 3.0* (sections III.A.1, III.A.2, IV.A.2.i, IV.A.2.l, VII), RFC 1950 (section 2.2), RFC 1951
//! (sections 3.2.3, 3.2.4) and RFC 1146 (appendix II), with the readings R1 to R10 of ADR 1212 where the specification
//! leaves a field open. It shares no code with the reader `rcfd_io::hdf5`; it uses part A's builder
//! (`hdf5_support/mod.rs`, ADR 1211) without editing it, and is included by `hdf5_chunked_f014.rs` with `#[path]`.
//!
//! A file is written in the order: superblock, (old style: the root group's heap, symbol table node and B-tree), root
//! object header, data set headers, index structures, chunk data. The root header is not the last thing written and the
//! chunk data is (ADR 1210 Addendum 1, item 3). Forward addresses are filled by writing the file twice.

#![allow(dead_code)]

use crate::hdf5_support::{
    dataspace_v1, dataspace_v2, datatype, group_info, kind, link_hard, link_info, lookup3, msg, ohdr_v1, ohdr_v2,
    symbol_table, Dtype, FileBuilder, Sizes, UNDEF, V2, W,
};
use std::collections::HashMap;

/// Offsets and lengths of 8 bytes.
pub const S8: Sizes = Sizes { offsets: 8, lengths: 8 };

/// Filter ids (IV.A.2.l).
pub const DEFLATE: u16 = 1;
pub const SHUFFLE: u16 = 2;
pub const FLETCHER32: u16 = 3;

/// The chunk index of a data set.
#[derive(Clone, Debug)]
pub enum Ix {
    /// Layout version 1, 2 or 3 and the version 1 B-tree of type 1, `per_leaf` chunks per level-0 node (a level-1 root
    /// above more than one).
    V1 { layout: u8, per_leaf: usize },
    /// Layout version 4 and the single chunk index (VII.A); filtered when flag bit 1 is set.
    Single,
    /// Layout version 4 and the implicit index (VII.B).
    Implicit,
    /// Layout version 4 and the fixed array (VII.C); `w` the width of a filtered element's chunk size.
    Fixed { page_bits: u8, w: usize },
    /// Layout version 4 and the extensible array (VII.D), its chunks in `elmts` index block elements, `spare` undefined
    /// address slots after them, and the header's "Num Data Blks".
    Extensible {
        elmts: u8,
        w: usize,
        spare: usize,
        data_blocks: u64,
    },
    /// Layout version 4 and the version 2 B-tree (VII.E, III.A.2) of `node` bytes per node and record type `kind`.
    Bt2 { node: u32, w: usize, kind: u8 },
}

/// A chunked data set.
#[derive(Clone, Debug)]
pub struct Set {
    pub name: &'static str,
    pub dt: Dtype,
    pub shape: Vec<u64>,
    pub chunk: Vec<u64>,
    /// The whole array, C order (IV.B).
    pub full: Vec<u8>,
    /// Filter ids in the order they are applied.
    pub filters: Vec<u16>,
    /// Filter pipeline message version (1 or 2).
    pub pipeline: u8,
    /// Filter masks of chunks (by chunk index of VII.B).
    pub masks: Vec<(u64, u32)>,
    /// Chunks not allocated (by chunk index).
    pub skip: Vec<u64>,
    pub ix: Ix,
    /// Layout version 4 flags (bit 0: partial edge chunks unfiltered; bit 1: a filtered single chunk).
    pub flags: u8,
    /// Layout version 4 "Dimension Size Encoded Length".
    pub enc: usize,
    /// Deflate by the hand-written stream of stored blocks instead of `miniz_oxide`.
    pub hand: bool,
    /// The layout's index address undefined and no chunk written.
    pub undefined_index: bool,
    /// The layout's last size one more than the element size.
    pub bad_elem: bool,
    /// The FLG byte of every deflate stream changed so that FCHECK fails.
    pub bad_zlib: bool,
    /// The last byte of the first chunk changed (a Fletcher-32 mismatch when Fletcher-32 is the last filter).
    pub bad_fletcher: bool,
    /// More header messages (type, data), after the layout and the filter pipeline (ADR 1239: fill value messages).
    pub extra: Vec<(u16, Vec<u8>)>,
}

impl Set {
    pub fn new(name: &'static str, dt: Dtype, shape: &[u64], chunk: &[u64], full: Vec<u8>, ix: Ix) -> Set {
        Set {
            name,
            dt,
            shape: shape.to_vec(),
            chunk: chunk.to_vec(),
            full,
            filters: Vec::new(),
            pipeline: 2,
            masks: Vec::new(),
            skip: Vec::new(),
            ix,
            flags: 0,
            enc: 4,
            hand: false,
            undefined_index: false,
            bad_elem: false,
            bad_zlib: false,
            bad_fletcher: false,
            extra: Vec::new(),
        }
    }
    pub fn with_filters(mut self, version: u8, ids: &[u16]) -> Set {
        self.pipeline = version;
        self.filters = ids.to_vec();
        self
    }
    fn elem(&self) -> usize {
        self.dt.size()
    }
    fn filtered(&self) -> bool {
        !self.filters.is_empty()
    }
    /// Chunks along each dimension.
    fn grid(&self) -> Vec<u64> {
        self.shape
            .iter()
            .zip(&self.chunk)
            .map(|(s, c)| s.div_ceil(*c))
            .collect()
    }
    fn total(&self) -> u64 {
        self.grid().iter().product()
    }
    /// The element offset of the chunk of index `i` (VII.B: the index increases fastest along the last dimension).
    pub fn offset_of(&self, i: u64) -> Vec<u64> {
        let g = self.grid();
        let mut out = vec![0; g.len()];
        let mut i = i;
        for d in (0..g.len()).rev() {
            out[d] = (i % g[d]) * self.chunk[d];
            i /= g[d];
        }
        out
    }
    fn chunk_bytes(&self) -> usize {
        self.chunk.iter().product::<u64>() as usize * self.elem()
    }
}

/// Adler-32 (RFC 1950 section 2.2): s1 the sum of the bytes plus 1, s2 the sum of the s1 values, modulo 65521.
pub fn adler32(data: &[u8]) -> u32 {
    let (mut s1, mut s2) = (1u32, 0u32);
    for &b in data {
        s1 = (s1 + u32::from(b)) % 65521;
        s2 = (s2 + s1) % 65521;
    }
    s2 << 16 | s1
}

/// A zlib stream (RFC 1950 section 2.2: CMF 0x78, CM 8 and CINFO 7; FLG 0x01, so that CMF·256+FLG = 30721 = 31·991)
/// of stored deflate blocks (RFC 1951 3.2.3: BFINAL, BTYPE 00; 3.2.4: LEN and NLEN least significant byte first, the
/// bytes), then the Adler-32 most significant byte first. Written by hand, independent of `miniz_oxide`.
pub fn hand_zlib(data: &[u8]) -> Vec<u8> {
    let mut w = W::new().u8(0x78).u8(0x01);
    let blocks: Vec<&[u8]> = if data.is_empty() {
        vec![&[][..]]
    } else {
        data.chunks(65535).collect()
    };
    for (i, b) in blocks.iter().enumerate() {
        let len = b.len() as u16;
        w = w.u8(u8::from(i + 1 == blocks.len())).u16(len).u16(!len).bytes(b);
    }
    w.bytes(&adler32(data).to_be_bytes()).done()
}

/// Shuffle (ADR 1212, R9): plane j holds byte j of every element.
pub fn shuffle(b: &[u8], elem: usize) -> Vec<u8> {
    let n = b.len() / elem;
    let mut out = vec![0; b.len()];
    for i in 0..n {
        for j in 0..elem {
            out[j * n + i] = b[i * elem + j];
        }
    }
    out
}

/// Fletcher's 16-bit algorithm (RFC 1146 appendix II; ADR 1212, R10): 16-bit quantities first byte high, an odd byte
/// padded with zero, one's-complement sums; B·65536 + A.
pub fn fletcher32(d: &[u8]) -> u32 {
    let ones = |x: u32, y: u32| {
        let s = x + y;
        (s & 0xffff) + (s >> 16)
    };
    let (mut a, mut b) = (0u32, 0u32);
    let mut i = 0;
    while i < d.len() {
        let hi = u32::from(d[i]);
        let lo = d.get(i + 1).map_or(0, |&x| u32::from(x));
        a = ones(a, hi * 256 + lo);
        b = ones(b, a);
        i += 2;
    }
    b << 16 | a
}

/// The filter pipeline message (IV.A.2.l). Version 1: version, count, 6 reserved bytes; each filter: id, name length,
/// flags, number of client values, the name padded to 8, the values (4 bytes each), 4 bytes of padding for an odd count.
/// Version 2: version, count; each: id, the name length only for ids of 256 or more, flags, count, the name, the values.
pub fn pipeline(version: u8, ids: &[u16], elem: usize) -> Vec<u8> {
    let mut w = W::new().u8(version).u8(ids.len() as u8);
    if version == 1 {
        w = w.zeros(6);
    }
    for &id in ids {
        let name = match id {
            DEFLATE => "deflate",
            SHUFFLE => "shuffle",
            FLETCHER32 => "fletcher32",
            _ => "other",
        };
        let mut nm = name.as_bytes().to_vec();
        nm.push(0);
        nm.resize(nm.len().div_ceil(8) * 8, 0);
        let values: Vec<u32> = match id {
            DEFLATE => vec![6],
            SHUFFLE => vec![elem as u32],
            _ => vec![],
        };
        let named = version == 1 || id >= 256;
        w = w.u16(id);
        if named {
            w = w.u16(nm.len() as u16);
        }
        w = w.u16(0).u16(values.len() as u16);
        if named {
            w = w.bytes(&nm);
        }
        for v in &values {
            w = w.u32(*v);
        }
        if version == 1 && values.len() % 2 == 1 {
            w = w.zeros(4);
        }
    }
    w.done()
}

/// The bytes of the chunk at `offset`, C order; elements past the extent 0xEE.
fn cut(x: &Set, offset: &[u64]) -> Vec<u8> {
    let e = x.elem();
    let rank = x.shape.len();
    let n: u64 = x.chunk.iter().product();
    let mut out = Vec::new();
    for k in 0..n {
        let mut c = vec![0; rank];
        let mut r = k;
        for d in (0..rank).rev() {
            c[d] = r % x.chunk[d];
            r /= x.chunk[d];
        }
        let g: Vec<u64> = (0..rank).map(|d| offset[d] + c[d]).collect();
        if (0..rank).all(|d| g[d] < x.shape[d]) {
            let lin = (0..rank).fold(0, |acc, d| acc * x.shape[d] + g[d]) as usize;
            out.extend_from_slice(&x.full[lin * e..lin * e + e]);
        } else {
            out.resize(out.len() + e, 0xEE);
        }
    }
    out
}

/// A chunk as stored: its index, offset, bytes after the filters, mask, and whether Fletcher-32 checks its bytes.
#[derive(Clone, Debug)]
pub struct Stored {
    pub idx: u64,
    pub offset: Vec<u64>,
    pub bytes: Vec<u8>,
    pub mask: u32,
    pub fletcher: bool,
}

fn stored(x: &Set, hand: &mut Vec<Vec<u8>>, made: &mut Vec<Vec<u8>>) -> Vec<Stored> {
    if x.undefined_index {
        return Vec::new();
    }
    let mut out: Vec<Stored> = Vec::new();
    for i in (0..x.total()).filter(|i| !x.skip.contains(i)) {
        let offset = x.offset_of(i);
        let raw = cut(x, &offset);
        let partial = (0..x.shape.len()).any(|d| offset[d] + x.chunk[d] > x.shape[d]);
        let mask = x.masks.iter().find(|m| m.0 == i).map_or(0, |m| m.1);
        let mut b = raw;
        let mut fletcher = false;
        if !(x.flags & 1 != 0 && partial) {
            for (k, &id) in x.filters.iter().enumerate() {
                if (mask >> k) & 1 == 1 {
                    continue;
                }
                fletcher = false;
                b = match id {
                    DEFLATE => {
                        let z = if x.hand {
                            hand_zlib(&b)
                        } else {
                            miniz_oxide::deflate::compress_to_vec_zlib(&b, 6)
                        };
                        if x.hand {
                            hand.push(z.clone());
                        } else {
                            made.push(z.clone());
                        }
                        z
                    }
                    SHUFFLE => shuffle(&b, x.elem()),
                    FLETCHER32 => {
                        fletcher = true;
                        let sum = fletcher32(&b);
                        let mut v = b;
                        v.extend_from_slice(&sum.to_le_bytes());
                        v
                    }
                    other => panic!("the builder applies filters 1 to 3 only, not {other}"),
                };
            }
        }
        if x.bad_zlib {
            b[1] ^= 0x01;
        }
        if x.bad_fletcher && out.is_empty() {
            *b.last_mut().unwrap() ^= 0x01;
        }
        out.push(Stored {
            idx: i,
            offset,
            bytes: b,
            mask,
            fletcher,
        });
    }
    out
}

/// The written file and the facts the tests need (absolute byte positions).
pub struct Built {
    pub bytes: Vec<u8>,
    /// Blocks whose last 4 bytes are a lookup3 checksum of the rest.
    pub checksummed: Vec<(usize, usize)>,
    /// Stored chunks whose last filter is Fletcher-32.
    pub fletcher: Vec<(usize, usize)>,
    /// The root group's object header.
    pub root: usize,
    pub first_chunk: usize,
    pub chunk_end: usize,
    /// (signature, data set, position) of every index structure.
    pub sigs: Vec<(&'static str, &'static str, usize)>,
    /// The depth of each version 2 B-tree.
    pub depth: HashMap<&'static str, u16>,
    /// Deflate streams written by hand, and made by `miniz_oxide`.
    pub hand: Vec<Vec<u8>>,
    pub made: Vec<Vec<u8>>,
}

/// Write a file of superblock 0 (old-style root group, version 1 headers) or 2 (new style, version 2 headers) holding
/// `sets` in its root group.
pub fn write(superblock: u8, sets: &[Set]) -> Built {
    let (_, first) = pass(superblock, sets, &HashMap::new());
    let (built, second) = pass(superblock, sets, &first);
    assert_eq!(first, second, "both passes give the same addresses");
    built
}

struct Pass<'a> {
    fb: FileBuilder,
    known: &'a HashMap<String, u64>,
    at: HashMap<String, u64>,
    sigs: Vec<(&'static str, &'static str, usize)>,
    depth: HashMap<&'static str, u16>,
}

impl Pass<'_> {
    fn get(&self, k: &str) -> u64 {
        self.known.get(k).copied().unwrap_or(0)
    }
    fn put(&mut self, k: String, a: u64) {
        self.at.insert(k, a);
    }
    fn sig(&mut self, s: &'static str, set: &'static str, a: u64) {
        self.sigs.push((s, set, a as usize));
    }
}

fn pass(sb: u8, sets: &[Set], known: &HashMap<String, u64>) -> (Built, HashMap<String, u64>) {
    let s = S8;
    let (mut hand, mut made) = (Vec::new(), Vec::new());
    let chunks: Vec<Vec<Stored>> = sets.iter().map(|x| stored(x, &mut hand, &mut made)).collect();
    let mut p = Pass {
        fb: FileBuilder::new(sb, s, 0),
        known,
        at: HashMap::new(),
        sigs: Vec::new(),
        depth: HashMap::new(),
    };
    // the root group
    let entries: Vec<(String, u64)> = sets
        .iter()
        .map(|x| (x.name.to_string(), p.get(&format!("h:{}", x.name))))
        .collect();
    let (root, cache) = if sb < 2 {
        let (bt, heap) = p.fb.old_group(&entries, 8, 2);
        let h = ohdr_v1(&[msg(kind::SYMBOL_TABLE, symbol_table(s, bt, heap))], 1);
        (p.fb.append(&h), Some((bt, heap)))
    } else {
        let mut m = vec![
            msg(kind::LINK_INFO, link_info(s, UNDEF, UNDEF)),
            msg(kind::GROUP_INFO, group_info()),
        ];
        for (n, a) in &entries {
            m.push(msg(kind::LINK, link_hard(s, n, *a, None)));
        }
        (p.fb.append_checked(&ohdr_v2(V2::default(), &m)), None)
    };
    // the data set headers
    for (x, st) in sets.iter().zip(&chunks) {
        let layout = layout_message(x, st, &p);
        let space = if sb < 2 {
            dataspace_v1(s, &x.shape, None)
        } else {
            dataspace_v2(s, 1, &x.shape)
        };
        let mut m = vec![
            msg(kind::DATASPACE, space),
            msg(kind::DATATYPE, datatype(&x.dt, 1)),
            msg(kind::LAYOUT, layout),
        ];
        if x.filtered() {
            m.push(msg(kind::FILTER_PIPELINE, pipeline(x.pipeline, &x.filters, x.elem())));
        }
        m.extend(x.extra.iter().map(|(k, d)| msg(*k, d.clone())));
        let h = if sb < 2 {
            p.fb.append(&ohdr_v1(&m, m.len()))
        } else {
            p.fb.append_checked(&ohdr_v2(V2::default(), &m))
        };
        p.put(format!("h:{}", x.name), h);
    }
    // the index structures
    for (x, st) in sets.iter().zip(&chunks) {
        if x.undefined_index {
            continue;
        }
        let a = match &x.ix {
            Ix::V1 { per_leaf, .. } if !st.is_empty() => Some(v1_btree(&mut p, x, st, *per_leaf)),
            Ix::Fixed { page_bits, w } => Some(fixed(&mut p, x, st, *page_bits, *w)),
            Ix::Extensible {
                elmts,
                w,
                spare,
                data_blocks,
            } => Some(extensible(&mut p, x, st, *elmts, *w, *spare, *data_blocks)),
            Ix::Bt2 { node, w, kind } => Some(bt2(&mut p, x, st, *node, *w, *kind)),
            _ => None,
        };
        if let Some(a) = a {
            p.put(format!("i:{}", x.name), a);
        }
    }
    // the chunks, last
    let mut fletcher = Vec::new();
    let mut first_chunk = usize::MAX;
    let mut chunk_end = 0;
    for (x, st) in sets.iter().zip(&chunks) {
        if matches!(x.ix, Ix::Implicit) && !st.is_empty() {
            let block: Vec<u8> = st.iter().flat_map(|c| c.bytes.clone()).collect();
            let a = p.fb.append(&block);
            p.put(format!("c:{}:0", x.name), a);
            first_chunk = first_chunk.min(a as usize);
            chunk_end = a as usize + block.len();
            continue;
        }
        for c in st {
            let a = p.fb.append(&c.bytes);
            p.put(format!("c:{}:{}", x.name, c.idx), a);
            first_chunk = first_chunk.min(a as usize);
            chunk_end = a as usize + c.bytes.len();
            if c.fletcher {
                fletcher.push((a as usize, a as usize + c.bytes.len()));
            }
        }
    }
    let Pass {
        fb, at, sigs, depth, ..
    } = p;
    let w = fb.finish(root, cache);
    (
        Built {
            bytes: w.bytes,
            checksummed: w.checksummed,
            fletcher,
            root: root as usize,
            first_chunk,
            chunk_end,
            sigs,
            depth,
            hand,
            made,
        },
        at,
    )
}

/// The data layout message (IV.A.2.i) of a chunked data set; rank + 1 sizes, the last the element size (R1).
fn layout_message(x: &Set, st: &[Stored], p: &Pass) -> Vec<u8> {
    let s = S8;
    let elem = x.elem() as u64 + u64::from(x.bad_elem);
    let index = |p: &Pass| {
        if x.undefined_index {
            UNDEF
        } else {
            p.get(&format!("i:{}", x.name))
        }
    };
    match &x.ix {
        Ix::V1 { layout, .. } => {
            let addr = if st.is_empty() { UNDEF } else { index(p) };
            let mut w = match layout {
                1 | 2 => W::new()
                    .u8(*layout)
                    .u8(x.chunk.len() as u8 + 1)
                    .u8(2)
                    .zeros(5)
                    .addr(addr, s),
                _ => W::new().u8(3).u8(2).u8(x.chunk.len() as u8 + 1).addr(addr, s),
            };
            for &c in &x.chunk {
                w = w.u32(c as u32);
            }
            w.u32(elem as u32).done()
        }
        ix => {
            let mut w = W::new()
                .u8(4)
                .u8(2)
                .u8(x.flags)
                .u8(x.chunk.len() as u8 + 1)
                .u8(x.enc as u8);
            for &c in &x.chunk {
                w = w.uint(c, x.enc);
            }
            w = w.uint(elem, x.enc);
            let chunk0 = if st.is_empty() {
                UNDEF
            } else {
                p.get(&format!("c:{}:0", x.name))
            };
            match ix {
                Ix::Single => {
                    w = w.u8(1);
                    if x.flags & 2 != 0 {
                        let (len, mask) = st.first().map_or((0, 0), |c| (c.bytes.len() as u64, c.mask));
                        w = w.len(len, s).u32(mask);
                    }
                    w.addr(chunk0, s).done()
                }
                Ix::Implicit => w.u8(2).addr(chunk0, s).done(),
                Ix::Fixed { page_bits, .. } => w.u8(3).u8(*page_bits).addr(index(p), s).done(),
                Ix::Extensible { elmts, .. } => w.u8(4).u8(32).u8(*elmts).u8(4).u8(16).u8(10).addr(index(p), s).done(),
                Ix::Bt2 { node, .. } => w.u8(5).u32(*node).u8(100).u8(40).addr(index(p), s).done(),
                Ix::V1 { .. } => unreachable!(),
            }
        }
    }
}

/// A type 1 B-tree key: chunk size, filter mask, offsets.
type Key = (u64, u32, Vec<u64>);

/// A type 1 B-tree key (III.A.1): chunk size (4), filter mask (4), rank + 1 offsets of 8 bytes, the last 0.
fn key(w: W, k: &Key) -> W {
    let mut w = w.u32(k.0 as u32).u32(k.1);
    for &o in &k.2 {
        w = w.u64(o);
    }
    w.u64(0)
}

/// A version 1 B-tree node of type 1 (III.A.1): `TREE`, type 1, level, entries, siblings undefined, keys and children.
fn tree_node(p: &mut Pass, set: &'static str, level: u8, entries: &[(Key, u64)], last: &Key) -> u64 {
    let s = S8;
    let mut w = W::new()
        .bytes(b"TREE")
        .u8(1)
        .u8(level)
        .u16(entries.len() as u16)
        .addr(UNDEF, s)
        .addr(UNDEF, s);
    for (k, child) in entries {
        w = key(w, k).addr(*child, s);
    }
    w = key(w, last);
    let a = p.fb.append(&w.done());
    p.sig("TREE", set, a);
    a
}

fn v1_btree(p: &mut Pass, x: &Set, st: &[Stored], per_leaf: usize) -> u64 {
    let keys: Vec<Key> = st
        .iter()
        .map(|c| (c.bytes.len() as u64, c.mask, c.offset.clone()))
        .collect();
    let beyond = (0, 0, x.shape.clone());
    let mut leaves = Vec::new();
    for (j, part) in st.chunks(per_leaf).enumerate() {
        let lo = j * per_leaf;
        let entries: Vec<_> = part
            .iter()
            .enumerate()
            .map(|(i, c)| (keys[lo + i].clone(), p.get(&format!("c:{}:{}", x.name, c.idx))))
            .collect();
        let last = keys.get(lo + part.len()).cloned().unwrap_or_else(|| beyond.clone());
        leaves.push((keys[lo].clone(), tree_node(p, x.name, 0, &entries, &last)));
    }
    if leaves.len() == 1 {
        return leaves[0].1;
    }
    tree_node(p, x.name, 1, &leaves, &beyond)
}

/// One element of a fixed or extensible array (VII.C, VII.D): address, and for filtered chunks the size (`w` bytes)
/// and the filter mask.
fn element(w: W, x: &Set, addr: u64, c: Option<&Stored>, width: usize) -> W {
    let w = w.addr(addr, S8);
    if x.filtered() {
        let (len, mask) = c.map_or((0, 0), |c| (c.bytes.len() as u64, c.mask));
        w.uint(len, width).u32(mask)
    } else {
        w
    }
}

fn chunk_addr(p: &Pass, x: &Set, st: &[Stored], i: u64) -> (u64, Option<Stored>) {
    match st.iter().find(|c| c.idx == i) {
        Some(c) => (p.get(&format!("c:{}:{}", x.name, i)), Some(c.clone())),
        None => (UNDEF, None),
    }
}

/// The fixed array (VII.C): header `FAHD` (version 0, client, entry size, page bits, max entries, data block address,
/// checksum), then the data block `FADB` (version 0, client, header address, the elements, checksum).
fn fixed(p: &mut Pass, x: &Set, st: &[Stored], page_bits: u8, width: usize) -> u64 {
    let s = S8;
    let client = u8::from(x.filtered());
    let entry = 8 + if x.filtered() { width + 4 } else { 0 };
    let db = p.get(&format!("fadb:{}", x.name));
    let h = W::new()
        .bytes(b"FAHD")
        .u8(0)
        .u8(client)
        .u8(entry as u8)
        .u8(page_bits)
        .len(x.total(), s)
        .addr(db, s);
    let sum = lookup3(&h.0, 0);
    let ha = p.fb.append_checked(&h.u32(sum).done());
    p.sig("FAHD", x.name, ha);
    let mut w = W::new().bytes(b"FADB").u8(0).u8(client).addr(ha, s);
    for i in 0..x.total() {
        let (a, c) = chunk_addr(p, x, st, i);
        w = element(w, x, a, c.as_ref(), width);
    }
    let sum = lookup3(&w.0, 0);
    let da = p.fb.append_checked(&w.u32(sum).done());
    p.sig("FADB", x.name, da);
    p.put(format!("fadb:{}", x.name), da);
    ha
}

/// The extensible array (VII.D): header `EAHD` and index block `EAIB` (version 0, client, header address, the
/// elements, `spare` undefined address slots, checksum; ADR 1212, R5).
fn extensible(p: &mut Pass, x: &Set, st: &[Stored], elmts: u8, width: usize, spare: usize, data_blocks: u64) -> u64 {
    let s = S8;
    let client = u8::from(x.filtered());
    let entry = 8 + if x.filtered() { width + 4 } else { 0 };
    let ib = p.get(&format!("eaib:{}", x.name));
    let h = W::new()
        .bytes(b"EAHD")
        .u8(0)
        .u8(client)
        .u8(entry as u8)
        .u8(32) // max nelmts bits
        .u8(elmts)
        .u8(16) // data block min elements
        .u8(4) // secondary block min data pointers
        .u8(10) // max data block page nelmts bits
        .len(0, s) // secondary blocks
        .len(0, s) // secondary block size
        .len(data_blocks, s)
        .len(0, s) // data block size
        .len(x.total(), s) // max index set
        .len(x.total(), s) // elements realized
        .addr(ib, s);
    let sum = lookup3(&h.0, 0);
    let ha = p.fb.append_checked(&h.u32(sum).done());
    p.sig("EAHD", x.name, ha);
    let mut w = W::new().bytes(b"EAIB").u8(0).u8(client).addr(ha, s);
    for i in 0..u64::from(elmts) {
        let (a, c) = if i < x.total() {
            chunk_addr(p, x, st, i)
        } else {
            (UNDEF, None)
        };
        w = element(w, x, a, c.as_ref(), width);
    }
    for _ in 0..spare {
        w = w.addr(UNDEF, s);
    }
    let sum = lookup3(&w.0, 0);
    let ia = p.fb.append_checked(&w.u32(sum).done());
    p.sig("EAIB", x.name, ia);
    p.put(format!("eaib:{}", x.name), ia);
    ha
}

/// The least number of bytes that holds `v`, at least 1.
fn bytes_for(v: u64) -> usize {
    let mut n = 1;
    while n < 8 && v >> (8 * n) != 0 {
        n += 1;
    }
    n
}

/// The version 2 B-tree (III.A.2) of chunk records (type 10: address and scaled offsets; type 11: address, chunk size,
/// filter mask, scaled offsets), of the least depth that holds them, nodes of `node` bytes (ADR 1212, R6).
fn bt2(p: &mut Pass, x: &Set, st: &[Stored], node: u32, width: usize, kind: u8) -> u64 {
    let s = S8;
    let rank = x.shape.len();
    let rs = 8 + 8 * rank + if x.filtered() { width + 4 } else { 0 };
    let recs: Vec<Vec<u8>> = st
        .iter()
        .map(|c| {
            let mut w = W::new().addr(p.get(&format!("c:{}:{}", x.name, c.idx)), s);
            if x.filtered() {
                w = w.uint(c.bytes.len() as u64, width).u32(c.mask);
            }
            for d in 0..rank {
                w = w.u64(c.offset[d] / x.chunk[d]);
            }
            w.done()
        })
        .collect();
    let node = node as usize;
    // maxn[l]: records of a node of level l; maxt[l]: the total the spec's rule gives; cap[l]: what a subtree holds
    let mut maxn = vec![(node - 10) / rs];
    let mut maxt = vec![maxn[0] as u64];
    let mut cap = vec![maxn[0]];
    let mut ptr = vec![0];
    while *cap.last().unwrap() < recs.len() {
        let l = maxn.len();
        let pl = 8 + bytes_for(maxn[l - 1] as u64) + if l > 1 { bytes_for(maxt[l - 1]) } else { 0 };
        let n = (node - 10 - pl) / (rs + pl);
        ptr.push(pl);
        maxn.push(n);
        maxt.push(n as u64 * maxt[l - 1]);
        cap.push(n + (n + 1) * cap[l - 1]);
    }
    let depth = maxn.len() - 1;
    let t = Tree {
        maxn: &maxn,
        maxt: &maxt,
        cap: &cap,
        kind,
        set: x.name,
    };
    let (root, nroot, total) = t.build(p, depth, &recs);
    let h = W::new()
        .bytes(b"BTHD")
        .u8(0)
        .u8(kind)
        .u32(node as u32)
        .u16(rs as u16)
        .u16(depth as u16)
        .u8(100)
        .u8(40)
        .addr(root, s)
        .u16(nroot as u16)
        .len(total as u64, s);
    let sum = lookup3(&h.0, 0);
    let ha = p.fb.append_checked(&h.u32(sum).done());
    p.sig("BTHD", x.name, ha);
    p.depth.insert(x.name, depth as u16);
    ha
}

struct Tree<'a> {
    maxn: &'a [usize],
    maxt: &'a [u64],
    cap: &'a [usize],
    kind: u8,
    set: &'static str,
}

impl Tree<'_> {
    /// A node of `level` holding `recs` (its own and its subtree's); gives its address, its own records and the total.
    fn build(&self, p: &mut Pass, level: usize, recs: &[Vec<u8>]) -> (u64, usize, usize) {
        let s = S8;
        if level == 0 {
            let mut w = W::new().bytes(b"BTLF").u8(0).u8(self.kind);
            for r in recs {
                w = w.bytes(r);
            }
            let sum = lookup3(&w.0, 0);
            let a = p.fb.append_checked(&w.u32(sum).done());
            p.sig("BTLF", self.set, a);
            return (a, recs.len(), recs.len());
        }
        let below = self.cap[level - 1];
        let c = (1..).find(|&c| c * below + (c - 1) >= recs.len()).unwrap();
        assert!(c - 1 <= self.maxn[level], "the tree's depth holds the records");
        let rem = recs.len() - (c - 1);
        let mut kids = Vec::new();
        let mut seps = Vec::new();
        let mut at = 0;
        for i in 0..c {
            let n = rem / c + usize::from(i < rem % c);
            kids.push(self.build(p, level - 1, &recs[at..at + n]));
            at += n;
            if i + 1 < c {
                seps.push(&recs[at]);
                at += 1;
            }
        }
        let mut w = W::new().bytes(b"BTIN").u8(0).u8(self.kind);
        for r in &seps {
            w = w.bytes(r);
        }
        for &(a, n, t) in &kids {
            w = w.addr(a, s).uint(n as u64, bytes_for(self.maxn[level - 1] as u64));
            if level > 1 {
                w = w.uint(t as u64, bytes_for(self.maxt[level - 1]));
            }
        }
        let sum = lookup3(&w.0, 0);
        let a = p.fb.append_checked(&w.u32(sum).done());
        p.sig("BTIN", self.set, a);
        (a, seps.len(), recs.len())
    }
}
