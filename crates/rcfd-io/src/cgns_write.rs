//! CGNS unstructured mesh export, the HDF5 form (F-103, ADR 1216, part E of ADR 1210).
//!
//! Written from the public CGNS standard (cgns.org): the SIDS-to-HDF5 file mapping ("CGNS/HDF5"), the SIDS sections 3.3
//! (element numbering), 7.3 (elements) and 9.2, 9.3, 9.7 (boundary conditions) and the node descriptions of the file
//! mapping, with the node attributes and data shapes of a library-written file (ADR 1216, X0). One base, one
//! unstructured zone: one section of TETRA_4, PYRA_5, PENTA_6 or HEXA_8 when every cell is that type (with TRI_3 and
//! QUAD_4 sections of the boundary faces), else NGON_n and NFACE_n; each patch with faces a `BC_t` at `FaceCenter` by
//! `PointList`. Through the crate's minimal HDF5 writer ([`crate::hdf5::write`]).

use crate::hdf5::write::{write, Attr, Dt, Node};
use rcfd_core::{Error, Result};
use rcfd_mesh::{Mesh, PatchKind};
use std::collections::BTreeSet;
use std::path::Path;

// Element type numbers: positions in the list of SIDS 7.3 (ADR 1214; 22 and 23 seen in a library-written file, X0.5).
const TRI_3: i64 = 5;
const QUAD_4: i64 = 7;
const TETRA_4: i64 = 10;
const PYRA_5: i64 = 12;
const PENTA_6: i64 = 14;
const HEXA_8: i64 = 17;
const NGON_N: i64 = 22;
const NFACE_N: i64 = 23;

/// The faces of each 3-D type as 0-based corner positions, from the face tables of SIDS 3.3.3 (outward).
const TETRA_FACES: &[&[usize]] = &[&[0, 2, 1], &[0, 1, 3], &[1, 2, 3], &[2, 0, 3]];
const PYRA_FACES: &[&[usize]] = &[&[0, 3, 2, 1], &[0, 1, 4], &[1, 2, 4], &[2, 3, 4], &[3, 0, 4]];
const PENTA_FACES: &[&[usize]] = &[&[0, 1, 4, 3], &[1, 2, 5, 4], &[2, 0, 3, 5], &[0, 2, 1], &[3, 4, 5]];
const HEXA_FACES: &[&[usize]] = &[
    &[0, 3, 2, 1],
    &[0, 1, 5, 4],
    &[1, 2, 6, 5],
    &[2, 3, 7, 6],
    &[0, 4, 7, 3],
    &[4, 5, 6, 7],
];

fn refuse<T>(what: impl std::fmt::Display) -> Result<T> {
    Err(Error::Io(format!("cgns export: {what}")))
}

fn string_attr(name: &str, value: &str, size: u32) -> Attr {
    let mut raw = value.as_bytes().to_vec();
    raw.resize(size as usize, 0);
    Attr {
        name: name.into(),
        dt: Dt::Str(size),
        shape: vec![],
        raw,
    }
}

