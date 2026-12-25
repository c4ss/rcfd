//! Read-only HDF5, the core of the format (F-014, ADR 1211, part A of ADR 1210).
//!
//! Written from the public *HDF5 File Format Specification Version 3.0* (The HDF Group); every section number below is
//! of that document. Covered: superblock versions 0 to 3 (II.A), object headers version 1 and 2 with continuation blocks
//! (IV.A.1, IV.A.2.q), old-style groups (IV.A.2.r, III.A.1 type 0, III.B, III.C, III.D), new-style compact groups
//! (IV.A.2.c, IV.A.2.g), dataspaces (IV.A.2.b), fixed-point, floating-point and fixed-length string datatypes
//! (IV.A.2.d), compact and contiguous data layouts (IV.A.2.i) and attribute messages versions 1 to 3 (IV.A.2.m).
//! Chunked storage goes to [`chunk`] and dense groups and attributes to [`dense`] (parts B and C, ADRs 1212 and 1213).
//! Anything else is an error that names the feature and the section. Every address and length read from the file is
//! checked against the file's size before it is used.

mod chunk;
mod dense;
pub(crate) mod write;

use rcfd_core::{Error, Result};
use std::collections::HashSet;
use std::path::Path;

/// The format signature (section II.A).
pub const SIGNATURE: [u8; 8] = [0x89, b'H', b'D', b'F', b'\r', b'\n', 0x1a, b'\n'];

/// The undefined address (section V: all bits set), as every address is held after reading.
pub(crate) const UNDEF: u64 = u64::MAX;

/// Depth limit of B-tree walks and of continuation chains (a corrupted file may loop).
const MAX_DEPTH: usize = 64;

/// The error of this module: `hdf5: <what> (HDF5 File Format Specification 3.0, section <section>)`.
pub(crate) fn err<T>(what: impl std::fmt::Display, section: &str) -> Result<T> {
    Err(Error::Io(format!(
        "hdf5: {what} (HDF5 File Format Specification 3.0, section {section})"
    )))
}

/// Jenkins' lookup3 `hashlittle`, the checksum of the format (section I); initial value 0 (ADR 1211, sources).
pub(crate) fn lookup3(key: &[u8], init: u32) -> u32 {
    let rot = |x: u32, k: u32| x.rotate_left(k);
    let word = |b: &[u8]| u32::from_le_bytes([b[0], b[1], b[2], b[3]]);
    let mut a = 0xdead_beef_u32.wrapping_add(key.len() as u32).wrapping_add(init);
    let (mut b, mut c) = (a, a);
    let mut k = key;
    while k.len() > 12 {
        a = a.wrapping_add(word(&k[0..4]));
        b = b.wrapping_add(word(&k[4..8]));
        c = c.wrapping_add(word(&k[8..12]));
        // mix(a, b, c)
        a = a.wrapping_sub(c) ^ rot(c, 4);
        c = c.wrapping_add(b);
        b = b.wrapping_sub(a) ^ rot(a, 6);
        a = a.wrapping_add(c);
        c = c.wrapping_sub(b) ^ rot(b, 8);
        b = b.wrapping_add(a);
        a = a.wrapping_sub(c) ^ rot(c, 16);
        c = c.wrapping_add(b);
        b = b.wrapping_sub(a) ^ rot(a, 19);
        a = a.wrapping_add(c);
        c = c.wrapping_sub(b) ^ rot(b, 4);
        b = b.wrapping_add(a);
        k = &k[12..];
    }
    if k.is_empty() {
        return c;
    }
    // the last block: the remaining bytes as zero-padded little-endian words
    let mut t = [0u8; 12];
    t[..k.len()].copy_from_slice(k);
    a = a.wrapping_add(word(&t[0..4]));
    b = b.wrapping_add(word(&t[4..8]));
    c = c.wrapping_add(word(&t[8..12]));
    // final(a, b, c)
    c = (c ^ b).wrapping_sub(rot(b, 14));
    a = (a ^ c).wrapping_sub(rot(c, 11));
    b = (b ^ a).wrapping_sub(rot(a, 25));
    c = (c ^ b).wrapping_sub(rot(b, 16));
    a = (a ^ c).wrapping_sub(rot(c, 4));
    b = (b ^ a).wrapping_sub(rot(a, 14));
    (c ^ b).wrapping_sub(rot(b, 24))
}

// ---------------------------------------------------------------------------------------------------------------------
// Bounds-checked reading.

/// A little-endian cursor over a slice of the file (section I: all metadata is little-endian). `sec` names the section
/// of the structure being read, for the error of a read past its end.
pub(crate) struct Cur<'a> {
    b: &'a [u8],
    p: usize,
    so: usize,
    sl: usize,
    sec: &'static str,
}

impl<'a> Cur<'a> {
    pub(crate) fn new(b: &'a [u8], so: usize, sl: usize, sec: &'static str) -> Self {
        Cur { b, p: 0, so, sl, sec }
    }
    pub(crate) fn pos(&self) -> usize {
        self.p
    }
    pub(crate) fn remaining(&self) -> usize {
        self.b.len() - self.p
    }
    pub(crate) fn take(&mut self, n: usize) -> Result<&'a [u8]> {
        match self.p.checked_add(n) {
            Some(e) if e <= self.b.len() => {
                let s = &self.b[self.p..e];
                self.p = e;
                Ok(s)
            }
            _ => err(
                format!(
                    "a structure runs past its end (wanted {n} bytes at {} of {})",
                    self.p,
                    self.b.len()
                ),
                self.sec,
            ),
        }
    }
    pub(crate) fn skip(&mut self, n: usize) -> Result<()> {
        self.take(n).map(|_| ())
    }
    pub(crate) fn u8(&mut self) -> Result<u8> {
        Ok(self.take(1)?[0])
    }
    pub(crate) fn u16(&mut self) -> Result<u16> {
        Ok(self.uint(2)? as u16)
    }
    pub(crate) fn u32(&mut self) -> Result<u32> {
        Ok(self.uint(4)? as u32)
    }
    /// An unsigned little-endian integer of `n` (at most 8) bytes.
    pub(crate) fn uint(&mut self, n: usize) -> Result<u64> {
        let s = self.take(n)?;
        Ok(s.iter().rev().fold(0u64, |v, &x| (v << 8) | u64::from(x)))
    }
    /// An address of "Size of Offsets" bytes; all bits set is [`UNDEF`].
    pub(crate) fn addr(&mut self) -> Result<u64> {
        let n = self.so;
        let v = self.uint(n)?;
        Ok(if n < 8 && v == (1u64 << (8 * n)) - 1 { UNDEF } else { v })
    }
    /// A length of "Size of Lengths" bytes.
    pub(crate) fn length(&mut self) -> Result<u64> {
        let n = self.sl;
        self.uint(n)
    }
}

