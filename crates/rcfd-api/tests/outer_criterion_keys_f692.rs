//! F-692 (ADR 1388): the case keys `solver.outer_tolerance` and `solver.outer_scale_window` of the outer-iteration criterion of
//! ADR 0458 and its window (ADR 0617). B: a case read from a file gives the bits of the library call on the channel of ADR
//! 0451. O: Taylor-Green from a case text is second order in time with the key, and C its cost. H, V, R, E: hash and text,
//! refusals, restart, events. Set-ups and limits as registered in ADR 1388 before this file existed.

use rcfd_api::case::Case;
use rcfd_api::runctl::{self, RunOptions};
use rcfd_api::sim::Simulation;
use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::bc::FixedValue;
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::pimple::{PimpleSettings, PimpleSolver};
use rcfd_fv::{FvGeometry, ScalarField, VectorField};
use rcfd_io::native_mesh::{write_file, NativeMesh};
use rcfd_mesh::gen::{box_mesh, Grading};
use rcfd_mesh::Mesh;
use serde_json::Value;
use std::f64::consts::PI;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

const TOLERANCE: &str = "solver.outer_tolerance";
const WINDOW: &str = "solver.outer_scale_window";

// ---- the channel of ADR 0451 with the settings KW of ADR 0617 -----------------------------------------------------------

const H: f64 = 0.02;
const OMEGA: f64 = 2.0 * PI;
const NU: f64 = OMEGA * 1e-4;
const Q0: f64 = 1e-3 * H;
const KEYS: &str = "outer_tolerance = 1e-3\n";

/// Cells along and across, length over the height, growth of the cells along.
#[derive(Clone, Copy)]
struct Channel(usize, usize, f64, f64);
const FC: Channel = Channel(120, 40, 100.0, 21.0);
const FQ: Channel = Channel(30, 16, 20.0, 5.5);

fn mesh(c: Channel) -> Mesh {
    let grading = [Grading::Expansion(c.3), Grading::Uniform, Grading::Uniform];
    box_mesh([c.0, c.1, 1], [c.2 * H, H, H], grading).unwrap()
}

