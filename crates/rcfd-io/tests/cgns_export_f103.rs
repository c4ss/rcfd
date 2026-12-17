//! ADR 1216, F-103: the CGNS/HDF5 unstructured mesh export `rcfd_io::cgns_write` (part E of ADR 1210).
//!
//! Rows E1, E2, E3, R and N1 of the registration (with its Amendment 1). The fixtures are built here by
//! `Mesh::from_cell_faces`; the round trips read back through parts A and D (`rcfd_io::cgns::read_bytes`); E3 and N1 walk
//! the written bytes with this file's own reader of the HDF5 specification's fixed fields, which shares no code with
//! `rcfd_io::hdf5`. Each test prints its numbers and `met` or `MISSED` before its one assertion.

use rcfd_io::cgns::read_bytes;
use rcfd_io::cgns_write::write_bytes;
use rcfd_io::hdf5::File;
use rcfd_io::native_mesh::mesh_differences;
use rcfd_mesh::mesh::polygon_geometry;
use rcfd_mesh::quality::check_mesh;
use rcfd_mesh::{BoundarySpec, Mesh, PatchKind};
use std::collections::{BTreeMap, BTreeSet, HashMap};

type P = [f64; 3];
/// A parsed attribute: class, size, signed, dims, data.
type AttrMap = BTreeMap<String, (u64, u64, bool, Vec<u64>, Vec<u8>)>;
type Case = (&'static str, Mesh, &'static [(&'static str, i64)]);

fn row(ok: bool) -> &'static str {
    if ok {
        "met"
    } else {
        "MISSED"
    }
}

// ---- fixtures -------------------------------------------------------------------------------------------------------

/// Faces of a cell from a corner table (SIDS 3.3.3) over its nodes.
fn faces(table: &[&[usize]], nodes: &[usize]) -> Vec<Vec<usize>> {
    table.iter().map(|f| f.iter().map(|&i| nodes[i]).collect()).collect()
}
const TET: &[&[usize]] = &[&[0, 2, 1], &[0, 1, 3], &[1, 2, 3], &[2, 0, 3]];
const PYR: &[&[usize]] = &[&[0, 3, 2, 1], &[0, 1, 4], &[1, 2, 4], &[2, 3, 4], &[3, 0, 4]];
const PEN: &[&[usize]] = &[&[0, 1, 4, 3], &[1, 2, 5, 4], &[2, 0, 3, 5], &[0, 2, 1], &[3, 4, 5]];
const HEX: &[&[usize]] = &[
    &[0, 3, 2, 1],
    &[0, 1, 5, 4],
    &[1, 2, 6, 5],
    &[2, 3, 7, 6],
    &[0, 4, 7, 3],
    &[4, 5, 6, 7],
];

type Pick = fn(&P) -> bool;

/// A mesh from its cells; each boundary face goes to the first patch whose test holds at all its points.
fn build(points: Vec<P>, cells: Vec<Vec<Vec<usize>>>, patches: &[(&str, PatchKind, Pick)]) -> Mesh {
    let key = |f: &Vec<usize>| {
        let mut k = f.clone();
        k.sort_unstable();
        k
    };
    let mut count: HashMap<Vec<usize>, usize> = HashMap::new();
    for f in cells.iter().flatten() {
        *count.entry(key(f)).or_default() += 1;
    }
    let mut specs: Vec<BoundarySpec> = patches
        .iter()
        .map(|(n, k, _)| BoundarySpec {
            name: n.to_string(),
            kind: k.clone(),
            faces: vec![],
        })
        .collect();
    for f in cells.iter().flatten().filter(|f| count[&key(f)] == 1) {
        let i = patches
            .iter()
            .position(|p| f.iter().all(|&n| (p.2)(&points[n])))
            .expect("every boundary face has a patch");
        specs[i].faces.push(f.clone());
    }
    Mesh::from_cell_faces(points, &cells, &specs).expect("fixture mesh")
}

fn cube_points() -> Vec<P> {
    (0..8)
        .map(|i| [(i & 1) as f64, ((i >> 1) & 1) as f64, ((i >> 2) & 1) as f64])
        .collect()
}

/// H1: [0, 2]^3 in 8 unit cubes; `walls` may be renamed (row R).
fn h1(walls: &str) -> Mesh {
    let id = |i: usize, j: usize, k: usize| i + 3 * j + 9 * k;
    let mut pts = Vec::new();
    for k in 0..3 {
        for j in 0..3 {
            for i in 0..3 {
                pts.push([i as f64, j as f64, k as f64]);
            }
        }
    }
    let mut cells = Vec::new();
    for c in 0..2 {
        for b in 0..2 {
            for a in 0..2 {
                let n = [
                    id(a, b, c),
                    id(a + 1, b, c),
                    id(a + 1, b + 1, c),
                    id(a, b + 1, c),
                    id(a, b, c + 1),
                    id(a + 1, b, c + 1),
                    id(a + 1, b + 1, c + 1),
                    id(a, b + 1, c + 1),
                ];
                cells.push(faces(HEX, &n));
            }
        }
    }
    build(
        pts,
        cells,
        &[
            ("inlet", PatchKind::Inlet, |p| p[0] == 0.0),
            ("outlet", PatchKind::Outlet, |p| p[0] == 2.0),
            (walls, PatchKind::Wall, |_| true),
        ],
    )
}

/// T1: the unit cube in 6 tetrahedra around the diagonal from point 0 to point 7.
fn t1() -> Mesh {
    let tets = [
        [0, 1, 3, 7],
        [0, 1, 5, 7],
        [0, 2, 3, 7],
        [0, 2, 6, 7],
        [0, 4, 5, 7],
        [0, 4, 6, 7],
    ];
    let cells = tets.iter().map(|t| faces(TET, t)).collect();
    build(cube_points(), cells, &[("box", PatchKind::Wall, |_| true)])
}

/// The two prisms of the unit cube cut along x = y.
fn prisms() -> Vec<Vec<Vec<usize>>> {
    vec![faces(PEN, &[0, 1, 3, 4, 5, 7]), faces(PEN, &[0, 3, 2, 4, 7, 6])]
}

/// W1: two prisms.
fn w1() -> Mesh {
    build(cube_points(), prisms(), &[("box", PatchKind::Symmetry, |_| true)])
}

/// Y1: six pyramids from the cube's faces to its centre.
fn y1() -> Mesh {
    let mut pts = cube_points();
    pts.push([0.5, 0.5, 0.5]);
    let bases = [
        [0, 1, 3, 2],
        [4, 5, 7, 6],
        [0, 1, 5, 4],
        [2, 3, 7, 6],
        [0, 2, 6, 4],
        [1, 3, 7, 5],
    ];
    let cells = bases.iter().map(|b| faces(PYR, &[b[0], b[1], b[2], b[3], 8])).collect();
    build(pts, cells, &[("box", PatchKind::Generic, |_| true)])
}

/// P1: a cube and a 9-faced cell above it (its top split into 4 quadrilaterals); cell volumes 1 and 1.
fn p1() -> Mesh {
    let mut pts: Vec<P> = (0..8)
        .map(|i| [(i & 1) as f64, ((i >> 1) & 1) as f64, ((i >> 2) & 1) as f64])
        .collect();
    pts.extend([
        [0.0, 0.0, 2.0],
        [1.0, 0.0, 2.0],
        [0.0, 1.0, 2.0],
        [1.0, 1.0, 2.0],
        [0.5, 0.0, 2.0],
        [1.0, 0.5, 2.0],
        [0.5, 1.0, 2.0],
        [0.0, 0.5, 2.0],
        [0.5, 0.5, 2.0],
    ]);
    let lower = faces(HEX, &[0, 1, 3, 2, 4, 5, 7, 6]);
    let upper = vec![
        vec![4, 5, 7, 6],
        vec![4, 5, 9, 12, 8],
        vec![5, 7, 11, 13, 9],
        vec![7, 6, 10, 14, 11],
        vec![6, 4, 8, 15, 10],
        vec![8, 12, 16, 15],
        vec![12, 9, 13, 16],
        vec![16, 13, 11, 14],
        vec![15, 16, 14, 10],
    ];
    build(
        pts,
        vec![lower, upper],
        &[
            ("bottom", PatchKind::Inlet, |p| p[2] == 0.0),
            ("lid", PatchKind::Outlet, |p| p[2] == 2.0),
            ("sides", PatchKind::Wall, |_| true),
        ],
    )
}

/// M1: two prisms and a tetrahedron on the first prism's top; cell volumes 1/2, 1/2, 1/6.
fn m1() -> Mesh {
    let mut pts = cube_points();
    pts.push([2.0 / 3.0, 1.0 / 3.0, 2.0]);
    let mut cells = prisms();
    cells.push(faces(TET, &[4, 5, 7, 8]));
    build(
        pts,
        cells,
        &[
            ("base", PatchKind::Symmetry, |p| p[2] == 0.0),
            ("walls", PatchKind::Generic, |_| true),
        ],
    )
}

// ---- comparisons ----------------------------------------------------------------------------------------------------

/// The canonical form of ADR 1216: points by bits; per face (by its sorted node set) its loop rotated to start at its
/// least node, owner, neighbour or patch; patches by name, kind, start, size.
#[allow(clippy::type_complexity)]
fn canon(
    m: &Mesh,
) -> (
    Vec<[u64; 3]>,
    BTreeMap<Vec<usize>, (Vec<usize>, usize, String)>,
    Vec<String>,
) {
    let pts = m.points().iter().map(|p| p.map(f64::to_bits)).collect();
    let mut f = BTreeMap::new();
    for i in 0..m.n_faces() {
        let l = m.face_points(i);
        let s = (0..l.len()).min_by_key(|&k| l[k]).unwrap();
        let rot: Vec<usize> = (0..l.len()).map(|k| l[(s + k) % l.len()]).collect();
        let mut key = l.to_vec();
        key.sort_unstable();
        let other = if i < m.n_internal_faces() {
            format!("cell {}", m.neighbour()[i])
        } else {
            format!("patch {}", m.patch_of_face(i).unwrap().name)
        };
        f.insert(key, (rot, m.owner()[i], other));
    }
    let p = m
        .patches()
        .iter()
        .map(|p| format!("{} {:?} {} {}", p.name, p.kind, p.start, p.size))
        .collect();
    (pts, f, p)
}

fn ints(f: &File, path: &str) -> Vec<i64> {
    f.object(path).unwrap().read().unwrap().to_i64().unwrap()
}

/// The element sections of the written file: name and type number.
fn sections(f: &File) -> BTreeMap<String, i64> {
    let zone = f.object("/Base/Zone").unwrap();
    let mut out = BTreeMap::new();
    for n in zone.children().unwrap() {
        let c = zone.child(&n).unwrap();
        if c.is_group() && c.attribute("label").unwrap().to_strings().unwrap().concat() == "Elements_t" {
            out.insert(n.clone(), ints(f, &format!("/Base/Zone/{n}/ data"))[0]);
        }
    }
    out
}

#[test]
fn e1_ngon_n_nface_n_round_trip_is_bit_identical() {
    let mut ok = true;
    for (name, m, vols) in [("P1", p1(), vec![1.0, 1.0]), ("M1", m1(), vec![0.5, 0.5, 1.0 / 6.0])] {
        let bytes = write_bytes(&m).unwrap();
        let back = read_bytes(bytes.clone()).unwrap();
        let diff = mesh_differences(&m, &back);
        let f011 = check_mesh(&back).is_ok();
        let f = File::from_bytes(bytes).unwrap();
        let secs = sections(&f);
        let types_ok = secs.get("NGON_n") == Some(&22) && secs.get("NFACE_n") == Some(&23) && secs.len() == 2;
        // volumes from the signed NFACE_n faces over the NGON_n loops (SIDS 7.3)
        let (gc, go) = (
            ints(&f, "/Base/Zone/NGON_n/ElementConnectivity/ data"),
            ints(&f, "/Base/Zone/NGON_n/ElementStartOffset/ data"),
        );
        let (cc, co) = (
            ints(&f, "/Base/Zone/NFACE_n/ElementConnectivity/ data"),
            ints(&f, "/Base/Zone/NFACE_n/ElementStartOffset/ data"),
        );
        let mut worst = 0.0f64;
        let mut positive = true;
        for (c, want) in vols.iter().enumerate() {
            let mut v = 0.0;
            for &s in &cc[co[c] as usize..co[c + 1] as usize] {
                let e = (s.unsigned_abs() - 1) as usize;
                let lp: Vec<usize> = gc[go[e] as usize..go[e + 1] as usize]
                    .iter()
                    .map(|&n| n as usize - 1)
                    .collect();
                let (fc, sf) = polygon_geometry(m.points(), &lp);
                v += s.signum() as f64 * (fc[0] * sf[0] + fc[1] * sf[1] + fc[2] * sf[2]) / 3.0;
            }
            positive &= v > 0.0;
            worst = worst.max((v - want).abs() / want);
        }
        let met = diff.is_empty() && f011 && types_ok && positive && worst <= 1e-9;
        ok &= met;
        println!(
            "E1 {name}: differences {:?}; F-011 {f011}; sections {secs:?}; volume worst relative error {worst:.3e}, all positive {positive}: {}",
            diff,
            row(met)
        );
    }
    assert!(ok);
}

#[test]
fn e2_standard_element_types_round_trip() {
    let cases: [Case; 4] = [
        ("H1", h1("walls"), &[("HEXA_8", 17), ("QUAD_4", 7)]),
        ("T1", t1(), &[("TETRA_4", 10), ("TRI_3", 5)]),
        ("W1", w1(), &[("PENTA_6", 14), ("QUAD_4", 7), ("TRI_3", 5)]),
        ("Y1", y1(), &[("PYRA_5", 12), ("QUAD_4", 7)]),
    ];
    let mut ok = true;
    for (name, m, want) in cases {
        let bytes = write_bytes(&m).unwrap();
        let back = read_bytes(bytes.clone()).unwrap();
        let same = canon(&m) == canon(&back);
        let f011 = check_mesh(&back).is_ok();
        let secs = sections(&File::from_bytes(bytes).unwrap());
        let want: BTreeMap<String, i64> = want.iter().map(|(n, t)| (n.to_string(), *t)).collect();
        let met = same && f011 && secs == want;
        ok &= met;
        println!(
            "E2 {name}: canonical forms equal {same}; F-011 {f011}; sections {secs:?}: {}",
            row(met)
        );
    }
    assert!(ok);
}

// ---- the byte walk of E3 and N1, from the HDF5 File Format Specification 3.0 --------------------------------------

const UNDEF: u64 = u64::MAX;

/// An expected CGNS node: name, label, type and the shape of its data.
struct Exp {
    name: String,
    label: &'static str,
    ty: &'static str,
    shape: Vec<u64>,
    kids: Vec<Exp>,
}

fn e(name: &str, label: &'static str, ty: &'static str, shape: &[u64], kids: Vec<Exp>) -> Exp {
    Exp {
        name: name.into(),
        label,
        ty,
        shape: shape.to_vec(),
        kids,
    }
}

/// The tree the test expects for a mesh, from the registration's design (sources 2, 6 and X0).
fn expected(m: &Mesh, standard: Option<(&str, usize)>) -> Exp {
    let (nv, nc, nf) = (m.n_points() as u64, m.n_cells() as u64, m.n_faces() as u64);
    let arr = |n: &str, len: u64| e(n, "DataArray_t", "I4", &[len], vec![]);
    let range = e("ElementRange", "IndexRange_t", "I4", &[2], vec![]);
    let mut zone = vec![
        e("ZoneType", "ZoneType_t", "C1", &[12], vec![]),
        e(
            "GridCoordinates",
            "GridCoordinates_t",
            "MT",
            &[],
            ["CoordinateX", "CoordinateY", "CoordinateZ"]
                .iter()
                .map(|c| e(c, "DataArray_t", "R8", &[nv], vec![]))
                .collect(),
        ),
    ];
    let loops: u64 = (0..m.n_faces()).map(|f| m.face_points(f).len() as u64).sum();
    match standard {
        Some((t, npe)) => {
            zone.push(e(
                t,
                "Elements_t",
                "I4",
                &[2],
                vec![range, arr("ElementConnectivity", nc * npe as u64)],
            ));
            for (k, t) in [(3, "TRI_3"), (4, "QUAD_4")] {
                let n = (m.n_internal_faces()..m.n_faces())
                    .filter(|&f| m.face_points(f).len() == k)
                    .count() as u64;
                if n > 0 {
                    let r = e("ElementRange", "IndexRange_t", "I4", &[2], vec![]);
                    zone.push(e(
                        t,
                        "Elements_t",
                        "I4",
                        &[2],
                        vec![r, arr("ElementConnectivity", n * k as u64)],
                    ));
                }
            }
        }
        None => {
            let cf: u64 = (0..m.n_cells()).map(|c| m.cell_faces(c).len() as u64).sum();
            let r = || e("ElementRange", "IndexRange_t", "I4", &[2], vec![]);
            zone.push(e(
                "NGON_n",
                "Elements_t",
                "I4",
                &[2],
                vec![
                    r(),
                    arr("ElementConnectivity", loops),
                    arr("ElementStartOffset", nf + 1),
                ],
            ));
            zone.push(e(
                "NFACE_n",
                "Elements_t",
                "I4",
                &[2],
                vec![r(), arr("ElementConnectivity", cf), arr("ElementStartOffset", nc + 1)],
            ));
        }
    }
    let bcs = m
        .patches()
        .iter()
        .map(|p| {
            let t = match p.kind {
                PatchKind::Wall => 6,
                PatchKind::Inlet => 8,
                PatchKind::Outlet => 9,
                PatchKind::Symmetry => 15,
                _ => 9,
            };
            e(
                &p.name,
                "BC_t",
                "C1",
                &[t],
                vec![
                    e("GridLocation", "GridLocation_t", "C1", &[10], vec![]),
                    e("PointList", "IndexArray_t", "I4", &[p.size as u64, 1], vec![]),
                ],
            )
        })
        .collect();
    zone.push(e("ZoneBC", "ZoneBC_t", "MT", &[], bcs));
    let base = e(
        "Base",
        "CGNSBase_t",
        "I4",
        &[2],
        vec![e("Zone", "Zone_t", "I4", &[3, 1], zone)],
    );
    e(
        "HDF5 MotherNode",
        "Root Node of HDF5 File",
        "MT",
        &[],
        vec![
            e("CGNSLibraryVersion", "CGNSLibraryVersion_t", "R4", &[1], vec![]),
            base,
        ],
    )
}

struct Walk<'a> {
    b: &'a [u8],
    errs: Vec<String>,
    paths: BTreeSet<String>,
    leaf_k: u64,
}

impl Walk<'_> {
    fn get(&self, at: u64, n: u64) -> Option<&[u8]> {
        self.b
            .get(usize::try_from(at).ok()?..usize::try_from(at.checked_add(n)?).ok()?)
    }
    fn u(&self, at: u64, n: u64) -> Option<u64> {
        let s = self.get(at, n)?;
        Some(s.iter().rev().fold(0u64, |a, &x| (a << 8) | x as u64))
    }
    fn bad(&mut self, what: String) {
        self.errs.push(what);
    }

    /// The messages of a version 1 object header (IV.A.1.a): (type, flags, data address, data size).
    fn header(&mut self, at: u64, path: &str) -> Vec<(u64, u64, u64, u64)> {
        let mut out = Vec::new();
        let (Some(1), Some(count), Some(size)) = (self.u(at, 1), self.u(at + 2, 2), self.u(at + 8, 4)) else {
            self.bad(format!("{path}: no version 1 object header at {at}"));
            return out;
        };
        let mut p = at + 16;
        while p < at + 16 + size {
            let (Some(t), Some(s), Some(fl)) = (self.u(p, 2), self.u(p + 2, 2), self.u(p + 4, 1)) else {
                self.bad(format!("{path}: header message beyond the file at {p}"));
                return out;
            };
            if s % 8 != 0 {
                self.bad(format!("{path}: message size {s} not a multiple of 8"));
            }
            out.push((t, fl, p + 8, s));
            p += 8 + s;
        }
        if out.len() as u64 != count {
            self.bad(format!("{path}: {} messages, the header says {count}", out.len()));
        }
        out
    }

    /// Attributes (IV.A.2.m version 1): name -> (class, size, signed, dims, data).
    fn attrs(&mut self, msgs: &[(u64, u64, u64, u64)], path: &str) -> AttrMap {
        let mut out = BTreeMap::new();
        for &(t, _, d, _) in msgs.iter().filter(|m| m.0 == 0x000C) {
            let _ = t;
            let r = (|| {
                if self.u(d, 1)? != 1 {
                    return None;
                }
                let (nl, tl, sl) = (self.u(d + 2, 2)?, self.u(d + 4, 2)?, self.u(d + 6, 2)?);
                let pad = |x: u64| x.div_ceil(8) * 8;
                let name = String::from_utf8_lossy(self.get(d + 8, nl - 1)?).into_owned();
                let dt = d + 8 + pad(nl);
                let ds = dt + pad(tl);
                let raw = ds + pad(sl);
                let class = self.u(dt, 1)? & 0x0f;
                let signed = self.u(dt + 1, 1)? & 0x08 != 0;
                let size = self.u(dt + 4, 4)?;
                let rank = self.u(ds + 1, 1)?;
                let dims: Vec<u64> = (0..rank).map(|i| self.u(ds + 8 + 8 * i, 8)).collect::<Option<_>>()?;
                let n: u64 = dims.iter().product::<u64>() * size;
                let data = self.get(raw, n)?.to_vec();
                Some((name, (class, size, signed, dims, data)))
            })();
            match r {
                Some((n, v)) => {
                    out.insert(n, v);
                }
                None => self.bad(format!("{path}: an attribute message that does not parse")),
            }
        }
        out
    }

    fn check_string(&mut self, a: &AttrMap, key: &str, size: u64, want: &str, path: &str) {
        match a.get(key) {
            Some((3, s, _, dims, data)) if *s == size && dims.is_empty() => {
                let mut w = want.as_bytes().to_vec();
                w.resize(size as usize, 0);
                if *data != w {
                    self.bad(format!(
                        "{path}: attribute {key} is {:?}, expected {want:?}",
                        String::from_utf8_lossy(data)
                    ));
                }
            }
            other => self.bad(format!(
                "{path}: attribute {key} is {:?}, expected a scalar string of {size}",
                other.map(|o| (o.0, o.1, &o.3))
            )),
        }
    }

    /// Check a group node and its children against the expected node (III.A.1 to III.D, IV.A.2.r).
    fn group(&mut self, at: u64, path: &str, exp: &Exp, root: bool) {
        self.paths.insert(path.to_string());
        let msgs = self.header(at, path);
        let a = self.attrs(&msgs, path);
        self.check_string(&a, "name", 33, &exp.name, path);
        self.check_string(&a, "label", 33, exp.label, path);
        self.check_string(&a, "type", 3, exp.ty, path);
        if !root {
            match a.get("flags") {
                Some((0, 4, true, d, v)) if *d == [1] && *v == 1i32.to_le_bytes() => {}
                other => self.bad(format!("{path}: flags {other:?}")),
            }
        }
        let Some(&(_, _, st, _)) = msgs.iter().find(|m| m.0 == 0x0011) else {
            self.bad(format!("{path}: no symbol table message"));
            return;
        };
        let (Some(tree), Some(heap)) = (self.u(st, 8), self.u(st + 8, 8)) else {
            return self.bad(format!("{path}: symbol table message beyond the file"));
        };
        if self.get(heap, 4) != Some(b"HEAP") || self.u(heap + 4, 1) != Some(0) {
            return self.bad(format!("{path}: no version 0 HEAP at {heap}"));
        }
        let (seg_len, seg) = (self.u(heap + 8, 8).unwrap_or(0), self.u(heap + 24, 8).unwrap_or(UNDEF));
        if self.get(tree, 4) != Some(b"TREE") || self.u(tree + 4, 2) != Some(0) {
            return self.bad(format!("{path}: no TREE of type 0, level 0 at {tree}"));
        }
        let used = self.u(tree + 6, 2).unwrap_or(0);
        let mut names = Vec::new();
        if used > 0 {
            let (k0, snod, k1) = (
                self.u(tree + 24, 8),
                self.u(tree + 32, 8).unwrap_or(UNDEF),
                self.u(tree + 40, 8),
            );
            if used != 1 || k0 != Some(0) || self.get(snod, 4) != Some(b"SNOD") || self.u(snod + 4, 1) != Some(1) {
                return self.bad(format!("{path}: B-tree or SNOD malformed"));
            }
            let n = self.u(snod + 6, 2).unwrap_or(0);
            if n > 2 * self.leaf_k {
                self.bad(format!("{path}: {n} symbols in a node of 2K = {}", 2 * self.leaf_k));
            }
            let mut last_off = 0;
            for i in 0..n {
                let en = snod + 8 + 40 * i;
                let (Some(off), Some(addr), Some(cache)) = (self.u(en, 8), self.u(en + 8, 8), self.u(en + 16, 4))
                else {
                    return self.bad(format!("{path}: SNOD entry beyond the file"));
                };
                if off >= seg_len {
                    return self.bad(format!("{path}: name offset {off} outside the heap"));
                }
                let name = self
                    .get(seg + off, seg_len - off)
                    .map(|s| s.split(|&c| c == 0).next().unwrap_or(&[]).to_vec())
                    .unwrap_or_default();
                names.push((name, addr, cache, en));
                last_off = off;
            }
            if k1 != Some(last_off) {
                self.bad(format!(
                    "{path}: B-tree key 1 {k1:?} is not the last name's offset {last_off}"
                ));
            }
            if !names.windows(2).all(|w| w[0].0 < w[1].0) {
                self.bad(format!("{path}: SNOD names not strictly increasing"));
            }
        }
        let mut seen = BTreeSet::new();
        for (name, addr, cache, en) in names {
            let name = String::from_utf8_lossy(&name).into_owned();
            seen.insert(name.clone());
            let sub = if path == "/" {
                format!("/{name}")
            } else {
                format!("{path}/{name}")
            };
            if name == " data" {
                if cache != 0 {
                    self.bad(format!("{sub}: cache type {cache}"));
                }
                self.dataset(addr, &sub, exp.ty, &exp.shape);
            } else if name == " format" || name == " hdf5version" {
                self.dataset(addr, &sub, "C1", &[if name == " format" { 15 } else { 33 }]);
            } else if let Some(k) = exp.kids.iter().find(|k| k.name == name) {
                // cache type 1 holds the child's B-tree and heap (III.C)
                if cache != 1 {
                    self.bad(format!("{sub}: cache type {cache}"));
                }
                let _ = en;
                self.group(addr, &sub, k, false);
            } else {
                self.paths.insert(sub);
            }
        }
        let has_data = exp.ty != "MT";
        if has_data != seen.contains(" data") {
            self.bad(format!(
                "{path}: data set present {} but type {}",
                seen.contains(" data"),
                exp.ty
            ));
        }
    }

    /// Check a data set (IV.A.2.b, d, f, i) of the CGNS type `ty` and shape.
    fn dataset(&mut self, at: u64, path: &str, ty: &str, shape: &[u64]) {
        self.paths.insert(path.to_string());
        let msgs = self.header(at, path);
        let find = |t: u64| msgs.iter().find(|m| m.0 == t).copied();
        let (Some(ds), Some(dt), Some(_fill), Some(ly)) = (find(1), find(3), find(5), find(8)) else {
            return self.bad(format!(
                "{path}: dataspace, datatype, fill value or layout message missing"
            ));
        };
        let rank = self.u(ds.2 + 1, 1).unwrap_or(0);
        let dims: Vec<u64> = (0..rank).map(|i| self.u(ds.2 + 8 + 8 * i, 8).unwrap_or(0)).collect();
        if self.u(ds.2, 1) != Some(1) || dims != shape {
            self.bad(format!("{path}: dataspace {dims:?}, expected {shape:?}"));
        }
        let (class, size) = (self.u(dt.2, 1).unwrap_or(0xff) & 0x0f, self.u(dt.2 + 4, 4).unwrap_or(0));
        let want = match ty {
            "I4" => (0, 4),
            "R8" => (1, 8),
            "R4" => (1, 4),
            _ => (0, 1),
        };
        if (class, size) != want {
            self.bad(format!(
                "{path}: datatype class {class} size {size}, expected {want:?} for {ty}"
            ));
        }
        let (v, c, addr, len) = (
            self.u(ly.2, 1),
            self.u(ly.2 + 1, 1),
            self.u(ly.2 + 2, 8),
            self.u(ly.2 + 10, 8),
        );
        let n = dims.iter().product::<u64>() * size;
        match (v, c, addr, len) {
            (Some(3), Some(1), Some(a), Some(l))
                if l == n && a.checked_add(l).is_some_and(|x| x <= self.b.len() as u64) => {}
            other => self.bad(format!(
                "{path}: layout {other:?}, expected version 3 contiguous of {n} bytes in the file"
            )),
        }
    }
}

