//! F-1678 (ADR 1762): contact with friction and `symmetric_points`. A Newton step of a contact with friction stops at the
//! lowest point of the energy, and where that is the border of two target faces the solve stood still. R1, R3: two pressed
//! and pushed cylinders, the case of F-1615; R2, R4: a block on a plate whose flat faces do not match. The press fit with
//! the key is Q2 of `solid_case_contact_points_f1667.rs`. Every value is printed.

use rcfd_api::solid_case::SolidCase;
use rcfd_fem::builders::tet_box;
use rcfd_fem::contact::friction::{part_of, solve_stages, Stage};
use rcfd_fem::contact::{ContactOptions, ContactPair, ContactResult};
use rcfd_fem::tie::assemble_parts;
use rcfd_fem::SolidMesh;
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
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1678").join(name);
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

fn material(set: &str, e: f64, nu: f64, expansion: f64) -> String {
    let name = set.replace('.', "_");
    format!(
        "[materials.{name}]\nelement_set = \"{set}\"\nyoungs_modulus = {e:?}\npoisson_ratio = {nu:?}\n\
         expansion = {expansion:?}\n\n"
    )
}

const STIFF: f64 = 2.0e11;

/// The half-width of the contact, the radius of both cylinders, Poisson's ratio, the friction, and the push over the grip.
const HALF: f64 = 1.0e-3;
const RADIUS: f64 = 0.05;
const NU: f64 = 0.3;
const MU: f64 = 0.3;
const SHARE: f64 = 0.5;
/// The half-width and the height of the part of a cylinder that is meshed.
const REACH: f64 = 8.0 * HALF;

