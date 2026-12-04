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

use crate::common::{build_mesh, cell_face_template, Shape, SurfaceGroup};
use rcfd_core::vec3::Vec3;
use rcfd_core::{Error, Result};
use rcfd_mesh::Mesh;
use std::collections::{BTreeMap, HashMap};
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
    let bytes = std::fs::read(path)?;
    let text = String::from_utf8(bytes).map_err(|e| Error::Io(format!("calculix: the deck is not UTF-8 text: {e}")))?;
    read_str_with_report(&text)
}

/// Read a CalculiX input deck from its text.
pub fn read_str(text: &str) -> Result<Mesh> {
    read_str_with_report(text).map(|(m, _)| m)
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
        shape: Shape,
        n: usize,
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
    shape: Shape,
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

fn int(e: &str, line: usize, what: &str) -> Result<i64> {
    e.parse::<i64>()
        .or_else(|_| bad(line, format!("{what} '{e}' is not an integer")))
}

/// Read a CalculiX input deck from its text, with the report (ADR 0954).
pub fn read_str_with_report(text: &str) -> Result<(Mesh, CalculixReport)> {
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
                    let Some((shape, n, linear)) = element_type(&upper) else {
                        return bad(
                            line,
                            format!(
                                "*ELEMENT TYPE={ty} is not read (C3D4 and C3D8 only, and F3D4, DC3D4, C3D8R, C3D8I, F3D8 \
                                 and DC3D8 read as them)"
                            ),
                        );
                    };
                    if let Some(lin) = linear {
                        match same_shape.iter_mut().find(|(t, _, _)| *t == upper) {
                            Some((_, _, lines)) => lines.push(line),
                            None => same_shape.push((upper.clone(), lin, vec![line])),
                        }
                    }
                    let elset = value("ELSET").map(|n| elsets.open(&n, line));
                    Block::Element {
                        shape,
                        n,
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
                        elsets.open(&name, line)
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
        return Err(Error::Io("calculix: the deck defines no C3D4 or C3D8 element".into()));
    }

    // points renumbered in order of first use by the elements, as the Gmsh and Exodus readers do (ADR 0954 D5)
    let mut remap: HashMap<i64, usize> = HashMap::new();
    let mut points: Vec<Vec3> = Vec::new();
    let mut local: Vec<Vec<usize>> = Vec::with_capacity(elements.len());
    let mut cells = Vec::with_capacity(elements.len());
    for el in &elements {
        let mut nodes = Vec::with_capacity(el.nodes.len());
        for &n in &el.nodes {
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
        let tpl = cell_face_template(nodes.len(), el.shape).expect("C3D4 or C3D8");
        cells.push(tpl.iter().map(|f| f.iter().map(|&i| nodes[i]).collect()).collect());
        local.push(nodes);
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
    let unused = coords.len() - points.len();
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
                (Shape::Tet, 1..=4) => &TET_FACES[k - 1],
                (Shape::Hex, 1..=6) => &HEX_FACES[k - 1],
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
            faces.push(face.iter().map(|&l| local[idx][l - 1]).collect::<Vec<usize>>());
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

    // element sets: cell zones in name order (ADR 0954 D5)
    let mut zones: BTreeMap<String, Vec<usize>> = BTreeMap::new();
    for key in &elsets.order {
        let s = &elsets.map[key];
        let mut cells_of = Vec::with_capacity(s.members.len());
        for &e in &s.members {
            let Some(&idx) = element_index.get(&e) else {
                return bad(
                    s.line,
                    format!("element set '{}' names element {e}, which is not defined", s.name),
                );
            };
            cells_of.push(idx);
        }
        cells_of.sort_unstable();
        cells_of.dedup();
        report.element_sets.push(Entity {
            name: s.name.clone(),
            count: s.members.len(),
        });
        if cells_of.is_empty() {
            report.notes.push(format!(
                "element set '{}' (line {}) has no elements; skipped",
                s.name, s.line
            ));
            continue;
        }
        zones.insert(s.name.clone(), cells_of);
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

    let mut mesh = build_mesh(points, cells, groups, zones.into_iter().collect())?;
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
    Ok((mesh, report))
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
}
