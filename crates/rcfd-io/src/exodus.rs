//! Exodus II reader for files in netCDF classic and 64-bit-offset form (F-1036, ADR 0951).
//!
//! The netCDF layer follows the netCDF classic format specification (Unidata, "File Format Specifications", "The Format in
//! Detail" and "Notes on Computing File Offsets"; the 64-bit offset form differs only in the version byte and the width
//! of a variable's `begin`). The Exodus II names follow SAND92-2137 Appendix A (dimensions `num_dim`, `num_nodes`,
//! `num_el_blk`, ..., variables `coord`, `connect#` with the attribute `elem_type`, `eb_prop1`, `elem_ss#`, `side_ss#`,
//! `node_ns#`), the SEACAS large-model page (`coordx`, `coordy`, `coordz`) and the Nalu-Wind manual (`eb_names`,
//! `ss_names`); the side numbering is Table 4.2 of the SEACAS Exodus description. ADR 0951 lists the sources with their
//! places. No netCDF or Exodus library code was used.
//!
//! Element blocks of linear tetrahedra and hexahedra become cell zones, side sets patches (or face zones where the faces
//! are interior) and node sets named node sets of the [`Mesh`]. Every other element type is refused naming its block, and
//! a netCDF-4 (HDF5) or CDF5 file is refused (ADR 0048 D7: no HDF5 reader is adopted).

use crate::common::{build_mesh_keeping, cell_face_template, Shape, SurfaceGroup};
use rcfd_core::vec3::Vec3;
use rcfd_core::{Error, Result};
use rcfd_mesh::mesh::MeshTopology;
use rcfd_mesh::Mesh;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

/// File extensions the solid case reads with this reader (any letter case).
pub const EXTENSIONS: [&str; 2] = ["exo", "e"];

/// The HDF5 format signature (HDF5 File Format Specification, section II.A).
pub const HDF5_SIGNATURE: [u8; 8] = [0x89, b'H', b'D', b'F', b'\r', b'\n', 0x1a, b'\n'];

/// Table 4.2 of the SEACAS Exodus description: the first-order nodes (1-based) of each side of a TETRA element.
pub const TET_SIDES: [[usize; 3]; 4] = [[1, 2, 4], [2, 3, 4], [1, 4, 3], [1, 3, 2]];
/// Table 4.2 of the SEACAS Exodus description: the first-order nodes (1-based) of each side of a HEX element.
pub const HEX_SIDES: [[usize; 4]; 6] = [
    [1, 2, 6, 5],
    [2, 3, 7, 6],
    [3, 4, 8, 7],
    [1, 5, 8, 4],
    [1, 4, 3, 2],
    [5, 6, 7, 8],
];

fn bad<T>(msg: impl Into<String>) -> Result<T> {
    Err(Error::Io(format!("exodus: {}", msg.into())))
}

/// An element block, side set or node set as read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entity {
    /// The ID (property "ID", or the 1-based index where the file has none).
    pub id: i64,
    /// The name used in the mesh.
    pub name: String,
    /// Elements, sides or nodes in the file.
    pub count: usize,
}

/// What a read found besides the mesh.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ExodusReport {
    /// `classic` or `64-bit offset`.
    pub form: &'static str,
    /// Element blocks with elements, in file order.
    pub blocks: Vec<Entity>,
    /// Side sets with sides, in file order.
    pub side_sets: Vec<Entity>,
    /// Node sets with nodes, in file order.
    pub node_sets: Vec<Entity>,
    /// Non-fatal notes: what was skipped, dropped or not read.
    pub notes: Vec<String>,
    /// Elements of the file that are not in the mesh, counted by kind (ADR 1339).
    pub dropped: Vec<(String, usize)>,
}

/// True for a file this reader should take: one that starts with `CDF`, or whose extension is `.exo` or `.e`.
pub fn claims(path: &Path, bytes: &[u8]) -> bool {
    bytes.starts_with(b"CDF")
        || path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| EXTENSIONS.iter().any(|x| e.eq_ignore_ascii_case(x)))
}

