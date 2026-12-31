//! F-1655, ADR 1736: the case key `dynamic_mesh.uneven_steps`. Checks R11 (hash, text, refusals), R12 (the warning), R13 (a
//! step from a Courant target) and R14 (a body that falls against a column of fluid). Limits as registered in the ADR before
//! the code ran.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use std::f64::consts::TAU;

const KEY: &str = "dynamic_mesh.uneven_steps";
const PLAIN: &str = "uneven_steps = \"plain\"\n";
const CORRECTED: &str = "uneven_steps = \"corrected\"\n";
/// The way of the wall of part A.
const SPEEDS_UP: &str = "0.01 [m] * (1 - cos(6.283185307179586 [1/s] * t))";
const COURANT: &str = "dt = 0.002\nmax_dt = 0.02\nmax_courant = 0.003\ndt_growth = 1.2\nend_time = 0.2\n";

/// The straight channel of part A, 1 m long; the wall `xmin` moves, the pressure is given at `xmax`.
fn channel(solver: &str, motion: &str, tables: &str) -> String {
    let sides = ["ymin", "ymax", "zmin", "zmax"]
        .map(|n| format!("[boundaries.{n}]\nvelocity = \"symmetry\"\n"))
        .concat();
    format!(
        r#"[mesh]
generator = "box_3d"
nx = 10
ny = 2
nz = 2
lx = 1.0
ly = 0.2
lz = 0.2
[physics]
nu = 1e-5
rho = 1.0
{sides}[boundaries.xmin]
velocity = "fixed"
[boundaries.xmax]
velocity = "zero_gradient"
pressure = "fixed"
pressure_value = 0.0
[solver]
algorithm = "pimple"
momentum_rel_tol = 1e-12
pressure_rel_tol = 1e-12
pressure_abs_tol = 1e-16
{solver}[dynamic_mesh]
enabled = true
deformation = "smoothing"
moving_patches = ["xmin"]
fixed_patches = ["xmax"]
{motion}{tables}"#
    )
}

fn moved(solver: &str, way: &str, key: &str) -> String {
    channel(solver, &format!("displacement_expression_x = \"{way}\"\n{key}"), "")
}

fn case(text: &str) -> Case {
    let c = Case::parse_toml(text).unwrap_or_else(|d| panic!("{d:#?}"));
    assert!(c.semantic_errors().is_empty(), "{:#?}", c.semantic_errors());
    c
}

#[test]
fn r11_a_case_without_the_key_keeps_its_hash_and_text() {
    let of = |key: &str| {
        let c = case(&moved("dt = 0.01\nend_time = 0.105\n", SPEEDS_UP, key));
        (c.tree.content_hash(), c.to_toml())
    };
    let (none, plain, corrected) = (of(""), of(PLAIN), of(CORRECTED));
    assert_eq!(none, plain);
    assert!(!none.1.contains("uneven_steps"));
    assert!(corrected.1.contains(CORRECTED.trim_end()) && corrected.0 != none.0);
}

#[test]
fn r11_the_key_is_refused_where_nothing_reads_it() {
    let base = moved("dt = 0.01\nend_time = 0.1\n", SPEEDS_UP, CORRECTED);
    let rows = [
        base.replace("algorithm = \"pimple\"", "algorithm = \"compressible\""),
        format!("{base}[mesh.sliding]\nangular_velocity = 1.0\n"),
        base.replace(CORRECTED, "uneven_steps = \"other\"\n"),
    ];
    for text in &rows {
        let found = match Case::parse_toml(text) {
            Err(d) => d,
            Ok(c) => c.semantic_errors(),
        };
        assert!(found.iter().any(|d| d.path == KEY), "{found:#?}");
    }
}

/// A run to its end: per step its length, the pressure drop over `rho a` and the length between the cells, and the warnings of
/// this item.
fn run(text: &str) -> (Vec<f64>, Vec<f64>, Vec<serde_json::Value>) {
    let mut sim = Simulation::new(&case(text)).unwrap();
    let (mut dts, mut ratios, mut told) = (Vec::new(), Vec::new(), Vec::new());
    while !sim.is_done() {
        let t0 = sim.time();
        sim.step();
        assert_eq!(sim.failure(), None);
        let dt = sim.time() - t0;
        let before = *dts.last().unwrap_or(&dt);
        let a = 0.01 * TAU * TAU * (TAU * (t0 + 0.25 * (dt - before))).cos();
        let p = sim.field("p").unwrap();
        let x = sim.geom.mesh.cell_centres();
        let by = |a: &usize, b: &usize| x[*a][0].total_cmp(&x[*b][0]);
        let (i, j) = ((0..x.len()).min_by(by).unwrap(), (0..x.len()).max_by(by).unwrap());
        ratios.push((p[i] - p[j]) / (x[j][0] - x[i][0]) / a);
        dts.push(dt);
        let warnings = sim.take_runtime_warnings();
        told.extend(warnings.into_iter().filter(|w| w["kind"] == "uneven_steps"));
    }
    (dts, ratios, told)
}