/// Every path of the expected tree, with each node's ` data` and the root's two data sets.
fn exp_paths(x: &Exp, path: &str, out: &mut BTreeSet<String>) {
    out.insert(path.to_string());
    let sub = |n: &str| {
        if path == "/" {
            format!("/{n}")
        } else {
            format!("{path}/{n}")
        }
    };
    if x.ty != "MT" {
        out.insert(sub(" data"));
    }
    for k in &x.kids {
        exp_paths(k, &sub(&k.name), out);
    }
}

/// E3's walk: the superblock (II.A) and the tree; every mismatch as text.
fn walk(b: &[u8], exp: &Exp) -> Vec<String> {
    let mut w = Walk {
        b,
        errs: vec![],
        paths: BTreeSet::new(),
        leaf_k: 0,
    };
    if w.get(0, 8) != Some(&[0x89, 0x48, 0x44, 0x46, 0x0d, 0x0a, 0x1a, 0x0a]) {
        w.bad("signature".into());
    }
    if w.get(8, 8) != Some(&[0, 0, 0, 0, 0, 8, 8, 0]) {
        w.bad(format!("superblock bytes 8 to 15 {:?}", w.get(8, 8)));
    }
    w.leaf_k = w.u(16, 2).unwrap_or(0);
    if w.leaf_k == 0 || w.u(18, 2).unwrap_or(0) == 0 {
        w.bad("group K values".into());
    }
    if w.u(24, 8) != Some(0) || w.u(32, 8) != Some(UNDEF) || w.u(48, 8) != Some(UNDEF) {
        w.bad("base, free-space or driver address".into());
    }
    if w.u(40, 8) != Some(b.len() as u64) {
        w.bad(format!("end-of-file address {:?}, length {}", w.u(40, 8), b.len()));
    }
    let (Some(root), Some(1)) = (w.u(64, 8), w.u(72, 4)) else {
        w.bad("root symbol table entry".into());
        return w.errs;
    };
    w.group(root, "/", exp, true);
    let mut want = BTreeSet::new();
    exp_paths(exp, "/", &mut want);
    want.insert("/ format".into());
    want.insert("/ hdf5version".into());
    if w.paths != want {
        let extra: Vec<_> = w.paths.difference(&want).collect();
        let missing: Vec<_> = want.difference(&w.paths).collect();
        w.errs.push(format!("paths: extra {extra:?}, missing {missing:?}"));
    }
    w.errs
}

