//! Gmsh `.msh` reader: format 2.x and 4.1, ASCII and binary.
//!
//! Supported elements: linear and higher-order tetrahedra, hexahedra, prisms
//! and pyramids (only corner nodes are used) as cells; triangles/quads as
//! boundary (or interior) surfaces. Physical group names become patch / zone
//! names. Format 4.0 is rejected with a clear error.
//!
//! A `$Periodic` section (F-1025, ADR 0936) is read by the layout of the Gmsh reference manual, chapter 10 (section 10.1
//! for format 4.1, section 10.3.1 for format 2): each surface link whose node map covers two named patches becomes a
//! translational or rotational periodic pair; a link that cannot be mapped is listed in [`GmshReport::notes`] and left
//! unpaired. A file without the section reads exactly as before.
//!
//! With [`GmshOptions::periodic_without_node_map`] (F-1060, ADR 1009, opt-in), a surface link group whose node map is
//! empty is paired by matching the two patches' points through the link's affine matrix; the default options read every
//! file as before.

use crate::common::{build_mesh_keeping, cell_face_template, Shape, SurfaceGroup};
use rcfd_core::vec3::{self, Vec3};
use rcfd_core::{Error, Result};
use rcfd_mesh::mesh::MeshTopology;
use rcfd_mesh::{Mesh, PeriodicRotation};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::Path;

fn bad<T>(msg: impl Into<String>) -> Result<T> {
    Err(Error::Io(format!("gmsh: {}", msg.into())))
}

struct Reader<'a> {
    data: &'a [u8],
    pos: usize,
    binary: bool,
    big_endian: bool,
}

impl Reader<'_> {
    fn token(&mut self) -> Result<String> {
        while self.pos < self.data.len() && self.data[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
        let s = self.pos;
        while self.pos < self.data.len() && !self.data[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
        if s == self.pos {
            return bad("unexpected end of file");
        }
        Ok(String::from_utf8_lossy(&self.data[s..self.pos]).into_owned())
    }
    fn line_rest(&mut self) -> String {
        while self.pos < self.data.len() && (self.data[self.pos] == b' ' || self.data[self.pos] == b'\t') {
            self.pos += 1;
        }
        let s = self.pos;
        while self.pos < self.data.len() && self.data[self.pos] != b'\n' {
            self.pos += 1;
        }
        String::from_utf8_lossy(&self.data[s..self.pos])
            .trim_end_matches('\r')
            .to_string()
    }
    fn skip_newline(&mut self) {
        if self.data.get(self.pos) == Some(&b'\r') {
            self.pos += 1;
        }
        if self.data.get(self.pos) == Some(&b'\n') {
            self.pos += 1;
        }
    }
    fn bytes<const N: usize>(&mut self) -> Result<[u8; N]> {
        if self.pos + N > self.data.len() {
            return bad("unexpected end of binary data");
        }
        let mut b = [0u8; N];
        b.copy_from_slice(&self.data[self.pos..self.pos + N]);
        self.pos += N;
        if self.big_endian {
            b.reverse();
        }
        Ok(b)
    }
    /// 32-bit integer (ASCII token or binary).
    fn int(&mut self) -> Result<i64> {
        if self.binary {
            Ok(i64::from(i32::from_le_bytes(self.bytes::<4>()?)))
        } else {
            let t = self.token()?;
            t.parse().or_else(|_| bad(format!("expected integer, got '{t}'")))
        }
    }
    /// size_t (64-bit in binary v4).
    fn size(&mut self) -> Result<usize> {
        if self.binary {
            Ok(u64::from_le_bytes(self.bytes::<8>()?) as usize)
        } else {
            let t = self.token()?;
            t.parse()
                .or_else(|_| bad(format!("expected unsigned integer, got '{t}'")))
        }
    }
    fn float(&mut self) -> Result<f64> {
        if self.binary {
            Ok(f64::from_le_bytes(self.bytes::<8>()?))
        } else {
            let t = self.token()?;
            t.parse().or_else(|_| bad(format!("expected number, got '{t}'")))
        }
    }
    fn expect_end(&mut self, name: &str) -> Result<()> {
        // tolerate stray bytes before the end marker (binary padding)
        let marker = format!("$End{name}");
        let hay = &self.data[self.pos..];
        match hay.windows(marker.len()).position(|w| w == marker.as_bytes()) {
            Some(i) => {
                self.pos += i + marker.len();
                Ok(())
            }
            None => bad(format!("missing {marker}")),
        }
    }
    fn skip_section(&mut self, name: &str) -> Result<()> {
        self.expect_end(name)
    }
}

fn nodes_per_type(t: i64) -> Option<usize> {
    Some(match t {
        1 => 2,
        2 => 3,
        3 => 4,
        4 => 4,
        5 => 8,
        6 => 6,
        7 => 5,
        8 => 3,
        9 => 6,
        10 => 9,
        11 => 10,
        12 => 27,
        13 => 18,
        14 => 14,
        15 => 1,
        16 => 8,
        17 => 20,
        18 => 15,
        19 => 13,
        _ => return None,
    })
}

/// Classify an element type: (dimension, corner-node shape or surface corner count).
pub(crate) enum Class {
    Cell(Shape, usize),
    Surface(usize),
    Ignore,
}

pub(crate) fn classify(t: i64) -> Class {
    match t {
        4 | 11 => Class::Cell(Shape::Tet, 4),
        5 | 12 | 17 => Class::Cell(Shape::Hex, 8),
        6 | 13 | 18 => Class::Cell(Shape::Prism, 6),
        7 | 14 | 19 => Class::Cell(Shape::Pyramid, 5),
        2 | 9 => Class::Surface(3),
        3 | 10 | 16 => Class::Surface(4),
        _ => Class::Ignore,
    }
}

#[derive(Clone)]
pub(crate) struct Elem {
    pub(crate) etype: i64,
    pub(crate) nodes: Vec<usize>,
    pub(crate) phys: Vec<i64>,
    pub(crate) entity: i64,
}

/// One link of a `$Periodic` section: the mesh of entity (`dim`, `tag`) is the periodic copy of entity (`dim`, `master`)
/// by the affine map `affine` (16 values, a 4x4 matrix by row, master point to slave point); `nodes` holds (slave node
/// tag, master node tag) pairs.
#[derive(Clone)]
struct Link {
    dim: i64,
    tag: i64,
    master: i64,
    affine: Vec<f64>,
    nodes: Vec<(usize, usize)>,
}

#[derive(Default, Clone)]
pub(crate) struct Raw {
    pub(crate) names: HashMap<(i64, i64), String>,
    pub(crate) nodes: Vec<(usize, Vec3)>,
    pub(crate) elems: Vec<Elem>,
    /// (dim, entity tag) -> physical tags (v4)
    entity_phys: HashMap<(i64, i64), Vec<i64>>,
    /// The links of a `$Periodic` section, when the file has one that was read.
    periodic: Option<Vec<Link>>,
    /// Why a `$Periodic` section could not be read.
    periodic_error: Option<String>,
}

/// The transform of a periodic pair made from a `$Periodic` section.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum PeriodicTransform {
    /// The slave patch is the master translated by this offset.
    Translation(Vec3),
    /// The slave patch is the master rotated by this rotation.
    Rotation(PeriodicRotation),
}

/// A periodic pair made from a `$Periodic` section.
#[derive(Debug, Clone, PartialEq)]
pub struct PeriodicPairMade {
    /// The patch that is the periodic copy.
    pub slave: String,
    /// The master patch.
    pub master: String,
    /// Master to slave.
    pub transform: PeriodicTransform,
    /// The faces matched through the node map, as (master face, slave face).
    pub faces: Vec<(usize, usize)>,
}

/// What the reader reports beside the mesh (F-1025, ADR 0936): notes (empty for a file without `$Periodic`) and the
/// periodic pairs made.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GmshReport {
    /// Non-fatal notes: the pairs made, and every periodic link left unpaired with its reason.
    pub notes: Vec<String>,
    /// The periodic pairs made.
    pub periodic: Vec<PeriodicPairMade>,
}