/// Node data: its type code, HDF5 type, shape and bytes.
struct Data(&'static str, Dt, Vec<u64>, Vec<u8>);

fn i4(v: &[i64], shape: Vec<u64>) -> Result<Data> {
    let mut raw = Vec::with_capacity(4 * v.len());
    for &x in v {
        let x = i32::try_from(x).or_else(|_| refuse(format!("{x} does not fit I4 (CGNS/HDF5, \"The Data Type\")")))?;
        raw.extend(x.to_le_bytes());
    }
    Ok(Data("I4", Dt::I32, shape, raw))
}

fn i4_list(v: &[i64]) -> Result<Data> {
    i4(v, vec![v.len() as u64])
}

/// C1 data: the text's bytes as 1-byte integers, no terminator (X0.3).
fn c1(text: &str) -> Data {
    Data("C1", Dt::I8, vec![text.len() as u64], text.as_bytes().to_vec())
}

/// A CGNS node (the file mapping, "Basic Node"; the attributes of X0.2).
fn node(name: &str, label: &str, data: Option<Data>, mut kids: Vec<(String, Node)>) -> (String, Node) {
    let ty = data.as_ref().map_or("MT", |d| d.0);
    if let Some(Data(_, dt, shape, raw)) = data {
        let set = Node::Data {
            attrs: vec![],
            dt,
            shape,
            raw,
        };
        kids.push((" data".into(), set));
    }
    let attrs = vec![
        string_attr("name", name, 33),
        string_attr("label", label, 33),
        string_attr("type", ty, 3),
        Attr {
            name: "flags".into(),
            dt: Dt::I32,
            shape: vec![1],
            raw: 1i32.to_le_bytes().to_vec(),
        },
    ];
    (name.into(), Node::Group { attrs, kids })
}

/// An `Elements_t` section (SIDS 7.3) of elements `first..first + n - 1`.
fn section(name: &str, t: i64, first: i64, n: usize, conn: &[i64], offsets: Option<&[i64]>) -> Result<(String, Node)> {
    let mut kids = vec![
        node(
            "ElementRange",
            "IndexRange_t",
            Some(i4_list(&[first, first + n as i64 - 1])?),
            vec![],
        ),
        node("ElementConnectivity", "DataArray_t", Some(i4_list(conn)?), vec![]),
    ];
    if let Some(o) = offsets {
        kids.push(node("ElementStartOffset", "DataArray_t", Some(i4_list(o)?), vec![]));
    }
    Ok(node(name, "Elements_t", Some(i4_list(&[t, 0])?), kids))
}

/// A patch name as the file mapping allows a node name ("The Node Name"; a leading space hides a child, "The CGNS Node
/// Mapping").
fn check_name(n: &str) -> Result<()> {
    let why = if n.is_empty() {
        "is empty"
    } else if n.len() > 32 {
        "is longer than 32 bytes"
    } else if n.contains('/') {
        "holds a /"
    } else if n.starts_with('.') {
        "starts with a ."
    } else if n.starts_with(' ') {
        "starts with a space"
    } else if !n.bytes().all(|b| (0x20..0x7f).contains(&b)) {
        "holds a byte that is not printable ASCII"
    } else {
        return Ok(());
    };
    refuse(format!(
        "patch name {n:?} {why} (CGNS/HDF5 file mapping, \"The Node Name\")"
    ))
}

/// The cell's nodes in SIDS 3.3.3 order if it is one of the four standard types, from its outward face loops.
fn standard(faces: &[Vec<usize>]) -> Option<(i64, Vec<usize>)> {
    let count = |k: usize| faces.iter().filter(|f| f.len() == k).count();
    let (t, base_len, table) = match (count(3), count(4), faces.len()) {
        (4, 0, 4) => (TETRA_4, 3, TETRA_FACES),
        (4, 1, 5) => (PYRA_5, 4, PYRA_FACES),
        (2, 3, 5) => (PENTA_6, 3, PENTA_FACES),
        (0, 6, 6) => (HEXA_8, 4, HEXA_FACES),
        _ => return None,
    };
    let base = faces.iter().find(|f| f.len() == base_len)?;
    // the base's outward loop reversed: (N2 - N1) x (N3 - N1) points into the cell (SIDS 3.3.3.1.1, 3.3.3.2.1)
    let mut nodes: Vec<usize> = base.iter().rev().copied().collect();
    let all: BTreeSet<usize> = faces.iter().flatten().copied().collect();
    if matches!(t, TETRA_4 | PYRA_5) {
        nodes.extend(all.iter().filter(|n| !base.contains(n)));
    } else {
        for i in 0..base_len {
            let b = nodes[i];
            let mut above = BTreeSet::new();
            for f in faces {
                for k in 0..f.len() {
                    let (p, q) = (f[k], f[(k + 1) % f.len()]);
                    let other = if p == b {
                        q
                    } else if q == b {
                        p
                    } else {
                        continue;
                    };
                    if !base.contains(&other) {
                        above.insert(other);
                    }
                }
            }
            if above.len() != 1 {
                return None;
            }
            nodes.extend(above);
        }
    }
    let key = |f: Vec<usize>| {
        let mut k = f;
        k.sort_unstable();
        k
    };
    let want: BTreeSet<Vec<usize>> = table
        .iter()
        .map(|f| key(f.iter().map(|&i| nodes[i]).collect()))
        .collect();
    let have: BTreeSet<Vec<usize>> = faces.iter().map(|f| key(f.clone())).collect();
    (want == have && all.len() == nodes.len()).then_some((t, nodes))
}

fn type_name(t: i64) -> &'static str {
    match t {
        TRI_3 => "TRI_3",
        QUAD_4 => "QUAD_4",
        TETRA_4 => "TETRA_4",
        PYRA_5 => "PYRA_5",
        PENTA_6 => "PENTA_6",
        _ => "HEXA_8",
    }
}

/// The `BCType_t` name of a patch kind (SIDS 9.7); empty and cyclic patches have none.
fn bc_type(k: &PatchKind) -> &'static str {
    match k {
        PatchKind::Wall => "BCWall",
        PatchKind::Inlet => "BCInflow",
        PatchKind::Outlet => "BCOutflow",
        PatchKind::Symmetry => "BCSymmetryPlane",
        PatchKind::Generic => "BCGeneral",
        PatchKind::Empty | PatchKind::Cyclic => "BCTypeUserDefined",
    }
}