/// An open HDF5 file, held in memory.
pub struct File {
    data: Vec<u8>,
    base: usize,
    so: usize,
    sl: usize,
    root: u64,
    version: u8,
}

impl File {
    /// Read a file from disk and open it (see [`File::from_bytes`]).
    pub fn open(path: impl AsRef<Path>) -> Result<File> {
        File::from_bytes(std::fs::read(path)?)
    }

    /// Open the bytes of an HDF5 file: find the superblock and read it (section II.A).
    pub fn from_bytes(data: Vec<u8>) -> Result<File> {
        let mut at = 0usize;
        let base = loop {
            match at.checked_add(8) {
                Some(e) if e <= data.len() => {}
                _ => return err("no format signature at byte 0, 512, 1024, ...", "II.A"),
            }
            if data[at..at + 8] == SIGNATURE {
                break at;
            }
            at = if at == 0 { 512 } else { at.saturating_mul(2) };
        };
        let sb = &data[base..];
        let mut c = Cur::new(sb, 8, 8, "II.A");
        c.skip(8)?;
        let version = c.u8()?;
        let sizes = |so: u8, sl: u8| -> Result<(usize, usize)> {
            if ![2, 4, 8].contains(&so) || ![2, 4, 8].contains(&sl) {
                return err(
                    format!("sizes of offsets {so} and lengths {sl} (2, 4 or 8 are read)"),
                    "II.A",
                );
            }
            Ok((so as usize, sl as usize))
        };
        let (so, sl, eof, root) = match version {
            0 | 1 => {
                c.skip(3)?; // free-space, root entry and reserved
                c.skip(1)?; // shared header message format
                let (so, sl) = sizes(c.u8()?, c.u8()?)?;
                c.so = so;
                c.sl = sl;
                c.skip(1 + 4 + 4)?; // reserved, group leaf and internal node K, file consistency flags
                if version == 1 {
                    c.skip(4)?; // indexed storage internal node K, reserved
                }
                let _base = c.addr()?;
                let _free = c.addr()?;
                let eof = c.addr()?;
                let _driver = c.addr()?;
                // the root group symbol table entry (III.C): link name offset, object header address
                let _name = c.addr()?;
                let root = c.addr()?;
                (so, sl, eof, root)
            }
            2 | 3 => {
                let (so, sl) = sizes(c.u8()?, c.u8()?)?;
                c.so = so;
                c.sl = sl;
                c.skip(1)?; // file consistency flags
                let _base = c.addr()?;
                let _ext = c.addr()?;
                let eof = c.addr()?;
                let root = c.addr()?;
                let end = c.pos();
                let sum = c.u32()?;
                if lookup3(&sb[..end], 0) != sum {
                    return err("the superblock's checksum does not match", "II.A");
                }
                (so, sl, eof, root)
            }
            v => return err(format!("superblock version {v} (versions 0 to 3 are read)"), "II.A"),
        };
        if eof != UNDEF && (eof as u128) + (base as u128) > data.len() as u128 {
            return err(
                format!(
                    "the file has {} bytes, fewer than its end-of-file address {eof}: truncated",
                    data.len() - base
                ),
                "II.A",
            );
        }
        Ok(File {
            data,
            base,
            so,
            sl,
            root,
            version,
        })
    }

    /// The superblock version (0 to 3).
    pub fn superblock_version(&self) -> u8 {
        self.version
    }

    /// The bytes at a file address (relative to the base address, section II.A), checked against the file's size.
    pub(crate) fn bytes(&self, addr: u64, len: u64) -> Result<&[u8]> {
        let start = (self.base as u128) + (addr as u128);
        let end = start + (len as u128);
        if addr == UNDEF || end > self.data.len() as u128 {
            return err(
                format!(
                    "address {addr} and length {len} lie outside the file of {} bytes",
                    self.data.len()
                ),
                "II.A",
            );
        }
        Ok(&self.data[start as usize..end as usize])
    }

    /// The bytes from a file address to the end of the file.
    pub(crate) fn tail(&self, addr: u64) -> Result<&[u8]> {
        let start = (self.base as u128) + (addr as u128);
        if addr == UNDEF || start > self.data.len() as u128 {
            return err(
                format!("address {addr} lies outside the file of {} bytes", self.data.len()),
                "II.A",
            );
        }
        Ok(&self.data[start as usize..])
    }

    /// A cursor at a file address, over the rest of the file.
    pub(crate) fn cur(&self, addr: u64, sec: &'static str) -> Result<Cur<'_>> {
        Ok(Cur::new(self.tail(addr)?, self.so, self.sl, sec))
    }

    /// A cursor over a slice that is not at a file address (a message's data).
    pub(crate) fn cur_of<'a>(&self, b: &'a [u8], sec: &'static str) -> Cur<'a> {
        Cur::new(b, self.so, self.sl, sec)
    }

    /// Size of Offsets and Size of Lengths (section II.A).
    #[allow(dead_code)] // for parts B and C (ADRs 1212, 1213)
    pub(crate) fn sizes(&self) -> (usize, usize) {
        (self.so, self.sl)
    }

    /// The root group.
    pub fn root(&self) -> Result<Object<'_>> {
        self.object_at(self.root, "/".to_string())
    }