/// Read an Exodus II file.
pub fn read_file(path: impl AsRef<Path>) -> Result<Mesh> {
    read_file_with_report(path).map(|(m, _)| m)
}

/// Read an Exodus II file, with the report.
pub fn read_file_with_report(path: impl AsRef<Path>) -> Result<(Mesh, ExodusReport)> {
    read(&std::fs::read(path)?, &mut None)
}

/// [`read_file`], keeping a mesh that `Mesh::validate` refuses in `failed` (`Mesh::from_topology_keeping`; ADR 1298 D4).
pub fn read_file_keeping(path: impl AsRef<Path>, failed: &mut Option<MeshTopology>) -> Result<Mesh> {
    read(&std::fs::read(path)?, failed).map(|(m, _)| m)
}

/// Read an Exodus II file from its bytes.
pub fn read_bytes(data: &[u8]) -> Result<Mesh> {
    read_bytes_with_report(data).map(|(m, _)| m)
}

// ---------------------------------------------------------------------------------------------------------------------
// netCDF classic and 64-bit offset (ADR 0951 D1).

const NC_DIMENSION: u32 = 0x0A;
const NC_VARIABLE: u32 = 0x0B;
const NC_ATTRIBUTE: u32 = 0x0C;

#[derive(Debug, Clone, PartialEq)]
enum Values {
    Byte(Vec<i8>),
    Char(Vec<u8>),
    Short(Vec<i16>),
    Int(Vec<i32>),
    Float(Vec<f32>),
    Double(Vec<f64>),
}

fn ext_size(t: u32) -> Option<usize> {
    match t {
        1 | 2 => Some(1),
        3 => Some(2),
        4 | 5 => Some(4),
        6 => Some(8),
        _ => None,
    }
}

fn decode(t: u32, b: &[u8]) -> Values {
    match t {
        1 => Values::Byte(b.iter().map(|&x| x as i8).collect()),
        2 => Values::Char(b.to_vec()),
        3 => Values::Short(b.chunks_exact(2).map(|c| i16::from_be_bytes([c[0], c[1]])).collect()),
        4 => Values::Int(
            b.chunks_exact(4)
                .map(|c| i32::from_be_bytes([c[0], c[1], c[2], c[3]]))
                .collect(),
        ),
        5 => Values::Float(
            b.chunks_exact(4)
                .map(|c| f32::from_be_bytes([c[0], c[1], c[2], c[3]]))
                .collect(),
        ),
        _ => Values::Double(
            b.chunks_exact(8)
                .map(|c| f64::from_be_bytes([c[0], c[1], c[2], c[3], c[4], c[5], c[6], c[7]]))
                .collect(),
        ),
    }
}

struct Cursor<'a> {
    b: &'a [u8],
    pos: usize,
}

