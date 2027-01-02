//! ADR 1732 amendment 1, F-1651 (parts 2 and 3): `mesh.element_order = "file"` takes the second-order cells of a Gmsh file as
//! they are, and curved cells that are folded or nearly so are refused with their place. K1 to K3 the key; G1, N1 and G2 a
//! quarter ring against closed forms; Q1 to Q5 the check of curved cells.
//!
//! The cells of Q1 to Q3 and their numbers come from a script that shares no code with rcfd (ADR 1732 A5).

mod curved_ring;

use curved_ring::{msh, rings, Ring};
use rcfd_api::case::Diagnostic;
use rcfd_api::solid_case::{self, SolidCase, SolidOutcome, SolidSetup};
use rcfd_core::vec3::Vec3;
use rcfd_fem::builders::{hex_box, tet_box, upgrade_to_tet10};
use rcfd_fem::curved::worst_points;
use rcfd_fem::hex20::upgrade_to_hex20;
use rcfd_fem::{ElementKind, SolidMesh};
use std::f64::consts::PI;
use std::path::{Path, PathBuf};

const FILE: &str = "element_order = \"file\"\n";
const PRISMS: &str = "prisms = true\n";
const STEEL: &str = "[materials.steel]\nyoungs_modulus = 2.0e11\npoisson_ratio = 0.3\ndensity = 7850.0\n\n";
const CLAMP: &str = "[constraints.clamp]\nset = \"xmin\"\ncomponents = [\"x\", \"y\", \"z\"]\n\n";