/// Options of the reader (F-1060, ADR 1009 D2). The default reads every file exactly as [`read_bytes_with_report`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct GmshOptions {
    /// Pair a periodic surface link whose node map is empty by matching the two patches' points through the link's
    /// affine matrix (ADR 1009 D3); off by default, when such a link is noted and left unpaired.
    pub periodic_without_node_map: bool,
}

/// Read a `.msh` file.
pub fn read_file(path: impl AsRef<Path>) -> Result<Mesh> {
    read_file_with_report(path).map(|(m, _)| m)
}

/// Parse a `.msh` file held in memory.
pub fn read_bytes(data: &[u8]) -> Result<Mesh> {
    read_bytes_with_report(data).map(|(m, _)| m)
}

/// Read a `.msh` file, with the reader's report.
pub fn read_file_with_report(path: impl AsRef<Path>) -> Result<(Mesh, GmshReport)> {
    read_file_keeping(path, &mut None)
}

/// [`read_file_with_report`], keeping a mesh that `Mesh::validate` refuses in `failed` (`Mesh::from_topology_keeping`; ADR 1298 D4).
pub fn read_file_keeping(path: impl AsRef<Path>, failed: &mut Option<MeshTopology>) -> Result<(Mesh, GmshReport)> {
    let data = std::fs::read(path)?;
    assemble_with(parse(&data)?, &GmshOptions::default(), failed).map(|(m, r, _)| (m, r))
}

/// Parse a `.msh` file held in memory, with the reader's report.
pub fn read_bytes_with_report(data: &[u8]) -> Result<(Mesh, GmshReport)> {
    assemble(parse(data)?)
}

/// Read a `.msh` file with the given options, with the reader's report (ADR 1009 D2).
pub fn read_file_with_options(path: impl AsRef<Path>, options: &GmshOptions) -> Result<(Mesh, GmshReport)> {
    let data = std::fs::read(path)?;
    read_bytes_with_options(&data, options)
}

/// Parse a `.msh` file held in memory with the given options, with the reader's report (ADR 1009 D2).
pub fn read_bytes_with_options(data: &[u8], options: &GmshOptions) -> Result<(Mesh, GmshReport)> {
    assemble_with(parse(data)?, options, &mut None).map(|(m, r, _)| (m, r))
}

/// The parsed sections of a `.msh` file, before the mesh is assembled (ADR 0991 D2: shared with [`crate::gmsh_solid`]).
pub(crate) fn parse(data: &[u8]) -> Result<Raw> {
    let mut r = Reader {
        data,
        pos: 0,
        binary: false,
        big_endian: false,
    };
    let mut raw = Raw::default();
    let mut version = 0.0;
    while let Ok(tok) = r.token() {
        match tok.as_str() {
            "$MeshFormat" => {
                let v = r.token()?;
                version = v.parse::<f64>().or_else(|_| bad(format!("bad version '{v}'")))?;
                let ft: i64 = r.token()?.parse().or_else(|_| bad("bad file-type"))?;
                let _size = r.token()?;
                r.binary = ft == 1;
                if r.binary {
                    r.skip_newline();
                    if r.pos + 4 > data.len() {
                        return bad("truncated binary header");
                    }
                    let one = [data[r.pos], data[r.pos + 1], data[r.pos + 2], data[r.pos + 3]];
                    r.pos += 4;
                    r.big_endian = match (i32::from_le_bytes(one), i32::from_be_bytes(one)) {
                        (1, _) => false,
                        (_, 1) => true,
                        _ => return bad("bad binary endianness marker"),
                    };
                }
                r.expect_end("MeshFormat")?;
                if !(2.0..3.0).contains(&version) && !(4.05..4.5).contains(&version) {
                    return bad(format!("unsupported format version {v} (supported: 2.x, 4.1)"));
                }
            }
            "$PhysicalNames" => {
                let n: usize = r.token()?.parse().or_else(|_| bad("bad PhysicalNames count"))?;
                for _ in 0..n {
                    let dim: i64 = r.token()?.parse().or_else(|_| bad("bad physical dim"))?;
                    let tag: i64 = r.token()?.parse().or_else(|_| bad("bad physical tag"))?;
                    let name = r.line_rest();
                    raw.names.insert((dim, tag), name.trim().trim_matches('"').to_string());
                }
                r.expect_end("PhysicalNames")?;
            }
            "$Entities" if version >= 4.0 => {
                read_entities(&mut r, &mut raw)?;
                r.expect_end("Entities")?;
            }
            "$Nodes" => {
                if version >= 4.0 {
                    read_nodes_v4(&mut r, &mut raw)?;
                } else {
                    read_nodes_v2(&mut r, &mut raw)?;
                }
                r.expect_end("Nodes")?;
            }
            "$Elements" => {
                if version >= 4.0 {
                    read_elements_v4(&mut r, &mut raw)?;
                } else {
                    read_elements_v2(&mut r, &mut raw)?;
                }
                r.expect_end("Elements")?;
            }
            "$Periodic" => {
                let start = r.pos;
                match read_periodic(&mut r, version) {
                    Ok(links) => {
                        raw.periodic = Some(links);
                        r.expect_end("Periodic")?;
                    }
                    Err(e) => {
                        r.pos = start;
                        raw.periodic_error = Some(e.to_string());
                        r.skip_section("Periodic")?;
                    }
                }
            }
            t if t.starts_with("$End") => {}
            t if t.starts_with('$') => r.skip_section(&t[1..])?,
            other => return bad(format!("unexpected token '{other}'")),
        }
    }
    if version == 0.0 {
        return bad("missing $MeshFormat");
    }
    Ok(raw)
}

fn read_entities(r: &mut Reader, raw: &mut Raw) -> Result<()> {
    if r.binary {
        r.skip_newline();
    }
    let counts = [r.size()?, r.size()?, r.size()?, r.size()?];
    for (dim, &n) in counts.iter().enumerate() {
        for _ in 0..n {
            let tag = r.int()?;
            if dim == 0 {
                for _ in 0..3 {
                    r.float()?;
                }
            } else {
                for _ in 0..6 {
                    r.float()?;
                }
            }
            let np = r.size()?;
            let mut phys = Vec::new();
            for _ in 0..np {
                phys.push(r.int()?);
            }
            if dim > 0 {
                let nb = r.size()?;
                for _ in 0..nb {
                    r.int()?;
                }
            }
            raw.entity_phys.insert((dim as i64, tag), phys);
        }
    }
    Ok(())
}

/// A `$Periodic` section. Format 4.x: the typed layout of the manual's section 10.1 (binary by the declared types). Format
/// 2.x: ASCII tokens, also in a binary file (Gmsh writes the section as text there; ADR 0936), with an optional `Affine`
/// line.
fn read_periodic(r: &mut Reader, version: f64) -> Result<Vec<Link>> {
    let mut links = Vec::new();
    if version >= 4.0 {
        if r.binary {
            r.skip_newline();
        }
        let n = r.size()?;
        for _ in 0..n {
            let (dim, tag, master) = (r.int()?, r.int()?, r.int()?);
            let na = r.size()?;
            let mut affine = Vec::new();
            for _ in 0..na {
                affine.push(r.float()?);
            }
            let nn = r.size()?;
            let mut nodes = Vec::new();
            for _ in 0..nn {
                nodes.push((r.size()?, r.size()?));
            }
            links.push(Link {
                dim,
                tag,
                master,
                affine,
                nodes,
            });
        }
    } else {
        let binary = r.binary;
        r.binary = false;
        let out = read_periodic_v2(r, &mut links);
        r.binary = binary;
        out?;
    }
    Ok(links)
}

fn read_periodic_v2(r: &mut Reader, links: &mut Vec<Link>) -> Result<()> {
    let n = r.size()?;
    for _ in 0..n {
        let (dim, tag, master) = (r.int()?, r.int()?, r.int()?);
        let mut affine = Vec::new();
        let mut t = r.token()?;
        if t == "Affine" {
            for v in r.line_rest().split_ascii_whitespace() {
                affine.push(v.parse().or_else(|_| bad(format!("bad affine value '{v}'")))?);
            }
            t = r.token()?;
        }
        let nn: usize = t.parse().or_else(|_| bad(format!("expected node count, got '{t}'")))?;
        let mut nodes = Vec::new();
        for _ in 0..nn {
            nodes.push((r.size()?, r.size()?));
        }
        links.push(Link {
            dim,
            tag,
            master,
            affine,
            nodes,
        });
    }
    Ok(())
}

