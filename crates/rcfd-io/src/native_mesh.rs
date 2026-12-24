//! Native region-annotated mesh file `.rcfdmesh` (F-1087, ADR 0944).
//!
//! The file is the F-015 container of [`crate::container`] (magic `RCFDCASE`, container version 1) with the sections
//!
//! ```text
//! meta                          JSON {"format": "rcfd-mesh", "major": 1, "minor": 0}
//! fv/mesh                       the finite-volume Mesh by container::mesh_to_bytes
//! fv/node_sets                  node sets of the finite-volume mesh (index lists)
//! solid                         the rcfd_fem SolidMesh (node bits, typed blocks, node, element and surface sets)
//! provided/lattice              the inputs of AmrMesh::new
//! provided/layer_stack          a LayerStack or an ExtrudedStack
//! provided/layering             JSON {"axis", "layers", "piston_patch"} of that stack (F-1094), kept in NativeMesh::other
//! provided/interface_blocks     JSON with the two patch names; the blocks in .../a and .../b by mesh_to_bytes
//! provided/recipe_counts        JSON object of name to unsigned integer
//! recipe                        the recipe as JSON text
//! ```
//!
//! Every section but `meta` is optional; a file holds `fv/mesh` or `solid` or both. Every `f64` is stored as its raw
//! IEEE-754 bits (in JSON as the integer `f64::to_bits`), so a round trip is bit-exact. Sections this build does not know
//! are kept and written back. A file of a newer major version and a truncated file are refused with a message that names
//! the file and the byte or section (ADR 0944 D5).

use crate::container::{mesh_from_bytes, mesh_from_bytes_keeping, mesh_to_bytes, Container, MAGIC, VERSION};
use rcfd_core::{Error, Result};
use rcfd_fem::{ElementKind, FaceRef, SolidMesh};
use rcfd_mesh::layering::{ExtrudedStack, LayerStack, Section};
use rcfd_mesh::mesh::MeshTopology;
use rcfd_mesh::{Mesh, Patch, PatchKind};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::io::Read;
use std::path::Path;

/// File extension of a native mesh file.
pub const EXTENSION: &str = "rcfdmesh";
/// The `format` of the `meta` section.
pub const FORMAT: &str = "rcfd-mesh";
/// Major format version written and read by this build; a file of a larger major version is refused.
pub const MAJOR: u32 = 1;
/// The section that names the axis, the number of layers and the piston patch of `provided/layer_stack` (F-1094, ADR 1361
/// D2). It is kept in [`NativeMesh::other`].
pub const LAYERING: &str = "provided/layering";
/// Minor format version written by this build.
pub const MINOR: u32 = 0;

const KNOWN: [&str; 10] = [
    "meta",
    "fv/mesh",
    "fv/node_sets",
    "solid",
    "provided/lattice",
    "provided/layer_stack",
    "provided/interface_blocks",
    "provided/interface_blocks/a",
    "provided/interface_blocks/b",
    "provided/recipe_counts",
];
const RECIPE: &str = "recipe";

/// The base lattice of a solution-adaptive mesh: the arguments of `rcfd_mesh::adapt::AmrMesh::new`.
#[derive(Debug, Clone, PartialEq)]
pub struct Lattice {
    /// Plane coordinates along x, y and z.
    pub coords: [Vec<f64>; 3],
    /// The axes that are refined.
    pub axes: [bool; 3],
    /// The largest refinement level.
    pub max_level: u8,
    /// The six boundary patches (xmin, xmax, ymin, ymax, zmin, zmax) with their kinds.
    pub patches: [(String, PatchKind); 6],
}

/// The layer stack of a layering mesh.
#[derive(Debug, Clone, PartialEq)]
pub enum LayerStackRecord {
    /// A planar stack of `ny x nz` hexahedra per layer.
    Planar(LayerStack),
    /// A stack of prisms over a cross-section.
    Extruded(ExtrudedStack),
}

/// The two blocks of a rotor-stator pair, unjoined, and the patch of each that forms the interface.
#[derive(Debug, Clone)]
pub struct InterfaceBlocks {
    /// The first block.
    pub a: Mesh,
    /// Its interface patch.
    pub a_patch: String,
    /// The second block.
    pub b: Mesh,
    /// Its interface patch.
    pub b_patch: String,
}

/// The structures a build records for the features that need more than the mesh (ADR 0942 A3).
#[derive(Debug, Clone, Default)]
pub struct Provided {
    /// The base lattice (adaptation).
    pub lattice: Option<Lattice>,
    /// The layer stack (layering).
    pub layer_stack: Option<LayerStackRecord>,
    /// The interface blocks (sliding).
    pub interface_blocks: Option<InterfaceBlocks>,
    /// The counts of the recipe (refinement, the coarse pre-solve).
    pub recipe_counts: BTreeMap<String, u64>,
}

/// Everything a native mesh file holds.
#[derive(Debug, Clone, Default)]
pub struct NativeMesh {
    /// The finite-volume mesh.
    pub mesh: Option<Mesh>,
    /// Node sets of the finite-volume mesh (point indices).
    pub node_sets: BTreeMap<String, Vec<usize>>,
    /// The finite-element mesh of a solid.
    pub solid: Option<SolidMesh>,
    /// The provided structures.
    pub provided: Provided,
    /// The build recipe.
    pub recipe: Option<serde_json::Value>,
    /// Sections this build does not know (a later minor version), kept and written back.
    pub other: BTreeMap<String, Vec<u8>>,
}