impl<'a> Cursor<'a> {
    fn take(&mut self, n: usize, what: &str) -> Result<&'a [u8]> {
        match self.pos.checked_add(n) {
            Some(end) if end <= self.b.len() => {
                let s = &self.b[self.pos..end];
                self.pos = end;
                Ok(s)
            }
            _ => bad(format!(
                "truncated: {what} needs {n} bytes at byte {} of {}",
                self.pos,
                self.b.len()
            )),
        }
    }
    fn u32(&mut self, what: &str) -> Result<u32> {
        let s = self.take(4, what)?;
        Ok(u32::from_be_bytes([s[0], s[1], s[2], s[3]]))
    }
    fn u64(&mut self, what: &str) -> Result<u64> {
        let s = self.take(8, what)?;
        Ok(u64::from_be_bytes([s[0], s[1], s[2], s[3], s[4], s[5], s[6], s[7]]))
    }
    // A NON_NEG count of items each of at least `min` bytes, checked against the bytes left.
    fn count(&mut self, min: usize, what: &str) -> Result<usize> {
        let at = self.pos;
        let n = self.u32(what)?;
        if n > i32::MAX as u32 {
            return bad(format!("{what} at byte {at}: {n} is not a non-negative count"));
        }
        let n = n as usize;
        if n.saturating_mul(min) > self.b.len() - self.pos {
            return bad(format!(
                "truncated: {what} at byte {at} counts {n} items, more than the {} bytes left hold",
                self.b.len() - self.pos
            ));
        }
        Ok(n)
    }
    fn padded(&mut self, n: usize, what: &str) -> Result<&'a [u8]> {
        let s = self.take(n, what)?;
        self.take((4 - n % 4) % 4, what)?;
        Ok(s)
    }
    fn name(&mut self, what: &str) -> Result<String> {
        let n = self.count(1, what)?;
        Ok(String::from_utf8_lossy(self.padded(n, what)?).into_owned())
    }
    fn atts(&mut self, what: &str) -> Result<Vec<(String, Values)>> {
        let at = self.pos;
        let tag = self.u32(what)?;
        let n = self.count(12, what)?;
        if tag == 0 && n == 0 {
            return Ok(Vec::new());
        }
        if tag != NC_ATTRIBUTE {
            return bad(format!("{what} at byte {at}: tag {tag:#x} is not an attribute list"));
        }
        let mut out = Vec::with_capacity(n);
        for _ in 0..n {
            let name = self.name(what)?;
            let at = self.pos;
            let t = self.u32(what)?;
            let size = ext_size(t).ok_or_else(|| {
                Error::Io(format!(
                    "exodus: attribute '{name}' at byte {at}: type {t} is not a netCDF type"
                ))
            })?;
            let k = self.count(size, what)?;
            let b = self.padded(k * size, what)?;
            out.push((name, decode(t, b)));
        }
        Ok(out)
    }
}

#[derive(Debug, Clone)]
struct Var {
    name: String,
    dims: Vec<usize>,
    atts: Vec<(String, Values)>,
    t: u32,
    begin: u64,
}

struct NetCdf<'a> {
    data: &'a [u8],
    version: u8,
    dims: Vec<(String, usize)>,
    vars: Vec<Var>,
}

