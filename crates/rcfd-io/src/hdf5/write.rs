//! A minimal HDF5 writer (F-103, ADR 1216, part E of ADR 1210), from the HDF5 File Format Specification 3.0:
//! superblock version 0 (II.A), version 1 object headers (IV.A.1.a), old-style groups (one version 1 B-tree node of type
//! 0, one symbol table node and a local heap per group, III.A.1 to III.D, IV.A.2.r), contiguous data (IV.A.2.i version
//! 3), attributes in the object header (IV.A.2.m version 1). Sizes of offsets and lengths 8; all fields little-endian.

use rcfd_core::{Error, Result};

/// The undefined address: all bits set (V).
const UNDEF: u64 = u64::MAX;
/// Group Internal Node K: sizes every B-tree node (II.A, III.A.1); each group here has one node with one child.
const INTERNAL_K: usize = 16;
/// Bytes of a symbol table entry with 8-byte offsets (III.C).
const ENTRY: usize = 40;

/// The element types this writer writes (IV.A.2.d).
#[derive(Clone, Copy, Debug)]
pub(crate) enum Dt {
    /// 1-byte signed integer.
    I8,
    /// 4-byte signed integer.
    I32,
    /// IEEE single.
    F32,
    /// IEEE double.
    F64,
    /// Fixed-length string of this many bytes, null-terminated, ASCII.
    Str(u32),
}

/// An attribute: name, type, shape (empty: scalar) and raw little-endian bytes.
pub(crate) struct Attr {
    pub name: String,
    pub dt: Dt,
    pub shape: Vec<u64>,
    pub raw: Vec<u8>,
}

/// A group with its attributes and named children, or a data set with its attributes, type, shape and raw bytes in C
/// order.
pub(crate) enum Node {
    Group {
        attrs: Vec<Attr>,
        kids: Vec<(String, Node)>,
    },
    Data {
        attrs: Vec<Attr>,
        dt: Dt,
        shape: Vec<u64>,
        raw: Vec<u8>,
    },
}

fn pad8(v: &mut Vec<u8>) {
    v.resize(v.len().div_ceil(8) * 8, 0);
}

/// The datatype message body, version 1 (IV.A.2.d).
fn dtype(dt: Dt) -> Vec<u8> {
    let fixed = |size: u32| {
        // class 0, version 1; bit 3 signed; little-endian; offset 0, precision all bits
        let mut v = vec![0x10, 0x08, 0, 0];
        v.extend(size.to_le_bytes());
        v.extend(0u16.to_le_bytes());
        v.extend((size as u16 * 8).to_le_bytes());
        v
    };
    let float = |size: u32, sign: u8, eloc: u8, esize: u8, msize: u8, bias: u32| {
        // class 1, version 1; bits 4-5 mantissa normalization 2; bits 8-15 sign location
        let mut v = vec![0x11, 0x20, sign, 0];
        v.extend(size.to_le_bytes());
        v.extend(0u16.to_le_bytes());
        v.extend((size as u16 * 8).to_le_bytes());
        v.extend([eloc, esize, 0, msize]);
        v.extend(bias.to_le_bytes());
        v
    };
    match dt {
        Dt::I8 => fixed(1),
        Dt::I32 => fixed(4),
        Dt::F32 => float(4, 31, 23, 8, 23, 127),
        Dt::F64 => float(8, 63, 52, 11, 52, 1023),
        Dt::Str(n) => {
            // class 3, version 1; padding type 0 (null terminate), ASCII
            let mut v = vec![0x13, 0, 0, 0];
            v.extend(n.to_le_bytes());
            v
        }
    }
}

/// The dataspace message body, version 1, no maximum sizes (IV.A.2.b); rank 0 is scalar.
fn dataspace(shape: &[u64]) -> Vec<u8> {
    let mut v = vec![1, shape.len() as u8, 0, 0, 0, 0, 0, 0];
    for d in shape {
        v.extend(d.to_le_bytes());
    }
    v
}