fn fail<T>(msg: impl Into<String>) -> Result<T> {
    Err(Error::Io(msg.into()))
}

#[derive(Serialize, Deserialize)]
struct Meta {
    format: String,
    major: u32,
    minor: u32,
}

#[derive(Serialize, Deserialize)]
struct Named {
    name: String,
    n: usize,
}

#[derive(Serialize, Deserialize)]
struct BlockMeta {
    kind: String,
    n: usize,
}

#[derive(Serialize, Deserialize)]
struct SolidMeta {
    n_nodes: usize,
    blocks: Vec<BlockMeta>,
    node_sets: Vec<Named>,
    element_sets: Vec<Named>,
    surface_sets: Vec<Named>,
}

#[derive(Serialize, Deserialize)]
struct LatticeJson {
    coords: [Vec<u64>; 3],
    axes: [bool; 3],
    max_level: u8,
    patches: Vec<(String, PatchKind)>,
}

#[derive(Serialize, Deserialize)]
struct SectionJson {
    points: Vec<[u64; 2]>,
    cells: Vec<Vec<usize>>,
    patches: Vec<(String, Vec<[usize; 2]>)>,
}

#[derive(Serialize, Deserialize)]
enum StackJson {
    Planar {
        xs: Vec<u64>,
        h0: u64,
        a_min: u64,
        a_max: u64,
        cross: [usize; 2],
        size: [u64; 2],
    },
    Extruded {
        xs: Vec<u64>,
        h0: u64,
        a_min: u64,
        a_max: u64,
        section: SectionJson,
    },
}

#[derive(Serialize, Deserialize)]
struct InterfaceJson {
    a_patch: String,
    b_patch: String,
}

fn bits(v: &[f64]) -> Vec<u64> {
    v.iter().map(|x| x.to_bits()).collect()
}

fn floats(v: &[u64]) -> Vec<f64> {
    v.iter().map(|x| f64::from_bits(*x)).collect()
}

fn json<T: Serialize>(v: &T) -> Vec<u8> {
    serde_json::to_vec(v).expect("serializable")
}

fn put_u64(out: &mut Vec<u8>, x: usize) {
    out.extend_from_slice(&(x as u64).to_le_bytes());
}

fn put_f64(out: &mut Vec<u8>, x: f64) {
    out.extend_from_slice(&x.to_bits().to_le_bytes());
}

/// A header of a binary payload: `u64` length, then JSON.
fn put_header<T: Serialize>(out: &mut Vec<u8>, v: &T) {
    let j = json(v);
    put_u64(out, j.len());
    out.extend_from_slice(&j);
}

struct Cur<'a> {
    b: &'a [u8],
    pos: usize,
}

impl<'a> Cur<'a> {
    fn take(&mut self, n: usize) -> std::result::Result<&'a [u8], String> {
        match self.pos.checked_add(n) {
            Some(end) if end <= self.b.len() => {
                let s = &self.b[self.pos..end];
                self.pos = end;
                Ok(s)
            }
            _ => Err(format!(
                "truncated: {n} bytes needed at byte {} of {}",
                self.pos,
                self.b.len()
            )),
        }
    }
    fn u64(&mut self) -> std::result::Result<u64, String> {
        Ok(u64::from_le_bytes(self.take(8)?.try_into().expect("8 bytes")))
    }
    fn usize(&mut self) -> std::result::Result<usize, String> {
        usize::try_from(self.u64()?).map_err(|_| "an index does not fit in usize".to_string())
    }
    fn usizes(&mut self, n: usize) -> std::result::Result<Vec<usize>, String> {
        (0..n).map(|_| self.usize()).collect()
    }
    fn f64(&mut self) -> std::result::Result<f64, String> {
        Ok(f64::from_bits(self.u64()?))
    }
    fn header<T: for<'de> Deserialize<'de>>(&mut self) -> std::result::Result<T, String> {
        let n = self.usize()?;
        serde_json::from_slice(self.take(n)?).map_err(|e| format!("header: {e}"))
    }
    fn end(&self) -> std::result::Result<(), String> {
        if self.pos == self.b.len() {
            Ok(())
        } else {
            Err(format!("{} trailing bytes", self.b.len() - self.pos))
        }
    }
}

/// Index lists (ADR 0944 D2): a JSON header of names and sizes, then the members.
fn put_lists(out: &mut Vec<u8>, sets: &BTreeMap<String, Vec<usize>>) {
    let head: Vec<Named> = sets
        .iter()
        .map(|(name, v)| Named {
            name: name.clone(),
            n: v.len(),
        })
        .collect();
    put_header(out, &head);
    for v in sets.values() {
        for &x in v {
            put_u64(out, x);
        }
    }
}

fn get_lists(c: &mut Cur<'_>) -> std::result::Result<Vec<(String, Vec<usize>)>, String> {
    let head: Vec<Named> = c.header()?;
    head.into_iter().map(|s| Ok((s.name, c.usizes(s.n)?))).collect()
}

fn check_members(sets: &BTreeMap<String, Vec<usize>>, n_points: usize) -> std::result::Result<(), String> {
    for (name, v) in sets {
        if let Some(&x) = v.iter().find(|&&x| x >= n_points) {
            return Err(format!(
                "node set '{name}': member {x} is out of range (the mesh has {n_points} points)"
            ));
        }
    }
    Ok(())
}

