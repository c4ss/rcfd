//! F-1737 (ADR 1793): a tie that takes an interference, against closed forms. A: two blocks; B: two thick rings, both
//! methods, matching and non-matching, straight and curved cells; C: what is said of a joint that would open; D: a surface
//! in two ties, and a tie beside a contact; E: without the key nothing changes, and the refusals. Every value is printed.

mod ring_fit;

use rcfd_api::solid_case::{bodies_schema, run_solid_case_any, CaseRun, SolidRun};
use rcfd_core::settings::SettingsTree;
use rcfd_fem::builders::hex_box;
use rcfd_fem::solve::{solve_static, StaticOptions, StaticSolver};
use rcfd_fem::tie::{add_tie, assemble_parts, tie_pressure, TieMethod, TieOptions, TiePressure};
use rcfd_fem::{Constraint, ElementKind, Material, SolidModel, SolidResult};
use rcfd_post::solid_output::solid_fields;
use ring_fit::{Cells, Side, FIT, HEIGHT};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use ElementKind::{Hex20, Tet10, Tet4};
use TieMethod::{Mortar, NodeToSurface};

struct Checks(Vec<String>);

impl Checks {
    fn holds(&mut self, name: &str, ok: bool, detail: &str) {
        println!("{name}: {detail} {}", if ok { "met" } else { "MISSED" });
        if !ok {
            self.0.push(format!("{name}: {detail}"));
        }
    }
    fn at_most(&mut self, name: &str, value: f64, limit: f64) {
        self.holds(name, value <= limit, &format!("{value:.3e} (limit <= {limit:.0e})"));
    }
    fn finish(self) {
        assert!(self.0.is_empty(), "missed: {:#?}", self.0);
    }
}

