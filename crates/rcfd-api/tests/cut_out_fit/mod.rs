//! The general bodies of the checks of `[cut_out.states]` (F-1790, ADR 1846): a quarter of a shaft in a ring, and an insert
//! whose edge has a small fillet in a part that follows it, both of ADR 1828.
#![allow(dead_code)]

use rcfd_fem::builders::{hex_box, tet_box};
use rcfd_fem::tie::assemble_parts;
use rcfd_fem::SolidMesh;
use std::f64::consts::PI;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

pub type Point = [f64; 3];

pub const NAMES: [&str; 2] = ["shaft", "ring"];

/// An empty folder for the files of `name`.
pub fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1790").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// Linear tetrahedra on a grid of `cells`, the node `(i, j, k)` of the grid at `place(i, j, k)`; the sets are those of a box.
pub fn mapped(cells: [usize; 3], place: impl Fn(usize, usize, usize) -> Point) -> SolidMesh {
    bent(tet_box([0.0; 3], cells.map(|n| n as f64), cells).unwrap(), place)
}

/// Shaft and ring of linear bricks, `high` high, each on its own grid along the radius, the angle and the axis.
#[allow(dead_code)]
pub fn bricks(high: f64, cells: [[usize; 3]; 2]) -> [SolidMesh; 2] {
    let of = |([a, b], cells): ([f64; 2], [usize; 3])| {
        let flat = hex_box([0.0; 3], cells.map(|n| n as f64), cells).unwrap();
        bent(flat, |i, j, l| {
            let (s, c) = (PI / 2.0 * j as f64 / cells[1] as f64).sin_cos();
            let s = if j == 0 { 0.0 } else { s };
            let c = if j == cells[1] { 0.0 } else { c };
            let r = a + (b - a) * i as f64 / cells[0] as f64;
            [r * c, r * s, high * l as f64 / cells[2] as f64]
        })
    };
    [of(([0.03, 0.04], cells[0])), of(([0.04, 0.05], cells[1]))]
}

/// `flat`, a box with cells of size 1, with the node `(i, j, k)` of its grid at `place(i, j, k)`.
fn bent(flat: SolidMesh, place: impl Fn(usize, usize, usize) -> Point) -> SolidMesh {
    let at = |p: &Point| {
        let [i, j, k] = p.map(|x| x.round() as usize);
        place(i, j, k)
    };
    let mut mesh = SolidMesh::new(flat.nodes().iter().map(at).collect()).unwrap();
    for b in flat.blocks() {
        mesh.add_block(b.kind(), b.connectivity().to_vec()).unwrap();
    }
    mesh.add_element_set("all", flat.element_set("all").unwrap().to_vec())
        .unwrap();
    for set in flat.surface_set_names() {
        mesh.add_surface_set(set, flat.surface_set(set).unwrap().to_vec())
            .unwrap();
    }
    mesh
}

/// Shaft and ring, a quarter of each and `layers` of 10 mm high.
pub fn fit(layers: usize) -> [SolidMesh; 2] {
    let cells = [3, 3, layers];
    [[0.03, 0.04], [0.04, 0.05]].map(|[a, b]| {
        mapped(cells, |i, j, l| {
            let (s, c) = (PI / 2.0 * j as f64 / cells[1] as f64).sin_cos();
            let s = if j == 0 { 0.0 } else { s };
            let c = if j == cells[1] { 0.0 } else { c };
            let r = a + (b - a) * i as f64 / cells[0] as f64;
            [r * c, r * s, 0.01 * l as f64]
        })
    })
}

/// Writes linear tetrahedra or bricks as Gmsh 2.2 text; the sets are `<part>_<set>`, the volumes `<part>`.
pub fn write_msh(path: &Path, parts: &[(&str, &SolidMesh)]) {
    let mesh = assemble_parts(parts).unwrap();
    let (mut names, mut elements, mut tag) = (String::new(), Vec::new(), 0);
    let ids = |nodes: &[usize]| nodes.iter().map(|n| (n + 1).to_string()).collect::<Vec<_>>().join(" ");
    for (part, own) in parts {
        for face in own.surface_set_names() {
            tag += 1;
            writeln!(names, "2 {tag} \"{part}_{face}\"").unwrap();
            for &f in mesh.surface_set(&format!("{part}.{face}")).unwrap() {
                let nodes = mesh.face_nodes(f);
                elements.push(format!("{} 2 {tag} {tag} {}", nodes.len() - 1, ids(&nodes)));
            }
        }
    }
    for (part, _) in parts {
        tag += 1;
        writeln!(names, "3 {tag} \"{part}\"").unwrap();
        for &e in mesh.element_set(&format!("{part}.all")).unwrap() {
            let nodes = mesh.element_nodes(e);
            let kind = if nodes.len() == 8 { 5 } else { 4 };
            elements.push(format!("{kind} 2 {tag} {tag} {}", ids(nodes)));
        }
    }
    let mut s = format!("$MeshFormat\n2.2 0 8\n$EndMeshFormat\n$PhysicalNames\n{tag}\n{names}$EndPhysicalNames\n");
    writeln!(s, "$Nodes\n{}", mesh.nodes().len()).unwrap();
    for (n, p) in mesh.nodes().iter().enumerate() {
        writeln!(s, "{} {:?} {:?} {:?}", n + 1, p[0], p[1], p[2]).unwrap();
    }
    writeln!(s, "$EndNodes\n$Elements\n{}", elements.len()).unwrap();
    for (e, l) in elements.iter().enumerate() {
        writeln!(s, "{} {l}", e + 1).unwrap();
    }
    std::fs::write(path, s + "$EndElements\n").unwrap();
}

