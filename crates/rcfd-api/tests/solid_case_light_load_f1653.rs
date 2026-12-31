//! F-1653 (ADR 1734): a contact case with almost no load. Half a pin in half a ring that touch at the top, pulled up by a
//! small traction on the bore of the pin: L1 the force against the closed form, L2 its share of a larger load, N1 and N2
//! solves that must be refused with the test that failed. Every value is printed.

use rcfd_api::solid_case::{run_solid_case_any, CaseRun};
use rcfd_fem::builders::tet_box;
use rcfd_fem::tie::assemble_parts;
use rcfd_fem::SolidMesh;
use serde_json::Value;
use std::f64::consts::PI;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

struct Checks(Vec<String>);

impl Checks {
    fn holds(&mut self, name: &str, ok: bool, detail: &str) {
        println!("{name}: {detail} {}", if ok { "met" } else { "MISSED" });
        if !ok {
            self.0.push(format!("{name}: {detail}"));
        }
    }
    fn at_most(&mut self, name: &str, value: f64, limit: f64) {
        self.holds(name, value <= limit, &format!("{value:.3e} (limit <= {limit:e})"));
    }
    fn finish(self) {
        assert!(self.0.is_empty(), "missed: {:?}", self.0);
    }
}

fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1653").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

const FACES: [&str; 6] = ["xmin", "xmax", "ymin", "ymax", "zmin", "zmax"];