const KINDS: [ElementKind; 7] = [
    ElementKind::Tet4,
    ElementKind::Hex8,
    ElementKind::Tet10,
    ElementKind::Hex20,
    ElementKind::Beam2,
    ElementKind::Shell4,
    ElementKind::Shell3,
];

fn solid_to_bytes(s: &SolidMesh) -> std::result::Result<Vec<u8>, String> {
    for (i, b) in s.blocks().iter().enumerate() {
        if b.property().is_some() {
            return Err(format!(
                "block {i}: a block property is not stored by format {MAJOR} (set it in the case)"
            ));
        }
        if b.shell_orientation().is_some() {
            return Err(format!(
                "block {i}: a shell orientation reference is not stored by format {MAJOR} (set it in the case)"
            ));
        }
        if !KINDS.contains(&b.kind()) {
            return Err(format!(
                "block {i}: element kind {} is not stored by format {MAJOR}",
                b.kind().name()
            ));
        }
    }
    let named = |names: Vec<&str>, len: &dyn Fn(&str) -> usize| -> Vec<Named> {
        names
            .into_iter()
            .map(|n| Named {
                name: n.to_string(),
                n: len(n),
            })
            .collect()
    };
    let meta = SolidMeta {
        n_nodes: s.nodes().len(),
        blocks: s
            .blocks()
            .iter()
            .map(|b| BlockMeta {
                kind: b.kind().name().to_string(),
                n: b.connectivity().len(),
            })
            .collect(),
        node_sets: named(s.node_set_names().collect(), &|n| {
            s.node_set(n).map_or(0, <[usize]>::len)
        }),
        element_sets: named(s.element_set_names().collect(), &|n| {
            s.element_set(n).map_or(0, <[usize]>::len)
        }),
        surface_sets: named(s.surface_set_names().collect(), &|n| {
            s.surface_set(n).map_or(0, <[FaceRef]>::len)
        }),
    };
    let mut out = Vec::new();
    put_header(&mut out, &meta);
    for p in s.nodes() {
        for x in p {
            put_f64(&mut out, *x);
        }
    }
    for b in s.blocks() {
        for &x in b.connectivity() {
            put_u64(&mut out, x);
        }
    }
    for n in s.node_set_names() {
        for &x in s.node_set(n).unwrap_or(&[]) {
            put_u64(&mut out, x);
        }
    }
    for n in s.element_set_names() {
        for &x in s.element_set(n).unwrap_or(&[]) {
            put_u64(&mut out, x);
        }
    }
    for n in s.surface_set_names() {
        for f in s.surface_set(n).unwrap_or(&[]) {
            put_u64(&mut out, f.element);
            put_u64(&mut out, f.face);
        }
    }
    Ok(out)
}

fn solid_from_bytes(b: &[u8]) -> std::result::Result<SolidMesh, String> {
    let mut c = Cur { b, pos: 0 };
    let meta: SolidMeta = c.header()?;
    let mut nodes = Vec::with_capacity(meta.n_nodes.min(b.len() / 24));
    for _ in 0..meta.n_nodes {
        nodes.push([c.f64()?, c.f64()?, c.f64()?]);
    }
    let mut s = SolidMesh::new(nodes).map_err(|e| e.to_string())?;
    for (i, bm) in meta.blocks.iter().enumerate() {
        let kind = KINDS
            .into_iter()
            .find(|k| k.name() == bm.kind)
            .ok_or_else(|| format!("block {i}: unknown element kind '{}'", bm.kind))?;
        let conn = c.usizes(bm.n)?;
        s.add_block(kind, conn).map_err(|e| format!("block {i}: {e}"))?;
    }
    for set in &meta.node_sets {
        let v = c.usizes(set.n)?;
        s.add_node_set(&set.name, v).map_err(|e| e.to_string())?;
    }
    for set in &meta.element_sets {
        let v = c.usizes(set.n)?;
        s.add_element_set(&set.name, v).map_err(|e| e.to_string())?;
    }
    for set in &meta.surface_sets {
        let mut v = Vec::with_capacity(set.n.min(b.len() / 16));
        for _ in 0..set.n {
            v.push(FaceRef {
                element: c.usize()?,
                face: c.usize()?,
            });
        }
        s.add_surface_set(&set.name, v).map_err(|e| e.to_string())?;
    }
    c.end()?;
    Ok(s)
}

fn section_json(s: &Section) -> SectionJson {
    SectionJson {
        points: s.points.iter().map(|p| [p[0].to_bits(), p[1].to_bits()]).collect(),
        cells: s.cells.clone(),
        patches: s.patches.clone(),
    }
}

fn stack_json(r: &LayerStackRecord) -> StackJson {
    match r {
        LayerStackRecord::Planar(s) => StackJson::Planar {
            xs: bits(&s.xs),
            h0: s.h0.to_bits(),
            a_min: s.a_min.to_bits(),
            a_max: s.a_max.to_bits(),
            cross: s.cross,
            size: [s.size[0].to_bits(), s.size[1].to_bits()],
        },
        LayerStackRecord::Extruded(s) => StackJson::Extruded {
            xs: bits(&s.xs),
            h0: s.h0.to_bits(),
            a_min: s.a_min.to_bits(),
            a_max: s.a_max.to_bits(),
            section: section_json(&s.section),
        },
    }
}

