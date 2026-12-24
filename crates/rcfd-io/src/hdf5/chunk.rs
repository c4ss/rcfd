//! Chunked storage of a data set (HDF5 File Format Specification 3.0, section IV.A.2.i, layout class 2) and the filter
//! pipeline (IV.A.2.l): part B of ADR 1210, registered in ADR 1212.
//!
//! Layout messages versions 1 to 3 index their chunks with the version 1 B-tree of type 1 (III.A.1); version 4 with the
//! single chunk, implicit, fixed array, extensible array or version 2 B-tree index (VII.A to VII.E, III.A.2). Filters:
//! deflate (id 1, the zlib format of RFC 1950), shuffle (2) and Fletcher-32 (3); any other id is an error naming it.
//! Where the specification leaves a field's meaning open, ADR 1212 states the reading taken (R1 to R10). An unallocated
//! chunk reads as the data set's fill value (IV.A.2.f, IV.A.2.e), or zeros where none is defined (ADR 1239).

use super::{err, lookup3, ChunkedLayout, Cur, File, MAX_DEPTH, UNDEF};
use rcfd_core::Result;
use std::collections::HashSet;

const DEFLATE: u16 = 1;
const SHUFFLE: u16 = 2;
const FLETCHER32: u16 = 3;

/// The most bytes of a data set with unallocated chunks or unallocated contiguous storage: nothing in the file bounds what
/// such a data set asks for (ADR 1239).
const MAX_SPARSE: u64 = 1 << 30;

/// Where the chunks' addresses are (IV.A.2.i, VII).
enum Index {
    BtreeV1(u64),
    Single { addr: u64, filtered: Option<(u64, u32)> },
    Implicit(u64),
    Fixed(u64),
    Extensible(u64),
    BtreeV2(u64),
}

/// One allocated chunk: its first element's coordinates, where its stored bytes are and which filters it skipped.
struct ChunkRef {
    offset: Vec<u64>,
    addr: u64,
    size: u64,
    mask: u32,
}

/// The facts every index needs.
struct Grid<'a> {
    shape: &'a [u64],
    chunk: Vec<u64>,
    /// Chunks along each dimension.
    n: Vec<u64>,
    total: u64,
    /// Bytes of one whole chunk.
    bytes: u64,
    filtered: bool,
}

impl Grid<'_> {
    /// The chunk index of VII.B ("increases according to the fastest changing dimension") of a chunk's scaled offset.
    fn linear(&self, scaled: &[u64]) -> u64 {
        scaled.iter().zip(&self.n).fold(0, |acc, (&s, &n)| acc * n + s)
    }
    /// The element offset of the chunk of index `i` (the inverse of [`Grid::linear`]).
    fn offset_of(&self, mut i: u64) -> Vec<u64> {
        let mut out = vec![0; self.n.len()];
        for d in (0..self.n.len()).rev() {
            out[d] = (i % self.n[d]) * self.chunk[d];
            i /= self.n[d];
        }
        out
    }
}

/// The bytes of a chunked data set, in C order (IV.B).
pub(crate) fn read(file: &File, layout: &ChunkedLayout) -> Result<Vec<u8>> {
    let rank = layout.shape.len();
    let elem = layout.element_size;
    let (chunk, flags, index) = parse_layout(file, layout.message, rank, elem)?;
    let filters = parse_filters(file, layout.filters)?;
    let mut n = Vec::with_capacity(rank);
    let mut total = 1u64;
    let mut bytes = elem as u64;
    for d in 0..rank {
        n.push(layout.shape[d].div_ceil(chunk[d]));
        total = total
            .checked_mul(n[d])
            .map_or_else(|| err("the number of chunks overflows", "IV.A.2.i"), Ok)?;
        bytes = bytes
            .checked_mul(chunk[d])
            .map_or_else(|| err("the size of a chunk overflows", "IV.A.2.i"), Ok)?;
    }
    let g = Grid {
        shape: layout.shape,
        chunk,
        n,
        total,
        bytes,
        filtered: !filters.is_empty(),
    };
    let refs = match index {
        Index::BtreeV1(addr) => {
            let mut out = Vec::new();
            if addr != UNDEF {
                btree_v1(file, addr, rank, None, &mut out, &mut HashSet::new(), 0)?;
            }
            out
        }
        Index::Single { addr, filtered } => single(&g, addr, filtered)?,
        Index::Implicit(addr) => implicit(file, &g, addr)?,
        Index::Fixed(addr) => fixed(file, &g, addr)?,
        Index::Extensible(addr) => extensible(file, &g, addr)?,
        Index::BtreeV2(addr) => btree_v2(file, &g, addr)?,
    };
    assemble(file, &g, refs, &filters, flags, elem, layout.fill)
}