impl<'a> NetCdf<'a> {
    fn parse(data: &'a [u8]) -> Result<NetCdf<'a>> {
        let mut c = Cursor { b: data, pos: 0 };
        let magic = c.take(4, "the magic number")?;
        let version = match magic {
            [b'C', b'D', b'F', v @ (1 | 2)] => *v,
            [b'C', b'D', b'F', 5] => {
                return bad("the file is in the CDF5 (64-bit data) form, which is not read; write it in netCDF classic or 64-bit-offset form")
            }
            [b'C', b'D', b'F', v] => return bad(format!("netCDF version byte {v} is not read (1 classic, 2 64-bit offset)")),
            _ => return bad("not a netCDF classic or 64-bit-offset file (no 'CDF' magic)"),
        };
        let _numrecs = c.u32("numrecs")?;
        // dimensions
        let at = c.pos;
        let tag = c.u32("the dimension list")?;
        let n = c.count(8, "the dimension list")?;
        if !(tag == 0 && n == 0) && tag != NC_DIMENSION {
            return bad(format!("byte {at}: tag {tag:#x} is not a dimension list"));
        }
        let mut dims = Vec::with_capacity(n);
        for _ in 0..n {
            let name = c.name("a dimension name")?;
            let at = c.pos;
            let len = c.u32("a dimension length")?;
            if len > i32::MAX as u32 {
                return bad(format!("dimension '{name}' at byte {at}: length {len} is negative"));
            }
            dims.push((name, len as usize));
        }
        c.atts("the global attributes")?;
        // variables
        let at = c.pos;
        let tag = c.u32("the variable list")?;
        let n = c.count(16, "the variable list")?;
        if !(tag == 0 && n == 0) && tag != NC_VARIABLE {
            return bad(format!("byte {at}: tag {tag:#x} is not a variable list"));
        }
        let mut vars = Vec::with_capacity(n);
        for _ in 0..n {
            let name = c.name("a variable name")?;
            let rank = c.count(4, "a variable's rank")?;
            let mut vd = Vec::with_capacity(rank);
            for _ in 0..rank {
                let at = c.pos;
                let d = c.u32("a dimension id")? as usize;
                if d >= dims.len() {
                    return bad(format!(
                        "variable '{name}' at byte {at}: dimension id {d} is not defined"
                    ));
                }
                vd.push(d);
            }
            let atts = c.atts("a variable's attributes")?;
            let at = c.pos;
            let t = c.u32("a variable's type")?;
            if ext_size(t).is_none() {
                return bad(format!("variable '{name}' at byte {at}: type {t} is not a netCDF type"));
            }
            let _vsize = c.u32("a variable's vsize")?;
            let begin = if version == 2 {
                c.u64("a variable's begin")?
            } else {
                c.u32("a variable's begin")? as u64
            };
            vars.push(Var {
                name,
                dims: vd,
                atts,
                t,
                begin,
            });
        }
        Ok(NetCdf {
            data,
            version,
            dims,
            vars,
        })
    }

    fn dim(&self, name: &str) -> Option<usize> {
        self.dims.iter().find(|(n, _)| n == name).map(|&(_, l)| l)
    }

    fn var(&self, name: &str) -> Option<&Var> {
        self.vars.iter().find(|v| v.name == name)
    }

    fn shape(&self, v: &Var) -> Vec<usize> {
        v.dims.iter().map(|&d| self.dims[d].1).collect()
    }

    // The values of a non-record variable (a record variable's first dimension has length 0).
    fn values(&self, v: &Var) -> Result<Values> {
        let shape = self.shape(v);
        // the record dimension has length 0; no variable an Exodus mesh needs is a record variable
        if shape.first() == Some(&0) {
            return bad(format!("variable '{}' is a record variable, not read", v.name));
        }
        let size = ext_size(v.t).expect("checked at parse");
        let count = shape
            .iter()
            .try_fold(1usize, |a, &l| a.checked_mul(l))
            .and_then(|n| n.checked_mul(size));
        let start = usize::try_from(v.begin).ok();
        let end = match (start, count) {
            (Some(s), Some(n)) => s.checked_add(n),
            _ => None,
        };
        match (start, end) {
            (Some(s), Some(e)) if e <= self.data.len() => Ok(decode(v.t, &self.data[s..e])),
            _ => bad(format!(
                "truncated: variable '{}' needs {} bytes from byte {} of {}",
                v.name,
                count.map_or("too many".to_string(), |n| n.to_string()),
                v.begin,
                self.data.len()
            )),
        }
    }

    fn ints(&self, name: &str) -> Result<Option<Vec<i64>>> {
        let Some(v) = self.var(name) else {
            return Ok(None);
        };
        Ok(Some(match self.values(v)? {
            Values::Int(x) => x.into_iter().map(i64::from).collect(),
            Values::Short(x) => x.into_iter().map(i64::from).collect(),
            Values::Byte(x) => x.into_iter().map(i64::from).collect(),
            _ => return bad(format!("variable '{name}' is not of an integer type")),
        }))
    }

    fn reals(&self, name: &str) -> Result<Option<Vec<f64>>> {
        let Some(v) = self.var(name) else {
            return Ok(None);
        };
        Ok(Some(match self.values(v)? {
            Values::Double(x) => x,
            Values::Float(x) => x.into_iter().map(f64::from).collect(),
            _ => return bad(format!("variable '{name}' is not of a floating-point type")),
        }))
    }

    // The rows of a two-dimensional char variable, each cut at its first NUL and trimmed.
    fn strings(&self, name: &str) -> Result<Option<Vec<String>>> {
        let Some(v) = self.var(name) else {
            return Ok(None);
        };
        let shape = self.shape(v);
        let Values::Char(b) = self.values(v)? else {
            return bad(format!("variable '{name}' is not a char array"));
        };
        let width = if shape.len() == 2 { shape[1] } else { b.len() };
        if width == 0 {
            return Ok(Some(vec![String::new(); shape.first().copied().unwrap_or(0)]));
        }
        Ok(Some(
            b.chunks(width)
                .map(|r| {
                    let r = r.split(|&x| x == 0).next().unwrap_or(&[]);
                    String::from_utf8_lossy(r).trim().to_string()
                })
                .collect(),
        ))
    }
}

fn att_text(v: &Var, name: &str) -> Option<String> {
    v.atts.iter().find(|(n, _)| n == name).and_then(|(_, val)| match val {
        Values::Char(b) => {
            let b = b.split(|&x| x == 0).next().unwrap_or(&[]);
            Some(String::from_utf8_lossy(b).trim().to_string())
        }
        _ => None,
    })
}

// ---------------------------------------------------------------------------------------------------------------------
// The Exodus II mapping (ADR 0951 D2 to D5).

// The HDF5 signature at byte 0, 512, 1024, 2048, ... (HDF5 File Format Specification, section II.A).
fn has_hdf5_signature(data: &[u8]) -> bool {
    let mut at = 0usize;
    while at + HDF5_SIGNATURE.len() <= data.len() {
        if data[at..at + HDF5_SIGNATURE.len()] == HDF5_SIGNATURE {
            return true;
        }
        at = if at == 0 { 512 } else { at * 2 };
    }
    false
}

/// The linear element of an `elem_type` and a node count (ADR 0951 D4), or `None`.
pub fn element_shape(elem_type: &str, nodes: usize) -> Option<&'static str> {
    let head: String = elem_type.chars().take(3).collect::<String>().to_ascii_uppercase();
    match (head.as_str(), nodes) {
        ("TET", 4) => Some("tet4"),
        ("HEX", 8) => Some("hex8"),
        _ => None,
    }
}

