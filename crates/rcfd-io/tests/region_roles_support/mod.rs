//! The code that makes the region-role evaluation set of F-1022 (ADR 0935, D2 and D3), shared by the test
//! `f1022_region_role_eval` and the example `region_role_eval` (which wrote the committed files).

#![allow(dead_code)]

use rcfd_core::vec3::Vec3;
use rcfd_mesh::edit::{merge_meshes, transform_mesh, Affine};
use rcfd_mesh::fan::{AxialFan, SectionFamily, Station};
use rcfd_mesh::fan_mesh::{build_sector_mesh, FirstCell, SectorSpec};
use rcfd_mesh::gen::{annulus_3d, Grading};
use rcfd_mesh::{Mesh, PatchKind};
use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// The data directory of the set.
pub fn data_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/region_roles")
}

/// Names of the four meshes.
pub const MESHES: [&str; 4] = ["rotor_sector", "rotor_stator_360", "solid_blade", "cad_export"];

/// Files of an OpenFOAM mesh directory as `write_dir` writes them (no face zones in this set).
pub const POLYMESH_FILES: [&str; 6] = ["points", "faces", "owner", "neighbour", "boundary", "cellZones"];

fn st(r: f64, chord: f64, stagger_deg: f64, camber: f64, t: f64, sweep: f64, lean: f64) -> Station {
    Station {
        radius: r,
        chord,
        stagger: stagger_deg.to_radians(),
        camber,
        camber_pos: 0.4,
        thickness: t,
        sweep,
        lean,
    }
}

/// Blade B of ADR 0065 (`crates/rcfd-mesh/tests/fan.rs`).
pub fn blade_b() -> AxialFan {
    AxialFan {
        n_blades: 5,
        r_hub: 0.10,
        r_tip: 0.30,
        tip_clearance: 0.01,
        axial_extent: 0.7,
        z_le_root: 0.3,
        family: SectionFamily::Naca4,
        stations: vec![
            st(0.10, 0.10, 35.0, 0.04, 0.10, 0.0, 0.0),
            st(0.30, 0.07, 20.0, 0.04, 0.06, 0.01, 0.005),
        ],
    }
}

/// The sector specs of ADR 0935 D2 by its amendment 2, in order: the first one the generator accepts is used.
pub fn sector_specs() -> [SectorSpec; 3] {
    let s1 = SectorSpec {
        n_up: 2,
        n_chord: 3,
        n_down: 2,
        n_side: 4,
        n_mid: 1,
        n_span: 3,
        n_gap: 3,
        n_bl: 1,
        growth: 1.2,
        first_cell: FirstCell::Height(2e-3),
        trunc_le: 0.02,
        trunc_te: 0.01,
        include_blade: true,
    };
    let s2 = SectorSpec {
        n_up: 4,
        n_chord: 6,
        n_down: 4,
        n_side: 6,
        n_mid: 2,
        n_span: 5,
        ..s1.clone()
    };
    let s3 = SectorSpec {
        n_up: 8,
        n_chord: 12,
        n_down: 8,
        n_side: 10,
        n_mid: 2,
        n_span: 16,
        n_gap: 7,
        n_bl: 2,
        growth: 1.2,
        first_cell: FirstCell::Height(1e-3),
        trunc_le: 0.02,
        trunc_te: 0.01,
        include_blade: true,
    };
    [s1, s2, s3]
}

/// `rotor_sector`: the periodic single-passage mesh of blade B, with the index of the spec used.
pub fn rotor_sector() -> (usize, Mesh) {
    let fan = blade_b();
    let mut errs = Vec::new();
    for (i, spec) in sector_specs().iter().enumerate() {
        match build_sector_mesh(&fan, spec) {
            Ok(m) => return (i + 1, m.mesh),
            Err(e) => errs.push(format!("S{}: {e:?}", i + 1)),
        }
    }
    panic!("no sector spec accepted: {errs:?}");
}

/// The mesh of [`rotor_sector`].
pub fn rotor_sector_mesh() -> Mesh {
    rotor_sector().1
}

