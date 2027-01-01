//! ADR 1846 (F-1790): friction in a cut-out that follows several states. G, I and J are checks; M is the measurement of what
//! friction in the piece and in the finished run changes at a fillet, with H, which asks what a state half way gains.
//! Every value is printed.

mod cut_out_fit;

use cut_out_fit::{
    base, bricks, corner, fit, held, pressure, scratch, states, Point, COARSE, FILLET, FINE, HALF, NAMES, ROUND,
};
use rcfd_api::solid_case::{run_solid_case_any, CaseRun, Part2Outcome, Part2Run};
use rcfd_fem::recover::von_mises;
use rcfd_fem::SolidMesh;
use std::collections::BTreeMap;
use std::path::Path;

/// The states of a pass: pressed in, with half of the pressure in the bore, with all of it, and pressed again.
const PASS: [(&str, &[&str]); 4] = [
    ("a_pressed", &[]),
    ("b_half", &["first"]),
    ("c_loaded", &["first", "second"]),
    ("d_again", &[]),
];

/// The cut faces of the slice of M.
const AROUND: [&str; 6] = [
    "shaft_xmin",
    "shaft_ymin",
    "shaft_ymax",
    "ring_xmax",
    "ring_ymin",
    "ring_ymax",
];

fn run(dir: &Path, name: &str, text: &str) -> Box<Part2Run> {
    let file = dir.join(format!("{name}.toml"));
    let out = format!("[output]\nvtu = \"{name}.vtu\"\nreport = \"{name}.json\"\n");
    std::fs::write(&file, format!("{text}\n{out}")).unwrap();
    match run_solid_case_any(&file, None) {
        Ok(CaseRun::Part2(r)) => r,
        Ok(_) => panic!("{name}: not states"),
        Err(d) => panic!("{name}: {d:?}"),
    }
}

fn contact(friction: f64) -> String {
    let rough = if friction > 0.0 {
        format!("friction = {friction:?}\n")
    } else {
        String::new()
    };
    format!("[contacts.fit]\nsurfaces = [\"ring_xmin\", \"shaft_xmax\"]\ninterference = 2.0e-5\n{rough}\n")
}

/// The states `own` of [`PASS`], with the loads if `loaded`, and the `path` through them if there is friction.
fn pass(own: &[usize], loaded: bool, path: Option<&str>, steps: usize) -> String {
    let none: &[&str] = &[];
    let all: Vec<(&str, &[&str])> = own
        .iter()
        .map(|&k| (PASS[k].0, if loaded { PASS[k].1 } else { none }))
        .collect();
    let names: Vec<&str> = all.iter().map(|s| s.0).collect();
    let way = match path {
        None => String::new(),
        Some("cycle") => format!("state_path = \"cycle\"\ncycle = {names:?}\n"),
        Some(path) => format!("state_path = {path:?}\n"),
    };
    format!(
        "[contact_solver]\nsliding = \"small\"\ntolerance = 1.0e-9\nsteps = {steps}\n{way}\n{}",
        states(&all)
    )
}

/// `[cut_out]` with the states `own` from `whole`.vtu.
fn cut(whole: &str, case: bool, surfaces: &[&str], own: &[usize]) -> String {
    let case = if case {
        format!("case = \"{whole}.toml\"\n")
    } else {
        String::new()
    };
    let of = |k: &usize| format!("[cut_out.states.{0}]\nfield = \"displacement_{0}\"\n\n", PASS[*k].0);
    format!("[cut_out]\nresult = \"{whole}.vtu\"\nsurfaces = {surfaces:?}\n{case}\n")
        + &own.iter().map(of).collect::<String>()
        + "[cut_out.bodies.shaft]\nelement_set = \"shaft\"\nfinished = \"shaft\"\n\n\
           [cut_out.bodies.ring]\nelement_set = \"ring\"\nfinished = \"ring\"\n\n"
}

fn loads() -> String {
    pressure("first", "shaft_xmin", 2.5e7) + &pressure("second", "shaft_xmin", 2.5e7)
}

fn size(u: Point) -> f64 {
    u.iter().map(|x| x * x).sum::<f64>().sqrt()
}