    /// The object at a path such as `/a/b/c` (empty components are skipped; hard links only).
    pub fn object(&self, path: &str) -> Result<Object<'_>> {
        let mut o = self.root()?;
        for name in path.split('/').filter(|s| !s.is_empty()) {
            o = o.child(name)?;
        }
        Ok(o)
    }

    fn object_at(&self, addr: u64, path: String) -> Result<Object<'_>> {
        Ok(Object {
            file: self,
            path,
            msgs: self.header(addr)?,
        })
    }

    // -----------------------------------------------------------------------------------------------------------------
    // Object headers (IV.A.1) and their continuation blocks (IV.A.2.q).

    fn header(&self, addr: u64) -> Result<Vec<Msg>> {
        let mut msgs = Vec::new();
        let mut conts: Vec<(u64, u64)> = Vec::new();
        let head = self.tail(addr)?;
        let v2 = head.starts_with(b"OHDR");
        if v2 {
            let mut c = self.cur(addr, "IV.A.1.b")?;
            c.skip(4)?;
            let version = c.u8()?;
            if version != 2 {
                return err(format!("object header version {version} after OHDR"), "IV.A.1.b");
            }
            let flags = c.u8()?;
            if flags & 0x20 != 0 {
                c.skip(16)?;
            }
            if flags & 0x10 != 0 {
                c.skip(4)?;
            }
            let size = c.uint(1 << (flags & 3))?;
            let body = c.take(usize::try_from(size).unwrap_or(usize::MAX))?;
            let end = c.pos();
            let sum = c.u32()?;
            if lookup3(&head[..end], 0) != sum {
                return err(
                    format!("the checksum of the object header at {addr} does not match"),
                    "IV.A.1.b",
                );
            }
            self.messages_v2(body, flags & 4 != 0, &mut msgs, &mut conts)?;
        } else {
            let mut c = self.cur(addr, "IV.A.1.a")?;
            let version = c.u8()?;
            if version != 1 {
                return err(
                    format!("object header version {version} (1, or 2 after OHDR)"),
                    "IV.A.1.a",
                );
            }
            c.skip(1)?;
            let _count = c.u16()?;
            let _refs = c.u32()?;
            let size = c.u32()?;
            c.skip(4)?;
            let body = c.take(size as usize)?;
            self.messages_v1(body, &mut msgs, &mut conts)?;
        }
        let mut seen = HashSet::new();
        let mut i = 0;
        while i < conts.len() {
            let (a, l) = conts[i];
            i += 1;
            if !seen.insert(a) || seen.len() > MAX_DEPTH {
                return err(
                    format!("the continuation blocks of the object header at {addr} loop or exceed {MAX_DEPTH}"),
                    "IV.A.2.q",
                );
            }
            let block = self.bytes(a, l)?;
            if v2 {
                if block.len() < 8 || !block.starts_with(b"OCHK") {
                    return err(format!("no OCHK signature at continuation block {a}"), "IV.A.2.q");
                }
                let n = block.len() - 4;
                let sum = u32::from_le_bytes([block[n], block[n + 1], block[n + 2], block[n + 3]]);
                if lookup3(&block[..n], 0) != sum {
                    return err(
                        format!("the checksum of continuation block {a} does not match"),
                        "IV.A.2.q",
                    );
                }
                let order = head.get(5).is_some_and(|f| f & 4 != 0);
                self.messages_v2(&block[4..n], order, &mut msgs, &mut conts)?;
            } else {
                self.messages_v1(block, &mut msgs, &mut conts)?;
            }
        }
        Ok(msgs)
    }

    fn messages_v1(&self, body: &[u8], msgs: &mut Vec<Msg>, conts: &mut Vec<(u64, u64)>) -> Result<()> {
        let mut c = self.cur_of(body, "IV.A.1.a");
        while c.remaining() >= 8 {
            let kind = c.u16()?;
            let size = c.u16()? as usize;
            let flags = c.u8()?;
            c.skip(3)?;
            let data = c.take(size)?;
            self.message(kind, flags, data, msgs, conts)?;
        }
        Ok(())
    }

    fn messages_v2(&self, body: &[u8], order: bool, msgs: &mut Vec<Msg>, conts: &mut Vec<(u64, u64)>) -> Result<()> {
        let prefix = if order { 6 } else { 4 };
        let mut c = self.cur_of(body, "IV.A.1.b");
        // what is left after the last message and is shorter than a message prefix is a gap
        while c.remaining() >= prefix {
            let kind = u16::from(c.u8()?);
            let size = c.u16()? as usize;
            let flags = c.u8()?;
            if order {
                c.skip(2)?;
            }
            let data = c.take(size)?;
            self.message(kind, flags, data, msgs, conts)?;
        }
        Ok(())
    }

    fn message(
        &self,
        kind: u16,
        flags: u8,
        data: &[u8],
        msgs: &mut Vec<Msg>,
        conts: &mut Vec<(u64, u64)>,
    ) -> Result<()> {
        if kind > 0x17 && flags & 0x80 != 0 {
            return err(
                format!("message type {kind:#06x} is not understood and its flags say to fail"),
                "IV.A.1.a",
            );
        }
        if flags & 2 != 0 && matches!(kind, 0x01 | 0x03 | 0x08 | 0x0B | 0x0C) {
            return err(format!("message type {kind:#06x} is a shared message"), "IV.A.2");
        }
        if kind == 0x10 {
            let mut c = self.cur_of(data, "IV.A.2.q");
            conts.push((c.addr()?, c.length()?));
        } else {
            msgs.push(Msg {
                kind,
                data: data.to_vec(),
            });
        }
        Ok(())
    }

    // -----------------------------------------------------------------------------------------------------------------
    // Old-style groups: version 1 B-tree of type 0 (III.A.1), symbol table nodes (III.B, III.C), local heap (III.D).

    fn old_style_links(&self, btree: u64, heap: u64) -> Result<Vec<Link>> {
        let mut c = self.cur(heap, "III.D")?;
        if c.take(4)? != b"HEAP" {
            return err(format!("no HEAP signature at {heap}"), "III.D");
        }
        let version = c.u8()?;
        if version != 0 {
            return err(format!("local heap version {version}"), "III.D");
        }
        c.skip(3)?;
        let size = c.length()?;
        let _free = c.length()?;
        let seg = self.bytes(c.addr()?, size)?;
        let mut out = Vec::new();
        let mut seen = HashSet::new();
        self.btree_node(btree, None, seg, &mut out, &mut seen, 0)?;
        Ok(out)
    }

    fn btree_node(
        &self,
        addr: u64,
        want: Option<u8>,
        seg: &[u8],
        out: &mut Vec<Link>,
        seen: &mut HashSet<u64>,
        depth: usize,
    ) -> Result<()> {
        if depth > MAX_DEPTH || !seen.insert(addr) {
            return err(
                format!("the group B-tree loops or is deeper than {MAX_DEPTH} at {addr}"),
                "III.A.1",
            );
        }
        let mut c = self.cur(addr, "III.A.1")?;
        if c.take(4)? != b"TREE" {
            return err(format!("no TREE signature at {addr}"), "III.A.1");
        }
        let kind = c.u8()?;
        if kind != 0 {
            return err(
                format!("B-tree node type {kind} where a group's (type 0) is expected"),
                "III.A.1",
            );
        }
        let level = c.u8()?;
        if want.is_some_and(|w| w != level) {
            return err(
                format!(
                    "B-tree node at {addr} has level {level}, its parent's level less one is {}",
                    want.unwrap_or(0)
                ),
                "III.A.1",
            );
        }
        let n = c.u16()?;
        let _left = c.addr()?;
        let _right = c.addr()?;
        for _ in 0..n {
            c.length()?; // key: heap offset of a name (size of lengths)
            let child = c.addr()?;
            if level > 0 {
                self.btree_node(child, Some(level - 1), seg, out, seen, depth + 1)?;
            } else {
                self.symbol_node(child, seg, out)?;
            }
        }
        Ok(())
    }

    fn symbol_node(&self, addr: u64, seg: &[u8], out: &mut Vec<Link>) -> Result<()> {
        let mut c = self.cur(addr, "III.B")?;
        if c.take(4)? != b"SNOD" {
            return err(format!("no SNOD signature at {addr}"), "III.B");
        }
        let version = c.u8()?;
        if version != 1 {
            return err(format!("symbol table node version {version}"), "III.B");
        }
        c.skip(1)?;
        let n = c.u16()?;
        for _ in 0..n {
            let name = heap_name(seg, c.addr()?)?;
            let obj = c.addr()?;
            let cache = c.u32()?;
            c.skip(4)?;
            let pad = c.take(16)?;
            let target = if cache == 2 {
                let off = u64::from(u32::from_le_bytes([pad[0], pad[1], pad[2], pad[3]]));
                Target::Soft(heap_name(seg, off)?)
            } else {
                Target::Hard(obj)
            };
            out.push(Link { name, target });
        }
        Ok(())
    }

    // -----------------------------------------------------------------------------------------------------------------
    // The data of a data set or an attribute.

    fn layout_bytes(&self, msgs: &[Msg], space: &Space, dtype: &Datatype) -> Result<Vec<u8>> {
        if msgs.iter().any(|m| m.kind == 0x07) {
            return err("data in external files", "IV.A.2.h");
        }
        let layout =
            find(msgs, 0x08).ok_or_else(|| Error::Io("hdf5: no data layout message (section IV.A.2.i)".into()))?;
        let n = nbytes(space, dtype)?;
        let mut c = self.cur_of(layout, "IV.A.2.i");
        let version = c.u8()?;
        let (class, compact, contiguous) = match version {
            1 | 2 => {
                let dims = c.u8()? as usize;
                let class = c.u8()?;
                c.skip(5)?;
                match class {
                    0 => {
                        c.skip(4 * dims)?;
                        let size = c.u32()? as usize;
                        (0, Some(c.take(size)?), None)
                    }
                    1 => {
                        let addr = c.addr()?;
                        (1, None, Some((addr, n)))
                    }
                    k => (k, None, None),
                }
            }
            3 | 4 => {
                let class = c.u8()?;
                match class {
                    0 => {
                        let size = c.u16()? as usize;
                        (0, Some(c.take(size)?), None)
                    }
                    1 => {
                        let addr = c.addr()?;
                        let size = c.length()?;
                        (1, None, Some((addr, size)))
                    }
                    k => (k, None, None),
                }
            }
            v => return err(format!("data layout message version {v}"), "IV.A.2.i"),
        };
        // the fill value message, the old one only where there is no new one (ADR 1239 F3)
        let fill = find(msgs, 0x05)
            .map(|m| (0x05, m))
            .or_else(|| find(msgs, 0x04).map(|m| (0x04, m)));
        let raw = match (class, compact, contiguous) {
            (0, Some(d), _) => d,
            (1, _, Some((addr, size))) => {
                if addr == UNDEF {
                    if version == 1 {
                        return err("an undefined address in a data layout message version 1", "IV.A.2.i");
                    }
                    // storage not allocated: its size says nothing about the data set (ADR 1345 G2)
                    return chunk::unallocated(self, n, dtype.size(), fill);
                }
                if size < n {
                    return err(
                        format!("contiguous storage of {size} bytes holds fewer than the {n} the data set needs"),
                        "IV.A.2.i",
                    );
                }
                self.bytes(addr, n)?
            }
            (2, _, _) => {
                let shape = space.shape.clone();
                let filters = find(msgs, 0x0B);
                let out = chunk::read(
                    self,
                    &ChunkedLayout {
                        message: layout,
                        shape: &shape,
                        element_size: dtype.size(),
                        filters,
                        fill,
                    },
                )?;
                if out.len() as u64 != n {
                    return err(
                        format!("chunked storage gave {} bytes where {n} are needed", out.len()),
                        "IV.A.2.i",
                    );
                }
                return Ok(out);
            }
            (3, _, _) => return err("virtual storage", "IV.A.2.i"),
            (k, _, _) => return err(format!("layout class {k}"), "IV.A.2.i"),
        };
        if (raw.len() as u64) < n {
            return err(
                format!(
                    "compact storage of {} bytes holds fewer than the {n} the data set needs",
                    raw.len()
                ),
                "IV.A.2.i",
            );
        }
        Ok(raw[..n as usize].to_vec())
    }
}