#[test]
fn e3_written_bytes_match_the_specification() {
    let mut ok = true;
    for (name, m, std) in [("H1", h1("walls"), Some(("HEXA_8", 8))), ("P1", p1(), None)] {
        let b = write_bytes(&m).unwrap();
        let exp = expected(&m, std);
        let errs = walk(&b, &exp);
        let mut paths = BTreeSet::new();
        exp_paths(&exp, "/", &mut paths);
        let met = errs.is_empty();
        ok &= met;
        println!(
            "E3 {name}: {} bytes, {} node paths expected, mismatches {errs:?}: {}",
            b.len(),
            paths.len() + 2,
            row(met)
        );
    }
    assert!(ok);
}

#[test]
fn r_refusals_at_write() {
    let cases = [
        ("a/b", "/"),
        (&*"x".repeat(33), "32"),
        (" lead", "space"),
        (".dot", "."),
        ("", "empty"),
        ("tab\t", "printable"),
    ];
    let mut n = 0;
    for (name, word) in cases {
        let r = write_bytes(&h1(name));
        let hit = matches!(&r, Err(e) if e.to_string().contains(word));
        n += hit as usize;
        println!(
            "R {name:?}: {:?} (expects {word:?})",
            r.as_ref().err().map(|e| e.to_string())
        );
    }
    println!("R: {n} of 6 refused naming the reason: {}", row(n == 6));
    assert_eq!(n, 6);
}

