//! F-1615 (ADR 1698 and its amendments), part 2: friction and stages in the solid case file. M1, M2, N2, U1: a cylinder on a
//! cylinder, pressed and then pushed (Cattaneo, Mindlin); P1: a plate clamped by two tightened bolts, pushed until it
//! slides; L1: the bits of the library, and those of a friction of 0; X1: the refusals. Every value is printed.

use rcfd_api::solid_case::{run_solid_case_any, CaseRun, SolidCase, SolidOutcome, SolidRun};
use rcfd_fem::builders::{hex_box, tet_box};
use rcfd_fem::contact::friction::{part_of, solve_stages, Stage};
use rcfd_fem::contact::{ContactOptions, ContactPair, QuadraticContactor, Target};
use rcfd_fem::nonlinear::NewtonOptions;
use rcfd_fem::solve::DirectFactor;
use rcfd_fem::tie::assemble_parts;
use rcfd_fem::{Constraint, Load, Material, SolidMesh, SolidModel};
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
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1615").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn run(dir: &Path, text: &str) -> Box<SolidRun> {
    let file = dir.join("case.toml");
    std::fs::write(&file, text).unwrap();
    match run_solid_case_any(&file, None) {
        Ok(CaseRun::Solid(r)) => r,
        Ok(_) => panic!("not a plain run"),
        Err(d) => panic!("{d:?}\n{text}"),
    }
}

fn displacement(r: &SolidRun) -> &[f64] {
    match &r.outcome {
        SolidOutcome::Static { result, .. } => result.displacement_values(),
        _ => panic!("not static"),
    }
}

fn same_bits(a: &[f64], b: &[f64]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x.to_bits() == y.to_bits())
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

