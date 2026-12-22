//! CGNS unstructured mesh reader, the HDF5 form (F-014, ADR 1214, part D of ADR 1210).
//!
//! Written from the public CGNS standard (cgns.org): the SIDS-to-HDF5 file mapping ("CGNS/HDF5"), the SIDS sections 3.3
//! (element numbering), 6.2 and 6.3 (base and zone), 7.1 and 7.3 (coordinates and elements) and 9.2 and 9.3 (boundary
//! conditions), and the node descriptions of the file mapping. Reads through [`crate::hdf5`]. One base, one unstructured
//! zone of 3-D cells; TETRA_4, PYRA_5, PENTA_6, HEXA_8, TRI_3 and QUAD_4, MIXED, NGON_n with NFACE_n; boundary
//! conditions by `PointList` or `PointRange` at `Vertex` or `FaceCenter` as patches. Anything else is refused by name.

use crate::hdf5::{Datatype, File, Object, Value};
use rcfd_core::vec3::Vec3;
use rcfd_core::{Error, Result};
use rcfd_mesh::mesh::MeshTopology;
use rcfd_mesh::{BoundarySpec, Mesh, PatchKind};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;

fn err<T>(what: impl std::fmt::Display, section: &str) -> Result<T> {
    Err(Error::Io(format!("cgns: {what} (CGNS SIDS section {section})")))
}

/// `ElementType_t` in the order of SIDS 7.3; a type's number is its position (ADR 1214, "The integer of each element
/// type").
const TYPES: [&str; 40] = [
    "ElementTypeNull",
    "ElementTypeUserDefined",
    "NODE",
    "BAR_2",
    "BAR_3",
    "TRI_3",
    "TRI_6",
    "QUAD_4",
    "QUAD_8",
    "QUAD_9",
    "TETRA_4",
    "TETRA_10",
    "PYRA_5",
    "PYRA_14",
    "PENTA_6",
    "PENTA_15",
    "PENTA_18",
    "HEXA_8",
    "HEXA_20",
    "HEXA_27",
    "MIXED",
    "PYRA_13",
    "NGON_n",
    "NFACE_n",
    "BAR_4",
    "TRI_9",
    "TRI_10",
    "QUAD_12",
    "QUAD_16",
    "TETRA_16",
    "TETRA_20",
    "PYRA_21",
    "PYRA_29",
    "PYRA_30",
    "PENTA_24",
    "PENTA_38",
    "PENTA_40",
    "HEXA_32",
    "HEXA_56",
    "HEXA_64",
];
const TRI_3: i64 = 5;
const QUAD_4: i64 = 7;
const TETRA_4: i64 = 10;
const PYRA_5: i64 = 12;
const PENTA_6: i64 = 14;
const HEXA_8: i64 = 17;
const MIXED: i64 = 20;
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

/// The name of a type number, or "unknown".
fn type_name(t: i64) -> &'static str {
    usize::try_from(t)
        .ok()
        .and_then(|i| TYPES.get(i))
        .copied()
        .unwrap_or("unknown")
}

/// Nodes per element of the fixed types this reader reads; every other type is refused by name.
fn npe(t: i64) -> Result<usize> {
    match t {
        TRI_3 => Ok(3),
        QUAD_4 | TETRA_4 => Ok(4),
        PYRA_5 => Ok(5),
        PENTA_6 => Ok(6),
        HEXA_8 => Ok(8),
        2..=4 => err(format!("element type {} is not read", type_name(t)), "7.3"),
        MIXED | NGON_N | NFACE_N => err(format!("element type {} inside a MIXED section", type_name(t)), "7.3"),
        6 | 8 | 9 | 11 | 13 | 15 | 16 | 18 | 19 | 21 | 24..=39 => err(
            format!("higher-order element type {}: linear elements are read", type_name(t)),
            "7.3",
        ),
        _ => err(format!("unknown element type {t}"), "7.3"),
    }
}

/// A numbered element of the zone.
enum Element {
    /// A face (TRI_3, QUAD_4, NGON_n): its 0-based nodes.
    Face(Vec<usize>),
    /// A standard cell: its faces as 0-based node loops.
    Cell(Vec<Vec<usize>>),
    /// An NFACE_n cell: its signed face element numbers.
    Poly(Vec<i64>),
}

