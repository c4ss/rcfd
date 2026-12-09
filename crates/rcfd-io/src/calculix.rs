//! CalculiX input deck (`.inp`) reader: nodes, C3D4 and C3D8 elements, node and element sets, element-face surfaces.
//!
//! The format is that of the CalculiX ccx user manual, version 2.22 (G. Dhondt, 2024): section 7 (keywords, parameters,
//! blanks without significance, case insensitivity), section 5.1 (comment lines start with `**`), sections 7.49
//! `*ELEMENT`, 7.53 `*ELSET`, 7.95 `*NODE`, 7.100 `*NSET` and 7.128 `*SURFACE` (the face numbering of hexahedra and
//! tetrahedra), and Figures 57 and 62 (the node order of C3D8 and C3D4). No CalculiX code was read.
//!
//! Element sets become cell zones, node sets named node sets of the [`Mesh`] and element-face surfaces patches (or face
//! zones where the faces are interior). F3D4 and DC3D4 are read as C3D4, and C3D8R, C3D8I, F3D8 and DC3D8 as C3D8, each
//! type with a note that the element formulation is not carried. Every other element type is refused naming its type and
//! line; every keyword, parameter or nodal surface that is not read is named in the notes.
//!
//! The 2D elements S3, CPS3, S4 and CPS4 (the ccx manual, section 7.49 and Figures 66 and 68: three or four corner nodes
//! in order around the element) are read as faces, not cells: each must be a face of a 3D element of the deck, and each
//! element set that holds them gives a surface group of its name.
//!
//! The opt-in entries [`read_str_with_prisms`] and [`read_file_with_prisms`] also read C3D6 and C3D15 (the ccx manual,
//! Figures 64 and 65, and the wedge face table of Figure 157) and give the finite-element mesh: Wedge6, or Wedge15 with
//! the deck's mid-edge nodes matched to their edges by geometry, as `gmsh_solid::read_file_with_prisms` does. The default
//! entries refuse C3D6 and C3D15 as before.

use crate::common::{build_mesh, cell_face_template, Shape, SurfaceGroup};
use rcfd_core::vec3::Vec3;
use rcfd_core::{Error, Result};
use rcfd_fem::convert::{from_mesh, project_mid_edge_nodes, ConvertOptions};
use rcfd_fem::wedge::upgrade_to_wedge15;
use rcfd_fem::{ElementKind, FemError, SolidMesh};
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

/// Read a CalculiX input deck, with the report.
pub fn read_file(path: impl AsRef<Path>) -> Result<(Mesh, CalculixReport)> {
    let bytes = std::fs::read(path)?;
    let text = String::from_utf8(bytes).map_err(|e| Error::Io(format!("calculix: the deck is not UTF-8 text: {e}")))?;
    read_str(&text)
}

/// Read a CalculiX input deck from its text, with the report.
pub fn read_str(text: &str) -> Result<(Mesh, CalculixReport)> {
    Deck::parse(text, false)?.assemble().map(|(m, r, _)| (m, r))
}

/// Read a CalculiX input deck into a finite-element mesh, C3D6 and C3D15 read as Wedge6 and Wedge15: opt-in.
pub fn read_file_with_prisms(path: impl AsRef<Path>) -> Result<(SolidMesh, CalculixReport)> {
    let bytes = std::fs::read(path)?;
    let text = String::from_utf8(bytes).map_err(|e| Error::Io(format!("calculix: the deck is not UTF-8 text: {e}")))?;
    read_str_with_prisms(&text)
}

fn bad<T>(line: usize, msg: impl Into<String>) -> Result<T> {
    Err(Error::Io(format!("calculix: line {line}: {}", msg.into())))
}

fn undefined_node<T>(el: &Element, n: i64) -> Result<T> {
    bad(
        el.line,
        format!("element {} names node {n}, which is not defined", el.number),
    )
}

/// The state of the data lines of the keyword being read.
enum Block {
    /// Data lines of a keyword that is not read.
    Skip,
    Node {
        nset: Option<String>,
    },
    Element {
        /// `None` for a 2D element read as a face.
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
        kind: SetKind,
        key: String,
        generate: bool,
    },
    Surface {
        index: usize,
    },
}

