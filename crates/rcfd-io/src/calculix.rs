//! CalculiX input deck (`.inp`) reader: nodes, C3D4 and C3D8 elements, node and element sets, element-face surfaces
//! (F-1037, ADR 0954).
//!
//! The format is that of the CalculiX ccx user manual, version 2.22 (G. Dhondt, 2024): section 7 (keywords, parameters,
//! blanks without significance, case insensitivity), section 5.1 (comment lines start with `**`), sections 7.49
//! `*ELEMENT`, 7.53 `*ELSET`, 7.95 `*NODE`, 7.100 `*NSET` and 7.128 `*SURFACE` (the face numbering of hexahedra and
//! tetrahedra), and Figures 57 and 62 (the node order of C3D8 and C3D4). ADR 0954 lists the places. No CalculiX code was
//! read.
//!
//! Element sets become cell zones, node sets named node sets of the [`Mesh`] and element-face surfaces patches (or face
//! zones where the faces are interior). F3D4 and DC3D4 are read as C3D4, and C3D8R, C3D8I, F3D8 and DC3D8 as C3D8, each
//! type with a note that the element formulation is not carried (F-1135, ADR 0959). Every other element type is refused
//! naming its type and line; every keyword, parameter or nodal surface that is not read is named in the notes.
//!
//! The 2D elements S3, CPS3, S4 and CPS4 (the ccx manual, section 7.49 and Figures 66 and 68: three or four corner nodes
//! in order around the element) are read as faces, not cells: each must be a face of a 3D element of the deck, and each
//! element set that holds them gives a surface group of its name (F-1136, ADR 0961).
//!
//! The opt-in entries [`read_str_with_prisms`] and [`read_file_with_prisms`] (F-1159, ADR 1087) also read C3D6 and C3D15
//! (the ccx manual, Figures 64 and 65, and the wedge face table of Figure 157) and give the finite-element mesh: Wedge6, or
//! Wedge15 with the deck's mid-edge nodes matched to their edges by geometry, as `gmsh_solid::read_file_with_prisms` does.
//! The default entries refuse C3D6 and C3D15 as before.

use crate::common::{build_mesh_keeping, cell_face_template, Shape, SurfaceGroup};
use rcfd_core::vec3::Vec3;
use rcfd_core::{Error, Result};
use rcfd_fem::convert::{from_mesh_with, project_mid_edge_nodes, ConvertOptions};
use rcfd_fem::wedge::upgrade_to_wedge15;
use rcfd_fem::{ElementKind, FemError, SolidMesh};
use rcfd_mesh::mesh::MeshTopology;
use rcfd_mesh::Mesh;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;

/// File extensions read with this reader (any letter case).
pub const EXTENSIONS: [&str; 1] = ["inp"];

/// The ccx manual, section 7.128: the nodes (1-based) of each face of a hexahedral element.
pub const HEX_FACES: [[usize; 4]; 6] = [
    [1, 2, 3, 4],
    [5, 8, 7, 6],
    [1, 5, 6, 2],
    [2, 6, 7, 3],
    [3, 7, 8, 4],
    [4, 8, 5, 1],
];
/// The ccx manual, section 7.128: the nodes (1-based) of each face of a tetrahedral element.
pub const TET_FACES: [[usize; 3]; 4] = [[1, 2, 3], [1, 4, 2], [2, 4, 3], [3, 4, 1]];

/// A set or surface as read: its name and its number of members (elements, nodes or faces).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entity {
    /// The name, as written in its first definition.
    pub name: String,
    /// Members in the deck.
    pub count: usize,
}

/// What a read found besides the mesh.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CalculixReport {
    /// Nodes defined in the deck.
    pub nodes: usize,
    /// Elements defined in the deck.
    pub elements: usize,
    /// Element sets, in order of first definition.
    pub element_sets: Vec<Entity>,
    /// Node sets, in order of first definition.
    pub node_sets: Vec<Entity>,
    /// Element-face surfaces, in file order.
    pub surfaces: Vec<Entity>,
    /// Non-fatal notes: what was not read, dropped or skipped.
    pub notes: Vec<String>,
}

/// True for a file this reader takes: one whose extension is `.inp` (any letter case).
pub fn claims(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| EXTENSIONS.iter().any(|x| e.eq_ignore_ascii_case(x)))
}

/// Read a CalculiX input deck.
pub fn read_file(path: impl AsRef<Path>) -> Result<Mesh> {
    read_file_with_report(path).map(|(m, _)| m)
}

/// Read a CalculiX input deck, with the report.
pub fn read_file_with_report(path: impl AsRef<Path>) -> Result<(Mesh, CalculixReport)> {
    read_file_keeping(path, &mut None)
}

/// [`read_file_with_report`], keeping a mesh that `Mesh::validate` refuses in `failed` (`Mesh::from_topology_keeping`; ADR 1298 D4).
pub fn read_file_keeping(path: impl AsRef<Path>, failed: &mut Option<MeshTopology>) -> Result<(Mesh, CalculixReport)> {
    let bytes = std::fs::read(path)?;
    let text = String::from_utf8(bytes).map_err(|e| Error::Io(format!("calculix: the deck is not UTF-8 text: {e}")))?;
    read(&text, false, failed).map(|(m, r, _)| (m, r))
}

/// Read a CalculiX input deck from its text.
pub fn read_str(text: &str) -> Result<Mesh> {
    read_str_with_report(text).map(|(m, _)| m)
}