fn stack_from_json(j: StackJson) -> LayerStackRecord {
    match j {
        StackJson::Planar {
            xs,
            h0,
            a_min,
            a_max,
            cross,
            size,
        } => LayerStackRecord::Planar(LayerStack {
            xs: floats(&xs),
            h0: f64::from_bits(h0),
            a_min: f64::from_bits(a_min),
            a_max: f64::from_bits(a_max),
            cross,
            size: [f64::from_bits(size[0]), f64::from_bits(size[1])],
        }),
        StackJson::Extruded {
            xs,
            h0,
            a_min,
            a_max,
            section,
        } => LayerStackRecord::Extruded(ExtrudedStack {
            xs: floats(&xs),
            h0: f64::from_bits(h0),
            a_min: f64::from_bits(a_min),
            a_max: f64::from_bits(a_max),
            section: Section {
                points: section
                    .points
                    .iter()
                    .map(|p| [f64::from_bits(p[0]), f64::from_bits(p[1])])
                    .collect(),
                cells: section.cells,
                patches: section.patches,
            },
        }),
    }
}

/// Encode a native mesh file. Refuses a file with neither mesh, node sets without a finite-volume mesh or with a member
/// out of range, and a solid block with a property or a shell orientation reference (not stored by format 1).
pub fn to_bytes(nm: &NativeMesh) -> Result<Vec<u8>> {
    let bad = |m: String| fail(format!("rcfd-mesh: {m}"));
    if nm.mesh.is_none() && nm.solid.is_none() {
        return bad("the file holds neither a finite-volume mesh nor a solid mesh".into());
    }
    let mut c = Container::new();
    for (name, bytes) in &nm.other {
        c.put(name, bytes.clone());
    }
    c.put(
        "meta",
        json(&Meta {
            format: FORMAT.into(),
            major: MAJOR,
            minor: MINOR,
        }),
    );
    match &nm.mesh {
        Some(m) => {
            c.put("fv/mesh", mesh_to_bytes(m));
            if !nm.node_sets.is_empty() {
                if let Err(e) = check_members(&nm.node_sets, m.n_points()) {
                    return bad(e);
                }
                let mut out = Vec::new();
                put_lists(&mut out, &nm.node_sets);
                c.put("fv/node_sets", out);
            }
        }
        None if !nm.node_sets.is_empty() => return bad("node sets without a finite-volume mesh".into()),
        None => {}
    }
    if let Some(s) = &nm.solid {
        match solid_to_bytes(s) {
            Ok(b) => c.put("solid", b),
            Err(e) => return bad(format!("solid mesh: {e}")),
        }
    }
    let p = &nm.provided;
    if let Some(l) = &p.lattice {
        c.put(
            "provided/lattice",
            json(&LatticeJson {
                coords: [bits(&l.coords[0]), bits(&l.coords[1]), bits(&l.coords[2])],
                axes: l.axes,
                max_level: l.max_level,
                patches: l.patches.to_vec(),
            }),
        );
    }
    if let Some(s) = &p.layer_stack {
        c.put("provided/layer_stack", json(&stack_json(s)));
    }
    if let Some(ib) = &p.interface_blocks {
        c.put(
            "provided/interface_blocks",
            json(&InterfaceJson {
                a_patch: ib.a_patch.clone(),
                b_patch: ib.b_patch.clone(),
            }),
        );
        c.put("provided/interface_blocks/a", mesh_to_bytes(&ib.a));
        c.put("provided/interface_blocks/b", mesh_to_bytes(&ib.b));
    }
    if !p.recipe_counts.is_empty() {
        c.put("provided/recipe_counts", json(&p.recipe_counts));
    }
    if let Some(r) = &nm.recipe {
        c.put(RECIPE, json(r));
    }
    Ok(c.to_bytes())
}

/// Walk the container frame and refuse a short file with the byte where it ends (ADR 0944 D5).
fn check_frame(b: &[u8], origin: &str) -> Result<()> {
    let len = b.len();
    let short = |what: String, need: usize, at: usize| -> Result<()> {
        fail(format!(
            "{origin}: truncated at byte {len}: {what} needs {need} bytes from byte {at}"
        ))
    };
    if len < 16 {
        return short("the container header".into(), 16, 0);
    }
    if &b[..8] != MAGIC {
        return fail(format!("{origin}: byte 0: not an rcfd container (bad magic)"));
    }
    let version = u32::from_le_bytes(b[8..12].try_into().expect("4 bytes"));
    if version == 0 || version > VERSION {
        return fail(format!(
            "{origin}: byte 8: container version {version} is not read by this build (it reads 1 to {VERSION})"
        ));
    }
    let n = u32::from_le_bytes(b[12..16].try_into().expect("4 bytes")) as usize;
    let mut pos = 16usize;
    for i in 0..n {
        let what = |name: Option<&str>| match name {
            Some(s) => format!("section {} of {n} ('{s}')", i + 1),
            None => format!("section {} of {n}", i + 1),
        };
        if len - pos < 4 {
            return short(format!("the name length of {}", what(None)), 4, pos);
        }
        let nl = u32::from_le_bytes(b[pos..pos + 4].try_into().expect("4 bytes")) as usize;
        pos += 4;
        if len - pos < nl {
            return short(format!("the name of {}", what(None)), nl, pos);
        }
        let name = String::from_utf8_lossy(&b[pos..pos + nl]).into_owned();
        pos += nl;
        if len - pos < 16 {
            return short(format!("the length and checksum of {}", what(Some(&name))), 16, pos);
        }
        let pl = u64::from_le_bytes(b[pos..pos + 8].try_into().expect("8 bytes"));
        pos += 16;
        if ((len - pos) as u64) < pl {
            return short(format!("the payload of {}", what(Some(&name))), pl as usize, pos);
        }
        pos += pl as usize;
    }
    Ok(())
}