fn renamed(m: Mesh, names: &[(&str, &str, PatchKind)], zone: &str) -> Mesh {
    let mut topo = m.topology().clone();
    for p in topo.patches.iter_mut() {
        let (_, new, kind) = names.iter().find(|(old, _, _)| *old == p.name).expect("patch renamed");
        p.name = (*new).to_string();
        p.kind = kind.clone();
    }
    let mut out = Mesh::from_topology(topo).expect("renamed mesh");
    let n = out.n_cells();
    out.add_cell_zone(zone, (0..n).collect()).expect("zone");
    out
}

/// `rotor_stator_360`: two disconnected annulus blocks (ADR 0935 D2).
pub fn rotor_stator_mesh() -> Mesh {
    let rotor = annulus_3d(12, 2, 2, 0.05, 0.10, 0.05, 0.0, Grading::Uniform).expect("rotor block");
    let stator = annulus_3d(16, 2, 2, 0.10, 0.15, 0.05, 0.0, Grading::Uniform).expect("stator block");
    let rotor = renamed(
        rotor,
        &[
            ("inner", "hub", PatchKind::Wall),
            ("outer", "rotor_interface", PatchKind::Generic),
            ("zmin", "inlet", PatchKind::Inlet),
            ("zmax", "outlet", PatchKind::Outlet),
        ],
        "rotor",
    );
    let stator = renamed(
        stator,
        &[
            ("inner", "stator_interface", PatchKind::Generic),
            ("outer", "casing", PatchKind::Wall),
            ("zmin", "inlet", PatchKind::Inlet),
            ("zmax", "outlet", PatchKind::Outlet),
        ],
        "stator",
    );
    let turn = Affine::rotation([0.0, 0.0, 1.0], std::f64::consts::PI / 16.0, [0.0; 3]).expect("rotation");
    let stator = transform_mesh(&stator, &turn).expect("turned stator");
    merge_meshes(&rotor, &stator, 1e-9).expect("merged")
}

fn msh_head(s: &mut String) {
    s.push_str("$MeshFormat\n2.2 0 8\n$EndMeshFormat\n");
}

fn msh_nodes(s: &mut String, pts: &[Vec3]) {
    let _ = writeln!(s, "$Nodes\n{}", pts.len());
    for (i, p) in pts.iter().enumerate() {
        let _ = writeln!(s, "{} {:?} {:?} {:?}", i + 1, p[0], p[1], p[2]);
    }
    s.push_str("$EndNodes\n");
}

/// An element: (Gmsh type, physical tag, elementary tag, 0-based node ids).
type Elem = (u32, u32, u32, Vec<usize>);

fn msh_elements(s: &mut String, elems: &[Elem]) {
    let _ = writeln!(s, "$Elements\n{}", elems.len());
    for (k, (ty, phys, ent, nodes)) in elems.iter().enumerate() {
        let _ = write!(s, "{} {ty} 2 {phys} {ent}", k + 1);
        for n in nodes {
            let _ = write!(s, " {}", n + 1);
        }
        s.push('\n');
    }
    s.push_str("$EndElements\n");
}