#[test]
fn n1_the_byte_walk_finds_planted_defects() {
    let m = h1("walls");
    let b = write_bytes(&m).unwrap();
    let exp = expected(&m, Some(("HEXA_8", 8)));
    let find = |pat: &[u8]| b.windows(pat.len()).position(|w| w == pat).unwrap();
    let rd = |at: usize| u64::from_le_bytes(b[at..at + 8].try_into().unwrap()) as usize;
    let mut copies: Vec<(&str, Vec<u8>)> = Vec::new();
    let mut c = b.clone();
    c[1] ^= 0x01;
    copies.push(("signature byte 1", c));
    let mut c = b.clone();
    c[40..48].copy_from_slice(&(b.len() as u64 - 1).to_le_bytes());
    copies.push(("end-of-file address less 1", c));
    let mut c = b.clone();
    c[find(b"GridCoordinates_t")] = b'g';
    copies.push(("a label byte", c));
    // the root's symbol table node: the root entry's B-tree (byte 80), its first child (B-tree + 32)
    let snod = rd(rd(80) + 32);
    let mut c = b.clone();
    let (e0, e1) = (snod + 8, snod + 48);
    let (o0, o1) = (b[e0..e0 + 8].to_vec(), b[e1..e1 + 8].to_vec());
    c[e0..e0 + 8].copy_from_slice(&o1);
    c[e1..e1 + 8].copy_from_slice(&o0);
    copies.push(("two SNOD names swapped", c));
    let mut c = b.clone();
    let at = find(b"type\0\0\0\0\x13\0\0\0\x03") + 12;
    c[at] = 2;
    copies.push(("type attribute's string size 2", c));
    let mut n = 0;
    for (what, c) in &copies {
        let errs = walk(c, &exp);
        n += !errs.is_empty() as usize;
        println!("N1 {what}: {} mismatches, first {:?}", errs.len(), errs.first());
    }
    println!("N1: {n} of 5 defects found: {}", row(n == 5));
    assert_eq!(n, 5);
}