/// Read a CalculiX input deck into a finite-element mesh, C3D6 and C3D15 read as Wedge6 and Wedge15 (ADR 1087): opt-in.
pub fn read_file_with_prisms(path: impl AsRef<Path>) -> Result<(SolidMesh, CalculixReport)> {
    let bytes = std::fs::read(path)?;
    let text = String::from_utf8(bytes).map_err(|e| Error::Io(format!("calculix: the deck is not UTF-8 text: {e}")))?;
    read_str_with_prisms(&text)
}

fn bad<T>(line: usize, msg: impl Into<String>) -> Result<T> {
    Err(Error::Io(format!("calculix: line {line}: {}", msg.into())))
}

/// The keyword being read and the state of its data lines.
enum Block {
    /// Data lines of a keyword that is not read.
    Skip,
    Node {
        nset: Option<String>,
    },
    Element {
        /// `None` for a 2D element read as a face (ADR 0961).
        shape: Option<Shape>,
        n: usize,
        /// The line of the `*ELEMENT` keyword.
        key_line: usize,
        /// The type as read, upper case.
        ty: String,
        elset: Option<String>,
        /// Entries of an element not yet complete, and the line it started on.
        partial: Vec<String>,
        start: usize,
    },
    Set {
        node: bool,
        key: String,
        generate: bool,
    },
    Surface {
        index: usize,
    },
}

/// A named set: its name as first written and its members (node or element numbers) in order of entry.
struct NamedSet {
    name: String,
    line: usize,
    members: Vec<i64>,
}

#[derive(Default)]
struct Sets {
    order: Vec<String>,
    map: HashMap<String, NamedSet>,
}

impl Sets {
    /// The set of this name (compared in upper case), created when it does not exist.
    fn open(&mut self, name: &str, line: usize) -> String {
        let key = name.to_ascii_uppercase();
        if !self.map.contains_key(&key) {
            self.order.push(key.clone());
            self.map.insert(
                key.clone(),
                NamedSet {
                    name: name.to_string(),
                    line,
                    members: Vec::new(),
                },
            );
        }
        key
    }

    fn get(&self, name: &str) -> Option<&NamedSet> {
        self.map.get(&name.to_ascii_uppercase())
    }

    fn push(&mut self, key: &str, v: i64) {
        if let Some(s) = self.map.get_mut(key) {
            s.members.push(v);
        }
    }
}

struct Surface {
    name: String,
    line: usize,
    /// (element number, face label k, line)
    faces: Vec<(i64, usize, usize)>,
}

struct Element {
    number: i64,
    /// `None` for a 2D element read as a face (ADR 0961).
    shape: Option<Shape>,
    /// The line of its `*ELEMENT` keyword.
    key_line: usize,
    /// The type as read, upper case.
    ty: String,
    nodes: Vec<i64>,
    line: usize,
}

/// One keyword line: the keyword in upper case without blanks, its name for messages, and its parameters
/// (upper-case name, value as written).
struct Keyword {
    key: String,
    shown: String,
    params: Vec<(String, Option<String>)>,
}

fn parse_keyword(raw: &str) -> Keyword {
    let body = raw.trim_start().trim_start_matches('*');
    let first = body.split(',').next().unwrap_or_default();
    let shown = format!(
        "*{}",
        first
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .to_ascii_uppercase()
    );
    let compact: String = body.chars().filter(|c| !c.is_whitespace()).collect();
    let mut parts = compact.split(',');
    let key = parts.next().unwrap_or_default().to_ascii_uppercase();
    let params = parts
        .filter(|p| !p.is_empty())
        .map(|p| match p.split_once('=') {
            Some((n, v)) => (n.to_ascii_uppercase(), Some(v.to_string())),
            None => (p.to_ascii_uppercase(), None),
        })
        .collect();
    Keyword { key, shown, params }
}

/// The entries of a data line: blanks removed, split at commas, empty entries dropped.
fn entries(raw: &str) -> Vec<String> {
    let compact: String = raw.chars().filter(|c| !c.is_whitespace()).collect();
    compact
        .split(',')
        .filter(|e| !e.is_empty())
        .map(str::to_string)
        .collect()
}

/// The element types read (ADR 0954, ADR 0959): the shape, its node count and, for the types the ccx manual gives the
/// node order and faces of C3D4 or C3D8 (sections 6.2.1, 6.2.2, 6.2.3, 6.2.6 and 7.49), that linear name.
fn element_type(ty: &str) -> Option<(Shape, usize, Option<&'static str>)> {
    match ty {
        "C3D4" => Some((Shape::Tet, 4, None)),
        "C3D8" => Some((Shape::Hex, 8, None)),
        "F3D4" | "DC3D4" => Some((Shape::Tet, 4, Some("C3D4"))),
        "C3D8R" | "C3D8I" | "F3D8" | "DC3D8" => Some((Shape::Hex, 8, Some("C3D8"))),
        _ => None,
    }
}

/// The wedge types of the opt-in path (ADR 1087 D2): their node count. The ccx manual, section 7.49, Figures 64 and 65.
fn wedge_type(ty: &str) -> Option<usize> {
    match ty {
        "C3D6" => Some(6),
        "C3D15" => Some(15),
        _ => None,
    }
}