fn label(o: &Object) -> Result<String> {
    Ok(o.attribute("label")?.to_strings()?.concat())
}

/// The CGNS children of a node: child groups whose names do not start with a space (the file mapping, "The CGNS Node
/// Mapping"), with their labels.
fn kids<'f>(o: &Object<'f>) -> Result<Vec<(String, String, Object<'f>)>> {
    let mut out = Vec::new();
    for name in o.children()? {
        if name.starts_with(' ') {
            continue;
        }
        let c = o.child(&name)?;
        if c.is_group() {
            out.push((name, label(&c)?, c));
        }
    }
    Ok(out)
}

fn by_label<'f>(o: &Object<'f>, lab: &str) -> Result<Vec<(String, Object<'f>)>> {
    Ok(kids(o)?
        .into_iter()
        .filter(|k| k.1 == lab)
        .map(|k| (k.0, k.2))
        .collect())
}

fn by_name<'f>(o: &Object<'f>, name: &str) -> Result<Option<Object<'f>>> {
    Ok(kids(o)?.into_iter().find(|k| k.0 == name).map(|k| k.2))
}

fn need<'f>(o: &Object<'f>, name: &str, section: &str) -> Result<Object<'f>> {
    by_name(o, name)?.map_or_else(|| err(format!("{}: no child node {name}", o.path()), section), Ok)
}

fn data(o: &Object) -> Result<Value> {
    o.child(" data")?.read()
}

fn ints(o: &Object) -> Result<Vec<i64>> {
    data(o)?.to_i64()
}

/// C1 data as text: an HDF5 string, or 1-byte integers (the type `H5T_NATIVE_CHAR` of the file mapping), trailing
/// zeros and spaces removed.
fn text(o: &Object) -> Result<String> {
    let v = data(o)?;
    let s = match v.dtype {
        Datatype::String { .. } => v.to_strings()?.concat(),
        Datatype::Integer { size: 1, .. } => String::from_utf8_lossy(v.bytes()).into_owned(),
        _ => {
            return Err(Error::Io(format!(
                "cgns: {}: {:?} data where C1 is expected",
                o.path(),
                v.dtype
            )))
        }
    };
    Ok(s.trim_end_matches(['\0', ' ']).to_string())
}

/// True for a file the mesh routes send to this reader (F-1232, ADR 1242 D1): the extension `cgns` in any letter case
/// and the 8 bytes of the HDF5 signature at the start of `head`. Every such file was refused by the routes before.
pub fn claims(path: &Path, head: &[u8]) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("cgns"))
        && head.starts_with(&crate::exodus::HDF5_SIGNATURE)
}

/// [`claims`] on the first 8 bytes of the file; false for a file that cannot be read.
pub fn claims_file(path: &Path) -> bool {
    use std::io::Read;
    let mut head = [0u8; 8];
    std::fs::File::open(path)
        .and_then(|mut f| f.read_exact(&mut head))
        .is_ok()
        && claims(path, &head)
}

/// Read a CGNS file in HDF5 form (see [`read_bytes`]).
pub fn read_file(path: impl AsRef<Path>) -> Result<Mesh> {
    read_file_keeping(path, &mut None)
}

/// [`read_file`], keeping a mesh that `Mesh::validate` refuses in `failed` (`Mesh::from_topology_keeping`; ADR 1298 D4).
pub fn read_file_keeping(path: impl AsRef<Path>, failed: &mut Option<MeshTopology>) -> Result<Mesh> {
    read(std::fs::read(path)?, failed).map(|(m, _)| m)
}

/// Read the bytes of a CGNS file in HDF5 form into a mesh: one `CGNSBase_t` of 3-D cells, one unstructured `Zone_t`.
pub fn read_bytes(bytes: Vec<u8>) -> Result<Mesh> {
    read_bytes_with_dropped(bytes).map(|(m, _)| m)
}