/// For each state: the largest von Mises stress of the outer part on the fillet; then that of the difference between
/// loaded and pressed. The states are those of `own` in this order.
fn at_fillet(r: &Part2Run, own: &[usize]) -> (Vec<f64>, f64) {
    let Part2Outcome::FatigueStates { states, .. } = &r.outcome else {
        panic!("not states")
    };
    let mesh = r.setup.model.mesh();
    let straight = HALF - FILLET;
    let on = |p: Point| {
        let d = [p[0] - straight, p[1] - straight];
        d[0] > -1e-9 && d[1] > -1e-9 && (d[0].hypot(d[1]) - FILLET).abs() < 1e-9
    };
    let ring = mesh
        .element_set("ring")
        .unwrap()
        .iter()
        .flat_map(|&e| mesh.element_nodes(e));
    let nodes: Vec<usize> = ring.copied().filter(|&n| on(mesh.nodes()[n])).collect();
    assert!(!nodes.is_empty());
    let largest = |of: &dyn Fn(usize) -> [f64; 6]| nodes.iter().map(|&n| von_mises(&of(n))).fold(0.0, f64::max);
    let state = |k: usize| states.iter().find(|s| s.name == PASS[k].0).unwrap();
    let each = own.iter().map(|&k| largest(&|n| state(k).stress[n])).collect();
    let (low, high) = (state(0), state(2));
    let apart = largest(&|n| std::array::from_fn(|c| high.stress[n][c] - low.stress[n][c]));
    (each, apart)
}

/// The warnings of the report as one text.
fn warnings(r: &Part2Run) -> String {
    r.report["warnings"].to_string()
}

/// Which bodies a check with equal cells has.
#[derive(Clone, Copy, PartialEq)]
enum Cells {
    /// The slice of M, whose cut goes through flat parts of the contact (amendment 6).
    Bricks,
    /// The quarter of a round fit in ten-node tetrahedra.
    Tetrahedra,
}

#[test]
fn g_i_with_equal_cells_the_piece_is_the_whole() {
    equal_cells("G", "separate", &[0, 2], 0.15, Cells::Bricks, 1e-5);
}

#[test]
fn g2_with_equal_cells_in_a_cycle() {
    equal_cells("G2", "cycle", &[0, 2, 3], 0.15, Cells::Bricks, 1e-5);
}

#[test]
fn d2_with_equal_cells_and_no_friction() {
    equal_cells("D2", "separate", &[0, 2], 0.0, Cells::Bricks, 1e-6);
}

/// A node on the cut of a round contact is given its gap by the faces on both sides in the whole model and on one in the piece.
#[test]
#[ignore = "known miss, ADR 1846 amendment 6: 3.4e-3 of the largest displacement against 1e-5"]
fn g_with_round_tetrahedra_known_miss() {
    equal_cells("G-tetrahedra", "separate", &[0, 2], 0.15, Cells::Tetrahedra, 1e-5);
}

