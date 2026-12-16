//! ADR 1214, F-014: CGNS trees written as HDF5 files with part A's byte builder (`hdf5_support`, used unchanged), after
//! the CGNS SIDS-to-HDF5 file mapping (cgns.org, "CGNS/HDF5", "The CGNS Node Mapping"): a node is a group with the
//! string attributes `name` and `label` (33 bytes) and `type` (3 bytes) and its data in the data set ` data`. Character
//! data (C1) is written as 1-byte integers, as the files written by the CGNS library store it (ADR 1214, R0). It shares
//! no code with `rcfd_io::cgns`.

use crate::hdf5_support::{write_tree, Attr, Data, Dtype, Group, Node, Place, Sizes, Style};

/// The data of a node.
#[derive(Clone, Debug)]
pub enum D {
    Mt,
    I4(Vec<i64>),
    I8(Vec<i64>),
    R4(Vec<f32>),
    R8(Vec<f64>),
    C1(String),
}

/// A CGNS node: name, label, data, the HDF5 shape of the data (None: one dimension of its length) and children.
#[derive(Clone, Debug)]
pub struct N {
    pub name: String,
    pub label: String,
    pub data: D,
    pub shape: Option<Vec<u64>>,
    pub kids: Vec<N>,
}

pub fn n(name: &str, label: &str, data: D, kids: Vec<N>) -> N {
    N {
        name: name.to_string(),
        label: label.to_string(),
        data,
        shape: None,
        kids,
    }
}

impl N {
    /// The descendant at a path of names.
    pub fn at(&mut self, path: &[&str]) -> &mut N {
        let mut cur = self;
        for p in path {
            cur = cur
                .kids
                .iter_mut()
                .find(|k| k.name == *p)
                .unwrap_or_else(|| panic!("no node {p}"));
        }
        cur
    }
    pub fn with_shape(mut self, shape: &[u64]) -> N {
        self.shape = Some(shape.to_vec());
        self
    }
}

fn str_attr(name: &str, value: &str, size: u32) -> Attr {
    let mut raw = value.as_bytes().to_vec();
    raw.resize(size as usize, 0);
    Attr {
        name: name.to_string(),
        dt: Dtype::Str {
            size,
            pad: 1,
            utf8: false,
        },
        shape: vec![],
        raw,
    }
}

fn data_set(dt: Dtype, len: usize, raw: Vec<u8>, shape: &Option<Vec<u64>>) -> Node {
    let place = if raw.len() < 64 {
        Place::Compact
    } else {
        Place::Contiguous
    };
    Node::Data(Data::new(dt, shape.clone().unwrap_or(vec![len as u64]), raw, place))
}

fn group(node: &N) -> Group {
    let (ty, set) = match &node.data {
        D::Mt => ("MT", None),
        D::I4(v) => (
            "I4",
            Some(data_set(
                Dtype::int(4, true, false),
                v.len(),
                v.iter().flat_map(|&x| (x as i32).to_le_bytes()).collect(),
                &node.shape,
            )),
        ),
        D::I8(v) => (
            "I8",
            Some(data_set(
                Dtype::int(8, true, false),
                v.len(),
                v.iter().flat_map(|x| x.to_le_bytes()).collect(),
                &node.shape,
            )),
        ),
        D::R4(v) => (
            "R4",
            Some(data_set(
                Dtype::ieee(4, false),
                v.len(),
                v.iter().flat_map(|x| x.to_le_bytes()).collect(),
                &node.shape,
            )),
        ),
        D::R8(v) => (
            "R8",
            Some(data_set(
                Dtype::ieee(8, false),
                v.len(),
                v.iter().flat_map(|x| x.to_le_bytes()).collect(),
                &node.shape,
            )),
        ),
        D::C1(s) => (
            "C1",
            Some(data_set(
                Dtype::int(1, true, false),
                s.len(),
                s.as_bytes().to_vec(),
                &node.shape,
            )),
        ),
    };
    let mut children: Vec<(String, Node)> = set.into_iter().map(|d| (" data".to_string(), d)).collect();
    children.extend(node.kids.iter().map(|k| (k.name.clone(), Node::Group(group(k)))));
    Group {
        attrs: vec![
            str_attr("name", &node.name, 33),
            str_attr("label", &node.label, 33),
            str_attr("type", ty, 3),
        ],
        children,
        ..Group::default()
    }
}