/// Write a mesh as the bytes of a CGNS file in HDF5 form (see the module documentation).
pub fn write_bytes(mesh: &Mesh) -> Result<Vec<u8>> {
    for p in mesh.patches() {
        check_name(&p.name)?;
    }
    let (nc, nf, ni) = (mesh.n_cells(), mesh.n_faces(), mesh.n_internal_faces());
    let outward = |c: usize, f: usize| -> Vec<usize> {
        let mut l = mesh.face_points(f).to_vec();
        if mesh.owner()[f] != c {
            l.reverse();
        }
        l
    };
    let cells: Vec<Vec<Vec<usize>>> = (0..nc)
        .map(|c| mesh.cell_faces(c).iter().map(|&f| outward(c, f)).collect())
        .collect();
    let typed: Option<Vec<(i64, Vec<usize>)>> = cells.iter().map(|c| standard(c)).collect();
    let one_type = typed.filter(|v| !v.is_empty() && v.iter().all(|x| x.0 == v[0].0));

    let mut zone_kids = vec![
        node("ZoneType", "ZoneType_t", Some(c1("Unstructured")), vec![]),
        node(
            "GridCoordinates",
            "GridCoordinates_t",
            None,
            ["CoordinateX", "CoordinateY", "CoordinateZ"]
                .iter()
                .enumerate()
                .map(|(i, c)| {
                    let raw = mesh.points().iter().flat_map(|p| p[i].to_le_bytes()).collect();
                    node(
                        c,
                        "DataArray_t",
                        Some(Data("R8", Dt::F64, vec![mesh.n_points() as u64], raw)),
                        vec![],
                    )
                })
                .collect(),
        ),
    ];
    // the element number of each face that a patch may name
    let mut face_element = vec![0i64; nf];
    match one_type {
        Some(v) => {
            let t = v[0].0;
            let conn: Vec<i64> = v.iter().flat_map(|x| x.1.iter().map(|&n| n as i64 + 1)).collect();
            zone_kids.push(section(type_name(t), t, 1, nc, &conn, None)?);
            let mut next = nc as i64 + 1;
            for (ft, k) in [(TRI_3, 3), (QUAD_4, 4)] {
                let faces: Vec<usize> = (ni..nf).filter(|&f| mesh.face_points(f).len() == k).collect();
                if faces.is_empty() {
                    continue;
                }
                let mut conn = Vec::new();
                for (i, &f) in faces.iter().enumerate() {
                    face_element[f] = next + i as i64;
                    conn.extend(mesh.face_points(f).iter().map(|&n| n as i64 + 1));
                }
                zone_kids.push(section(type_name(ft), ft, next, faces.len(), &conn, None)?);
                next += faces.len() as i64;
            }
        }
        None => {
            let (mut conn, mut off) = (Vec::new(), vec![0i64]);
            for f in 0..nf {
                face_element[f] = f as i64 + 1;
                conn.extend(mesh.face_points(f).iter().map(|&n| n as i64 + 1));
                off.push(conn.len() as i64);
            }
            zone_kids.push(section("NGON_n", NGON_N, 1, nf, &conn, Some(&off))?);
            let (mut conn, mut off) = (Vec::new(), vec![0i64]);
            for c in 0..nc {
                // positive where the cell owns the face: the stored loop's normal points out of the owner (SIDS 7.3)
                conn.extend(mesh.cell_faces(c).iter().map(|&f| {
                    let e = f as i64 + 1;
                    if mesh.owner()[f] == c {
                        e
                    } else {
                        -e
                    }
                }));
                off.push(conn.len() as i64);
            }
            zone_kids.push(section("NFACE_n", NFACE_N, nf as i64 + 1, nc, &conn, Some(&off))?);
        }
    }
    let mut bcs = Vec::new();
    for p in mesh.patches().iter().filter(|p| p.size > 0) {
        let ids: Vec<i64> = p.faces().map(|f| face_element[f]).collect();
        let list = i4(&ids, vec![ids.len() as u64, 1])?;
        bcs.push(node(
            &p.name,
            "BC_t",
            Some(c1(bc_type(&p.kind))),
            vec![
                node("GridLocation", "GridLocation_t", Some(c1("FaceCenter")), vec![]),
                node("PointList", "IndexArray_t", Some(list), vec![]),
            ],
        ));
    }
    if !bcs.is_empty() {
        zone_kids.push(node("ZoneBC", "ZoneBC_t", None, bcs));
    }
    let zone_data = i4(&[mesh.n_points() as i64, nc as i64, 0], vec![3, 1])?;
    let zone = node("Zone", "Zone_t", Some(zone_data), zone_kids);
    let base = node("Base", "CGNSBase_t", Some(i4_list(&[3, 3])?), vec![zone]);
    let version = Data("R4", Dt::F32, vec![1], 4.5f32.to_le_bytes().to_vec());
    let text = |s: &str, n: usize| {
        let mut raw = s.as_bytes().to_vec();
        raw.resize(n, 0);
        Node::Data {
            attrs: vec![],
            dt: Dt::I8,
            shape: vec![n as u64],
            raw,
        }
    };
    let root = Node::Group {
        attrs: vec![
            string_attr("name", "HDF5 MotherNode", 33),
            string_attr("label", "Root Node of HDF5 File", 33),
            string_attr("type", "MT", 3),
        ],
        kids: vec![
            (" format".into(), text("IEEE_LITTLE_32", 15)),
            (" hdf5version".into(), text("HDF5 Version 1.8.0", 33)),
            node("CGNSLibraryVersion", "CGNSLibraryVersion_t", Some(version), vec![]),
            base,
        ],
    };
    write(&root)
}

/// Write a mesh as a CGNS file in HDF5 form (see [`write_bytes`]); nothing is written when the mesh is refused.
pub fn write_file(path: impl AsRef<Path>, mesh: &Mesh) -> Result<()> {
    std::fs::write(path, write_bytes(mesh)?)?;
    Ok(())
}
