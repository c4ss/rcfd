//! ADR 1213, F-014: a byte builder of dense groups and attributes, written field by field from the public *HDF5 File
//! Format Specification Version 3.0* (sections III.A.2 version 2 B-trees, III.G fractal heap, IV.A.2.c link info,
//! IV.A.2.k group info, IV.A.2.v attribute info). It shares no code with the reader `rcfd_io::hdf5`; it uses part A's
//! builder (`hdf5_support`, ADR 1211) without editing it. Readings (i) to (iii) of ADR 1213 are written here as there.

#![allow(dead_code)]

use crate::hdf5_support::{
    attribute, dataspace_v2, datatype, group_info, kind, layout_v34, link_hard, link_info, lookup3, msg, ohdr_v2, Attr,
    FileBuilder, Group, Message, Node, Sizes, Storage, Written, UNDEF, V2, W,
};

/// The parameters of a fractal heap (III.G, the header's fields).
#[derive(Clone, Copy, Debug)]
pub struct HeapParams {
    pub width: u64,
    pub start: u64,
    pub max_direct: u64,
    /// Maximum heap size, in bits.
    pub bits: u16,
    pub max_managed: u32,
    pub id_len: usize,
    /// Flag bit 1: direct blocks checksummed.
    pub checksum_blocks: bool,
}

/// How one dense index of an object is written.
#[derive(Clone, Copy, Debug)]
pub struct Index {
    pub heap: HeapParams,
    /// Creation order tracked and indexed (flags bits 0 and 1).
    pub order: bool,
    pub name_node: usize,
    pub order_node: usize,
    /// The initial value of the name hash (0 is the reading of ADR 1213; 1 only for a negative control).
    pub hash_init: u32,
}

/// The dense indexes of one object, by its path.
#[derive(Clone, Copy, Debug, Default)]
pub struct Dense {
    pub links: Option<Index>,
    pub attrs: Option<Index>,
}

/// How a heap object was stored.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Stored {
    Managed,
    Tiny,
    HugeDirect,
    HugeIndirect,
}

/// What was written for one heap.
#[derive(Clone, Debug, Default)]
pub struct HeapRep {
    pub label: String,
    pub addr: u64,
    /// Absolute byte ranges of the header, the indirect blocks and the checksummed direct blocks (each ends with or
    /// holds its checksum).
    pub header: (usize, usize),
    pub indirect: Vec<(usize, usize)>,
    pub direct: Vec<(usize, usize)>,
    pub direct_checksummed: bool,
    pub root_rows: u64,
    pub child_indirect: usize,
    pub stored: Vec<Stored>,
    pub ids: Vec<Vec<u8>>,
    /// The type 1 B-tree of indirectly accessed huge objects, if any.
    pub huge: Option<TreeRep>,
}

/// What was written for one version 2 B-tree.
#[derive(Clone, Debug, Default)]
pub struct TreeRep {
    pub label: String,
    pub addr: u64,
    pub kind: u8,
    pub depth: u16,
    pub header: (usize, usize),
    pub leaves: Vec<(usize, usize)>,
    pub internals: Vec<(usize, usize)>,
}

/// The facts a test needs about a written dense file.
#[derive(Clone, Debug, Default)]
pub struct Report {
    pub heaps: Vec<HeapRep>,
    pub trees: Vec<TreeRep>,
}

impl Report {
    pub fn heap(&self, label: &str) -> &HeapRep {
        self.heaps.iter().find(|h| h.label == label).expect(label)
    }
    pub fn tree(&self, label: &str) -> &TreeRep {
        self.trees.iter().find(|t| t.label == label).expect(label)
    }
    /// Every checksummed range of this part's structures.
    pub fn ranges(&self) -> Vec<(usize, usize)> {
        let mut v = Vec::new();
        for h in &self.heaps {
            v.push(h.header);
            v.extend(&h.indirect);
            if h.direct_checksummed {
                v.extend(&h.direct);
            }
        }
        for t in &self.trees {
            v.push(t.header);
            v.extend(&t.leaves);
            v.extend(&t.internals);
        }
        v
    }
}