/// The piece with the cells of the whole model, through the states `own` by `path`, one load step each: each state within
/// `limit`; and I.
fn equal_cells(row: &str, path: &str, own: &[usize], friction: f64, cells: Cells, limit: f64) {
    let dir = scratch(row);
    let bricks = cells == Cells::Bricks;
    let case = |name: &str, whole: bool, friction: f64| {
        let meshes = match (bricks, whole) {
            (true, true) => corner(FINE, ROUND, 1.0, 0.004),
            (true, false) => corner(FINE, ROUND, 4.0 * FILLET, 0.004),
            (false, _) => fit(if whole { 4 } else { 3 }),
        };
        let parts: Vec<(&str, &SolidMesh)> = NAMES.into_iter().zip(&meshes).collect();
        let text = base(&dir, name, &parts);
        let (text, sides) = if bricks {
            let text = text.replace("quadratic = true", "quadratic = false");
            let ends = if whole {
                &[("ymin", "y"), ("ymax", "x")][..]
            } else {
                &[]
            };
            let slice = [("zmin", "z"), ("zmax", "z")];
            (text, [&slice, ends].concat())
        } else {
            (text, vec![("ymin", "y"), ("ymax", "x"), ("zmin", "z")])
        };
        // the bore is not in the piece of bricks
        let loaded = whole || !bricks;
        let loads = if loaded { loads() } else { String::new() };
        let way = (friction > 0.0).then_some(path);
        text + &held(&NAMES, &sides)
            + &contact(friction)
            + &loads
            + &pass(own, loaded, way, 1).replace("tolerance = 1.0e-9", "tolerance = 1.0e-11")
    };
    let whole = run(&dir, "whole", &case("whole", true, friction));
    let faces: &[&str] = if bricks { &AROUND } else { &["shaft_zmax", "ring_zmax"] };
    let piece = run(
        &dir,
        "piece",
        &(case("piece", false, friction) + &cut("whole", true, faces, own)),
    );

    let fields = |r: &Part2Run| {
        let Part2Outcome::FatigueStates { states, .. } = &r.outcome else {
            panic!("not states")
        };
        states.iter().map(|s| s.displacement.clone()).collect::<Vec<_>>()
    };
    let in_ring = |r: &Part2Run| {
        let mesh = r.setup.model.mesh();
        let mut of = vec![false; mesh.nodes().len()];
        for &e in mesh.element_set("ring").unwrap() {
            mesh.element_nodes(e).iter().for_each(|&n| of[n] = true);
        }
        of
    };
    let (a, b) = (fields(&piece), fields(&whole));
    let (ring, all) = (in_ring(&piece), in_ring(&whole));
    let places = [&piece, &whole].map(|r| r.setup.model.mesh().nodes());
    let value = |u: &[f64], n: usize| [u[3 * n], u[3 * n + 1], u[3 * n + 2]];
    for k in 0..own.len() {
        let (mut off, mut largest) = (0.0f64, 0.0f64);
        for (n, p) in places[0].iter().enumerate() {
            let same = |m: &usize| all[*m] == ring[n] && size([0, 1, 2].map(|k| p[k] - places[1][*m][k])) < 1e-9;
            let m = (0..places[1].len()).find(same).expect("the node in the whole model");
            let (u, v) = (value(&a[k], n), value(&b[k], m));
            off = off.max(size([0, 1, 2].map(|c| u[c] - v[c])));
            largest = largest.max(size(v));
        }
        println!("{row} {}: {:.1e}", PASS[own[k]].0, off / largest);
        assert!(off <= limit * largest, "{}: {off:e} of {largest:e}", PASS[own[k]].0);
    }
    let slid = &whole.report["states"][1]["contacts"]["fit"];
    println!("{row} the contact of the whole model: {slid}");

    // I: the warning if the finished run has no friction, and none if it has; without friction no state comes twice
    if path == "cycle" || friction == 0.0 {
        return;
    }
    run(&dir, "free", &case("free", true, 0.0));
    let other = run(
        &dir,
        "other",
        &(case("other", false, friction) + &cut("free", true, faces, own)),
    );
    println!("I {}", warnings(&other));
    let text = "contacts.fit.friction: the finished run has no friction there";
    assert!(warnings(&other).contains(text) && !warnings(&piece).contains(text));
}

