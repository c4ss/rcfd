//! F-1614 (ADR 1697): a preload on a section of a body in the solid case file against closed forms. A1: a bar between fixed
//! ends, tightened and then warmed; A2: with its own weight, the section at three places; A3: in Tet10, by planes that cut
//! elements and by a named surface; S1, N1: two bolts and a sleeve under a stiff flange, up to and beyond the load that
//! opens the joint; L1: the bits of the library; H1: pieces that nothing holds; X1: the refusals. Every value is printed.

use rcfd_api::solid_case::{run_solid_case_any, CaseRun, SolidOutcome, SolidRun};
use rcfd_fem::builders::{hex_box, tet_box};
use rcfd_fem::contact::{self, ContactOptions, ContactPair, QuadraticContactor, Target};
use rcfd_fem::nonlinear::NewtonOptions;
use rcfd_fem::preload::{self, Preload, Section};
use rcfd_fem::solve::DirectFactor;
use rcfd_fem::tie::{add_tie, assemble_parts, TieMethod, TieOptions};
use rcfd_fem::{Constraint, Load, Material, SolidMesh, SolidModel};
use rcfd_post::solid_output::solid_fields;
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
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1614").join(name);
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

/// The largest of the values; infinite if one is not a number.
fn worst(values: impl IntoIterator<Item = f64>) -> f64 {
    values
        .into_iter()
        .fold(0.0, |m, v| if v.is_nan() { f64::INFINITY } else { v.max(m) })
}

/// `[constraints.<n>]` of zero displacement, one per `(set, component)`, in the order given.
fn held(sets: &[(&str, usize)]) -> String {
    let mut s = String::new();
    for (i, (set, k)) in sets.iter().enumerate() {
        let k = ["x", "y", "z"][*k];
        writeln!(s, "[constraints.c{i:02}]\nset = \"{set}\"\ncomponents = [\"{k}\"]\n").unwrap();
    }
    s
}

fn hold(model: &mut SolidModel, sets: &[(&str, usize)]) {
    for (set, k) in sets {
        model.add_constraint(Constraint::displacement(set, *k, 0.0)).unwrap();
    }
}

fn material(set: &str, e: f64, nu: f64, expansion: f64) -> String {
    let name = set.replace('.', "_");
    format!(
        "[materials.{name}]\nelement_set = \"{set}\"\nyoungs_modulus = {e:?}\npoisson_ratio = {nu:?}\n\
         expansion = {expansion:?}\n\n"
    )
}

fn elastic(e: f64, nu: f64, expansion: f64) -> Material {
    Material::isotropic_elastic(e, nu, 0.0, expansion).unwrap()
}

/// The diagnostics of `text`, read, built and run in `dir`.
fn refused(dir: &Path, text: &str) -> Vec<(String, Option<usize>, String)> {
    let file = dir.join("case.toml");
    std::fs::write(&file, text).unwrap();
    let said = run_solid_case_any(&file, None).err().unwrap_or_default();
    said.into_iter().map(|d| (d.path, d.line, d.message)).collect()
}

/// The bar between fixed ends: length, side of the section, modulus, expansion, density and preload.
const LENGTH: f64 = 0.2;
const SIDE: f64 = 0.02;
const STIFF: f64 = 2.0e11;
const EXPANSION: f64 = 1.2e-5;
const DENSITY: f64 = 7800.0;
const FORCE: f64 = 2.0e4;
const AREA: f64 = SIDE * SIDE;

const BAR: &str = "[bodies.bar]\nlengths = [0.2, 0.02, 0.02]\ndivisions = [8, 2, 2]\n\n";

/// The rest of a case of the bar: material, both ends and two sides held, and the rows `section` of its preload.
fn bar_rest(nu: f64, section: &str) -> String {
    let ends = [("bar.xmin", 0), ("bar.xmax", 0), ("bar.ymin", 1), ("bar.zmin", 2)];
    let steel = material("bar.all", STIFF, nu, EXPANSION).replace("\n\n", &format!("\ndensity = {DENSITY:?}\n\n"));
    format!(
        "{steel}{}[preloads.pull]\nelement_set = \"bar.all\"\nforce = {FORCE:?}\n{section}\n",
        held(&ends)
    )
}