/// ADR 1218, Amendment 1: the registry's two conformance cases, kept here when the `cgns` and `hdf5` rows stayed
/// `NotSupported`. The registry's tiny mesh written and read back (counts, exact points, patch sizes, volume within
/// 1e-12), the same bytes opened through `rcfd_io::hdf5` (library version 4.5), and a changed signature byte refused.
#[test]
fn x1_registry_round_trips_kept_from_adr_1218() {
    use rcfd_mesh::gen::{box_mesh, Grading};
    let m = box_mesh([2, 1, 1], [2.0, 1.0, 1.0], [Grading::Uniform; 3]).expect("tiny mesh");
    let b = write_bytes(&m).expect("write");
    let r = read_bytes(b.clone()).expect("read back");
    let counts = (r.n_cells(), r.n_faces(), r.n_internal_faces()) == (m.n_cells(), m.n_faces(), m.n_internal_faces());
    let points = r.points() == m.points();
    let patches = m
        .patches()
        .iter()
        .all(|p| r.patch(&p.name).is_some_and(|q| q.size == p.size));
    let volume = (r.total_volume() - m.total_volume()).abs() <= 1e-12;
    let f = File::from_bytes(b.clone()).expect("open as HDF5");
    let version = f
        .object("/CGNSLibraryVersion/ data")
        .and_then(|d| d.read())
        .and_then(|v| v.to_f64());
    let version = version.is_ok_and(|v| v == [4.5]);
    let mut t = b;
    t[1] = b'X';
    let tampered = read_bytes(t.clone()).is_err() && File::from_bytes(t).is_err();
    let ok = counts && points && patches && volume && version && tampered;
    println!(
        "X1 counts {counts}, points {points}, patches {patches}, volume {volume}, version {version}, tampered refused \
         {tampered}: {}",
        if ok { "met" } else { "MISSED" }
    );
    assert!(ok);
}