/// Decode a native mesh file; `origin` (the path) begins every message.
pub fn from_bytes(b: &[u8], origin: &str) -> Result<NativeMesh> {
    from_bytes_keeping(b, origin, &mut None)
}

/// [`from_bytes`], keeping a mesh that `Mesh::validate` refuses in `failed` (`Mesh::from_topology_keeping`; ADR 1298 D4): the mesh of
/// `fv/mesh`, not a block of `provided/interface_blocks`.
pub fn from_bytes_keeping(b: &[u8], origin: &str, failed: &mut Option<MeshTopology>) -> Result<NativeMesh> {
    check_frame(b, origin)?;
    let c = Container::from_bytes(b).or_else(|e| fail(format!("{origin}: {e}")))?;
    let at = |section: &str, m: String| Error::Io(format!("{origin}: section '{section}': {m}"));
    let meta_bytes = c
        .get("meta")
        .ok_or_else(|| at("meta", "missing: not an rcfd mesh file".into()))?;
    let meta: serde_json::Value =
        serde_json::from_slice(meta_bytes).map_err(|e| at("meta", format!("not JSON ({e}): not an rcfd mesh file")))?;
    let format = meta.get("format").and_then(|v| v.as_str()).unwrap_or("");
    if format != FORMAT {
        return Err(at(
            "meta",
            format!("the container holds format '{format}', not '{FORMAT}': not an rcfd mesh file"),
        ));
    }
    let major = meta.get("major").and_then(|v| v.as_u64()).unwrap_or(0);
    if major > MAJOR as u64 {
        return Err(at(
            "meta",
            format!("rcfd-mesh major version {major} is newer than this build reads ({MAJOR})"),
        ));
    }
    if major == 0 {
        return Err(at("meta", "rcfd-mesh major version 0 is not a format version".into()));
    }
    let mut nm = NativeMesh::default();
    if let Some(m) = c.get("fv/mesh") {
        nm.mesh = Some(mesh_from_bytes_keeping(m, failed).map_err(|e| at("fv/mesh", e.to_string()))?);
    }
    if let Some(s) = c.get("fv/node_sets") {
        let sec = "fv/node_sets";
        let Some(m) = &nm.mesh else {
            return Err(at(sec, "node sets without a finite-volume mesh".into()));
        };
        let mut cur = Cur { b: s, pos: 0 };
        let sets = get_lists(&mut cur).map_err(|e| at(sec, e))?;
        cur.end().map_err(|e| at(sec, e))?;
        nm.node_sets = sets.into_iter().collect();
        check_members(&nm.node_sets, m.n_points()).map_err(|e| at(sec, e))?;
    }
    if let Some(s) = c.get("solid") {
        nm.solid = Some(solid_from_bytes(s).map_err(|e| at("solid", e))?);
    }
    if nm.mesh.is_none() && nm.solid.is_none() {
        return fail(format!(
            "{origin}: the file holds neither a finite-volume mesh nor a solid mesh"
        ));
    }
    if let Some(s) = c.get("provided/lattice") {
        let sec = "provided/lattice";
        nm.provided.lattice = Some(lattice_from_json(s).map_err(|e| at(sec, e))?);
    }
    if let Some(s) = c.get("provided/layer_stack") {
        let j: StackJson = serde_json::from_slice(s).map_err(|e| at("provided/layer_stack", e.to_string()))?;
        nm.provided.layer_stack = Some(stack_from_json(j));
    }
    if let Some(s) = c.get("provided/interface_blocks") {
        let sec = "provided/interface_blocks";
        let j: InterfaceJson = serde_json::from_slice(s).map_err(|e| at(sec, e.to_string()))?;
        let block = |name: &str| -> Result<Mesh> {
            let b = c.get(name).ok_or_else(|| at(name, "missing".into()))?;
            mesh_from_bytes(b).map_err(|e| at(name, e.to_string()))
        };
        nm.provided.interface_blocks = Some(InterfaceBlocks {
            a: block("provided/interface_blocks/a")?,
            a_patch: j.a_patch,
            b: block("provided/interface_blocks/b")?,
            b_patch: j.b_patch,
        });
    }
    if let Some(s) = c.get("provided/recipe_counts") {
        nm.provided.recipe_counts =
            serde_json::from_slice(s).map_err(|e| at("provided/recipe_counts", e.to_string()))?;
    }
    if let Some(s) = c.get(RECIPE) {
        nm.recipe = Some(serde_json::from_slice(s).map_err(|e| at(RECIPE, e.to_string()))?);
    }
    for name in c.names() {
        if !KNOWN.contains(&name) && name != RECIPE {
            nm.other.insert(name.to_string(), c.get(name).unwrap_or(&[]).to_vec());
        }
    }
    Ok(nm)
}

/// Write a native mesh file (temporary file, then rename).
pub fn write_file(path: impl AsRef<Path>, nm: &NativeMesh) -> Result<()> {
    let path = path.as_ref();
    let bytes = to_bytes(nm).or_else(|e| fail(format!("{}: {e}", path.display())))?;
    let tmp = path.with_extension("tmp-write");
    std::fs::write(&tmp, bytes)?;
    std::fs::rename(&tmp, path)?;
    Ok(())
}