/// The attribute message body, version 1 (IV.A.2.m): name, datatype and dataspace each padded to a multiple of 8.
fn attribute(a: &Attr) -> Vec<u8> {
    let (dt, ds) = (dtype(a.dt), dataspace(&a.shape));
    let mut v = vec![1, 0];
    v.extend((a.name.len() as u16 + 1).to_le_bytes());
    v.extend((dt.len() as u16).to_le_bytes());
    v.extend((ds.len() as u16).to_le_bytes());
    for part in [[a.name.as_bytes(), &[0]].concat(), dt, ds] {
        let mut p = part;
        pad8(&mut p);
        v.extend(p);
    }
    v.extend(&a.raw);
    v
}

/// One header message of a version 1 object header (IV.A.1.a): type, size, flags, 3 reserved bytes, the data padded to
/// a multiple of 8.
fn message(out: &mut Vec<u8>, kind: u16, flags: u8, data: &[u8]) -> Result<()> {
    let mut d = data.to_vec();
    pad8(&mut d);
    let size = u16::try_from(d.len()).map_err(|_| {
        Error::Io(format!(
            "hdf5 write: a header message of {} bytes (section IV.A.1.a)",
            d.len()
        ))
    })?;
    out.extend(kind.to_le_bytes());
    out.extend(size.to_le_bytes());
    out.extend([flags, 0, 0, 0]);
    out.extend(d);
    Ok(())
}

struct Writer {
    buf: Vec<u8>,
    leaf_k: usize,
}

impl Writer {
    /// Append a block at the next 8-byte aligned address and return that address.
    fn put(&mut self, bytes: &[u8]) -> u64 {
        pad8(&mut self.buf);
        let at = self.buf.len() as u64;
        self.buf.extend(bytes);
        at
    }

    /// A version 1 object header (IV.A.1.a) of the given messages.
    fn header(&mut self, attrs: &[Attr], mut msgs: Vec<u8>, mut count: u16) -> Result<u64> {
        for a in attrs {
            message(&mut msgs, 0x000C, 0, &attribute(a))?;
            count += 1;
        }
        let mut h = vec![1, 0];
        h.extend(count.to_le_bytes());
        h.extend(1u32.to_le_bytes());
        h.extend((msgs.len() as u32).to_le_bytes());
        h.extend(0u32.to_le_bytes());
        h.extend(msgs);
        Ok(self.put(&h))
    }