fn ids(nc: &NetCdf, var: &str, n: usize, consumed: &mut BTreeSet<String>) -> Result<Vec<i64>> {
    match nc.ints(var)? {
        Some(v) => {
            consumed.insert(var.to_string());
            if v.len() != n {
                return bad(format!("variable '{var}' has {} values, {n} expected", v.len()));
            }
            Ok(v)
        }
        None => Ok((1..=n as i64).collect()),
    }
}

fn names(
    nc: &NetCdf,
    var: &str,
    n: usize,
    ids: &[i64],
    fallback: &str,
    what: &str,
    consumed: &mut BTreeSet<String>,
) -> Result<Vec<String>> {
    let given = nc.strings(var)?;
    if given.is_some() {
        consumed.insert(var.to_string());
    }
    let mut out = Vec::with_capacity(n);
    let mut seen = BTreeSet::new();
    for (i, id) in ids.iter().enumerate() {
        let name = given
            .as_ref()
            .and_then(|g| g.get(i))
            .filter(|s| !s.is_empty())
            .cloned()
            .unwrap_or_else(|| format!("{fallback}_{id}"));
        if !seen.insert(name.clone()) {
            return bad(format!("two {what} are named '{name}'"));
        }
        out.push(name);
    }
    Ok(out)
}

struct Element {
    shape: Shape,
    nodes: Vec<usize>,
}

/// Read an Exodus II file from its bytes, with the report (ADR 0951).
pub fn read_bytes_with_report(data: &[u8]) -> Result<(Mesh, ExodusReport)> {
    read(data, &mut None)
}