fn scratch(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1737").join(name);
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

/// What is wrong with a case that does not run: key and text.
fn refused(dir: &Path, text: &str) -> Vec<(String, String)> {
    let file = dir.join("case.toml");
    std::fs::write(&file, text).unwrap();
    let said = run_solid_case_any(&file, None).err().unwrap_or_default();
    said.into_iter().map(|d| (d.path, d.message)).collect()
}

fn number(v: &Value, key: &str) -> f64 {
    v[key].as_f64().unwrap_or(f64::NAN)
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

/// The largest of the values; infinite if one is not a number.
fn worst(values: impl IntoIterator<Item = f64>) -> f64 {
    values
        .into_iter()
        .fold(0.0, |m, v| if v.is_nan() { f64::INFINITY } else { v.max(m) })
}

fn mean(values: impl IntoIterator<Item = f64>) -> f64 {
    let v: Vec<f64> = values.into_iter().collect();
    v.iter().sum::<f64>() / v.len() as f64
}

/// Stiffness of a block whose sides are held: `E (1 - nu)/((1 + nu)(1 - 2 nu))`.
fn held_modulus(e: f64, nu: f64) -> f64 {
    e * (1.0 - nu) / ((1.0 + nu) * (1.0 - 2.0 * nu))
}

const E: [f64; 3] = [2.0e11, 7.0e10, 1.1e11];
const NU: [f64; 3] = [0.3, 0.33, 0.25];
const HIGH: [f64; 3] = [0.03, 0.02, 0.04];
const OVERLAP: f64 = 1.0e-5;

/// Blocks on each other along z with the cells `cells`, sides held, and the ends `ends` held along z, as a case file.
fn stack(cells: &[[usize; 3]], ends: &[&str], tail: &str) -> String {
    let mut s = String::from("[output]\nvtu = \"case.vtu\"\n\n");
    let mut z = 0.0;
    for (i, n) in cells.iter().enumerate() {
        let name = ["a", "b", "c"][i];
        s += &format!(
            "[bodies.{name}]\norigin = [0.0, 0.0, {z:?}]\nlengths = [0.04, 0.04, {:?}]\ndivisions = {n:?}\n\n\
             [materials.{name}]\nelement_set = \"{name}.all\"\nyoungs_modulus = {:?}\npoisson_ratio = {:?}\n\n",
            HIGH[i], E[i], NU[i]
        );
        for (set, c) in [("xmin", "x"), ("xmax", "x"), ("ymin", "y"), ("ymax", "y")] {
            s += &format!("[constraints.{name}_{set}]\nset = \"{name}.{set}\"\ncomponents = [\"{c}\"]\n\n");
        }
        z += HIGH[i];
    }
    for (i, set) in ends.iter().enumerate() {
        s += &format!("[constraints.end{i}]\nset = \"{set}\"\ncomponents = [\"z\"]\n\n");
    }
    s + tail
}

fn joint(method: &str, rows: &str) -> String {
    format!("[ties.joint]\nsurfaces = [\"a.zmax\", \"b.zmin\"]\nmethod = \"{method}\"\n{rows}\n")
}

#[test]
fn a_two_blocks() {
    let mut c = Checks(Vec::new());
    let soft = |i: usize| HIGH[i] / held_modulus(E[i], NU[i]);
    let exact = OVERLAP / (soft(0) + soft(1));
    println!("closed form {exact:.6e} Pa");
    for (method, cells, limits) in [
        ("mortar", [[4, 4, 2], [4, 4, 2]], Some(1e-8)),
        ("mortar", [[5, 4, 2], [3, 3, 2]], Some(1e-8)),
        ("node_to_surface", [[4, 4, 2], [4, 4, 2]], Some(1e-8)),
        ("node_to_surface", [[5, 4, 2], [3, 3, 2]], None),
    ] {
        let name = format!("A {method} {} {}", cells[0][0], cells[1][0]);
        let dir = scratch(&name.replace(' ', "_"));
        let text = stack(
            &cells,
            &["a.zmin", "b.zmax"],
            &joint(method, &format!("interference = {OVERLAP:?}")),
        );
        let r = run(&dir, &text);
        let said = &r.report["ties"]["joint"];
        println!("{name}: {said}");
        let mesh = r.setup.model.mesh();
        let values = array(&std::fs::read_to_string(dir.join("case.vtu")).unwrap(), "tie_pressure");
        let at = |set: &str| mesh.surface_set_nodes(set).unwrap();
        let nodes = worst(at("a.zmax").iter().map(|&n| (values[n] / exact - 1.0).abs()));
        let average = (number(said, "mean_pressure") / exact - 1.0).abs();
        match limits {
            Some(limit) => {
                c.at_most(&format!("{name} pressure at the nodes"), nodes, limit);
                c.at_most(&format!("{name} mean pressure"), average, limit);
                let u = array(&std::fs::read_to_string(dir.join("case.vtu")).unwrap(), "displacement");
                let up = |set: &str| mean(at(set).iter().map(|&n| u[3 * n + 2]));
                let jump = up("b.zmin") - up("a.zmax");
                c.at_most(&format!("{name} jump"), (jump / OVERLAP - 1.0).abs(), limit);
            }
            None => {
                println!("{name} pressure at the nodes {nodes:.3e} (no limit)");
                c.at_most(&format!("{name} mean pressure"), average, 2e-2);
            }
        }
        c.holds(
            &format!("{name} no warning"),
            r.report.get("warnings").is_none(),
            &format!("{:?}", r.report.get("warnings")),
        );
    }
    c.finish();
}

/// A solved fit of two rings.
struct Pressed {
    model: SolidModel,
    result: SolidResult,
    tie: TiePressure,
    exact: f64,
    rise: f64,
}

/// The rings joined by a tie; the finer inner ring is first. Two meshes of one cylinder lie apart, so the tolerance is wide.
fn pressed(method: TieMethod, inner: &Cells, outer: &Cells, rise: f64) -> Pressed {
    let z = [0.0, HEIGHT];
    let rings = [(Side::Inner, inner), (Side::Outer, outer)].map(|(side, cells)| ring_fit::ring(&FIT, side, z, cells));
    let mut model = ring_fit::model(&FIT, &rings[0], &rings[1], rise);
    let options = TieOptions::new(method).tolerance(5e-4).interference(FIT.interference);
    let made = add_tie(&mut model, "inner.fit", "outer.fit", &options).unwrap();
    let result = solve_static(&model, &StaticOptions::with_solver(StaticSolver::SupernodalDirect)).unwrap();
    let tie = tie_pressure(&model, &result, "inner.fit", &made.normals).unwrap();
    Pressed {
        model,
        result,
        tie,
        exact: FIT.pressure(rise),
        rise,
    }
}

impl Pressed {
    /// How far the mean pressure is off.
    fn mean_off(&self) -> f64 {
        (self.tie.force / self.tie.area / self.exact - 1.0).abs()
    }
    /// The largest distance of the pressure at a node away from the outlines.
    fn nodes_off(&self) -> f64 {
        let inside = ring_fit::inner_nodes(self.model.mesh(), "inner");
        let of = self.tie.nodes.iter().filter(|(n, _)| inside.contains(n));
        worst(of.map(|(_, p)| (p / self.exact - 1.0).abs()))
    }
    /// How far the mean hoop stress at the fit is off, in the inner and in the outer ring.
    fn hoop_off(&self) -> [f64; 2] {
        let stress = solid_fields(&self.model, &self.result).unwrap().stress;
        let mesh = self.model.mesh();
        [("inner", Side::Inner), ("outer", Side::Outer)].map(|(ring, side)| {
            let hoop = |&n: &usize| ring_fit::turned(&mesh.nodes()[n], &stress[6 * n..6 * n + 6])[1];
            let got = mean(ring_fit::inner_nodes(mesh, ring).iter().map(hoop));
            let want = FIT.stress(side, FIT.radii[1], self.rise)[1];
            (got / want - 1.0).abs()
        })
    }
    /// How far the mean radial jump is off the interference.
    fn jump_off(&self) -> f64 {
        let mesh = self.model.mesh();
        let out = |ring: &str| {
            let nodes = mesh.node_set(&format!("{ring}.fit")).unwrap();
            mean(
                nodes
                    .iter()
                    .map(|&n| ring_fit::radial(&mesh.nodes()[n], self.result.displacement(n))),
            )
        };
        ((out("outer") - out("inner")) / FIT.interference - 1.0).abs()
    }
    fn told(&self, name: &str) {
        let [a, b] = self.hoop_off();
        println!(
            "{name}: closed form {:.6e} Pa, off: mean {:.3e}, nodes {:.3e}, hoop {a:.3e} and {b:.3e}, jump {:.3e}; tension {:e}",
            self.exact,
            self.mean_off(),
            self.nodes_off(),
            self.jump_off(),
            self.tie.tension_share
        );
    }
}

/// The cells of the inner and of the outer ring.
fn cells(kind: ElementKind, matching: bool, curved: bool) -> [Cells; 2] {
    let outer = if matching { [4, 24, 3] } else { [4, 16, 2] };
    [Cells::new([3, 24, 3], kind), Cells::new(outer, kind)].map(|c| c.curved(curved))
}

#[test]
fn b_two_rings_by_mortar() {
    let mut c = Checks(Vec::new());
    for (kind, matching, curved) in [
        (Tet10, true, false),
        (Tet10, false, false),
        (Tet10, true, true),
        (Tet10, false, true),
        (Hex20, false, true),
    ] {
        let [inner, outer] = cells(kind, matching, curved);
        let p = pressed(Mortar, &inner, &outer, 0.0);
        let name = format!("B mortar {kind:?} matching {matching} curved {curved}");
        p.told(&name);
        c.at_most(&format!("{name} mean pressure"), p.mean_off(), 1e-2);
        if curved {
            c.at_most(&format!("{name} pressure at the nodes"), p.nodes_off(), 3e-2);
        }
        c.at_most(&format!("{name} hoop stress"), worst(p.hoop_off()), 1e-2);
        c.at_most(&format!("{name} jump"), p.jump_off(), 2e-3);
        c.holds(&format!("{name} tension"), p.tie.tension_share == 0.0, "none");
    }
    c.finish();
}

#[test]
#[ignore = "known miss of ADR 1793 amendment 1: on straight ten-node cells the pressure at single nodes is up to 1.42e-1 off the closed form (limit 1e-1); the mean is 4e-4 off"]
fn b3_the_pressure_at_the_nodes_of_straight_cells_known_miss() {
    let mut c = Checks(Vec::new());
    for matching in [true, false] {
        let [inner, outer] = cells(Tet10, matching, false);
        let p = pressed(Mortar, &inner, &outer, 0.0);
        c.at_most(&format!("B3 matching {matching}"), p.nodes_off(), 1e-1);
    }
    c.finish();
}

#[test]
fn b7_two_rings_node_to_surface() {
    let mut c = Checks(Vec::new());
    for (matching, curved) in [(true, false), (false, false), (true, true), (false, true)] {
        let [inner, outer] = cells(Tet10, matching, curved);
        let p = pressed(NodeToSurface, &inner, &outer, 0.0);
        let name = format!("B7 matching {matching} curved {curved}");
        p.told(&name);
        c.at_most(&format!("{name} mean pressure"), p.mean_off(), 2e-2);
        c.at_most(&format!("{name} hoop stress"), worst(p.hoop_off()), 5e-2);
    }
    c.finish();
}

#[test]
fn b8_b9_finer_cells_and_a_warm_fit() {
    let mut c = Checks(Vec::new());
    let off = [1, 2].map(|k| {
        let [inner, outer] = [[2, 12, 2], [2, 8, 1]].map(|n| Cells::new(n.map(|x| k * x), Tet10).curved(true));
        let p = pressed(Mortar, &inner, &outer, 0.0);
        p.told(&format!("B8 cells x {k}"));
        p.mean_off()
    });
    c.holds(
        "B8",
        off[1] < off[0] || off[1] < 1e-4,
        &format!("{:.3e} then {:.3e}", off[0], off[1]),
    );
    let [inner, outer] = cells(Tet10, false, true);
    let warm = pressed(Mortar, &inner, &outer, 60.0);
    warm.told("B9");
    c.at_most("B9 mean pressure", warm.mean_off(), 1e-2);
    c.finish();
}

#[test]
fn m_the_irregular_cells_of_the_rings() {
    let mut c = Checks(Vec::new());
    for matching in [true, false] {
        let [inner, outer] = cells(Tet10, matching, true).map(|c| c.irregular(true));
        let p = pressed(Mortar, &inner, &outer, 60.0);
        let name = format!("M irregular matching {matching}");
        p.told(&name);
        c.at_most(&format!("{name} mean pressure"), p.mean_off(), 1e-2);
        let mesh = p.model.mesh();
        for (ring, side, r) in [
            ("inner", Side::Inner, FIT.radii[0]),
            ("outer", Side::Outer, FIT.radii[2]),
        ] {
            let nodes = mesh.node_set(&format!("{ring}.free")).unwrap();
            let want = FIT.displacement(side, r, 60.0);
            let off = |&n: &usize| (ring_fit::radial(&mesh.nodes()[n], p.result.displacement(n)) / want - 1.0).abs();
            c.at_most(
                &format!("{name} free surface of the {ring} ring"),
                worst(nodes.iter().map(off)),
                1e-2,
            );
        }
    }
    c.finish();
}

/// The rings as a case file on `fit.msh`, which it writes into `dir`, `rise` warmer than when they were made, with `round`
/// cells round the outer quarter and 16 round the inner one.
fn ring_case(dir: &Path, rise: f64, round: usize) -> String {
    let z = [0.0, HEIGHT];
    let inner = ring_fit::ring(&FIT, Side::Inner, z, &Cells::new([2, 16, 2], Tet4));
    let outer = ring_fit::ring(&FIT, Side::Outer, z, &Cells::new([2, round, 2], Tet4));
    std::fs::write(dir.join("fit.msh"), ring_fit::msh(&ring_fit::both(&inner, &outer))).unwrap();
    let mut s = format!(
        "[mesh]\nsource = \"file\"\nfile = \"fit.msh\"\nquadratic = true\n\n[output]\nvtu = \"case.vtu\"\n\n\
         [ties.fit]\nsurfaces = [\"inner_fit\", \"outer_fit\"]\ntolerance = 5e-4\ninterference = {:?}\n\n",
        FIT.interference
    );
    for (ring, m) in [("inner", FIT.inner), ("outer", FIT.outer)] {
        s += &format!(
            "[materials.{ring}]\nelement_set = \"{ring}\"\nyoungs_modulus = {:?}\npoisson_ratio = {:?}\nexpansion = {:?}\n\n",
            m.youngs_modulus, m.poisson_ratio, m.expansion
        );
    }
    for (i, (set, k)) in ring_fit::held().into_iter().enumerate() {
        let (set, k) = (set.replace('.', "_"), ["x", "y", "z"][k]);
        s += &format!("[constraints.c{i}]\nset = \"{set}\"\ncomponents = [\"{k}\"]\n\n");
    }
    if rise != 0.0 {
        s += &format!("[temperature]\nreference = 293.15\nuniform = {:?}\n", 293.15 + rise);
    }
    s
}

#[test]
fn c1_a_joint_that_would_open_is_told() {
    let mut c = Checks(Vec::new());
    for (rise, open, round) in [(0.0, false, 16), (200.0, true, 16), (200.0, true, 12)] {
        let name = format!("C1 rise {rise} cells {round}");
        let dir = scratch(&name.replace(' ', "_"));
        let r = run(&dir, &ring_case(&dir, rise, round));
        let said = &r.report["ties"]["fit"];
        let exact = FIT.pressure(rise);
        println!("{name}: closed form {exact:.6e} Pa; {said}");
        assert_eq!(exact < 0.0, open);
        let share = number(said, "tension_share");
        if round == 16 {
            let off = (share - if open { 1.0 } else { 0.0 }).abs();
            c.holds(&format!("{name} share"), off < 1e-12, &format!("{share}"));
        } else {
            println!("{name} share {share}, a known miss of ADR 1793 amendment 1");
        }
        let warned = r.report.get("warnings").map_or(String::new(), Value::to_string);
        c.holds(
            &format!("{name} warning"),
            ["ties.fit", "tension", "judge mean_pressure"]
                .iter()
                .all(|w| warned.contains(w) == open),
            &format!("{warned:?}"),
        );
    }
    c.finish();
}

#[test]
fn d1_a_surface_first_in_one_tie_and_second_in_another() {
    let mut c = Checks(Vec::new());
    // a below; b and c both on top of it, in the same place
    let place = [0.0, 0.0, HIGH[0]];
    let blocks = [
        hex_box([0.0; 3], [0.04, 0.04, HIGH[0]], [3, 3, 2]).unwrap(),
        hex_box(place, [0.04, 0.04, HIGH[1]], [2, 2, 2]).unwrap(),
        hex_box(place, [0.04, 0.04, HIGH[2]], [4, 4, 2]).unwrap(),
    ];
    let mesh = assemble_parts(&[("a", &blocks[0]), ("b", &blocks[1]), ("c", &blocks[2])]).unwrap();
    let mut model = SolidModel::new(mesh);
    for (i, name) in ["a", "b", "c"].into_iter().enumerate() {
        let m = Material::isotropic_elastic(E[i], NU[i], 0.0, 0.0).unwrap();
        model.add_material(&format!("{name}.all"), m).unwrap();
        let end = if i == 0 { "zmin" } else { "zmax" };
        for (set, k) in [("xmin", 0), ("xmax", 0), ("ymin", 1), ("ymax", 1), (end, 2)] {
            let held = Constraint::displacement(&format!("{name}.{set}"), k, 0.0);
            model.add_constraint(held).unwrap();
        }
    }
    let overlaps = [OVERLAP, 3.0 * OVERLAP];
    let options = |d: f64| TieOptions::new(Mortar).interference(d);
    let first = add_tie(&mut model, "a.zmax", "b.zmin", &options(overlaps[0])).unwrap();
    let second = add_tie(&mut model, "c.zmin", "a.zmax", &options(overlaps[1])).unwrap();
    let result = solve_static(&model, &StaticOptions::with_solver(StaticSolver::SupernodalDirect)).unwrap();
    let k = [0, 1, 2].map(|i| held_modulus(E[i], NU[i]) / HIGH[i]);
    let down = (k[1] * overlaps[0] + k[2] * overlaps[1]) / (k[0] + k[1] + k[2]);
    for (name, set, made, stiffness, d) in [
        ("a on b", "a.zmax", &first, k[1], overlaps[0]),
        ("c on a", "c.zmin", &second, k[2], overlaps[1]),
    ] {
        let exact = stiffness * (d - down);
        let p = tie_pressure(&model, &result, set, &made.normals).unwrap();
        let off = worst(p.nodes.iter().map(|(_, p)| (p / exact - 1.0).abs()));
        println!("D1 {name}: closed form {exact:.6e} Pa");
        c.at_most(&format!("D1 {name}"), off, 1e-8);
    }
    c.finish();
}

#[test]
fn d2_beside_a_contact() {
    let mut c = Checks(Vec::new());
    let soft: f64 = (0..3).map(|i| HIGH[i] / held_modulus(E[i], NU[i])).sum();
    let exact = (OVERLAP + 1e-9) / soft;
    println!("D2 closed form {exact:.6e} Pa");
    // the overlap in the tie or in the contact, on cells that match in the contact or do not
    for (in_tie, n) in [(true, 3), (true, 2), (false, 2)] {
        let (tie, contact) = if in_tie { (OVERLAP, 1e-9) } else { (0.0, OVERLAP + 1e-9) };
        let tail = joint("mortar", &format!("interference = {tie:?}"))
            + &format!(
                "\n[contacts.top]\nsurfaces = [\"b.zmax\", \"c.zmin\"]\ninterference = {contact:?}\n\n\
                 [contact_solver]\ntolerance = 1e-10\n"
            );
        let text = stack(&[[4, 4, 2], [3, 3, 2], [n, n, 2]], &["a.zmin", "c.zmax"], &tail);
        let name = format!("D2 overlap in the {} cells {n}", if in_tie { "tie" } else { "contact" });
        let r = run(&scratch(&name.replace(' ', "_")), &text);
        let force = number(&r.report["contacts"]["top"], "normal_force") / (0.04 * 0.04);
        let off = [number(&r.report["ties"]["joint"], "mean_pressure"), force].map(|p| (p / exact - 1.0).abs());
        println!("{name}: tie {:.3e}, contact {:.3e} off", off[0], off[1]);
        if n == 3 {
            c.at_most(&format!("{name}, tie"), off[0], 1e-3);
            c.at_most(&format!("{name}, contact"), off[1], 1e-3);
        }
    }
    c.finish();
}

#[test]
fn e1_without_the_key_nothing_changes() {
    let mut c = Checks(Vec::new());
    let tree = |rows: Value| {
        let mut tie = json!({"surfaces": ["a.zmax", "b.zmin"]});
        for (k, v) in rows.as_object().unwrap() {
            tie[k] = v.clone();
        }
        SettingsTree::from_json(bodies_schema(), &json!({"ties": {"joint": tie}})).unwrap()
    };
    let (without, zero, with) = (
        tree(json!({})),
        tree(json!({"interference": 0.0})),
        tree(json!({"interference": OVERLAP})),
    );
    c.holds(
        "E1 settings text",
        !without.to_json_string().contains("interference") && with.to_json_string().contains("interference"),
        &without.to_json_string(),
    );
    c.holds(
        "E1 settings hash",
        without.content_hash() == zero.content_hash() && without.content_hash() != with.content_hash(),
        "with the key only",
    );
    let mut results = Vec::new();
    for (name, rows) in [("without", ""), ("zero", "interference = 0.0")] {
        let dir = scratch(&format!("E1_{name}"));
        let text = stack(&[[5, 4, 2], [3, 3, 2]], &["a.zmin"], &joint("mortar", rows))
            + "\n[loads.push]\nkind = \"traction\"\nset = \"b.zmax\"\ntraction = [0.0, 0.0, -1.0e6]\n";
        let r = run(&dir, &text);
        let vtu = std::fs::read_to_string(dir.join("case.vtu")).unwrap();
        c.holds(
            &format!("E1 {name} array"),
            !vtu.contains("tie_pressure"),
            "no tie_pressure",
        );
        let keys: Vec<&String> = r.report["ties"]["joint"].as_object().unwrap().keys().collect();
        c.holds(
            &format!("E1 {name} report"),
            keys == ["largest_distance", "rows"],
            &format!("{keys:?}"),
        );
        let mut report = r.report.clone();
        // the paths of the files
        report.as_object_mut().unwrap().remove("outputs");
        results.push((report, vtu));
    }
    c.holds("E1 run", results[0] == results[1], "equal report and .vtu");
    c.finish();
}

#[test]
fn e3_what_is_refused() {
    let mut c = Checks(Vec::new());
    let dir = scratch("E3");
    let cells = [[2, 2, 2], [2, 2, 2]];
    let said = refused(
        &dir,
        &stack(&cells, &["a.zmin", "b.zmax"], &joint("mortar", "interference = -1e-5")),
    );
    c.holds(
        "E3 negative",
        said.iter()
            .any(|(k, m)| k == "ties.joint.interference" && m.contains("negative")),
        &format!("{said:?}"),
    );
    // held along the normal: every node of the first surface is held along z too
    let text = stack(
        &cells,
        &["a.zmin", "b.zmax", "a.zmax"],
        &joint("mortar", "interference = 1e-5"),
    );
    let said = refused(&dir, &text);
    c.holds(
        "E3 held along the normal",
        said.iter()
            .any(|(k, m)| k.starts_with("ties.joint") && m.contains("one direction")),
        &format!("{said:?}"),
    );
    // round an edge: the top and one side in one set
    let mut block = hex_box([0.0; 3], [1.0; 3], [2, 2, 2]).unwrap();
    let both = [block.surface_set("zmax").unwrap(), block.surface_set("xmax").unwrap()].concat();
    block.add_surface_set("corner", both).unwrap();
    let mesh = assemble_parts(&[("a", &block), ("b", &block)]).unwrap();
    let mut model = SolidModel::new(mesh);
    let joined = |d: f64| TieOptions::new(NodeToSurface).interference(d);
    let said = add_tie(&mut model, "a.corner", "b.corner", &joined(1e-3)).err();
    let text = said.map_or(String::new(), |e| e.to_string());
    c.holds("E3 round an edge", text.contains("one direction"), &text);
    c.holds(
        "E3 round an edge without the key",
        add_tie(&mut model, "a.corner", "b.corner", &joined(0.0)).is_ok(),
        "taken",
    );
    c.finish();
}