// ---------------------------------------------------------------------------------------------------------------------
// The layout and the filter pipeline.

/// The chunk sizes (rank of them), the version 4 flags and the index (IV.A.2.i). The layout holds rank + 1 sizes, the
/// last the element size (ADR 1212, R1).
fn parse_layout(f: &File, msg: &[u8], rank: usize, elem: usize) -> Result<(Vec<u64>, u8, Index)> {
    let mut c = f.cur_of(msg, "IV.A.2.i");
    let version = c.u8()?;
    let (sizes, flags, index) = match version {
        1 | 2 => {
            let d = c.u8()? as usize;
            c.skip(1 + 5)?; // layout class, reserved
            let addr = c.addr()?;
            (sizes32(&mut c, d)?, 0, Index::BtreeV1(addr))
        }
        3 => {
            c.skip(1)?; // layout class
            let d = c.u8()? as usize;
            let addr = c.addr()?;
            (sizes32(&mut c, d)?, 0, Index::BtreeV1(addr))
        }
        4 => {
            c.skip(1)?; // layout class
            let flags = c.u8()?;
            let d = c.u8()? as usize;
            let enc = c.u8()? as usize;
            if !(1..=8).contains(&enc) {
                return err(format!("dimension size encoded length {enc} (1 to 8)"), "IV.A.2.i");
            }
            let sizes = (0..d).map(|_| c.uint(enc)).collect::<Result<Vec<u64>>>()?;
            let index = match c.u8()? {
                1 => {
                    // ADR 1212, R2: present when SINGLE_INDEX_WITH_FILTER (bit 1) is set
                    let filtered = if flags & 2 != 0 {
                        Some((c.length()?, c.u32()?))
                    } else {
                        None
                    };
                    Index::Single {
                        addr: c.addr()?,
                        filtered,
                    }
                }
                2 => Index::Implicit(c.addr()?),
                3 => {
                    c.skip(1)?; // page bits (the header's are used)
                    Index::Fixed(c.addr()?)
                }
                4 => {
                    c.skip(5)?; // max bits, index elements, min pointers, min elements, page bits
                    Index::Extensible(c.addr()?)
                }
                5 => {
                    c.skip(4 + 1 + 1)?; // node size, split and merge percent (the header's are used)
                    Index::BtreeV2(c.addr()?)
                }
                k => return err(format!("chunk index type {k}"), "IV.A.2.i"),
            };
            (sizes, flags, index)
        }
        v => return err(format!("chunked data layout message version {v}"), "IV.A.2.i"),
    };
    if sizes.len() != rank + 1 || sizes[rank] != elem as u64 {
        return err(
            format!(
                "a chunked layout of {} sizes for a data set of rank {rank} and element size {elem} (rank + 1 sizes, the \
                 last the element size, expected)",
                sizes.len()
            ),
            "IV.A.2.i",
        );
    }
    if sizes.contains(&0) {
        return err("a chunk size of 0", "IV.A.2.i");
    }
    Ok((sizes[..rank].to_vec(), flags, index))
}

/// `d` sizes of 4 bytes.
fn sizes32(c: &mut Cur<'_>, d: usize) -> Result<Vec<u64>> {
    (0..d).map(|_| c.u32().map(u64::from)).collect()
}