fn read_nodes_v2(r: &mut Reader, raw: &mut Raw) -> Result<()> {
    let n: usize = r.token()?.parse().or_else(|_| bad("bad node count"))?;
    if r.binary {
        r.skip_newline();
    }
    raw.nodes.reserve(n);
    for _ in 0..n {
        let id = r.int()?;
        let p = [r.float()?, r.float()?, r.float()?];
        raw.nodes.push((id as usize, p));
    }
    Ok(())
}

fn read_nodes_v4(r: &mut Reader, raw: &mut Raw) -> Result<()> {
    if r.binary {
        r.skip_newline();
    }
    let blocks = r.size()?;
    let total = r.size()?;
    r.size()?;
    r.size()?;
    raw.nodes.reserve(total);
    for _ in 0..blocks {
        let dim = r.int()?;
        let _tag = r.int()?;
        let parametric = r.int()?;
        let n = r.size()?;
        let mut tags = Vec::with_capacity(n);
        for _ in 0..n {
            tags.push(r.size()?);
        }
        for t in tags {
            let p = [r.float()?, r.float()?, r.float()?];
            if parametric != 0 {
                for _ in 0..dim.max(0) {
                    r.float()?;
                }
            }
            raw.nodes.push((t, p));
        }
    }
    Ok(())
}

fn read_elements_v2(r: &mut Reader, raw: &mut Raw) -> Result<()> {
    let n: usize = r.token()?.parse().or_else(|_| bad("bad element count"))?;
    if r.binary {
        r.skip_newline();
        let mut done = 0;
        while done < n {
            let etype = r.int()?;
            let num = r.int()? as usize;
            let ntags = r.int()? as usize;
            let nn = nodes_per_type(etype).ok_or_else(|| Error::Io(format!("gmsh: unknown element type {etype}")))?;
            for _ in 0..num {
                let _id = r.int()?;
                let mut tags = Vec::new();
                for _ in 0..ntags {
                    tags.push(r.int()?);
                }
                let mut nodes = Vec::new();
                for _ in 0..nn {
                    nodes.push(r.int()? as usize);
                }
                raw.elems.push(Elem {
                    etype,
                    nodes,
                    phys: vec![tags.first().copied().unwrap_or(0)],
                    entity: tags.get(1).copied().unwrap_or(0),
                });
            }
            done += num;
        }
    } else {
        for _ in 0..n {
            let _id = r.int()?;
            let etype = r.int()?;
            let ntags = r.int()? as usize;
            let nn = nodes_per_type(etype).ok_or_else(|| Error::Io(format!("gmsh: unknown element type {etype}")))?;
            let mut tags = Vec::new();
            for _ in 0..ntags {
                tags.push(r.int()?);
            }
            let mut nodes = Vec::new();
            for _ in 0..nn {
                nodes.push(r.int()? as usize);
            }
            raw.elems.push(Elem {
                etype,
                nodes,
                phys: vec![tags.first().copied().unwrap_or(0)],
                entity: tags.get(1).copied().unwrap_or(0),
            });
        }
    }
    Ok(())
}

fn read_elements_v4(r: &mut Reader, raw: &mut Raw) -> Result<()> {
    if r.binary {
        r.skip_newline();
    }
    let blocks = r.size()?;
    r.size()?;
    r.size()?;
    r.size()?;
    for _ in 0..blocks {
        let dim = r.int()?;
        let entity = r.int()?;
        let etype = r.int()?;
        let n = r.size()?;
        let nn = nodes_per_type(etype).ok_or_else(|| Error::Io(format!("gmsh: unknown element type {etype}")))?;
        let phys = raw.entity_phys.get(&(dim, entity)).cloned().unwrap_or_default();
        for _ in 0..n {
            let _tag = r.size()?;
            let mut nodes = Vec::with_capacity(nn);
            for _ in 0..nn {
                nodes.push(r.size()?);
            }
            raw.elems.push(Elem {
                etype,
                nodes,
                phys: phys.clone(),
                entity,
            });
        }
    }
    Ok(())
}

pub(crate) fn group_names(raw: &Raw, e: &Elem, dim: i64) -> Vec<String> {
    let named: Vec<String> = e
        .phys
        .iter()
        .filter(|&&p| p != 0)
        .map(|&p| {
            raw.names
                .get(&(dim, p))
                .cloned()
                .unwrap_or_else(|| format!("physical_{dim}_{p}"))
        })
        .collect();
    if named.is_empty() {
        vec![format!("entity_{dim}_{}", e.entity)]
    } else {
        named
    }
}

fn assemble(raw: Raw) -> Result<(Mesh, GmshReport)> {
    assemble_tagged(raw).map(|(m, r, _)| (m, r))
}

/// [`assemble`], also giving the node tag of each point of the mesh (ADR 0991 D2).
pub(crate) fn assemble_tagged(raw: Raw) -> Result<(Mesh, GmshReport, Vec<usize>)> {
    assemble_with(raw, &GmshOptions::default(), &mut None)
}

/// [`assemble_tagged`] with the reader's options.
fn assemble_with(
    raw: Raw,
    options: &GmshOptions,
    failed: &mut Option<MeshTopology>,
) -> Result<(Mesh, GmshReport, Vec<usize>)> {
    let index: HashMap<usize, usize> = raw.nodes.iter().enumerate().map(|(i, (t, _))| (*t, i)).collect();
    if index.len() != raw.nodes.len() {
        return bad("duplicate node tags");
    }
    let mut remap: HashMap<usize, usize> = HashMap::new();
    let mut points: Vec<Vec3> = Vec::new();
    // the node tag of each mesh point, for the periodic node maps
    let mut point_tag: Vec<usize> = Vec::new();
    let mut map_node = |tag: usize| -> Result<usize> {
        let i = *index
            .get(&tag)
            .ok_or_else(|| Error::Io(format!("gmsh: element references unknown node {tag}")))?;
        Ok(*remap.entry(i).or_insert_with(|| {
            points.push(raw.nodes[i].1);
            point_tag.push(tag);
            points.len() - 1
        }))
    };
    let mut cells = Vec::new();
    let mut cell_groups: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for e in &raw.elems {
        if let Class::Cell(shape, nc) = classify(e.etype) {
            let ids: Vec<usize> = e.nodes[..nc].iter().map(|&t| map_node(t)).collect::<Result<_>>()?;
            let tpl = cell_face_template(nc, shape).expect("template exists for shape");
            let faces: Vec<Vec<usize>> = tpl.iter().map(|f| f.iter().map(|&i| ids[i]).collect()).collect();
            for name in group_names(&raw, e, 3) {
                cell_groups.entry(name).or_default().push(cells.len());
            }
            cells.push(faces);
        }
    }
    if cells.is_empty() {
        return bad("no 3D cells found (2D meshes are not supported)");
    }
    let mut surf: BTreeMap<String, Vec<Vec<usize>>> = BTreeMap::new();
    let mut order: Vec<String> = Vec::new();
    for e in &raw.elems {
        if let Class::Surface(nc) = classify(e.etype) {
            // surfaces touching nodes unused by any cell are irrelevant
            let ids: Result<Vec<usize>> = e.nodes[..nc].iter().map(|&t| map_node(t)).collect();
            let ids = ids?;
            for name in group_names(&raw, e, 2) {
                if !surf.contains_key(&name) {
                    order.push(name.clone());
                }
                surf.entry(name).or_default().push(ids.clone());
            }
        }
    }
    drop(map_node);
    let surfaces: Vec<SurfaceGroup> = order
        .into_iter()
        .map(|n| SurfaceGroup {
            faces: surf.remove(&n).unwrap_or_default(),
            name: n,
            kind: None,
        })
        .collect();
    // a single cell group named after the default entity is not a meaningful zone
    let cell_groups: Vec<(String, Vec<usize>)> =
        if cell_groups.len() == 1 && cell_groups.keys().next().is_some_and(|k| k.starts_with("entity_")) {
            vec![]
        } else {
            cell_groups.into_iter().collect()
        };
    let mut mesh = build_mesh_keeping(points, cells, surfaces, cell_groups, failed)?;
    let mut report = GmshReport::default();
    if let Some(e) = &raw.periodic_error {
        report
            .notes
            .push(format!("$Periodic section not read: {e}; no periodic pairs made"));
    }
    if let Some(links) = &raw.periodic {
        make_pairs(&mut mesh, &raw, links, &index, &point_tag, options, &mut report);
    }
    Ok((mesh, report, point_tag))
}