/// The ccx manual, section 6.11, Figure 157 and the list below it (page 391): the corner nodes (1-based) of each face of a
/// wedge element, read on the opt-in path only (ADR 1087 D3).
pub const WEDGE_FACES: [&[usize]; 5] = [&[1, 2, 3], &[4, 5, 6], &[1, 2, 5, 4], &[2, 3, 6, 5], &[3, 1, 4, 6]];
/// The 2D element types read as faces (ADR 0961 D1): their node count. The ccx manual, section 7.49 (S3, S4, CPS3,
/// CPS4) and Figures 66 and 68 (the corner nodes in order around the element).
fn face_type(ty: &str) -> Option<usize> {
    match ty {
        "S3" | "CPS3" => Some(3),
        "S4" | "CPS4" => Some(4),
        _ => None,
    }
}

fn int(e: &str, line: usize, what: &str) -> Result<i64> {
    e.parse::<i64>()
        .or_else(|_| bad(line, format!("{what} '{e}' is not an integer")))
}

/// Read a CalculiX input deck from its text, with the report (ADR 0954).
pub fn read_str_with_report(text: &str) -> Result<(Mesh, CalculixReport)> {
    read(text, false, &mut None).map(|(m, r, _)| (m, r))
}

/// What the opt-in path keeps of the deck for its solid mesh (ADR 1087 D4): each 3D element in cell order (number, line,
/// type, deck nodes), the deck's node coordinates and the point of each corner node.
#[derive(Default)]
struct Deck {
    cells: Vec<(i64, usize, String, Vec<i64>)>,
    coords: HashMap<i64, Vec3>,
    remap: HashMap<i64, usize>,
}

