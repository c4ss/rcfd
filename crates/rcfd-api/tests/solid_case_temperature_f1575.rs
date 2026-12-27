//! F-1575 (ADR 1669): the table `[temperature]` of the solid case file against closed forms. C1, C2, N1: a cylinder of two
//! materials with films and a joint, from a Gmsh file; S1: a slab whose conductivity is linear in temperature; T1: the
//! thermal stress of a thick cylinder heated from inside; B1: a clamped bar with tables; F1: a linear field from a file;
//! L1: the bits of the library; V1: the `.vtu` and the report; X1: the refusals. Every value is printed.

use rcfd_api::solid_case::{run_solid_case_any, CaseRun, SolidCase, SolidOutcome, SolidRun};
use rcfd_fem::builders::{hex_box, tet_box, upgrade_to_tet10};
use rcfd_fem::conduction::{Boundary, Conduction, Conductivity, HeatContact};
use rcfd_fem::solve::{solve_static, StaticOptions, StaticSolver};
use rcfd_fem::thermal::temperature_field;
use rcfd_fem::tie::assemble_parts;
use rcfd_fem::{Constraint, Load, Material, SolidMesh, SolidModel};
use rcfd_post::solid_output::solid_fields;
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
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1575").join(name);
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

fn field(r: &SolidRun) -> &[f64] {
    temperature_field(&r.setup.model).unwrap().unwrap().0
}

fn displacement(r: &SolidRun) -> &[f64] {
    match &r.outcome {
        SolidOutcome::Static { result, .. } => result.displacement_values(),
        _ => panic!("not static"),
    }
}

fn nodal_stress(r: &SolidRun) -> Vec<f64> {
    match &r.outcome {
        SolidOutcome::Static { result, .. } => solid_fields(&r.setup.model, result).unwrap().stress,
        _ => panic!("not static"),
    }
}

fn same_bits(a: &[f64], b: &[f64]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x.to_bits() == y.to_bits())
}

