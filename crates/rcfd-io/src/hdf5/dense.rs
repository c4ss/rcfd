//! Dense storage of a group's links and of an object's attributes (F-014, ADR 1213, part C of ADR 1210), from the
//! public *HDF5 File Format Specification Version 3.0*; every section number is of that document. The link info
//! (IV.A.2.c) and attribute info (IV.A.2.v) messages name a fractal heap (III.G) holding the link or attribute messages,
//! a version 2 B-tree indexing them by name hash (III.A.2, types 5 and 8) and, when creation order is indexed, one by
//! creation order (types 6 and 9). Each record's hash is checked against lookup3 of the name (initial value 0, as part
//! A's checksums; the specification gives none, ADR 1213). Filtered heaps are refused. Readings where the text does not
//! close by itself are (i) to (iii) of ADR 1213.

use super::{err, lookup3, parse_attribute, parse_link, Attribute, Cur, File, Link, UNDEF};
use rcfd_core::Result;
use std::collections::HashSet;

/// Depth limit of B-tree and indirect block walks (a corrupted file may loop).
const MAX_DEPTH: usize = 64;

/// The links of a group whose link info message names a fractal heap.
pub(crate) fn links(file: &File, link_info: &[u8]) -> Result<Vec<Link>> {
    let mut c = file.cur_of(link_info, "IV.A.2.c");
    c.skip(1)?; // version, checked by the caller
    let flags = c.u8()?;
    if flags & 1 != 0 {
        c.skip(8)?;
    }
    let heap = c.addr()?;
    let names = c.addr()?;
    let order = if flags & 2 != 0 { c.addr()? } else { UNDEF };
    dense(file, heap, names, order, (5, 6), |b| {
        let l = parse_link(file, b)?;
        let n = l.name.clone();
        Ok((l, n))
    })
}

/// The attributes of an object whose attribute info message names a fractal heap.
pub(crate) fn attributes(file: &File, attribute_info: &[u8]) -> Result<Vec<Attribute>> {
    let mut c = file.cur_of(attribute_info, "IV.A.2.v");
    c.skip(1)?; // version, checked by the caller
    let flags = c.u8()?;
    if flags & 1 != 0 {
        c.skip(2)?;
    }
    let heap = c.addr()?;
    let names = c.addr()?;
    let order = if flags & 2 != 0 { c.addr()? } else { UNDEF };
    dense(file, heap, names, order, (8, 9), |b| {
        let a = parse_attribute(file, b)?;
        let n = a.name.clone();
        Ok((a, n))
    })
}

/// The objects of a heap through its name index (records of type `types.0`, hashes checked) and, when given, its
/// creation order index (`types.1`), whose order is then the result's.
fn dense<'f, T>(
    file: &'f File,
    heap: u64,
    names: u64,
    order: u64,
    types: (u8, u8),
    decode: impl Fn(&'f [u8]) -> Result<(T, String)>,
) -> Result<Vec<T>> {
    let heap = Heap::open(file, heap)?;
    let read = |t: u8, r: &'f [u8]| -> Result<(u64, T, String)> {
        let (key, id, flags) = record(t, r);
        if flags & 2 != 0 {
            return err("a densely stored attribute that is a shared message", "IV.A.2");
        }
        let (v, name) = decode(heap.object(id)?)?;
        Ok((key, v, name))
    };
    let by_name = btree(file, names, types.0)?;
    let mut out = Vec::with_capacity(by_name.len());
    let mut last = 0;
    for r in &by_name {
        let (hash, v, name) = read(types.0, r)?;
        if hash != u64::from(lookup3(name.as_bytes(), 0)) {
            return err(
                format!("the name hash {hash:#010x} of '{name}' is not its lookup3 hash"),
                "III.A.2",
            );
        }
        if hash < last {
            return err("the records of a name index are not in hash order", "III.A.2");
        }
        last = hash;
        out.push(v);
    }
    if order == UNDEF {
        return Ok(out);
    }
    let by_order = btree(file, order, types.1)?;
    if by_order.len() != by_name.len() {
        return err(
            format!(
                "the creation order index holds {} records, the name index {}",
                by_order.len(),
                by_name.len()
            ),
            "III.A.2",
        );
    }
    out.clear();
    for (i, r) in by_order.iter().enumerate() {
        let (o, v, _) = read(types.1, r)?;
        if i > 0 && o <= last {
            return err("the records of a creation order index do not ascend", "III.A.2");
        }
        last = o;
        out.push(v);
    }
    Ok(out)
}