/// `solid_blade.msh`: the twisted plate of ADR 0935 D3, hand-written.
pub fn solid_blade_msh() -> String {
    let (c, t, span) = (0.04, 0.004, 0.1);
    let (ni, nj, nk) = (3usize, 1usize, 4usize);
    let n = |i: usize, j: usize, k: usize| i + (ni + 1) * (j + (nj + 1) * k);
    let mut pts = Vec::new();
    for k in 0..=nk {
        let z = span * k as f64 / nk as f64;
        let th = 30f64.to_radians() * z / span;
        for j in 0..=nj {
            for i in 0..=ni {
                let x = -0.5 * c + c * i as f64 / ni as f64;
                let y = -0.5 * t + t * j as f64 / nj as f64;
                pts.push([x * th.cos() - y * th.sin(), x * th.sin() + y * th.cos(), z]);
            }
        }
    }
    let mut elems: Vec<Elem> = Vec::new();
    let quad = |a, b, cc, d| vec![a, b, cc, d];
    for i in 0..ni {
        elems.push((3, 2, 1, quad(n(i, 0, 0), n(i, 1, 0), n(i + 1, 1, 0), n(i + 1, 0, 0))));
    }
    for i in 0..ni {
        elems.push((
            3,
            3,
            2,
            quad(n(i, 0, nk), n(i + 1, 0, nk), n(i + 1, 1, nk), n(i, 1, nk)),
        ));
    }
    for k in 0..nk {
        for i in 0..ni {
            elems.push((
                3,
                3,
                2,
                quad(n(i, 0, k), n(i + 1, 0, k), n(i + 1, 0, k + 1), n(i, 0, k + 1)),
            ));
            elems.push((
                3,
                3,
                2,
                quad(n(i, 1, k), n(i, 1, k + 1), n(i + 1, 1, k + 1), n(i + 1, 1, k)),
            ));
        }
        elems.push((3, 3, 2, quad(n(0, 0, k), n(0, 0, k + 1), n(0, 1, k + 1), n(0, 1, k))));
        elems.push((
            3,
            3,
            2,
            quad(n(ni, 0, k), n(ni, 1, k), n(ni, 1, k + 1), n(ni, 0, k + 1)),
        ));
    }
    for k in 0..nk {
        for j in 0..nj {
            for i in 0..ni {
                let b = [n(i, j, k), n(i + 1, j, k), n(i + 1, j + 1, k), n(i, j + 1, k)];
                let mut h = b.to_vec();
                h.extend(b.iter().map(|&p| p + (ni + 1) * (nj + 1)));
                elems.push((5, 1, 1, h));
            }
        }
    }
    let mut s = String::new();
    msh_head(&mut s);
    s.push_str("$PhysicalNames\n3\n2 2 \"root\"\n2 3 \"wetted\"\n3 1 \"blade\"\n$EndPhysicalNames\n");
    msh_nodes(&mut s, &pts);
    msh_elements(&mut s, &elems);
    s
}

fn sub(a: Vec3, b: Vec3) -> Vec3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

/// Gmsh hexahedron node order of cell `c` from its faces (ADR 0935 D3).
pub fn hex_nodes(m: &Mesh, c: usize) -> Vec<usize> {
    let faces = m.cell_faces(c);
    assert_eq!(faces.len(), 6, "cell {c} is not a hexahedron");
    let mut base: Vec<usize> = m.face_points(faces[0]).to_vec();
    let in_base: BTreeSet<usize> = base.iter().copied().collect();
    let mut edges: BTreeSet<(usize, usize)> = BTreeSet::new();
    for &f in &faces[1..] {
        let l = m.face_points(f);
        for i in 0..l.len() {
            let (a, b) = (l[i], l[(i + 1) % l.len()]);
            edges.insert((a.min(b), a.max(b)));
        }
    }
    let top_of = |b: usize| -> usize {
        edges
            .iter()
            .find_map(|&(x, y)| {
                if x == b && !in_base.contains(&y) {
                    Some(y)
                } else if y == b && !in_base.contains(&x) {
                    Some(x)
                } else {
                    None
                }
            })
            .expect("top node")
    };
    let p = m.points();
    let t0 = top_of(base[0]);
    let (e1, e3, up) = (
        sub(p[base[1]], p[base[0]]),
        sub(p[base[3]], p[base[0]]),
        sub(p[t0], p[base[0]]),
    );
    let cross = [
        e1[1] * e3[2] - e1[2] * e3[1],
        e1[2] * e3[0] - e1[0] * e3[2],
        e1[0] * e3[1] - e1[1] * e3[0],
    ];
    if cross[0] * up[0] + cross[1] * up[1] + cross[2] * up[2] < 0.0 {
        base.reverse();
    }
    let top: Vec<usize> = base.iter().map(|&b| top_of(b)).collect();
    base.extend(top);
    base
}

/// Surface entity tags of the CAD-style export: (patch, cell zone of the owner) to tag (ADR 0935 D3).
pub const CAD_SURFACES: [(&str, &str, u32); 8] = [
    ("hub", "rotor", 1),
    ("rotor_interface", "rotor", 2),
    ("stator_interface", "stator", 3),
    ("casing", "stator", 4),
    ("inlet", "rotor", 5),
    ("inlet", "stator", 6),
    ("outlet", "rotor", 7),
    ("outlet", "stator", 8),
];