/// The mesh and the materials of a case with the bodies `parts`.
pub fn base(dir: &Path, name: &str, parts: &[(&str, &SolidMesh)]) -> String {
    write_msh(&dir.join(format!("{name}.msh")), parts);
    let material = |part: &str| {
        let e = if part == "shaft" { 2.1e11 } else { 7.0e10 };
        format!("[materials.{part}]\nelement_set = \"{part}\"\nyoungs_modulus = {e:?}\npoisson_ratio = 0.3\n\n")
    };
    let head = format!("[mesh]\nsource = \"file\"\nfile = \"{name}.msh\"\nquadratic = true\n\n");
    head + &parts.iter().map(|(p, _)| material(p)).collect::<String>()
}

/// Constraints of one component on the sets `<part>_<set>`.
pub fn held(parts: &[&str], sets: &[(&str, &str)]) -> String {
    let mut s = String::new();
    for part in parts {
        for (set, k) in sets {
            writeln!(
                s,
                "[constraints.{part}_{set}]\nset = \"{part}_{set}\"\ncomponents = [\"{k}\"]\n"
            )
            .unwrap();
        }
    }
    s
}

pub fn pressure(name: &str, set: &str, p: f64) -> String {
    format!("[loads.{name}]\nkind = \"pressure\"\nset = \"{set}\"\npressure = {p:?}\n\n")
}

/// `[fatigue.states]` with the loads of each state.
pub fn states(all: &[(&str, &[&str])]) -> String {
    let each = all.iter().map(|(name, loads)| format!("{name} = {loads:?}\n"));
    "[fatigue]\nfrequency = 1.0\nfatigue_strength = 9.0e8\nfatigue_exponent = -0.09\nultimate_strength = 1.2e9\ndesign_life = 1.0e7\n\n\
     [fatigue.states]\n"
        .to_string()
        + &each.collect::<String>()
        + "\n"
}

/// The corner of amendment 3: half the width of the insert, and the radius of its fillet.
pub const HALF: f64 = 0.04;
pub const FILLET: f64 = 0.004;

/// The distances from a fillet along the straight faces, and from the contact into both bodies, of the coarse mesh.
pub const COARSE: [&[f64]; 2] = [&[0.0, 0.018, 0.036], &[0.0, 0.01, 0.02]];
/// The same of the fine mesh; each cut of check L is one of them.
pub const FINE: [&[f64]; 2] = [
    &[
        0.0, 0.0006, 0.0013, 0.0023, 0.0037, 0.0055, 0.008, 0.012, 0.016, 0.024, 0.036,
    ],
    &[0.0, 0.00057, 0.0012, 0.0021, 0.0034, 0.0053, 0.008, 0.012, 0.016, 0.02],
];
/// Cells on the fillet of the fine mesh: each 1/10 of the one flat face that the coarse mesh has there.
pub const ROUND: usize = 10;

/// Insert and outer part as far as `to` from the fillet and from the contact, with `round` cells on the fillet.
/// Linear bricks, one layer `high`.
pub fn corner([along, into]: [&[f64]; 2], round: usize, to: f64, high: f64) -> [SolidMesh; 2] {
    let within = |v: &[f64]| -> Vec<f64> { v.iter().copied().filter(|x| *x <= to + 1e-12).collect() };
    let (along, into) = (within(along), within(into));
    let straight = HALF - FILLET;
    let first = along.iter().rev().map(|d| [HALF, straight - d]);
    let arc = (1..round).map(|k| {
        let (s, c) = (PI / 2.0 * k as f64 / round as f64).sin_cos();
        [straight + FILLET * c, straight + FILLET * s]
    });
    let last = along.iter().map(|d| [straight - d, HALF]);
    let edge: Vec<[f64; 2]> = first.chain(arc).chain(last).collect();
    let inner: Vec<f64> = into.iter().rev().map(|d| 1.0 - d / HALF).collect();
    let outer: Vec<f64> = into.iter().map(|d| 1.0 + d / HALF).collect();
    [inner, outer].map(|scale| {
        let cells = [scale.len() - 1, edge.len() - 1, 1];
        let flat = hex_box([0.0; 3], cells.map(|n| n as f64), cells).unwrap();
        bent(flat, |i, j, k| {
            let [x, y] = edge[j];
            // a straight face ends in the plane of symmetry itself
            let flat = |v: f64| if v.abs() < 1e-12 { 0.0 } else { v };
            [scale[i] * flat(x), scale[i] * flat(y), high * k as f64]
        })
    })
}