/// The filter ids of a filter pipeline message, in the order they were applied (IV.A.2.l). An id this module does not
/// undo is refused here, before any chunk is looked up.
fn parse_filters(f: &File, msg: Option<&[u8]>) -> Result<Vec<u16>> {
    let Some(m) = msg else {
        return Ok(Vec::new());
    };
    let mut c = f.cur_of(m, "IV.A.2.l");
    let version = c.u8()?;
    let n = c.u8()?;
    if n > 32 {
        return err(format!("{n} filters (at most 32)"), "IV.A.2.l");
    }
    match version {
        1 => c.skip(2 + 4)?, // reserved
        2 => {}
        v => return err(format!("filter pipeline message version {v}"), "IV.A.2.l"),
    }
    let mut ids = Vec::new();
    for _ in 0..n {
        let id = c.u16()?;
        let name = if version == 1 || id >= 256 { c.u16()? } else { 0 };
        c.skip(2)?; // flags
        let values = c.u16()? as usize;
        c.skip(name as usize)?;
        c.skip(4 * values)?;
        if version == 1 && values % 2 == 1 {
            c.skip(4)?; // padding
        }
        if !matches!(id, DEFLATE | SHUFFLE | FLETCHER32) {
            return err(
                format!("filter {id} is not supported (deflate 1, shuffle 2 and Fletcher-32 3 are read)"),
                "IV.A.2.l",
            );
        }
        ids.push(id);
    }
    Ok(ids)
}

// ---------------------------------------------------------------------------------------------------------------------
// The indexes.

/// A version 1 B-tree of type 1 (III.A.1): keys of chunk size (4), filter mask (4) and rank + 1 offsets (8 each).
fn btree_v1(
    f: &File,
    addr: u64,
    rank: usize,
    level: Option<u8>,
    out: &mut Vec<ChunkRef>,
    seen: &mut HashSet<u64>,
    depth: usize,
) -> Result<()> {
    if depth > MAX_DEPTH || !seen.insert(addr) {
        return err("the chunk B-tree has a cycle or is deeper than 64 levels", "III.A.1");
    }
    let mut c = f.cur(addr, "III.A.1")?;
    if c.take(4)? != b"TREE" {
        return err(format!("no B-tree node signature at address {addr}"), "III.A.1");
    }
    let kind = c.u8()?;
    if kind != 1 {
        return err(format!("node type {kind} in a chunk B-tree (1 expected)"), "III.A.1");
    }
    let lvl = c.u8()?;
    if level.is_some_and(|l| l != lvl) {
        return err(
            format!("a B-tree node of level {lvl} where {level:?} was expected"),
            "III.A.1",
        );
    }
    let entries = c.u16()?;
    c.addr()?; // left sibling
    c.addr()?; // right sibling
    for _ in 0..entries {
        let size = c.u32()?;
        let mask = c.u32()?;
        let offset = (0..=rank).map(|_| c.uint(8)).collect::<Result<Vec<u64>>>()?;
        let child = c.addr()?;
        if lvl > 0 {
            btree_v1(f, child, rank, Some(lvl - 1), out, seen, depth + 1)?;
        } else {
            out.push(ChunkRef {
                offset: offset[..rank].to_vec(),
                addr: child,
                size: u64::from(size),
                mask,
            });
        }
    }
    Ok(())
}

/// The single chunk index (VII.A): the chunk's address in the layout message.
fn single(g: &Grid, addr: u64, filtered: Option<(u64, u32)>) -> Result<Vec<ChunkRef>> {
    if g.total > 1 {
        return err("a single chunk index whose chunk is smaller than the data set", "VII.A");
    }
    if g.filtered && filtered.is_none() {
        return err(
            "a filtered data set whose single chunk index has no filtered size",
            "VII.A",
        );
    }
    if addr == UNDEF {
        return Ok(Vec::new());
    }
    let (size, mask) = filtered.unwrap_or((g.bytes, 0));
    Ok(vec![ChunkRef {
        offset: vec![0; g.shape.len()],
        addr,
        size,
        mask,
    }])
}

/// The implicit index (VII.B): chunk i at the base address plus i chunks.
fn implicit(f: &File, g: &Grid, addr: u64) -> Result<Vec<ChunkRef>> {
    if g.filtered {
        return err(
            "a filtered data set with the implicit index (\"no filter applied\")",
            "VII.B",
        );
    }
    if addr == UNDEF {
        return Ok(Vec::new());
    }
    // the whole array of chunks must lie in the file before it is walked
    let all = g
        .bytes
        .checked_mul(g.total)
        .map_or_else(|| err("the implicit chunk array overflows", "VII.B"), Ok)?;
    f.bytes(addr, all)?;
    let mut out = Vec::new();
    for i in 0..g.total {
        let at = g
            .bytes
            .checked_mul(i)
            .and_then(|o| o.checked_add(addr))
            .map_or_else(|| err("an implicit chunk address overflows", "VII.B"), Ok)?;
        out.push(ChunkRef {
            offset: g.offset_of(i),
            addr: at,
            size: g.bytes,
            mask: 0,
        });
    }
    Ok(out)
}