/// `cad_export.msh`: the mesh of `rotor_stator_360` with elementary tags only (ADR 0935 D3).
pub fn cad_export_msh(m: &Mesh) -> String {
    let zone_of = |c: usize| -> &str {
        m.cell_zones()
            .iter()
            .find(|z| z.ids.binary_search(&c).is_ok())
            .map(|z| z.name.as_str())
            .expect("cell in a zone")
    };
    let mut elems: Vec<Elem> = Vec::new();
    for p in m.patches() {
        for f in p.faces() {
            let z = zone_of(m.owner()[f]);
            let tag = CAD_SURFACES
                .iter()
                .find(|(pn, zn, _)| *pn == p.name && *zn == z)
                .map(|t| t.2)
                .expect("surface entity");
            elems.push((3, 0, tag, m.face_points(f).to_vec()));
        }
    }
    for c in 0..m.n_cells() {
        let tag = if zone_of(c) == "rotor" { 1 } else { 2 };
        elems.push((5, 0, tag, hex_nodes(m, c)));
    }
    let mut s = String::new();
    msh_head(&mut s);
    msh_nodes(&mut s, m.points());
    msh_elements(&mut s, &elems);
    s
}

/// Write the four meshes of the set into `dir` (the truth files are written by hand).
pub fn write_set(dir: &Path) -> rcfd_core::Result<()> {
    let (spec, sector) = rotor_sector();
    println!(
        "rotor_sector: spec S{spec} of ADR 0935 amendment 2, {} cells",
        sector.n_cells()
    );
    rcfd_io::openfoam::write_dir(&sector, dir.join("rotor_sector"))?;
    let rs = rotor_stator_mesh();
    rcfd_io::openfoam::write_dir(&rs, dir.join("rotor_stator_360"))?;
    std::fs::write(dir.join("solid_blade.msh"), solid_blade_msh())?;
    std::fs::write(dir.join("cad_export.msh"), cad_export_msh(&rs))?;
    Ok(())
}

/// The mesh files of the set, relative to the data directory.
pub fn mesh_files() -> Vec<String> {
    let mut v = Vec::new();
    for d in ["rotor_sector", "rotor_stator_360"] {
        for f in POLYMESH_FILES {
            v.push(format!("{d}/{f}"));
        }
    }
    v.push("solid_blade.msh".into());
    v.push("cad_export.msh".into());
    v
}

/// Read the mesh of a truth file.
pub fn read_mesh(truth: &rcfd_io::region_roles::Truth) -> rcfd_core::Result<Mesh> {
    let p = data_dir().join(&truth.file);
    match truth.reader.as_str() {
        "openfoam" => rcfd_io::openfoam::read_dir(p),
        "gmsh" => rcfd_io::gmsh::read_file(p),
        r => Err(rcfd_core::Error::Io(format!("unknown reader {r}"))),
    }
}

/// Load a truth file of the set.
pub fn load_truth(mesh: &str) -> rcfd_io::region_roles::Truth {
    let text = std::fs::read_to_string(data_dir().join(format!("{mesh}.truth.json"))).expect("truth file");
    rcfd_io::region_roles::parse_truth(&text).expect("truth parses")
}

/// Compare two texts token by token: words exact, numbers within `1e-12 * max(1, |a|)`. Returns the differing tokens.
pub fn token_diff(a: &str, b: &str) -> usize {
    let (ta, tb): (Vec<&str>, Vec<&str>) = (a.split_whitespace().collect(), b.split_whitespace().collect());
    let mut n = ta.len().abs_diff(tb.len());
    for (x, y) in ta.iter().zip(&tb) {
        if x == y {
            continue;
        }
        match (x.parse::<f64>(), y.parse::<f64>()) {
            (Ok(u), Ok(v)) if (u - v).abs() <= 1e-12 * u.abs().max(1.0) => {}
            _ => n += 1,
        }
    }
    n
}