    /// Write a node, its children first; returns its object header address and, for a group, its B-tree and heap.
    fn node(&mut self, n: &Node) -> Result<(u64, Option<(u64, u64)>)> {
        match n {
            Node::Data { attrs, dt, shape, raw } => {
                let at = self.put(raw);
                let mut msgs = Vec::new();
                message(&mut msgs, 0x0001, 0, &dataspace(shape))?;
                message(&mut msgs, 0x0003, 1, &dtype(*dt))?;
                // fill value version 2: allocation late, written if set by the user, undefined (IV.A.2.f)
                message(&mut msgs, 0x0005, 1, &[2, 2, 2, 0])?;
                let mut layout = vec![3, 1];
                layout.extend(at.to_le_bytes());
                layout.extend((raw.len() as u64).to_le_bytes());
                message(&mut msgs, 0x0008, 0, &layout)?;
                Ok((self.header(attrs, msgs, 4)?, None))
            }
            Node::Group { attrs, kids } => {
                let mut sorted: Vec<&(String, Node)> = kids.iter().collect();
                sorted.sort_by(|a, b| a.0.as_bytes().cmp(b.0.as_bytes()));
                let mut entries = Vec::new();
                for (name, kid) in &sorted {
                    entries.push((name.as_str(), self.node(kid)?));
                }
                // local heap (III.D): offset 0 the empty string, then each name zero-terminated, 8-byte aligned
                let mut data = vec![0u8; 8];
                let mut offsets = Vec::new();
                for (name, _) in &entries {
                    offsets.push(data.len() as u64);
                    data.extend(name.as_bytes());
                    data.push(0);
                    pad8(&mut data);
                }
                pad8(&mut self.buf);
                let heap_at = self.buf.len() as u64;
                let mut heap = b"HEAP".to_vec();
                heap.extend([0, 0, 0, 0]);
                heap.extend((data.len() as u64).to_le_bytes());
                heap.extend(UNDEF.to_le_bytes());
                heap.extend((heap_at + 32).to_le_bytes());
                heap.extend(data);
                self.put(&heap);
                // one symbol table node (III.B), room for 2K entries
                let snod_at = if entries.is_empty() {
                    UNDEF
                } else {
                    let mut s = b"SNOD".to_vec();
                    s.extend([1, 0]);
                    s.extend((entries.len() as u16).to_le_bytes());
                    for ((_, (addr, cache)), off) in entries.iter().zip(&offsets) {
                        s.extend(off.to_le_bytes());
                        s.extend(addr.to_le_bytes());
                        match cache {
                            Some((bt, hp)) => {
                                s.extend(1u32.to_le_bytes());
                                s.extend(0u32.to_le_bytes());
                                s.extend(bt.to_le_bytes());
                                s.extend(hp.to_le_bytes());
                            }
                            None => s.extend([0u8; 24]),
                        }
                    }
                    s.resize(8 + 2 * self.leaf_k * ENTRY, 0);
                    self.put(&s)
                };
                // one B-tree node of type 0, level 0 (III.A.1): key 0 the empty name, key 1 the greatest name
                let mut t = b"TREE".to_vec();
                t.extend([0, 0]);
                t.extend((u16::from(!entries.is_empty())).to_le_bytes());
                t.extend(UNDEF.to_le_bytes());
                t.extend(UNDEF.to_le_bytes());
                if let Some(last) = offsets.last() {
                    t.extend(0u64.to_le_bytes());
                    t.extend(snod_at.to_le_bytes());
                    t.extend(last.to_le_bytes());
                }
                t.resize(24 + (2 * INTERNAL_K + 1) * 8 + 2 * INTERNAL_K * 8, 0);
                let tree_at = self.put(&t);
                let mut stab = tree_at.to_le_bytes().to_vec();
                stab.extend(heap_at.to_le_bytes());
                let mut msgs = Vec::new();
                message(&mut msgs, 0x0011, 0, &stab)?;
                Ok((self.header(attrs, msgs, 1)?, Some((tree_at, heap_at))))
            }
        }
    }
}

/// The most children of any group of the tree.
fn most_kids(n: &Node) -> usize {
    match n {
        Node::Data { .. } => 0,
        Node::Group { kids, .. } => kids.iter().map(|k| most_kids(&k.1)).max().unwrap_or(0).max(kids.len()),
    }
}

/// Write a tree whose root is a group as the bytes of an HDF5 file.
pub(crate) fn write(root: &Node) -> Result<Vec<u8>> {
    if !matches!(root, Node::Group { .. }) {
        return Err(Error::Io("hdf5 write: the root must be a group (section II.A)".into()));
    }
    // Group Leaf Node K so that every group's children fit one symbol table node of 2K entries (II.A, III.B)
    let leaf_k = most_kids(root).div_ceil(2).max(4);
    let leaf_k16 = u16::try_from(leaf_k)
        .map_err(|_| Error::Io("hdf5 write: a group with more than 131070 children (section II.A)".into()))?;
    let mut w = Writer {
        buf: vec![0u8; 96],
        leaf_k,
    };
    let (root_at, cache) = w.node(root)?;
    let (bt, hp) = cache.unwrap_or((UNDEF, UNDEF));
    pad8(&mut w.buf);
    let eof = w.buf.len() as u64;
    // superblock version 0 (II.A) and the root group's symbol table entry (III.C)
    let mut sb = vec![0x89, 0x48, 0x44, 0x46, 0x0d, 0x0a, 0x1a, 0x0a, 0, 0, 0, 0, 0, 8, 8, 0];
    sb.extend(leaf_k16.to_le_bytes());
    sb.extend((INTERNAL_K as u16).to_le_bytes());
    sb.extend(0u32.to_le_bytes());
    for a in [0, UNDEF, eof, UNDEF, 0, root_at] {
        sb.extend(a.to_le_bytes());
    }
    sb.extend(1u32.to_le_bytes());
    sb.extend(0u32.to_le_bytes());
    sb.extend(bt.to_le_bytes());
    sb.extend(hp.to_le_bytes());
    w.buf[..96].copy_from_slice(&sb);
    Ok(w.buf)
}