/// Verify the lookup3 checksum that follows `len` bytes at `addr` (section I).
fn checked(f: &File, addr: u64, len: usize, sec: &'static str, what: &str) -> Result<()> {
    let b = f.bytes(addr, len as u64 + 4)?;
    if lookup3(&b[..len], 0) != u32::from_le_bytes([b[len], b[len + 1], b[len + 2], b[len + 3]]) {
        return err(format!("the checksum of a {what} does not match"), sec);
    }
    Ok(())
}

/// The width of a filtered element's chunk size (ADR 1212, R3), and the client id the filters ask for.
fn element_width(g: &Grid, so: usize, entry: usize, client: u8, sec: &'static str) -> Result<usize> {
    if client != u8::from(g.filtered) {
        return err(
            format!(
                "client id {client} for a data set {} filters",
                if g.filtered { "with" } else { "without" }
            ),
            sec,
        );
    }
    let w = if g.filtered { entry.saturating_sub(so + 4) } else { 0 };
    if (g.filtered && !(1..=8).contains(&w)) || (!g.filtered && entry != so) {
        return err(format!("element size {entry}"), sec);
    }
    Ok(w)
}

/// One element of a fixed or extensible array: address, and for filtered chunks the size and the filter mask.
fn element(c: &mut Cur, g: &Grid, w: usize) -> Result<(u64, u64, u32)> {
    let addr = c.addr()?;
    if g.filtered {
        Ok((addr, c.uint(w)?, c.u32()?))
    } else {
        Ok((addr, g.bytes, 0))
    }
}

/// The fixed array index (VII.C), not paged.
fn fixed(f: &File, g: &Grid, addr: u64) -> Result<Vec<ChunkRef>> {
    if addr == UNDEF {
        return Ok(Vec::new());
    }
    let so = f.sizes().0;
    let mut c = f.cur(addr, "VII.C")?;
    if c.take(4)? != b"FAHD" || c.u8()? != 0 {
        return err(format!("no fixed array header of version 0 at address {addr}"), "VII.C");
    }
    let client = c.u8()?;
    let entry = c.u8()? as usize;
    let page_bits = c.u8()?;
    let max = c.length()?;
    let block = c.addr()?;
    checked(f, addr, c.pos(), "VII.C", "fixed array header")?;
    let w = element_width(g, so, entry, client, "VII.C")?;
    if page_bits < 64 && max > 1u64 << page_bits {
        return err(
            format!(
                "a paged fixed array ({max} entries, pages of 2^{page_bits}): its page layout is not read (ADR 1212)"
            ),
            "VII.C",
        );
    }
    if max != g.total {
        return err(
            format!("a fixed array of {max} entries for {} chunks", g.total),
            "VII.C",
        );
    }
    let mut c = f.cur(block, "VII.C")?;
    if c.take(4)? != b"FADB" || c.u8()? != 0 || c.u8()? != client || c.addr()? != addr {
        return err(
            format!("no fixed array data block of this array at address {block}"),
            "VII.C",
        );
    }
    let mut out = Vec::new();
    for i in 0..max {
        let (a, size, mask) = element(&mut c, g, w)?;
        if a != UNDEF {
            out.push(ChunkRef {
                offset: g.offset_of(i),
                addr: a,
                size,
                mask,
            });
        }
    }
    checked(f, block, c.pos(), "VII.C", "fixed array data block")?;
    Ok(out)
}