/// Write the trailing checksum of `bytes[a..b]` again (its last 4 bytes, lookup3 of the rest).
pub fn resum(bytes: &mut [u8], (a, b): (usize, usize)) {
    let s = lookup3(&bytes[a..b - 4], 0);
    bytes[b - 4..b].copy_from_slice(&s.to_le_bytes());
}

/// The least number of bytes, at least 1, that encodes `v` (III.A.2 and III.G: "the minimum number of bytes").
pub fn nbytes(v: u64) -> usize {
    let mut n = 1;
    while n < 8 && v >> (8 * n) != 0 {
        n += 1;
    }
    n
}

fn log2(v: u64) -> u64 {
    u64::from(63 - v.leading_zeros())
}

// ---------------------------------------------------------------------------------------------------------------------
// Messages.

/// Link info message (IV.A.2.c): version 0, flags, the maximum creation index (8 bytes, bit 0), the heap, the name
/// index, the creation order index (bit 1).
pub fn link_info_dense(s: Sizes, order: bool, n: u64, heap: u64, names: u64, orders: u64) -> Vec<u8> {
    let mut w = W::new().u8(0).u8(if order { 3 } else { 0 });
    if order {
        w = w.u64(n.saturating_sub(1));
    }
    w = w.addr(heap, s).addr(names, s);
    if order {
        w = w.addr(orders, s);
    }
    w.done()
}

/// Attribute info message (IV.A.2.v): version 0, flags, the maximum creation index (2 bytes, bit 0), the heap, the name
/// index, the creation order index (bit 1).
pub fn attribute_info_dense(s: Sizes, order: bool, n: u64, heap: u64, names: u64, orders: u64) -> Vec<u8> {
    let mut w = W::new().u8(0).u8(if order { 3 } else { 0 });
    if order {
        w = w.u16(n.saturating_sub(1) as u16);
    }
    w = w.addr(heap, s).addr(names, s);
    if order {
        w = w.addr(orders, s);
    }
    w.done()
}

/// Group info message (IV.A.2.k), version 0, flag bit 0: the link phase change values.
pub fn group_info_phase(max_compact: u16, min_dense: u16) -> Vec<u8> {
    W::new().u8(0).u8(1).u16(max_compact).u16(min_dense).done()
}

// ---------------------------------------------------------------------------------------------------------------------
// Version 2 B-trees (III.A.2).

/// Record size of a B-tree type.
pub fn record_size(t: u8, s: Sizes) -> usize {
    match t {
        1 => s.offsets + 2 * s.lengths,
        5 => 11,
        6 => 15,
        8 => 17,
        _ => 13,
    }
}