/// The point array `name` of `.vtu` text.
fn array(vtu: &str, name: &str) -> Vec<f64> {
    let at = vtu
        .find(&format!("Name=\"{name}\""))
        .unwrap_or_else(|| panic!("no array {name}"));
    let body = &vtu[at + vtu[at..].find('>').unwrap() + 1..];
    let numbers = body[..body.find('<').unwrap()].split_whitespace();
    numbers.map(|x| x.parse().unwrap()).collect()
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

/// The diagnostics of `text`, read, built and run in `dir`.
fn refused(dir: &Path, text: &str) -> Vec<(String, Option<usize>, String)> {
    let file = dir.join("case.toml");
    std::fs::write(&file, text).unwrap();
    let said = run_solid_case_any(&file, None).err().unwrap_or_default();
    said.into_iter().map(|d| (d.path, d.line, d.message)).collect()
}

const STIFF: f64 = 2.0e11;

// ------------------------------------------------------------------------------------------- a cylinder on a cylinder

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

/// The half-width of the zone that sticks, from the nodes of the `.vtu`: on each side the middle between the last closed
/// node at rest and the first that slides; and the largest error of the traction there over `MU p0`.
fn stick_zone(dir: &Path, r: &SolidRun) -> (f64, f64) {
    let vtu = std::fs::read_to_string(dir.join("pair.vtu")).unwrap();
    let mesh = r.setup.model.mesh();
    let nodes = mesh.surface_set_nodes("upper_zmin").unwrap();
    let status = array(&vtu, "contact_status");
    let sliding = array(&vtu, "contact_sliding");
    let traction = array(&vtu, "contact_traction");
    let mut width = 0.0;
    for side in [-1.0, 1.0] {
        let own = || {
            let closed = nodes.iter().filter(|&&n| status[n] == 2.0);
            closed.map(|&n| (side * mesh.nodes()[n][0], sliding[n] == 1.0))
        };
        let rest = own().filter(|s| !s.1).map(|s| s.0).fold(f64::NEG_INFINITY, f64::max);
        let edge = own().map(|s| s.0).fold(f64::NEG_INFINITY, f64::max);
        let slides = own().filter(|s| s.1 && s.0 > 0.0).map(|s| s.0).fold(edge, f64::min);
        println!(
            "  side {side}: at rest to {:.4} a, sliding from {:.4} a, closed to {:.4} a",
            rest / HALF,
            slides / HALF,
            edge / HALF
        );
        width += 0.25 * (rest + slides);
    }
    let (press, _) = press_and_push();
    let top = MU * 2.0 * press / (PI * HALF);
    let c = HALF * (1.0 - SHARE).sqrt();
    let arc = |x: f64, a: f64| (1.0 - (x / a).powi(2)).max(0.0).sqrt();
    let mut off: f64 = 0.0;
    for &n in &nodes {
        let x = mesh.nodes()[n][0];
        if x.abs() < c {
            let form = arc(x, HALF) - c / HALF * arc(x, c);
            off = off.max((-traction[3 * n] / top - form).abs());
        }
    }
    (width, off)
}

#[test]
fn m1_m2_n2_a_cylinder_on_a_cylinder_pressed_then_pushed() {
    let mut c = Checks(Vec::new());
    let fine = 8;
    let dir = scratch("m1");
    let r = run(&dir, &cylinders(&dir, fine, PATH));
    let said = &r.report["contacts"]["line"];
    println!("M1 {said}");
    println!("M1 steps {}", r.report["contact_steps"]);
    let (_, push) = press_and_push();
    let whole = push * 2.0 * HALF / fine as f64;
    let found = said["friction_force"][0].as_f64().unwrap();
    // as in P1: the normals lean a little where the push has moved the bodies, so the normal force has a part along it
    let leaning = said["force"][0].as_f64().unwrap();
    println!("M1 push {whole:e}, friction {found:e}, normal force along it {leaning:e}");
    c.at_most(
        "M1 contact force along the push over Q",
        ((found + leaning) / -whole - 1.0).abs(),
        1e-6,
    );
    let form = HALF * (1.0 - SHARE).sqrt();
    let cell = HALF / fine as f64;
    let (width, off) = stick_zone(&dir, &r);
    println!("M1 half-width at rest {width:.6e}, closed form {form:.6e}, one element {cell:.3e}");
    c.at_most("M1 half-width at rest, elements off", (width - form).abs() / cell, 1.0);
    println!("M2 (decides nothing) shear traction at rest over mu p0, largest error {off:.3e}");

    let dir = scratch("n2");
    let r = run(&dir, &cylinders(&dir, fine, "steps = 10"));
    let (together, _) = stick_zone(&dir, &r);
    let away = (together - form).abs() / cell;
    c.holds(
        "N2 press and push together",
        away > 1.0,
        &format!("{away:.3} elements off (limit > 1)"),
    );
    c.finish();
}

#[test]
fn u1_the_coupled_tangent_on_the_cylinders() {
    let mut c = Checks(Vec::new());
    let dir = scratch("u1");
    let text = cylinders(&dir, 4, PATH);
    let setup = SolidCase::parse_toml_in(&text, &dir).unwrap().build().unwrap();
    let bodies = setup.bodies.as_ref().unwrap();
    let pairs: Vec<ContactPair> = bodies.contacts.iter().map(|(_, p)| p.clone()).collect();
    // the loads stand in the order of their names, the press first
    let press = part_of(&setup.model, |i| i == 0, |_, _| true);
    let stages = [Stage::new(&press, 2), Stage::new(&setup.model, 2)];
    // Both solves over the same faces: a circle holds them (ADR 1720), and each solve would see it at another iterate.
    let mut options = bodies.options.clone();
    options.penetration_tolerance = 1e-14;
    let mut rest = solve_stages(&stages, &pairs, &options, None).unwrap().end;
    rest.displacement.fill(0.0);
    rest.load.fill(0.0);
    rest.normal.iter_mut().for_each(|v| v.fill(0.0));
    rest.tangential.iter_mut().for_each(|v| v.fill([0.0; 3]));
    let held = solve_stages(&stages, &pairs, &options, Some(&rest)).unwrap();
    let coupled = solve_stages(&stages, &pairs, &options.coupled_friction(true), Some(&rest)).unwrap();
    let same = held.end.faces == coupled.end.faces && !held.end.faces.is_empty();
    c.holds("U1 M1 the same faces at the end", same, "");
    let largest = |v: &mut dyn Iterator<Item = f64>| {
        v.fold(
            0.0f64,
            |m, x| if x.is_finite() { m.max(x.abs()) } else { f64::INFINITY },
        )
    };
    let (x, y) = (&coupled.end.displacement, &held.end.displacement);
    let off = largest(&mut x.iter().zip(y).map(|(p, q)| p - q)) / largest(&mut y.iter().copied());
    c.at_most("U1 M1 displacements", off, 1e-8);
    c.finish();
}

// ------------------------------------------------------------------------------------------------- the clamped plate

/// A plate of 1 x 1 x 2 sides `S` on a base, under a cap that two bolts beside it pull down.
const S: f64 = 0.01;
const PULL: f64 = 5.0e3;
const PLATE_MU: f64 = 0.2;

fn clamped(push: f64) -> String {
    let mut s = String::new();
    for (name, origin, lengths, divisions) in [
        ("base", [-1.0, 0.0, -1.0], [3.0, 5.0, 1.0], [6, 10, 2]),
        ("bolt_a", [0.0, 0.0, 0.0], [1.0, 1.0, 2.0], [3, 3, 4]),
        ("bolt_b", [0.0, 4.0, 0.0], [1.0, 1.0, 2.0], [3, 3, 4]),
        ("cap", [0.0, 0.0, 2.0], [1.0, 5.0, 1.0], [2, 10, 2]),
        ("plate", [0.0, 2.0, 0.0], [1.0, 1.0, 2.0], [3, 3, 4]),
    ] {
        let origin = origin.map(|v| v * S);
        let lengths = lengths.map(|v| v * S);
        writeln!(
            s,
            "[bodies.{name}]\norigin = {origin:?}\nlengths = {lengths:?}\ndivisions = {divisions:?}\n"
        )
        .unwrap();
    }
    s += &material("all", STIFF, 0.0, 0.0);
    // without motion along y in the contact the slip has one direction
    s += &held(&[
        ("base.zmin", 0),
        ("base.zmin", 1),
        ("base.zmin", 2),
        ("base.zmax", 1),
        ("plate.zmin", 1),
    ]);
    for (name, first, second) in [
        ("foot_a", "bolt_a.zmin", "base.zmax"),
        ("foot_b", "bolt_b.zmin", "base.zmax"),
        ("head_a", "bolt_a.zmax", "cap.zmin"),
        ("head_b", "bolt_b.zmax", "cap.zmin"),
        ("seat", "plate.zmax", "cap.zmin"),
    ] {
        writeln!(s, "[ties.{name}]\nsurfaces = [\"{first}\", \"{second}\"]\n").unwrap();
    }
    for name in ["bolt_a", "bolt_b"] {
        writeln!(
            s,
            "[preloads.{name}]\nelement_set = \"{name}.all\"\nforce = {PULL:?}\norigin = [0.0, 0.0, {S:?}]\n\
             normal = [0.0, 0.0, 1.0]\n"
        )
        .unwrap();
    }
    write!(
        s,
        "[contacts.seat]\nsurfaces = [\"plate.zmin\", \"base.zmax\"]\nfriction = {PLATE_MU:?}\ninterference = 1.0e-9\n\n\
         [contact_solver]\ntolerance = 1.0e-13\nsteps = 4\n\n\
         [loads.push]\nkind = \"traction\"\nset = \"plate.xmin\"\ntraction = [{:?}, 0.0, 0.0]\n",
        push / (2.0 * S * S)
    )
    .unwrap();
    s
}

#[test]
fn p1_a_plate_clamped_by_two_bolts_pushed_until_it_slides() {
    let mut c = Checks(Vec::new());
    let dir = scratch("p1");
    let push = 3.0 * PLATE_MU * 2.0 * PULL;
    let text = clamped(push);
    let r = run(&dir, &text);
    let said = &r.report["contacts"]["seat"];
    println!("P1 {said}");
    println!("P1 {}", r.report["preloads"]);
    let number = |v: &serde_json::Value| v.as_f64().unwrap_or(f64::NAN);
    let friction = number(&said["friction_force"][0]);
    let normal = number(&said["normal_force"]);
    let off = (-friction / (PLATE_MU * normal) - 1.0).abs();
    c.at_most("P1 friction force over mu N", off, 1e-6);
    c.at_most("P1 sliding share", (number(&said["sliding_share"]) - 1.0).abs(), 1e-12);
    // the copies of the nodes of the sections stand behind all others and bear the force of the bolts on their upper parts
    let own = SolidCase::parse_toml_in(&text, &dir)
        .unwrap()
        .mesh_with_sets()
        .unwrap()
        .nodes()
        .len();
    let SolidOutcome::Static { result, .. } = &r.outcome else {
        panic!("not static")
    };
    let reactions = result.reactions().unwrap();
    let shear: f64 = (own..r.setup.model.mesh().nodes().len())
        .map(|p| reactions[3 * p])
        .sum();
    // the normals of the bent surface lean a little, so the normal force has a part along the push too
    let leaning = number(&said["force"][0]);
    println!(
        "P1 push {push:e}, friction {friction:e}, shear of the bolts {shear:e}, normal force along it {leaning:e}"
    );
    c.at_most(
        "P1 contact force and shear over the push",
        (push + friction + leaning + shear).abs() / push,
        1e-6,
    );
    let first = &said["stages"][0];
    c.holds(
        "P1 the tightening is told",
        first["loads"] == "tightening",
        &first["loads"].to_string(),
    );
    c.finish();
}

// -------------------------------------------------------------------------------------------------- a block on a floor

const PRESS: f64 = 1.0e6;
const MOVE: f64 = 4.0e-3;

fn block(friction: &str, solver: &str) -> String {
    format!(
        "[bodies.block]\nlengths = [2.0, 2.0, 1.0]\ndivisions = [4, 4, 2]\n\n\
         [bodies.floor]\norigin = [-1.0, -1.0, -1.0]\nlengths = [4.0, 4.0, 1.0]\ndivisions = [3, 3, 1]\n\n\
         {}[constraints.floor]\nset = \"floor.zmin\"\ncomponents = [\"x\", \"y\", \"z\"]\n\n\
         [constraints.move]\nset = \"block.zmax\"\ncomponents = [\"x\"]\nvalue = {MOVE:?}\n\n\
         [constraints.side]\nset = \"block.zmax\"\ncomponents = [\"y\"]\n\n\
         [loads.press]\nkind = \"pressure\"\nset = \"block.zmax\"\npressure = {PRESS:?}\n\n\
         [contacts.seat]\nsurfaces = [\"block.zmin\", \"floor.zmax\"]\n{friction}\n\n\
         [contact_solver]\ntolerance = 1.0e-14\n{solver}\n",
        material("all", STIFF, NU, 0.0)
    )
}

const THERE_AND_BACK: &str = "steps = 2\nstages = [[\"press\"], [\"press\", \"move\"], [\"press\"]]";

#[test]
fn l1_d1_the_file_gives_the_bits_of_the_library() {
    let mut c = Checks(Vec::new());
    let r = run(&scratch("l1"), &block("friction = 0.3", THERE_AND_BACK));
    let said = &r.report["contacts"]["seat"];
    println!("L1 {said}");
    let upper = hex_box([0.0; 3], [2.0, 2.0, 1.0], [4, 4, 2]).unwrap();
    let floor = hex_box([-1.0; 3], [4.0, 4.0, 1.0], [3, 3, 1]).unwrap();
    let mut mesh = assemble_parts(&[("block", &upper), ("floor", &floor)]).unwrap();
    mesh.add_element_set("all", (0..mesh.n_elements()).collect()).unwrap();
    let model = |x: f64| {
        let mut m = SolidModel::new(mesh.clone());
        m.add_material("all", Material::isotropic_elastic(STIFF, NU, 0.0, 0.0).unwrap())
            .unwrap();
        for (set, k, value) in [
            ("floor.zmin", 0, 0.0),
            ("floor.zmin", 1, 0.0),
            ("floor.zmin", 2, 0.0),
            ("block.zmax", 0, x),
            ("block.zmax", 1, 0.0),
        ] {
            m.add_constraint(Constraint::displacement(set, k, value)).unwrap();
        }
        m.add_load(Load::pressure("block.zmax", PRESS)).unwrap();
        m
    };
    let (press, there) = (model(0.0), model(MOVE));
    let pair = ContactPair::new(
        "block.zmin",
        Target::Surface("floor.zmax".into()),
        said["penalty"].as_f64().unwrap(),
    )
    .friction(0.3);
    let options = ContactOptions::new(1, 1e-14)
        .newton(NewtonOptions::new(1).max_iterations(200))
        .factor(DirectFactor::SupernodalNestedDissection)
        .quadratic_contactor(QuadraticContactor::Mortar)
        .max_augmentations(400)
        .max_cycles(200);
    let stages = [Stage::new(&press, 2), Stage::new(&there, 2), Stage::new(&press, 2)];
    let direct = solve_stages(&stages, &[pair], &options, None).unwrap();
    c.holds(
        "L1 displacements",
        same_bits(&direct.end.displacement, displacement(&r)),
        "equal bits",
    );
    let force: f64 = direct.steps.last().unwrap().friction.iter().map(|f| f.force[0]).sum();
    let told = said["friction_force"][0].as_f64().unwrap();
    c.holds(
        "L1 friction force",
        force.to_bits() == told.to_bits(),
        &format!("{told:e}"),
    );
    c.holds(
        "L1 stages",
        said["stages"].as_array().is_some_and(|s| s.len() == 3),
        "three",
    );

    let same = |a: &str, b: &str| {
        let [x, y] = [a, b].map(|rows| run(&scratch("d1"), &block(rows, "")));
        same_bits(displacement(&x), displacement(&y)) && x.report == y.report
    };
    c.holds(
        "D1 friction = 0",
        same("friction = 0.0", ""),
        "the bits without the key",
    );
    c.finish();
}

#[test]
fn x1_every_refusal_at_its_key() {
    let good = |solver: &str| block("friction = 0.3", solver);
    let (k, s) = ("contacts.seat.friction", "contact_solver.stages");
    let warm = |stages: &str| format!("{}\n[temperature]\nreference = 300.0\nuniform = 310.0\n", good(stages));
    let rows: Vec<(String, &str, &str)> = vec![
        (block("friction = -0.1", ""), k, "negative"),
        (block("friction = inf", ""), k, ""),
        (good("stages = []"), s, "at least one stage"),
        (good("stages = [[\"press\"]]"), s, "'move' is in no stage"),
        (
            good("stages = [[\"press\", \"move\", \"pres\"]]"),
            s,
            "'pres' is no load",
        ),
        (good("stages = [[\"press\", \"move\", \"press\"]]"), s, "twice"),
        // a constraint without a value moves nothing
        (
            good("stages = [[\"press\", \"move\", \"side\"]]"),
            s,
            "'side' is no load",
        ),
        (
            good("stages = [[\"press\", \"move\", \"temperature\"]]"),
            s,
            "'temperature' is no load",
        ),
        (
            warm("stages = [[\"press\", \"move\"]]"),
            s,
            "'temperature' is in no stage",
        ),
        (
            good("stages = [[\"press\", \"move\"]]").replace("loads.press", "loads.move"),
            s,
            "names two loads",
        ),
    ];
    let dir = scratch("x1");
    let mut missed = 0;
    let mut check = |i: usize, said: &[(String, Option<usize>, String)], key: &str, words: &[&str]| {
        let ok = said
            .iter()
            .any(|(path, line, m)| path == key && line.is_some() && words.iter().all(|w| m.contains(w)));
        println!("X1 {i} {key}: {} {said:?}", if ok { "met" } else { "MISSED" });
        missed += usize::from(!ok);
    };
    for (i, (text, key, word)) in rows.iter().enumerate() {
        check(i, &refused(&dir, text), key, &[word]);
    }
    // held along the floor by friction alone, and pushed by 1.9 times what that bears: it holds at half of the push
    let push = 1.9 * 0.3 * PRESS * 4.0 / 2.0;
    let free = good("steps = 10\nstages = [[\"press\"], [\"press\", \"push\"]]")
        .replace(
            &format!("[constraints.move]\nset = \"block.zmax\"\ncomponents = [\"x\"]\nvalue = {MOVE:?}\n\n"),
            "",
        )
        .replace(
            "[constraints.side]\nset = \"block.zmax\"\ncomponents = [\"y\"]\n\n",
            &format!("[loads.push]\nkind = \"traction\"\nset = \"block.xmin\"\ntraction = [{push:?}, 0.0, 0.0]\n\n"),
        );
    check(
        rows.len(),
        &refused(&dir, &free),
        "contacts",
        &["contact 'seat'", "stage 2", "load share 0.5 "],
    );
    let within = free.replace(&format!("{push:?}"), &format!("{:?}", 0.5 * push));
    let fine = refused(&dir, &within);
    println!("X1 half of that push: {fine:?}");
    assert_eq!((missed, fine.len()), (0, 0));
}