fn plane(x: f64, normal: f64) -> String {
    format!("origin = [{x:?}, 0.0, 0.0]\nnormal = [{normal:?}, 0.0, 0.0]\n")
}

fn of(r: &SolidRun, name: &str, key: &str) -> f64 {
    r.report["preloads"][name][key]
        .as_f64()
        .unwrap_or_else(|| panic!("no {key}: {}", r.report["preloads"]))
}

/// The preload, the shortening, the area and the axial stress `force/A` at every node, for a bar under `force`.
fn check_bar(c: &mut Checks, name: &str, r: &SolidRun, force: f64) {
    println!("{name} {}", r.report["preloads"]);
    let found = of(r, "pull", "preload");
    c.at_most(&format!("{name} preload"), (found - FORCE).abs() / FORCE, 1e-6);
    let found = of(r, "pull", "force");
    c.at_most(&format!("{name} force"), (found - force).abs() / FORCE, 1e-6);
    let shorter = FORCE * LENGTH / (STIFF * AREA);
    let found = of(r, "pull", "shortening");
    c.at_most(&format!("{name} shortening"), (found - shorter).abs() / shorter, 1e-6);
    let found = of(r, "pull", "area");
    c.at_most(&format!("{name} area"), (found - AREA).abs() / AREA, 1e-6);
    let SolidOutcome::Static { result, .. } = &r.outcome else {
        panic!("not static")
    };
    let stress = solid_fields(&r.setup.model, result).unwrap().stress;
    let off = worst(stress.chunks(6).map(|s| (s[0] - force / AREA).abs() / (FORCE / AREA)));
    c.at_most(&format!("{name} stress"), off, 1e-6);
}

#[test]
fn a1_a_bar_between_fixed_ends_tightened_and_warmed() {
    let mut c = Checks(Vec::new());
    let text = format!("{BAR}{}", bar_rest(0.0, &plane(0.1, 1.0)));
    check_bar(&mut c, "A1 cold", &run(&scratch("a1"), &text), FORCE);
    let warm = format!("{text}\n[temperature]\nreference = 300.0\nuniform = 310.0\n");
    let force = FORCE - STIFF * AREA * EXPANSION * 10.0;
    check_bar(&mut c, "A1 warm", &run(&scratch("a1-warm"), &warm), force);
    c.finish();
}

#[test]
fn a2_the_weight_of_the_bar_counts_at_the_place_of_the_section() {
    let mut c = Checks(Vec::new());
    let g = 9810.0;
    for x in [0.025, 0.1, 0.15] {
        let weight = format!("[loads.weight]\nkind = \"gravity\"\nacceleration = [{g:?}, 0.0, 0.0]\n");
        let text = format!("{BAR}{}\n{weight}", bar_rest(0.0, &plane(x, 1.0)));
        let r = run(&scratch("a2"), &text);
        let force = FORCE + DENSITY * g * AREA * (0.5 * LENGTH - x);
        let found = of(&r, "pull", "force");
        c.at_most(&format!("A2 force at {x}"), (found - force).abs() / force, 1e-6);
        let found = of(&r, "pull", "preload");
        c.at_most(&format!("A2 preload at {x}"), (found - FORCE).abs() / FORCE, 1e-6);
    }
    c.finish();
}