/// Write a version 2 B-tree of type `t` holding `records` (already in key order) in nodes of `node` bytes, of the least
/// depth whose capacity holds them.
pub fn btree(fb: &mut FileBuilder, label: &str, t: u8, node: usize, records: &[Vec<u8>]) -> TreeRep {
    let s = fb.s;
    let rs = record_size(t, s);
    // maxrec(d) and the pointer field widths (Fields: Version 2 B-tree Internal Node)
    let mut maxrec = vec![((node - 10) / rs) as u64];
    let mut widths = vec![(0usize, 0usize)];
    let mut product = maxrec[0];
    let mut cap = vec![maxrec[0]];
    while *cap.last().unwrap() < records.len() as u64 {
        let d = maxrec.len();
        let w1 = nbytes(maxrec[d - 1]);
        let w2 = if d > 1 { nbytes(product) } else { 0 };
        let p = s.offsets + w1 + w2;
        let m = ((node - 10 - p) / (rs + p)) as u64;
        assert!(m >= 1, "node size {node} too small for depth {d}");
        maxrec.push(m);
        widths.push((w1, w2));
        product *= m;
        cap.push(m + (m + 1) * cap[d - 1]);
    }
    let depth = maxrec.len() - 1;
    let mut rep = TreeRep {
        label: label.to_string(),
        kind: t,
        depth: depth as u16,
        ..Default::default()
    };
    let (root, nroot) = if records.is_empty() {
        (UNDEF, 0)
    } else {
        let (a, n, _) = build(fb, &mut rep, t, node, &maxrec, &widths, &cap, records, depth);
        (a, n)
    };
    let w = W::new()
        .bytes(b"BTHD")
        .u8(0)
        .u8(t)
        .u32(node as u32)
        .u16(rs as u16)
        .u16(depth as u16)
        .u8(100)
        .u8(40)
        .addr(root, s)
        .u16(nroot as u16)
        .len(records.len() as u64, s);
    let sum = lookup3(&w.0, 0);
    let bytes = w.u32(sum).done();
    rep.addr = fb.append_checked(&bytes);
    let at = fb.base + rep.addr as usize;
    rep.header = (at, at + bytes.len());
    rep
}

/// One node and its subtree; returns its address, the records in the node and the records of the subtree.
#[allow(clippy::too_many_arguments)]
fn build(
    fb: &mut FileBuilder,
    rep: &mut TreeRep,
    t: u8,
    node: usize,
    maxrec: &[u64],
    widths: &[(usize, usize)],
    cap: &[u64],
    recs: &[Vec<u8>],
    d: usize,
) -> (u64, u64, u64) {
    let s = fb.s;
    let n = recs.len();
    let mut w = W::new().bytes(if d == 0 { b"BTLF" } else { b"BTIN" }).u8(0).u8(t);
    let own = if d == 0 {
        assert!(n as u64 <= maxrec[0]);
        for r in recs {
            w = w.bytes(r);
        }
        n as u64
    } else {
        // the fewest children whose subtrees and separators hold the records
        let c = cap[d - 1] as usize;
        let m = (1..).find(|&m| m * c + (m - 1) >= n).unwrap();
        assert!((m - 1) as u64 <= maxrec[d]);
        let rest = n - (m - 1);
        let mut at = 0;
        let mut kids = Vec::new();
        let mut seps = Vec::new();
        for i in 0..m {
            let q = rest / m + usize::from(i < rest % m);
            kids.push(build(fb, rep, t, node, maxrec, widths, cap, &recs[at..at + q], d - 1));
            at += q;
            if i + 1 < m {
                seps.push(&recs[at]);
                at += 1;
            }
        }
        for r in &seps {
            w = w.bytes(r);
        }
        let (w1, w2) = widths[d];
        for &(a, k, tot) in &kids {
            w = w.addr(a, s).uint(k, w1);
            if w2 > 0 {
                assert!(
                    w2 == 8 || tot >> (8 * w2) == 0,
                    "subtree total {tot} does not fit {w2} bytes"
                );
                w = w.uint(tot, w2);
            }
        }
        seps.len() as u64
    };
    let sum = lookup3(&w.0, 0);
    let body = w.u32(sum).done();
    let mut full = body.clone();
    full.resize(node, 0);
    let a = fb.append(&full);
    let at = fb.base + a as usize;
    if d == 0 {
        rep.leaves.push((at, at + body.len()));
    } else {
        rep.internals.push((at, at + body.len()));
    }
    (a, own, n as u64)
}

// ---------------------------------------------------------------------------------------------------------------------
// The fractal heap (III.G).

/// A block of the doubling table: a direct block (heap offset, size) or an indirect block (offset, rows, entries).
enum Blk {
    D(u64, u64),
    I(u64, u64, Vec<Blk>),
}

fn row_size(p: &HeapParams, r: u64) -> u64 {
    p.start << (r.max(1) - 1)
}

fn max_direct_rows(p: &HeapParams) -> u64 {
    log2(p.max_direct) - log2(p.start) + 2
}