#[test]
fn m_h_friction_at_a_fillet() {
    const MU: f64 = 0.15;
    const THICK: f64 = 0.004;
    let dir = scratch("M");
    let slice = [("zmin", "z"), ("zmax", "z")];
    // without friction the last state is the first again
    let states_of = |own: &[usize], friction: f64| -> Vec<usize> {
        own.iter().copied().filter(|&k| friction > 0.0 || k != 3).collect()
    };
    let way = |friction: f64| (friction > 0.0).then_some("cycle");
    let linear = |text: String| text.replace("quadratic = true", "quadratic = false");
    let whole = |name: &str, [shaft, ring]: [SolidMesh; 2], friction: f64| {
        let parts = [("shaft", &shaft), ("ring", &ring)];
        let of_all = held(&NAMES, &slice) + &held(&NAMES, &[("ymin", "y"), ("ymax", "x")]);
        let text = linear(base(&dir, name, &parts)) + &of_all + &contact(friction) + &loads();
        let own = states_of(&[0, 1, 2, 3], friction);
        run(&dir, name, &(text + &pass(&own, true, way(friction), 8)))
    };
    let fine = || corner(FINE, ROUND, 1.0, THICK);
    let coarse = || corner(COARSE, 1, 1.0, THICK);
    let exact = whole("fine", fine(), MU);
    println!("M contact, loaded: {}", exact.report["states"][2]["contacts"]["fit"]);
    let free = whole("fine_free", fine(), 0.0);
    whole("with", coarse(), MU);
    whole("without", coarse(), 0.0);

    let piece = |from: &str, friction: f64, own: &[usize]| {
        let name = format!("piece_{from}_{friction}_{}", own.len());
        // a state that the finished run does not have can not be taken from it
        let own = &states_of(own, if from == "without" { 0.0 } else { friction })[..];
        let [shaft, ring] = corner(FINE, ROUND, 4.0 * FILLET, THICK);
        let text = linear(base(&dir, &name, &[("shaft", &shaft), ("ring", &ring)]))
            + &held(&NAMES, &slice)
            + &contact(friction);
        let r = run(
            &dir,
            &name,
            &(text + &pass(own, false, way(friction), 8) + &cut(from, true, &AROUND, own)),
        );
        println!(
            "M contact, {name}: {}",
            r.report["states"][own.iter().position(|&k| k == 2).unwrap()]["contacts"]["fit"]
        );
        r
    };
    let three = [0, 2, 3];
    let four = [0, 1, 2, 3];
    let (right, range) = at_fillet(&exact, &three);
    println!("M reference, fine with friction: {right:.4?}, loaded less pressed {range:.4}");
    let against = |name: &str, r: &Part2Run, own: &[usize]| {
        let Part2Outcome::FatigueStates { states, .. } = &r.outcome else {
            panic!("not states")
        };
        let has = |k: &usize| states.iter().any(|s| s.name == PASS[*k].0);
        let own: Vec<usize> = own.iter().copied().filter(has).collect();
        let (each, apart) = at_fillet(r, &own);
        let each: Vec<f64> = own
            .iter()
            .zip(each)
            .filter(|(k, _)| three.contains(k))
            .map(|(_, v)| v)
            .collect();
        let off: Vec<f64> = each.iter().zip(&right).map(|(a, b)| a / b - 1.0).collect();
        let of_range = apart / range - 1.0;
        println!("M {name}: off in each state by {off:.4?}, loaded less pressed by {of_range:.4}");
        off.iter().chain([&of_range]).fold(0.0f64, |m, x| m.max(x.abs()))
    };
    against("whole, fine, without", &free, &four);
    for (from, friction) in [("without", 0.0), ("with", MU), ("with", 0.0), ("without", MU)] {
        let r = piece(from, friction, &three);
        against(&format!("whole {from}, piece {friction}"), &r, &three);
    }
    against(
        "whole with, piece with, and a state half way",
        &piece("with", MU, &four),
        &four,
    );

    // H: with the cells of the whole model only the way between the states is left
    let direct = against("H without a state half way", &piece("fine", MU, &three), &three);
    let half = against("H with one", &piece("fine", MU, &four), &four);
    assert!(
        half <= direct.max(1e-9),
        "{half:e} with a state half way, {direct:e} without"
    );
}

/// O: the piece names a contact whose friction is not that of the finished run.
#[test]
fn o_another_friction_than_the_finished_run() {
    let dir = scratch("O");
    let sides = [("ymin", "y"), ("ymax", "x"), ("zmin", "z")];
    let case = |name: &str, layers: usize, friction: f64, more: &str| {
        let meshes = fit(layers);
        let parts: Vec<(&str, &SolidMesh)> = NAMES.into_iter().zip(&meshes).collect();
        let text = base(&dir, name, &parts).replace("quadratic = true", "quadratic = false");
        let way = (friction > 0.0).then_some("separate");
        text + &held(&NAMES, &sides) + &contact(friction) + &loads() + &pass(&[0, 2], true, way, 1) + more
    };
    run(&dir, "whole", &case("whole", 4, 0.15, ""));
    let piece = |name: &str, friction: f64, known: bool| {
        let more = cut("whole", known, &["shaft_zmax", "ring_zmax"], &[0, 2]);
        warnings(&run(&dir, name, &case(name, 3, friction, &more)))
    };
    let text = "contacts.fit.friction: the finished run has friction 0.15 there, this case ";
    for (name, friction, told) in [
        ("same", 0.15, None),
        ("less", 0.1, Some("0.1")),
        ("none", 0.0, Some("0")),
    ] {
        let said = piece(name, friction, true);
        println!("O {name}: {said}");
        match told {
            None => assert!(!said.contains("fit.friction"), "{said}"),
            Some(own) => assert_eq!(said.matches(&format!("{text}{own}. ")).count(), 1, "{said}"),
        }
    }
    assert!(!piece("unknown", 0.0, false).contains("fit.friction"));
}