/// A record of type 5, 6, 8 or 9 (III.A.2): its key (hash or creation order), its heap ID and its message flags.
fn record(t: u8, r: &[u8]) -> (u64, &[u8], u8) {
    match t {
        5 => (le(&r[0..4]), &r[4..11], 0),
        6 => (le(&r[0..8]), &r[8..15], 0),
        8 => (le(&r[13..17]), &r[0..8], r[8]),
        _ => (le(&r[9..13]), &r[0..8], r[8]),
    }
}

fn le(b: &[u8]) -> u64 {
    b.iter().rev().fold(0u64, |v, &x| (v << 8) | u64::from(x))
}

/// The least number of bytes, at least 1, that encodes `v`.
fn bytes_for(v: u64) -> usize {
    let bits = (64 - v.leading_zeros()) as usize;
    bits.div_ceil(8).max(1)
}

/// The trailing checksum of `b[..end]`, stored at `end`, compared with lookup3 (section I).
fn checksum(b: &[u8], end: usize, sum: u32, what: &str, at: u64, sec: &str) -> Result<()> {
    if lookup3(&b[..end], 0) != sum {
        return err(format!("the checksum of the {what} at {at} does not match"), sec);
    }
    Ok(())
}

fn signature(c: &mut Cur, sig: &[u8; 4], at: u64, sec: &str) -> Result<()> {
    if c.take(4)? != sig {
        return err(format!("no {} signature at {at}", String::from_utf8_lossy(sig)), sec);
    }
    let v = c.u8()?;
    if v != 0 {
        return err(
            format!(
                "{} version {v} at {at} (version 0 is read)",
                String::from_utf8_lossy(sig)
            ),
            sec,
        );
    }
    Ok(())
}

// ---------------------------------------------------------------------------------------------------------------------
// Version 2 B-trees (III.A.2).

/// The records of the version 2 B-tree of type `t` at `addr`, in order.
fn btree(file: &File, addr: u64, t: u8) -> Result<Vec<&[u8]>> {
    let sec = "III.A.2";
    let (so, sl) = file.sizes();
    let size = match t {
        1 => so + 2 * sl,
        5 => 11,
        6 => 15,
        8 => 17,
        _ => 13,
    };
    let head = file.tail(addr)?;
    let mut c = file.cur_of(head, sec);
    signature(&mut c, b"BTHD", addr, sec)?;
    let ty = c.u8()?;
    if ty != t {
        return err(format!("B-tree type {ty} at {addr} where type {t} is expected"), sec);
    }
    let node = c.u32()? as usize;
    let rs = c.u16()? as usize;
    if rs != size {
        return err(format!("record size {rs} of a type {t} B-tree (it is {size})"), sec);
    }
    let depth = c.u16()? as usize;
    if depth > MAX_DEPTH {
        return err(format!("B-tree depth {depth} above {MAX_DEPTH}"), sec);
    }
    c.skip(2)?; // split and merge percent
    let root = c.addr()?;
    let nroot = u64::from(c.u16()?);
    let total = c.length()?;
    let end = c.pos();
    checksum(head, end, c.u32()?, "B-tree header", addr, sec)?;
    // the widths of the child pointers' fields, by the node's depth (Fields: Version 2 B-tree Internal Node)
    let mut maxrec = vec![node.checked_sub(10).map_or(0, |n| n / rs) as u64];
    let mut w = vec![(0usize, 0usize)];
    let mut tot = maxrec[0];
    for d in 1..=depth {
        let w1 = bytes_for(maxrec[d - 1]);
        let w2 = if d > 1 { bytes_for(tot) } else { 0 };
        let p = so + w1 + w2;
        maxrec.push(node.checked_sub(10 + p).map_or(0, |n| n / (rs + p)) as u64);
        w.push((w1, w2));
        tot = tot.saturating_mul(maxrec[d]);
    }
    let mut tree = Tree {
        file,
        t,
        rs,
        maxrec,
        w,
        seen: HashSet::new(),
        out: Vec::new(),
    };
    if root != UNDEF {
        tree.node(root, nroot, depth)?;
    }
    if tree.out.len() as u64 != total {
        return err(
            format!(
                "the B-tree at {addr} holds {} records, its header says {total}",
                tree.out.len()
            ),
            sec,
        );
    }
    Ok(tree.out)
}