/// The extensible array index (VII.D), whose chunks are all elements of its index block (ADR 1212, R5).
fn extensible(f: &File, g: &Grid, addr: u64) -> Result<Vec<ChunkRef>> {
    if addr == UNDEF {
        return Ok(Vec::new());
    }
    let so = f.sizes().0;
    let mut c = f.cur(addr, "VII.D")?;
    if c.take(4)? != b"EAHD" || c.u8()? != 0 {
        return err(
            format!("no extensible array header of version 0 at address {addr}"),
            "VII.D",
        );
    }
    let client = c.u8()?;
    let entry = c.u8()? as usize;
    c.skip(1)?; // max nelmts bits
    let in_index = c.u8()?;
    c.skip(3)?; // data block min elements, secondary block min pointers, page bits
    let secondary = c.length()?;
    c.length()?; // secondary block size
    let data = c.length()?;
    c.skip(3 * f.sizes().1)?; // data block size, max index set, number of elements
    let block = c.addr()?;
    checked(f, addr, c.pos(), "VII.D", "extensible array header")?;
    let w = element_width(g, so, entry, client, "VII.D")?;
    if secondary != 0 || data != 0 {
        return err(
            format!(
                "an extensible array with {data} data blocks and {secondary} secondary blocks: their layout is not read \
                 (ADR 1212)"
            ),
            "VII.D",
        );
    }
    if block == UNDEF {
        return Ok(Vec::new());
    }
    let mut c = f.cur(block, "VII.D")?;
    if c.take(4)? != b"EAIB" || c.u8()? != 0 || c.u8()? != client || c.addr()? != addr {
        return err(
            format!("no extensible array index block of this array at address {block}"),
            "VII.D",
        );
    }
    let mut out = Vec::new();
    for i in 0..u64::from(in_index) {
        let (a, size, mask) = element(&mut c, g, w)?;
        if a == UNDEF {
            continue;
        }
        if i >= g.total {
            return err(
                format!("extensible array element {i} lies past the {} chunks", g.total),
                "VII.D",
            );
        }
        out.push(ChunkRef {
            offset: g.offset_of(i),
            addr: a,
            size,
            mask,
        });
    }
    // undefined address slots up to the checksum (ADR 1212, R5)
    let mut slots = 0;
    loop {
        let p = c.pos();
        if checked(f, block, p, "VII.D", "").is_ok() {
            return Ok(out);
        }
        if c.take(so)?.iter().any(|&b| b != 0xff) || slots == 4096 {
            return err(
                "an extensible array index block with a defined data block or secondary block address, or no valid \
                 checksum",
                "VII.D",
            );
        }
        slots += 1;
    }
}

/// The least number of bytes that holds `v` (III.A.2, "Number of Records in Child Node").
fn width(v: u64) -> usize {
    (((64 - v.leading_zeros()) as usize).div_ceil(8)).max(1)
}

/// The version 2 B-tree index (VII.E, III.A.2) with records of type 10 (no filters) or 11.
fn btree_v2(f: &File, g: &Grid, addr: u64) -> Result<Vec<ChunkRef>> {
    if addr == UNDEF {
        return Ok(Vec::new());
    }
    let (so, _) = f.sizes();
    let rank = g.shape.len();
    let mut c = f.cur(addr, "III.A.2")?;
    if c.take(4)? != b"BTHD" || c.u8()? != 0 {
        return err(
            format!("no version 2 B-tree header of version 0 at address {addr}"),
            "III.A.2",
        );
    }
    let kind = c.u8()?;
    let node = c.u32()? as usize;
    let rs = c.u16()? as usize;
    let depth = c.u16()? as usize;
    c.skip(2)?; // split and merge percent
    let root = c.addr()?;
    let nroot = c.u16()?;
    let total = c.length()?;
    checked(f, addr, c.pos(), "III.A.2", "version 2 B-tree header")?;
    if kind != if g.filtered { 11 } else { 10 } {
        return err(
            format!("a version 2 B-tree of type {kind} for chunks (10 without filters, 11 with)"),
            "III.A.2",
        );
    }
    let fixed = so + 8 * rank;
    let w = if g.filtered { rs.saturating_sub(fixed + 4) } else { 0 };
    if (g.filtered && !(1..=8).contains(&w)) || (!g.filtered && rs != fixed) || node <= 10 || depth > MAX_DEPTH {
        return err(format!("record size {rs}, node size {node}, depth {depth}"), "III.A.2");
    }
    // the widths of the child pointers' counts at each level (ADR 1212, R6)
    let mut maxn = vec![((node - 10) / rs) as u64];
    let mut maxt = vec![maxn[0]];
    let mut cw = vec![0];
    let mut tw = vec![0];
    for l in 1..=depth {
        cw.push(width(maxn[l - 1]));
        tw.push(if l > 1 { width(maxt[l - 1]) } else { 0 });
        let ptr = so + cw[l] + tw[l];
        maxn.push((node.saturating_sub(10 + ptr) / (rs + ptr)) as u64);
        maxt.push(maxn[l].saturating_mul(maxt[l - 1]));
    }
    let mut out = Vec::new();
    if root != UNDEF {
        let walk = V2Walk {
            f,
            g,
            kind,
            w,
            cw: &cw,
            tw: &tw,
        };
        walk.node(root, depth, nroot, &mut out, &mut HashSet::new())?;
    }
    if out.len() as u64 != total {
        return err(
            format!(
                "a version 2 B-tree of {} records where its header says {total}",
                out.len()
            ),
            "III.A.2",
        );
    }
    Ok(out)
}