/// Names of surfaces with their faces, each as the points of its corners.
pub type SurfaceGroups = Vec<(String, Vec<Vec<usize>>)>;

/// [`read_file`], and the surface groups that share faces with another group of the file (format 4.1). A face of the mesh
/// is in one patch, that of its first group, so the other names of the face are not in the mesh (ADR 1826 amendment 2).
pub fn read_file_with_groups(path: impl AsRef<Path>) -> Result<(Mesh, SurfaceGroups)> {
    let raw = parse(&std::fs::read(path)?)?;
    let several = groups_that_share(&raw);
    let (mesh, _, point_tag) = assemble_tagged(raw)?;
    Ok((mesh, by_points(several, &point_tag)))
}

/// The groups of the surface elements that are in more than one, their faces as node tags.
pub(crate) fn groups_that_share(raw: &Raw) -> SurfaceGroups {
    let of = |e: &Elem| match classify(e.etype) {
        Class::Surface(n) => Some(n),
        _ => None,
    };
    let several = |e: &&Elem| of(e).is_some() && e.phys.iter().filter(|p| **p != 0).count() > 1;
    let names: BTreeSet<String> = raw
        .elems
        .iter()
        .filter(several)
        .flat_map(|e| group_names(raw, e, 2))
        .collect();
    if names.is_empty() {
        return Vec::new();
    }
    let mut out: BTreeMap<String, Vec<Vec<usize>>> = BTreeMap::new();
    for e in &raw.elems {
        let Some(corners) = of(e) else { continue };
        for n in group_names(raw, e, 2).into_iter().filter(|n| names.contains(n)) {
            out.entry(n).or_default().push(e.nodes[..corners].to_vec());
        }
    }
    out.into_iter().collect()
}

/// `groups` with the points of the mesh in place of the node tags.
pub(crate) fn by_points(mut groups: SurfaceGroups, point_tag: &[usize]) -> SurfaceGroups {
    if !groups.is_empty() {
        let point: HashMap<usize, usize> = point_tag.iter().enumerate().map(|(i, t)| (*t, i)).collect();
        for n in groups.iter_mut().flat_map(|g| &mut g.1).flatten() {
            *n = point[n];
        }
    }
    groups
}

/// Tolerance of the transform tests and of the node-map check, relative (ADR 0936 D4: the tolerance table's row "Same
/// discrete problem by two routes").
const EPS: f64 = 1e-8;

/// Recover a translation or a rotation from a 4x4 affine matrix by row (master point to slave point), ADR 0936 D4.
/// `l_ref` is the length scale of the mesh. The error says why the matrix is neither.
pub(crate) fn recover_transform(a: &[f64], l_ref: f64) -> std::result::Result<PeriodicTransform, String> {
    if a.len() != 16 {
        return Err(format!(
            "no affine transform (the link gives {} values, 16 needed)",
            a.len()
        ));
    }
    if a[12].abs().max(a[13].abs()).max(a[14].abs()).max((a[15] - 1.0).abs()) > EPS {
        return Err("the affine transform's last row is not [0, 0, 0, 1]".into());
    }
    let l = [[a[0], a[1], a[2]], [a[4], a[5], a[6]], [a[8], a[9], a[10]]];
    let t = [a[3], a[7], a[11]];
    let mut dev_i: f64 = 0.0;
    let mut dev_orth: f64 = 0.0;
    for i in 0..3 {
        for j in 0..3 {
            let id = if i == j { 1.0 } else { 0.0 };
            dev_i = dev_i.max((l[i][j] - id).abs());
            let ltl = (0..3).map(|k| l[k][i] * l[k][j]).sum::<f64>();
            dev_orth = dev_orth.max((ltl - id).abs());
        }
    }
    if dev_i <= EPS {
        return Ok(PeriodicTransform::Translation(t));
    }
    let det = l[0][0] * (l[1][1] * l[2][2] - l[1][2] * l[2][1]) - l[0][1] * (l[1][0] * l[2][2] - l[1][2] * l[2][0])
        + l[0][2] * (l[1][0] * l[2][1] - l[1][1] * l[2][0]);
    let neither = || "the affine transform is neither a translation nor a rotation".to_string();
    if dev_orth > EPS || det <= 0.0 {
        return Err(neither());
    }
    // Rodrigues: L = c I + s [a]x + (1 - c) a a^T
    let sa = [
        (l[2][1] - l[1][2]) / 2.0,
        (l[0][2] - l[2][0]) / 2.0,
        (l[1][0] - l[0][1]) / 2.0,
    ];
    let c = (l[0][0] + l[1][1] + l[2][2] - 1.0) / 2.0;
    let s = vec3::norm(sa);
    let (axis, angle) = if s <= 1e-6 && c < 0.0 {
        // angle near pi: (L + I) / 2 = a a^T; its column of largest diagonal
        let j = (0..3).max_by(|&p, &q| l[p][p].total_cmp(&l[q][q])).unwrap_or(0);
        let col = [0, 1, 2].map(|i| (l[i][j] + if i == j { 1.0 } else { 0.0 }) / 2.0);
        (vec3::unit(col), std::f64::consts::PI)
    } else if s > 0.0 {
        (vec3::scale(sa, 1.0 / s), s.atan2(c))
    } else {
        return Err(neither());
    };
    let along = vec3::dot(t, axis);
    if along.abs() > EPS * l_ref {
        return Err(format!("{} (a screw motion: {along:.3e} along the axis)", neither()));
    }
    // o = (t + cot(angle/2) (a x t)) / 2, the point of the axis nearest the coordinate origin
    let tp = vec3::sub(t, vec3::scale(axis, along));
    let cot = (angle / 2.0).cos() / (angle / 2.0).sin();
    let origin = vec3::scale(vec3::add(tp, vec3::scale(vec3::cross(axis, tp), cot)), 0.5);
    Ok(PeriodicTransform::Rotation(PeriodicRotation { origin, axis, angle }))
}

fn apply_transform(t: &PeriodicTransform, p: Vec3) -> Vec3 {
    match t {
        PeriodicTransform::Translation(d) => vec3::add(p, *d),
        PeriodicTransform::Rotation(r) => r.apply_point(p),
    }
}

fn apply_affine(a: &[f64], p: Vec3) -> Vec3 {
    [0, 1, 2].map(|i| a[4 * i] * p[0] + a[4 * i + 1] * p[1] + a[4 * i + 2] * p[2] + a[4 * i + 3])
}

/// The patch name of surface entity `tag` (ADR 0936 D2), or why it has none.
fn entity_patch(raw: &Raw, mesh: &Mesh, tag: i64) -> std::result::Result<String, String> {
    let mut phys: BTreeSet<i64> = BTreeSet::new();
    let mut any = false;
    for e in &raw.elems {
        if e.entity == tag && matches!(classify(e.etype), Class::Surface(_)) {
            any = true;
            phys.extend(e.phys.iter().copied().filter(|&p| p != 0));
        }
    }
    if !any {
        return Err(format!("entity 2 {tag} has no surface element in the file"));
    }
    let names: Vec<String> = phys
        .iter()
        .map(|&p| {
            raw.names
                .get(&(2, p))
                .cloned()
                .unwrap_or_else(|| format!("physical_2_{p}"))
        })
        .collect();
    match names.len() {
        0 => Err(format!("entity 2 {tag} has no physical group (an unnamed entity)")),
        1 if mesh.patch(&names[0]).is_some() => Ok(names[0].clone()),
        1 => Err(format!("entity 2 {tag} ('{}') is not a boundary patch", names[0])),
        _ => Err(format!(
            "entity 2 {tag} is in more than one physical group ({})",
            names.join(", ")
        )),
    }
}