struct Tree<'f> {
    file: &'f File,
    t: u8,
    rs: usize,
    maxrec: Vec<u64>,
    w: Vec<(usize, usize)>,
    seen: HashSet<u64>,
    out: Vec<&'f [u8]>,
}

impl<'f> Tree<'f> {
    fn node(&mut self, addr: u64, n: u64, d: usize) -> Result<()> {
        let sec = "III.A.2";
        if !self.seen.insert(addr) {
            return err(format!("the B-tree loops at {addr}"), sec);
        }
        if n > self.maxrec[d] {
            return err(
                format!(
                    "a node at {addr} said to hold {n} records, above its {}",
                    self.maxrec[d]
                ),
                sec,
            );
        }
        let b = self.file.tail(addr)?;
        let mut c = self.file.cur_of(b, sec);
        signature(&mut c, if d == 0 { b"BTLF" } else { b"BTIN" }, addr, sec)?;
        let ty = c.u8()?;
        if ty != self.t {
            return err(format!("node type {ty} at {addr} in a type {} B-tree", self.t), sec);
        }
        let n = n as usize;
        let recs = (0..n).map(|_| c.take(self.rs)).collect::<Result<Vec<_>>>()?;
        let (w1, w2) = self.w[d];
        let mut kids = Vec::new();
        if d > 0 {
            for _ in 0..=n {
                let a = c.addr()?;
                let k = c.uint(w1)?;
                c.skip(w2)?; // the subtree's total, not needed to walk it
                kids.push((a, k));
            }
        }
        let end = c.pos();
        checksum(b, end, c.u32()?, "B-tree node", addr, sec)?;
        if d == 0 {
            self.out.extend(recs);
            return Ok(());
        }
        for (i, (a, k)) in kids.into_iter().enumerate() {
            self.node(a, k, d - 1)?;
            if i < n {
                self.out.push(recs[i]);
            }
        }
        Ok(())
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// The fractal heap (III.G).

struct Heap<'f> {
    file: &'f File,
    addr: u64,
    id_len: usize,
    checksummed: bool,
    max_managed: u64,
    huge: u64,
    width: u64,
    start: u64,
    max_direct: u64,
    bits: u32,
    root: u64,
    rows: u64,
}

impl<'f> Heap<'f> {
    fn open(file: &'f File, addr: u64) -> Result<Heap<'f>> {
        let sec = "III.G";
        let b = file.tail(addr)?;
        let mut c = file.cur_of(b, sec);
        signature(&mut c, b"FRHP", addr, sec)?;
        let id_len = c.u16()? as usize;
        let filters = c.u16()?;
        if filters != 0 {
            return err(
                format!("a filtered fractal heap at {addr} (I/O filters' encoded length {filters})"),
                sec,
            );
        }
        let flags = c.u8()?;
        let max_managed = u64::from(c.u32()?);
        c.length()?; // next huge object ID
        let huge = c.addr()?;
        c.length()?; // free space in managed blocks
        c.addr()?; // free-space manager
        for _ in 0..8 {
            c.length()?; // managed space, allocated, iterator, managed, huge and tiny sizes and counts
        }
        let width = u64::from(c.u16()?);
        let start = c.length()?;
        let max_direct = c.length()?;
        let bits = u32::from(c.u16()?);
        c.skip(2)?; // starting rows of the root indirect block
        let root = c.addr()?;
        let rows = u64::from(c.u16()?);
        let end = c.pos();
        checksum(b, end, c.u32()?, "fractal heap header", addr, sec)?;
        if !width.is_power_of_two()
            || !start.is_power_of_two()
            || !max_direct.is_power_of_two()
            || max_direct < start
            || !(1..=64).contains(&bits)
            || rows > 64
        {
            return err(
                format!(
                    "fractal heap at {addr}: width {width}, starting block {start}, maximum direct block {max_direct}, \
                     maximum heap size {bits} bits, {rows} root rows"
                ),
                sec,
            );
        }
        Ok(Heap {
            file,
            addr,
            id_len,
            checksummed: flags & 2 != 0,
            max_managed,
            huge,
            width,
            start,
            max_direct,
            bits,
            root,
            rows,
        })
    }

    /// The bytes of the object a heap ID names.
    fn object(&self, id: &'f [u8]) -> Result<&'f [u8]> {
        let sec = "III.G";
        let Some(&b0) = id.first() else {
            return err("an empty heap ID", sec);
        };
        if b0 >> 6 != 0 {
            return err(format!("heap ID version {}", b0 >> 6), sec);
        }
        let (so, sl) = self.file.sizes();
        let mut c = self.file.cur_of(&id[1..], sec);
        match (b0 >> 4) & 3 {
            0 => {
                let off = c.uint(self.offset_bytes())?;
                let len = c.uint(bytes_for(self.max_direct.min(self.max_managed)))?;
                self.managed(off, len)
            }
            1 if self.id_len >= 1 + so + sl => {
                let a = c.addr()?;
                let l = c.length()?;
                self.file.bytes(a, l)
            }
            1 => {
                let key = le(&id[1..id.len().min(1 + sl)]);
                for r in btree(self.file, self.huge, 1)? {
                    let mut c = self.file.cur_of(r, "III.A.2");
                    let (a, l, k) = (c.addr()?, c.length()?, c.length()?);
                    if k == key {
                        return self.file.bytes(a, l);
                    }
                }
                err(format!("no huge object of ID {key} in the heap at {}", self.addr), sec)
            }
            2 => {
                let (len, at) = if self.id_len <= 18 {
                    (usize::from(b0 & 15) + 1, 1)
                } else {
                    let ext = *id.get(1).unwrap_or(&0);
                    ((usize::from(b0 & 15) << 8 | usize::from(ext)) + 1, 2)
                };
                id.get(at..at + len).map_or_else(
                    || {
                        err(
                            format!("a tiny object of {len} bytes in a heap ID of {}", id.len()),
                            sec,
                        )
                    },
                    Ok,
                )
            }
            _ => err("heap ID type 3", sec),
        }
    }

    /// Bytes of a block offset and of a managed object's offset: the maximum heap size in bits, in bytes rounded up.
    fn offset_bytes(&self) -> usize {
        (self.bits as usize).div_ceil(8)
    }

    /// Size of the blocks of row `r` of the doubling table: the starting size for rows 0 and 1, doubling after.
    fn row_size(&self, r: u64) -> Option<u64> {
        self.start.checked_mul(1u64.checked_shl(r.max(1) as u32 - 1)?)
    }

    /// Rows of direct blocks in an indirect block (III.G, max_dblock_rows).
    fn max_direct_rows(&self) -> u64 {
        u64::from(self.max_direct.trailing_zeros() - self.start.trailing_zeros()) + 2
    }

    fn managed(&self, off: u64, len: u64) -> Result<&'f [u8]> {
        if self.root == UNDEF {
            return err(format!("the heap at {} has no root block", self.addr), "III.G");
        }
        if self.rows == 0 {
            return self.direct(self.root, 0, self.start, off, len);
        }
        self.indirect(self.root, 0, self.rows, off, len, 0)
    }

    fn indirect(&self, addr: u64, block_off: u64, nrows: u64, off: u64, len: u64, depth: usize) -> Result<&'f [u8]> {
        let sec = "III.G";
        if depth > MAX_DEPTH || nrows > 64 {
            return err(
                format!("indirect blocks nest deeper than {MAX_DEPTH} or have {nrows} rows"),
                sec,
            );
        }
        let (w, maxd) = (self.width, self.max_direct_rows());
        let nd = nrows.min(maxd) * w;
        let ni = nrows.saturating_sub(maxd) * w;
        let b = self.file.tail(addr)?;
        let mut c = self.file.cur_of(b, sec);
        signature(&mut c, b"FHIB", addr, sec)?;
        self.owner(&mut c, block_off, addr)?;
        let addrs = (0..nd + ni).map(|_| c.addr()).collect::<Result<Vec<_>>>()?;
        let end = c.pos();
        checksum(b, end, c.u32()?, "fractal heap indirect block", addr, sec)?;
        let overflow = || err(format!("heap offset {off} lies outside the block at {addr}"), sec);
        let Some(rel) = off.checked_sub(block_off) else {
            return overflow();
        };
        let mut row_start = 0u64;
        for r in 0..nrows {
            let Some(size) = self.row_size(r) else {
                return overflow();
            };
            let Some(next) = size.checked_mul(w).and_then(|s| s.checked_add(row_start)) else {
                return overflow();
            };
            if rel < next {
                let col = (rel - row_start) / size;
                let entry = block_off + row_start + col * size;
                if r < maxd {
                    return self.direct(addrs[(r * w + col) as usize], entry, size, off, len);
                }
                // reading (ii) of ADR 1213: a child's rows exactly fill its entry
                let ws = w.saturating_mul(self.start);
                if size < ws {
                    return err(
                        format!("an indirect entry of {size} bytes below width times starting size {ws}"),
                        sec,
                    );
                }
                let rows = u64::from(size.trailing_zeros() - ws.trailing_zeros()) + 1;
                let child = addrs[(nd + (r - maxd) * w + col) as usize];
                return self.indirect(child, entry, rows, off, len, depth + 1);
            }
            row_start = next;
        }
        overflow()
    }

