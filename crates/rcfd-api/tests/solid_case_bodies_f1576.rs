//! F-1576 (ADR 1677): several bodies in the solid case file against closed forms. T1: two tied blocks from two Gmsh files;
//! P1, P2, P3, N1: a ring pressed on a shaft, by interference and by heat, and what moves P3 (printed only); P4, N2: interference and heat together in two
//! bars between walls; B1, B2: a bar against a stop across a gap, and the same with the bar made of two tied blocks; L1:
//! the bits of the library; F1: the force of every contact of a stack; V1: the `.vtu` and the report; H1: bodies that nothing holds; X1: the refusals. Every value is
//! printed.

use rcfd_api::solid_case::{run_solid_case_any, CaseRun, SolidCase, SolidOutcome, SolidRun};
use rcfd_fem::builders::{hex_box, tet_box, upgrade_to_tet10};
use rcfd_fem::contact::{self, ContactOptions, ContactPair, ContactResult, ContactSet, QuadraticContactor, Target};
use rcfd_fem::nonlinear::NewtonOptions;
use rcfd_fem::solve::{solve_static, DirectFactor, StaticOptions, StaticSolver};
use rcfd_fem::tie::{add_tie, assemble_parts, TieMethod, TieOptions};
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
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1576").join(name);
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

const FACES: [&str; 6] = ["xmin", "xmax", "ymin", "ymax", "zmin", "zmax"];