/// What the pairing reads beside the links.
struct PairInput<'a> {
    raw: &'a Raw,
    index: &'a HashMap<usize, usize>,
    point_tag: &'a [usize],
    tag_to_point: HashMap<usize, usize>,
    l_ref: f64,
}

/// Make the periodic pairs of the surface links (ADR 0936 D2 to D7).
fn make_pairs(
    mesh: &mut Mesh,
    raw: &Raw,
    links: &[Link],
    index: &HashMap<usize, usize>,
    point_tag: &[usize],
    options: &GmshOptions,
    report: &mut GmshReport,
) {
    let other = links.iter().filter(|l| l.dim != 2).count();
    if other > 0 {
        report.notes.push(format!(
            "{other} periodic links of dimension 0, 1 or 3 not used: pairs are made from surface links"
        ));
    }
    let l_ref = {
        let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
        for p in mesh.points() {
            for d in 0..3 {
                lo[d] = lo[d].min(p[d]);
                hi[d] = hi[d].max(p[d]);
            }
        }
        vec3::norm(vec3::sub(hi, lo))
    };
    let input = PairInput {
        raw,
        index,
        point_tag,
        tag_to_point: point_tag.iter().enumerate().map(|(i, &t)| (t, i)).collect(),
        l_ref,
    };
    // (slave, master) -> links
    let mut groups: BTreeMap<(String, String), Vec<&Link>> = BTreeMap::new();
    for l in links.iter().filter(|l| l.dim == 2) {
        match (entity_patch(raw, mesh, l.tag), entity_patch(raw, mesh, l.master)) {
            (Ok(s), Ok(m)) => groups.entry((s, m)).or_default().push(l),
            (Err(e), _) | (_, Err(e)) => report.notes.push(format!(
                "periodic link of entity 2 {} to entity 2 {} not paired: {e}",
                l.tag, l.master
            )),
        }
    }
    let mut uses: HashMap<&str, usize> = HashMap::new();
    for (s, m) in groups.keys() {
        *uses.entry(s.as_str()).or_default() += 1;
        if m != s {
            *uses.entry(m.as_str()).or_default() += 1;
        }
    }
    let mut made = Vec::new();
    for ((slave, master), group) in &groups {
        let fail = |why: String| format!("periodic link of '{slave}' to '{master}' not paired: {why}");
        if slave == master {
            report.notes.push(fail(
                "both sides are in the same patch (two named patches are needed)".into(),
            ));
            continue;
        }
        if uses[slave.as_str()] > 1 || uses[master.as_str()] > 1 {
            report
                .notes
                .push(fail("a patch of the link is in more than one periodic link".into()));
            continue;
        }
        let a = &group[0].affine;
        if group
            .iter()
            .any(|l| l.affine.len() != a.len() || l.affine.iter().zip(a).any(|(x, y)| (x - y).abs() > EPS))
        {
            report
                .notes
                .push(fail("its entity links carry different transforms".into()));
            continue;
        }
        let transform = match recover_transform(a, l_ref) {
            Ok(t) => t,
            Err(e) => {
                report.notes.push(fail(e));
                continue;
            }
        };
        // ADR 1009 D1: the geometric path, asked for, on a group whose every link has an empty node map
        let geometric = options.periodic_without_node_map && group.iter().all(|l| l.nodes.is_empty());
        if !geometric {
            match check_and_match(mesh, &input, group, a, &transform, slave, master) {
                Ok(faces) => made.push((
                    PeriodicPairMade {
                        slave: slave.clone(),
                        master: master.clone(),
                        transform,
                        faces,
                    },
                    false,
                )),
                Err(e) => report.notes.push(fail(e)),
            }
            continue;
        }
        let matched = geometric_node_map(mesh, &input, a, slave, master).and_then(|nodes| {
            let link = Link {
                nodes,
                ..group[0].clone()
            };
            check_and_match(mesh, &input, &[&link], a, &transform, slave, master)
        });
        match matched {
            Ok(faces) => made.push((
                PeriodicPairMade {
                    slave: slave.clone(),
                    master: master.clone(),
                    transform,
                    faces,
                },
                true,
            )),
            Err(e) => report.notes.push(fail(format!(
                "the faces do not match through the matrix (geometric match, the node map being empty): {e}"
            ))),
        }
    }
    for (p, geometric) in made {
        let set = match &p.transform {
            PeriodicTransform::Translation(_) => mesh
                .set_periodic(&p.slave, &p.master)
                .and_then(|_| mesh.set_periodic(&p.master, &p.slave)),
            PeriodicTransform::Rotation(r) => {
                mesh.set_periodic_rotation(&p.master, &p.slave, r.origin, r.axis, r.angle)
            }
        };
        if let Err(e) = set {
            report.notes.push(format!(
                "periodic link of '{}' to '{}' not paired: {e}",
                p.slave, p.master
            ));
            continue;
        }
        let what = match &p.transform {
            PeriodicTransform::Translation(d) => format!("translated by ({}, {}, {})", d[0], d[1], d[2]),
            PeriodicTransform::Rotation(r) => format!(
                "rotated by {} degrees about the axis ({}, {}, {}) through ({}, {}, {})",
                r.angle.to_degrees(),
                r.axis[0],
                r.axis[1],
                r.axis[2],
                r.origin[0],
                r.origin[1],
                r.origin[2]
            ),
        };
        let how = if geometric {
            ", matched geometrically through the matrix (the node map is empty)"
        } else {
            ""
        };
        report.notes.push(format!(
            "periodic pair made: '{}' is '{}' {what} ({} faces){how}",
            p.slave,
            p.master,
            p.faces.len()
        ));
        report.periodic.push(p);
    }
}

/// ADR 1009 D3: the node map of a link group without node pairs, as (slave node tag, master node tag) pairs. Each point
/// `x` of the master patch's faces is matched to the one point of the slave patch's faces within `EPS l_ref` of its image
/// `A x`, looked up in a hash of cells of edge `2 EPS l_ref` (the image's cell and its 26 neighbours hold every point
/// within that distance); no slave point may be the image of two master points.
fn geometric_node_map(
    mesh: &Mesh,
    input: &PairInput,
    a: &[f64],
    slave: &str,
    master: &str,
) -> std::result::Result<Vec<(usize, usize)>, String> {
    let (Some(ps), Some(pm)) = (mesh.patch(slave), mesh.patch(master)) else {
        return Err("a patch of the link is not in the mesh".into());
    };
    let patch_points = |faces: std::ops::Range<usize>| -> Vec<usize> {
        let set: BTreeSet<usize> = faces.flat_map(|f| mesh.face_points(f).iter().copied()).collect();
        set.into_iter().collect()
    };
    let (slave_points, master_points) = (patch_points(ps.faces()), patch_points(pm.faces()));
    let tol = EPS * input.l_ref;
    let h = (2.0 * tol).max(f64::MIN_POSITIVE);
    let cell = |x: Vec3| x.map(|c| (c / h).floor() as i64);
    let mut grid: HashMap<[i64; 3], Vec<usize>> = HashMap::new();
    for &p in &slave_points {
        grid.entry(cell(mesh.points()[p])).or_default().push(p);
    }
    let mut taken: HashMap<usize, usize> = HashMap::new();
    let mut pairs = Vec::with_capacity(master_points.len());
    let mut unmatched = 0usize;
    for &pm_point in &master_points {
        let image = apply_affine(a, mesh.points()[pm_point]);
        let c = cell(image);
        let mut near = Vec::new();
        for dx in -1..=1 {
            for dy in -1..=1 {
                for dz in -1..=1 {
                    if let Some(list) = grid.get(&[c[0] + dx, c[1] + dy, c[2] + dz]) {
                        near.extend(
                            list.iter()
                                .copied()
                                .filter(|&q| vec3::norm(vec3::sub(mesh.points()[q], image)) <= tol),
                        );
                    }
                }
            }
        }
        match near.as_slice() {
            [q] => {
                *taken.entry(*q).or_default() += 1;
                pairs.push((input.point_tag[*q], input.point_tag[pm_point]));
            }
            _ => unmatched += 1,
        }
    }
    // a slave point taken by two master points: each of those has no single image
    unmatched += taken.values().filter(|&&n| n > 1).sum::<usize>();
    if unmatched > 0 {
        return Err(format!(
            "{unmatched} of the {} points of '{master}' have no single image on '{slave}'",
            master_points.len()
        ));
    }
    Ok(pairs)
}