/// Writes the bar in linear tetrahedra as Gmsh 2.2 text, with its six sides and the surface `mid` between its halves.
fn write_bar(path: &Path) {
    let mesh = tet_box([0.0; 3], [LENGTH, SIDE, SIDE], [8, 3, 3]).unwrap();
    let mut names = String::new();
    let mut elements: Vec<String> = Vec::new();
    let mut line = |kind: usize, tag: usize, nodes: &[usize]| {
        let ids: Vec<String> = nodes.iter().map(|n| (n + 1).to_string()).collect();
        elements.push(format!("{} {kind} 2 {tag} {tag} {}", elements.len() + 1, ids.join(" ")));
    };
    for (i, face) in ["xmin", "xmax", "ymin", "ymax", "zmin", "zmax"].into_iter().enumerate() {
        writeln!(names, "2 {} \"{face}\"", i + 1).unwrap();
        for &f in mesh.surface_set(face).unwrap() {
            line(2, i + 1, &mesh.face_nodes(f));
        }
    }
    let middle = |n: &usize| (mesh.nodes()[*n][0] - 0.5 * LENGTH).abs() < 1e-9;
    for key in mesh.face_incidence().keys().filter(|k| k.iter().all(middle)) {
        line(2, 7, key);
    }
    for e in 0..mesh.n_elements() {
        line(4, 8, mesh.element_nodes(e));
    }
    let mut s = format!(
        "$MeshFormat\n2.2 0 8\n$EndMeshFormat\n$PhysicalNames\n8\n{names}2 7 \"mid\"\n3 8 \"solid\"\n\
         $EndPhysicalNames\n$Nodes\n{}\n",
        mesh.nodes().len()
    );
    for (n, p) in mesh.nodes().iter().enumerate() {
        writeln!(s, "{} {:?} {:?} {:?}", n + 1, p[0], p[1], p[2]).unwrap();
    }
    write!(
        s,
        "$EndNodes\n$Elements\n{}\n{}\n$EndElements\n",
        elements.len(),
        elements.join("\n")
    )
    .unwrap();
    std::fs::write(path, s).unwrap();
}

#[test]
fn a3_the_force_is_the_same_in_every_section() {
    let mut c = Checks(Vec::new());
    let dir = scratch("a3");
    write_bar(&dir.join("bar.msh"));
    let sections = [
        ("0.043", plane(0.043, 1.0)),
        ("0.1117", plane(0.1117, 1.0)),
        ("0.157 turned round", plane(0.157, -2.0)),
        ("mid", "surface = \"bar.mid\"\n".to_string()),
    ];
    for (name, section) in sections {
        let file = "[bodies.bar]\nfile = \"bar.msh\"\nquadratic = true\n\n";
        let r = run(&dir, &format!("{file}{}", bar_rest(0.3, &section)));
        c.holds(
            &format!("A3 {name} elements"),
            r.setup.model.mesh().blocks().iter().all(|b| b.kind().name() == "Tet10"),
            "Tet10",
        );
        check_bar(&mut c, &format!("A3 {name}"), &r, FORCE);
    }
    c.finish();
}

/// The joint of S1 between a wall at x = 0 and a flange at x = `REACH`: the bolts `left` and `right` and the sleeve between
/// them, all of the side `STEP`.
const REACH: f64 = 0.1;
const STEP: f64 = 0.01;
/// The moduli of the left bolt, the sleeve and the right bolt.
const MODULI: [f64; 3] = [2.0e11, 7.0e10, 1.0e11];
/// The preloads of the left and the right bolt.
const PULLS: [f64; 2] = [8.0e3, 5.0e3];
/// So small that it says only that the surfaces touch.
const TOUCH: f64 = 1.0e-9;
const TOLERANCE: f64 = 1.0e-13;

const JOINT_SETS: [(&str, usize); 12] = [
    ("left.xmin", 0),
    ("left.ymin", 1),
    ("left.zmin", 2),
    ("sleeve.xmin", 0),
    ("sleeve.ymin", 1),
    ("sleeve.zmin", 2),
    ("right.xmin", 0),
    ("right.ymin", 1),
    ("right.zmin", 2),
    ("flange.ymin", 1),
    ("flange.ymax", 1),
    ("flange.zmin", 2),
];