/// The states of J in the order of a pass, with their loads.
const HEATED: [(&str, &[&str]); 4] = [
    ("fitted", &[]),
    ("hot", &["temperature"]),
    ("loaded", &["bore", "temperature"]),
    ("unloaded", &["temperature"]),
];

/// For each state and row of nodes at the contact, by height in um: the mean pressure on the first surface, and for each
/// body the largest von Mises stress; then the same of the stress of `loaded` less that of `unloaded`.
struct Rows {
    pressure: Vec<BTreeMap<i64, f64>>,
    stress: Vec<BTreeMap<(usize, i64), f64>>,
    swing: BTreeMap<(usize, i64), f64>,
}

fn rows(dir: &Path, name: &str, r: &Part2Run, first: usize) -> Rows {
    let Part2Outcome::FatigueStates { states, .. } = &r.outcome else {
        panic!("not states")
    };
    let mesh = r.setup.model.mesh();
    let mut body = vec![0; mesh.nodes().len()];
    for &e in mesh.element_set("ring").unwrap() {
        mesh.element_nodes(e).iter().for_each(|&n| body[n] = 1);
    }
    let on = mesh.nodes().iter().enumerate();
    let on = on.filter(|(_, x)| (x[0].hypot(x[1]) - 0.04).abs() < 1e-9);
    let on: Vec<(usize, i64)> = on.map(|(n, x)| (n, (x[2] * 1e6).round() as i64)).collect();
    let largest = |of: &dyn Fn(usize) -> [f64; 6]| {
        let mut out = BTreeMap::new();
        for &(n, row) in &on {
            let most: &mut f64 = out.entry((body[n], row)).or_insert(0.0);
            *most = most.max(von_mises(&of(n)));
        }
        out
    };
    let state = |name: &str| states.iter().find(|s| s.name == name).unwrap();
    let names: Vec<String> = HEATED.iter().map(|s| format!("contact_pressure_{}", s.0)).collect();
    let names: Vec<&str> = names.iter().map(String::as_str).collect();
    let file = rcfd_io::vtu_read::read_fe_vtu(dir.join(format!("{name}.vtu")), &names).unwrap();
    let pressure = |name: &&str| {
        let p = &file.point_data[*name].1;
        let mut sums: BTreeMap<i64, (f64, f64)> = BTreeMap::new();
        for &(n, row) in on.iter().filter(|(n, _)| body[*n] == first) {
            let sum = sums.entry(row).or_insert((0.0, 0.0));
            *sum = (sum.0 + p[n], sum.1 + 1.0);
        }
        sums.into_iter().map(|(row, (sum, n))| (row, sum / n)).collect()
    };
    let (high, low) = (state("loaded"), state("unloaded"));
    Rows {
        pressure: names.iter().map(pressure).collect(),
        stress: HEATED.iter().map(|s| largest(&|n| state(s.0).stress[n])).collect(),
        swing: largest(&|n| std::array::from_fn(|c| high.stress[n][c] - low.stress[n][c])),
    }
}