/// A quarter of a cylinder between the radii `a` and `b`, `n` cells along the radius, 32 around, 1 along the axis, of linear
/// tetrahedra; its faces are `xmin` (bore), `xmax`, `ymin` (y = 0), `ymax` (x = 0), `zmin`, `zmax`.
fn quarter(a: f64, b: f64, n: usize) -> SolidMesh {
    let flat = tet_box([a, 0.0, 0.0], [b - a, PI / 2.0, 0.005], [n, 32, 1]).unwrap();
    let round = |p: &[f64; 3]| [p[0] * p[1].cos(), p[0] * p[1].sin(), p[2]];
    let mut mesh = SolidMesh::new(flat.nodes().iter().map(round).collect()).unwrap();
    for block in flat.blocks() {
        mesh.add_block(block.kind(), block.connectivity().to_vec()).unwrap();
    }
    mesh.add_element_set("all", flat.element_set("all").unwrap().to_vec())
        .unwrap();
    for set in FACES {
        mesh.add_surface_set(set, flat.surface_set(set).unwrap().to_vec())
            .unwrap();
    }
    mesh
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

/// Symmetry on the two cut planes and no motion along the axis.
fn held(part: &str) -> String {
    let mut s = String::new();
    for (face, component) in [("ymin", "y"), ("ymax", "x"), ("zmin", "z"), ("zmax", "z")] {
        writeln!(
            s,
            "[constraints.{part}_{face}]\nset = \"{part}_{face}\"\ncomponents = [\"{component}\"]\n"
        )
        .unwrap();
    }
    s
}

const ELASTIC: &str = "youngs_modulus = 2.0e11\npoisson_ratio = 0.3\nexpansion = 1.2e-5\n";

/// Radii, conductivities, films and the resistance of the joint of C1.
const A: f64 = 0.04;
const B: f64 = 0.05;
const C: f64 = 0.07;
const K: [f64; 2] = [15.0, 45.0];
const H: [f64; 2] = [2000.0, 500.0];
const GAS: [f64; 2] = [900.0, 350.0];
const JOINT: f64 = 5e-4;

/// The heat per length of the closed form with the joint `joint`.
fn heat_per_length(joint: f64) -> f64 {
    (GAS[0] - GAS[1])
        / (1.0 / (2.0 * PI * A * H[0])
            + (B / A).ln() / (2.0 * PI * K[0])
            + joint / (2.0 * PI * B)
            + (C / B).ln() / (2.0 * PI * K[1])
            + 1.0 / (2.0 * PI * C * H[1]))
}

/// The temperature of the closed form at `r` in the inner or the outer part.
fn cylinder(joint: f64, inner: bool, r: f64) -> f64 {
    let q = heat_per_length(joint) / (2.0 * PI);
    if inner {
        GAS[0] - q / (A * H[0]) - q * (r / A).ln() / K[0]
    } else {
        GAS[1] + q / (C * H[1]) + q * (C / r).ln() / K[1]
    }
}

#[test]
fn c1_c2_n1_l1_v1_the_cylinder_of_two_materials() {
    let mut c = Checks(Vec::new());
    let dir = scratch("cylinder");
    write_msh(
        &dir.join("cylinder.msh"),
        &[("in", &quarter(A, B, 4)), ("out", &quarter(B, C, 5))],
    );
    let mut text = String::from(
        "title = \"two materials\"\n\n[mesh]\nsource = \"file\"\nfile = \"cylinder.msh\"\nquadratic = true\n\n\
         [output]\nvtu = \"c.vtu\"\nreport = \"c.json\"\n\n[temperature]\nreference = 293.15\n\n",
    );
    for (i, part) in ["in", "out"].into_iter().enumerate() {
        let (face, h, gas, k) = (["xmin", "xmax"][i], H[i], GAS[i], K[i]);
        write!(
            text,
            "[materials.{part}]\nelement_set = \"{part}\"\n{ELASTIC}\n[temperature.materials.{part}]\nconductivity = \
             [{k:?}]\n\n[temperature.boundaries.{part}]\nsurface = \"{part}_{face}\"\nfilm_coefficient = \
             {h:?}\ngas_temperature = {gas:?}\n\n{}",
            held(part)
        )
        .unwrap();
    }
    write!(
        text,
        "[temperature.contacts.joint]\nsurfaces = [\"in_xmax\", \"out_xmin\"]\nresistance = {JOINT:?}\n"
    )
    .unwrap();
    let r = run(&dir, &text);
    let mesh = r.setup.model.mesh();
    let t = field(&r);
    let mut of_inner = vec![false; t.len()];
    for &e in mesh.element_set("in").unwrap() {
        mesh.element_nodes(e).iter().for_each(|&n| of_inner[n] = true);
    }
    let kinds: Vec<&str> = mesh.blocks().iter().map(|b| b.kind().name()).collect();
    c.holds(
        "C1 elements",
        kinds.iter().all(|k| *k == "Tet10"),
        &format!("{kinds:?}"),
    );
    let far = |joint: f64| {
        mesh.nodes()
            .iter()
            .zip(t)
            .zip(&of_inner)
            .fold(0.0f64, |m, ((p, t), inner)| {
                let radius = (p[0] * p[0] + p[1] * p[1]).sqrt();
                m.max((t - cylinder(joint, *inner, radius)).abs() / (GAS[0] - GAS[1]))
            })
    };
    c.at_most("C1 temperature", far(JOINT), 0.005);
    c.holds(
        "N1",
        far(0.0) > 0.005,
        &format!("{:.3e} without the joint (limit > 5e-3)", far(0.0)),
    );
    let heat = &r.report["temperature"]["heat"];
    let watt = |v: &serde_json::Value| v.as_f64().unwrap();
    // a quarter of the cylinder, 5 mm long
    let exact = heat_per_length(JOINT) * 0.005 / 4.0;
    for (name, q) in [
        ("bore", watt(&heat["boundaries"]["in"])),
        ("outside", -watt(&heat["boundaries"]["out"])),
        ("joint", watt(&heat["contacts"]["joint"])),
    ] {
        c.at_most(&format!("C1 heat {name}"), (q - exact).abs() / exact, 0.005);
    }
    c.at_most("C2", watt(&heat["relative_difference"]), 1e-10);

    let film = |i: usize| Boundary::Film {
        coefficient: H[i],
        gas_temperature: GAS[i],
    };
    let library = Conduction {
        conductivity: ["in", "out"]
            .into_iter()
            .zip(K)
            .map(|(s, k)| (s.to_string(), Conductivity::constant(k).unwrap()))
            .collect(),
        boundaries: vec![("in_xmin".into(), film(0)), ("out_xmax".into(), film(1))],
        contacts: vec![HeatContact {
            first: "in_xmax".into(),
            second: "out_xmin".into(),
            resistance: JOINT,
        }],
    };
    let direct = library.solve(mesh).unwrap();
    c.holds("L1 heat solution", same_bits(&direct.temperature, t), "equal bits");

    let vtu = std::fs::read_to_string(dir.join("c.vtu")).unwrap();
    let at = vtu.find("Name=\"temperature\"").expect("the array temperature");
    let body = &vtu[at + vtu[at..].find('>').unwrap() + 1..];
    let written: Vec<f64> = body[..body.find('<').unwrap()]
        .split_whitespace()
        .map(|x| x.parse().unwrap())
        .collect();
    c.holds("V1 .vtu", same_bits(&written, t), &format!("{} values", written.len()));
    let (lo, hi) = t
        .iter()
        .fold((f64::INFINITY, 0.0f64), |(l, h), t| (l.min(*t), h.max(*t)));
    let report = &r.report["temperature"];
    let ok = same_bits(&[watt(&report["min"]), watt(&report["max"])], &[lo, hi]);
    c.holds("V1 report", ok, &format!("{lo:.3} to {hi:.3} K"));
    c.finish();
}

#[test]
fn s1_c2_a_slab_whose_conductivity_is_linear_in_temperature() {
    let mut c = Checks(Vec::new());
    let text = format!(
        "[mesh]\nelement = \"tet10\"\nlengths = [0.1, 0.02, 0.02]\ndivisions = [10, 2, 2]\n\n[materials.m]\n{ELASTIC}\n\
         [constraints.root]\nset = \"xmin\"\ncomponents = [\"x\", \"y\", \"z\"]\n\n\
         [temperature]\nreference = 300.0\n\n[temperature.materials.m]\ntemperatures = [300.0, 900.0]\n\
         conductivity = [10.0, 40.0]\n\n[temperature.boundaries.cold]\nsurface = \"xmin\"\ntemperature = 300.0\n\n\
         [temperature.boundaries.hot]\nsurface = \"xmax\"\ntemperature = 900.0\n"
    );
    let r = run(&scratch("slab"), &text);
    // k = 10 (1 + b u), u = T - 300: u + b u^2/2 = (600 + b 600^2/2) x/L
    let b = 0.005;
    let exact = |x: f64| 300.0 + ((1.0 + 2.0 * b * 1500.0 * x / 0.1f64).sqrt() - 1.0) / b;
    let mesh = r.setup.model.mesh();
    let far = mesh
        .nodes()
        .iter()
        .zip(field(&r))
        .fold(0.0f64, |m, (p, t)| m.max((t - exact(p[0])).abs() / 600.0));
    c.at_most("S1 temperature", far, 0.005);
    let heat = &r.report["temperature"]["heat"];
    let q = 25.0 * 600.0 / 0.1 * 0.02 * 0.02;
    let found = heat["boundaries"]["hot"].as_f64().unwrap();
    c.at_most("S1 heat", (found - q).abs() / q, 0.005);
    c.at_most("C2 S1", heat["relative_difference"].as_f64().unwrap(), 1e-10);
    println!("S1 steps {}", heat["steps"]);
    c.finish();
}

#[test]
fn t1_the_thermal_stress_of_a_thick_cylinder() {
    let mut c = Checks(Vec::new());
    let dir = scratch("stress");
    let (a, b, d) = (0.04, 0.08, 300.0);
    write_msh(&dir.join("thick.msh"), &[("p", &quarter(a, b, 12))]);
    let text = format!(
        "[mesh]\nsource = \"file\"\nfile = \"thick.msh\"\nquadratic = true\n\n[materials.p]\nelement_set = \"p\"\n{ELASTIC}\n{}\
         [temperature]\nreference = 300.0\n\n[temperature.materials.p]\nconductivity = [40.0]\n\n\
         [temperature.boundaries.bore]\nsurface = \"p_xmin\"\ntemperature = 600.0\n\n\
         [temperature.boundaries.outside]\nsurface = \"p_xmax\"\ntemperature = 300.0\n",
        held("p")
    );
    let r = run(&dir, &text);
    let log = (b / a).ln();
    let (e, nu, alpha) = (2.0e11, 0.3, 1.2e-5);
    let scale = alpha * e / (1.0 - nu);
    let theta = |r: f64| d * (b / r).ln() / log;
    let j = |r: f64| d / log * (r * r * (b / r).ln() / 2.0 - a * a * log / 2.0 + (r * r - a * a) / 4.0);
    let ring = j(b) / (b * b - a * a);
    let exact = |r: f64| {
        [
            scale / (r * r) * ((r * r - a * a) * ring - j(r)),
            scale / (r * r) * ((r * r + a * a) * ring + j(r) - theta(r) * r * r),
            scale * (2.0 * nu * ring - theta(r)),
        ]
    };
    let top = exact(a)[1].abs();
    c.at_most("T1 closed form, outer face free", exact(b)[0].abs() / top, 1e-12);
    let mut worst = [0.0f64; 3];
    for (p, s) in r.setup.model.mesh().nodes().iter().zip(nodal_stress(&r).chunks(6)) {
        let radius = (p[0] * p[0] + p[1] * p[1]).sqrt();
        let (x, y) = (p[0] / radius, p[1] / radius);
        let found = [
            x * x * s[0] + y * y * s[1] + 2.0 * x * y * s[3],
            y * y * s[0] + x * x * s[1] - 2.0 * x * y * s[3],
            s[2],
        ];
        for ((w, f), want) in worst.iter_mut().zip(found).zip(exact(radius)) {
            let off = (f - want).abs() / top;
            *w = w.max(if off.is_nan() { f64::INFINITY } else { off });
        }
    }
    println!("T1 largest hoop stress {:.1} MPa", top / 1e6);
    for (name, w) in ["radial", "hoop", "axial"].iter().zip(worst) {
        c.at_most(&format!("T1 {name}"), w, 0.02);
    }
    c.finish();
}

fn displacements(model: &mut SolidModel, held: &[(&str, &[usize])]) {
    for (set, components) in held {
        for &k in *components {
            model.add_constraint(Constraint::displacement(set, k, 0.0)).unwrap();
        }
    }
}

fn solved(model: &SolidModel) -> Vec<f64> {
    let options = StaticOptions::with_solver(StaticSolver::Direct);
    solve_static(model, &options).unwrap().displacement_values().to_vec()
}

#[test]
fn b1_l1_the_clamped_bar_with_tables() {
    let mut c = Checks(Vec::new());
    let text = "[mesh]\nelement = \"hex8\"\nlengths = [1.0, 0.1, 0.1]\ndivisions = [4, 1, 1]\n\n[materials.m]\n\
                youngs_modulus = 2.0e11\npoisson_ratio = 0.3\n\n[constraints.a]\nset = \"xmin\"\ncomponents = [\"x\"]\n\n\
                [constraints.b]\nset = \"xmax\"\ncomponents = [\"x\"]\n\n[constraints.c]\nset = \"ymin\"\n\
                components = [\"y\"]\n\n[constraints.d]\nset = \"zmin\"\ncomponents = [\"z\"]\n\n\
                [temperature]\nreference = 300.0\nuniform = 700.0\n\n[temperature.materials.m]\n\
                temperatures = [300.0, 500.0, 900.0]\nyoungs_modulus = [2.0e11, 1.8e11, 1.2e11]\n\
                expansion = [1.1e-5, 1.3e-5, 1.5e-5]\n";
    let r = run(&scratch("bar"), text);
    let exact = -1.5e11 * 5.1e-3;
    let far = nodal_stress(&r).chunks(6).fold(0.0f64, |m, s| {
        let rest = s[1..].iter().fold(0.0f64, |m, x| m.max(x.abs()));
        m.max((s[0] - exact).abs()).max(rest)
    });
    c.at_most("B1", far / exact.abs(), 1e-9);

    let mesh = hex_box([0.0; 3], [1.0, 0.1, 0.1], [4, 1, 1]).unwrap();
    let n = mesh.nodes().len();
    let mut model = SolidModel::new(mesh);
    let base = Material::isotropic_elastic(2.0e11, 0.3, 0.0, 0.0).unwrap();
    let columns = vec![
        ("e".to_string(), vec![2.0e11, 1.8e11, 1.2e11]),
        ("expansion".to_string(), vec![1.1e-5, 1.3e-5, 1.5e-5]),
    ];
    let tables = Material::tabulated(base, vec![300.0, 500.0, 900.0], columns).unwrap();
    model.add_material("all", tables).unwrap();
    displacements(
        &mut model,
        &[("xmin", &[0]), ("xmax", &[0]), ("ymin", &[1]), ("zmin", &[2])],
    );
    model.add_load(Load::temperature(vec![700.0; n], 300.0)).unwrap();
    c.holds("L1 bar", same_bits(&solved(&model), displacement(&r)), "equal bits");
    c.finish();
}

const FREE_BODY: &str = "[mesh]\nelement = \"tet10\"\nlengths = [1.0, 0.5, 0.5]\ndivisions = [2, 1, 1]\n\n\
    [materials.m]\nyoungs_modulus = 2.0e11\npoisson_ratio = 0.3\nexpansion = 1.2e-5\n\n\
    [node_sets.p]\nbox_min = [-1e-6, -1e-6, -1e-6]\nbox_max = [1e-6, 1e-6, 1e-6]\n\n\
    [node_sets.q]\nbox_min = [0.999999, -1e-6, -1e-6]\nbox_max = [1.000001, 1e-6, 1e-6]\n\n\
    [node_sets.r]\nbox_min = [-1e-6, 0.499999, -1e-6]\nbox_max = [1e-6, 0.500001, 1e-6]\n\n\
    [constraints.p]\nset = \"p\"\ncomponents = [\"x\", \"y\", \"z\"]\n\n[constraints.q]\nset = \"q\"\n\
    components = [\"y\", \"z\"]\n\n[constraints.r]\nset = \"r\"\ncomponents = [\"z\"]\n\n";

#[test]
fn f1_l1_a_linear_field_from_a_file_gives_no_stress() {
    let mut c = Checks(Vec::new());
    let dir = scratch("field");
    let mesh = upgrade_to_tet10(&tet_box([0.0; 3], [1.0, 0.5, 0.5], [2, 1, 1]).unwrap())
        .unwrap()
        .0;
    let field: Vec<f64> = mesh.nodes().iter().map(|p| 300.0 + 200.0 * p[0]).collect();
    let mut csv = String::from("node,temperature\n");
    // from the last node to the first: the order of the rows is free
    for (n, t) in field.iter().enumerate().rev() {
        writeln!(csv, "{n},{t:?}").unwrap();
    }
    std::fs::write(dir.join("t.csv"), csv).unwrap();
    let r = run(
        &dir,
        &format!("{FREE_BODY}[temperature]\nreference = 300.0\nfile = \"t.csv\"\n"),
    );
    let largest = nodal_stress(&r).iter().fold(0.0f64, |m, s| m.max(s.abs()));
    c.at_most("F1", largest / (1.2e-5 * 2.0e11 * 200.0), 1e-9);

    let mut model = SolidModel::new(mesh);
    let at = |model: &SolidModel, q: [f64; 3]| {
        let nodes = model.mesh().nodes().iter();
        nodes
            .enumerate()
            .filter(|(_, p)| (0..3).all(|k| (p[k] - q[k]).abs() < 1e-9))
            .map(|(n, _)| n)
            .collect::<Vec<_>>()
    };
    let points = [("p", [0.0; 3]), ("q", [1.0, 0.0, 0.0]), ("r", [0.0, 0.5, 0.0])];
    let mut named = model.mesh().clone();
    for (name, q) in points {
        named.add_node_set(name, at(&model, q)).unwrap();
    }
    model = SolidModel::new(named);
    let steel = Material::isotropic_elastic(2.0e11, 0.3, 0.0, 1.2e-5).unwrap();
    model.add_material("all", steel).unwrap();
    displacements(&mut model, &[("p", &[0, 1, 2]), ("q", &[1, 2]), ("r", &[2])]);
    model.add_load(Load::temperature(field, 300.0)).unwrap();
    c.holds("L1 field", same_bits(&solved(&model), displacement(&r)), "equal bits");
    c.finish();
}

#[test]
fn x1_every_refusal_at_its_key() {
    let heat = "[temperature]\nreference = 300.0\n\n[temperature.materials.m]\nconductivity = [40.0]\n\n\
                [temperature.boundaries.a]\nsurface = \"xmin\"\ntemperature = 600.0\n";
    let uniform = "[temperature]\nreference = 300.0\nuniform = 400.0\n";
    let table = |rows: &str| format!("{uniform}\n[temperature.materials.m]\n{rows}\n");
    let boundary = |rows: &str| heat.replace("temperature = 600.0", rows);
    let contact = |rows: &str| format!("{heat}\n[temperature.contacts.c]\n{rows}\n");
    let (t, m, b) = ("temperature", "temperature.materials.m", "temperature.boundaries.a");
    let mut rows: Vec<(String, String)> = vec![
        (format!("{uniform}\n[analysis]\ntype = \"modal\"\n"), t.into()),
        ("[temperature]\nuniform = 400.0\n".into(), format!("{t}.reference")),
        ("[temperature]\nreference = 300.0\n".into(), t.into()),
        (format!("{uniform}file = \"t.csv\"\n"), format!("{t}.file")),
        (format!("{uniform}file = 1\n"), format!("{t}.file")),
        (format!("{uniform}unifrom = 1.0\n"), format!("{t}.unifrom")),
        (
            heat.replace("300.0\n", "300.0\nuniform = 1.0\n"),
            format!("{t}.boundaries"),
        ),
        (
            "[temperature]\nreference = 300.0\nfile = \"absent.csv\"\n".into(),
            format!("{t}.file"),
        ),
        (table("temperatures = [300.0, 500.0]"), m.into()),
        (table("youngs_modulus = [1.0e11]"), format!("{m}.youngs_modulus")),
        (
            table("temperatures = [300.0, 500.0]\nexpansion = [1.0e-5]"),
            format!("{m}.expansion"),
        ),
        (
            table("temperatures = [300.0, 500.0]\npoisson_ratio = [0.3, 0.5]"),
            format!("{m}.poisson_ratio"),
        ),
        (
            table("temperatures = [500.0, 300.0]\nexpansion = [1.0e-5, 1.0e-5]"),
            format!("{m}.temperatures"),
        ),
        // a temperature outside the table
        (
            table("temperatures = [300.0, 350.0]\nexpansion = [1.0e-5, 1.0e-5]"),
            t.into(),
        ),
        (
            uniform.to_string() + "\n[temperature.materials.x]\nconductivity = [1.0]\n",
            format!("{t}.materials.x"),
        ),
        (
            heat.replace(
                "conductivity = [40.0]",
                "expansion = [1.0e-5, 1.0e-5]\ntemperatures = [300.0, 600.0]",
            ),
            format!("{m}.conductivity"),
        ),
        (boundary(""), b.into()),
        (boundary("temperature = 600.0\nflux = 1.0"), b.into()),
        (boundary("film_coefficient = 10.0"), format!("{b}.gas_temperature")),
        (
            boundary("flux = 1.0\ngas_temperature = 10.0"),
            format!("{b}.gas_temperature"),
        ),
        (heat.replace("\"xmin\"", "\"nowhere\""), format!("{b}.surface")),
        // a flux alone leaves the level free
        (boundary("flux = 1.0"), t.into()),
        (
            contact("surfaces = [\"xmax\"]\nresistance = 1.0"),
            format!("{t}.contacts.c.surfaces"),
        ),
        (
            contact("surfaces = [\"xmax\", \"nowhere\"]\nresistance = 1.0"),
            format!("{t}.contacts.c.surfaces"),
        ),
        (
            contact("surfaces = [\"xmax\", \"ymax\"]"),
            format!("{t}.contacts.c.resistance"),
        ),
        // surfaces that share nodes
        (contact("surfaces = [\"xmax\", \"ymax\"]\nresistance = 1.0"), t.into()),
    ];
    for other in [
        "buckling",
        "transient",
        "nonlinear",
        "fatigue",
        "cyclic",
        "reduction",
        "mode_stress",
    ] {
        rows.push((format!("{uniform}\n[{other}]\n"), t.into()));
    }
    rows.push((format!("{uniform}\n[load_only.x]\nelement_set = \"all\"\n"), t.into()));
    let mut missed = 0;
    let dir = scratch("refused");
    for (i, (tables, key)) in rows.iter().enumerate() {
        let text = format!("{FREE_BODY}{tables}");
        let file = dir.join(format!("{i}.toml"));
        std::fs::write(&file, &text).unwrap();
        let said = match run_solid_case_any(&file, None) {
            Ok(_) => Vec::new(),
            Err(d) => d,
        };
        let ok = said.iter().any(|d| d.path == *key && d.line.is_some());
        println!("X1 {i} {key}: {} {said:?}", if ok { "met" } else { "MISSED" });
        missed += usize::from(!ok);
    }
    // rows of a field file
    for (i, csv) in [
        "",
        "a,b\n0,1.0\n",
        "node,temperature\n0,1.0\n",
        "node,temperature\n0,1.0\n0,1.0\n",
    ]
    .iter()
    .chain(&["node,temperature\n999,1.0\n", "node,temperature\n0,inf\n"])
    .enumerate()
    {
        std::fs::write(dir.join("t.csv"), csv).unwrap();
        let text = format!("{FREE_BODY}[temperature]\nreference = 300.0\nfile = \"t.csv\"\n");
        let said = SolidCase::parse_toml_in(&text, &dir)
            .unwrap()
            .build()
            .err()
            .unwrap_or_default();
        let ok = said.iter().any(|d| d.path == "temperature.file");
        println!("X1 field {i}: {} {said:?}", if ok { "met" } else { "MISSED" });
        missed += usize::from(!ok);
    }
    assert_eq!(missed, 0);
}