fn heap_name(seg: &[u8], off: u64) -> Result<String> {
    let s = usize::try_from(off).ok().and_then(|o| seg.get(o..)).ok_or_else(|| {
        Error::Io(format!(
            "hdf5: name offset {off} lies outside the local heap of {} bytes (section III.D)",
            seg.len()
        ))
    })?;
    let end = s
        .iter()
        .position(|&b| b == 0)
        .ok_or_else(|| Error::Io("hdf5: a name in the local heap has no terminating zero (section III.D)".into()))?;
    String::from_utf8(s[..end].to_vec())
        .map_err(|_| Error::Io("hdf5: a name in the local heap is not UTF-8 (section III.D)".into()))
}

fn find(msgs: &[Msg], kind: u16) -> Option<&[u8]> {
    msgs.iter().find(|m| m.kind == kind).map(|m| m.data.as_slice())
}

/// Bytes of a data set's or attribute's data: element count times element size, checked for overflow.
fn nbytes(space: &Space, dtype: &Datatype) -> Result<u64> {
    space
        .count()?
        .checked_mul(dtype.size() as u64)
        .map_or_else(|| err("the data size overflows", "IV.A.2.b"), Ok)
}

/// One header message: its type and its data.
struct Msg {
    kind: u16,
    data: Vec<u8>,
}