/// An indirect block at heap offset `off` with `rows` rows: row-major entries, direct below max_dblock_rows; a child
/// indirect block in an entry of size b has log2(b) - log2(width * start) + 1 rows (reading (ii) of ADR 1213).
fn iblock(p: &HeapParams, off: u64, rows: u64) -> Blk {
    let mut kids = Vec::new();
    let mut at = off;
    for r in 0..rows {
        let size = row_size(p, r);
        for _ in 0..p.width {
            if r < max_direct_rows(p) {
                kids.push(Blk::D(at, size));
            } else {
                let child = log2(size) - log2(p.width * p.start) + 1;
                kids.push(iblock(p, at, child));
            }
            at += size;
        }
    }
    Blk::I(off, rows, kids)
}

fn directs(b: &Blk, out: &mut Vec<(u64, u64)>) {
    match b {
        Blk::D(o, s) => out.push((*o, *s)),
        Blk::I(_, _, k) => k.iter().for_each(|c| directs(c, out)),
    }
}

/// Write a fractal heap holding `objects`; gives the report with each object's heap ID (`id_len` bytes).
pub fn heap(fb: &mut FileBuilder, label: &str, p: &HeapParams, objects: &[Vec<u8>]) -> HeapRep {
    let s = fb.s;
    let (so, sl) = (s.offsets, s.lengths);
    let off_bytes = (p.bits as usize).div_ceil(8);
    let len_bytes = nbytes(p.max_direct.min(u64::from(p.max_managed)));
    let prefix = 4 + 1 + so + off_bytes + if p.checksum_blocks { 4 } else { 0 };
    // the header, reserved now and written last: 14 fixed bytes, 12 lengths, 3 addresses, 8 bytes of row fields, checksum
    let hlen = 14 + 12 * sl + 3 * so + 8 + 4;
    let h = fb.append(&vec![0u8; hlen]);
    let mut rep = HeapRep {
        label: label.to_string(),
        addr: h,
        direct_checksummed: p.checksum_blocks,
        ..Default::default()
    };
    // classify: tiny (normal form) if it fits the ID, huge above the managed maximum, else managed
    let mut managed = Vec::new();
    let mut huge_records = Vec::new();
    let (mut huge_size, mut tiny_size, mut tiny_n) = (0u64, 0u64, 0u64);
    for (i, o) in objects.iter().enumerate() {
        let id = if p.id_len <= 18 && o.len() <= (p.id_len - 1).min(16) {
            rep.stored.push(Stored::Tiny);
            tiny_size += o.len() as u64;
            tiny_n += 1;
            W::new().u8(0x20 | (o.len() - 1) as u8).bytes(o).done()
        } else if o.len() as u64 > u64::from(p.max_managed) {
            let a = fb.append(o);
            huge_size += o.len() as u64;
            if p.id_len >= 1 + so + sl {
                rep.stored.push(Stored::HugeDirect);
                W::new().u8(0x10).addr(a, s).len(o.len() as u64, s).done()
            } else {
                rep.stored.push(Stored::HugeIndirect);
                let key = huge_records.len() as u64 + 1;
                huge_records.push(W::new().addr(a, s).len(o.len() as u64, s).len(key, s).done());
                W::new().u8(0x10).uint(key, (p.id_len - 1).min(sl)).done()
            }
        } else {
            rep.stored.push(Stored::Managed);
            managed.push(i);
            Vec::new() // filled below
        };
        rep.ids.push(id);
    }
    // the least number of root rows whose direct blocks hold the managed objects, each whole in one block
    let mut rows = 0u64;
    let (table, places) = loop {
        let table = if rows == 0 {
            Blk::D(0, p.start)
        } else {
            iblock(p, 0, rows)
        };
        let mut blocks = Vec::new();
        directs(&table, &mut blocks);
        let mut places = Vec::new();
        let mut bi = 0;
        let mut used = prefix as u64;
        for &i in &managed {
            let n = objects[i].len() as u64;
            while bi < blocks.len() && used + n > blocks[bi].1 {
                bi += 1;
                used = prefix as u64;
            }
            if bi == blocks.len() {
                break;
            }
            places.push((i, bi, blocks[bi].0 + used));
            used += n;
        }
        if places.len() == managed.len() {
            break (table, places);
        }
        rows += 1;
        assert!(rows < 40, "heap rows");
    };
    for &(i, _, off) in &places {
        rep.ids[i] = W::new()
            .u8(0)
            .uint(off, off_bytes)
            .uint(objects[i].len() as u64, len_bytes)
            .done();
    }
    for id in &mut rep.ids {
        assert!(id.len() <= p.id_len, "heap ID of {} bytes", id.len());
        id.resize(p.id_len, 0);
    }
    // the blocks, children before parents; a block holding no object is left unallocated (the undefined address)
    let managed_space = if rows == 0 {
        p.start
    } else {
        (p.width * p.start) << (rows - 1)
    };
    let root = write_blk(fb, &mut rep, p, h, prefix, &table, objects, &places).unwrap_or(UNDEF);
    rep.root_rows = rows;
    rep.huge = (!huge_records.is_empty()).then(|| btree(fb, &format!("{label}:huge"), 1, 512, &huge_records));
    let huge_bt = rep.huge.as_ref().map_or(UNDEF, |t| t.addr);
    let w = W::new()
        .bytes(b"FRHP")
        .u8(0)
        .u16(p.id_len as u16)
        .u16(0)
        .u8(if p.checksum_blocks { 2 } else { 0 })
        .u32(p.max_managed)
        .len(huge_records.len() as u64 + 1, s)
        .addr(huge_bt, s)
        .len(0, s)
        .addr(UNDEF, s)
        .len(managed_space, s)
        .len(managed_space, s)
        .len(managed_space, s)
        .len(managed.len() as u64, s)
        .len(huge_size, s)
        .len((objects.len() - managed.len() - tiny_n as usize) as u64, s)
        .len(tiny_size, s)
        .len(tiny_n, s)
        .u16(p.width as u16)
        .len(p.start, s)
        .len(p.max_direct, s)
        .u16(p.bits)
        .u16(0)
        .addr(root, s)
        .u16(rows as u16);
    let sum = lookup3(&w.0, 0);
    let bytes = w.u32(sum).done();
    assert_eq!(bytes.len(), hlen, "heap header length");
    let at = fb.base + h as usize;
    fb.bytes[at..at + hlen].copy_from_slice(&bytes);
    fb.checksummed.push((at, at + hlen));
    rep.header = (at, at + hlen);
    rep
}