    fn direct(&self, addr: u64, block_off: u64, size: u64, off: u64, len: u64) -> Result<&'f [u8]> {
        let sec = "III.G";
        if addr == UNDEF {
            return err(format!("the block holding heap offset {off} is not allocated"), sec);
        }
        let b = self.file.bytes(addr, size)?;
        let mut c = self.file.cur_of(b, sec);
        signature(&mut c, b"FHDB", addr, sec)?;
        self.owner(&mut c, block_off, addr)?;
        let mut prefix = c.pos();
        if self.checksummed {
            let sum = c.u32()?;
            // reading (iii) of ADR 1213: the whole block with the checksum field taken as zero
            let mut whole = b.to_vec();
            whole[prefix..prefix + 4].fill(0);
            checksum(&whole, whole.len(), sum, "fractal heap direct block", addr, sec)?;
            prefix += 4;
        }
        let at = (off - block_off) as usize;
        match at.checked_add(len as usize) {
            Some(e) if at >= prefix && e <= b.len() => Ok(&b[at..e]),
            _ => err(
                format!("an object of {len} bytes at heap offset {off} lies outside the direct block at {addr}"),
                sec,
            ),
        }
    }

    /// The heap header address and block offset of a block, both checked.
    fn owner(&self, c: &mut Cur, block_off: u64, addr: u64) -> Result<()> {
        let h = c.addr()?;
        let o = c.uint(self.offset_bytes())?;
        if h != self.addr || o != block_off {
            return err(
                format!(
                    "the block at {addr} names heap {h} and offset {o}, where heap {} and offset {block_off} are expected",
                    self.addr
                ),
                "III.G",
            );
        }
        Ok(())
    }
}