fn joint(load: f64) -> String {
    let mut s = String::new();
    for (i, name) in ["left", "sleeve", "right"].into_iter().enumerate() {
        writeln!(
            s,
            "[bodies.{name}]\norigin = [0.0, {:?}, 0.0]\nlengths = [{REACH:?}, {STEP:?}, {STEP:?}]\n\
             divisions = [4, 2, 2]\n",
            2.0 * i as f64 * STEP
        )
        .unwrap();
        s += &material(&format!("{name}.all"), MODULI[i], 0.0, 0.0);
    }
    writeln!(
        s,
        "[bodies.flange]\norigin = [{REACH:?}, 0.0, 0.0]\nlengths = [{:?}, {:?}, {STEP:?}]\ndivisions = [3, 5, 1]\n",
        3.0 * STEP,
        5.0 * STEP
    )
    .unwrap();
    s += &material("flange.all", 1.0e3 * MODULI[0], 0.0, 0.0);
    s += &held(&JOINT_SETS);
    for (name, force) in ["left", "right"].into_iter().zip(PULLS) {
        write!(
            s,
            "[ties.{name}]\nsurfaces = [\"{name}.xmax\", \"flange.xmin\"]\n\n\
             [preloads.{name}]\nelement_set = \"{name}.all\"\nforce = {force:?}\n{}\n",
            plane(0.04, 1.0)
        )
        .unwrap();
    }
    write!(
        s,
        "[contacts.seat]\nsurfaces = [\"sleeve.xmax\", \"flange.xmin\"]\ninterference = {TOUCH:?}\n\n\
         [contact_solver]\ntolerance = {TOLERANCE:?}\n\n\
         [loads.pull]\nkind = \"traction\"\nset = \"flange.xmax\"\ntraction = [{:?}, 0.0, 0.0]\n",
        load / (5.0 * STEP * STEP)
    )
    .unwrap();
    s
}

#[test]
fn s1_n1_l1_two_bolts_and_a_sleeve_share_the_load_until_the_joint_opens() {
    let mut c = Checks(Vec::new());
    let k = MODULI.map(|e| e * STEP * STEP / REACH);
    let clamp = PULLS[0] + PULLS[1];
    let opens = clamp * (k[0] + k[1] + k[2]) / k[1];
    for times in [0.0, 0.5, 0.9, 1.5] {
        let load = times * opens;
        let r = run(&scratch("s1"), &joint(load));
        println!(
            "S1 at {times}: {} {}",
            r.report["preloads"], r.report["contacts"]["seat"]
        );
        let (x, left) = if times < 1.0 {
            let x = load / (k[0] + k[1] + k[2]);
            (x, clamp - k[1] * x)
        } else {
            ((load - clamp) / (k[0] + k[2]), 0.0)
        };
        for ((name, pull), stiff) in ["left", "right"].into_iter().zip(PULLS).zip([k[0], k[2]]) {
            let found = of(&r, name, "preload");
            c.at_most(
                &format!("S1 preload {name} at {times}"),
                (found - pull).abs() / pull,
                1e-6,
            );
            let found = of(&r, name, "force");
            let off = (found - pull - stiff * x).abs() / clamp;
            c.at_most(&format!("S1 force {name} at {times}"), off, 1e-3);
            if times == 0.5 {
                let alone = pull + load * stiff / (k[0] + k[2]);
                let away = (found - pull).abs().min((found - alone).abs()) / clamp;
                c.holds(
                    &format!("N1 {name}"),
                    away > 1e-2,
                    &format!("{away:.3e} (limit > 1e-2)"),
                );
            }
        }
        let found = r.report["contacts"]["seat"]["normal_force"].as_f64().unwrap();
        c.at_most(
            &format!("S1 clamp force at {times}"),
            (found - left).abs() / clamp,
            1e-3,
        );
    }

    let load = 0.5 * opens;
    let r = run(&scratch("l1"), &joint(load));
    let bar = |y: f64| hex_box([0.0, y * STEP, 0.0], [REACH, STEP, STEP], [4, 2, 2]).unwrap();
    let flange = hex_box([REACH, 0.0, 0.0], [3.0 * STEP, 5.0 * STEP, STEP], [3, 5, 1]).unwrap();
    let (left, sleeve, right) = (bar(0.0), bar(2.0), bar(4.0));
    let parts: [(&str, &SolidMesh); 4] = [
        ("flange", &flange),
        ("left", &left),
        ("right", &right),
        ("sleeve", &sleeve),
    ];
    let mut mesh = assemble_parts(&parts).unwrap();
    mesh.add_element_set("all", (0..mesh.n_elements()).collect()).unwrap();
    let mut library = SolidModel::new(mesh);
    for (set, e) in [
        ("flange.all", 1.0e3 * MODULI[0]),
        ("left.all", MODULI[0]),
        ("right.all", MODULI[2]),
        ("sleeve.all", MODULI[1]),
    ] {
        library.add_material(set, elastic(e, 0.0, 0.0)).unwrap();
    }
    hold(&mut library, &JOINT_SETS);
    let traction = [load / (5.0 * STEP * STEP), 0.0, 0.0];
    library.add_load(Load::traction("flange.xmax", traction)).unwrap();
    let mortar = TieOptions::new(TieMethod::Mortar);
    for set in ["left.xmax", "right.xmax"] {
        add_tie(&mut library, set, "flange.xmin", &mortar).unwrap();
    }
    let preloads: Vec<Preload> = ["left.all", "right.all"]
        .into_iter()
        .zip(PULLS)
        .map(|(set, force)| Preload {
            section: Section::plane(library.mesh(), set, [0.04, 0.0, 0.0], [1.0, 0.0, 0.0]).unwrap(),
            force,
        })
        .collect();
    let penalty = r.report["contacts"]["seat"]["penalty"].as_f64().unwrap();
    let pair = [ContactPair::new("sleeve.xmax", Target::Surface("flange.xmin".into()), penalty).offset(-TOUCH)];
    let options = ContactOptions::new(1, TOLERANCE)
        .newton(NewtonOptions::new(1).max_iterations(30))
        .factor(DirectFactor::SupernodalNestedDissection)
        .quadratic_contactor(QuadraticContactor::Mortar);
    let direct = preload::solve(
        &library,
        &preloads,
        |m, f| contact::solve(m, &[], f, &pair, &options),
        |x| &x.result,
    )
    .unwrap();
    for (i, v) in direct.service.steps.iter().flat_map(|s| &s.solves).enumerate() {
        println!(
            "L1 solve {i}: penetration {:.2e}, rounding {:?}, residuals {:.1e?}, energies {:.1e?}",
            v.penetration, v.rounding, v.residuals, v.energies
        );
    }
    let u = direct.service.result.displacement_values();
    c.holds("L1", same_bits(u, displacement(&r)), "equal bits");
    c.finish();
}