/// The input of [`chunk::read`]: the whole data layout message, the data set's shape, its element size and the filter
/// pipeline message (type 0x0B) if the header has one.
#[allow(dead_code)] // read by part B (ADR 1212)
pub(crate) struct ChunkedLayout<'a> {
    pub(crate) message: &'a [u8],
    pub(crate) shape: &'a [u64],
    pub(crate) element_size: usize,
    pub(crate) filters: Option<&'a [u8]>,
    /// The fill value message if the header has one, with its type: 0x05 (IV.A.2.f), else the old 0x04 (IV.A.2.e).
    pub(crate) fill: Option<(u16, &'a [u8])>,
}

/// A link of a group.
pub(crate) struct Link {
    pub(crate) name: String,
    pub(crate) target: Target,
}

/// Where a link points.
pub(crate) enum Target {
    /// The object header address of a hard link.
    Hard(u64),
    /// The value of a soft link.
    Soft(String),
    /// An external or user-defined link, by its type.
    Other(u8),
}

/// Decode a link message (section IV.A.2.g).
pub(crate) fn parse_link(file: &File, data: &[u8]) -> Result<Link> {
    let mut c = file.cur_of(data, "IV.A.2.g");
    let version = c.u8()?;
    if version != 1 {
        return err(format!("link message version {version}"), "IV.A.2.g");
    }
    let flags = c.u8()?;
    let kind = if flags & 8 != 0 { c.u8()? } else { 0 };
    if flags & 4 != 0 {
        c.skip(8)?;
    }
    if flags & 16 != 0 {
        let cset = c.u8()?;
        if cset > 1 {
            return err(format!("link name character set {cset}"), "IV.A.2.g");
        }
    }
    let len = c.uint(1 << (flags & 3))?;
    let name = c.take(usize::try_from(len).unwrap_or(usize::MAX))?;
    let name = String::from_utf8(name.to_vec())
        .map_err(|_| Error::Io("hdf5: a link name is not UTF-8 (section IV.A.2.g)".into()))?;
    let target = match kind {
        0 => Target::Hard(c.addr()?),
        1 => {
            let n = c.u16()? as usize;
            Target::Soft(String::from_utf8_lossy(c.take(n)?).into_owned())
        }
        k => Target::Other(k),
    };
    Ok(Link { name, target })
}

/// An attribute: its name and value.
pub(crate) struct Attribute {
    pub(crate) name: String,
    pub(crate) value: Value,
}

/// Decode an attribute message, versions 1 to 3 (section IV.A.2.m).
pub(crate) fn parse_attribute(file: &File, data: &[u8]) -> Result<Attribute> {
    let mut c = file.cur_of(data, "IV.A.2.m");
    let version = c.u8()?;
    if !(1..=3).contains(&version) {
        return err(format!("attribute message version {version}"), "IV.A.2.m");
    }
    let flags = c.u8()?;
    if version > 1 && flags & 3 != 0 {
        return err("an attribute with a shared datatype or dataspace", "IV.A.2.m");
    }
    let name_size = c.u16()? as usize;
    let dt_size = c.u16()? as usize;
    let ds_size = c.u16()? as usize;
    if version == 3 {
        let cset = c.u8()?;
        if cset > 1 {
            return err(format!("attribute name character set {cset}"), "IV.A.2.m");
        }
    }
    // version 1 pads the name, datatype and dataspace to multiples of 8
    let pad = |n: usize| if version == 1 { n.div_ceil(8) * 8 } else { n };
    let name = c.take(pad(name_size))?;
    let name = &name[..name_size.min(name.len())];
    let name = name.split(|&b| b == 0).next().unwrap_or_default();
    let name = String::from_utf8(name.to_vec())
        .map_err(|_| Error::Io("hdf5: an attribute name is not UTF-8 (section IV.A.2.m)".into()))?;
    let dt = c.take(pad(dt_size))?;
    let dtype = Datatype::parse(file, &dt[..dt_size])?;
    let ds = c.take(pad(ds_size))?;
    let space = Space::parse(file, &ds[..ds_size])?;
    let n = nbytes(&space, &dtype)?;
    let raw = c.take(usize::try_from(n).unwrap_or(usize::MAX))?.to_vec();
    Ok(Attribute {
        name,
        value: Value {
            dtype,
            shape: space.shape,
            raw,
        },
    })
}