struct V2Walk<'a> {
    f: &'a File,
    g: &'a Grid<'a>,
    kind: u8,
    w: usize,
    cw: &'a [usize],
    tw: &'a [usize],
}

impl V2Walk<'_> {
    fn node(&self, addr: u64, level: usize, nrec: u16, out: &mut Vec<ChunkRef>, seen: &mut HashSet<u64>) -> Result<()> {
        if !seen.insert(addr) {
            return err("a version 2 B-tree node is reached twice", "III.A.2");
        }
        let mut c = self.f.cur(addr, "III.A.2")?;
        let sig: &[u8] = if level == 0 { b"BTLF" } else { b"BTIN" };
        if c.take(4)? != sig || c.u8()? != 0 || c.u8()? != self.kind {
            return err(
                format!("no version 2 B-tree node of level {level} at address {addr}"),
                "III.A.2",
            );
        }
        for _ in 0..nrec {
            let a = c.addr()?;
            let (size, mask) = if self.kind == 11 {
                (c.uint(self.w)?, c.u32()?)
            } else {
                (self.g.bytes, 0)
            };
            let mut offset = Vec::new();
            for d in 0..self.g.shape.len() {
                let s = c.uint(8)?;
                offset.push(
                    s.checked_mul(self.g.chunk[d])
                        .map_or_else(|| err("a scaled chunk offset overflows", "III.A.2"), Ok)?,
                );
            }
            out.push(ChunkRef {
                offset,
                addr: a,
                size,
                mask,
            });
        }
        let mut kids = Vec::new();
        if level > 0 {
            for _ in 0..=nrec {
                let child = c.addr()?;
                let n = c.uint(self.cw[level])?;
                if self.tw[level] > 0 {
                    c.uint(self.tw[level])?; // total records of the child's subtree
                }
                let n = u16::try_from(n).map_or_else(|_| err("a child node count above 65535", "III.A.2"), Ok)?;
                kids.push((child, n));
            }
        }
        checked(self.f, addr, c.pos(), "III.A.2", "version 2 B-tree node")?;
        for (child, n) in kids {
            self.node(child, level - 1, n, out, seen)?;
        }
        Ok(())
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// Filters and assembly.

/// Undo the filters not skipped by `mask`, last applied first (ADR 1212, R7).
fn unfilter(raw: &[u8], filters: &[u16], mask: u32, elem: usize, want: usize) -> Result<Vec<u8>> {
    let mut b = raw.to_vec();
    for (i, &id) in filters.iter().enumerate().rev() {
        if (mask >> i) & 1 == 1 {
            continue;
        }
        b = match id {
            DEFLATE => inflate(&b, want + 4 * filters.len())?,
            SHUFFLE => unshuffle(&b, elem)?,
            _ => fletcher_strip(&b)?,
        };
    }
    Ok(b)
}

/// A zlib stream (RFC 1950 section 2.2) of deflate data (RFC 1951), decoded with an output limit (ADR 1212, R8).
fn inflate(b: &[u8], limit: usize) -> Result<Vec<u8>> {
    let header_ok = b.len() >= 2
        && b[0] & 0x0f == 8
        && b[0] >> 4 <= 7
        && (u16::from(b[0]) * 256 + u16::from(b[1])) % 31 == 0
        && b[1] & 0x20 == 0;
    if !header_ok {
        return err(
            "a deflate stream without the zlib header of RFC 1950 section 2.2 (CM 8, CINFO up to 7, FCHECK, no preset \
             dictionary)",
            "IV.A.2.l",
        );
    }
    miniz_oxide::inflate::decompress_to_vec_zlib_with_limit(b, limit)
        .or_else(|e| err(format!("a deflate stream does not decode ({:?})", e.status), "IV.A.2.l"))
}

/// Undo shuffle: byte j of element i is at j * n + i of the stream (ADR 1212, R9).
fn unshuffle(b: &[u8], elem: usize) -> Result<Vec<u8>> {
    if elem == 0 || b.len() % elem != 0 {
        return err(
            format!("a shuffled stream of {} bytes for elements of {elem}", b.len()),
            "IV.A.2.l",
        );
    }
    let n = b.len() / elem;
    let mut out = vec![0; b.len()];
    for j in 0..elem {
        for i in 0..n {
            out[i * elem + j] = b[j * n + i];
        }
    }
    Ok(out)
}

/// Fletcher's 16-bit algorithm (RFC 1146, appendix II) as ADR 1212 reads the filter (R10): B * 65536 + A.
fn fletcher32(d: &[u8]) -> u32 {
    let add = |x: u32, y: u32| {
        let s = x + y;
        if s > 0xffff {
            s - 0xffff
        } else {
            s
        }
    };
    let (mut a, mut b) = (0u32, 0u32);
    for w in d.chunks(2) {
        let v = u32::from(w[0]) << 8 | u32::from(w.get(1).copied().unwrap_or(0));
        a = add(a, v);
        b = add(b, a);
    }
    b << 16 | a
}

/// Check and remove the 4 checksum bytes the Fletcher-32 filter appends.
fn fletcher_strip(b: &[u8]) -> Result<Vec<u8>> {
    let Some(n) = b.len().checked_sub(4) else {
        return err("a Fletcher-32 filtered chunk shorter than its checksum", "IV.A.2.l");
    };
    if fletcher32(&b[..n]) != u32::from_le_bytes([b[n], b[n + 1], b[n + 2], b[n + 3]]) {
        return err("the Fletcher-32 checksum of a chunk does not match", "IV.A.2.l");
    }
    Ok(b[..n].to_vec())
}

/// The fill value of a data set (IV.A.2.f, or the old message IV.A.2.e), None where none is defined: zeros (ADR 1239,
/// readings F1 to F4).
fn fill_value(f: &File, msg: Option<(u16, &[u8])>, elem: usize) -> Result<Option<Vec<u8>>> {
    let Some((kind, m)) = msg else {
        return Ok(None);
    };
    let sec = if kind == 0x05 { "IV.A.2.f" } else { "IV.A.2.e" };
    let mut c = f.cur_of(m, sec);
    // (Size and the value follow, the value is used)
    let (stored, defined) = if kind == 0x05 {
        match c.u8()? {
            v @ (1 | 2) => {
                c.skip(2)?; // space allocation time, fill value write time
                let defined = match c.u8()? {
                    0 => false,
                    1 => true,
                    d => return err(format!("Fill Value Defined {d} (0 or 1)"), sec),
                };
                (v == 1 || defined, defined)
            }
            3 => {
                let flags = c.u8()?;
                if flags & 0x30 == 0x30 {
                    return err("a fill value both undefined and defined (flag bits 4 and 5)", sec);
                }
                (flags & 0x20 != 0, flags & 0x20 != 0)
            }
            v => return err(format!("fill value message version {v}"), sec),
        }
    } else {
        (true, true)
    };
    if !stored {
        return Ok(None);
    }
    let size = c.u32()? as usize;
    let value = c.take(size)?;
    if !defined || size == 0 {
        return Ok(None);
    }
    if size != elem {
        return err(format!("a fill value of {size} bytes for elements of {elem}"), sec);
    }
    Ok(Some(value.to_vec()))
}

/// The `n` bytes of a data set whose contiguous storage is not allocated (IV.A.2.i, the undefined address): the fill value
/// in every element of `elem` bytes, or zeros where none is defined (ADR 1345).
pub(crate) fn unallocated(f: &File, n: u64, elem: usize, fill: Option<(u16, &[u8])>) -> Result<Vec<u8>> {
    if n > MAX_SPARSE {
        return err(
            format!(
                "a data set of {n} bytes in unallocated contiguous storage (at most 2^30 bytes are filled, ADR 1239)"
            ),
            "IV.A.2.f",
        );
    }
    let value = fill_value(f, fill, elem)?;
    let mut out = vec![0u8; n as usize];
    if let Some(v) = value {
        out.chunks_exact_mut(elem).for_each(|e| e.copy_from_slice(&v));
    }
    Ok(out)
}

/// Decode every chunk, check that none is there twice, and copy them into C order (IV.B) over the fill value, which is
/// what a chunk of the extent that no index entry gave reads as.
fn assemble(
    f: &File,
    g: &Grid,
    refs: Vec<ChunkRef>,
    filters: &[u16],
    flags: u8,
    elem: usize,
    fill: Option<(u16, &[u8])>,
) -> Result<Vec<u8>> {
    let rank = g.shape.len();
    let want = usize::try_from(g.bytes).map_or_else(|_| err("a chunk too large", "IV.A.2.i"), Ok)?;
    let mut seen = HashSet::new();
    let mut decoded = Vec::new();
    for r in refs {
        let on_grid =
            r.offset.len() == rank && (0..rank).all(|d| r.offset[d] % g.chunk[d] == 0 && r.offset[d] < g.shape[d]);
        if !on_grid {
            return err(
                format!(
                    "a chunk offset {:?} off the chunk grid or outside the extent {:?}",
                    r.offset, g.shape
                ),
                "IV.A.2.i",
            );
        }
        let scaled: Vec<u64> = (0..rank).map(|d| r.offset[d] / g.chunk[d]).collect();
        if !seen.insert(g.linear(&scaled)) {
            return err(format!("the chunk at {:?} is indexed twice", r.offset), "IV.A.2.i");
        }
        let raw = f.bytes(r.addr, r.size)?;
        let partial = (0..rank).any(|d| r.offset[d].saturating_add(g.chunk[d]) > g.shape[d]);
        let data = if flags & 1 != 0 && partial {
            raw.to_vec() // DONT_FILTER_PARTIAL_BOUND_CHUNKS (IV.A.2.i, version 4 flags bit 0)
        } else {
            unfilter(raw, filters, r.mask, elem, want)?
        };
        if data.len() != want {
            return err(
                format!("a chunk of {} bytes where {want} are needed", data.len()),
                "IV.A.2.i",
            );
        }
        decoded.push((r.offset, data));
    }
    let count = g.shape.iter().product::<u64>();
    let n = usize::try_from(count).unwrap_or(usize::MAX).saturating_mul(elem);
    // the message is read only where a chunk is missing: a data set with every chunk reads as before (ADR 1239)
    let value = if (seen.len() as u64) < g.total {
        if n as u64 > MAX_SPARSE {
            return err(
                format!("a data set of {n} bytes with unallocated chunks (at most 2^30 bytes are filled, ADR 1239)"),
                "IV.A.2.f",
            );
        }
        fill_value(f, fill, elem)?
    } else {
        None
    };
    let mut out = vec![0u8; n];
    if let Some(v) = value {
        out.chunks_exact_mut(elem).for_each(|e| e.copy_from_slice(&v));
    }
    for (offset, data) in decoded {
        copy(&mut out, &data, g, &offset, elem);
    }
    Ok(out)
}

/// Copy one chunk's part inside the extent into the output, row by row along the last dimension.
fn copy(out: &mut [u8], data: &[u8], g: &Grid, off: &[u64], elem: usize) {
    let rank = g.shape.len();
    if rank == 0 {
        out[..elem].copy_from_slice(&data[..elem]);
        return;
    }
    let last = rank - 1;
    let ext: Vec<u64> = (0..rank).map(|d| g.chunk[d].min(g.shape[d] - off[d])).collect();
    let row = ext[last] as usize * elem;
    let mut idx = vec![0u64; last];
    loop {
        let (mut src, mut dst) = (0u64, 0u64);
        for d in 0..last {
            src = src * g.chunk[d] + idx[d];
            dst = dst * g.shape[d] + off[d] + idx[d];
        }
        let src = (src * g.chunk[last]) as usize * elem;
        let dst = (dst * g.shape[last] + off[last]) as usize * elem;
        out[dst..dst + row].copy_from_slice(&data[src..src + row]);
        let mut d = last;
        loop {
            if d == 0 {
                return;
            }
            d -= 1;
            idx[d] += 1;
            if idx[d] < ext[d] {
                break;
            }
            idx[d] = 0;
        }
    }
}