/// The key of a diagnostic and what its text names.
type Told = (&'static str, &'static str);

#[test]
fn h1_a_piece_that_nothing_holds_while_tightening_is_refused_by_name() {
    let mut c = Checks(Vec::new());
    let dir = scratch("h1");
    let bar = format!("{BAR}{}", bar_rest(0.0, &plane(0.1, 1.0)));
    let end = "[constraints.c01]\nset = \"bar.xmax\"\ncomponents = [\"x\"]\n\n";
    assert!(bar.contains(end));
    let open = joint(1.0e3).replace(&format!("interference = {TOUCH:?}"), "gap = 1.0e-5");
    let cases: [(&str, String, &[Told]); 3] = [
        ("touches nothing", bar.replace(end, ""), &[("bodies.bar", "'bar'")]),
        (
            "behind an open gap",
            open,
            &[
                ("bodies.flange", "'flange'"),
                ("bodies.left", "'left'"),
                ("bodies.right", "'right'"),
            ],
        ),
        ("all held", joint(1.0e3), &[]),
    ];
    for (name, text, want) in cases {
        let mut said = refused(&dir, &text);
        said.sort();
        let ok = said.len() == want.len()
            && said.iter().zip(want).all(|((path, line, message), (key, body))| {
                path == key && line.is_some() && message.contains(body) && message.contains("tightened")
            });
        c.holds(&format!("H1 {name}"), ok, &format!("{said:?}"));
    }
    c.finish();
}

