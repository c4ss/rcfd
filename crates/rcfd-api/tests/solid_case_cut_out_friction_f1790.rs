//! ADR 1846 (F-1790): friction in a cut-out that follows several states. G and I are checks; M is the measurement of what
//! friction in the piece and in the finished run changes at a fillet, with H, which asks what a state half way gains.
//! Every value is printed.

mod cut_out_fit;

use cut_out_fit::{
    base, corner, fit, held, pressure, scratch, states, Point, COARSE, FILLET, FINE, HALF, NAMES, ROUND,
};
use rcfd_api::solid_case::{run_solid_case_any, CaseRun, Part2Outcome, Part2Run};
use rcfd_fem::recover::von_mises;
use rcfd_fem::SolidMesh;
use std::path::Path;

/// The states of a pass: pressed in, with half of the pressure in the bore, with all of it, and pressed again.
const PASS: [(&str, &[&str]); 4] = [
    ("a_pressed", &[]),
    ("b_half", &["first"]),
    ("c_loaded", &["first", "second"]),
    ("d_again", &[]),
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

/// The states `own` of [`PASS`], with the loads if `loaded`, and the way through them if there is friction.
fn pass(own: &[usize], loaded: bool, friction: f64, steps: usize) -> String {
    let none: &[&str] = &[];
    let all: Vec<(&str, &[&str])> = own
        .iter()
        .map(|&k| (PASS[k].0, if loaded { PASS[k].1 } else { none }))
        .collect();
    let names: Vec<&str> = all.iter().map(|s| s.0).collect();
    let way = format!("state_path = \"cycle\"\ncycle = {names:?}\nrepeat_tolerance = 1.0e-6\nmax_passes = 40\n");
    let way = if friction > 0.0 { way } else { String::new() };
    format!(
        "[contact_solver]\ntolerance = 1.0e-10\nsteps = {steps}\n{way}\n{}",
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

#[test]
fn g_i_with_equal_cells_the_piece_is_the_whole() {
    const MU: f64 = 0.15;
    let dir = scratch("G");
    let own = [0, 2, 3];
    let sides = [("ymin", "y"), ("ymax", "x"), ("zmin", "z")];
    let case = |name: &str, layers: usize, friction: f64| {
        let meshes = fit(layers);
        let parts: Vec<(&str, &SolidMesh)> = NAMES.into_iter().zip(&meshes).collect();
        base(&dir, name, &parts)
            + &held(&NAMES, &sides)
            + &contact(friction)
            + &loads()
            + &pass(&own, true, friction, 1)
    };
    let whole = run(&dir, "whole", &case("whole", 4, MU));
    run(&dir, "free", &case("free", 4, 0.0));
    let faces = ["shaft_zmax", "ring_zmax"];
    let piece = run(
        &dir,
        "piece",
        &(case("piece", 3, MU) + &cut("whole", true, &faces, &own)),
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
        println!("G {}: {:.1e}", PASS[own[k]].0, off / largest);
        assert!(off <= 1e-5 * largest, "{}: {off:e} of {largest:e}", PASS[own[k]].0);
    }
    let slid = &whole.report["states"][1]["contacts"]["fit"];
    println!("G the contact of the whole model: {slid}");

    // I: the warning if the finished run has no friction, and none if it has
    let other = run(
        &dir,
        "other",
        &(case("other", 3, MU) + &cut("free", true, &faces, &own)),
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
    let whole = |name: &str, [shaft, ring]: [SolidMesh; 2], friction: f64| {
        let parts = [("shaft", &shaft), ("ring", &ring)];
        let of_all = held(&NAMES, &slice) + &held(&NAMES, &[("ymin", "y"), ("ymax", "x")]);
        let text = base(&dir, name, &parts) + &of_all + &contact(friction) + &loads();
        run(&dir, name, &(text + &pass(&[0, 1, 2, 3], true, friction, 8)))
    };
    let fine = || corner(FINE, ROUND, 1.0, THICK, 1);
    let coarse = || corner(COARSE, 1, 1.0, THICK, 1);
    let exact = whole("fine", fine(), MU);
    println!("M contact, loaded: {}", exact.report["states"][2]["contacts"]["fit"]);
    let free = whole("fine_free", fine(), 0.0);
    whole("with", coarse(), MU);
    whole("without", coarse(), 0.0);

    let sides = [
        "shaft_xmin",
        "shaft_ymin",
        "shaft_ymax",
        "ring_xmax",
        "ring_ymin",
        "ring_ymax",
    ];
    let piece = |from: &str, friction: f64, own: &[usize]| {
        let name = format!("piece_{from}_{friction}_{}", own.len());
        let [shaft, ring] = corner(FINE, ROUND, 4.0 * FILLET, THICK, 1);
        let text =
            base(&dir, &name, &[("shaft", &shaft), ("ring", &ring)]) + &held(&NAMES, &slice) + &contact(friction);
        let r = run(
            &dir,
            &name,
            &(text + &pass(own, false, friction, 8) + &cut(from, true, &sides, own)),
        );
        println!(
            "M contact, {name}: {}",
            r.report["states"][own.len() - 2]["contacts"]["fit"]
        );
        r
    };
    let three = [0, 2, 3];
    let four = [0, 1, 2, 3];
    let (right, range) = at_fillet(&exact, &three);
    println!("M reference, fine with friction: {right:.4?}, loaded less pressed {range:.4}");
    let against = |name: &str, r: &Part2Run, own: &[usize]| {
        let (each, apart) = at_fillet(r, own);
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