/// A whole file: the root node (`HDF5 MotherNode`) with ` format`, ` hdf5version`, `CGNSLibraryVersion` and `top`.
/// Superblock 2 (new style) or 0 (old style), offsets and lengths of 8 bytes.
pub fn file(top: &[N], superblock: u8) -> Vec<u8> {
    let mut root = group(&n("HDF5 MotherNode", "Root Node of HDF5 File", D::Mt, vec![]));
    let text = |s: &str| {
        let mut b = s.as_bytes().to_vec();
        b.resize(33, 0);
        Node::Data(Data::new(Dtype::int(1, true, false), vec![33], b, Place::Compact))
    };
    root.children.push((" format".to_string(), text("IEEE_LITTLE_64")));
    root.children
        .push((" hdf5version".to_string(), text("HDF5 Version 1.14.0")));
    let version = n("CGNSLibraryVersion", "CGNSLibraryVersion_t", D::R4(vec![4.5]), vec![]);
    root.children.push((version.name.clone(), Node::Group(group(&version))));
    for t in top {
        root.children.push((t.name.clone(), Node::Group(group(t))));
    }
    let sizes = Sizes { offsets: 8, lengths: 8 };
    let style = if superblock < 2 {
        Style::old(superblock, sizes)
    } else {
        Style::new(superblock, sizes)
    };
    write_tree(&root, &style).bytes
}

// ---------------------------------------------------------------------------------------------------------------------
// Unstructured zones (SIDS 6.2, 6.3, 7.1, 7.3, 9.2, 9.3).

/// Integer data as I4 or I8 (cgsize_t).
pub fn ints(v: Vec<i64>, wide: bool) -> D {
    if wide {
        D::I8(v)
    } else {
        D::I4(v)
    }
}

/// An `Elements_t` section; `offsets` for MIXED, NGON_n and NFACE_n.
pub fn section(
    name: &str,
    etype: i64,
    first: i64,
    count: i64,
    conn: Vec<i64>,
    offsets: Option<Vec<i64>>,
    wide: bool,
) -> N {
    let mut kids = vec![
        n(
            "ElementRange",
            "IndexRange_t",
            ints(vec![first, first + count - 1], wide),
            vec![],
        ),
        n("ElementConnectivity", "DataArray_t", ints(conn, wide), vec![]),
    ];
    if let Some(o) = offsets {
        kids.push(n("ElementStartOffset", "DataArray_t", ints(o, wide), vec![]));
    }
    n(name, "Elements_t", D::I4(vec![etype, 0]), kids)
}

/// A `BC_t`: its type, `GridLocation` (None: absent, so Vertex), and `PointRange` or `PointList` (IndexDimension 1, so
/// HDF5 shapes [2, 1] and [n, 1], the reverse of the SIDS dimensions).
pub fn bc(name: &str, bctype: &str, location: Option<&str>, range: Option<(i64, i64)>, list: Option<Vec<i64>>) -> N {
    let mut kids = Vec::new();
    if let Some(l) = location {
        kids.push(n("GridLocation", "GridLocation_t", D::C1(l.to_string()), vec![]));
    }
    if let Some((a, b)) = range {
        kids.push(n("PointRange", "IndexRange_t", D::I4(vec![a, b]), vec![]).with_shape(&[2, 1]));
    }
    if let Some(v) = list {
        let len = v.len() as u64;
        kids.push(n("PointList", "IndexArray_t", D::I4(v), vec![]).with_shape(&[len, 1]));
    }
    n(name, "BC_t", D::C1(bctype.to_string()), kids)
}

/// A base `Base` (CellDimension 3, PhysicalDimension 3) holding one unstructured zone `Zone`.
pub fn base(points: &[[f64; 3]], cells: i64, sections: Vec<N>, bcs: Vec<N>, wide: bool) -> N {
    let coord = |name: &str, i: usize| {
        n(
            name,
            "DataArray_t",
            D::R8(points.iter().map(|p| p[i]).collect()),
            vec![],
        )
    };
    let mut kids = vec![
        n("ZoneType", "ZoneType_t", D::C1("Unstructured".to_string()), vec![]),
        n(
            "GridCoordinates",
            "GridCoordinates_t",
            D::Mt,
            vec![
                coord("CoordinateX", 0),
                coord("CoordinateY", 1),
                coord("CoordinateZ", 2),
            ],
        ),
    ];
    kids.extend(sections);
    if !bcs.is_empty() {
        kids.push(n("ZoneBC", "ZoneBC_t", D::Mt, bcs));
    }
    let zone = n("Zone", "Zone_t", ints(vec![points.len() as i64, cells, 0], wide), kids).with_shape(&[3, 1]);
    n("Base", "CGNSBase_t", D::I4(vec![3, 3]), vec![zone])
}