#[test]
fn x1_every_refusal_at_its_key() {
    let dir = scratch("x1");
    write_bar(&dir.join("bar.msh"));
    let good = plane(0.1, 1.0);
    let whole = format!("{BAR}{}", bar_rest(0.0, &good));
    let more = |rows: &str| format!("{whole}\n{rows}\n");
    let section = |rows: &str| format!("{BAR}{}", bar_rest(0.0, rows));
    let from_file = |rows: &str| format!("[bodies.bar]\nfile = \"bar.msh\"\n\n{}", bar_rest(0.0, rows));
    let force = |value: &str| whole.replace(&format!("force = {FORCE:?}"), value);
    let set = |value: &str| whole.replace("element_set = \"bar.all\"\nforce", &format!("{value}\nforce"));
    let p = "preloads.pull";
    let at = |k: &str| format!("{p}.{k}");
    // one set with two bars, both cut by the plane
    let two = whole.replace("\"bar.all\"\nforce", "\"all\"\nforce")
        + "\n[bodies.other]\norigin = [0.0, 1.0, 0.0]\nlengths = [0.2, 0.02, 0.02]\ndivisions = [8, 2, 2]\n\n"
        + &material("other.all", STIFF, 0.0, 0.0)
        + &held(&[("other.xmin", 0), ("other.ymin", 1), ("other.zmin", 2)]).replace("constraints.c", "constraints.d");
    let second = format!("\n[preloads.second]\nelement_set = \"bar.all\"\nforce = 1.0\n{good}");
    let along = "[constraints.e]\nset = \"bar.ymax\"\ncomponents = [\"x\"]\n";
    let pushed = "[loads.f]\nkind = \"nodal_force\"\nset = \"bar.ymax\"\nforce = [1.0, 0.0, 0.0]\n";
    let tied = "[bodies.side]\norigin = [0.05, 0.02, 0.0]\nlengths = [0.1, 0.02, 0.02]\ndivisions = [2, 1, 1]\n\n\
                [ties.side]\nsurfaces = [\"side.ymin\", \"bar.ymax\"]\n\n"
        .to_string()
        + &material("side.all", STIFF, 0.0, 0.0);
    let mut rows: Vec<(String, String)> = vec![
        (set(""), at("element_set")),
        (set("element_set = \"nowhere\""), at("element_set")),
        (force(""), at("force")),
        (force("force = 0.0"), at("force")),
        (force("force = -1.0"), at("force")),
        (section(""), p.into()),
        (section("origin = [0.1, 0.0, 0.0]\n"), at("normal")),
        (section("normal = [1.0, 0.0, 0.0]\n"), at("origin")),
        (section("origin = [0.1, 0.0]\nnormal = [1.0, 0.0, 0.0]\n"), at("origin")),
        (section(&plane(0.1, 0.0)), at("normal")),
        (section(&format!("{good}surface = \"bar.xmin\"\n")), at("surface")),
        (section("surface = \"nowhere\"\n"), at("surface")),
        // a side of the bar, and a plane beside it
        (section("surface = \"bar.xmin\"\n"), at("surface")),
        (from_file("surface = \"bar.ymax\"\n"), at("surface")),
        (section(&plane(0.3, 1.0)), at("origin")),
        (section(&format!("{good}lenght = 1.0\n")), at("lenght")),
        (two, at("origin")),
        (format!("{whole}{second}"), "preloads.second".into()),
        (more(along), p.into()),
        (more(pushed), p.into()),
        (more(&tied), p.into()),
        (more("[analysis]\ntype = \"modal\""), "preloads".into()),
    ];
    for other in [
        "buckling",
        "nonlinear",
        "transient",
        "reduction",
        "mode_stress",
        "solver",
        "cyclic",
        "properties.x",
        "rigid_sets.x",
        "supports.x",
        "linear_constraints.x",
    ] {
        rows.push((more(&format!("[{other}]")), "preloads".into()));
    }
    let mut missed = 0;
    for (i, (text, key)) in rows.iter().enumerate() {
        let said = refused(&dir, text);
        let ok = said.iter().any(|(path, line, _)| path == key && line.is_some());
        println!("X1 {i} {key}: {} {said:?}", if ok { "met" } else { "MISSED" });
        missed += usize::from(!ok);
    }
    let fine = refused(&dir, &from_file("surface = \"bar.mid\"\n"));
    println!("X1 the surface between two halves: {fine:?}");
    assert_eq!((missed, fine.len()), (0, 0));
}