/// Writes the linear tetrahedra of `parts` side by side as Gmsh 2.2 text; the sets are `<part>_<set>`, the volumes `<part>`.
fn write_msh(path: &Path, parts: &[(&str, &SolidMesh)]) {
    let mesh = assemble_parts(parts).unwrap();
    let mut names = String::new();
    let mut elements: Vec<String> = Vec::new();
    let mut line = |kind: usize, tag: usize, nodes: &[usize]| {
        let ids: Vec<String> = nodes.iter().map(|n| (n + 1).to_string()).collect();
        elements.push(format!("{kind} 2 {tag} {tag} {}", ids.join(" ")));
    };
    let mut tag = 0;
    for (part, _) in parts {
        for face in FACES {
            tag += 1;
            writeln!(names, "2 {tag} \"{part}_{face}\"").unwrap();
            for &f in mesh.surface_set(&format!("{part}.{face}")).unwrap() {
                line(2, tag, &mesh.face_nodes(f));
            }
        }
    }
    for (part, _) in parts {
        tag += 1;
        writeln!(names, "3 {tag} \"{part}\"").unwrap();
        for &e in mesh.element_set(&format!("{part}.all")).unwrap() {
            line(4, tag, mesh.element_nodes(e));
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
    s += "$EndElements\n";
    std::fs::write(path, s).unwrap();
}

/// `[constraints.<n>]` of zero displacement, one per `(set, component)`, in the order given.
fn held(sets: &[(&str, usize)]) -> String {
    let mut s = String::new();
    for (i, (set, k)) in sets.iter().enumerate() {
        let k = ["x", "y", "z"][*k];
        writeln!(s, "[constraints.c{i}]\nset = \"{set}\"\ncomponents = [\"{k}\"]\n").unwrap();
    }
    s
}

/// The mesh `from` with its nodes at `place` of theirs and the sets of its six faces.
fn moved(from: &SolidMesh, place: impl Fn(&[f64; 3]) -> [f64; 3]) -> SolidMesh {
    let mut mesh = SolidMesh::new(from.nodes().iter().map(place).collect()).unwrap();
    for block in from.blocks() {
        mesh.add_block(block.kind(), block.connectivity().to_vec()).unwrap();
    }
    mesh.add_element_set("all", from.element_set("all").unwrap().to_vec())
        .unwrap();
    for set in FACES {
        mesh.add_surface_set(set, from.surface_set(set).unwrap().to_vec())
            .unwrap();
    }
    mesh
}

/// The radii of the pin, the outer radius of the ring, the clearance, the width (m), and the cells round.
const BORE: f64 = 0.010;
const PIN: f64 = 0.015;
const OUTSIDE: f64 = 0.022;
const CLEARANCE: f64 = 4.0e-5;
const WIDTH: f64 = 0.005;
const ROUND: usize = 12;

/// A half ring from radius `from` to `to` about the axis at the height `up`; `zmin` is its inner face, `zmax` its outer.
fn half_ring(from: f64, to: f64, up: f64) -> SolidMesh {
    let flat = tet_box([0.0; 3], [1.0; 3], [2, ROUND, 2]).unwrap();
    moved(&flat, |p| {
        let (angle, r) = (PI * p[1], from + (to - from) * p[2]);
        [WIDTH * p[0], r * angle.sin(), up + r * angle.cos()]
    })
}

/// The contact's entry of the report under the traction (Pa) on the bore, or the error; `rows` end the file, after those of
/// the contact.
fn pulled(name: &str, traction: f64, rows: &str) -> Result<Value, String> {
    let dir = scratch(name);
    let pin = half_ring(BORE, PIN, CLEARANCE);
    let ring = half_ring(PIN + CLEARANCE, OUTSIDE, 0.0);
    write_msh(&dir.join("pair.msh"), &[("pin", &pin), ("ring", &ring)]);
    let mut s = String::from("[mesh]\nsource = \"file\"\nfile = \"pair.msh\"\nquadratic = true\n\n");
    s += "[materials.steel]\nyoungs_modulus = 2.0e11\npoisson_ratio = 0.3\n\n";
    s += &held(&[
        ("pin_xmin", 0),
        ("pin_xmax", 0),
        ("pin_ymin", 1),
        ("pin_ymax", 1),
        ("ring_xmin", 0),
        ("ring_xmax", 0),
        ("ring_ymin", 1),
        ("ring_ymax", 1),
        ("ring_zmax", 2),
    ]);
    write!(
        s,
        "[loads.up]\nkind = \"traction\"\nset = \"pin_zmin\"\ntraction = [0.0, 0.0, {traction:?}]\n\n\
         [contacts.fit]\nsurfaces = [\"pin_zmax\", \"ring_zmin\"]\ninterference = 1.0e-7\n{rows}\n"
    )
    .unwrap();
    let file = dir.join("case.toml");
    std::fs::write(&file, s).unwrap();
    match run_solid_case_any(&file, None) {
        Ok(CaseRun::Solid(r)) => Ok(r.report["contacts"]["fit"].clone()),
        Ok(_) => panic!("not a plain run"),
        Err(d) => Err(d.iter().map(|d| d.message.as_str()).collect::<Vec<_>>().join("; ")),
    }
}

#[test]
fn l1_l2_a_pin_with_almost_no_load_ends_with_the_force_of_its_load() {
    let mut c = Checks(Vec::new());
    let half = PI / (2.0 * ROUND as f64);
    let area = 2.0 * ROUND as f64 * BORE * half.sin() * WIDTH;
    let mut normal = Vec::new();
    for traction in [1.0e3, 3.0e2, 1.0e2, 3.0e4] {
        match pulled(&format!("l1_{traction}"), traction, "") {
            Ok(fit) => {
                let force = fit["force"][2].as_f64().unwrap().abs();
                let name = format!("L1 {traction:e} Pa, force along z {force:e} N");
                c.at_most(&name, (force / (traction * area) - 1.0).abs(), 1.0e-6);
                normal.push((traction, fit["normal_force"].as_f64().unwrap()));
            }
            Err(e) => c.holds(&format!("L1 {traction:e} Pa"), false, &e),
        }
    }
    let of = |t: f64| normal.iter().find(|n| n.0 == t).map_or(f64::NAN, |n| n.1);
    c.at_most("L2 normal force", (100.0 * of(3.0e2) / of(3.0e4) - 1.0).abs(), 1.0e-4);
    c.finish();
}

/// The number after `before` in `text`.
fn number_after(text: &str, before: &str) -> f64 {
    let rest = text.split(before).nth(1).unwrap_or("");
    let end = rest.find([',', ')', ';']).unwrap_or(rest.len());
    rest[..end].trim().parse().unwrap_or(f64::NAN)
}

#[test]
fn n1_n2_a_solve_that_has_not_converged_says_which_test_failed() {
    let mut c = Checks(Vec::new());
    let rows = [
        ("N1 three iterations", "[contact_solver]\nmax_iterations = 3", 3, false),
        ("N2 a stiffer penalty", "penalty = 1.0e18", 30, true),
    ];
    for (i, (name, rows, iterations, advice)) in rows.into_iter().enumerate() {
        let said = match pulled(&format!("n{i}"), 3.0e2, rows) {
            Err(e) => e,
            Ok(fit) => {
                c.holds(name, false, &format!("ended: {fit}"));
                continue;
            }
        };
        let r = number_after(&said, "relative residual ");
        c.holds(name, r > 1.0e-8, &format!("residual {r:e} (limit > 1e-8): {said}"));
        for part in [
            format!("not converged in {iterations} iterations"),
            "the residual is above its limit of 1e-10".to_string(),
        ] {
            c.holds(name, said.contains(&part), &part);
        }
        let told = said.contains("a smaller contact penalty leaves less");
        c.holds(name, told == advice, &format!("advice {told} (wanted {advice})"));
    }
    c.finish();
}