/// Check the node map against the matrix and the recovered transform (D5) and match the faces through it (D6).
fn check_and_match(
    mesh: &Mesh,
    input: &PairInput,
    group: &[&Link],
    a: &[f64],
    transform: &PeriodicTransform,
    slave: &str,
    master: &str,
) -> std::result::Result<Vec<(usize, usize)>, String> {
    let mut map: HashMap<usize, usize> = HashMap::new();
    let (mut worst, mut worst_node) = (0.0f64, 0usize);
    for l in group {
        for &(s, m) in &l.nodes {
            let (Some(&is), Some(&im)) = (input.index.get(&s), input.index.get(&m)) else {
                return Err(format!(
                    "the node map names a node the file does not define ({s} or {m})"
                ));
            };
            let (xs, xm) = (input.raw.nodes[is].1, input.raw.nodes[im].1);
            let d = vec3::norm(vec3::sub(apply_affine(a, xm), xs))
                .max(vec3::norm(vec3::sub(apply_transform(transform, xm), xs)));
            if d > worst {
                worst = d;
                worst_node = s;
            }
            map.insert(s, m);
        }
    }
    if worst > EPS * input.l_ref {
        return Err(format!(
            "the node map disagrees with the transform (worst distance {worst:.3e} at node {worst_node})"
        ));
    }
    let key = |f: &[usize]| {
        let mut k = f.to_vec();
        k.sort_unstable();
        k
    };
    let (Some(ps), Some(pm)) = (mesh.patch(slave), mesh.patch(master)) else {
        return Err("a patch of the link is not in the mesh".into());
    };
    let master_faces: HashMap<Vec<usize>, usize> = pm.faces().map(|f| (key(mesh.face_points(f)), f)).collect();
    let mut hit = vec![false; pm.size];
    let mut faces = Vec::with_capacity(ps.size);
    for f in ps.faces() {
        let image: Option<Vec<usize>> = mesh
            .face_points(f)
            .iter()
            .map(|&p| {
                map.get(&input.point_tag[p])
                    .and_then(|t| input.tag_to_point.get(t).copied())
            })
            .collect();
        if let Some(g) = image.and_then(|k| master_faces.get(&key(&k)).copied()) {
            if !hit[g - pm.start] {
                hit[g - pm.start] = true;
                faces.push((g, f));
            }
        }
    }
    if faces.len() != ps.size || ps.size != pm.size {
        return Err(format!(
            "a partial patch: the node map carries {} of the {} faces of '{slave}' onto the {} faces of '{master}'",
            faces.len(),
            ps.size,
            pm.size
        ));
    }
    Ok(faces)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rcfd_mesh::PatchKind;

    // Two unit hexes side by side: nodes (x,y,z) x in 0..=2.
    fn nodes() -> Vec<(usize, Vec3)> {
        let mut v = Vec::new();
        let mut id = 1;
        for z in 0..2 {
            for y in 0..2 {
                for x in 0..3 {
                    v.push((id, [x as f64, y as f64, z as f64]));
                    id += 1;
                }
            }
        }
        v
    }
    fn nid(x: usize, y: usize, z: usize) -> usize {
        1 + x + 3 * y + 6 * z
    }
    // Gmsh hex ordering: bottom 0..3 counter-clockwise, then top.
    fn hex(x0: usize) -> Vec<usize> {
        vec![
            nid(x0, 0, 0),
            nid(x0 + 1, 0, 0),
            nid(x0 + 1, 1, 0),
            nid(x0, 1, 0),
            nid(x0, 0, 1),
            nid(x0 + 1, 0, 1),
            nid(x0 + 1, 1, 1),
            nid(x0, 1, 1),
        ]
    }
    // quads: (nodes, physical)  1 = inlet (x=0), 2 = outlet (x=2), 3 = walls (y=0 two quads)
    fn quads() -> Vec<(Vec<usize>, i64)> {
        vec![
            (vec![nid(0, 0, 0), nid(0, 1, 0), nid(0, 1, 1), nid(0, 0, 1)], 1),
            (vec![nid(2, 0, 0), nid(2, 1, 0), nid(2, 1, 1), nid(2, 0, 1)], 2),
            (vec![nid(0, 0, 0), nid(1, 0, 0), nid(1, 0, 1), nid(0, 0, 1)], 3),
            (vec![nid(1, 0, 0), nid(2, 0, 0), nid(2, 0, 1), nid(1, 0, 1)], 3),
        ]
    }
    const NAMES: &str =
        "$PhysicalNames\n4\n2 1 \"inlet\"\n2 2 \"outlet\"\n2 3 \"bottom wall\"\n3 9 \"fluid\"\n$EndPhysicalNames\n";

    fn v2_ascii() -> Vec<u8> {
        let mut s = String::from("$MeshFormat\n2.2 0 8\n$EndMeshFormat\n");
        s += NAMES;
        s += &format!("$Nodes\n{}\n", nodes().len());
        for (id, p) in nodes() {
            s += &format!("{id} {} {} {}\n", p[0], p[1], p[2]);
        }
        s += "$EndNodes\n";
        s += &format!("$Elements\n{}\n", 6);
        let mut id = 1;
        for (q, ph) in quads() {
            s += &format!("{id} 3 2 {ph} {ph} {} {} {} {}\n", q[0], q[1], q[2], q[3]);
            id += 1;
        }
        for x0 in 0..2 {
            let h = hex(x0);
            s += &format!(
                "{id} 5 2 9 1 {}\n",
                h.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(" ")
            );
            id += 1;
        }
        s += "$EndElements\n";
        s.into_bytes()
    }

    fn v2_binary(big: bool) -> Vec<u8> {
        let i32b = |v: i32| if big { v.to_be_bytes() } else { v.to_le_bytes() };
        let f64b = |v: f64| if big { v.to_be_bytes() } else { v.to_le_bytes() };
        let mut b = b"$MeshFormat\n2.2 1 8\n".to_vec();
        b.extend(i32b(1));
        b.extend(b"\n$EndMeshFormat\n");
        b.extend(NAMES.as_bytes());
        b.extend(format!("$Nodes\n{}\n", nodes().len()).as_bytes());
        for (id, p) in nodes() {
            b.extend(i32b(id as i32));
            for x in p {
                b.extend(f64b(x));
            }
        }
        b.extend(b"\n$EndNodes\n$Elements\n6\n");
        // quads grouped by physical tag is not required: one group header per element group
        b.extend(i32b(3));
        b.extend(i32b(4));
        b.extend(i32b(2));
        for (k, (q, ph)) in quads().into_iter().enumerate() {
            b.extend(i32b(k as i32 + 1));
            b.extend(i32b(ph as i32));
            b.extend(i32b(ph as i32));
            for n in q {
                b.extend(i32b(n as i32));
            }
        }
        b.extend(i32b(5));
        b.extend(i32b(2));
        b.extend(i32b(2));
        for x0 in 0..2 {
            b.extend(i32b(5 + x0 as i32));
            b.extend(i32b(9));
            b.extend(i32b(1));
            for n in hex(x0) {
                b.extend(i32b(n as i32));
            }
        }
        b.extend(b"\n$EndElements\n");
        b
    }

    fn v4_ascii() -> Vec<u8> {
        let mut s = String::from("$MeshFormat\n4.1 0 8\n$EndMeshFormat\n");
        s += NAMES;
        // entities: surfaces 1,2,3 (phys 1,2,3), volume 1 (phys 9); no points/curves
        s += "$Entities\n0 0 3 1\n";
        for t in 1..=3 {
            s += &format!("{t} 0 0 0 2 1 1 1 {t} 0\n");
        }
        s += "1 0 0 0 2 1 1 1 9 0\n$EndEntities\n";
        s += &format!(
            "$Nodes\n1 {} 1 {}\n3 1 0 {}\n",
            nodes().len(),
            nodes().len(),
            nodes().len()
        );
        for (id, _) in nodes() {
            s += &format!("{id}\n");
        }
        for (_, p) in nodes() {
            s += &format!("{} {} {}\n", p[0], p[1], p[2]);
        }
        s += "$EndNodes\n$Elements\n4 6 1 6\n";
        let mut id = 1;
        for (ent, qs) in [(1, vec![0]), (2, vec![1]), (3, vec![2, 3])] {
            s += &format!("2 {ent} 3 {}\n", qs.len());
            for qi in qs {
                let q = &quads()[qi].0;
                s += &format!("{id} {} {} {} {}\n", q[0], q[1], q[2], q[3]);
                id += 1;
            }
        }
        s += "3 1 5 2\n";
        for x0 in 0..2 {
            s += &format!(
                "{id} {}\n",
                hex(x0).iter().map(|x| x.to_string()).collect::<Vec<_>>().join(" ")
            );
            id += 1;
        }
        s += "$EndElements\n";
        s.into_bytes()
    }

    fn v4_binary() -> Vec<u8> {
        let mut b = b"$MeshFormat\n4.1 1 8\n".to_vec();
        b.extend(1i32.to_le_bytes());
        b.extend(b"\n$EndMeshFormat\n");
        b.extend(NAMES.as_bytes());
        b.extend(b"$Entities\n");
        for v in [0u64, 0, 3, 1] {
            b.extend(v.to_le_bytes());
        }
        let surf = |b: &mut Vec<u8>, tag: i32, phys: i32| {
            b.extend(tag.to_le_bytes());
            for _ in 0..6 {
                b.extend(0f64.to_le_bytes());
            }
            b.extend(1u64.to_le_bytes());
            b.extend(phys.to_le_bytes());
            b.extend(0u64.to_le_bytes());
        };
        for t in 1..=3 {
            surf(&mut b, t, t);
        }
        surf(&mut b, 1, 9);
        b.extend(b"\n$EndEntities\n$Nodes\n");
        for v in [1u64, nodes().len() as u64, 1, nodes().len() as u64] {
            b.extend(v.to_le_bytes());
        }
        b.extend(3i32.to_le_bytes());
        b.extend(1i32.to_le_bytes());
        b.extend(0i32.to_le_bytes());
        b.extend((nodes().len() as u64).to_le_bytes());
        for (id, _) in nodes() {
            b.extend((id as u64).to_le_bytes());
        }
        for (_, p) in nodes() {
            for x in p {
                b.extend(x.to_le_bytes());
            }
        }
        b.extend(b"\n$EndNodes\n$Elements\n");
        for v in [4u64, 6, 1, 6] {
            b.extend(v.to_le_bytes());
        }
        let mut id = 1u64;
        for (ent, qs) in [(1, vec![0]), (2, vec![1]), (3, vec![2, 3])] {
            b.extend(2i32.to_le_bytes());
            b.extend(i32::to_le_bytes(ent));
            b.extend(3i32.to_le_bytes());
            b.extend((qs.len() as u64).to_le_bytes());
            for qi in qs {
                b.extend(id.to_le_bytes());
                for n in &quads()[qi].0 {
                    b.extend((*n as u64).to_le_bytes());
                }
                id += 1;
            }
        }
        b.extend(3i32.to_le_bytes());
        b.extend(1i32.to_le_bytes());
        b.extend(5i32.to_le_bytes());
        b.extend(2u64.to_le_bytes());
        for x0 in 0..2 {
            b.extend(id.to_le_bytes());
            id += 1;
            for n in hex(x0) {
                b.extend((n as u64).to_le_bytes());
            }
        }
        b.extend(b"\n$EndElements\n");
        b
    }

    fn check(m: &Mesh) {
        assert_eq!(m.n_cells(), 2);
        assert_eq!(m.n_points(), 12);
        assert_eq!(m.n_internal_faces(), 1);
        assert_eq!(m.n_faces(), 11);
        assert!((m.total_volume() - 2.0).abs() < 1e-12);
        let names: Vec<&str> = m.patches().iter().map(|p| p.name.as_str()).collect();
        assert_eq!(names, vec!["inlet", "outlet", "bottom wall", "defaultFaces"]);
        assert_eq!(m.patch("inlet").unwrap().kind, PatchKind::Inlet);
        assert_eq!(m.patch("outlet").unwrap().kind, PatchKind::Outlet);
        assert_eq!(m.patch("bottom wall").unwrap().kind, PatchKind::Wall);
        assert_eq!(m.patch("bottom wall").unwrap().size, 2);
        assert_eq!(m.patch("defaultFaces").unwrap().size, 6);
        assert_eq!(m.cell_zone("fluid").unwrap().ids, vec![0, 1]);
    }

    #[test]
    fn reads_all_variants_identically() {
        let a = read_bytes(&v2_ascii()).unwrap();
        check(&a);
        let h = a.content_hash();
        for (label, bytes) in [
            ("v2 bin le", v2_binary(false)),
            ("v2 bin be", v2_binary(true)),
            ("v4 ascii", v4_ascii()),
            ("v4 bin", v4_binary()),
        ] {
            let m = read_bytes(&bytes).unwrap_or_else(|e| panic!("{label}: {e}"));
            check(&m);
            assert_eq!(m.content_hash(), h, "{label}");
        }
    }

    #[test]
    fn tets_prisms_and_pyramid_from_second_order_ids() {
        // one tet written as 10-node tetrahedron (type 11); only corners used
        let mut s = String::from("$MeshFormat\n2.2 0 8\n$EndMeshFormat\n$Nodes\n10\n");
        let p = [
            [0., 0., 0.],
            [1., 0., 0.],
            [0., 1., 0.],
            [0., 0., 1.],
            [0.5, 0., 0.],
            [0.5, 0.5, 0.],
            [0., 0.5, 0.],
            [0., 0., 0.5],
            [0.5, 0., 0.5],
            [0., 0.5, 0.5],
        ];
        for (i, q) in p.iter().enumerate() {
            s += &format!("{} {} {} {}\n", i + 1, q[0], q[1], q[2]);
        }
        s += "$EndNodes\n$Elements\n1\n1 11 2 1 1 1 2 3 4 5 6 7 8 9 10\n$EndElements\n";
        let m = read_bytes(s.as_bytes()).unwrap();
        assert_eq!(m.n_cells(), 1);
        assert_eq!(m.n_points(), 4);
        assert!((m.total_volume() - 1.0 / 6.0).abs() < 1e-14);
        assert_eq!(m.patches()[0].name, "defaultFaces");
    }

    #[test]
    fn errors_are_reported() {
        assert!(read_bytes(b"").is_err());
        assert!(read_bytes(b"$MeshFormat\n4.0 0 8\n$EndMeshFormat\n").is_err());
        assert!(read_bytes(
            b"$MeshFormat\n2.2 0 8\n$EndMeshFormat\n$Nodes\n1\n1 0 0 0\n$EndNodes\n$Elements\n0\n$EndElements\n"
        )
        .is_err());
        let mut truncated = v4_binary();
        truncated.truncate(truncated.len() / 2);
        assert!(read_bytes(&truncated).is_err());
        let unknown_node = String::from_utf8(v2_ascii())
            .unwrap()
            .replace("5 2 9 1 1 2 5 4 7 8 11 10", "5 2 9 1 1 2 5 4 7 8 11 99");
        assert!(read_bytes(unknown_node.as_bytes()).is_err());
    }

    // ---- F-1025, ADR 0936: $Periodic ----

    /// A `$Periodic` section linking surface entity 2 (slave) to entity 1 (master) of the fixture, in the layout of the
    /// manual's section 10.1 (v4) or 10.3.1 (v2, ASCII also in a binary file).
    fn periodic_section(v4: bool, binary: bool, affine: &[f64], pairs: &[(usize, usize)]) -> Vec<u8> {
        if v4 && binary {
            let mut b = b"$Periodic\n".to_vec();
            b.extend(1u64.to_le_bytes());
            for v in [2i32, 2, 1] {
                b.extend(v.to_le_bytes());
            }
            b.extend((affine.len() as u64).to_le_bytes());
            for x in affine {
                b.extend(x.to_le_bytes());
            }
            b.extend((pairs.len() as u64).to_le_bytes());
            for &(s, m) in pairs {
                b.extend((s as u64).to_le_bytes());
                b.extend((m as u64).to_le_bytes());
            }
            b.extend(b"\n$EndPeriodic\n");
            return b;
        }
        let vals = affine.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(" ");
        let mut s = String::from("$Periodic\n1\n2 2 1\n");
        if v4 {
            s += &format!("{} {vals}\n", affine.len());
        } else {
            s += &format!("Affine {vals}\n");
        }
        s += &format!("{}\n", pairs.len());
        for (a, b) in pairs {
            s += &format!("{a} {b}\n");
        }
        s += "$EndPeriodic\n";
        s.into_bytes()
    }

    fn translation(dx: f64) -> Vec<f64> {
        vec![1., 0., 0., dx, 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.]
    }

    /// The outlet (x = 2) nodes paired with the inlet (x = 0) nodes.
    fn outlet_pairs() -> Vec<(usize, usize)> {
        let mut v = Vec::new();
        for z in 0..2 {
            for y in 0..2 {
                v.push((nid(2, y, z), nid(0, y, z)));
            }
        }
        v
    }

    fn with(mut base: Vec<u8>, section: Vec<u8>) -> Vec<u8> {
        base.extend(section);
        base
    }

    /// No pair made, a note containing `why`, and the content hash of the file read without the section.
    fn assert_unpaired(bytes: &[u8], plain: &[u8], why: &str) {
        let (m, r) = read_bytes_with_report(bytes).unwrap();
        let h = read_bytes(plain).unwrap().content_hash();
        println!("notes: {:?}", r.notes);
        assert!(r.periodic.is_empty());
        assert!(m
            .patches()
            .iter()
            .all(|p| p.kind != PatchKind::Cyclic && p.periodic_with.is_none()));
        assert!(r.notes.iter().any(|n| n.contains(why)), "no note containing '{why}'");
        assert_eq!(m.content_hash(), h);
    }

    #[test]
    fn t1_affine_recovery_closed_form() {
        // T1: matrices built by PeriodicRotation::matrix with t = (I - L) o, o perpendicular to the axis
        let mut worst: f64 = 0.0;
        for deg in [30.0f64, 90.0, 179.0, 180.0] {
            for axis in [[0.0, 0.0, 1.0], [1.0, 2.0, 3.0], [-1.0, 0.5, 0.2]] {
                let a = vec3::unit(axis);
                let p = [0.3, -0.2, 0.7];
                let o = vec3::sub(p, vec3::scale(a, vec3::dot(p, a)));
                let rot = PeriodicRotation {
                    origin: o,
                    axis: a,
                    angle: deg.to_radians(),
                };
                let l = rot.matrix();
                let ro = [0, 1, 2].map(|i| l[i][0] * o[0] + l[i][1] * o[1] + l[i][2] * o[2]);
                let t = vec3::sub(o, ro);
                let m = vec![
                    l[0][0], l[0][1], l[0][2], t[0], l[1][0], l[1][1], l[1][2], t[1], l[2][0], l[2][1], l[2][2], t[2],
                    0.0, 0.0, 0.0, 1.0,
                ];
                let PeriodicTransform::Rotation(r) = recover_transform(&m, 1.0).unwrap() else {
                    panic!("{deg} {axis:?}: not a rotation");
                };
                // at 180 degrees the axis sign is free
                let along = vec3::dot(r.axis, a);
                let e = (r.angle - rot.angle)
                    .abs()
                    .max(1.0 - if deg == 180.0 { along.abs() } else { along })
                    .max(vec3::norm(vec3::sub(r.origin, o)) / (1.0 + vec3::norm(o)));
                println!("T1 {deg} deg, axis {axis:?}: {e:.3e}");
                worst = worst.max(e);
            }
        }
        let PeriodicTransform::Translation(d) = recover_transform(&translation(2.5), 1.0).unwrap() else {
            panic!("translation not recognised");
        };
        let et = vec3::norm(vec3::sub(d, [2.5, 0.0, 0.0]));
        println!("T1 translation: {et:.3e}");
        worst = worst.max(et);
        println!(
            "T1 worst {worst:.3e} limit 1e-12 {}",
            if worst <= 1e-12 { "met" } else { "MISSED" }
        );
        assert!(worst <= 1e-12);
    }

    #[test]
    fn fx_fixture_periodic_all_flavours() {
        let tr = translation(2.0);
        let mut made = 0;
        for (label, plain, v4, bin) in [
            ("v2 ascii", v2_ascii(), false, false),
            ("v2 bin le", v2_binary(false), false, true),
            ("v2 bin be", v2_binary(true), false, true),
            ("v4 ascii", v4_ascii(), true, false),
            ("v4 bin", v4_binary(), true, true),
        ] {
            let bytes = with(plain.clone(), periodic_section(v4, bin, &tr, &outlet_pairs()));
            let (m, r) = read_bytes_with_report(&bytes).unwrap_or_else(|e| panic!("{label}: {e}"));
            println!("FX {label}: {:?}", r.notes);
            let ok = r.periodic.len() == 1
                && r.periodic[0].slave == "outlet"
                && r.periodic[0].master == "inlet"
                && m.patch("outlet").unwrap().kind == PatchKind::Cyclic
                && m.patch("inlet").unwrap().periodic_with.as_deref() == Some("outlet")
                && m.content_hash() == read_bytes(&plain).unwrap().content_hash();
            made += usize::from(ok);
        }
        println!("FX made {made} of 5 {}", if made == 5 { "met" } else { "MISSED" });
        assert_eq!(made, 5);
    }

    #[test]
    fn n1_partial_patch_noted() {
        let pairs: Vec<(usize, usize)> = outlet_pairs().into_iter().take(2).collect();
        let bytes = with(v2_ascii(), periodic_section(false, false, &translation(2.0), &pairs));
        assert_unpaired(&bytes, &v2_ascii(), "partial");
    }

    #[test]
    fn n2_shear_noted() {
        let mut a = translation(2.0);
        a[1] = 0.5;
        let bytes = with(v4_ascii(), periodic_section(true, false, &a, &outlet_pairs()));
        assert_unpaired(&bytes, &v4_ascii(), "neither a translation nor a rotation");
    }

    #[test]
    fn n3_unnamed_entity_noted() {
        // the inlet quad (element 1, entity 1) written without a physical group
        let plain = String::from_utf8(v2_ascii())
            .unwrap()
            .replacen("\n1 3 2 1 1 ", "\n1 3 2 0 1 ", 1)
            .into_bytes();
        let bytes = with(
            plain.clone(),
            periodic_section(false, false, &translation(2.0), &outlet_pairs()),
        );
        assert_unpaired(&bytes, &plain, "no physical group");
    }

    #[test]
    fn n4_node_map_disagrees_noted() {
        let bytes = with(
            v4_binary(),
            periodic_section(true, true, &translation(3.0), &outlet_pairs()),
        );
        assert_unpaired(&bytes, &v4_binary(), "node map disagrees");
    }

    #[test]
    fn n5_both_sides_in_one_patch_noted() {
        // the outlet quad (element 2, entity 2) put in the inlet's physical group
        let plain = String::from_utf8(v2_ascii())
            .unwrap()
            .replacen("\n2 3 2 2 2 ", "\n2 3 2 1 2 ", 1)
            .into_bytes();
        let bytes = with(
            plain.clone(),
            periodic_section(false, false, &translation(2.0), &outlet_pairs()),
        );
        assert_unpaired(&bytes, &plain, "same patch");
    }

    #[test]
    fn n6_unreadable_section_noted() {
        // a 4.1 binary section cut after the matrix: the node count is read from the end marker's bytes
        let full = periodic_section(true, true, &translation(2.0), &outlet_pairs());
        let cut = 10 + 8 + 12 + 8 + 16 * 8;
        let mut section = full[..cut].to_vec();
        section.extend(b"\n$EndPeriodic\n");
        let bytes = with(v4_binary(), section);
        assert_unpaired(&bytes, &v4_binary(), "$Periodic section not read");
    }
}