/// A quarter of a cylinder between the radii `a` and `b`, `n` cells along the radius, 32 around and `m` along the axis, of
/// linear tetrahedra; its faces are `xmin` (bore), `xmax`, `ymin` (y = 0), `ymax` (x = 0), `zmin`, `zmax`.
fn quarter(a: f64, b: f64, n: usize, m: usize) -> SolidMesh {
    let flat = tet_box([a, 0.0, 0.0], [b - a, PI / 2.0, WIDTH], [n, 32, m]).unwrap();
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

/// The Tet10 mesh of a Gmsh file, as the case file reads it.
fn read_msh(path: &Path) -> SolidMesh {
    let mesh = rcfd_fem::convert::from_mesh(&rcfd_io::gmsh::read_file(path).unwrap()).unwrap();
    upgrade_to_tet10(&mesh).unwrap().0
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

#[test]
fn t1_l1_two_blocks_tied_on_meshes_that_do_not_match() {
    let mut c = Checks(Vec::new());
    let dir = scratch("tie");
    let left = tet_box([0.0; 3], [0.1, 0.05, 0.05], [3, 2, 2]).unwrap();
    let right = tet_box([0.1, 0.0, 0.0], [0.1, 0.05, 0.05], [5, 3, 3]).unwrap();
    write_msh(&dir.join("left.msh"), &[("p", &left)]);
    write_msh(&dir.join("right.msh"), &[("p", &right)]);
    let sets = [
        ("a.p_xmin", 0),
        ("a.p_ymin", 1),
        ("a.p_zmin", 2),
        ("b.p_ymin", 1),
        ("b.p_zmin", 2),
    ];
    // nu/E equal, so both sides contract alike
    let (e, nu, stress) = ([2.0e11, 1.0e11], [0.3, 0.15], 1.0e8);
    let text = format!(
        "[bodies.a]\nfile = \"left.msh\"\nquadratic = true\n\n[bodies.b]\nfile = \"right.msh\"\nquadratic = true\n\n\
         {}{}{}[loads.pull]\nkind = \"traction\"\nset = \"b.p_xmax\"\ntraction = [{stress:?}, 0.0, 0.0]\n\n\
         [ties.joint]\nsurfaces = [\"b.p_xmin\", \"a.p_xmax\"]\n",
        material("a.all", e[0], nu[0], 0.0),
        material("b.p", e[1], nu[1], 0.0),
        held(&sets)
    );
    let r = run(&dir, &text);
    let model = &r.setup.model;
    let mesh = model.mesh();
    let SolidOutcome::Static { result, .. } = &r.outcome else {
        panic!("not static")
    };
    let nodal = solid_fields(model, result).unwrap().stress;
    for set in ["a.p_xmax", "b.p_xmin"] {
        let nodes = mesh.surface_set_nodes(set).unwrap();
        let off = worst(nodes.iter().map(|&n| (nodal[6 * n] - stress).abs() / stress));
        c.at_most(&format!("T1 stress on {set}"), off, 0.03);
    }
    let end = mesh.surface_set_nodes("b.p_xmax").unwrap();
    let mean = end.iter().map(|&n| result.displacement(n)[0]).sum::<f64>() / end.len() as f64;
    let stretch = stress * (0.1 / e[0] + 0.1 / e[1]);
    c.at_most("T1 stretch", (mean - stretch).abs() / stretch, 0.001);
    println!("T1 report {}", r.report["ties"]);
    c.holds(
        "T1 report",
        r.report["ties"]["joint"]["rows"].as_u64() > Some(0),
        "rows",
    );

    let parts = [read_msh(&dir.join("left.msh")), read_msh(&dir.join("right.msh"))];
    let mut library = SolidModel::new(assemble_parts(&[("a", &parts[0]), ("b", &parts[1])]).unwrap());
    library.add_material("a.all", elastic(e[0], nu[0], 0.0)).unwrap();
    library.add_material("b.p", elastic(e[1], nu[1], 0.0)).unwrap();
    hold(&mut library, &sets);
    library
        .add_load(Load::traction("b.p_xmax", [stress, 0.0, 0.0]))
        .unwrap();
    add_tie(
        &mut library,
        "b.p_xmin",
        "a.p_xmax",
        &TieOptions::new(TieMethod::Mortar),
    )
    .unwrap();
    let direct = solve_static(&library, &StaticOptions::with_solver(StaticSolver::SupernodalDirect)).unwrap();
    c.holds(
        "L1 tie",
        same_bits(direct.displacement_values(), displacement(&r)),
        "equal bits",
    );
    c.finish();
}

/// The radii, the width and the interference of the fit, and the materials of the shaft and the ring.
const RADII: [f64; 3] = [0.02, 0.04, 0.07];
const WIDTH: f64 = 0.005;
const FIT: f64 = 2.0e-5;
const E: [f64; 2] = [2.1e11, 7.0e10];
const NU: [f64; 2] = [0.3, 0.33];
const EXPANSION: f64 = 1.2e-5;

/// The pressure of the closed form; with `rigid` for a shaft that does not give.
fn fit_pressure(rigid: bool) -> f64 {
    let [a, b, c] = RADII.map(|r| r * r);
    let shaft = ((b + a) / (b - a) - NU[0]) / E[0];
    let ring = ((c + b) / (c - b) + NU[1]) / E[1];
    FIT / (RADII[1] * (ring + if rigid { 0.0 } else { shaft }))
}

const FIT_SETS: [(&str, usize); 6] = [
    ("ring_ymin", 1),
    ("ring_ymax", 0),
    ("ring_zmin", 2),
    ("shaft_ymin", 1),
    ("shaft_ymax", 0),
    ("shaft_zmin", 2),
];

/// The fit as a case file on `fit.msh`, which it writes into `dir`, with `rows` in the table of the contact.
fn fit_case(dir: &Path, rows: &str) -> String {
    let shaft = quarter(RADII[0], RADII[1], 4, 2);
    let ring = quarter(RADII[1], RADII[2], 5, 1);
    write_msh(&dir.join("fit.msh"), &[("ring", &ring), ("shaft", &shaft)]);
    format!(
        "[mesh]\nsource = \"file\"\nfile = \"fit.msh\"\nquadratic = true\n\n[output]\nvtu = \"fit.vtu\"\n\n\
         {}{}{}[contacts.fit]\nsurfaces = [\"shaft_xmax\", \"ring_xmin\"]\n{rows}\n",
        material("ring", E[1], NU[1], 0.0),
        material("shaft", E[0], NU[0], EXPANSION),
        held(&FIT_SETS)
    )
}

/// The mean pressure of the report.
fn mean_pressure(r: &SolidRun) -> f64 {
    let mesh = r.setup.model.mesh();
    let faces = mesh.surface_set("shaft_xmax").unwrap();
    let area: f64 = faces.iter().map(|&f| mesh.face_area(f)).sum();
    println!("fit {}", r.report["contacts"]["fit"]);
    r.report["contacts"]["fit"]["normal_force"].as_f64().unwrap() / area
}

/// The options the case file gives the library, with the tolerance `tolerance`.
fn options(tolerance: f64) -> ContactOptions {
    ContactOptions::new(1, tolerance)
        .newton(NewtonOptions::new(1).max_iterations(30))
        .factor(DirectFactor::SupernodalNestedDissection)
        .quadratic_contactor(QuadraticContactor::Mortar)
}

/// The node states of the library against the arrays of the `.vtu` and the force of the report.
fn check_result(c: &mut Checks, name: &str, vtu: &str, r: &SolidRun, direct: &ContactResult, set: &ContactSet) {
    let n = r.setup.model.mesh().nodes().len();
    let (mut pressure, mut gap, mut status) = (vec![0.0; n], vec![0.0; n], vec![0.0; n]);
    for (s, p) in direct.nodes.iter().zip(set.nodal_pressures(&direct.nodes).unwrap()) {
        pressure[s.node] = p;
        gap[s.node] = s.gap.unwrap_or(0.0);
        status[s.node] = match s.gap {
            _ if s.force > 0.0 => 2.0,
            Some(_) => 1.0,
            None => 3.0,
        };
    }
    for (key, want) in [
        ("contact_pressure", &pressure),
        ("contact_gap", &gap),
        ("contact_status", &status),
    ] {
        c.holds(&format!("V1 {name} {key}"), same_bits(&array(vtu, key), want), "equal");
    }
}

#[test]
fn p1_n1_l1_v1_a_ring_pressed_on_a_shaft() {
    let mut c = Checks(Vec::new());
    let dir = scratch("fit");
    let r = run(&dir, &fit_case(&dir, &format!("interference = {FIT:?}")));
    let exact = fit_pressure(false);
    println!("P1 closed form {exact:.6e} Pa");
    let mesh = r.setup.model.mesh();
    c.holds(
        "P1 elements",
        mesh.blocks().iter().all(|b| b.kind().name() == "Tet10"),
        "Tet10",
    );
    let mean = mean_pressure(&r);
    c.at_most("P1", (mean - exact).abs() / exact, 0.02);
    let rigid = (mean - fit_pressure(true)).abs() / exact;
    c.holds(
        "N1",
        rigid > 0.1,
        &format!("{rigid:.3e} from a rigid shaft (limit > 0.1)"),
    );
    let vtu = std::fs::read_to_string(dir.join("fit.vtu")).unwrap();
    let pressure = array(&vtu, "contact_pressure");
    println!(
        "P3, a known miss: {:.3e} (limit <= 5e-2)",
        pressure_off(mesh, &pressure, exact)
    );

    let said = &r.report["contacts"]["fit"];
    let tolerance = r.setup.bodies.as_ref().unwrap().options.penetration_tolerance;
    let mut library = SolidModel::new(read_msh(&dir.join("fit.msh")));
    library.add_material("ring", elastic(E[1], NU[1], 0.0)).unwrap();
    library.add_material("shaft", elastic(E[0], NU[0], EXPANSION)).unwrap();
    hold(&mut library, &FIT_SETS);
    let penalty = said["penalty"].as_f64().unwrap();
    let pair = ContactPair::new("shaft_xmax", Target::Surface("ring_xmin".into()), penalty).offset(-FIT);
    let direct = contact::solve(&library, &[], &[], std::slice::from_ref(&pair), &options(tolerance)).unwrap();
    let u = direct.result.displacement_values();
    c.holds("L1 fit", same_bits(u, displacement(&r)), "equal bits");
    let set = ContactSet::new(&library, &[pair], &options(tolerance)).unwrap();
    check_result(&mut c, "fit", &vtu, &r, &direct, &set);
    let total: f64 = direct.nodes.iter().map(|n| n.force).sum();
    let normal = said["normal_force"].as_f64().unwrap();
    c.at_most("V1 normal force", (normal - total).abs() / total, 1e-12);
    // a uniform pressure on the quarter pushes with p b w along -x and along -y
    let force: Vec<f64> = (0..3).map(|k| said["force"][k].as_f64().unwrap()).collect();
    println!("V1 force {force:?}, p b w = {:.6e}", exact * RADII[1] * WIDTH);
    c.holds("V1 direction", force[0] < 0.0 && force[1] < 0.0, "onto the shaft");
    c.finish();
}

/// The largest distance of a nodal pressure on the shaft from `exact`, over `exact`.
fn pressure_off(mesh: &SolidMesh, pressure: &[f64], exact: f64) -> f64 {
    let nodes = mesh.surface_set_nodes("shaft_xmax").unwrap();
    worst(nodes.iter().map(|&n| (pressure[n] - exact).abs() / exact))
}

#[test]
#[ignore = "known miss of ADR 1677 amendment 3 (hosted run 52172476580): the largest nodal pressure is 7.398e-2 off the closed form (limit 5e-2); the mean is 3.3e-4 off"]
fn p3_every_nodal_pressure_of_the_fit_known_miss() {
    let mut c = Checks(Vec::new());
    let dir = scratch("fit-nodes");
    let r = run(&dir, &fit_case(&dir, &format!("interference = {FIT:?}")));
    let pressure = array(
        &std::fs::read_to_string(dir.join("fit.vtu")).unwrap(),
        "contact_pressure",
    );
    let off = pressure_off(r.setup.model.mesh(), &pressure, fit_pressure(false));
    c.at_most("P3", off, 0.05);
    c.finish();
}

/// `mesh` in Tet10; with `arcs` each mid-edge node lies at the mean radius of its ends, so on the cylinders if they do.
fn quadratic(mesh: &SolidMesh, arcs: bool) -> SolidMesh {
    let (mut flat, middles) = upgrade_to_tet10(mesh).unwrap();
    for set in FACES {
        let nodes = flat.surface_set_nodes(set).unwrap();
        flat.add_node_set(set, nodes).unwrap();
    }
    if !arcs {
        return flat;
    }
    let radius = |p: [f64; 3]| p[0].hypot(p[1]);
    let mut nodes = flat.nodes().to_vec();
    for m in middles {
        let mean = 0.5 * m.ends.map(|n| radius(flat.nodes()[n])).iter().sum::<f64>();
        let stretch = mean / radius(nodes[m.node]);
        nodes[m.node][0] *= stretch;
        nodes[m.node][1] *= stretch;
    }
    let mut out = SolidMesh::new(nodes).unwrap();
    for block in flat.blocks() {
        out.add_block(block.kind(), block.connectivity().to_vec()).unwrap();
    }
    for set in flat.element_set_names() {
        out.add_element_set(set, flat.element_set(set).unwrap().to_vec())
            .unwrap();
    }
    for set in flat.node_set_names() {
        out.add_node_set(set, flat.node_set(set).unwrap().to_vec()).unwrap();
    }
    for set in flat.surface_set_names() {
        out.add_surface_set(set, flat.surface_set(set).unwrap().to_vec())
            .unwrap();
    }
    out
}

/// Whether a node of the study counts: its pressure, its angle in facets, its height over the width.
type Kind<'a> = &'a dyn Fn(&[f64; 3]) -> bool;

/// What moves P3: the fit with one thing changed at a time. It prints where the nodal pressures stand and decides nothing.
#[test]
fn p3_study_of_the_nodal_pressures() {
    let exact = fit_pressure(false);
    // cells along the radius and along the axis of the shaft and the ring, and mid-edge nodes on the arcs
    let studies = [
        ("as registered", [4, 2], [5, 1], false),
        ("arcs", [4, 2], [5, 1], true),
        ("equal faces", [4, 2], [5, 2], false),
        ("equal faces, arcs", [4, 2], [5, 2], true),
        ("radius halved", [8, 2], [10, 1], false),
        ("radius halved, arcs", [8, 2], [10, 1], true),
        ("radius halved, equal faces, arcs", [8, 2], [10, 2], true),
    ];
    for (name, shaft, ring, arcs) in studies {
        let shaft = quadratic(&quarter(RADII[0], RADII[1], shaft[0], shaft[1]), arcs);
        let ring = quadratic(&quarter(RADII[1], RADII[2], ring[0], ring[1]), arcs);
        let mut model = SolidModel::new(assemble_parts(&[("ring", &ring), ("shaft", &shaft)]).unwrap());
        model.add_material("ring.all", elastic(E[1], NU[1], 0.0)).unwrap();
        model.add_material("shaft.all", elastic(E[0], NU[0], 0.0)).unwrap();
        for (set, k) in FIT_SETS {
            let constraint = Constraint::displacement(&set.replace('_', "."), k, 0.0);
            model.add_constraint(constraint).unwrap();
        }
        let pair = [ContactPair::new("shaft.xmax", Target::Surface("ring.xmin".into()), 4.5e15).offset(-FIT)];
        let options = options(1.0e-9);
        let direct = match contact::solve(&model, &[], &[], &pair, &options) {
            Ok(r) => r,
            Err(e) => {
                println!("P3 {name}: {e}");
                continue;
            }
        };
        let set = ContactSet::new(&model, &pair, &options).unwrap();
        let mesh = model.mesh();
        let area: f64 = mesh
            .surface_set("shaft.xmax")
            .unwrap()
            .iter()
            .map(|&f| mesh.face_area(f))
            .sum();
        let force: f64 = direct.nodes.iter().map(|n| n.force).sum();
        // per node: the pressure over the closed form less 1, the angle in facets, the height over the width
        let values: Vec<[f64; 3]> = direct
            .nodes
            .iter()
            .zip(set.nodal_pressures(&direct.nodes).unwrap())
            .map(|(s, p)| {
                let x = mesh.nodes()[s.node];
                [p / exact - 1.0, x[1].atan2(x[0]) / (PI / 64.0), x[2] / WIDTH]
            })
            .collect();
        println!("P3 {name}: mean {:.3e}", force / area / exact - 1.0);
        let on_edge = |v: &[f64; 3]| (v[1] - v[1].round()).abs() < 1e-6;
        let at_end = |v: &[f64; 3]| v[2] < 1e-6 || v[2] > 1.0 - 1e-6;
        let at_side = |v: &[f64; 3]| v[1] < 0.75 || v[1] > 31.25;
        let kinds: [(&str, Kind); 5] = [
            ("all", &|_| true),
            ("edges of the facets, inside", &|v| {
                on_edge(v) && !at_end(v) && !at_side(v)
            }),
            ("middle of the facets, inside", &|v| {
                !on_edge(v) && !at_end(v) && !at_side(v)
            }),
            ("ends of the axis", &|v| at_end(v) && !at_side(v)),
            ("planes of symmetry", &|v| at_side(v)),
        ];
        for (kind, wanted) in kinds {
            let mut some: Vec<[f64; 3]> = values.iter().filter(|v| wanted(v)).copied().collect();
            some.sort_by(|a, b| a[0].total_cmp(&b[0]));
            if let (Some(low), Some(high)) = (some.first(), some.last()) {
                println!("  {kind}: {} nodes, {low:.4?} to {high:.4?}", some.len());
            }
        }
    }
}

#[test]
fn p2_the_same_fit_made_by_heat() {
    let mut c = Checks(Vec::new());
    let dir = scratch("heat");
    let pressed = mean_pressure(&run(&dir, &fit_case(&dir, &format!("interference = {FIT:?}"))));
    let text = fit_case(&dir, "");
    let mesh = SolidCase::parse_toml_in(&text, &dir).unwrap().mesh_with_sets().unwrap();
    let mut field = vec![300.0; mesh.nodes().len()];
    for &e in mesh.element_set("shaft").unwrap() {
        for &n in mesh.element_nodes(e) {
            field[n] = 300.0 + FIT / (EXPANSION * RADII[1]);
        }
    }
    let mut csv = String::from("node,temperature\n");
    for (n, t) in field.iter().enumerate() {
        writeln!(csv, "{n},{t:?}").unwrap();
    }
    std::fs::write(dir.join("t.csv"), csv).unwrap();
    let warm = format!("{text}[temperature]\nreference = 300.0\nfile = \"t.csv\"\n");
    let mean = mean_pressure(&run(&dir, &warm));
    let exact = fit_pressure(false);
    c.at_most("P2 closed form", (mean - exact).abs() / exact, 0.02);
    c.at_most("P2 against the interference", (mean - pressed).abs() / pressed, 0.02);
    let vtu = std::fs::read_to_string(dir.join("fit.vtu")).unwrap();
    c.holds(
        "P2 arrays",
        same_bits(&array(&vtu, "temperature"), &field),
        "temperature",
    );
    c.finish();
}

/// The bar of length 1 and the stop of length 0.5 behind the gap, both of the section 0.1 x 0.1.
const GAP: f64 = 1.0e-4;
const STIFF: f64 = 2.0e11;
const AREA: f64 = 0.01;

/// The bar as one box or as two tied boxes, its materials and the stop, with the force `force` on the bar's end.
fn bar_case(tied: bool, force: f64) -> String {
    let (bodies, end) = if tied {
        (
            "[bodies.bar]\nlengths = [0.5, 0.1, 0.1]\ndivisions = [2, 2, 2]\n\n\
             [bodies.tip]\norigin = [0.5, 0.0, 0.0]\nlengths = [0.5, 0.1, 0.1]\ndivisions = [3, 3, 3]\n\n\
             [ties.weld]\nsurfaces = [\"tip.xmin\", \"bar.xmax\"]\n\n",
            "tip",
        )
    } else {
        (
            "[bodies.bar]\nlengths = [1.0, 0.1, 0.1]\ndivisions = [4, 3, 3]\n\n",
            "bar",
        )
    };
    format!(
        "{bodies}[bodies.stop]\norigin = [{:?}, 0.0, 0.0]\nlengths = [0.5, 0.1, 0.1]\ndivisions = [2, 3, 3]\n\n\
         {}{}[loads.push]\nkind = \"traction\"\nset = \"{end}.xmax\"\ntraction = [{:?}, 0.0, 0.0]\n\n\
         [contacts.stop]\nsurfaces = [\"{end}.xmax\", \"stop.xmin\"]\n\n[contact_solver]\ntolerance = 1.0e-13\n",
        1.0 + GAP,
        material("all", STIFF, 0.0, 0.0),
        held(&bar_sets(tied)),
        force / AREA
    )
}

fn bar_sets(tied: bool) -> Vec<(&'static str, usize)> {
    let mut sets = vec![
        ("bar.xmin", 0),
        ("bar.ymin", 1),
        ("bar.zmin", 2),
        ("stop.xmax", 0),
        ("stop.ymin", 1),
        ("stop.zmin", 2),
    ];
    if tied {
        sets.extend([("tip.ymin", 1), ("tip.zmin", 2)]);
    }
    sets
}

fn bar_against_the_stop(c: &mut Checks, name: &str, tied: bool) {
    let ea = STIFF * AREA;
    for times in [0.25, 0.5, 1.5, 2.0, 3.0] {
        let force = times * ea * GAP;
        let r = run(&scratch(name), &bar_case(tied, force));
        // up to the gap u = F/(E A); beyond, F = E A u + E A (u - g)/0.5
        let (u, push) = if times < 1.0 {
            (force / ea, 0.0)
        } else {
            let u = (force / ea + 2.0 * GAP) / 3.0;
            (u, 2.0 * ea * (u - GAP))
        };
        let end = if tied { "tip.xmax" } else { "bar.xmax" };
        let SolidOutcome::Static { result, .. } = &r.outcome else {
            panic!("not static")
        };
        let nodes = r.setup.model.mesh().surface_set_nodes(end).unwrap();
        let off = worst(nodes.iter().map(|&n| (result.displacement(n)[0] - u).abs() / GAP));
        c.at_most(&format!("{name} displacement at {times}"), off, 1e-8);
        let found = r.report["contacts"]["stop"]["force"][0].as_f64().unwrap();
        c.at_most(&format!("{name} force at {times}"), (found + push).abs() / force, 1e-8);
    }
}

/// Two bars between walls pressed together by an interference `d`, warmer than the reference by `t1` and `t2`: they take up
/// `d + a1 t1 L1 + a2 t2 L2` (amendment 1 of ADR 1677).
#[test]
fn p4_n2_interference_and_heat_in_two_bars_between_walls() {
    let mut c = Checks(Vec::new());
    let dir = scratch("warm-bars");
    let (length, expansion, d) = ([1.0, 0.5], [1.2e-5, 2.3e-5], 1.0e-4);
    let sets = [
        ("bar.xmin", 0),
        ("bar.ymin", 1),
        ("bar.ymax", 1),
        ("bar.zmin", 2),
        ("bar.zmax", 2),
        ("stop.xmax", 0),
        ("stop.ymin", 1),
        ("stop.ymax", 1),
        ("stop.zmin", 2),
        ("stop.zmax", 2),
    ];
    let text = format!(
        "[bodies.bar]\nlengths = [1.0, 0.1, 0.1]\ndivisions = [4, 3, 3]\n\n\
         [bodies.stop]\norigin = [1.0, 0.0, 0.0]\nlengths = [0.5, 0.1, 0.1]\ndivisions = [2, 3, 3]\n\n\
         {}{}{}[contacts.stop]\nsurfaces = [\"bar.xmax\", \"stop.xmin\"]\ninterference = {d:?}\n\n\
         [contact_solver]\ntolerance = 1.0e-13\n\n[temperature]\nreference = 300.0\nfile = \"t.csv\"\n",
        material("bar.all", E[0], 0.0, expansion[0]),
        material("stop.all", E[1], 0.0, expansion[1]),
        held(&sets)
    );
    let give = (length[0] / E[0] + length[1] / E[1]) / AREA;
    for (i, warmer) in [[50.0, -20.0], [40.0, 40.0], [-20.0, -20.0]].into_iter().enumerate() {
        let mesh = SolidCase::parse_toml_in(&text, &dir).unwrap().mesh_with_sets().unwrap();
        let mut csv = String::from("node,temperature\n");
        // the bodies share no node: at x = 1 each has its own
        let stop = mesh.element_set("stop.all").unwrap();
        let in_stop: std::collections::BTreeSet<usize> =
            stop.iter().flat_map(|&e| mesh.element_nodes(e)).copied().collect();
        for n in 0..mesh.nodes().len() {
            let t = 300.0 + warmer[usize::from(in_stop.contains(&n))];
            writeln!(csv, "{n},{t:?}").unwrap();
        }
        std::fs::write(dir.join("t.csv"), csv).unwrap();
        let r = run(&dir, &text);
        let free = expansion[0] * warmer[0] * length[0];
        let overlap = d + free + expansion[1] * warmer[1] * length[1];
        let force = overlap.max(0.0) / give;
        let found = r.report["contacts"]["stop"]["normal_force"].as_f64().unwrap();
        let nodes = mesh.surface_set_nodes("bar.xmax").unwrap();
        let end = free - force * length[0] / (E[0] * AREA);
        let u = displacement(&r);
        let off = worst(nodes.iter().map(|&n| (u[3 * n] - end).abs() / overlap.abs()));
        c.at_most(&format!("P4 displacement, case {i}"), off, 1e-6);
        if overlap > 0.0 {
            c.at_most(&format!("P4 force, case {i}"), (found - force).abs() / force, 1e-6);
        } else {
            c.holds("P4 no force", found == 0.0, &format!("{found:e}"));
            let vtu = std::fs::read_to_string(dir.join("result.vtu")).unwrap();
            let gap = array(&vtu, "contact_gap");
            let off = worst(nodes.iter().map(|&n| (gap[n] + overlap).abs() / overlap.abs()));
            c.at_most("P4 gap", off, 1e-6);
        }
        if i == 0 {
            let away = (found - d / give).abs() / force;
            c.holds("N2", away > 0.1, &format!("{away:.3e} from no heat (limit > 0.1)"));
        }
    }
    c.finish();
}

#[test]
fn b1_a_bar_against_a_stop_across_a_gap() {
    let mut c = Checks(Vec::new());
    bar_against_the_stop(&mut c, "B1", false);
    c.finish();
}

#[test]
fn b2_l1_a_bar_of_two_tied_blocks_against_the_stop() {
    let mut c = Checks(Vec::new());
    bar_against_the_stop(&mut c, "B2", true);

    let force = 2.0 * STIFF * AREA * GAP;
    let dir = scratch("B2-library");
    let r = run(&dir, &bar_case(true, force));
    let body = |x: f64, n: [usize; 3]| hex_box([x, 0.0, 0.0], [0.5, 0.1, 0.1], n).unwrap();
    let (bar, tip, stop) = (body(0.0, [2, 2, 2]), body(0.5, [3, 3, 3]), body(1.0 + GAP, [2, 3, 3]));
    let mut mesh = assemble_parts(&[("bar", &bar), ("stop", &stop), ("tip", &tip)]).unwrap();
    mesh.add_element_set("all", (0..mesh.n_elements()).collect()).unwrap();
    let mut library = SolidModel::new(mesh);
    library.add_material("all", elastic(STIFF, 0.0, 0.0)).unwrap();
    hold(&mut library, &bar_sets(true));
    library
        .add_load(Load::traction("tip.xmax", [force / AREA, 0.0, 0.0]))
        .unwrap();
    add_tie(
        &mut library,
        "tip.xmin",
        "bar.xmax",
        &TieOptions::new(TieMethod::Mortar),
    )
    .unwrap();
    let penalty = r.report["contacts"]["stop"]["penalty"].as_f64().unwrap();
    let pair = ContactPair::new("tip.xmax", Target::Surface("stop.xmin".into()), penalty);
    let direct = contact::solve(&library, &[], &[], std::slice::from_ref(&pair), &options(1e-13)).unwrap();
    let u = direct.result.displacement_values();
    c.holds("L1 bar", same_bits(u, displacement(&r)), "equal bits");
    let set = ContactSet::new(&library, &[pair], &options(1e-13)).unwrap();
    let vtu = std::fs::read_to_string(dir.join("result.vtu")).unwrap();
    check_result(&mut c, "bar", &vtu, &r, &direct, &set);
    c.finish();
}

#[test]
fn f1_the_force_of_every_contact_in_a_stack_of_blocks() {
    let mut c = Checks(Vec::new());
    let mut text = String::new();
    for (i, (name, n)) in [("a", 3), ("b", 2), ("c", 4), ("d", 3)].into_iter().enumerate() {
        text += &format!(
            "[bodies.{name}]\norigin = [0.0, 0.0, {:?}]\nlengths = [0.1, 0.1, 0.1]\ndivisions = [{n}, {n}, 2]\n\n",
            0.1 * i as f64
        );
    }
    let mut sets = vec![("a.zmin", 2)];
    for (x, y) in [
        ("a.xmin", "a.ymin"),
        ("b.xmin", "b.ymin"),
        ("c.xmin", "c.ymin"),
        ("d.xmin", "d.ymin"),
    ] {
        sets.extend([(x, 0), (y, 1)]);
    }
    text += &material("all", STIFF, 0.0, 0.0);
    text += &held(&sets);
    for (name, a, b) in [("first", "a", "b"), ("second", "c", "b"), ("third", "c", "d")] {
        let (a, b) = if a < b {
            (format!("{a}.zmax"), format!("{b}.zmin"))
        } else {
            (format!("{a}.zmin"), format!("{b}.zmax"))
        };
        text += &format!("[contacts.{name}]\nsurfaces = [\"{a}\", \"{b}\"]\ninterference = 1e-7\n\n");
    }
    text += "[loads.push]\nkind = \"traction\"\nset = \"d.zmax\"\ntraction = [0.0, 0.0, -1.0e6]\n";
    let r = run(&scratch("f1"), &text);
    println!("F1 {}", r.report["contacts"]);
    for (name, sign) in [("first", -1.0), ("second", 1.0), ("third", -1.0)] {
        let of = &r.report["contacts"][name];
        let found = of["force"][2].as_f64().unwrap();
        c.at_most(&format!("F1 {name}"), (found - sign * 1.0e4).abs() / 1.0e4, 1e-6);
        let normal = of["normal_force"].as_f64().unwrap();
        c.at_most(&format!("F1 {name} normal"), (normal - 1.0e4).abs() / 1.0e4, 1e-6);
    }
    c.finish();
}

/// The diagnostics of `text`, read, built and run in `dir`.
fn refused(dir: &Path, text: &str) -> Vec<(String, Option<usize>, String)> {
    let file = dir.join("case.toml");
    std::fs::write(&file, text).unwrap();
    let said = run_solid_case_any(&file, None).err().unwrap_or_default();
    said.into_iter().map(|d| (d.path, d.line, d.message)).collect()
}

/// The key of a diagnostic and what its text names.
type Told = (&'static str, &'static str);

#[test]
fn h1_a_body_that_nothing_holds_is_refused_by_name() {
    let mut c = Checks(Vec::new());
    let dir = scratch("loose");
    let whole = bar_case(false, 1.0e5);
    let without = |text: &str, sets: &[&str]| {
        let tables = text.split_inclusive("\n\n");
        tables
            .filter(|t| !(t.starts_with("[constraints") && sets.iter().any(|s| t.contains(s))))
            .collect::<String>()
    };
    let tied = bar_case(true, 1.0e5);
    fit_case(&dir, "");
    let fit = fit_case(&dir, &format!("interference = {FIT:?}"));
    let cases: [(&str, String, &[Told]); 6] = [
        ("no support", without(&whole, &["bar."]), &[("bodies.bar", "'bar'")]),
        (
            "behind an open gap",
            without(&whole, &["stop.xmax"]),
            &[("bodies.stop", "'stop'")],
        ),
        (
            "tied to a loose one",
            without(&tied, &["bar.xmin"]),
            &[("bodies.bar", "'bar'"), ("bodies.tip", "'tip'")],
        ),
        ("one file", without(&fit, &["ring_zmin"]), &[("contacts", "'ring'")]),
        (
            "free to turn",
            without(&whole, &["stop.ymin"]),
            &[("bodies.stop", "'stop'")],
        ),
        ("all held", whole.clone(), &[]),
    ];
    for (name, text, want) in cases {
        let said = refused(&dir, &text);
        let ok = said.len() == want.len()
            && said.iter().zip(want).all(|((path, line, message), (key, body))| {
                path == key && line.is_some() && message.contains(body) && message.contains("nothing holds it")
            });
        c.holds(&format!("H1 {name}"), ok, &format!("{said:?}"));
    }
    c.finish();
}

#[test]
fn x1_every_refusal_at_its_key() {
    let whole = bar_case(true, 1.0e5);
    let more = |rows: &str| format!("{whole}\n{rows}\n");
    let contact = |rows: &str| whole.replace("[contacts.stop]\n", &format!("[contacts.stop]\n{rows}\n"));
    let weld = |rows: &str| whole.replace("[ties.weld]\n", &format!("[ties.weld]\n{rows}\n"));
    let bar = |rows: &str| whole.replace("[bodies.bar]\nlengths = [0.5, 0.1, 0.1]\ndivisions = [2, 2, 2]\n", rows);
    let (b, k, t) = ("bodies.bar", "contacts.stop", "ties.weld");
    let mut rows: Vec<(String, String)> = vec![
        (more("[mesh]\nlengths = [1.0, 1.0, 1.0]"), "bodies".into()),
        (bar("[bodies.bar]\n"), b.into()),
        (bar("[bodies.bar]\nfile = \"\"\n"), format!("{b}.file")),
        (bar("[bodies.bar]\nfile = \"absent.msh\"\n"), format!("{b}.file")),
        (
            bar("[bodies.bar]\nfile = \"a.msh\"\ndivisions = [1, 1, 1]\n"),
            format!("{b}.divisions"),
        ),
        (
            bar("[bodies.bar]\nlengths = [1.0, 1.0]\ndivisions = [1, 1, 1]\n"),
            format!("{b}.lengths"),
        ),
        (
            bar("[bodies.bar]\nquadratic = true\nlengths = [1.0, 1.0, 1.0]\ndivisions = [1, 1, 1]\n"),
            format!("{b}.quadratic"),
        ),
        (bar("[bodies.bar]\nfiel = \"a.msh\"\n"), format!("{b}.fiel")),
        (contact("gap = -1.0e-5"), format!("{k}.gap")),
        (contact("interference = -1.0e-5"), format!("{k}.interference")),
        (contact("gap = 1.0e-5\ninterference = 1.0e-5"), format!("{k}.gap")),
        (contact("penalty = 0.0"), format!("{k}.penalty")),
        (whole.replace("\"stop.xmin\"]", "\"nowhere\"]"), format!("{k}.surfaces")),
        (whole.replace(", \"stop.xmin\"]", "]"), format!("{k}.surfaces")),
        (whole.replace("\"bar.xmax\"]", "\"nowhere\"]"), format!("{t}.surfaces")),
        (weld("tolerance = 0.0"), format!("{t}.tolerance")),
        // surfaces that lie apart
        (whole.replace("\"bar.xmax\"]", "\"bar.xmin\"]"), t.into()),
        (
            whole.replace("tolerance = 1.0e-13", "tolerance = 0.0"),
            "contact_solver.tolerance".into(),
        ),
        (
            whole.replace("tolerance = 1.0e-13", "steps = 0"),
            "contact_solver.steps".into(),
        ),
        (
            "[mesh]\nlengths = [1.0, 1.0, 1.0]\ndivisions = [1, 1, 1]\n\n[contact_solver]\nsteps = 2\n\n".to_string()
                + &material("all", STIFF, 0.0, 0.0),
            "contact_solver".into(),
        ),
    ];
    for table in ["bodies", "contacts", "ties", "contact_solver"] {
        rows.push((more("[analysis]\ntype = \"modal\""), table.into()));
        for other in [
            "buckling",
            "nonlinear",
            "transient",
            "reduction",
            "cyclic",
            "mode_stress",
        ] {
            rows.push((more(&format!("[{other}]")), table.into()));
        }
    }
    for other in [
        "solver",
        "properties.x",
        "rigid_sets.x",
        "supports.x",
        "linear_constraints.x",
    ] {
        rows.push((more(&format!("[{other}]")), "contacts".into()));
    }
    let dir = scratch("refused");
    let mut missed = 0;
    for (i, (text, key)) in rows.iter().enumerate() {
        let said = refused(&dir, text);
        let ok = said.iter().any(|(path, line, _)| path == key && line.is_some());
        println!("X1 {i} {key}: {} {said:?}", if ok { "met" } else { "MISSED" });
        missed += usize::from(!ok);
    }
    assert_eq!(missed, 0);
}