/// The part of a cylinder over the plane z = 0: equal cells of `HALF / fine` where the contact is, growing outward, and one
/// cell along the axis, of linear tetrahedra. Its face `zmin` is the round one.
fn cylinder(fine: usize) -> SolidMesh {
    let cell = HALF / fine as f64;
    // `count` cells from `from`, the first about `cell`, that fill the rest of the reach
    let grow = |from: f64, count: usize| -> Vec<f64> {
        let length = REACH - from;
        let sum = |r: f64| (0..count).map(|i| r.powi(i as i32)).sum::<f64>();
        let (mut low, mut high) = (1.0, 4.0);
        for _ in 0..60 {
            let r = 0.5 * (low + high);
            if cell * sum(r) < length {
                low = r;
            } else {
                high = r;
            }
        }
        let mut at = from;
        let mut out: Vec<f64> = (0..count)
            .map(|i| {
                at += length * low.powi(i as i32) / sum(low);
                at
            })
            .collect();
        out[count - 1] = REACH;
        out
    };
    let middle = 3 * fine / 2;
    let mut x: Vec<f64> = (0..=middle).map(|i| i as f64 * cell).collect();
    x.extend(grow(middle as f64 * cell, 7));
    let mut across: Vec<f64> = x[1..].iter().rev().map(|v| -v).collect();
    across.extend(&x);
    let mut up = vec![0.0];
    up.extend(grow(0.0, 11));
    let n = [across.len() - 1, 1, up.len() - 1];
    let flat = tet_box([0.0; 3], n.map(|c| c as f64), n).unwrap();
    let place = |p: &[f64; 3]| {
        let (x, z) = (across[p[0].round() as usize], up[p[2].round() as usize]);
        [
            x,
            p[1].round() * 2.0 * cell,
            z + x * x / (2.0 * RADIUS) * (1.0 - z / REACH),
        ]
    };
    moved(&flat, place)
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

/// The press and the push of the cylinders per length of their axis.
fn press_and_push() -> (f64, f64) {
    let stiff = STIFF / (2.0 * (1.0 - NU * NU));
    let press = PI * HALF * HALF * stiff / (4.0 * RADIUS / 2.0);
    (press, SHARE * MU * press)
}

/// The two cylinders as a case file on `pair.msh`, which it writes into `dir`; `solver` are rows of `[contact_solver]`.
fn cylinders(dir: &Path, fine: usize, solver: &str) -> String {
    let upper = cylinder(fine);
    // the lower one is the upper one turned by half a turn about the axis
    let lower = moved(&upper, |p| [-p[0], p[1], -p[2]]);
    write_msh(&dir.join("pair.msh"), &[("lower", &lower), ("upper", &upper)]);
    let (press, push) = press_and_push();
    let shear = push / (2.0 * REACH);
    // the sides end where the round face does, and still have to balance the moment of the push about the contact
    let side = shear * REACH / (REACH - REACH * REACH / (2.0 * RADIUS));
    let mut s = String::from("[mesh]\nsource = \"file\"\nfile = \"pair.msh\"\nquadratic = true\n\n");
    s += "[output]\nvtu = \"pair.vtu\"\n\n";
    s += &material("all", STIFF, NU, 0.0);
    s += &held(&[
        ("lower_zmax", 0),
        ("lower_zmax", 2),
        ("lower_ymin", 1),
        ("lower_ymax", 1),
        ("upper_ymin", 1),
        ("upper_ymax", 1),
    ]);
    for (name, set, t) in [
        ("press", "upper_zmax", [0.0, 0.0, -press / (2.0 * REACH)]),
        ("push", "upper_zmax", [shear, 0.0, 0.0]),
        ("push_left", "upper_xmin", [0.0, 0.0, -side]),
        ("push_right", "upper_xmax", [0.0, 0.0, side]),
    ] {
        writeln!(
            s,
            "[loads.{name}]\nkind = \"traction\"\nset = \"{set}\"\ntraction = {t:?}\n"
        )
        .unwrap();
    }
    // the interference closes a strip at the start, which holds the upper body; under a given force it changes nothing else
    write!(
        s,
        "[contacts.line]\nsurfaces = [\"upper_zmin\", \"lower_zmin\"]\nfriction = {MU:?}\ninterference = {:?}\n\n\
         [contact_solver]\ntolerance = 1.0e-12\n{solver}\n",
        HALF * HALF / (16.0 * RADIUS)
    )
    .unwrap();
    s
}

const PATH: &str = "steps = 2\nstages = [[\"press\"], [\"press\", \"push\", \"push_left\", \"push_right\"]]";

/// A block of 0.02 x 0.02 x 0.01 m on a wider plate, with `cells` cells of 10-node tetrahedra along its edge; pressed by
/// 10 MPa and pushed by 0.13 of that, in a direction of no edge.
fn block(dir: &Path, cells: usize) -> String {
    let upper = tet_box([0.0; 3], [0.02, 0.02, 0.01], [cells, cells, cells / 2 + 1]).unwrap();
    let plate = tet_box([0.0; 3], [0.032, 0.03, 0.008], [cells + 4, cells + 3, 3]).unwrap();
    let lower = moved(&plate, |p| [p[0] - 0.006, p[1] - 0.005, p[2] - 0.008]);
    write_msh(&dir.join("pair.msh"), &[("lower", &lower), ("upper", &upper)]);
    let mut s = String::from("[mesh]\nsource = \"file\"\nfile = \"pair.msh\"\nquadratic = true\n\n");
    s += &material("all", STIFF, NU, 0.0);
    s += &held(&[("lower_zmin", 0), ("lower_zmin", 1), ("lower_zmin", 2)]);
    for (name, t) in [("press", [0.0, 0.0, -1.0e7]), ("push", [1.2e6, 5.0e5, 0.0])] {
        writeln!(
            s,
            "[loads.{name}]\nkind = \"traction\"\nset = \"upper_zmax\"\ntraction = {t:?}\n"
        )
        .unwrap();
    }
    s + &format!(
        "[contacts.line]\nsurfaces = [\"upper_zmin\", \"lower_zmax\"]\nfriction = {MU:?}\ninterference = 1.0e-7\n\n\
         [contact_solver]\nsteps = 2\nstages = [[\"press\"], [\"press\", \"push\"]]\n"
    )
}

/// The press in two load steps and then the push in two, with what `change` makes of the options.
fn solve(dir: &Path, text: &str, change: impl Fn(ContactOptions) -> ContactOptions) -> Result<ContactResult, String> {
    let setup = SolidCase::parse_toml_in(text, dir).unwrap().build().unwrap();
    let bodies = setup.bodies.as_ref().unwrap();
    let pairs: Vec<ContactPair> = bodies.contacts.iter().map(|(_, p)| p.clone()).collect();
    // the loads stand in the order of their names, the press first
    let press = part_of(&setup.model, |i| i == 0, |_, _| true);
    let stages = [Stage::new(&press, 2), Stage::new(&setup.model, 2)];
    solve_stages(&stages, &pairs, &change(bodies.options.clone()), None).map_err(|e| e.to_string())
}

/// The iterations of all load steps and the most in one Newton solve.
fn iterations(name: &str, r: &ContactResult) -> (usize, usize) {
    let of = |s: &rcfd_fem::contact::NewtonSolve| s.residuals.len() - 1;
    let steps: Vec<usize> = r.steps.iter().map(|s| s.solves.iter().map(of).sum()).collect();
    let most = r.steps.iter().flat_map(|s| s.solves.iter().map(of)).max().unwrap();
    println!("{name}: iterations by load step {steps:?}, most in one solve {most}");
    (steps.iter().sum(), most)
}

/// `text` with the key and without: both end, in about as many iterations.
fn as_many(c: &mut Checks, name: &str, dir: &Path, text: &str, limit: f64) {
    let without = solve(dir, text, |o| o).unwrap();
    let with = solve(dir, text, |o| o.symmetric_points(true));
    let ended = with.as_ref().map_or_else(|e| e.clone(), |_| "solved".into());
    c.holds(&format!("{name} with symmetric_points"), with.is_ok(), &ended);
    let Ok(with) = with else { return };
    let (a, _) = iterations(&format!("{name} without"), &without);
    let (b, most) = iterations(&format!("{name} with"), &with);
    c.at_most(
        &format!("{name} iterations, with over without"),
        b as f64 / a as f64,
        limit,
    );
    c.at_most(&format!("{name} most iterations in one solve"), most as f64, 15.0);
    // the search held the faces: else the case has not met what it is here for
    c.holds(&format!("{name} faces held"), !with.end.faces.is_empty(), "");
}

#[test]
fn r1_the_pressed_and_pushed_cylinders() {
    let mut c = Checks(Vec::new());
    let dir = scratch("r1");
    let text = cylinders(&dir, 4, PATH);
    as_many(&mut c, "R1 cylinders", &dir, &text, 1.25);
    c.finish();
}

#[test]
fn r2_a_block_on_a_plate() {
    let mut c = Checks(Vec::new());
    let dir = scratch("r2");
    let text = block(&dir, 5);
    as_many(&mut c, "R2 block", &dir, &text, 1.25);
    c.finish();
}