fn folder(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("rcfd-f692-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// The case of the channel with `n` steps in a period and the lines `keys` in `[solver]`.
fn channel_text(n: usize, cap: usize, keys: &str) -> String {
    let dt = 1.0 / n as f64;
    format!(
        r#"[mesh]
source = "file"
file = "channel.rcm"

[physics]
nu = {NU:?}

[boundaries.xmin]
velocity = "fixed"
velocity_expression_x = "{Q0:?} [m] * (sin({OMEGA:?} [1/s] * t) - sin({OMEGA:?} [1/s] * (t - {dt:?} [s]))) / {dt:?} [s]"

[boundaries.xmax]
velocity = "zero_gradient"
pressure = "fixed"

[boundaries.ymin]
velocity = "fixed"

[boundaries.ymax]
velocity = "fixed"

[boundaries.zmin]
velocity = "zero_gradient"

[boundaries.zmax]
velocity = "zero_gradient"

[solver]
algorithm = "pimple"
n_outer = {cap}
alpha_u = 1.0
alpha_p = 1.0
convection = "central"
momentum_rel_tol = 1e-13
momentum_max_iter = 5000
pressure_rel_tol = 1e-13
pressure_abs_tol = 1e-16
pressure_max_iter = 5000
dt = {dt:?}
end_time = 1000.0
{keys}
[solver.consistent_correctors]
enabled = true
"#
    )
}

fn load(dir: &Path) -> Case {
    Case::load(dir.join("channel.toml")).unwrap_or_else(|d| panic!("{d:#?}"))
}

/// The case and its mesh written to a folder and read from there.
fn channel(name: &str, c: Channel, n: usize, keys: &str) -> (PathBuf, Simulation) {
    channel_capped(name, c, n, 50, keys)
}

fn channel_capped(name: &str, c: Channel, n: usize, cap: usize, keys: &str) -> (PathBuf, Simulation) {
    let dir = folder(name);
    let native = NativeMesh {
        mesh: Some(mesh(c)),
        ..NativeMesh::default()
    };
    write_file(dir.join("channel.rcm"), &native).unwrap();
    std::fs::write(dir.join("channel.toml"), channel_text(n, cap, keys)).unwrap();
    let sim = Simulation::new(&load(&dir)).unwrap_or_else(|d| panic!("{d:#?}"));
    (dir, sim)
}

/// The library call: the channel as ADR 0617 builds it, with no case. `start`: the inflow before the first step (amendment 1;
/// none: at rest, as in ADR 0451).
fn library(c: Channel, start: Option<Vec3>) -> PimpleSolver {
    let mut s = PimpleSettings::piso(NU);
    s.convection = ConvScheme::Central;
    // the one setting of ADR 0617 without a case key: tol_abs of the momentum solver keeps its default
    (s.momentum_solver.tol_rel, s.momentum_solver.max_iter) = (1e-13, 5000);
    (s.pressure_solver.tol_rel, s.pressure_solver.max_iter) = (1e-13, 5000);
    s.pressure_solver.tol_abs = 1e-16;
    s.consistent.enabled = true;
    (s.consistent.periodic, s.consistent.body_force) = (start.is_some(), start.is_some());
    s.n_outer = 50;
    s.outer_pressure_tolerance = Some(1e-3);
    s.outer_scale_window = Some(18);
    s.amg_pressure = c.0 * c.1 > 2000;
    let geom = Arc::new(FvGeometry::new(Arc::new(mesh(c))).unwrap());
    let mut u = VectorField::uniform("U", &geom, vec3::ZERO);
    for name in ["ymin", "ymax"] {
        u.set_bc(&geom, name, Box::new(FixedValue::vector(vec3::ZERO))).unwrap();
    }
    if let Some(v) = start {
        u.set_bc(&geom, "xmin", Box::new(FixedValue::vector(v))).unwrap();
    }
    let mut p = ScalarField::uniform("p", &geom, 0.0);
    p.set_bc(&geom, "xmax", Box::new(FixedValue::scalar(0.0))).unwrap();
    PimpleSolver::new(geom, u, p, s)
}

fn bits(s: &PimpleSolver) -> Vec<u64> {
    let u = s.u.values.iter().flatten();
    let mut b: Vec<u64> = u.chain(&s.p.values).chain(&s.phi).map(|x| x.to_bits()).collect();
    for r in &s.outer_record {
        b.extend([r.step as u64, r.used as u64, u64::from(r.met)]);
        b.extend([r.ratio, r.first, r.scale].map(f64::to_bits));
    }
    b
}

fn differ(a: &[u64], b: &[u64]) -> usize {
    a.iter().zip(b).filter(|(x, y)| x != y).count() + a.len().abs_diff(b.len())
}

fn outer_word(s: &PimpleSolver) -> String {
    let r = &s.outer_record;
    let sum: usize = r.iter().map(|x| x.used).sum();
    let capped = r.iter().filter(|x| !x.met).count();
    let max = r.iter().map(|x| x.used).max().unwrap_or(0);
    format!(
        "outer mean {:.2}, most {max}, {capped} steps at the cap",
        sum as f64 / r.len() as f64
    )
}

/// The velocity on the inflow patch.
fn inflow(s: &PimpleSolver) -> Vec3 {
    let mesh = &s.geom.mesh;
    let face = mesh.patches().iter().find(|p| p.name == "xmin").unwrap().start;
    s.u.boundary_values(&s.geom)[face - mesh.n_internal_faces()]
}

/// The number of values in which `steps` steps of the case and of the library call differ, over every step.
fn against_the_library(name: &str, c: Channel, n: usize, steps: usize, same_start: bool) -> usize {
    let (_, mut sim) = channel(name, c, n, KEYS);
    let start = same_start.then(|| inflow(sim.pimple_solver().unwrap()));
    let mut lib = library(c, start);
    let geom = lib.geom.clone();
    let dt = 1.0 / n as f64;
    let mut wrong = 0;
    for k in 1..=steps {
        sim.step();
        assert!(sim.failure().is_none(), "{:?}", sim.failure());
        let s = sim.pimple_solver().unwrap();
        let v = inflow(s);
        let q = |m: usize| Q0 * (OMEGA * m as f64 * dt).sin();
        let want = (q(k) - q(k - 1)) / dt;
        assert!((v[0] - want).abs() <= 1e-9 * Q0 * OMEGA, "step {k}: {v:?}, {want}");
        lib.u.set_bc(&geom, "xmin", Box::new(FixedValue::vector(v))).unwrap();
        lib.step(dt);
        wrong += differ(&bits(s), &bits(&lib));
    }
    println!("{name}: {steps} steps, {wrong} values differ; {}", outer_word(&lib));
    wrong
}

/// B1c (amendment 1).
#[test]
fn b1_the_case_file_gives_the_bits_of_the_library_call() {
    assert_eq!(against_the_library("b1", FQ, 16, 96, true), 0);
}

#[test]
#[ignore = "known miss, ADR 1388 amendment 1 (a defect of the set-up): 379701 values differ, the library run starts with the inflow at rest and the case with that of t = 0"]
fn b1_from_an_inflow_at_rest_known_miss() {
    assert_eq!(against_the_library("b1-rest", FQ, 16, 96, false), 0);
}

/// B2c (amendment 1).
#[test]
#[ignore = "record of ADR 1388, run once: the channel of ADR 0451 at its three levels, one period each (minutes)"]
fn b2_the_full_channel_record() {
    let wrong = [25, 50, 100].map(|n| against_the_library(&format!("b2-{n}"), FC, n, n, true));
    assert_eq!(wrong, [0; 3]);
}

#[test]
fn b3_both_keys_act() {
    let run = |name: &str, keys: &str| {
        let (_, mut sim) = channel(name, FQ, 16, keys);
        for _ in 0..32 {
            sim.step();
        }
        let s = sim.pimple_solver().unwrap();
        assert_eq!(s.outer_record.is_empty(), keys.is_empty());
        bits(s)
    };
    let with = run("b3-with", KEYS);
    let without = run("b3-without", "");
    let one = run("b3-one", &format!("{KEYS}outer_scale_window = 1\n"));
    println!(
        "B3: without {}, window 1 {}",
        differ(&with, &without),
        differ(&with, &one)
    );
    let fields = without.len();
    assert!(differ(&with[..fields], &without) > 0 && differ(&with[..fields], &one[..fields]) > 0);
}

// ---- Taylor-Green -------------------------------------------------------------------------------------------------------

const SETTLED: &str = "n_outer = 50\nouter_tolerance = 1e-8";
const CONSISTENT: &str = "[solver.rhie_chow]\nstep_consistent = true";

/// Taylor-Green to `t = 1`; `exact`: with the exact pressure of the mesh's cells at the start, which a case cannot give.
fn vortex(n: usize, outer: &str, tables: &str, dt: f64, exact: bool) -> Simulation {
    let side = 2.0 * PI;
    let text = format!(
        r#"[mesh]
generator = "box_2d"
nx = {n}
ny = {n}
lx = {side:?}
ly = {side:?}
periodic_x = true
periodic_y = true

[physics]
nu = 0.1

[initial]
velocity_expression_x = "1 [m/s] * sin(x / 1 [m]) * cos(y / 1 [m])"
velocity_expression_y = "-1 [m/s] * cos(x / 1 [m]) * sin(y / 1 [m])"

[solver]
algorithm = "pimple"
time_scheme = "bdf2"
convection = "linear_upwind"
alpha_u = 1.0
alpha_p = 1.0
momentum_rel_tol = 1e-12
momentum_max_iter = 5000
pressure_rel_tol = 1e-12
pressure_max_iter = 5000
dt = {dt:?}
end_time = 1.0
{outer}
{tables}
"#
    );
    let case = Case::parse_toml(&text).unwrap_or_else(|d| panic!("{d:#?}\n{text}"));
    let mut sim = Simulation::new(&case).unwrap_or_else(|d| panic!("{d:#?}"));
    if exact {
        let s = sim.pimple_solver_mut().unwrap();
        let p = |x: Vec3| 0.25 * ((2.0 * x[0]).cos() + (2.0 * x[1]).cos());
        s.p.values = s.geom.mesh.cell_centres().iter().map(|&x| p(x)).collect();
    }
    for _ in 0..(1.0 / dt).round() as usize {
        sim.step();
        assert!(sim.failure().is_none(), "{:?}", sim.failure());
    }
    assert!((sim.pimple_solver().unwrap().time - 1.0).abs() < 1e-9);
    sim
}

/// The order `log2(d2/d3)` of the velocity; NaN if a step ended at the cap.
fn order(n: usize, outer: &str, tables: &str) -> f64 {
    order_from(n, outer, tables, false)
}

fn order_from(n: usize, outer: &str, tables: &str, exact: bool) -> f64 {
    let runs = [0.1, 0.05, 0.025, 0.0125].map(|dt| vortex(n, outer, tables, dt, exact));
    let v = |i: usize| -> &[Vec3] { &runs[i].velocity().values };
    let d = [0, 1, 2].map(|i| {
        let (mut top, mut size) = (0.0, 0.0);
        for (a, b) in v(i).iter().flatten().zip(v(i + 1).iter().flatten()) {
            top += (a - b).powi(2);
            size += b * b;
        }
        (top / size).sqrt()
    });
    let p = (d[1] / d[2]).log2();
    let words = runs.each_ref().map(|s| {
        s.outer_summary().map_or("-".into(), |o| {
            let mean = o["mean"].as_f64().unwrap();
            format!("{mean:.2}/{}/{}", o["max"], o["at_cap"])
        })
    });
    if outer.contains("outer_tolerance") {
        // amendment 2: without the tolerance the run would make all n_outer iterations, which is as settled
        assert!(
            runs.iter().all(|s| s.outer_summary().is_some()),
            "the tolerance does not act"
        );
    }
    let capped = runs
        .iter()
        .any(|s| s.outer_summary().is_some_and(|o| o["at_cap"].as_u64() != Some(0)));
    println!(
        "TG {n} [{}] {}{}: d {:.3e} {:.3e} {:.3e}, order {:.3} {p:.3}; outer mean/most/at the cap at each dt {words:?}",
        outer.replace('\n', ", "),
        if tables.is_empty() {
            "default flux"
        } else {
            "step_consistent"
        },
        if exact { ", exact start pressure" } else { "" },
        d[0],
        d[1],
        d[2],
        (d[0] / d[1]).log2(),
    );
    if capped {
        f64::NAN
    } else {
        p
    }
}

#[test]
fn o_taylor_green_from_a_case_is_second_order_in_time() {
    let settled = [16, 32].map(|n| order(n, SETTLED, CONSISTENT));
    let flux = order(16, SETTLED, "");
    println!("O1 {settled:?} (at least 1.9), O2 {flux:.3} (below 1.9)");
    assert!(settled.iter().all(|p| *p >= 1.9), "O1 {settled:?}");
    assert!(flux < 1.9, "O2 {flux}");
}

/// O1c, O3c (amendment 1).
#[test]
fn o_one_outer_iteration_is_not_second_order() {
    let settled = order_from(32, SETTLED, CONSISTENT, true);
    let once = order_from(32, "", CONSISTENT, true);
    println!("O1c {settled:.3} (at least 1.9), O3c {once:.3} (below 1.9)");
    assert!(settled >= 1.9 && once < 1.9, "{settled}, {once}");
}

#[test]
#[ignore = "known miss, ADR 1388 amendment 1: order 2.562 against below 1.9; the error of the start with the pressure 0 hides the one looked for"]
fn o3_one_outer_iteration_from_the_start_of_a_case_known_miss() {
    let once = order(32, "", CONSISTENT);
    assert!(once < 1.9, "O3 {once}");
}

#[test]
#[ignore = "record of ADR 1388, run once: order and outer iterations of Taylor-Green at five tolerances (a minute)"]
fn c_the_cost_record() {
    for n in [16, 32] {
        for outer in ["n_outer = 1", "n_outer = 2"] {
            order(n, outer, CONSISTENT);
        }
        for tol in ["1e-2", "1e-3", "1e-4", "1e-6", "1e-8"] {
            order(n, &format!("n_outer = 50\nouter_tolerance = {tol}"), CONSISTENT);
        }
    }
}

// ---- hash and text, refusals, restart, events ---------------------------------------------------------------------------

/// A small case with the lines `solver` of `[solver]` and further tables.
fn small(solver: &str, tables: &str) -> String {
    format!("[mesh]\ngenerator = \"box_2d\"\nnx = 4\nny = 4\n[solver]\n{solver}\n{tables}")
}

const PIMPLE: &str = "algorithm = \"pimple\"\nn_outer = 10\n";

#[test]
fn h_the_defaults_stay_out_of_the_hash_and_the_text() {
    let of = |keys: &str| {
        let c = Case::parse_toml(&small(&format!("{PIMPLE}{keys}"), "")).unwrap_or_else(|d| panic!("{d:#?}"));
        (c.tree.content_hash(), c.to_toml())
    };
    let without = of("");
    // amendment 2: the hash of this text by the code of a018fda6e, before the keys; ADR 1386: with the corrected component diagonal
    assert_eq!(without.0, 17281688529199541600);
    assert!(!without.1.contains("outer_tolerance") && !without.1.contains("outer_scale_window"));
    assert!(of("outer_tolerance = 0.0\nouter_scale_window = 18") == without);
    let tolerance = of("outer_tolerance = 1e-3");
    let both = of("outer_tolerance = 1e-3\nouter_scale_window = 5");
    assert!(tolerance.0 != without.0 && both.0 != without.0 && both.0 != tolerance.0);
    for (hash, text) in [tolerance, both] {
        assert_eq!(Case::parse_toml(&text).unwrap().tree.content_hash(), hash, "{text}");
    }
}

#[test]
fn v_the_refusals_at_the_keys() {
    let tol = "outer_tolerance = 1e-3\n";
    let with = |alg: &str| format!("algorithm = \"{alg}\"\nn_outer = 10\n{tol}");
    let on = |tables: &str| small(&with("pimple"), tables);
    let implicit = |more: &str| {
        format!(
            "[mesh]\ngenerator = \"annulus_3d_cylindrical_interface\"\n[mesh.sliding]\nmotion = \"rotor\"\n[solver]\n{}{more}\n[motions.rotor]\nkind = \"solved\"\nregion = \"rotor\"\naxis = [0.0, 0.0, 1.0]\ninertia = 1.0\n[motions.rotor.coupling]\nscheme = \"implicit\"\n",
            with("pimple")
        )
    };
    let rows = [
        ("piso", small(&with("piso"), ""), TOLERANCE),
        ("simple", small(&with("simple"), ""), TOLERANCE),
        ("compressible", small(&with("compressible"), ""), TOLERANCE),
        ("variable density", on("[fluid]\ndensity = \"ideal_gas\"\n"), TOLERANCE),
        ("VOF", on("[multiphase]\nenabled = true\n"), TOLERANCE),
        ("overset", on("[mesh.overset]\n"), TOLERANCE),
        (
            "one outer iteration",
            small(&format!("algorithm = \"pimple\"\n{tol}"), ""),
            TOLERANCE,
        ),
        ("-0.1", small(&format!("{PIMPLE}outer_tolerance = -0.1"), ""), TOLERANCE),
        ("1.5", small(&format!("{PIMPLE}outer_tolerance = 1.5"), ""), TOLERANCE),
        (
            "window 0",
            small(&format!("{PIMPLE}{tol}outer_scale_window = 0"), ""),
            WINDOW,
        ),
        (
            "window alone",
            small(&format!("{PIMPLE}outer_scale_window = 5"), ""),
            WINDOW,
        ),
        ("implicit rotation", implicit(""), WINDOW),
    ];
    let found = |text: &str| match Case::parse_toml(text) {
        Ok(c) => c.semantic_errors(),
        Err(d) => d,
    };
    for (what, text, key) in &rows {
        let d = found(text);
        let hit = d.iter().find(|x| x.path == *key);
        println!(
            "V {what}: {}",
            hit.unwrap_or_else(|| panic!("{what}: nothing at {key}: {d:#?}"))
        );
    }
    for clean in [small(&with("pimple"), ""), implicit("outer_scale_window = 1")] {
        let d = found(&clean);
        assert!(!d.iter().any(|x| x.path == TOLERANCE || x.path == WINDOW), "{d:#?}");
    }
}

#[test]
fn r_a_restart_goes_on_with_the_window() {
    let (dir, mut whole) = channel("r", FQ, 16, KEYS);
    for _ in 0..10 {
        whole.step();
    }
    let file = dir.join("at10.rcfd");
    whole.save_restart(&file).unwrap();
    let mut resumed = Simulation::new(&load(&dir)).unwrap();
    resumed.load_restart(&file).unwrap();
    for _ in 10..24 {
        whole.step();
        resumed.step();
    }
    let (a, b) = (whole.pimple_solver().unwrap(), resumed.pimple_solver().unwrap());
    assert_eq!(b.outer_record.len(), 14);
    assert!(a.outer_record[10..] == b.outer_record[..], "R: the records differ");
    let fields = a.u.values.len() * 3 + a.p.values.len() + a.phi.len();
    let wrong = differ(&bits(a)[..fields], &bits(b)[..fields]);
    println!("R: {wrong} of {fields} values differ");
    assert_eq!(wrong, 0);
    // R0: a run without the key writes no section
    let (dir, mut plain) = channel("r0", FQ, 16, "");
    plain.step();
    let of = |file: &Path| {
        rcfd_io::container::Container::read_file(file)
            .unwrap()
            .get("outer_firsts")
            .is_some()
    };
    plain.save_restart(&dir.join("plain.rcfd")).unwrap();
    assert!(of(&file) && !of(&dir.join("plain.rcfd")));
}

#[test]
fn e_the_events_carry_the_counts() {
    let run = |name: &str, cap: usize, keys: &str| {
        let (_, sim) = channel_capped(name, FQ, 16, cap, keys);
        let sim = Mutex::new(sim);
        let opts = RunOptions {
            max_steps: Some(8),
            status_every: 1,
            ..RunOptions::default()
        };
        let mut events: Vec<Value> = Vec::new();
        runctl::drive(&sim, &opts, &|| false, &mut |e| events.push(e.clone()));
        let of = |kind: &str| -> Vec<Value> { events.iter().filter(|e| e["event"] == kind).cloned().collect() };
        let record = sim.lock().unwrap().pimple_solver().unwrap().outer_record.clone();
        (of("iteration"), of("finish").remove(0), record)
    };
    let (steps, finish, record) = run("e-with", 50, KEYS);
    assert_eq!((steps.len(), record.len()), (8, 8));
    for (e, r) in steps.iter().zip(&record) {
        assert_eq!(e["outer_iterations"], r.used, "{e}");
        assert_eq!(e["outer_cap"], !r.met, "{e}");
    }
    let s = &finish["outer_iterations"];
    println!("E: {s}");
    let sum: usize = record.iter().map(|r| r.used).sum();
    assert_eq!(s["steps"], 8);
    assert_eq!(s["mean"], sum as f64 / 8.0);
    assert_eq!(s["max"], record.iter().map(|r| r.used).max().unwrap());
    assert_eq!(s["at_cap"], 0);
    // a cap that is too low for the tolerance: every step says so
    let (steps, finish, _) = run("e-cap", 3, KEYS);
    assert!(steps
        .iter()
        .all(|e| e["outer_cap"] == true && e["outer_iterations"] == 3));
    assert_eq!(finish["outer_iterations"]["at_cap"], 8);
    let (steps, finish, _) = run("e-without", 50, "");
    let absent = |e: &Value| e.get("outer_iterations").is_none() && e.get("outer_cap").is_none();
    assert!(steps.iter().all(absent) && absent(&finish));
}