/// Read a native mesh file.
pub fn read_file(path: impl AsRef<Path>) -> Result<NativeMesh> {
    read_file_keeping(path, &mut None)
}

/// [`read_file`], with `failed` as [`from_bytes_keeping`] fills it.
pub fn read_file_keeping(path: impl AsRef<Path>, failed: &mut Option<MeshTopology>) -> Result<NativeMesh> {
    let path = path.as_ref();
    let bytes = std::fs::read(path).or_else(|e| fail(format!("{}: {e}", path.display())))?;
    from_bytes_keeping(&bytes, &path.display().to_string(), failed)
}

/// Whether the file starts with the container magic. A file that cannot be opened or is shorter is not a match (its
/// reader then reports the problem as before).
pub fn has_magic(path: impl AsRef<Path>) -> bool {
    let mut head = [0u8; 8];
    std::fs::File::open(path)
        .and_then(|mut f| f.read_exact(&mut head))
        .is_ok()
        && &head == MAGIC
}

/// The recipe and the recipe counts of a native mesh file, read by seeking over every other section (F-1099, ADR 1343 D1),
/// so a large mesh is not loaded. `None` for a file that is not a native mesh file of a version this build reads, holds no
/// recipe, or whose sections do not read; [`read_file`] says why.
pub fn read_recipe(path: impl AsRef<Path>) -> Option<(serde_json::Value, BTreeMap<String, u64>)> {
    let s = read_sections(path.as_ref(), &["provided/recipe_counts", RECIPE], 1 << 24)?;
    let counts = match s.get("provided/recipe_counts") {
        Some(b) => serde_json::from_slice(b).ok()?,
        None => BTreeMap::new(),
    };
    Some((serde_json::from_slice(s.get(RECIPE)?).ok()?, counts))
}

/// The base lattice of a native mesh file, `Some(None)` where the file has none; read like [`read_recipe`], without loading
/// the mesh (F-1095, ADR 1364 D3).
pub fn read_lattice(path: impl AsRef<Path>) -> Option<Option<Lattice>> {
    let s = read_sections(path.as_ref(), &["provided/lattice"], 1 << 30)?;
    match s.get("provided/lattice") {
        Some(b) => lattice_from_json(b).ok().map(Some),
        None => Some(None),
    }
}

/// The lattice of the bytes of a section `provided/lattice`.
fn lattice_from_json(s: &[u8]) -> std::result::Result<Lattice, String> {
    let l: LatticeJson = serde_json::from_slice(s).map_err(|e| e.to_string())?;
    let patches: [(String, PatchKind); 6] = l
        .patches
        .try_into()
        .map_err(|p: Vec<_>| format!("{} patches, not 6", p.len()))?;
    Ok(Lattice {
        coords: [floats(&l.coords[0]), floats(&l.coords[1]), floats(&l.coords[2])],
        axes: l.axes,
        max_level: l.max_level,
        patches,
    })
}

/// The layer stack of a native mesh file and the bytes of its section [`LAYERING`], each `None` where the file has none; read
/// like [`read_recipe`], without loading the mesh (F-1094, ADR 1361 D3).
pub fn read_layer_stack(path: impl AsRef<Path>) -> Option<(Option<LayerStackRecord>, Option<Vec<u8>>)> {
    let mut s = read_sections(path.as_ref(), &["provided/layer_stack", LAYERING], 1 << 30)?;
    let stack = match s.get("provided/layer_stack") {
        Some(b) => Some(stack_from_json(serde_json::from_slice(b).ok()?)),
        None => None,
    };
    Some((stack, s.remove(LAYERING)))
}

/// The sections `names` that a native mesh file holds, read by seeking over every other one. `None` for a file that is not a
/// native mesh file of a version this build reads, and for a wanted section that is longer than `most` or damaged.
fn read_sections(path: &Path, names: &[&str], most: u64) -> Option<BTreeMap<String, Vec<u8>>> {
    /// The longest name read here.
    const MOST: u64 = 1 << 24;
    let mut f = std::io::BufReader::new(std::fs::File::open(path).ok()?);
    let mut head = [0u8; 16];
    f.read_exact(&mut head).ok()?;
    let version = u32::from_le_bytes(head[8..12].try_into().ok()?);
    if &head[..8] != MAGIC || version == 0 || version > VERSION {
        return None;
    }
    let mut out = BTreeMap::new();
    for _ in 0..u32::from_le_bytes(head[12..].try_into().ok()?) {
        let mut n = [0u8; 4];
        f.read_exact(&mut n).ok()?;
        let n = u32::from_le_bytes(n);
        if u64::from(n) > MOST {
            return None;
        }
        let mut name = vec![0u8; n as usize];
        f.read_exact(&mut name).ok()?;
        let (mut len, mut sum) = ([0u8; 8], [0u8; 8]);
        f.read_exact(&mut len).ok()?;
        f.read_exact(&mut sum).ok()?;
        let len = u64::from_le_bytes(len);
        let wanted = std::str::from_utf8(&name)
            .ok()
            .filter(|n| *n == "meta" || names.contains(n));
        let Some(name) = wanted else {
            f.seek_relative(i64::try_from(len).ok()?).ok()?;
            continue;
        };
        if len > most {
            return None;
        }
        let mut data = vec![0u8; len as usize];
        f.read_exact(&mut data).ok()?;
        if rcfd_core::hash::fnv64(&data) != u64::from_le_bytes(sum) {
            return None;
        }
        out.insert(name.to_string(), data);
    }
    let meta: serde_json::Value = serde_json::from_slice(out.get("meta")?).ok()?;
    let major = meta["major"].as_u64()?;
    if meta["format"] != FORMAT || major == 0 || major > u64::from(MAJOR) {
        return None;
    }
    Some(out)
}