#[test]
fn j_heat_load_and_friction_in_a_piece_of_bricks() {
    let dir = scratch("J");
    let sides = [("ymin", "y"), ("ymax", "x"), ("zmin", "z")];
    let case = |name: &str, meshes: &[SolidMesh; 2], first: usize| {
        let parts: Vec<(&str, &SolidMesh)> = NAMES.into_iter().zip(meshes).collect();
        let mut text = base(&dir, name, &parts).replace("quadratic = true", "quadratic = false");
        // the ring widens more than the shaft
        for (material, by) in [("shaft", 1.2e-5), ("ring", 1.5e-5)] {
            let head = format!("[materials.{material}]\n");
            text = text.replace(&head, &format!("{head}expansion = {by:?}\n"));
        }
        let surfaces = [["shaft_xmax", "ring_xmin"], ["ring_xmin", "shaft_xmax"]][first];
        let names = HEATED.map(|s| s.0);
        text + &held(&NAMES, &sides)
            + &pressure("bore", "shaft_xmin", 5.0e7)
            + &format!("[contacts.fit]\nsurfaces = {surfaces:?}\ninterference = 2.0e-5\nfriction = 0.1\n\n")
            + &format!(
                "[contact_solver]\nsliding = \"small\"\nsteps = 4\nstate_path = \"cycle\"\ncycle = {names:?}\n\n"
            )
            + &states(&HEATED)
    };
    let heat = "[temperature]\nreference = 300.0\nuniform = 380.0\n\n";
    let of_piece = "[temperature]\nreference = 300.0\ncut_out = true\n\n";
    let cut: String = HEATED
        .iter()
        .map(|s| format!("[cut_out.states.{0}]\nfield = \"displacement_{0}\"\n\n", s.0))
        .collect();
    let cut = "[cut_out]\nresult = \"coarse.vtu\"\nsurfaces = [\"shaft_zmax\", \"ring_zmax\"]\n\n".to_string()
        + &cut
        + "[cut_out.bodies.shaft]\nelement_set = \"shaft\"\nfinished = \"shaft\"\n\n\
           [cut_out.bodies.ring]\nelement_set = \"ring\"\nfinished = \"ring\"\n\n";
    run(
        &dir,
        "coarse",
        &(case("coarse", &bricks(0.02, [[6, 6, 4]; 2]), 0) + heat),
    );

    // 3 cells of the coarser body from the cut, um
    let deep = 2500;
    let mut missed = Vec::new();
    for along in [[4, 6], [6, 4]] {
        for first in [0, 1] {
            let of = format!("{} and {} rows, first {}", along[0], along[1], NAMES[first]);
            let cells = |k: usize| along.map(|n| [6, 6, k * n]);
            let fine = format!("fine{}{first}", along[0]);
            let whole = run(&dir, &fine, &(case(&fine, &bricks(0.02, cells(2)), first) + heat));
            let name = format!("piece{}{first}", along[0]);
            let text = case(&name, &bricks(0.01, cells(1)), first) + of_piece + &cut;
            let piece = run(&dir, &name, &text);
            let (a, b) = (rows(&dir, &name, &piece, first), rows(&dir, &fine, &whole, first));
            let mut check = |what: &str, value: f64| {
                println!("J {of}, {what}: {value:.4}");
                if value.is_nan() || value > 0.10 {
                    missed.push(format!("{of}, {what}: {value:.4}"));
                }
            };
            for (k, (state, _)) in HEATED.iter().enumerate() {
                println!("   {state}: pressure {:.0?}", a.pressure[k]);
                println!("   whole: {:.0?}", b.pressure[k]);
                let rows = a.pressure[k].range(..=deep);
                let off = rows
                    .map(|(z, x)| (x / b.pressure[k][z] - 1.0).abs())
                    .fold(0.0, f64::max);
                check(&format!("pressure, {state}"), off);
                let rows = a.stress[k].iter().filter(|((_, z), _)| *z <= deep);
                let off = rows.map(|(z, x)| (x / b.stress[k][z] - 1.0).abs()).fold(0.0, f64::max);
                check(&format!("von Mises, {state}"), off);
                let entry = piece.report["states"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|s| s["name"] == *state);
                let fit = &entry.unwrap()["contacts"]["fit"];
                println!("   {state}: {fit}");
                // J3
                check(
                    &format!("conditions left out, {state}"),
                    f64::from(u8::from(fit["nodes_with_given_gap"]["number"].as_u64().is_none())),
                );
                // J4
                check(
                    &format!("warning at the cut, {state}"),
                    f64::from(u8::from(fit["pressure_at_cut"].is_object())),
                );
            }
            let largest = b.swing.values().fold(0.0f64, |m, x| m.max(*x));
            let rows = a.swing.iter().filter(|((_, z), _)| *z <= deep);
            println!("   swing {:.0?}\n   whole {:.0?}", a.swing, b.swing);
            check(
                "swing, loaded less unloaded",
                rows.map(|(z, x)| (x - b.swing[z]).abs()).fold(0.0, f64::max) / largest,
            );
        }
    }
    assert!(missed.is_empty(), "{missed:#?}");
}