// ---------------------------------------------------------------------------------------------------------------------
// Objects.

/// A group or a data set of an open [`File`].
pub struct Object<'f> {
    file: &'f File,
    path: String,
    msgs: Vec<Msg>,
}

impl<'f> Object<'f> {
    /// The path by which the object was reached.
    pub fn path(&self) -> &str {
        &self.path
    }

    /// True for a group: a symbol table message (old style) or a link info message (new style).
    pub fn is_group(&self) -> bool {
        self.msgs.iter().any(|m| m.kind == 0x11 || m.kind == 0x02)
    }

    /// True for a data set: a data layout message.
    pub fn is_dataset(&self) -> bool {
        self.msgs.iter().any(|m| m.kind == 0x08)
    }

    fn links(&self) -> Result<Vec<Link>> {
        let f = self.file;
        if let Some(st) = find(&self.msgs, 0x11) {
            let mut c = f.cur_of(st, "IV.A.2.r");
            let btree = c.addr()?;
            let heap = c.addr()?;
            return f.old_style_links(btree, heap);
        }
        let Some(info) = find(&self.msgs, 0x02) else {
            return err(
                format!("{} is not a group (no symbol table or link info message)", self.path),
                "IV.A.2.r, IV.A.2.c",
            );
        };
        let mut c = f.cur_of(info, "IV.A.2.c");
        let version = c.u8()?;
        if version != 0 {
            return err(format!("link info message version {version}"), "IV.A.2.c");
        }
        let flags = c.u8()?;
        if flags & 1 != 0 {
            c.skip(8)?;
        }
        if c.addr()? != UNDEF {
            return dense::links(f, info);
        }
        self.msgs
            .iter()
            .filter(|m| m.kind == 0x06)
            .map(|m| parse_link(f, &m.data))
            .collect()
    }

    /// The names of the links of a group, in stored order (B-tree order for an old-style group, message order for a
    /// compact new-style group).
    pub fn children(&self) -> Result<Vec<String>> {
        Ok(self.links()?.into_iter().map(|l| l.name).collect())
    }