/// The parse; `prisms` is `false` on every default entry, which then run the code of ADR 0954, 0959 and 0961 unchanged.
fn read(text: &str, prisms: bool, failed: &mut Option<MeshTopology>) -> Result<(Mesh, CalculixReport, Deck)> {
    let mut report = CalculixReport::default();
    let mut coords: HashMap<i64, Vec3> = HashMap::new();
    let mut elements: Vec<Element> = Vec::new();
    let mut element_index: HashMap<i64, usize> = HashMap::new();
    let mut nsets = Sets::default();
    let mut elsets = Sets::default();
    let mut surfaces: Vec<Surface> = Vec::new();
    // keywords not read: shown name and the lines where it appears, in order of first appearance
    let mut skipped: Vec<(String, Vec<usize>)> = Vec::new();
    let mut params_not_read: Vec<String> = Vec::new();
    let mut nodal_surfaces: Vec<String> = Vec::new();
    // types read as the linear shapes (ADR 0959 F2): type, linear name, *ELEMENT lines, in order of first appearance
    let mut same_shape: Vec<(String, &'static str, Vec<usize>)> = Vec::new();
    // types read as faces (ADR 0961 D6): type, *ELEMENT lines, in order of first appearance
    let mut face_types: Vec<(String, Vec<usize>)> = Vec::new();
    // element sets named by an *ELSET keyword line (upper case), ADR 0961 D4
    let mut elset_keyword: HashSet<String> = HashSet::new();
    let mut block: Option<Block> = None;

    for (i, raw) in text.lines().enumerate() {
        let line = i + 1;
        let t = raw.trim_start();
        if t.is_empty() || t.trim().is_empty() || t.starts_with("**") {
            continue;
        }
        if t.starts_with('*') {
            if let Some(Block::Element { partial, start, .. }) = &block {
                if !partial.is_empty() {
                    return bad(*start, "the element is incomplete before the next keyword");
                }
            }
            let kw = parse_keyword(t);
            let mut used: Vec<&str> = Vec::new();
            let param = |name: &str| -> Option<Option<String>> {
                kw.params.iter().find(|(n, _)| n == name).map(|(_, v)| v.clone())
            };
            let value = |name: &str| -> Option<String> { param(name).flatten().filter(|v| !v.is_empty()) };
            block = Some(match kw.key.as_str() {
                "NODE" => {
                    used.push("NSET");
                    let nset = value("NSET").map(|n| nsets.open(&n, line));
                    Block::Node { nset }
                }
                "ELEMENT" => {
                    used.extend(["TYPE", "ELSET"]);
                    let Some(ty) = value("TYPE") else {
                        return bad(line, "*ELEMENT without the parameter TYPE");
                    };
                    let upper = ty.to_ascii_uppercase();
                    let wedge = if prisms { wedge_type(&upper) } else { None };
                    let (shape, n) = match wedge.map(|n| (Shape::Prism, n, None)).or_else(|| element_type(&upper)) {
                        Some((shape, n, linear)) => {
                            if let Some(lin) = linear {
                                match same_shape.iter_mut().find(|(t, _, _)| *t == upper) {
                                    Some((_, _, lines)) => lines.push(line),
                                    None => same_shape.push((upper.clone(), lin, vec![line])),
                                }
                            }
                            (Some(shape), n)
                        }
                        None => {
                            let Some(n) = face_type(&upper) else {
                                if prisms {
                                    return bad(
                                        line,
                                        format!(
                                            "*ELEMENT TYPE={ty} is not read (C3D4, C3D6, C3D8 and C3D15 only, and F3D4, \
                                             DC3D4, C3D8R, C3D8I, F3D8 and DC3D8 read as them)"
                                        ),
                                    );
                                }
                                return bad(
                                    line,
                                    format!(
                                        "*ELEMENT TYPE={ty} is not read (C3D4 and C3D8 only, and F3D4, DC3D4, C3D8R, \
                                         C3D8I, F3D8 and DC3D8 read as them)"
                                    ),
                                );
                            };
                            match face_types.iter_mut().find(|(t, _)| *t == upper) {
                                Some((_, lines)) => lines.push(line),
                                None => face_types.push((upper.clone(), vec![line])),
                            }
                            (None, n)
                        }
                    };
                    let elset = value("ELSET").map(|n| elsets.open(&n, line));
                    Block::Element {
                        shape,
                        n,
                        key_line: line,
                        ty: upper,
                        elset,
                        partial: Vec::new(),
                        start: line,
                    }
                }
                "NSET" | "ELSET" => {
                    let node = kw.key == "NSET";
                    let pname = if node { "NSET" } else { "ELSET" };
                    used.extend([pname, "GENERATE"]);
                    let Some(name) = value(pname) else {
                        return bad(line, format!("{} without the parameter {pname}", kw.shown));
                    };
                    let key = if node {
                        nsets.open(&name, line)
                    } else {
                        let key = elsets.open(&name, line);
                        elset_keyword.insert(key.clone());
                        key
                    };
                    Block::Set {
                        node,
                        key,
                        generate: param("GENERATE").is_some(),
                    }
                }
                "SURFACE" => {
                    used.extend(["NAME", "TYPE"]);
                    let Some(name) = value("NAME") else {
                        return bad(line, "*SURFACE without the parameter NAME");
                    };
                    let ty = value("TYPE").unwrap_or_else(|| "ELEMENT".into()).to_ascii_uppercase();
                    match ty.as_str() {
                        "ELEMENT" => {
                            if surfaces.iter().any(|s| s.name.eq_ignore_ascii_case(&name)) {
                                return bad(line, format!("*SURFACE '{name}' is defined twice"));
                            }
                            surfaces.push(Surface {
                                name,
                                line,
                                faces: Vec::new(),
                            });
                            Block::Surface {
                                index: surfaces.len() - 1,
                            }
                        }
                        "NODE" => {
                            nodal_surfaces.push(format!("{name} (line {line})"));
                            Block::Skip
                        }
                        _ => return bad(line, format!("*SURFACE TYPE={ty} is neither ELEMENT nor NODE")),
                    }
                }
                _ => {
                    match skipped.iter_mut().find(|(k, _)| *k == kw.shown) {
                        Some((_, lines)) => lines.push(line),
                        None => skipped.push((kw.shown.clone(), vec![line])),
                    }
                    Block::Skip
                }
            });
            if !matches!(block, Some(Block::Skip)) {
                for (n, _) in &kw.params {
                    if !used.contains(&n.as_str()) {
                        params_not_read.push(format!("{n} of {} (line {line})", kw.shown));
                    }
                }
            }
            continue;
        }
        // a data line
        let Some(b) = block.as_mut() else {
            return bad(line, "a data line before the first keyword");
        };
        let ent = entries(t);
        if ent.is_empty() {
            continue;
        }
        match b {
            Block::Skip => {}
            Block::Node { nset } => {
                if ent.len() != 4 {
                    return bad(
                        line,
                        format!(
                            "a *NODE line holds a node number and three coordinates, not {} entries",
                            ent.len()
                        ),
                    );
                }
                let id = int(&ent[0], line, "node number")?;
                if id < 1 {
                    return bad(line, format!("node number {id} is below 1"));
                }
                let mut p = [0.0; 3];
                for k in 0..3 {
                    p[k] = ent[k + 1]
                        .parse::<f64>()
                        .or_else(|_| bad(line, format!("coordinate '{}' is not a number", ent[k + 1])))?;
                }
                if coords.insert(id, p).is_some() {
                    return bad(line, format!("node {id} is defined twice"));
                }
                report.nodes += 1;
                if let Some(k) = nset {
                    nsets.push(k, id);
                }
            }
            Block::Element {
                shape,
                n,
                key_line,
                ty,
                elset,
                partial,
                start,
            } => {
                if partial.is_empty() {
                    *start = line;
                }
                partial.extend(ent);
                if partial.len() > *n + 1 {
                    return bad(
                        line,
                        format!(
                            "the element has {} entries; an element number and {n} node numbers expected",
                            partial.len()
                        ),
                    );
                }
                if partial.len() == *n + 1 {
                    let number = int(&partial[0], *start, "element number")?;
                    let mut nodes = Vec::with_capacity(*n);
                    for e in &partial[1..] {
                        nodes.push(int(e, *start, "node number")?);
                    }
                    if element_index.insert(number, elements.len()).is_some() {
                        return bad(*start, format!("element {number} is defined twice"));
                    }
                    elements.push(Element {
                        number,
                        shape: *shape,
                        key_line: *key_line,
                        ty: ty.clone(),
                        nodes,
                        line: *start,
                    });
                    report.elements += 1;
                    if let Some(k) = elset {
                        elsets.push(k, number);
                    }
                    partial.clear();
                }
            }
            Block::Set { node, key, generate } => {
                let sets = if *node { &mut nsets } else { &mut elsets };
                if *generate {
                    if ent.len() < 2 || ent.len() > 3 {
                        return bad(line, "a GENERATE line holds first, last and an optional increment");
                    }
                    let first = int(&ent[0], line, "first")?;
                    let last = int(&ent[1], line, "last")?;
                    let step = if ent.len() == 3 {
                        int(&ent[2], line, "increment")?
                    } else {
                        1
                    };
                    if step < 1 || last < first {
                        return bad(
                            line,
                            format!("GENERATE {first}, {last}, {step}: the increment must be at least 1 and last at least first"),
                        );
                    }
                    let mut v = first;
                    while v <= last {
                        sets.push(key, v);
                        v += step;
                    }
                } else {
                    for e in &ent {
                        match e.parse::<i64>() {
                            Ok(v) => sets.push(key, v),
                            Err(_) => {
                                let what = if *node { "node set" } else { "element set" };
                                let Some(other) = sets.get(e) else {
                                    return bad(line, format!("{what} '{e}' is not defined before this line"));
                                };
                                let members = other.members.clone();
                                for v in members {
                                    sets.push(key, v);
                                }
                            }
                        }
                    }
                }
            }
            Block::Surface { index } => {
                if ent.len() != 2 {
                    return bad(line, "a *SURFACE line holds an element or element set and a face label");
                }
                let label = ent[1].to_ascii_uppercase();
                let k = label
                    .strip_prefix('S')
                    .and_then(|d| d.parse::<usize>().ok())
                    .filter(|&k| k >= 1);
                let Some(k) = k else {
                    return bad(line, format!("face label '{}' is not S1, S2, ...", ent[1]));
                };
                let surf = &mut surfaces[*index];
                match ent[0].parse::<i64>() {
                    Ok(e) => surf.faces.push((e, k, line)),
                    Err(_) => {
                        let Some(set) = elsets.get(&ent[0]) else {
                            return bad(
                                line,
                                format!("element set '{}' is not defined before this line", ent[0]),
                            );
                        };
                        for &e in &set.members {
                            surf.faces.push((e, k, line));
                        }
                    }
                }
            }
        }
    }
    if let Some(Block::Element { partial, start, .. }) = &block {
        if !partial.is_empty() {
            return bad(*start, "the element is incomplete at the end of the deck");
        }
    }
    if elements.is_empty() {
        if prisms {
            return Err(Error::Io(
                "calculix: the deck defines no C3D4, C3D6, C3D8 or C3D15 element".into(),
            ));
        }
        return Err(Error::Io("calculix: the deck defines no C3D4 or C3D8 element".into()));
    }

    // points renumbered in order of first use by the elements, as the Gmsh and Exodus readers do (ADR 0954 D5)
    let mut remap: HashMap<i64, usize> = HashMap::new();
    let mut points: Vec<Vec3> = Vec::new();
    let mut local: Vec<Vec<usize>> = Vec::with_capacity(elements.len());
    let mut cells: Vec<Vec<Vec<usize>>> = Vec::with_capacity(elements.len());
    // the cell number of each element; `None` for a 2D element (ADR 0961 D5)
    let mut cell_of: Vec<Option<usize>> = Vec::with_capacity(elements.len());
    // the mid-edge nodes of C3D15 elements (opt-in path only, ADR 1087 D2)
    let mut mid_nodes: HashSet<i64> = HashSet::new();
    let mut deck = Deck::default();
    for el in &elements {
        let Some(shape) = el.shape else {
            cell_of.push(None);
            continue;
        };
        cell_of.push(Some(cells.len()));
        // a C3D15's corners are its first six nodes (ADR 1087 D2); its mid-edge nodes are not points of the flow mesh
        let nc = if shape == Shape::Prism { 6 } else { el.nodes.len() };
        for &n in &el.nodes[nc..] {
            if !coords.contains_key(&n) {
                return bad(
                    el.line,
                    format!("element {} names node {n}, which is not defined", el.number),
                );
            }
            mid_nodes.insert(n);
        }
        if prisms {
            deck.cells.push((el.number, el.line, el.ty.clone(), el.nodes.clone()));
        }
        let mut nodes = Vec::with_capacity(nc);
        for &n in &el.nodes[..nc] {
            let p = match remap.get(&n) {
                Some(&p) => p,
                None => {
                    let Some(&c) = coords.get(&n) else {
                        return bad(
                            el.line,
                            format!("element {} names node {n}, which is not defined", el.number),
                        );
                    };
                    points.push(c);
                    remap.insert(n, points.len() - 1);
                    points.len() - 1
                }
            };
            nodes.push(p);
        }
        let tpl = cell_face_template(nodes.len(), shape).expect("C3D4, C3D6 or C3D8");
        cells.push(tpl.iter().map(|f| f.iter().map(|&i| nodes[i]).collect()).collect());
        local.push(nodes);
    }
    // the 2D elements: each a face of a 3D element (ADR 0961 D3), its face the loop of its points
    let sorted = |f: &[usize]| -> Vec<usize> {
        let mut k = f.to_vec();
        k.sort_unstable();
        k
    };
    let cell_faces: HashSet<Vec<usize>> = cells.iter().flatten().map(|f| sorted(f)).collect();
    let mut face_of: HashMap<usize, Vec<usize>> = HashMap::new();
    for (idx, el) in elements.iter().enumerate() {
        if el.shape.is_some() {
            continue;
        }
        let mut lp = Vec::with_capacity(el.nodes.len());
        for &n in &el.nodes {
            if !coords.contains_key(&n) {
                return bad(
                    el.line,
                    format!("element {} names node {n}, which is not defined", el.number),
                );
            }
            if let Some(&p) = remap.get(&n) {
                lp.push(p);
            }
        }
        if lp.len() != el.nodes.len() || !cell_faces.contains(&sorted(&lp)) {
            return bad(
                el.line,
                format!(
                    "element {} (*ELEMENT TYPE={}, line {}) is no face of a 3D element of the deck",
                    el.number, el.ty, el.key_line
                ),
            );
        }
        face_of.insert(idx, lp);
    }
    // the types read as the linear shapes, each with its note (ADR 0959 F2), before the other notes
    for (ty, lin, lines) in &same_shape {
        let count = elements.iter().filter(|el| el.ty == *ty).count();
        let word = if *lin == "C3D4" { "tetrahedra" } else { "hexahedra" };
        let l: Vec<String> = lines.iter().map(|x| x.to_string()).collect();
        let at = if lines.len() == 1 {
            format!("line {}", l[0])
        } else {
            format!("lines {}", l.join(", "))
        };
        report.notes.push(format!(
            "elements of TYPE={ty} read as linear {word} ({lin}); the element formulation is not carried ({count} \
             elements, {at})"
        ));
    }
    // the types read as faces, each with its note (ADR 0961 D6)
    for (ty, lines) in &face_types {
        let count = elements.iter().filter(|el| el.ty == *ty).count();
        let l: Vec<String> = lines.iter().map(|x| x.to_string()).collect();
        let at = if lines.len() == 1 {
            format!("line {}", l[0])
        } else {
            format!("lines {}", l.join(", "))
        };
        report.notes.push(format!(
            "elements of TYPE={ty} read as faces of the 3D elements, not as cells ({count} elements, {at})"
        ));
    }
    let unused = coords.len() - points.len() - mid_nodes.iter().filter(|n| !remap.contains_key(n)).count();
    if unused > 0 {
        report.notes.push(format!("{unused} nodes used by no element dropped"));
    }

    // element-face surfaces (the ccx manual, section 7.128)
    let mut groups = Vec::new();
    for s in &surfaces {
        let mut faces = Vec::with_capacity(s.faces.len());
        for &(e, k, line) in &s.faces {
            let Some(&idx) = element_index.get(&e) else {
                return bad(
                    line,
                    format!("*SURFACE '{}' names element {e}, which is not defined", s.name),
                );
            };
            let el = &elements[idx];
            let face: &[usize] = match (el.shape, k) {
                (Some(Shape::Tet), 1..=4) => &TET_FACES[k - 1],
                (Some(Shape::Hex), 1..=6) => &HEX_FACES[k - 1],
                (Some(Shape::Prism), 1..=5) => WEDGE_FACES[k - 1],
                _ => {
                    return bad(
                        line,
                        format!(
                            "*SURFACE '{}': face S{k} of element {e} ({}) does not exist",
                            s.name, el.ty
                        ),
                    );
                }
            };
            let c = cell_of[idx].expect("a 3D element");
            faces.push(face.iter().map(|&l| local[c][l - 1]).collect::<Vec<usize>>());
        }
        report.surfaces.push(Entity {
            name: s.name.clone(),
            count: faces.len(),
        });
        if faces.is_empty() {
            report
                .notes
                .push(format!("surface '{}' (line {}) has no faces; skipped", s.name, s.line));
            continue;
        }
        groups.push(SurfaceGroup {
            name: s.name.clone(),
            faces,
            kind: None,
        });
    }

    // element sets: cell zones in name order (ADR 0954 D5); the 2D members of a set its surface group (ADR 0961 D4)
    let mut zones: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    // (named by an *ELSET keyword, name, line, 2D element indices)
    let mut sets2d: Vec<(bool, String, usize, Vec<usize>)> = Vec::new();
    let mut in_a_set: HashSet<usize> = HashSet::new();
    for key in &elsets.order {
        let s = &elsets.map[key];
        let mut cells_of = Vec::with_capacity(s.members.len());
        let mut faces_of = Vec::new();
        for &e in &s.members {
            let Some(&idx) = element_index.get(&e) else {
                return bad(
                    s.line,
                    format!("element set '{}' names element {e}, which is not defined", s.name),
                );
            };
            in_a_set.insert(idx);
            match cell_of[idx] {
                Some(c) => cells_of.push(c),
                None => faces_of.push(idx),
            }
        }
        cells_of.sort_unstable();
        cells_of.dedup();
        report.element_sets.push(Entity {
            name: s.name.clone(),
            count: s.members.len(),
        });
        if !faces_of.is_empty() {
            if let Some(su) = surfaces.iter().find(|su| su.name.eq_ignore_ascii_case(&s.name)) {
                return bad(
                    s.line,
                    format!(
                        "element set '{}' of 2D elements has the name of *SURFACE '{}'",
                        s.name, su.name
                    ),
                );
            }
            if !cells_of.is_empty() {
                report.notes.push(format!(
                    "element set '{}' holds 3D and 2D elements: a cell zone and a surface group",
                    s.name
                ));
            }
            sets2d.push((elset_keyword.contains(key), s.name.clone(), s.line, faces_of));
            if cells_of.is_empty() {
                continue;
            }
        }
        if cells_of.is_empty() {
            report.notes.push(format!(
                "element set '{}' (line {}) has no elements; skipped",
                s.name, s.line
            ));
            continue;
        }
        zones.insert(s.name.clone(), cells_of);
    }

    // surface groups of the 2D elements: the sets of an *ELSET line first, then the others, each in order of first
    // definition; a face in an earlier set is left out of a later one (ADR 0961 D4)
    sets2d.sort_by_key(|g| !g.0);
    let mut claimed: HashSet<Vec<usize>> = HashSet::new();
    for (_, name, line, members) in &sets2d {
        let mut faces = Vec::new();
        for idx in members {
            let lp = &face_of[idx];
            if claimed.insert(sorted(lp)) {
                faces.push(lp.clone());
            }
        }
        if faces.is_empty() {
            report.notes.push(format!(
                "element set '{name}' (line {line}): its faces are in element sets read before it; no surface group"
            ));
            continue;
        }
        groups.push(SurfaceGroup {
            name: name.clone(),
            faces,
            kind: None,
        });
    }
    let unnamed = face_of.keys().filter(|i| !in_a_set.contains(i)).count();
    if unnamed > 0 {
        report.notes.push(format!(
            "{unnamed} 2D elements in no element set; their faces are not named"
        ));
    }

    // node sets, in order of first definition
    let mut node_sets = Vec::new();
    for key in &nsets.order {
        let s = &nsets.map[key];
        let mut kept = Vec::with_capacity(s.members.len());
        let mut dropped = 0usize;
        for &n in &s.members {
            if !coords.contains_key(&n) {
                return bad(
                    s.line,
                    format!("node set '{}' names node {n}, which is not defined", s.name),
                );
            }
            if mid_nodes.contains(&n) && !remap.contains_key(&n) {
                return bad(
                    s.line,
                    format!(
                        "node set '{}' names node {n}, a mid-edge node of a C3D15 element; node sets of mid-edge nodes \
                         are not read (ADR 1087)",
                        s.name
                    ),
                );
            }
            match remap.get(&n) {
                Some(&p) => kept.push(p),
                None => dropped += 1,
            }
        }
        report.node_sets.push(Entity {
            name: s.name.clone(),
            count: s.members.len(),
        });
        if dropped > 0 {
            report.notes.push(format!(
                "node set '{}': {dropped} nodes used by no element dropped",
                s.name
            ));
        }
        if kept.is_empty() {
            report
                .notes
                .push(format!("node set '{}' (line {}) has no nodes; skipped", s.name, s.line));
            continue;
        }
        node_sets.push((s.name.clone(), kept));
    }

    let mut mesh = build_mesh_keeping(points, cells, groups, zones.into_iter().collect(), failed)?;
    report.notes.extend(mesh.lost_faces().iter().map(|l| l.say(None)));
    for (name, ids) in node_sets {
        mesh.add_node_set(&name, ids)?;
    }
    if !skipped.is_empty() {
        let list: Vec<String> = skipped
            .iter()
            .map(|(k, lines)| {
                let l: Vec<String> = lines.iter().map(|x| x.to_string()).collect();
                if lines.len() == 1 {
                    format!("{k} (line {})", l[0])
                } else {
                    format!("{k} (lines {})", l.join(", "))
                }
            })
            .collect();
        report.notes.push(format!("keywords not read: {}", list.join(", ")));
    }
    if !params_not_read.is_empty() {
        report
            .notes
            .push(format!("parameters not read: {}", params_not_read.join(", ")));
    }
    if !nodal_surfaces.is_empty() {
        report
            .notes
            .push(format!("surfaces of TYPE=NODE not read: {}", nodal_surfaces.join(", ")));
    }
    if prisms {
        deck.coords = coords;
        deck.remap = remap;
    }
    Ok((mesh, report, deck))
}

// A refusal of `rcfd-fem`, its message unchanged.
fn fem(e: FemError) -> Error {
    Error::Io(e.to_string())
}

fn d2(a: Vec3, b: Vec3) -> f64 {
    (0..3).map(|i| (a[i] - b[i]) * (a[i] - b[i])).sum()
}

/// Read a CalculiX input deck from its text into a finite-element mesh, C3D6 and C3D15 read as Wedge6 and Wedge15 (ADR
/// 1087 D4): opt-in. The flow mesh of the parse is converted by `from_mesh_with` with prisms; with C3D15 elements (every 3D
/// element one) the Wedge6 mesh is upgraded to Wedge15 and each edge takes the element's mid-edge node nearest to its
/// midpoint (ADR 0991 D4), the deck's order of the mid-edge nodes not used.
pub fn read_str_with_prisms(text: &str) -> Result<(SolidMesh, CalculixReport)> {
    let (flow, mut report, deck) = read(text, true, &mut None)?;
    let mut types: Vec<(String, usize)> = Vec::new();
    for (_, _, ty, _) in &deck.cells {
        match types.iter_mut().find(|(t, _)| t == ty) {
            Some((_, n)) => *n += 1,
            None => types.push((ty.clone(), 1)),
        }
    }
    let n15 = types.iter().find(|(t, _)| t == "C3D15").map_or(0, |(_, n)| *n);
    if n15 > 0 && n15 != deck.cells.len() {
        let list: Vec<String> = types.iter().map(|(t, n)| format!("{n} {t}")).collect();
        return Err(Error::Io(format!(
            "calculix: the 3D elements are {}; a deck with C3D15 elements is read only where every 3D element is one \
             (ADR 1087)",
            list.join(", ")
        )));
    }
    let solid = from_mesh_with(&flow, &ConvertOptions::with_prisms()).map_err(fem)?;
    if n15 == 0 {
        return Ok((solid, report));
    }
    let kind = ElementKind::Wedge15;
    let nc = kind.corners();
    let (up, mids) = upgrade_to_wedge15(&solid).map_err(fem)?;
    let mut mid_of: Vec<Option<i64>> = vec![None; up.nodes().len()];
    for (e, (number, line, _, nodes)) in deck.cells.iter().enumerate() {
        let conn = up.element_nodes(e);
        let mut have: Vec<usize> = conn[..nc].to_vec();
        let mut want: Vec<usize> = nodes[..nc].iter().map(|n| deck.remap[n]).collect();
        have.sort_unstable();
        want.sort_unstable();
        if have != want {
            return bad(
                *line,
                format!("element {number}: its corner nodes are not those of the solid element built from it"),
            );
        }
        let deck_mids = &nodes[nc..];
        let xs: Vec<Vec3> = deck_mids.iter().map(|n| deck.coords[n]).collect();
        let mut taken = vec![false; xs.len()];
        for (k, [la, lb]) in kind.edges().iter().enumerate() {
            let (pa, pb) = (up.nodes()[conn[*la]], up.nodes()[conn[*lb]]);
            let m = [0.5 * (pa[0] + pb[0]), 0.5 * (pa[1] + pb[1]), 0.5 * (pa[2] + pb[2])];
            let j = (0..xs.len())
                .min_by(|&i, &j| d2(xs[i], m).total_cmp(&d2(xs[j], m)))
                .expect("a C3D15 has mid-edge nodes");
            if taken[j] {
                return bad(
                    *line,
                    format!(
                        "element {number}: its mid-edge nodes cannot be matched to its edges one to one (node {} is the \
                         nearest to the midpoints of two edges)",
                        deck_mids[j]
                    ),
                );
            }
            taken[j] = true;
            let node = conn[nc + k];
            match mid_of[node] {
                None => mid_of[node] = Some(deck_mids[j]),
                Some(t) if t != deck_mids[j] => {
                    return bad(
                        *line,
                        format!(
                            "element {number}: an edge has the mid-edge node {} here and {t} in an earlier element",
                            deck_mids[j]
                        ),
                    )
                }
                Some(_) => {}
            }
        }
    }
    let at: Vec<Option<Vec3>> = mid_of.iter().map(|t| t.map(|t| deck.coords[&t])).collect();
    let out = project_mid_edge_nodes(&up, &mids, |m, _| at[m.node]).map_err(fem)?;
    report.notes.push(format!(
        "{} mid-edge nodes taken from the deck, matched to their edges by geometry ({} C3D15 elements)",
        mids.len(),
        deck.cells.len()
    ));
    Ok((out, report))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    /// ADR 0954 U1: each face of the ccx manual's table (C3D8 6, C3D4 4) is, as a node set, one face of
    /// `cell_face_template`, one to one.
    #[test]
    fn face_table_is_the_cell_faces() {
        let key = |v: Vec<usize>| -> Vec<usize> {
            let mut v = v;
            v.sort_unstable();
            v
        };
        let mut matched = 0;
        for (shape, n, table) in [
            (Shape::Tet, 4, TET_FACES.iter().map(|s| s.to_vec()).collect::<Vec<_>>()),
            (Shape::Hex, 8, HEX_FACES.iter().map(|s| s.to_vec()).collect::<Vec<_>>()),
        ] {
            let faces: Vec<Vec<usize>> = cell_face_template(n, shape)
                .unwrap()
                .iter()
                .map(|f| key(f.to_vec()))
                .collect();
            let mut used = BTreeSet::new();
            for s in table {
                let k = key(s.iter().map(|&l| l - 1).collect());
                let hits: Vec<usize> = (0..faces.len()).filter(|&i| faces[i] == k).collect();
                if hits.len() == 1 && used.insert(hits[0]) {
                    matched += 1;
                }
            }
            assert_eq!(used.len(), faces.len());
        }
        println!("U1: {matched} of 10 faces of the ccx table are faces of cell_face_template, one to one");
        assert_eq!(matched, 10);
    }

    /// ADR 1087 U3: each row of the wedge face table of the ccx manual (page 391), as a node set, is one face of
    /// `cell_face_template(6, Shape::Prism)`, one to one, row `k` the face `k - 1`.
    #[test]
    fn wedge_face_table_is_the_prism_template() {
        let key = |v: Vec<usize>| -> Vec<usize> {
            let mut v = v;
            v.sort_unstable();
            v
        };
        let faces: Vec<Vec<usize>> = cell_face_template(6, Shape::Prism)
            .unwrap()
            .iter()
            .map(|f| key(f.to_vec()))
            .collect();
        let good = WEDGE_FACES
            .iter()
            .enumerate()
            .filter(|(k, row)| {
                let r = key(row.iter().map(|&l| l - 1).collect());
                (0..faces.len()).filter(|&i| faces[i] == r).collect::<Vec<_>>() == vec![*k]
            })
            .count();
        println!("U3: {good} of 5 rows of the wedge face table are their faces of cell_face_template, one to one");
        assert_eq!(good, 5);
    }

    /// ADR 0961 U2: `face_type` reads S3, CPS3, S4 and CPS4 and no other 2D type of the ccx manual's section 7.49.
    #[test]
    fn face_types_are_the_four() {
        let read = [("S3", 3), ("CPS3", 3), ("S4", 4), ("CPS4", 4)];
        let refused = [
            "S4R", "S6", "S8", "S8R", "M3D3", "M3D4", "M3D4R", "M3D6", "M3D8", "M3D8R", "CPS4R", "CPS6", "CPS8",
            "CPS8R", "CPE3", "CPE4", "CPE4R", "CPE6", "CPE8", "CPE8R", "CAX3", "CAX4", "CAX4R", "CAX6", "CAX8",
            "CAX8R", "C3D4", "C3D8",
        ];
        let good = read.iter().filter(|(t, n)| face_type(t) == Some(*n)).count()
            + refused.iter().filter(|t| face_type(t).is_none()).count();
        println!("U2: {good} of 32 as registered");
        assert_eq!(good, 32);
    }
}
