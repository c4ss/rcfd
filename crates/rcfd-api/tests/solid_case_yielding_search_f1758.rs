//! F-1758 (ADR 1814): a hard ring pressed into a seat with a floor, both of four-node cells that do not match; the seat
//! yields, and the hot stage loads the ring. S1: every solve ends at the first try, in few iterations; S2: the forces are
//! those of the program before, which got there by a second try; S3: a seat whose strength is out of reach takes
//! no more iterations than before and gives the same forces. Every value is printed. The planted fault: the first try takes whole steps again.

use rcfd_api::solid_case::{run_solid_case_any, watching, CaseRun, SolidRun, SolveLine};
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::f64::consts::FRAC_PI_2;
use std::fmt::Write as _;
use std::path::Path;
use std::rc::Rc;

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

/// The bore of the ring, the fit, the rim of the seat; the height of the ring; the thickness of the floor, m.
const BORE: f64 = 0.020;
const FIT: f64 = 0.030;
const RIM: f64 = 0.050;
const HIGH: f64 = 0.008;
const FLOOR: f64 = 0.006;

/// A fixed pattern of numbers from -1/2 to 1/2.
fn pattern(i: usize, j: usize, k: usize, which: u64) -> f64 {
    let mut h = (which + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    for x in [i, j, k] {
        h = (h ^ (x as u64 + 1)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        h ^= h >> 29;
    }
    (h % 100_003) as f64 / 100_003.0 - 0.5
}

fn levels(a: f64, b: f64, n: usize) -> Vec<f64> {
    (0..=n).map(|i| a + (b - a) * i as f64 / n as f64).collect()
}

/// The quarter of a round body: radii, cells round it, heights.
type Grid<'a> = (&'a [f64], usize, &'a [f64]);
/// The cells of a body and the triangles of its outside, by node tags.
type Cells = (Vec<[usize; 4]>, Vec<[usize; 3]>);

/// Adds the body on `grid` where `keep` holds; the nodes inside its surfaces are moved a little.
fn body(nodes: &mut Vec<[f64; 3]>, grid: Grid, keep: impl Fn(f64, f64) -> bool, which: u64) -> Cells {
    let (r, round, z) = grid;
    let mut at: BTreeMap<[usize; 3], usize> = BTreeMap::new();
    let mut node = |[i, j, k]: [usize; 3]| {
        *at.entry([i, j, k]).or_insert_with(|| {
            let (mut rad, mut high, mut angle) = (r[i], z[k], FRAC_PI_2 * j as f64 / round as f64);
            if j > 0 && j < round {
                angle += 0.2 * FRAC_PI_2 / round as f64 * pattern(i, j, k, which);
            }
            if k > 0 && k < z.len() - 1 && high.abs() > 1e-9 {
                high += 0.2 * (z[1] - z[0]) * pattern(j, k, i, which + 1);
            }
            if i > 0 && i < r.len() - 1 && (rad - FIT).abs() > 1e-9 {
                rad += 0.2 * (r[1] - r[0]) * pattern(k, i, j, which + 2);
            }
            let x = if j == round { 0.0 } else { rad * angle.cos() };
            nodes.push([x, rad * angle.sin(), high]);
            nodes.len()
        })
    };
    let (mut cells, mut faces) = (Vec::new(), BTreeMap::new());
    let places = (0..r.len() - 1).flat_map(|i| (0..round).flat_map(move |j| (0..z.len() - 1).map(move |k| [i, j, k])));
    for place in places.filter(|&[i, _, k]| keep(0.5 * (r[i] + r[i + 1]), 0.5 * (z[k] + z[k + 1]))) {
        // six cells round the diagonal; the last three are turned
        let ways = [[0, 1, 2], [1, 2, 0], [2, 0, 1], [0, 2, 1], [2, 1, 0], [1, 0, 2]];
        for (n, way) in ways.iter().enumerate() {
            let mut c = place;
            let mut v = [node(c); 4];
            for (tag, &axis) in v[1..].iter_mut().zip(way) {
                c[axis] += 1;
                *tag = node(c);
            }
            if n > 2 {
                v.swap(2, 3);
            }
            cells.push(v);
            for f in [[0, 2, 1], [0, 1, 3], [1, 2, 3], [0, 3, 2]] {
                let f = f.map(|a| v[a]);
                let mut key = f;
                key.sort_unstable();
                faces.entry(key).and_modify(|e| *e = None).or_insert(Some(f));
            }
        }
    }
    (cells, faces.into_values().flatten().collect())
}

/// The mesh as Gmsh 2.2 text; the ring begins `lift` above the floor, in a bore that is as much higher.
fn mesh(lift: f64) -> String {
    let mut nodes = Vec::new();
    let r = [&levels(BORE, FIT, 4)[..4], &levels(FIT, RIM, 6)].concat();
    let rows = 3 + (lift / HIGH * 3.0).round() as usize;
    let z = [&levels(-FLOOR, 0.0, 2)[..2], &levels(0.0, HIGH + lift, rows)].concat();
    let (seat, seat_faces) = body(&mut nodes, (&r, 19, &z), |r, z| r > FIT || z < 0.0, 1);
    let (r, z) = (levels(BORE, FIT, 3), levels(lift, HIGH + lift, 3));
    let (ring, ring_faces) = body(&mut nodes, (&r, 16, &z), |_, _| true, 9);
    let radius = |x: [f64; 3]| x[0].hypot(x[1]);
    let on_fit = |x: [f64; 3]| (radius(x) - FIT).abs() < 1e-9 && x[2] > -1e-9;
    let floor_at = |height: f64| move |x: [f64; 3]| (x[2] - height).abs() < 1e-12 && radius(x) < FIT + 1e-9;
    let (on_floor, on_foot) = (floor_at(0.0), floor_at(lift));
    let on_top = |x: [f64; 3]| (x[2] - HIGH - lift).abs() < 1e-12;
    type Place<'a> = &'a dyn Fn([f64; 3]) -> bool;
    let surfaces: [(&str, &[[usize; 3]], Place); 5] = [
        ("seat_bore", &seat_faces, &on_fit),
        ("seat_floor", &seat_faces, &on_floor),
        ("ring_outside", &ring_faces, &on_fit),
        ("ring_floor", &ring_faces, &on_foot),
        ("ring_top", &ring_faces, &on_top),
    ];
    let mut names = String::from("3 1 \"seat\"\n3 2 \"ring\"\n");
    let mut elements = Vec::new();
    for (g, (name, faces, place)) in surfaces.iter().enumerate() {
        let tag = g + 3;
        writeln!(names, "2 {tag} \"{name}\"").unwrap();
        for f in faces.iter().filter(|f| f.iter().all(|&n| place(nodes[n - 1]))) {
            elements.push(format!("2 2 {tag} {tag} {} {} {}", f[0], f[1], f[2]));
        }
    }
    for (tag, cells) in [(1, &seat), (2, &ring)] {
        let line = |c: &[usize; 4]| format!("4 2 {tag} {tag} {} {} {} {}", c[0], c[1], c[2], c[3]);
        elements.extend(cells.iter().map(line));
    }
    let numbered = |lines: Vec<String>| {
        let n = lines.len();
        let lines = lines.iter().enumerate().map(|(k, l)| format!("{} {l}\n", k + 1));
        format!("{n}\n{}", lines.collect::<String>())
    };
    let places = nodes
        .iter()
        .map(|x| format!("{:?} {:?} {:?}", x[0], x[1], x[2]))
        .collect();
    format!(
        "$MeshFormat\n2.2 0 8\n$EndMeshFormat\n$PhysicalNames\n7\n{names}$EndPhysicalNames\n$Nodes\n{}$EndNodes\n$Elements\n\
         {}$EndElements\n",
        numbered(places),
        numbered(elements)
    )
}

/// The case with the yield strength of the seat cold and hot, Pa. `held`: 1 MPa presses the ring on the floor in every stage;
/// without it nothing holds the ring along the axis in the cold stages but faces that lean by chance.
fn case(interference: f64, [cold, hot]: [f64; 2], held: bool) -> String {
    let stages = match held {
        true => r#"[["hold"], ["temperature", "top", "hold"], ["hold"]]"#,
        false => r#"[[], ["temperature", "top"], []]"#,
    };
    let hold = match held {
        true => "[loads.hold]\nkind = \"pressure\"\nset = \"ring_top\"\npressure = \"1 MPa\"\n",
        false => "",
    };
    format!(
        r#"[mesh]
source = "file"
file = "m.msh"
quadratic = false
[materials.seat]
element_set = "seat"
youngs_modulus = "72 GPa"
poisson_ratio = 0.33
[materials.ring]
element_set = "ring"
youngs_modulus = "200 GPa"
poisson_ratio = 0.3
[contacts.fit]
surfaces = ["ring_outside", "seat_bore"]
interference = {interference:?}
drawn_distance = "ignore"
[contacts.floor]
surfaces = ["ring_floor", "seat_floor"]
interference = 1e-7
[contact_solver]
sliding = "small"
steps = 5
stages = {stages}
[node_sets.y0]
box_min = [-1e-6, -1e-6, -1.0]
box_max = [1.0, 1e-6, 1.0]
[node_sets.x0]
box_min = [-1e-6, -1e-6, -1.0]
box_max = [1e-6, 1.0, 1.0]
[node_sets.low]
box_min = [-1e-6, -1e-6, -0.006001]
box_max = [1.0, 1.0, -0.005999]
[constraints.y0]
set = "y0"
components = ["y"]
[constraints.x0]
set = "x0"
components = ["x"]
[constraints.low]
set = "low"
components = ["z"]
{hold}[loads.top]
kind = "pressure"
set = "ring_top"
pressure = "20 MPa"
[temperature]
reference = 293.15
uniform = 523.15
[temperature.materials.seat]
temperatures = [293.15, 523.15]
youngs_modulus = ["72 GPa", "61 GPa"]
expansion = [2.3e-5, 2.3e-5]
yield_strength = [{cold:?}, {hot:?}]
[temperature.materials.ring]
expansion = [1.2e-5]
[yielding.materials.seat]
hardening = "1 GPa"
hardening_rule = "kinematic"
[output]
report = "r.json"
"#
    )
}

/// What a run gave: the result, the lines between the iterations, and the iterations of each solve.
struct Ran {
    run: Box<SolidRun>,
    notes: Vec<String>,
    solves: Vec<u64>,
}

fn run(name: &str, text: &str) -> Ran {
    try_run(name, text).unwrap_or_else(|e| panic!("{name}: {e}"))
}

fn try_run(name: &str, text: &str) -> Result<Ran, String> {
    try_mesh(name, text, 0.0)
}

fn try_mesh(name: &str, text: &str, lift: f64) -> Result<Ran, String> {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1758").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("m.msh"), mesh(lift)).unwrap();
    let file = dir.join("case.toml");
    std::fs::write(&file, text).unwrap();
    let said = Rc::new(RefCell::new((Vec::new(), Vec::new())));
    let to = said.clone();
    let sink = move |l: &SolveLine| {
        let (notes, solves) = &mut *to.borrow_mut();
        match l.value["iteration"].as_u64() {
            Some(0) => solves.push(0),
            Some(k) => *solves.last_mut().expect("begun") = k,
            None => notes.push(l.text.clone()),
        }
    };
    let run = match watching(sink, || run_solid_case_any(&file, None)) {
        Ok(CaseRun::Solid(r)) => r,
        Ok(_) => panic!("not a plain run"),
        Err(e) => return Err(format!("{e:?}")),
    };
    let (notes, solves) = said.borrow().clone();
    Ok(Ran { run, notes, solves })
}

/// The normal forces of the fit and of the floor at the end of each stage, N.
fn forces(r: &Ran) -> Vec<[f64; 2]> {
    let stages = r.run.report["yielding"]["stages"].as_array().unwrap();
    let of = |s: &serde_json::Value, c: &str| s["contacts"][c]["normal_force"].as_f64().unwrap();
    stages.iter().map(|s| [of(s, "fit"), of(s, "floor")]).collect()
}

const STRENGTH: [f64; 2] = [2.0e8, 9.5e7];

/// The normal forces at the end of each stage, the ring held, when the first try takes whole steps as before, with the normals
/// of F-1744 (Windows; ADR 1814 amendment 3).
const LITTLE: [[f64; 2]; 3] = [
    [48008.156416, 391.546023],
    [10947.769563, 8232.806737],
    [48008.158716, 391.546021],
];
const MUCH: [[f64; 2]; 3] = [
    [82139.483789, 390.837396],
    [40254.431847, 8231.760504],
    [79390.021965, 390.900164],
];
const ELASTIC: [[f64; 2]; 3] = [
    [48009.577487, 391.546164],
    [10948.819799, 8232.807048],
    [48009.579929, 391.546162],
];

fn same_forces(c: &mut Checks, name: &str, r: &Ran, before: &[[f64; 2]; 3]) {
    let now = forces(r);
    println!("{name}: {now:?}");
    let off = now.as_flattened().iter().zip(before.as_flattened());
    let off = off.map(|(a, b)| (a - b).abs() / before[0][0]).fold(0.0, f64::max);
    c.at_most(&format!("{name}: forces against those before"), off, 1e-6);
}

#[test]
fn s1_s2_every_solve_ends_at_the_first_try_with_the_same_forces() {
    let mut c = Checks(Vec::new());
    let cases = [("little", 1e-4, &LITTLE), ("much", 2e-4, &MUCH)];
    for (name, interference, before) in cases {
        let r = run(name, &case(interference, STRENGTH, true));
        println!("S1 {name}: iterations of the solves {:?}", r.solves);
        let again = r.notes.iter().filter(|n| n.contains("did not end")).count();
        c.holds(
            &format!("S1 {name}: no second try"),
            again == 0,
            &format!("{:?}", r.notes),
        );
        let most = *r.solves.iter().max().unwrap() as f64;
        c.at_most(&format!("S1 {name}: iterations of a solve"), most, 15.0);
        let seat = &r.run.report["yielding"]["materials"]["seat"];
        let share = seat["yielded_share"].as_f64().unwrap();
        c.holds(
            &format!("S1 {name}: the seat yields"),
            share > 0.0,
            &format!("{share:.3e}"),
        );
        let circles = &r.run.report["contact_out_of_circles"];
        let begun = circles
            .as_array()
            .into_iter()
            .flatten()
            .map(|e| &e["solves_begun_again"]);
        let none = begun.into_iter().all(|n| n == 0);
        c.holds(&format!("S1 {name}: the report"), none, &format!("{circles}"));
        same_forces(&mut c, &format!("S2 {name}"), &r, before);
    }
    c.finish();
}

#[test]
fn s3_a_strength_out_of_reach_costs_nothing() {
    let mut c = Checks(Vec::new());
    let r = run("elastic", &case(1e-4, [1e12, 1e12], true));
    println!("S3: iterations of the solves {:?}", r.solves);
    c.at_most("S3 iterations", r.solves.iter().sum::<u64>() as f64, 87.0);
    same_forces(&mut c, "S3", &r, &ELASTIC);
    c.finish();
}

/// F-1763 (ADR 1819), L4: the ring that nothing holds ends the run. Before, it went 165 mm with a warning.
#[test]
fn l4_a_ring_that_nothing_holds_ends_the_run() {
    let said = match try_run("loose", &case(2e-4, STRENGTH, false)) {
        Ok(r) => panic!("L4 solved: {:?}", r.run.report["contacts"]["fit"]["slid"]),
        Err(e) => e,
    };
    println!("L4: {said}");
    assert!(said.contains("body 'ring' is loose"), "L4: {said}");
}

/// F-1763 (ADR 1819), L5: a ring that begins 12 mm above the floor and lands on it in the first load step is not loose: what
/// holds it at the end of the step counts, not how far it went.
#[test]
fn l5_a_ring_that_lands_is_not_loose() {
    let text = case(2e-4, [1e12, 1e12], true).replace("steps = 5", "steps = 1\nsearch_distance = \"20 mm\"");
    assert!(text.contains("search_distance"));
    let r = try_mesh("land", &text, 0.012).unwrap_or_else(|e| panic!("L5: {e}"));
    let contacts = &r.run.report["contacts"];
    println!("L5: {contacts}");
    let of = |c: &str, k: &str| contacts[c][k].as_f64().unwrap();
    let slid = |k: &str| contacts["fit"]["slid"][k].as_f64().unwrap();
    assert!((slid("length") - 0.012).abs() < 2e-4, "L5: the way");
    assert!(slid("length") > 3.0 * slid("mean_edge_opposite"), "L5: too short a way");
    // 1 MPa on the quarter of the ring
    let pressed = 1e6 * FRAC_PI_2 / 2.0 * (FIT * FIT - BORE * BORE);
    let off = (of("floor", "normal_force") / pressed - 1.0).abs();
    println!("L5: the force on the floor is off by {off:.2e} (limit <= 2e-2)");
    assert!(off <= 0.02, "L5: {off}");
}