/// The patches of a mesh, and its cell zones with their cell counts.
pub type Regions = (Vec<Patch>, Vec<(String, usize)>);

/// The patches of a native mesh file's finite-volume mesh, and its cell zones with their cell counts, read by seeking (F-1100,
/// ADR 1366 D6): they stand as JSON at the head of `fv/mesh`, so no point and no face is read, and the checksum of the section
/// is not tested. `None` for a file that [`read_recipe`] would not read, or without such a mesh.
pub fn read_regions(path: impl AsRef<Path>) -> Option<Regions> {
    #[derive(Deserialize)]
    struct ZoneHead {
        name: String,
        ids: Vec<serde::de::IgnoredAny>,
    }
    #[derive(Deserialize)]
    struct Head {
        patches: Vec<Patch>,
        cell_zones: Vec<ZoneHead>,
    }
    fn number(f: &mut impl Read) -> Option<u64> {
        let mut b = [0u8; 8];
        f.read_exact(&mut b).ok()?;
        Some(u64::from_le_bytes(b))
    }
    let mut f = std::io::BufReader::new(std::fs::File::open(path).ok()?);
    let mut head = [0u8; 16];
    f.read_exact(&mut head).ok()?;
    let version = u32::from_le_bytes(head[8..12].try_into().ok()?);
    if &head[..8] != MAGIC || version == 0 || version > VERSION {
        return None;
    }
    let (mut meta, mut regions) = (None, None);
    for _ in 0..u32::from_le_bytes(head[12..].try_into().ok()?) {
        let mut n = [0u8; 4];
        f.read_exact(&mut n).ok()?;
        let mut name = Vec::new();
        let n = u64::from(u32::from_le_bytes(n));
        if f.by_ref().take(n).read_to_end(&mut name).ok()? as u64 != n {
            return None;
        }
        let (len, _checksum) = (number(&mut f)?, number(&mut f)?);
        let mut read = 0;
        if name == b"meta" {
            meta = Some(serde_json::from_reader::<_, serde_json::Value>(f.by_ref().take(len)).ok()?);
            read = len;
        } else if name == b"fv/mesh" {
            let json = number(&mut f)?;
            read = json.checked_add(8).filter(|r| *r <= len)?;
            regions = Some(serde_json::from_reader::<_, Head>(f.by_ref().take(json)).ok()?);
        }
        f.seek_relative(i64::try_from(len - read).ok()?).ok()?;
    }
    let meta = meta?;
    let major = meta["major"].as_u64()?;
    if meta["format"] != FORMAT || major == 0 || major > u64::from(MAJOR) {
        return None;
    }
    let r = regions?;
    let zones = r.cell_zones.into_iter().map(|z| (z.name, z.ids.len())).collect();
    Some((r.patches, zones))
}

fn first_diff_bits(a: &[f64], b: &[f64]) -> Option<usize> {
    if a.len() != b.len() {
        return Some(a.len().min(b.len()));
    }
    a.iter().zip(b).position(|(x, y)| x.to_bits() != y.to_bits())
}

fn vec3s(v: &[[f64; 3]]) -> Vec<f64> {
    v.iter().flatten().copied().collect()
}

/// Every named difference between two finite-volume meshes, empty when they are equal bit for bit: content hash,
/// coordinates, faces, owners, neighbours, each patch (name, kind, start, size, periodic partner, the bits of its
/// rotation), zones and the derived geometry (ADR 0944 D7).
pub fn mesh_differences(a: &Mesh, b: &Mesh) -> Vec<String> {
    let mut out = Vec::new();
    if a.content_hash() != b.content_hash() {
        out.push(format!(
            "content_hash {:016x} != {:016x}",
            a.content_hash(),
            b.content_hash()
        ));
    }
    let (ta, tb) = (a.topology(), b.topology());
    if let Some(i) = first_diff_bits(&vec3s(&ta.points), &vec3s(&tb.points)) {
        out.push(format!("points: first difference at coordinate {i}"));
    }
    for (name, x, y) in [
        ("face_offsets", &ta.face_offsets, &tb.face_offsets),
        ("face_points", &ta.face_points, &tb.face_points),
        ("owner", &ta.owner, &tb.owner),
        ("neighbour", &ta.neighbour, &tb.neighbour),
    ] {
        if x != y {
            out.push(format!("{name} differ"));
        }
    }
    if ta.patches.len() != tb.patches.len() {
        out.push(format!("patches: {} != {}", ta.patches.len(), tb.patches.len()));
    }
    for (p, q) in ta.patches.iter().zip(&tb.patches) {
        if p.name != q.name || p.start != q.start || p.size != q.size {
            out.push(format!("patch '{}': name, start or size differ", p.name));
        }
        if p.kind != q.kind {
            out.push(format!("patch '{}': kind {:?} != {:?}", p.name, p.kind, q.kind));
        }
        if p.periodic_with != q.periodic_with {
            out.push(format!("patch '{}': periodic partner differs", p.name));
        }
        let rot = |r: &Option<rcfd_mesh::PeriodicRotation>| {
            r.map(|r| {
                let mut v = r.origin.to_vec();
                v.extend_from_slice(&r.axis);
                v.push(r.angle);
                v
            })
        };
        match (rot(&p.rotation), rot(&q.rotation)) {
            (None, None) => {}
            (Some(x), Some(y)) if first_diff_bits(&x, &y).is_none() => {}
            _ => out.push(format!("patch '{}': rotation differs", p.name)),
        }
    }
    if ta.cell_zones != tb.cell_zones {
        out.push("cell zones differ".into());
    }
    if ta.face_zones != tb.face_zones {
        out.push("face zones differ".into());
    }
    for (name, x, y) in [
        ("face centres", vec3s(a.face_centres()), vec3s(b.face_centres())),
        (
            "face area vectors",
            vec3s(a.face_area_vectors()),
            vec3s(b.face_area_vectors()),
        ),
        ("cell centres", vec3s(a.cell_centres()), vec3s(b.cell_centres())),
        ("cell volumes", a.cell_volumes().to_vec(), b.cell_volumes().to_vec()),
    ] {
        if let Some(i) = first_diff_bits(&x, &y) {
            out.push(format!("{name}: first difference at value {i}"));
        }
    }
    if a.n_cells() != b.n_cells() || (0..a.n_cells()).any(|c| a.cell_faces(c) != b.cell_faces(c)) {
        out.push("cell face lists differ".into());
    }
    out
}