#[test]
fn r12_the_false_part_is_told_once() {
    let (dts, _, told) = run(&moved(COURANT, SPEEDS_UP, ""));
    assert_eq!(told.len(), 1, "{told:#?}");
    let w = &told[0];
    let part = |i: usize| (dts[i - 1] - dts[i]) / (2.0 * dts[i]);
    let first = (1..dts.len()).find(|&i| part(i).abs() > 0.01).unwrap();
    println!("R12: {}", w["message"]);
    assert!((w["false_part"].as_f64().unwrap() - part(first)).abs() < 1e-6);
    assert!(w["message"].as_str().unwrap().contains(KEY));
    let steady = "0.05 [m/s] * t";
    for (what, text) in [
        ("corrected", moved(COURANT, SPEEDS_UP, CORRECTED)),
        ("a steady wall", moved("dt = 0.01\nend_time = 0.105\n", steady, "")),
        ("even steps", moved("dt = 0.01\nend_time = 0.1\n", SPEEDS_UP, "")),
    ] {
        assert!(run(&text).2.is_empty(), "{what}");
    }
}

#[test]
fn r13_every_step_of_a_run_with_a_courant_target() {
    // the first step starts from rest, not from the mean speed of a step before
    let worst = |key: &str| {
        let (dts, ratios, _) = run(&moved(COURANT, SPEEDS_UP, key));
        assert!(dts.len() > 10);
        ratios[1..].iter().fold(0.0f64, |m, r| m.max((r - 1.0).abs()))
    };
    let (plain, corrected) = (worst(PLAIN), worst(CORRECTED));
    println!("R13: plain {plain:.4}, corrected {corrected:.4} (limit 0.02)");
    assert!(plain > 0.05 && corrected <= 0.02);
}

/// The acceleration of a falling body in the last step, half as long as the others, over that in the step before.
/// `cells`: along the channel.
fn fall(key: &str, cells: usize) -> f64 {
    let mass = 0.04; // that of the fluid in the channel
    let body = format!(
        "motion = \"six_dof\"\n{key}[dynamic_mesh.six_dof]\nmass = {mass}\ninertia = [1.0, 1.0, 1.0]\n\
         translation_locked = [false, true, true]\ngravity = true\n[dynamic_mesh.six_dof.coupling]\nscheme = \"strong\"\n\
         relaxation = \"aitken\"\nadded_mass = {mass}\ntolerance = 1e-8\nforce_scale = 0.04\nmax_iterations = 40\n"
    );
    let solver = "dt = 0.01\nend_time = 0.105\n";
    let text = channel(solver, &body, "").replace("rho = 1.0\n", "rho = 1.0\ngravity = [1.0, 0.0, 0.0]\n");
    let text = text.replace("nx = 10\n", &format!("nx = {cells}\n"));
    let mut sim = Simulation::new(&case(&text)).unwrap();
    let (mut v, mut a) = (0.0, Vec::new());
    while !sim.is_done() {
        let t0 = sim.time();
        sim.step();
        assert_eq!(sim.failure(), None);
        let new = sim.dynamic_body().unwrap().state.v[0];
        a.push((new - v) / (sim.time() - t0));
        v = new;
    }
    assert!(sim.coupling_records().iter().all(|r| r.converged));
    a[10] / a[9]
}

#[test]
fn r14_a_body_that_falls_against_a_column_of_fluid() {
    // R14b: over two cells the wall gradient carries a quarter of the load
    for (id, cells) in [("R14", 10), ("R14b", 2)] {
        let (plain, corrected) = (fall(PLAIN, cells), fall(CORRECTED, cells));
        println!("{id}: plain {plain:.4}, corrected {corrected:.4} (limit 1 within 0.05)");
        assert!((plain - 1.0).abs() > 0.05 && (corrected - 1.0).abs() <= 0.05, "{id}");
    }
}