    /// The object a hard link of this group names.
    pub fn child(&self, name: &str) -> Result<Object<'f>> {
        let link = self.links()?.into_iter().find(|l| l.name == name);
        let path = if self.path.ends_with('/') {
            format!("{}{name}", self.path)
        } else {
            format!("{}/{name}", self.path)
        };
        match link.map(|l| l.target) {
            Some(Target::Hard(addr)) => self.file.object_at(addr, path),
            Some(Target::Soft(to)) => err(format!("{path} is a soft link to '{to}', not followed"), "IV.A.2.g"),
            Some(Target::Other(k)) => err(format!("{path} is a link of type {k}, not followed"), "IV.A.2.g"),
            None => err(format!("{path}: no such link"), "IV.A.2.g"),
        }
    }

    fn attributes(&self) -> Result<Vec<Attribute>> {
        let f = self.file;
        let mut out: Vec<Attribute> = self
            .msgs
            .iter()
            .filter(|m| m.kind == 0x0C)
            .map(|m| parse_attribute(f, &m.data))
            .collect::<Result<_>>()?;
        if let Some(info) = find(&self.msgs, 0x15) {
            let mut c = f.cur_of(info, "IV.A.2.v");
            let version = c.u8()?;
            if version != 0 {
                return err(format!("attribute info message version {version}"), "IV.A.2.v");
            }
            if c.u8()? & 1 != 0 {
                c.skip(2)?;
            }
            if c.addr()? != UNDEF {
                out.extend(dense::attributes(f, info)?);
            }
        }
        Ok(out)
    }

    /// The names of the object's attributes, in stored order.
    pub fn attribute_names(&self) -> Result<Vec<String>> {
        Ok(self.attributes()?.into_iter().map(|a| a.name).collect())
    }

    /// The value of an attribute.
    pub fn attribute(&self, name: &str) -> Result<Value> {
        match self.attributes()?.into_iter().find(|a| a.name == name) {
            Some(a) => Ok(a.value),
            None => err(format!("{}: no attribute '{name}'", self.path), "IV.A.2.m"),
        }
    }

    /// The data of a data set.
    pub fn read(&self) -> Result<Value> {
        let f = self.file;
        let ds = find(&self.msgs, 0x01).ok_or_else(|| {
            Error::Io(format!(
                "hdf5: {} has no dataspace message (section IV.A.2.b)",
                self.path
            ))
        })?;
        let dt = find(&self.msgs, 0x03).ok_or_else(|| {
            Error::Io(format!(
                "hdf5: {} has no datatype message (section IV.A.2.d)",
                self.path
            ))
        })?;
        let space = Space::parse(f, ds)?;
        let dtype = Datatype::parse(f, dt)?;
        let raw = f.layout_bytes(&self.msgs, &space, &dtype)?;
        Ok(Value {
            dtype,
            shape: space.shape,
            raw,
        })
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// Dataspace (IV.A.2.b) and datatype (IV.A.2.d).

struct Space {
    shape: Vec<u64>,
    null: bool,
}

impl Space {
    fn parse(f: &File, data: &[u8]) -> Result<Space> {
        let mut c = f.cur_of(data, "IV.A.2.b");
        let version = c.u8()?;
        let rank = c.u8()? as usize;
        let flags = c.u8()?;
        let null = match version {
            1 => {
                c.skip(5)?;
                if flags & 2 != 0 {
                    return err("permutation indices", "IV.A.2.b");
                }
                false
            }
            2 => match c.u8()? {
                0 | 1 => false,
                2 => true,
                t => return err(format!("dataspace type {t}"), "IV.A.2.b"),
            },
            v => return err(format!("dataspace message version {v}"), "IV.A.2.b"),
        };
        let shape = (0..rank).map(|_| c.length()).collect::<Result<Vec<_>>>()?;
        Ok(Space { shape, null })
    }

    fn count(&self) -> Result<u64> {
        if self.null {
            return Ok(0);
        }
        self.shape
            .iter()
            .try_fold(1u64, |n, &d| n.checked_mul(d))
            .map_or_else(|| err("the element count overflows", "IV.A.2.b"), Ok)
    }
}

/// The datatypes this reader decodes (section IV.A.2.d).
#[derive(Debug, Clone, PartialEq)]
pub enum Datatype {
    /// Class 0, fixed-point.
    Integer {
        /// Bytes per element: 1, 2, 4 or 8.
        size: usize,
        /// Two's complement.
        signed: bool,
        /// Byte order big-endian.
        big_endian: bool,
        /// Bit offset of the value.
        offset: u16,
        /// Bits of precision.
        precision: u16,
    },
    /// Class 1, floating-point, mantissa normalization 2 (implied leading bit).
    Float {
        /// Bytes per element: 1, 2, 4 or 8.
        size: usize,
        /// Byte order big-endian.
        big_endian: bool,
        /// Bit position of the sign.
        sign: u8,
        /// Bit position and size of the exponent.
        exponent: (u8, u8),
        /// Bit position and size of the mantissa.
        mantissa: (u8, u8),
        /// Exponent bias.
        bias: u32,
    },
    /// Class 3, fixed-length string.
    String {
        /// Bytes per element.
        size: usize,
        /// Padding type: 0 null terminate, 1 null pad, 2 space pad.
        pad: u8,
        /// UTF-8 (else ASCII).
        utf8: bool,
    },
}

impl Datatype {
    fn parse(f: &File, data: &[u8]) -> Result<Datatype> {
        let mut c = f.cur_of(data, "IV.A.2.d");
        let cv = c.u8()?;
        let (class, version) = (cv & 15, cv >> 4);
        if !(1..=5).contains(&version) {
            return err(format!("datatype message version {version}"), "IV.A.2.d");
        }
        let bits = c.uint(3)? as u32;
        let size = c.u32()? as usize;
        let sized = |size: usize| -> Result<()> {
            if [1, 2, 4, 8].contains(&size) {
                Ok(())
            } else {
                err(format!("a number of {size} bytes (1, 2, 4 or 8 are read)"), "IV.A.2.d")
            }
        };
        match class {
            0 => {
                sized(size)?;
                let offset = c.u16()?;
                let precision = c.u16()?;
                if precision == 0 || usize::from(offset) + usize::from(precision) > 8 * size {
                    return err(
                        format!("fixed-point offset {offset} and precision {precision} in {size} bytes"),
                        "IV.A.2.d",
                    );
                }
                Ok(Datatype::Integer {
                    size,
                    signed: bits & 8 != 0,
                    big_endian: bits & 1 != 0,
                    offset,
                    precision,
                })
            }
            1 => {
                sized(size)?;
                let big_endian = match (bits >> 6 & 1, bits & 1) {
                    (0, 0) => false,
                    (0, 1) => true,
                    (1, 1) => return err("VAX byte order", "IV.A.2.d"),
                    _ => return err("a reserved floating-point byte order", "IV.A.2.d"),
                };
                let norm = bits >> 4 & 3;
                if norm != 2 {
                    return err(
                        format!("mantissa normalization {norm} (2, implied leading bit, is read)"),
                        "IV.A.2.d",
                    );
                }
                let sign = (bits >> 8 & 0xff) as u8;
                c.skip(4)?; // bit offset and precision
                let exponent = (c.u8()?, c.u8()?);
                let mantissa = (c.u8()?, c.u8()?);
                let bias = c.u32()?;
                let fits = |(at, n): (u8, u8)| usize::from(at) + usize::from(n) <= 8 * size;
                if usize::from(sign) >= 8 * size
                    || !fits(exponent)
                    || !fits(mantissa)
                    || exponent.1 == 0
                    || exponent.1 > 16
                    || mantissa.1 > 52
                {
                    return err(format!("floating-point fields sign {sign}, exponent {exponent:?}, mantissa {mantissa:?} in {size} bytes"), "IV.A.2.d");
                }
                Ok(Datatype::Float {
                    size,
                    big_endian,
                    sign,
                    exponent,
                    mantissa,
                    bias,
                })
            }
            3 => {
                let pad = (bits & 15) as u8;
                let cset = bits >> 4 & 15;
                if pad > 2 || cset > 1 || size == 0 {
                    return err(
                        format!("string padding {pad}, character set {cset}, size {size}"),
                        "IV.A.2.d",
                    );
                }
                Ok(Datatype::String {
                    size,
                    pad,
                    utf8: cset == 1,
                })
            }
            k => {
                let name = [
                    "fixed-point",
                    "floating-point",
                    "time",
                    "string",
                    "bit field",
                    "opaque",
                    "compound",
                    "reference",
                    "enumerated",
                    "variable-length",
                    "array",
                    "complex",
                ]
                .get(k as usize)
                .copied()
                .unwrap_or("unknown");
                err(format!("datatype class {k} ({name})"), "IV.A.2.d")
            }
        }
    }

    /// Bytes per element.
    pub fn size(&self) -> usize {
        match *self {
            Datatype::Integer { size, .. } | Datatype::Float { size, .. } | Datatype::String { size, .. } => size,
        }
    }
}

/// The element bytes as an unsigned integer, in the element's byte order.
fn element(b: &[u8], big_endian: bool) -> u64 {
    if big_endian {
        b.iter().fold(0u64, |v, &x| (v << 8) | u64::from(x))
    } else {
        b.iter().rev().fold(0u64, |v, &x| (v << 8) | u64::from(x))
    }
}

/// 2^n as an f64, exactly, for -1074 <= n <= 1023.
fn pow2(n: i64) -> Option<f64> {
    if (-1022..=1023).contains(&n) {
        Some(f64::from_bits(((n + 1023) as u64) << 52))
    } else if (-1074..-1022).contains(&n) {
        Some(f64::from_bits(1u64 << (n + 1074)))
    } else {
        None
    }
}

/// An attribute's or a data set's data: datatype, shape and the raw element bytes in C order (section IV.B).
#[derive(Debug, Clone, PartialEq)]
pub struct Value {
    /// The datatype of the elements.
    pub dtype: Datatype,
    shape: Vec<u64>,
    raw: Vec<u8>,
}

impl Value {
    /// The dimension sizes, slowest first; empty for a scalar.
    pub fn shape(&self) -> &[u64] {
        &self.shape
    }

    /// The raw element bytes, in C order and the file's byte order.
    pub fn bytes(&self) -> &[u8] {
        &self.raw
    }

    fn elements(&self) -> impl Iterator<Item = &[u8]> {
        self.raw.chunks_exact(self.dtype.size())
    }

    /// The elements as integers: a signed or unsigned fixed-point value that fits an i64; anything else is an error.
    pub fn to_i64(&self) -> Result<Vec<i64>> {
        let Datatype::Integer {
            signed,
            big_endian,
            offset,
            precision,
            ..
        } = self.dtype
        else {
            return err(format!("{:?} data read as integers", self.dtype), "IV.A.2.d");
        };
        self.elements()
            .map(|b| {
                let v = element(b, big_endian) >> offset;
                let mask = if precision >= 64 {
                    u64::MAX
                } else {
                    (1u64 << precision) - 1
                };
                let v = v & mask;
                if signed && precision < 64 && v >> (precision - 1) & 1 == 1 {
                    Ok((v | !mask) as i64)
                } else if signed || v <= i64::MAX as u64 {
                    Ok(v as i64)
                } else {
                    err(format!("the unsigned value {v} exceeds i64"), "IV.A.2.d")
                }
            })
            .collect()
    }

    /// The elements as f64: floating-point values exactly; integers whose magnitude is at most 2^53.
    pub fn to_f64(&self) -> Result<Vec<f64>> {
        match self.dtype {
            Datatype::Integer { signed, .. } => {
                let ints = if signed {
                    self.to_i64()?.into_iter().map(i128::from).collect::<Vec<_>>()
                } else {
                    let Datatype::Integer {
                        big_endian,
                        offset,
                        precision,
                        ..
                    } = self.dtype
                    else {
                        unreachable!()
                    };
                    let mask = if precision >= 64 {
                        u64::MAX
                    } else {
                        (1u64 << precision) - 1
                    };
                    self.elements()
                        .map(|b| i128::from((element(b, big_endian) >> offset) & mask))
                        .collect()
                };
                ints.into_iter()
                    .map(|v| {
                        if v.unsigned_abs() <= 1u128 << 53 {
                            Ok(v as f64)
                        } else {
                            err(format!("the integer {v} is not exact as f64"), "IV.A.2.d")
                        }
                    })
                    .collect()
            }
            Datatype::Float {
                big_endian,
                sign,
                exponent,
                mantissa,
                bias,
                ..
            } => self
                .elements()
                .map(|b| {
                    let v = element(b, big_endian);
                    let field = |(at, n): (u8, u8)| (v >> at) & ((1u64 << n) - 1);
                    let (e, m) = (field(exponent), field(mantissa));
                    let s = if v >> sign & 1 == 1 { -1.0 } else { 1.0 };
                    let emax = (1u64 << exponent.1) - 1;
                    let mbits = i64::from(mantissa.1);
                    let (sig, p) = if e == emax {
                        return Ok(if m == 0 { s * f64::INFINITY } else { f64::NAN });
                    } else if e == 0 {
                        (m, 1 - i64::from(bias) - mbits)
                    } else {
                        (m | 1u64 << mantissa.1, e as i64 - i64::from(bias) - mbits)
                    };
                    match pow2(p) {
                        Some(x) => Ok(s * (sig as f64) * x),
                        None if sig == 0 => Ok(s * 0.0),
                        None => err(
                            format!("a floating-point value with exponent {p} is outside f64"),
                            "IV.A.2.d",
                        ),
                    }
                })
                .collect(),
            Datatype::String { .. } => err("string data read as numbers", "IV.A.2.d"),
        }
    }

    /// The elements as strings, with their padding removed (null terminate and null pad: cut at the first zero; space
    /// pad: trailing spaces removed).
    pub fn to_strings(&self) -> Result<Vec<String>> {
        let Datatype::String { pad, .. } = self.dtype else {
            return err(format!("{:?} data read as strings", self.dtype), "IV.A.2.d");
        };
        self.elements()
            .map(|b| {
                let s = if pad == 2 {
                    let end = b.iter().rposition(|&x| x != b' ').map_or(0, |i| i + 1);
                    &b[..end]
                } else {
                    b.split(|&x| x == 0).next().unwrap_or_default()
                };
                String::from_utf8(s.to_vec())
                    .map_err(|_| Error::Io("hdf5: a string is not UTF-8 (section IV.A.2.d)".into()))
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::lookup3;

    /// ADR 1211 S2: the self-test values of Jenkins' lookup3.c, lines 973 to 987.
    #[test]
    fn lookup3_self_test() {
        let key = b"Four score and seven years ago";
        assert_eq!(lookup3(key, 0), 0x1777_0551);
        assert_eq!(lookup3(key, 1), 0xcd62_8161);
        assert_eq!(lookup3(b"", 0), 0xdead_beef);
    }
}