/// Every named difference between two solid meshes, empty when they are equal bit for bit: node coordinates, blocks
/// (kind, connectivity, property, orientation), node, element and surface sets, and the derived geometry (element
/// volumes, `det J` at the nodes, the area vectors of the surface-set faces) (ADR 0944 D7).
pub fn solid_differences(a: &SolidMesh, b: &SolidMesh) -> Vec<String> {
    let mut out = Vec::new();
    if let Some(i) = first_diff_bits(&vec3s(a.nodes()), &vec3s(b.nodes())) {
        out.push(format!("nodes: first difference at coordinate {i}"));
    }
    if a.blocks().len() != b.blocks().len() {
        out.push(format!("blocks: {} != {}", a.blocks().len(), b.blocks().len()));
    }
    for (i, (x, y)) in a.blocks().iter().zip(b.blocks()).enumerate() {
        if x.kind() != y.kind() {
            out.push(format!("block {i}: kind {} != {}", x.kind().name(), y.kind().name()));
        }
        if x.connectivity() != y.connectivity() {
            out.push(format!("block {i}: connectivity differs"));
        }
        if x.property() != y.property() {
            out.push(format!("block {i}: property differs"));
        }
        let o = |v: Option<[f64; 3]>| v.map(|v| v.to_vec());
        match (o(x.shell_orientation()), o(y.shell_orientation())) {
            (None, None) => {}
            (Some(p), Some(q)) if first_diff_bits(&p, &q).is_none() => {}
            _ => out.push(format!("block {i}: shell orientation differs")),
        }
    }
    let names = |v: Vec<&str>| v.into_iter().map(String::from).collect::<Vec<_>>();
    if names(a.node_set_names().collect()) != names(b.node_set_names().collect())
        || a.node_set_names().any(|n| a.node_set(n) != b.node_set(n))
    {
        out.push("node sets differ".into());
    }
    if names(a.element_set_names().collect()) != names(b.element_set_names().collect())
        || a.element_set_names().any(|n| a.element_set(n) != b.element_set(n))
    {
        out.push("element sets differ".into());
    }
    if names(a.surface_set_names().collect()) != names(b.surface_set_names().collect())
        || a.surface_set_names().any(|n| a.surface_set(n) != b.surface_set(n))
    {
        out.push("surface sets differ".into());
    }
    if !out.is_empty() || a.n_elements() != b.n_elements() {
        if a.n_elements() != b.n_elements() {
            out.push(format!("elements: {} != {}", a.n_elements(), b.n_elements()));
        }
        return out;
    }
    let solid = |m: &SolidMesh, e: usize| m.element_kind(e).is_solid();
    let vol = |m: &SolidMesh| {
        (0..m.n_elements())
            .filter(|&e| solid(m, e))
            .map(|e| m.element_volume(e))
            .collect::<Vec<_>>()
    };
    if let Some(i) = first_diff_bits(&vol(a), &vol(b)) {
        out.push(format!("element volumes: first difference at value {i}"));
    }
    let jac = |m: &SolidMesh| {
        (0..m.n_elements())
            .filter(|&e| solid(m, e))
            .flat_map(|e| m.jacobians_at_nodes(e))
            .collect::<Vec<_>>()
    };
    if let Some(i) = first_diff_bits(&jac(a), &jac(b)) {
        out.push(format!("det J at the nodes: first difference at value {i}"));
    }
    let areas = |m: &SolidMesh| {
        m.surface_set_names()
            .flat_map(|n| m.surface_set(n).unwrap_or(&[]).to_vec())
            .filter(|f| solid(m, f.element))
            .flat_map(|f| m.face_area_vector(f))
            .collect::<Vec<_>>()
    };
    if let Some(i) = first_diff_bits(&areas(a), &areas(b)) {
        out.push(format!("surface-set face area vectors: first difference at value {i}"));
    }
    out
}