/// Write a block of the doubling table and its children; gives its address.
#[allow(clippy::too_many_arguments)]
fn write_blk(
    fb: &mut FileBuilder,
    rep: &mut HeapRep,
    p: &HeapParams,
    h: u64,
    prefix: usize,
    b: &Blk,
    objects: &[Vec<u8>],
    places: &[(usize, usize, u64)],
) -> Option<u64> {
    let s = fb.s;
    let off_bytes = (p.bits as usize).div_ceil(8);
    match b {
        Blk::D(off, size) => {
            if !places.iter().any(|&(_, _, o)| o >= *off && o < off + size) {
                return None;
            }
            let mut block = W::new().bytes(b"FHDB").u8(0).addr(h, s).uint(*off, off_bytes).done();
            let sum_at = block.len();
            block.resize(*size as usize, 0);
            for &(i, _, o) in places {
                if o >= *off && o < off + size {
                    let at = (o - off) as usize;
                    assert!(at >= prefix);
                    block[at..at + objects[i].len()].copy_from_slice(&objects[i]);
                }
            }
            if p.checksum_blocks {
                // reading (iii) of ADR 1213: the whole block, the checksum field zero
                let sum = lookup3(&block, 0);
                block[sum_at..sum_at + 4].copy_from_slice(&sum.to_le_bytes());
            }
            let a = fb.append(&block);
            let at = fb.base + a as usize;
            rep.direct.push((at, at + block.len()));
            Some(a)
        }
        Blk::I(off, rows, kids) => {
            assert_eq!(*rows as usize * p.width as usize, kids.len());
            let addrs: Vec<Option<u64>> = kids
                .iter()
                .map(|k| write_blk(fb, rep, p, h, prefix, k, objects, places))
                .collect();
            if addrs.iter().all(Option::is_none) {
                return None;
            }
            if *off != 0 {
                rep.child_indirect += 1;
            }
            let mut w = W::new().bytes(b"FHIB").u8(0).addr(h, s).uint(*off, off_bytes);
            for a in addrs {
                w = w.addr(a.unwrap_or(UNDEF), s);
            }
            let sum = lookup3(&w.0, 0);
            let bytes = w.u32(sum).done();
            let a = fb.append_checked(&bytes);
            let at = fb.base + a as usize;
            rep.indirect.push((at, at + bytes.len()));
            Some(a)
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// Whole files.

/// Write a file of superblock `sb` (2 or 3) whose objects are new style, with the dense indexes `dense` gives for each
/// path; every other object is compact. Data sets are compact (layout version 3), attributes version 3.
pub fn write_dense_tree(root: &Group, sb: u8, s: Sizes, dense: &dyn Fn(&str) -> Dense) -> (Written, Report) {
    let mut fb = FileBuilder::new(sb, s, 0);
    let mut rep = Report::default();
    let addr = write_group(&mut fb, &mut rep, root, "/", dense);
    (fb.finish(addr, None), rep)
}

fn child_path(path: &str, name: &str) -> String {
    if path == "/" {
        format!("/{name}")
    } else {
        format!("{path}/{name}")
    }
}

fn attribute_bytes(s: Sizes, a: &Attr) -> Vec<u8> {
    let space = dataspace_v2(s, u8::from(!a.shape.is_empty()), &a.shape);
    attribute(3, &a.name, &datatype(&a.dt, 1), &space, &a.raw)
}

/// The attribute messages of an object, or its attribute info message and dense storage; and the header options.
fn attribute_messages(
    fb: &mut FileBuilder,
    rep: &mut Report,
    path: &str,
    attrs: &[Attr],
    ix: Option<Index>,
) -> (Vec<Message>, V2) {
    let s = fb.s;
    let Some(ix) = ix else {
        return (
            attrs
                .iter()
                .map(|a| msg(kind::ATTRIBUTE, attribute_bytes(s, a)))
                .collect(),
            V2::default(),
        );
    };
    let objects: Vec<Vec<u8>> = attrs.iter().map(|a| attribute_bytes(s, a)).collect();
    let h = heap(fb, &format!("{path}:attrs:heap"), &ix.heap, &objects);
    rep.trees.extend(h.huge.clone());
    let mut names: Vec<(u32, Vec<u8>)> = attrs
        .iter()
        .zip(&h.ids)
        .enumerate()
        .map(|(i, (a, id))| {
            let hash = lookup3(a.name.as_bytes(), ix.hash_init);
            (hash, W::new().bytes(id).u8(0).u32(i as u32).u32(hash).done())
        })
        .collect();
    names.sort_by_key(|r| r.0);
    let names: Vec<Vec<u8>> = names.into_iter().map(|r| r.1).collect();
    let nt = btree(fb, &format!("{path}:attrs:name"), 8, ix.name_node, &names);
    let mut ot = UNDEF;
    if ix.order {
        let recs: Vec<Vec<u8>> = h
            .ids
            .iter()
            .enumerate()
            .map(|(i, id)| W::new().bytes(id).u8(0).u32(i as u32).done())
            .collect();
        let t = btree(fb, &format!("{path}:attrs:order"), 9, ix.order_node, &recs);
        ot = t.addr;
        rep.trees.push(t);
    }
    let info = attribute_info_dense(s, ix.order, attrs.len() as u64, h.addr, nt.addr, ot);
    rep.trees.push(nt);
    rep.heaps.push(h);
    let v2 = V2 {
        order: ix.order,
        phase: Some((8, 6)),
        ..V2::default()
    };
    (vec![msg(kind::ATTRIBUTE_INFO, info)], v2)
}

fn write_group(fb: &mut FileBuilder, rep: &mut Report, g: &Group, path: &str, dense: &dyn Fn(&str) -> Dense) -> u64 {
    let s = fb.s;
    let cfg = dense(path);
    let mut entries = Vec::new();
    for (name, node) in &g.children {
        let p = child_path(path, name);
        let a = match node {
            Node::Group(c) => write_group(fb, rep, c, &p, dense),
            Node::Data(d) => {
                let (mut msgs, v2) = attribute_messages(fb, rep, &p, &d.attrs, dense(&p).attrs);
                let space = dataspace_v2(s, u8::from(!d.shape.is_empty()), &d.shape);
                let mut head = vec![
                    msg(kind::DATASPACE, space),
                    msg(kind::DATATYPE, datatype(&d.dt, 1)),
                    msg(kind::LAYOUT, layout_v34(3, s, &Storage::Compact(d.raw.clone()))),
                ];
                head.append(&mut msgs);
                fb.append_checked(&ohdr_v2(v2, &head))
            }
        };
        entries.push((name.clone(), a));
    }
    let mut msgs = Vec::new();
    if let Some(ix) = cfg.links {
        let order = |i: usize| if ix.order { Some(i as u64) } else { None };
        let objects: Vec<Vec<u8>> = entries
            .iter()
            .enumerate()
            .map(|(i, (n, a))| link_hard(s, n, *a, order(i)))
            .collect();
        let h = heap(fb, &format!("{path}:links:heap"), &ix.heap, &objects);
        rep.trees.extend(h.huge.clone());
        let mut names: Vec<(u32, Vec<u8>)> = entries
            .iter()
            .zip(&h.ids)
            .map(|((n, _), id)| {
                let hash = lookup3(n.as_bytes(), ix.hash_init);
                (hash, W::new().u32(hash).bytes(id).done())
            })
            .collect();
        names.sort_by_key(|r| r.0);
        let names: Vec<Vec<u8>> = names.into_iter().map(|r| r.1).collect();
        let nt = btree(fb, &format!("{path}:links:name"), 5, ix.name_node, &names);
        let mut ot = UNDEF;
        if ix.order {
            let recs: Vec<Vec<u8>> = h
                .ids
                .iter()
                .enumerate()
                .map(|(i, id)| W::new().u64(i as u64).bytes(id).done())
                .collect();
            let t = btree(fb, &format!("{path}:links:order"), 6, ix.order_node, &recs);
            ot = t.addr;
            rep.trees.push(t);
        }
        msgs.push(msg(
            kind::LINK_INFO,
            link_info_dense(s, ix.order, entries.len() as u64, h.addr, nt.addr, ot),
        ));
        msgs.push(msg(kind::GROUP_INFO, group_info_phase(8, 6)));
        rep.trees.push(nt);
        rep.heaps.push(h);
    } else {
        msgs.push(msg(kind::LINK_INFO, link_info(s, UNDEF, UNDEF)));
        msgs.push(msg(kind::GROUP_INFO, group_info()));
        for (n, a) in &entries {
            msgs.push(msg(kind::LINK, link_hard(s, n, *a, None)));
        }
    }
    let (mut am, v2) = attribute_messages(fb, rep, path, &g.attrs, cfg.attrs);
    msgs.append(&mut am);
    fb.append_checked(&ohdr_v2(v2, &msgs))
}