/// [`read_bytes`], with the elements that are not in the mesh, counted by type (ADR 1339): face elements that are a face of no
/// cell and that no `BC_t` names.
pub fn read_bytes_with_dropped(bytes: Vec<u8>) -> Result<(Mesh, Vec<(String, usize)>)> {
    read(bytes, &mut None)
}

fn read(bytes: Vec<u8>, failed: &mut Option<MeshTopology>) -> Result<(Mesh, Vec<(String, usize)>)> {
    let file = File::from_bytes(bytes)?;
    let root = file.root()?;
    let top = kids(&root)?;
    if let Some((_, _, v)) = top.iter().find(|k| k.1 == "CGNSLibraryVersion_t") {
        if data(v)?.to_f64()?.len() != 1 {
            return err("CGNSLibraryVersion does not hold one number", "6.1");
        }
    }
    let bases: Vec<_> = top.iter().filter(|k| k.1 == "CGNSBase_t").collect();
    let base = match bases.as_slice() {
        [] => return err("no CGNSBase_t node below the root", "6.2"),
        [b] => &b.2,
        more => {
            return err(
                format!("more than one CGNSBase_t ({}): one base is read", more.len()),
                "6.2",
            )
        }
    };
    let dims = ints(base)?;
    if dims != [3, 3] {
        return err(
            format!("CellDimension and PhysicalDimension {dims:?}: a volume mesh in 3-D ([3, 3]) is read"),
            "6.2",
        );
    }
    let zones = by_label(base, "Zone_t")?;
    let zone = match zones.as_slice() {
        [] => return err("no Zone_t node in the base", "6.3"),
        [z] => &z.1,
        more => {
            return err(
                format!("more than one Zone_t ({}): one zone is read", more.len()),
                "6.3",
            )
        }
    };
    let kind = match by_label(zone, "ZoneType_t")?.first() {
        Some((_, z)) => text(z)?,
        None => return err("the zone has no ZoneType_t node", "6.3"),
    };
    if kind == "Structured" {
        return err("a Structured zone: unstructured zones are read", "6.3");
    }
    if kind != "Unstructured" {
        return err(format!("zone type '{kind}'"), "6.3");
    }
    let size = ints(zone)?;
    let [nv, nc, _] = size[..] else {
        return err(
            format!("zone data {size:?}: VertexSize, CellSize, VertexSizeBoundary expected"),
            "6.3",
        );
    };
    let count = |v: i64, what: &str| usize::try_from(v).or_else(|_| err(format!("{what} {v}"), "6.3"));
    let (nv, nc) = (count(nv, "VertexSize")?, count(nc, "CellSize")?);

    let grid = need(zone, "GridCoordinates", "7.1")?;
    let mut xyz = Vec::new();
    for c in ["CoordinateX", "CoordinateY", "CoordinateZ"] {
        let v = data(&need(&grid, c, "7.1")?)?.to_f64()?;
        if v.len() != nv {
            return err(format!("{c} has {} values, VertexSize is {nv}", v.len()), "7.1");
        }
        xyz.push(v);
    }
    let points: Vec<Vec3> = (0..nv).map(|i| [xyz[0][i], xyz[1][i], xyz[2][i]]).collect();
    let node = |n: i64| -> Result<usize> {
        match usize::try_from(n) {
            Ok(k) if (1..=nv).contains(&k) => Ok(k - 1),
            _ => err(format!("node number {n} outside 1..{nv}"), "3.3"),
        }
    };
    let element = |t: i64, nodes: &[i64]| -> Result<Element> {
        let nodes: Vec<usize> = nodes.iter().map(|&n| node(n)).collect::<Result<_>>()?;
        let table = match t {
            TRI_3 | QUAD_4 => return Ok(Element::Face(nodes)),
            TETRA_4 => TETRA_FACES,
            PYRA_5 => PYRA_FACES,
            PENTA_6 => PENTA_FACES,
            _ => HEXA_FACES,
        };
        Ok(Element::Cell(
            table.iter().map(|f| f.iter().map(|&i| nodes[i]).collect()).collect(),
        ))
    };

    let mut elements: BTreeMap<i64, Element> = BTreeMap::new();
    for (name, sec) in by_label(zone, "Elements_t")? {
        let head = ints(&sec)?;
        let [t, _] = head[..] else {
            return err(
                format!("Elements_t {name}: data {head:?}, [ElementType, ElementSizeBoundary] expected"),
                "7.3",
            );
        };
        let range = ints(&need(&sec, "ElementRange", "7.3")?)?;
        let [first, last] = range[..] else {
            return err(format!("Elements_t {name}: ElementRange {range:?}"), "7.3");
        };
        if first < 1 || last < first {
            return err(format!("Elements_t {name}: ElementRange [{first}, {last}]"), "7.3");
        }
        let n = usize::try_from(last - first + 1).or_else(|_| err("ElementRange too large", "7.3"))?;
        let conn = ints(&need(&sec, "ElementConnectivity", "7.3")?)?;
        let offsets = if matches!(t, MIXED | NGON_N | NFACE_N) {
            let Some(o) = by_name(&sec, "ElementStartOffset")? else {
                return err(
                    format!("Elements_t {name} of type {}: no ElementStartOffset", type_name(t)),
                    "7.3",
                );
            };
            let off = ints(&o)?;
            let ok = off.len() == n + 1
                && off.first() == Some(&0)
                && off.windows(2).all(|w| w[0] <= w[1])
                && off.last() == Some(&(conn.len() as i64));
            if !ok {
                return err(
                    format!("Elements_t {name}: ElementStartOffset does not fit the connectivity"),
                    "7.3",
                );
            }
            off.into_iter().map(|x| x as usize).collect()
        } else {
            let k = npe(t)?;
            if conn.len() != n * k {
                return err(
                    format!(
                        "Elements_t {name}: {} connectivity values for {n} elements of {k} nodes",
                        conn.len()
                    ),
                    "7.3",
                );
            }
            (0..=n).map(|i| i * k).collect::<Vec<usize>>()
        };
        for (i, w) in offsets.windows(2).enumerate() {
            let s = &conn[w[0]..w[1]];
            let e = match t {
                MIXED => {
                    let Some((&tt, nodes)) = s.split_first() else {
                        return err(format!("Elements_t {name}: an empty MIXED element"), "7.3");
                    };
                    if nodes.len() != npe(tt)? {
                        return err(
                            format!("Elements_t {name}: a {} with {} nodes", type_name(tt), nodes.len()),
                            "7.3",
                        );
                    }
                    element(tt, nodes)?
                }
                NGON_N if s.len() < 3 => return err(format!("Elements_t {name}: a face of {} nodes", s.len()), "7.3"),
                NGON_N => Element::Face(s.iter().map(|&x| node(x)).collect::<Result<_>>()?),
                NFACE_N => Element::Poly(s.to_vec()),
                _ => element(t, s)?,
            };
            if elements.insert(first + i as i64, e).is_some() {
                return err(
                    format!("Elements_t {name}: element {} is numbered twice", first + i as i64),
                    "7.3",
                );
            }
        }
    }

    let mut cells: Vec<Vec<Vec<usize>>> = Vec::new();
    for e in elements.values() {
        match e {
            Element::Face(_) => {}
            Element::Cell(f) => cells.push(f.clone()),
            Element::Poly(ids) => {
                let faces = ids
                    .iter()
                    .map(|id| match elements.get(&id.abs()) {
                        Some(Element::Face(f)) => Ok(f.clone()),
                        _ => err(format!("NFACE_n face number {id} names no face element"), "7.3"),
                    })
                    .collect::<Result<_>>()?;
                cells.push(faces);
            }
        }
    }
    if cells.len() != nc {
        return err(
            format!("CellSize is {nc}, the zone has {} volume elements", cells.len()),
            "6.3",
        );
    }

    let mut patches = Vec::new();
    let mut named: HashSet<i64> = HashSet::new();
    if let Some((_, zbc)) = by_label(zone, "ZoneBC_t")?.first() {
        let mut bcs = by_label(zbc, "BC_t")?;
        bcs.sort_by(|a, b| a.0.cmp(&b.0)); // HDF5 keeps no order of children (the file mapping, "The Child Table")
        for (name, bc) in bcs {
            let bctype = text(&bc)?;
            let location = match by_label(&bc, "GridLocation_t")?.first() {
                Some((_, g)) => text(g)?,
                None => "Vertex".to_string(),
            };
            let ids: Vec<i64> = match (by_name(&bc, "PointRange")?, by_name(&bc, "PointList")?) {
                (Some(r), None) => match ints(&r)?[..] {
                    [a, b] if a <= b => (a..=b).collect(),
                    ref v => return err(format!("BC_t {name}: PointRange {v:?}"), "9.3"),
                },
                (None, Some(l)) => ints(&l)?,
                _ => {
                    return err(
                        format!("BC_t {name}: one of PointRange and PointList, not both or neither"),
                        "9.3",
                    )
                }
            };
            let faces = match location.as_str() {
                "FaceCenter" => {
                    named.extend(&ids);
                    ids.iter()
                        .map(|i| match elements.get(i) {
                            Some(Element::Face(f)) => Ok(f.clone()),
                            _ => err(format!("BC_t {name}: element {i} is not a face element"), "9.3"),
                        })
                        .collect::<Result<Vec<_>>>()?
                }
                "Vertex" => {
                    let set: HashSet<usize> = ids.iter().map(|&n| node(n)).collect::<Result<_>>()?;
                    boundary_faces(&cells)
                        .into_iter()
                        .filter(|f| f.iter().all(|p| set.contains(p)))
                        .collect()
                }
                other => {
                    return err(
                        format!("BC_t {name}: GridLocation {other} is not read (Vertex and FaceCenter are)"),
                        "9.3",
                    )
                }
            };
            patches.push(BoundarySpec {
                name,
                kind: patch_kind(&bctype),
                faces,
            });
        }
    }
    let dropped = dropped_faces(&elements, &named, &cells);
    Ok((
        Mesh::from_cell_faces_keeping(points, &cells, &patches, failed)?,
        dropped,
    ))
}