fn folder(tag: &str) -> PathBuf {
    let d = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join(format!("f1651o-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// The case on `file` with `keys` in `[mesh]` (from line 4) and `rest`.
fn case(file: &str, keys: &str, rest: &str) -> String {
    format!("[mesh]\nsource = \"file\"\nfile = \"{file}\"\n{keys}\n{STEEL}{rest}")
}

fn build(dir: &Path, text: &str) -> Result<SolidSetup, Vec<Diagnostic>> {
    SolidCase::parse_toml_in(text, dir)?.build()
}

fn same(a: &SolidMesh, b: &SolidMesh) -> bool {
    let bits = |m: &SolidMesh| -> Vec<[u64; 3]> { m.nodes().iter().map(|p| p.map(f64::to_bits)).collect() };
    let cells =
        |m: &SolidMesh| -> Vec<Vec<usize>> { (0..m.n_elements()).map(|e| m.element_nodes(e).to_vec()).collect() };
    bits(a) == bits(b) && cells(a) == cells(b)
}

/// K1, K2.
#[test]
fn k1_the_key_gives_the_cells_of_the_file() {
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../rcfd-io/tests/data");
    let dir = folder("k1");
    let mut bad = Vec::new();
    for (name, second, wedge) in [
        ("f1039_tet10_curved_v2.2", true, false),
        ("f1039_tet10_curved_v4.1", true, false),
        ("f1039_gmsh_tet10_v2.2", true, false),
        ("f1039_gmsh_tet10_v4.1", true, false),
        ("f1039_hex20_curved_v2.2", true, false),
        ("f1039_hex20_curved_v4.1", true, false),
        ("f1039_tet4_v4.1", false, false),
        ("f1039_hex8_v4.1", false, false),
        ("f1042_wedge6_v4.1", false, true),
        ("f1042_wedge15_curved_v4.1", true, true),
    ] {
        let file = format!("gmsh_{name}.msh");
        std::fs::copy(data.join(&file), dir.join(&file)).unwrap();
        let of = |keys: &str| build(&dir, &case(&file, keys, CLAMP)).unwrap_or_else(|e| panic!("{name}: {e:?}"));
        let (a, b) = (of(FILE), of(PRISMS));
        let k1 = same(a.model.mesh(), b.model.mesh()) && a.mesh_warnings.is_empty();
        let k2 = wedge || {
            let (a, b) = (of("element_order = \"linear\"\n"), of(""));
            same(a.model.mesh(), b.model.mesh())
                && a.mesh_warnings == b.mesh_warnings
                && a.mesh_warnings.len() == usize::from(second)
        };
        println!("K1 {name}: {} nodes, {k1}; K2 {k2}", a.model.mesh().nodes().len());
        if !(k1 && k2) {
            bad.push(name);
        }
    }
    assert!(bad.is_empty(), "K1, K2: {bad:?}");
}

/// K3.
#[test]
fn k3_the_key_is_refused_where_it_means_nothing() {
    let dir = folder("k3");
    let mut bad = Vec::new();
    let boxed = format!("[mesh]\nlengths = [1.0, 1.0, 1.0]\ndivisions = [1, 1, 1]\n{FILE}\n{STEEL}{CLAMP}");
    for (name, text, words, line) in [
        (
            "another value",
            case("m.msh", "element_order = \"quadratic\"\n", CLAMP),
            "expected",
            4,
        ),
        ("no text", case("m.msh", "element_order = 2\n", CLAMP), "expected", 4),
        ("a generated box", boxed, "applies to a Gmsh", 4),
        ("an Exodus file", case("m.exo", FILE, CLAMP), "applies to a Gmsh", 4),
        (
            "with quadratic",
            case("m.msh", &format!("{FILE}quadratic = true\n"), CLAMP),
            "leave out mesh.quadratic",
            4,
        ),
        (
            "with prisms",
            case("m.msh", &format!("{FILE}{PRISMS}"), CLAMP),
            "leave out mesh.prisms",
            4,
        ),
    ] {
        let errs = SolidCase::parse_toml_in(&text, &dir).err().unwrap_or_default();
        println!("K3 {name}: {errs:?}");
        let found =
            |d: &Diagnostic| d.path == "mesh.element_order" && d.line == Some(line) && d.message.contains(words);
        if !errs.iter().any(found) {
            bad.push(name);
        }
    }
    assert!(bad.is_empty(), "K3: {bad:?}");
}

const INNER: f64 = 1.0;
const OUTER: f64 = 2.0;
const HIGH: f64 = 0.25;

/// The quarter ring with its edges on the arcs.
fn ring(tets: bool) -> String {
    let ring = Ring {
        name: "solid",
        radii: [INNER, OUTER],
        high: HIGH,
        cells: [4, 8, 1],
    };
    rings(&[ring], tets)
}

/// G1, N1, G2.
#[test]
fn g1_a_quarter_ring_with_curved_edges_against_its_closed_forms() {
    let dir = folder("g1");
    std::fs::write(dir.join("hex20.msh"), ring(false)).unwrap();
    std::fs::write(dir.join("tet10.msh"), ring(true)).unwrap();
    let held = |name: &str, c: &str| format!("[constraints.{name}]\nset = \"{name}\"\ncomponents = [\"{c}\"]\n\n");
    let rest = [
        held("solid_x0", "x"),
        held("solid_y0", "y"),
        held("solid_low", "z"),
        held("solid_high", "z"),
        "[loads.inside]\nkind = \"pressure\"\nset = \"solid_bore\"\npressure = 1.0e6\n".into(),
    ]
    .concat();
    let volume = PI * (OUTER * OUTER - INNER * INNER) * HIGH / 4.0;
    let nu = 0.3;
    let (a2, b2) = (INNER * INNER, OUTER * OUTER);
    let want = 1.0e6 * INNER * (1.0 + nu) * ((1.0 - 2.0 * nu) * a2 + b2) / (2.0e11 * (b2 - a2));
    let mut bad = Vec::new();
    for (name, file, keys, curved) in [
        ("Hex20", "hex20.msh", FILE, true),
        ("Tet10", "tet10.msh", FILE, true),
        ("Tet10, straight edges", "tet10.msh", "quadratic = true\n", false),
    ] {
        let setup = build(&dir, &case(file, keys, &rest)).unwrap_or_else(|e| panic!("{name}: {e:?}"));
        let mesh = setup.model.mesh();
        let sum: f64 = (0..mesh.n_elements()).map(|e| mesh.element_volume(e)).sum();
        let off = (sum / volume - 1.0).abs();
        let bore = mesh.node_set("solid_bore").unwrap().to_vec();
        let nodes = mesh.nodes().to_vec();
        let run = solid_case::run(setup).unwrap_or_else(|e| panic!("{name}: {e:?}"));
        let SolidOutcome::Static { result, .. } = &run.outcome else {
            panic!("{name}: not static");
        };
        let radial = |&n: &usize| {
            let (p, u) = (nodes[n], result.displacement(n));
            (p[0] * u[0] + p[1] * u[1]) / p[0].hypot(p[1])
        };
        let mean = bore.iter().map(radial).sum::<f64>() / bore.len() as f64;
        let on_arc = bore
            .iter()
            .filter(|&&n| (nodes[n][0].hypot(nodes[n][1]) - INNER).abs() < 1e-12)
            .count();
        println!(
            "G1 {name}: volume off by {off:.3e}; G2 bore displacement {mean:.6e} of {want:.6e} ({:.3e}), {on_arc} of {} nodes on \
             the arc",
            mean / want - 1.0,
            bore.len()
        );
        let ok = if curved {
            off <= 1e-5 && (mean / want - 1.0).abs() <= 3e-3 && on_arc == bore.len()
        } else {
            off > 5e-3 && on_arc < bore.len()
        };
        if !ok {
            bad.push(name);
        }
    }
    assert!(bad.is_empty(), "G1, N1, G2: {bad:?}");
}

const CORNERS: [Vec3; 4] = [[0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
/// The middles of the edges in the order of `ElementKind::Tet10`.
const MIDDLES: [Vec3; 6] = [
    [0.5, 0.0, 0.0],
    [0.5, 0.5, 0.0],
    [0.0, 0.5, 0.0],
    [0.0, 0.0, 0.5],
    [0.5, 0.0, 0.5],
    [0.0, 0.5, 0.5],
];
/// `det J > 0` at the nodes, -0.0233 at a point of the stiffness rule, -0.0587 at one of the mass rule.
const AT_STIFFNESS: [Vec3; 6] = [
    [0.53, -0.26, 0.06],
    [0.28, 0.28, 0.13],
    [-0.13, 0.73, -0.06],
    [0.18, 0.05, 0.79],
    [0.41, -0.13, 0.77],
    [0.09, 0.34, 0.8],
];
/// `det J > 0` at the nodes and the points of the stiffness rule, -0.0790 at one of the mass rule.
const AT_MASS: [Vec3; 6] = [
    [0.8, 0.05, 0.09],
    [0.57, 0.23, 0.23],
    [-0.05, 0.39, 0.01],
    [0.06, -0.03, 0.27],
    [0.65, 0.11, 0.64],
    [0.11, 0.51, 0.68],
];
/// Positive everywhere, 3 percent of the shape kept.
const NEARLY: [Vec3; 6] = [
    [0.45, -0.05, -0.29],
    [0.65, 0.39, 0.28],
    [0.13, 0.39, -0.2],
    [-0.15, 0.29, 0.76],
    [0.39, -0.25, 0.32],
    [-0.11, 0.59, 0.24],
];

/// The edges of the unit tetrahedron straight but for the first, whose node is at `p`.
fn one(p: Vec3) -> [Vec3; 6] {
    let mut m = MIDDLES;
    m[0] = p;
    m
}

/// A file of one 10-node tetrahedron, and the build of a case on it with `keys`.
fn alone(dir: &Path, mids: [Vec3; 6], keys: &str) -> Result<SolidSetup, Vec<Diagnostic>> {
    let points: Vec<Vec3> = CORNERS.into_iter().chain(mids).collect();
    let text = msh(
        &["3 1 \"solid\"".into(), "2 2 \"xmin\"".into()],
        &points,
        &["11 2 1 1 1 2 3 4 5 6 7 8 9 10".into(), "9 2 2 2 1 4 3 8 10 7".into()],
    );
    std::fs::write(dir.join("one.msh"), text).unwrap();
    build(dir, &case("one.msh", keys, CLAMP))
}

/// Q1, Q5.
#[test]
fn q1_a_folded_cell_is_refused_with_its_place() {
    let dir = folder("q1");
    let mut bad = Vec::new();
    for (name, mids, words) in [
        ("Q1 stiffness rule", AT_STIFFNESS, "det J = -5.87"),
        ("Q1 mass rule", AT_MASS, "det J = -7.898"),
        ("Q5 at a node", one([0.8, 0.0, 0.0]), "fold this cell"),
    ] {
        for keys in [FILE, PRISMS] {
            let e = alone(&dir, mids, keys).err().unwrap_or_default();
            println!("{name}, {}: {e:?}", keys.trim());
            let ok = match &e[..] {
                [d] => {
                    let place = d.message.contains("element 0") && d.message.contains(" at (");
                    d.path == "mesh.file" && d.line == Some(3) && place && d.message.contains(words)
                }
                _ => false,
            };
            if !ok {
                bad.push(name);
            }
        }
    }
    assert!(bad.is_empty(), "Q1, Q5: {bad:?}");
}

/// Q2, Q3.
#[test]
fn q2_a_cell_that_lost_its_shape_is_refused_or_warned_of() {
    let dir = folder("q2");
    let mut bad = Vec::new();
    // (name, cell, shape kept by the script, refused with element_order, warned of otherwise)
    for (name, mids, kept, refused, warned) in [
        ("nearly folded", NEARLY, 0.030508998477513455, true, true),
        ("0.24", one([0.5, 0.24, 0.0]), 0.46672953354210733, false, true),
        ("0.20", one([0.5, 0.2, 0.0]), 0.5873997276812415, false, false),
    ] {
        let by_key = alone(&dir, mids, FILE);
        let by_prisms = alone(&dir, mids, PRISMS).unwrap_or_else(|e| panic!("Q2 {name}: {e:?}"));
        let got = worst_points(by_prisms.model.mesh())[0];
        let said = |w: &[Diagnostic]| w.len() == 1 && w[0].path == "mesh.file" && w[0].message.contains("element 0");
        println!(
            "Q3 {name}: {got:?} against {kept}; Q2 {:?}, {:?}",
            by_key.as_ref().map(|s| &s.mesh_warnings),
            by_prisms.mesh_warnings
        );
        let key_ok = match &by_key {
            Err(e) => refused && said(e),
            Ok(s) => !refused && said(&s.mesh_warnings) == warned,
        };
        if !key_ok || said(&by_prisms.mesh_warnings) != warned || (got.shape_kept - kept).abs() > 1e-9 {
            bad.push(name);
        }
    }
    assert!(bad.is_empty(), "Q2, Q3: {bad:?}");
    // the two folded cells of Q1 in the library alone
    for (name, mids, det) in [
        ("stiffness", AT_STIFFNESS, -0.05870496963044091),
        ("mass", AT_MASS, -0.07898802896477453),
    ] {
        let mut m = SolidMesh::new(CORNERS.into_iter().chain(mids).collect()).unwrap();
        m.add_block(ElementKind::Tet10, (0..10).collect()).unwrap();
        let got = worst_points(&m)[0];
        println!("Q3 {name}: {got:?} against det J {det}");
        assert!(got.shape_kept == 0.0 && (got.det_j - det).abs() <= 1e-9, "Q3 {name}");
    }
}

/// Q4.
#[test]
fn q4_a_thin_straight_cell_has_lost_nothing() {
    let size = [100.0, 1.0, 1.0];
    let hex = upgrade_to_hex20(&hex_box([0.0; 3], size, [1, 1, 1]).unwrap())
        .unwrap()
        .0;
    let tet = upgrade_to_tet10(&tet_box([0.0; 3], size, [1, 1, 1]).unwrap())
        .unwrap()
        .0;
    let (c, s) = (0.6, 0.8);
    for (name, m) in [("Hex20", hex), ("Tet10", tet)] {
        let turned = |p: &Vec3| [3.0 + c * p[0] - s * p[1], s * p[0] + c * p[1], p[2] - 2.0];
        let mut t = SolidMesh::new(m.nodes().iter().map(turned).collect()).unwrap();
        t.add_block(m.blocks()[0].kind(), m.blocks()[0].connectivity().to_vec())
            .unwrap();
        let off = worst_points(&t)
            .iter()
            .fold(0.0f64, |w, c| w.max((c.shape_kept - 1.0).abs()));
        println!("Q4 {name}: shape kept off 1 by {off:e}");
        assert!(off <= 1e-12, "Q4 {name}: {off:e}");
    }
}