/// Node or element set.
#[derive(Clone, Copy, PartialEq, Eq)]
enum SetKind {
    Node,
    Element,
}

impl SetKind {
    /// The keyword and its name parameter.
    fn keyword(self) -> &'static str {
        match self {
            SetKind::Node => "NSET",
            SetKind::Element => "ELSET",
        }
    }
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

    /// The sets in order of first definition.
    fn in_order(&self) -> impl Iterator<Item = (&String, &NamedSet)> {
        self.order.iter().filter_map(|k| self.map.get(k).map(|s| (k, s)))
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
    /// `None` for a 2D element read as a face.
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

impl Keyword {
    fn parse(raw: &str) -> Keyword {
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

    /// The parameter `name`: `None` when absent, `Some(None)` without a value.
    fn param(&self, name: &str) -> Option<Option<String>> {
        self.params.iter().find(|(n, _)| n == name).map(|(_, v)| v.clone())
    }

    /// The non-empty value of the parameter `name`.
    fn value(&self, name: &str) -> Option<String> {
        self.param(name).flatten().filter(|v| !v.is_empty())
    }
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

/// The element types read: the shape, its node count and, for the types the ccx manual gives the node order and faces
/// of C3D4 or C3D8 (sections 6.2.1, 6.2.2, 6.2.3, 6.2.6 and 7.49), that linear name.
fn element_type(ty: &str) -> Option<(Shape, usize, Option<&'static str>)> {
    match ty {
        "C3D4" => Some((Shape::Tet, 4, None)),
        "C3D8" => Some((Shape::Hex, 8, None)),
        "F3D4" | "DC3D4" => Some((Shape::Tet, 4, Some("C3D4"))),
        "C3D8R" | "C3D8I" | "F3D8" | "DC3D8" => Some((Shape::Hex, 8, Some("C3D8"))),
        _ => None,
    }
}

/// The wedge types of the opt-in path: their node count. The ccx manual, section 7.49, Figures 64 and 65.
fn wedge_type(ty: &str) -> Option<usize> {
    match ty {
        "C3D6" => Some(6),
        "C3D15" => Some(15),
        _ => None,
    }
}

/// The ccx manual, section 6.11, Figure 157 and the list below it (page 391): the corner nodes (1-based) of each face of a
/// wedge element, read on the opt-in path only.
pub const WEDGE_FACES: [&[usize]; 5] = [&[1, 2, 3], &[4, 5, 6], &[1, 2, 5, 4], &[2, 3, 6, 5], &[3, 1, 4, 6]];
/// The 2D element types read as faces: their node count. The ccx manual, section 7.49 (S3, S4, CPS3, CPS4) and
/// Figures 66 and 68 (the corner nodes in order around the element).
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

/// `line N` or `lines N, M, ...`.
fn lines_text(lines: &[usize]) -> String {
    let l: Vec<String> = lines.iter().map(ToString::to_string).collect();
    if lines.len() == 1 {
        format!("line {}", l[0])
    } else {
        format!("lines {}", l.join(", "))
    }
}

/// Append `line` to the entry `key` of a list in order of first appearance.
fn note_line<K: PartialEq>(list: &mut Vec<(K, Vec<usize>)>, key: K, line: usize) {
    match list.iter_mut().find(|(k, _)| *k == key) {
        Some((_, lines)) => lines.push(line),
        None => list.push((key, vec![line])),
    }
}

fn sorted(f: &[usize]) -> Vec<usize> {
    let mut k = f.to_vec();
    k.sort_unstable();
    k
}

/// Everything the parse read from the deck.
#[derive(Default)]
struct Deck {
    report: CalculixReport,
    coords: HashMap<i64, Vec3>,
    elements: Vec<Element>,
    element_index: HashMap<i64, usize>,
    nsets: Sets,
    elsets: Sets,
    surfaces: Vec<Surface>,
    /// Keywords not read: shown name and the lines where it appears, in order of first appearance.
    skipped: Vec<(String, Vec<usize>)>,
    params_not_read: Vec<String>,
    nodal_surfaces: Vec<String>,
    /// Types read as the linear shapes: (type, linear name), `*ELEMENT` lines, in order of first appearance.
    same_shape: Vec<((String, &'static str), Vec<usize>)>,
    /// Types read as faces: type, `*ELEMENT` lines, in order of first appearance.
    face_types: Vec<(String, Vec<usize>)>,
    /// Element sets named by an `*ELSET` keyword line (upper case).
    elset_keyword: HashSet<String>,
    /// C3D6 and C3D15 read as prisms (the opt-in path); `false` on every default entry.
    prisms: bool,
}

/// What the opt-in path keeps of the deck for its solid mesh: each 3D element in cell order (number, line, type, deck
/// nodes), the deck's node coordinates and the point of each corner node.
#[derive(Default)]
struct Kept {
    cells: Vec<(i64, usize, String, Vec<i64>)>,
    coords: HashMap<i64, Vec3>,
    remap: HashMap<i64, usize>,
}

/// The cells built from the 3D elements, their points renumbered in order of first use.
struct Cells {
    points: Vec<Vec3>,
    cells: Vec<Vec<Vec<usize>>>,
    /// Per cell, its point numbers in element node order.
    local: Vec<Vec<usize>>,
    /// The cell number of each element; `None` for a 2D element.
    cell_of: Vec<Option<usize>>,
    /// Deck node number to point number.
    remap: HashMap<i64, usize>,
    /// The mid-edge nodes of C3D15 elements (opt-in path only).
    mid_nodes: HashSet<i64>,
}

impl Deck {
    fn parse(text: &str, prisms: bool) -> Result<Deck> {
        let mut deck = Deck {
            prisms,
            ..Deck::default()
        };
        let mut block: Option<Block> = None;
        for (i, raw) in text.lines().enumerate() {
            let line = i + 1;
            let t = raw.trim_start();
            if t.trim().is_empty() || t.starts_with("**") {
                continue;
            }
            if t.starts_with('*') {
                if let Some(Block::Element { partial, start, .. }) = &block {
                    if !partial.is_empty() {
                        return bad(*start, "the element is incomplete before the next keyword");
                    }
                }
                block = Some(deck.keyword(&Keyword::parse(t), line)?);
                continue;
            }
            let Some(b) = block.as_mut() else {
                return bad(line, "a data line before the first keyword");
            };
            let ent = entries(t);
            if !ent.is_empty() {
                deck.data_line(b, ent, line)?;
            }
        }
        if let Some(Block::Element { partial, start, .. }) = &block {
            if !partial.is_empty() {
                return bad(*start, "the element is incomplete at the end of the deck");
            }
        }
        if deck.elements.is_empty() {
            if prisms {
                return Err(Error::Io(
                    "calculix: the deck defines no C3D4, C3D6, C3D8 or C3D15 element".into(),
                ));
            }
            return Err(Error::Io("calculix: the deck defines no C3D4 or C3D8 element".into()));
        }
        Ok(deck)
    }

    /// A keyword line: the block of its data lines; the parameters it does not read are noted.
    fn keyword(&mut self, kw: &Keyword, line: usize) -> Result<Block> {
        let (block, used): (Block, &[&str]) = match kw.key.as_str() {
            "NODE" => {
                let nset = kw.value("NSET").map(|n| self.nsets.open(&n, line));
                (Block::Node { nset }, &["NSET"])
            }
            "ELEMENT" => (self.element_keyword(kw, line)?, &["TYPE", "ELSET"]),
            "NSET" => (self.set_keyword(kw, SetKind::Node, line)?, &["NSET", "GENERATE"]),
            "ELSET" => (self.set_keyword(kw, SetKind::Element, line)?, &["ELSET", "GENERATE"]),
            "SURFACE" => (self.surface_keyword(kw, line)?, &["NAME", "TYPE"]),
            _ => {
                note_line(&mut self.skipped, kw.shown.clone(), line);
                return Ok(Block::Skip);
            }
        };
        if !matches!(block, Block::Skip) {
            for (n, _) in &kw.params {
                if !used.contains(&n.as_str()) {
                    self.params_not_read.push(format!("{n} of {} (line {line})", kw.shown));
                }
            }
        }
        Ok(block)
    }

    fn element_keyword(&mut self, kw: &Keyword, line: usize) -> Result<Block> {
        let Some(ty) = kw.value("TYPE") else {
            return bad(line, "*ELEMENT without the parameter TYPE");
        };
        let upper = ty.to_ascii_uppercase();
        let wedge = if self.prisms { wedge_type(&upper) } else { None };
        let (shape, n) = if let Some(n) = wedge {
            (Some(Shape::Prism), n)
        } else if let Some((shape, n, linear)) = element_type(&upper) {
            if let Some(lin) = linear {
                note_line(&mut self.same_shape, (upper.clone(), lin), line);
            }
            (Some(shape), n)
        } else if let Some(n) = face_type(&upper) {
            note_line(&mut self.face_types, upper.clone(), line);
            (None, n)
        } else if self.prisms {
            return bad(
                line,
                format!(
                    "*ELEMENT TYPE={ty} is not read (C3D4, C3D6, C3D8 and C3D15 only, and F3D4, DC3D4, C3D8R, C3D8I, \
                     F3D8 and DC3D8 read as them)"
                ),
            );
        } else {
            return bad(
                line,
                format!(
                    "*ELEMENT TYPE={ty} is not read (C3D4 and C3D8 only, and F3D4, DC3D4, C3D8R, \
                     C3D8I, F3D8 and DC3D8 read as them)"
                ),
            );
        };
        let elset = kw.value("ELSET").map(|n| self.elsets.open(&n, line));
        Ok(Block::Element {
            shape,
            n,
            key_line: line,
            ty: upper,
            elset,
            partial: Vec::new(),
            start: line,
        })
    }

    fn set_keyword(&mut self, kw: &Keyword, kind: SetKind, line: usize) -> Result<Block> {
        let pname = kind.keyword();
        let Some(name) = kw.value(pname) else {
            return bad(line, format!("{} without the parameter {pname}", kw.shown));
        };
        let key = match kind {
            SetKind::Node => self.nsets.open(&name, line),
            SetKind::Element => {
                let key = self.elsets.open(&name, line);
                self.elset_keyword.insert(key.clone());
                key
            }
        };
        Ok(Block::Set {
            kind,
            key,
            generate: kw.param("GENERATE").is_some(),
        })
    }

    fn surface_keyword(&mut self, kw: &Keyword, line: usize) -> Result<Block> {
        let Some(name) = kw.value("NAME") else {
            return bad(line, "*SURFACE without the parameter NAME");
        };
        let ty = kw
            .value("TYPE")
            .unwrap_or_else(|| "ELEMENT".into())
            .to_ascii_uppercase();
        match ty.as_str() {
            "ELEMENT" => {
                if self.surfaces.iter().any(|s| s.name.eq_ignore_ascii_case(&name)) {
                    return bad(line, format!("*SURFACE '{name}' is defined twice"));
                }
                self.surfaces.push(Surface {
                    name,
                    line,
                    faces: Vec::new(),
                });
                Ok(Block::Surface {
                    index: self.surfaces.len() - 1,
                })
            }
            "NODE" => {
                self.nodal_surfaces.push(format!("{name} (line {line})"));
                Ok(Block::Skip)
            }
            _ => bad(line, format!("*SURFACE TYPE={ty} is neither ELEMENT nor NODE")),
        }
    }

    fn data_line(&mut self, b: &mut Block, ent: Vec<String>, line: usize) -> Result<()> {
        match b {
            Block::Skip => Ok(()),
            Block::Node { nset } => self.node_line(nset.as_deref(), &ent, line),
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
                    let nodes = partial[1..]
                        .iter()
                        .map(|e| int(e, *start, "node number"))
                        .collect::<Result<Vec<_>>>()?;
                    self.add_element(
                        Element {
                            number,
                            shape: *shape,
                            key_line: *key_line,
                            ty: ty.clone(),
                            nodes,
                            line: *start,
                        },
                        elset.as_deref(),
                    )?;
                    partial.clear();
                }
                Ok(())
            }
            Block::Set { kind, key, generate } => self.set_line(*kind, key, *generate, &ent, line),
            Block::Surface { index } => self.surface_line(*index, &ent, line),
        }
    }

    fn node_line(&mut self, nset: Option<&str>, ent: &[String], line: usize) -> Result<()> {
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
        for (x, e) in p.iter_mut().zip(&ent[1..]) {
            *x = e
                .parse::<f64>()
                .or_else(|_| bad(line, format!("coordinate '{e}' is not a number")))?;
        }
        if self.coords.insert(id, p).is_some() {
            return bad(line, format!("node {id} is defined twice"));
        }
        self.report.nodes += 1;
        if let Some(k) = nset {
            self.nsets.push(k, id);
        }
        Ok(())
    }

    fn add_element(&mut self, el: Element, elset: Option<&str>) -> Result<()> {
        let number = el.number;
        if self.element_index.insert(number, self.elements.len()).is_some() {
            return bad(el.line, format!("element {number} is defined twice"));
        }
        self.elements.push(el);
        self.report.elements += 1;
        if let Some(k) = elset {
            self.elsets.push(k, number);
        }
        Ok(())
    }

    fn set_line(&mut self, kind: SetKind, key: &str, generate: bool, ent: &[String], line: usize) -> Result<()> {
        let sets = match kind {
            SetKind::Node => &mut self.nsets,
            SetKind::Element => &mut self.elsets,
        };
        if generate {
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
                    format!(
                        "GENERATE {first}, {last}, {step}: the increment must be at least 1 and last at least first"
                    ),
                );
            }
            let mut v = first;
            while v <= last {
                sets.push(key, v);
                v += step;
            }
            return Ok(());
        }
        for e in ent {
            if let Ok(v) = e.parse::<i64>() {
                sets.push(key, v);
                continue;
            }
            let Some(other) = sets.get(e) else {
                let what = match kind {
                    SetKind::Node => "node set",
                    SetKind::Element => "element set",
                };
                return bad(line, format!("{what} '{e}' is not defined before this line"));
            };
            for v in other.members.clone() {
                sets.push(key, v);
            }
        }
        Ok(())
    }

    fn surface_line(&mut self, index: usize, ent: &[String], line: usize) -> Result<()> {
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
        let surf = &mut self.surfaces[index];
        if let Ok(e) = ent[0].parse::<i64>() {
            surf.faces.push((e, k, line));
            return Ok(());
        }
        let Some(set) = self.elsets.get(&ent[0]) else {
            return bad(
                line,
                format!("element set '{}' is not defined before this line", ent[0]),
            );
        };
        surf.faces.extend(set.members.iter().map(|&e| (e, k, line)));
        Ok(())
    }

    /// The mesh and the report, and on the opt-in path what it keeps of the deck.
    fn assemble(mut self) -> Result<(Mesh, CalculixReport, Kept)> {
        let c = self.cells()?;
        let face_of = self.faces_2d(&c)?;
        self.type_notes();
        let unused =
            self.coords.len() - c.points.len() - c.mid_nodes.iter().filter(|n| !c.remap.contains_key(n)).count();
        if unused > 0 {
            self.report
                .notes
                .push(format!("{unused} nodes used by no element dropped"));
        }
        let mut groups = self.surface_groups(&c)?;
        let (zones, sets2d, in_a_set) = self.element_sets(&c)?;
        groups.extend(self.face_groups(sets2d, &face_of));
        let unnamed = face_of.keys().filter(|i| !in_a_set.contains(i)).count();
        if unnamed > 0 {
            self.report.notes.push(format!(
                "{unnamed} 2D elements in no element set; their faces are not named"
            ));
        }
        let node_sets = self.node_sets(&c.remap, &c.mid_nodes)?;
        let mut kept = Kept::default();
        if self.prisms {
            kept.cells = self
                .elements
                .iter()
                .filter(|el| el.shape.is_some())
                .map(|el| (el.number, el.line, el.ty.clone(), el.nodes.clone()))
                .collect();
            kept.remap = c.remap;
        }
        let mut mesh = build_mesh(c.points, c.cells, groups, zones.into_iter().collect())?;
        for (name, ids) in node_sets {
            mesh.add_node_set(&name, ids)?;
        }
        self.closing_notes();
        if self.prisms {
            kept.coords = std::mem::take(&mut self.coords);
        }
        Ok((mesh, self.report, kept))
    }

    /// The cells of the 3D elements; points renumbered in order of first use by the elements.
    fn cells(&self) -> Result<Cells> {
        let n = self.elements.len();
        let mut c = Cells {
            points: Vec::new(),
            cells: Vec::with_capacity(n),
            local: Vec::with_capacity(n),
            cell_of: Vec::with_capacity(n),
            remap: HashMap::new(),
            mid_nodes: HashSet::new(),
        };
        for el in &self.elements {
            let Some(shape) = el.shape else {
                c.cell_of.push(None);
                continue;
            };
            c.cell_of.push(Some(c.cells.len()));
            // a C3D15's corners are its first six nodes; its mid-edge nodes are not points of the flow mesh
            let nc = if shape == Shape::Prism { 6 } else { el.nodes.len() };
            for &n in &el.nodes[nc..] {
                if !self.coords.contains_key(&n) {
                    return undefined_node(el, n);
                }
                c.mid_nodes.insert(n);
            }
            let mut nodes = Vec::with_capacity(nc);
            for &n in &el.nodes[..nc] {
                let p = if let Some(&p) = c.remap.get(&n) {
                    p
                } else {
                    let Some(&x) = self.coords.get(&n) else {
                        return undefined_node(el, n);
                    };
                    c.points.push(x);
                    c.remap.insert(n, c.points.len() - 1);
                    c.points.len() - 1
                };
                nodes.push(p);
            }
            let tpl = cell_face_template(nodes.len(), shape)
                .ok_or_else(|| Error::Io(format!("calculix: element {}: no face template", el.number)))?;
            c.cells
                .push(tpl.iter().map(|f| f.iter().map(|&i| nodes[i]).collect()).collect());
            c.local.push(nodes);
        }
        Ok(c)
    }

    /// The 2D elements: each a face of a 3D element, its face the loop of its points; by element index.
    fn faces_2d(&self, c: &Cells) -> Result<HashMap<usize, Vec<usize>>> {
        let cell_faces: HashSet<Vec<usize>> = c.cells.iter().flatten().map(|f| sorted(f)).collect();
        let mut face_of = HashMap::new();
        for (idx, el) in self.elements.iter().enumerate() {
            if el.shape.is_some() {
                continue;
            }
            let mut lp = Vec::with_capacity(el.nodes.len());
            for &n in &el.nodes {
                if !self.coords.contains_key(&n) {
                    return undefined_node(el, n);
                }
                if let Some(&p) = c.remap.get(&n) {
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
        Ok(face_of)
    }

    /// The notes of the types read as the linear shapes, then of the types read as faces.
    fn type_notes(&mut self) {
        let count = |ty: &str| self.elements.iter().filter(|el| el.ty == ty).count();
        let mut notes = Vec::new();
        for ((ty, lin), lines) in &self.same_shape {
            let word = if *lin == "C3D4" { "tetrahedra" } else { "hexahedra" };
            notes.push(format!(
                "elements of TYPE={ty} read as linear {word} ({lin}); the element formulation is not carried ({} \
                 elements, {})",
                count(ty),
                lines_text(lines)
            ));
        }
        for (ty, lines) in &self.face_types {
            notes.push(format!(
                "elements of TYPE={ty} read as faces of the 3D elements, not as cells ({} elements, {})",
                count(ty),
                lines_text(lines)
            ));
        }
        self.report.notes.extend(notes);
    }

    /// The element-face surfaces (the ccx manual, section 7.128).
    fn surface_groups(&mut self, c: &Cells) -> Result<Vec<SurfaceGroup>> {
        let mut groups = Vec::new();
        for s in &self.surfaces {
            let mut faces = Vec::with_capacity(s.faces.len());
            for &(e, k, line) in &s.faces {
                let Some(&idx) = self.element_index.get(&e) else {
                    return bad(
                        line,
                        format!("*SURFACE '{}' names element {e}, which is not defined", s.name),
                    );
                };
                let el = &self.elements[idx];
                let face: Option<&[usize]> = match (el.shape, k) {
                    (Some(Shape::Tet), 1..=4) => Some(&TET_FACES[k - 1]),
                    (Some(Shape::Hex), 1..=6) => Some(&HEX_FACES[k - 1]),
                    (Some(Shape::Prism), 1..=5) => Some(WEDGE_FACES[k - 1]),
                    _ => None,
                };
                let (Some(face), Some(cell)) = (face, c.cell_of[idx]) else {
                    return bad(
                        line,
                        format!(
                            "*SURFACE '{}': face S{k} of element {e} ({}) does not exist",
                            s.name, el.ty
                        ),
                    );
                };
                faces.push(face.iter().map(|&l| c.local[cell][l - 1]).collect::<Vec<usize>>());
            }
            self.report.surfaces.push(Entity {
                name: s.name.clone(),
                count: faces.len(),
            });
            if faces.is_empty() {
                self.report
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
        Ok(groups)
    }

    /// Element sets: cell zones in name order; the 2D members of a set its surface group, returned as (named by an
    /// `*ELSET` keyword, name, line, 2D element indices); and the elements in some set.
    #[allow(clippy::type_complexity)]
    fn element_sets(
        &mut self,
        c: &Cells,
    ) -> Result<(
        BTreeMap<String, Vec<usize>>,
        Vec<(bool, String, usize, Vec<usize>)>,
        HashSet<usize>,
    )> {
        let mut zones = BTreeMap::new();
        let mut sets2d = Vec::new();
        let mut in_a_set = HashSet::new();
        for (key, s) in self.elsets.in_order() {
            let mut cells_of = Vec::with_capacity(s.members.len());
            let mut faces_of = Vec::new();
            for &e in &s.members {
                let Some(&idx) = self.element_index.get(&e) else {
                    return bad(
                        s.line,
                        format!("element set '{}' names element {e}, which is not defined", s.name),
                    );
                };
                in_a_set.insert(idx);
                match c.cell_of[idx] {
                    Some(cell) => cells_of.push(cell),
                    None => faces_of.push(idx),
                }
            }
            cells_of.sort_unstable();
            cells_of.dedup();
            self.report.element_sets.push(Entity {
                name: s.name.clone(),
                count: s.members.len(),
            });
            if !faces_of.is_empty() {
                if let Some(su) = self.surfaces.iter().find(|su| su.name.eq_ignore_ascii_case(&s.name)) {
                    return bad(
                        s.line,
                        format!(
                            "element set '{}' of 2D elements has the name of *SURFACE '{}'",
                            s.name, su.name
                        ),
                    );
                }
                if !cells_of.is_empty() {
                    self.report.notes.push(format!(
                        "element set '{}' holds 3D and 2D elements: a cell zone and a surface group",
                        s.name
                    ));
                }
                sets2d.push((self.elset_keyword.contains(key), s.name.clone(), s.line, faces_of));
                if cells_of.is_empty() {
                    continue;
                }
            }
            if cells_of.is_empty() {
                self.report.notes.push(format!(
                    "element set '{}' (line {}) has no elements; skipped",
                    s.name, s.line
                ));
                continue;
            }
            zones.insert(s.name.clone(), cells_of);
        }
        Ok((zones, sets2d, in_a_set))
    }

    /// Surface groups of the 2D elements: the sets of an `*ELSET` line first, then the others, each in order of first
    /// definition; a face in an earlier set is left out of a later one.
    fn face_groups(
        &mut self,
        mut sets2d: Vec<(bool, String, usize, Vec<usize>)>,
        face_of: &HashMap<usize, Vec<usize>>,
    ) -> Vec<SurfaceGroup> {
        sets2d.sort_by_key(|g| !g.0);
        let mut claimed: HashSet<Vec<usize>> = HashSet::new();
        let mut groups = Vec::new();
        for (_, name, line, members) in sets2d {
            let faces: Vec<Vec<usize>> = members
                .iter()
                .filter_map(|idx| face_of.get(idx))
                .filter(|lp| claimed.insert(sorted(lp)))
                .cloned()
                .collect();
            if faces.is_empty() {
                self.report.notes.push(format!(
                    "element set '{name}' (line {line}): its faces are in element sets read before it; no surface group"
                ));
                continue;
            }
            groups.push(SurfaceGroup {
                name,
                faces,
                kind: None,
            });
        }
        groups
    }

    /// Node sets, in order of first definition: (name, point numbers).
    fn node_sets(
        &mut self,
        remap: &HashMap<i64, usize>,
        mid_nodes: &HashSet<i64>,
    ) -> Result<Vec<(String, Vec<usize>)>> {
        let mut node_sets = Vec::new();
        for (_, s) in self.nsets.in_order() {
            let mut kept = Vec::with_capacity(s.members.len());
            let mut dropped = 0usize;
            for &n in &s.members {
                if !self.coords.contains_key(&n) {
                    return bad(
                        s.line,
                        format!("node set '{}' names node {n}, which is not defined", s.name),
                    );
                }
                if mid_nodes.contains(&n) && !remap.contains_key(&n) {
                    return bad(
                        s.line,
                        format!(
                            "node set '{}' names node {n}, a mid-edge node of a C3D15 element; node sets of mid-edge \
                             nodes are not read",
                            s.name
                        ),
                    );
                }
                match remap.get(&n) {
                    Some(&p) => kept.push(p),
                    None => dropped += 1,
                }
            }
            self.report.node_sets.push(Entity {
                name: s.name.clone(),
                count: s.members.len(),
            });
            if dropped > 0 {
                self.report.notes.push(format!(
                    "node set '{}': {dropped} nodes used by no element dropped",
                    s.name
                ));
            }
            if kept.is_empty() {
                self.report
                    .notes
                    .push(format!("node set '{}' (line {}) has no nodes; skipped", s.name, s.line));
                continue;
            }
            node_sets.push((s.name.clone(), kept));
        }
        Ok(node_sets)
    }

    /// The notes of what was not read.
    fn closing_notes(&mut self) {
        let notes = &mut self.report.notes;
        if !self.skipped.is_empty() {
            let list: Vec<String> = self
                .skipped
                .iter()
                .map(|(k, lines)| format!("{k} ({})", lines_text(lines)))
                .collect();
            notes.push(format!("keywords not read: {}", list.join(", ")));
        }
        if !self.params_not_read.is_empty() {
            notes.push(format!("parameters not read: {}", self.params_not_read.join(", ")));
        }
        if !self.nodal_surfaces.is_empty() {
            notes.push(format!(
                "surfaces of TYPE=NODE not read: {}",
                self.nodal_surfaces.join(", ")
            ));
        }
    }
}

// A refusal of `rcfd-fem`, its message unchanged.
fn fem(e: FemError) -> Error {
    Error::Io(e.to_string())
}

fn d2(a: Vec3, b: Vec3) -> f64 {
    (0..3).map(|i| (a[i] - b[i]) * (a[i] - b[i])).sum()
}

/// Read a CalculiX input deck from its text into a finite-element mesh, C3D6 and C3D15 read as Wedge6 and Wedge15:
/// opt-in. The flow mesh of the parse is converted by `from_mesh` with prisms; with C3D15 elements (every 3D element one)
/// the Wedge6 mesh is upgraded to Wedge15 and each edge takes the element's mid-edge node nearest to its midpoint, the
/// deck's order of the mid-edge nodes not used.
pub fn read_str_with_prisms(text: &str) -> Result<(SolidMesh, CalculixReport)> {
    let (flow, mut report, deck) = Deck::parse(text, true)?.assemble()?;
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
            "calculix: the 3D elements are {}; a deck with C3D15 elements is read only where every 3D element is one",
            list.join(", ")
        )));
    }
    let solid = from_mesh(&flow, &ConvertOptions::with_prisms()).map_err(fem)?;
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

    /// Each face of the ccx manual's table (C3D8 6, C3D4 4) is, as a node set, one face of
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

    /// `face_type` reads S3, CPS3, S4 and CPS4 and no other 2D type of the ccx manual's section 7.49.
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

    /// Each row of the wedge face table of the ccx manual (page 391), as a node set, is one face of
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
}