/// The face elements that no `BC_t` names (`named`) and that are a face of no cell, by type (ADR 1339 D1).
fn dropped_faces(
    elements: &BTreeMap<i64, Element>,
    named: &HashSet<i64>,
    cells: &[Vec<Vec<usize>>],
) -> Vec<(String, usize)> {
    let key = |f: &[usize]| {
        let mut k = f.to_vec();
        k.sort_unstable();
        k
    };
    let mut left: Vec<Vec<usize>> = Vec::new();
    for (id, e) in elements {
        if let (Element::Face(f), false) = (e, named.contains(id)) {
            left.push(key(f));
        }
    }
    if left.is_empty() {
        return Vec::new();
    }
    let used: HashSet<Vec<usize>> = cells.iter().flatten().map(|f| key(f)).collect();
    let mut by: BTreeMap<&str, usize> = BTreeMap::new();
    for f in left.iter().filter(|f| !used.contains(*f)) {
        let kind = match f.len() {
            3 => "TRI_3",
            4 => "QUAD_4",
            _ => "NGON_n",
        };
        *by.entry(kind).or_default() += 1;
    }
    by.into_iter().map(|(k, n)| (k.to_string(), n)).collect()
}

/// The faces of exactly one cell, in the order the cells first meet them.
fn boundary_faces(cells: &[Vec<Vec<usize>>]) -> Vec<Vec<usize>> {
    let key = |f: &[usize]| {
        let mut k = f.to_vec();
        k.sort_unstable();
        k
    };
    let mut seen: HashMap<Vec<usize>, usize> = HashMap::new();
    for f in cells.iter().flatten() {
        *seen.entry(key(f)).or_default() += 1;
    }
    cells.iter().flatten().filter(|f| seen[&key(f)] == 1).cloned().collect()
}

/// The patch kind of a `BCType_t` name (SIDS 9.7).
fn patch_kind(bctype: &str) -> PatchKind {
    match bctype {
        t if t.starts_with("BCWall") => PatchKind::Wall,
        t if t.starts_with("BCInflow") || t == "BCTunnelInflow" => PatchKind::Inlet,
        t if t.starts_with("BCOutflow") || t == "BCTunnelOutflow" => PatchKind::Outlet,
        "BCSymmetryPlane" => PatchKind::Symmetry,
        _ => PatchKind::Generic,
    }
}