fn read(data: &[u8], failed: &mut Option<MeshTopology>) -> Result<(Mesh, ExodusReport)> {
    if has_hdf5_signature(data) {
        return bad(
            "netCDF-4 (HDF5) files are not read: no HDF5 reader is adopted (ADR 0048 D7); write the file in netCDF classic or 64-bit-offset form",
        );
    }
    let nc = NetCdf::parse(data)?;
    let mut report = ExodusReport {
        form: if nc.version == 2 { "64-bit offset" } else { "classic" },
        ..ExodusReport::default()
    };
    let mut consumed: BTreeSet<String> = BTreeSet::new();
    let num_dim = nc
        .dim("num_dim")
        .ok_or_else(|| Error::Io("exodus: no dimension 'num_dim': not an Exodus II file".into()))?;
    if num_dim != 3 {
        return bad(format!("num_dim {num_dim}: only 3-dimensional models are read"));
    }
    let num_nodes = nc.dim("num_nodes").unwrap_or(0);

    // coordinates: coordx, coordy, coordz (SEACAS large model) or coord (num_dim, num_nodes) (SAND92-2137 A-4)
    let coords: [Vec<f64>; 3] = if nc.var("coordx").is_some() {
        let mut c: [Vec<f64>; 3] = Default::default();
        for (k, n) in ["coordx", "coordy", "coordz"].iter().enumerate() {
            c[k] = nc
                .reals(n)?
                .ok_or_else(|| Error::Io(format!("exodus: variable '{n}' is missing")))?;
            consumed.insert(n.to_string());
        }
        c
    } else if let Some(all) = nc.reals("coord")? {
        consumed.insert("coord".into());
        if all.len() != 3 * num_nodes {
            return bad(format!(
                "variable 'coord' has {} values, {} expected",
                all.len(),
                3 * num_nodes
            ));
        }
        [
            all[..num_nodes].to_vec(),
            all[num_nodes..2 * num_nodes].to_vec(),
            all[2 * num_nodes..].to_vec(),
        ]
    } else {
        return bad("no coordinates (neither 'coordx' nor 'coord')");
    };
    if coords.iter().any(|c| c.len() != num_nodes) {
        return bad(format!("the coordinates do not hold {num_nodes} nodes"));
    }

    // element blocks (SAND92-2137 3.8: elements numbered consecutively across the blocks in file order)
    let nb = nc.dim("num_el_blk").unwrap_or(0);
    let block_ids = ids(&nc, "eb_prop1", nb, &mut consumed)?;
    let block_names = names(
        &nc,
        "eb_names",
        nb,
        &block_ids,
        "block",
        "element blocks",
        &mut consumed,
    )?;
    let mut elements: Vec<Element> = Vec::new();
    let mut groups: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for i in 0..nb {
        let (id, name) = (block_ids[i], &block_names[i]);
        let cname = format!("connect{}", i + 1);
        let Some(v) = nc.var(&cname) else {
            if nc.dim(&format!("num_el_in_blk{}", i + 1)).unwrap_or(0) > 0 {
                return bad(format!("block {id} ('{name}'): variable '{cname}' is missing"));
            }
            report
                .notes
                .push(format!("block {id} ('{name}') has no elements; skipped"));
            continue;
        };
        consumed.insert(cname.clone());
        let shape = nc.shape(v);
        let (ne, npe) = match shape.as_slice() {
            [a, b] => (*a, *b),
            _ => return bad(format!("block {id} ('{name}'): '{cname}' is not two-dimensional")),
        };
        if ne == 0 {
            report
                .notes
                .push(format!("block {id} ('{name}') has no elements; skipped"));
            continue;
        }
        let etype = att_text(v, "elem_type").unwrap_or_default();
        let shape = match element_shape(&etype, npe) {
            Some("tet4") => Shape::Tet,
            Some(_) => Shape::Hex,
            None => {
                return bad(format!(
                    "block {id} ('{name}'): element type '{etype}' with {npe} nodes per element is not read (linear tetrahedra TETRA/TET4 and hexahedra HEX/HEX8 only)"
                ))
            }
        };
        let conn = nc.ints(&cname)?.unwrap_or_default();
        let first = elements.len();
        for (e, row) in conn.chunks(npe).enumerate() {
            let mut nodes = Vec::with_capacity(npe);
            for &n in row {
                if n < 1 || n as usize > num_nodes {
                    return bad(format!(
                        "block {id} ('{name}'): element {} names node {n}, outside 1 to {num_nodes}",
                        e + 1
                    ));
                }
                nodes.push(n as usize - 1);
            }
            elements.push(Element { shape, nodes });
        }
        groups.entry(name.clone()).or_default().extend(first..elements.len());
        report.blocks.push(Entity {
            id,
            name: name.clone(),
            count: ne,
        });
    }
    if elements.is_empty() {
        return bad("no elements in any block");
    }

    // points renumbered in order of first use by the elements, as the Gmsh reader does (ADR 0951 D5)
    let mut remap = vec![usize::MAX; num_nodes];
    let mut points: Vec<Vec3> = Vec::new();
    let mut cells = Vec::with_capacity(elements.len());
    for el in &mut elements {
        for n in &mut el.nodes {
            if remap[*n] == usize::MAX {
                remap[*n] = points.len();
                points.push([coords[0][*n], coords[1][*n], coords[2][*n]]);
            }
            *n = remap[*n];
        }
        let tpl = cell_face_template(el.nodes.len(), el.shape).expect("tet4 or hex8");
        cells.push(tpl.iter().map(|f| f.iter().map(|&i| el.nodes[i]).collect()).collect());
    }
    let unused = num_nodes - points.len();
    if unused > 0 {
        report.notes.push(format!("{unused} nodes used by no element dropped"));
    }

    // side sets (SEACAS Exodus description 4.11 and Table 4.2)
    let nss = nc.dim("num_side_sets").unwrap_or(0);
    let ss_ids = ids(&nc, "ss_prop1", nss, &mut consumed)?;
    let ss_names = names(&nc, "ss_names", nss, &ss_ids, "sideset", "side sets", &mut consumed)?;
    let mut surfaces = Vec::new();
    for k in 0..nss {
        let (id, name) = (ss_ids[k], &ss_names[k]);
        let (en, sn) = (format!("elem_ss{}", k + 1), format!("side_ss{}", k + 1));
        let (Some(elems), Some(sides)) = (nc.ints(&en)?, nc.ints(&sn)?) else {
            report
                .notes
                .push(format!("side set {id} ('{name}') has no sides; skipped"));
            continue;
        };
        consumed.insert(en);
        consumed.insert(sn);
        if elems.len() != sides.len() {
            return bad(format!(
                "side set {id} ('{name}'): {} elements but {} sides",
                elems.len(),
                sides.len()
            ));
        }
        if elems.is_empty() {
            report
                .notes
                .push(format!("side set {id} ('{name}') has no sides; skipped"));
            continue;
        }
        let mut faces = Vec::with_capacity(elems.len());
        for (j, (&e, &s)) in elems.iter().zip(&sides).enumerate() {
            if e < 1 || e as usize > elements.len() {
                return bad(format!(
                    "side set {id} ('{name}'): entry {} names element {e}, outside 1 to {}",
                    j + 1,
                    elements.len()
                ));
            }
            let el = &elements[e as usize - 1];
            let local: &[usize] = match (el.shape, s) {
                (Shape::Tet, 1..=4) => &TET_SIDES[s as usize - 1],
                (Shape::Hex, 1..=6) => &HEX_SIDES[s as usize - 1],
                _ => {
                    return bad(format!(
                        "side set {id} ('{name}'): entry {} names side {s} of element {e}, which has no such side",
                        j + 1
                    ))
                }
            };
            faces.push(local.iter().map(|&l| el.nodes[l - 1]).collect::<Vec<usize>>());
        }
        surfaces.push(SurfaceGroup {
            name: name.clone(),
            faces,
            kind: None,
        });
        report.side_sets.push(Entity {
            id,
            name: name.clone(),
            count: elems.len(),
        });
    }

    // node sets (SEACAS Exodus description 4.9)
    let nns = nc.dim("num_node_sets").unwrap_or(0);
    let ns_ids = ids(&nc, "ns_prop1", nns, &mut consumed)?;
    let ns_names = names(&nc, "ns_names", nns, &ns_ids, "nodeset", "node sets", &mut consumed)?;
    let mut node_sets = Vec::new();
    for j in 0..nns {
        let (id, name) = (ns_ids[j], &ns_names[j]);
        let vn = format!("node_ns{}", j + 1);
        let members = nc.ints(&vn)?.unwrap_or_default();
        consumed.insert(vn);
        let mut kept = Vec::with_capacity(members.len());
        let mut dropped = 0usize;
        for (k, &n) in members.iter().enumerate() {
            if n < 1 || n as usize > num_nodes {
                return bad(format!(
                    "node set {id} ('{name}'): entry {} names node {n}, outside 1 to {num_nodes}",
                    k + 1
                ));
            }
            match remap[n as usize - 1] {
                usize::MAX => dropped += 1,
                p => kept.push(p),
            }
        }
        if dropped > 0 {
            report.notes.push(format!(
                "node set {id} ('{name}'): {dropped} nodes used by no element dropped"
            ));
        }
        if kept.is_empty() {
            report
                .notes
                .push(format!("node set {id} ('{name}') has no nodes; skipped"));
            continue;
        }
        report.node_sets.push(Entity {
            id,
            name: name.clone(),
            count: members.len(),
        });
        node_sets.push((name.clone(), kept));
    }

    let mut mesh = build_mesh_keeping(points, cells, surfaces, groups.into_iter().collect(), failed)?;
    report.notes.extend(mesh.lost_faces().iter().map(|l| l.say(None)));
    for (name, ids) in node_sets {
        mesh.add_node_set(&name, ids)?;
    }
    // ADR 1339 D1: edge and face blocks are not read; their elements are counted
    for (kind, short) in [("edge_block", "ed"), ("face_block", "fa")] {
        let n: usize = (1..=nc.dim(&format!("num_{short}_blk")).unwrap_or(0))
            .map(|i| nc.dim(&format!("num_{short}_in_blk{i}")).unwrap_or(0))
            .sum();
        if n > 0 {
            report.dropped.push((kind.to_string(), n));
        }
    }
    let not_read: Vec<&str> = nc
        .vars
        .iter()
        .map(|v| v.name.as_str())
        .filter(|n| !consumed.contains(*n))
        .collect();
    if !not_read.is_empty() {
        report
            .notes
            .push(format!("variables not read: {}", not_read.join(", ")));
    }
    Ok((mesh, report))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// ADR 0951 U1: each side of Table 4.2 (TETRA 4, HEX 6) is, as a node set, one face of `cell_face_template`, one to
    /// one.
    #[test]
    fn side_table_is_the_cell_faces() {
        let key = |v: Vec<usize>| -> Vec<usize> {
            let mut v = v;
            v.sort_unstable();
            v
        };
        let mut matched = 0;
        for (shape, n, sides) in [
            (Shape::Tet, 4, TET_SIDES.iter().map(|s| s.to_vec()).collect::<Vec<_>>()),
            (Shape::Hex, 8, HEX_SIDES.iter().map(|s| s.to_vec()).collect::<Vec<_>>()),
        ] {
            let faces: Vec<Vec<usize>> = cell_face_template(n, shape)
                .unwrap()
                .iter()
                .map(|f| key(f.to_vec()))
                .collect();
            let mut used = BTreeSet::new();
            for s in sides {
                let k = key(s.iter().map(|&l| l - 1).collect());
                let hits: Vec<usize> = (0..faces.len()).filter(|&i| faces[i] == k).collect();
                if hits.len() == 1 && used.insert(hits[0]) {
                    matched += 1;
                }
            }
            assert_eq!(used.len(), faces.len());
        }
        println!("U1: {matched} of 10 sides of Table 4.2 are faces of cell_face_template, one to one");
        assert_eq!(matched, 10);
    }
}
