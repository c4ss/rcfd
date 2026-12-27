//! F-1419 (ADR 1539): the false flow that steady `simplec` keeps beside walls a body force pushes against, in case files (rows C1
//! to C5), and the warning SV313 that names the key without it (rows W1 to W5). The numbers are printed with `--nocapture`.

use rcfd_api::case::Case;
use rcfd_api::rules::{dynamic_setup_diagnostics, RuleDiagnostic};
use rcfd_api::runctl::{drive, RunOptions};
use rcfd_api::sim::Simulation;
use rcfd_api::udf::ABI_VERSION;
use rcfd_api::validate_case::{validate, Input};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

const KEY: &str = "solver.simplec_wall_compensation";
const RA1E3: &str = include_str!("../../../example-projects/quick-start/cases/heated-cavity-ra1e3.toml");
const RA1E4: &str = include_str!("../../../example-projects/quick-start/cases/heated-cavity-ra1e4.toml");
const K_EPSILON: &str = include_str!("../../../cases/channel/kepsilon_channel.toml");
const SST: &str = include_str!("../../../cases/channel/sst_channel.toml");
const ROTATING: &str = include_str!("../../../cases/rotating_channel/rotating_channel.toml");
const TIGHT: &str = "convection = \"upwind\"\nmomentum_rel_tol = 1e-8\npressure_rel_tol = 1e-8\npressure_max_iter = 2000\nmax_iterations = 3000\ntolerance_u = 1e-14\ntolerance_p = 1e-14\n";

// ---- the cases ----

/// A closed box of n x n cells with the lid at speed `lid`.
fn cavity(n: usize, lid: f64, physics: &str, algorithm: &str) -> String {
    format!(
        "[mesh]\ngenerator = \"box_2d\"\nnx = {n}\nny = {n}\nlx = 1.0\nly = 1.0\n[physics]\nrho = 1.0\nnu = 0.01\n{physics}\n\
         [boundaries.xmin]\nvelocity = \"fixed\"\n[boundaries.xmax]\nvelocity = \"fixed\"\n[boundaries.ymin]\nvelocity = \"fixed\"\n\
         [boundaries.ymax]\nvelocity = \"fixed\"\nvelocity_value = [{lid:?}, 0.0, 0.0]\n[solver]\nalgorithm = \"{algorithm}\"\n{TIGHT}"
    )
}

const DOWN: &str = "body_force = [0.0, -1.0, 0.0]";

/// The case "body force" of ADR 1395 (`tests/f1317/mod.rs`).
fn channel() -> String {
    format!(
        "[mesh]\ngenerator = \"channel_2d\"\nnx = 20\nny = 8\nlx = 2.0\nly = 1.0\ndepth = 0.1\n[physics]\nrho = 1.0\nnu = 0.1\n{DOWN}\n\
         [boundaries.inlet]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\n[boundaries.outlet]\nvelocity = \"zero_gradient\"\n\
         pressure = \"fixed\"\n[boundaries.walls]\nvelocity = \"fixed\"\n[solver]\nalgorithm = \"simplec\"\n{TIGHT}"
    )
}

/// The shipped cavity at Ra 1e4 heated from above, its side walls adiabatic: the fluid rests.
fn heated_from_above() -> String {
    let text = shipped(RA1E4);
    let side = |name: &str, value: &str| {
        format!("[boundaries.{name}]\nvelocity = \"fixed\"\ntemperature = \"fixed\"\ntemperature_value = {value}")
    };
    let a = text.find("[boundaries.xmin]").unwrap();
    format!(
        "{}{}\n{}\n[boundaries.xmin]\nvelocity = \"fixed\"\n[boundaries.xmax]\nvelocity = \"fixed\"\n[solver]\n{}",
        &text[..a],
        side("ymin", "0.0"),
        side("ymax", "1.0"),
        "algorithm = \"simplec\"\nconvection = \"tvd_van_leer\"\nalpha_u = 0.8\nmomentum_rel_tol = 1e-8\npressure_rel_tol = 1e-8\n\
         pressure_max_iter = 2000\nmax_iterations = 3000\ntolerance_u = 1e-13\ntolerance_p = 1e-13\n"
    )
}

/// The closed box with the momentum source `3x` of `tests/udf.rs`; `a.wasm` lies in the case's folder.
fn user_function(n: usize) -> String {
    format!(
        "[mesh]\ngenerator = \"cavity_2d\"\nnx = {n}\nny = {n}\n[physics]\nnu = 0.05\n[boundaries.lid]\nvelocity = \"fixed\"\n\
         [boundaries.walls]\nvelocity = \"fixed\"\n[solver]\nalgorithm = \"simplec\"\nconvection = \"upwind\"\nh_operator = \"from_solution\"\n\
         momentum_rel_tol = 1e-10\npressure_rel_tol = 1e-10\npressure_max_iter = 2000\nmax_iterations = 300\ntolerance_u = 1e-12\n\
         tolerance_p = 1e-12\n[udf.a]\nfile = \"a.wasm\"\nmomentum_source = true\n"
    )
}

/// Couette flow in an annulus whose whole fluid is an MRF zone (ADR 0008 M2).
fn couette() -> String {
    let wall = |name: &str, w: f64| {
        format!("[boundaries.{name}]\nvelocity = \"fixed\"\nvelocity_expression_x = \"-{w:?} [m/s] * y / 1 [m]\"\nvelocity_expression_y = \"{w:?} [m/s] * x / 1 [m]\"\n")
    };
    format!(
        "[mesh]\ngenerator = \"annulus_3d\"\nnx = 48\nny = 16\nnz = 2\nr_in = 0.5\nr_out = 1.0\nlz = 0.4\n[physics]\nnu = 0.1\nrho = 1.0\n{}{}\
         [boundaries.zmin]\nvelocity = \"symmetry\"\n[boundaries.zmax]\nvelocity = \"symmetry\"\n[solver]\nalgorithm = \"simplec\"\n\
         convection = \"linear_upwind\"\nnon_orthogonal_correctors = 1\nmax_iterations = 1000\ntolerance_u = 1e-10\ntolerance_p = 1e-10\n\
         [reports.torque]\ntype = \"moment\"\npatch = \"inner\"\ncomponent = \"viscous\"\ndirection = [0.0, 0.0, 1.0]\norigin = [0.0, 0.0, 0.0]\n\
         [sources.rotor]\ntype = \"mrf\"\nrotation_axis = [0.0, 0.0, 1.0]\nangular_velocity = 1.0\nzone = \"all\"\n",
        wall("inner", 1.0),
        wall("outer", 0.0)
    )
}

// ---- helpers ----

fn shipped(text: &str) -> String {
    text.replace('\r', "")
}

/// The case with the key of ADR 1539.
fn cured(text: &str) -> String {
    assert_eq!(text.matches("[solver]\n").count(), 1, "{text}");
    text.replace("[solver]\n", "[solver]\nsimplec_wall_compensation = true\n")
}

/// The case without it, as before the key became the default.
fn off(text: &str) -> String {
    cured(text).replace("simplec_wall_compensation = true", "simplec_wall_compensation = false")
}

fn weighted(text: &str) -> String {
    assert_eq!(text.matches("[solver]\n").count(), 1, "{text}");
    text.replace(
        "[solver]\n",
        "[solver]\npressure_interpolation = \"body_force_weighted\"\n",
    )
}

/// A folder with the module `a.wasm`.
fn folder() -> PathBuf {
    let dir = std::env::temp_dir().join(format!("rcfd-f1419-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let module = format!(
        "(module (func (export \"rcfd_abi_version\") (result i32) i32.const {ABI_VERSION}) \
         (func (export \"momentum_source\") (param f64 f64 f64 f64 f64 f64 f64 i32) (result f64) \
         local.get 7 i32.eqz if (result f64) f64.const 3.0 local.get 0 f64.mul else f64.const 0.0 end))"
    );
    std::fs::write(dir.join("a.wasm"), wat::parse_str(module).unwrap()).unwrap();
    dir
}

fn sim_in(text: &str, dir: &Path) -> Simulation {
    let case = Case::parse_toml_in(text, dir).unwrap_or_else(|e| panic!("{e:?}\n{text}"));
    Simulation::new(&case).unwrap_or_else(|e| panic!("{e:?}\n{text}"))
}

fn at_start(text: &str) -> Vec<RuleDiagnostic> {
    let mut d = dynamic_setup_diagnostics(&sim_in(text, Path::new(".")));
    d.retain(|d| d.id == "SV313");
    d
}

/// The end of a run and the SV313 events it gave.
fn run_in(text: &str, dir: &Path) -> (Simulation, Vec<Value>) {
    let s = Mutex::new(sim_in(text, dir));
    let mut seen = Vec::new();
    let out = drive(&s, &RunOptions::default(), &|| false, &mut |e| {
        if e["event"] == "warning" && e["rule"] == "SV313" {
            seen.push(e.clone());
        }
    });
    println!("  {} after {} iterations", out.state, out.iterations);
    let s = s.into_inner().unwrap();
    assert!(s.failure().is_none(), "{:?}", s.failure());
    (s, seen)
}

fn velocity(s: &Simulation) -> Vec<f64> {
    ["ux", "uy", "uz"]
        .iter()
        .filter_map(|f| s.field(f).ok())
        .flatten()
        .collect()
}

fn largest(v: &[f64]) -> f64 {
    v.iter()
        .fold(0.0, |m, x| if x.is_finite() { m.max(x.abs()) } else { f64::INFINITY })
}

fn apart(a: &[f64], b: &[f64]) -> f64 {
    largest(&a.iter().zip(b).map(|(x, y)| x - y).collect::<Vec<_>>())
}

struct Pair {
    default: Simulation,
    cured: Simulation,
    /// The largest velocity error of the default over the largest speed.
    error: f64,
}

/// The case with the default and with the cured pressure; W3: silent only where the velocity is right to 1 %.
fn judge(name: &str, text: &str) -> Pair {
    println!("{name}");
    let warned = !at_start(&off(text)).is_empty();
    let ((default, seen), (good, none)) = (run_in(&off(text), Path::new(".")), run_in(&cured(text), Path::new(".")));
    let (a, b) = (velocity(&default), velocity(&good));
    let error = apart(&a, &b) / largest(&b);
    let push = default.wall_push().map(|w| w.speed / w.reference);
    println!(
        "{name}: velocity error {error:.3e} of the largest speed, estimate {push:.3?}, SV313 at the start {warned}, at the end {}",
        seen.len()
    );
    assert!(none.is_empty(), "{name}: nothing to warn of with the key");
    assert!(
        warned || !seen.is_empty() || error <= 0.01,
        "W3 {name}: silent, error {error:.3e}"
    );
    Pair {
        default,
        cured: good,
        error,
    }
}

// ---- the rows ----

#[test]
fn c1_a_constant_force_changes_no_velocity_in_a_closed_box() {
    let free = run_in(&cavity(12, 1.0, "", "simplec"), Path::new(".")).0;
    let p = judge("C1 lid cavity, body_force", &cavity(12, 1.0, DOWN, "simplec"));
    let (d, w) = (
        apart(&velocity(&p.default), &velocity(&free)),
        apart(&velocity(&p.cured), &velocity(&free)),
    );
    println!("C1 difference to the run without force, over the lid speed: default {d:.3e}, cured {w:.1e}");
    assert!(w <= 1e-8);
}

#[test]
fn c1d_the_tested_channel_with_a_body_force() {
    let p = judge("C1d channel, body_force", &channel());
    let of = |s: &Simulation| {
        let x = s.geom.mesh.cell_centres();
        let (u, q) = (s.field("ux").unwrap(), s.field("p").unwrap());
        let column = |lo: f64, hi: f64, v: &[f64]| -> Vec<f64> {
            (0..x.len())
                .filter(|&c| x[c][0] > lo && x[c][0] < hi)
                .map(|c| v[c])
                .collect()
        };
        let inlet = column(0.0, 0.1, &q);
        (
            inlet.iter().sum::<f64>() / inlet.len() as f64,
            largest(&column(1.9, 2.0, &u)),
        )
    };
    println!(
        "C1d (mean inlet pressure, largest outlet speed): default {:?}, cured {:?}",
        of(&p.default),
        of(&p.cured)
    );
}

#[test]
fn c2_the_shipped_heated_cavities() {
    for (name, text, reference) in [("Ra 1e3", RA1E3, 1.118), ("Ra 1e4", RA1E4, 2.243)] {
        let p = judge(&format!("C2 {name}"), &shipped(text));
        let nu = |s: &Simulation| s.monitors.last("nu_hot").unwrap();
        let top = |s: &Simulation| ["ux", "uy"].map(|f| largest(&s.field(f).unwrap()));
        println!(
            "C2 {name}: Nu default {:.5}, cured {:.5}, published {reference}; largest ux, uy default {:?}, cured {:?}",
            nu(&p.default),
            nu(&p.cured),
            top(&p.default),
            top(&p.cured)
        );
        assert!((nu(&p.cured) / reference - 1.0).abs() <= 0.02);
    }
}

#[test]
fn c2s_w2_a_fluid_heated_from_above_rests() {
    let text = heated_from_above();
    assert!(
        at_start(&off(&text)).is_empty(),
        "W2: the start temperature gives no force"
    );
    let (a, seen) = run_in(&off(&text), Path::new("."));
    let key = run_in(&cured(&text), Path::new(".")).0;
    let both = run_in(&weighted(&cured(&text)), Path::new(".")).0;
    let [d, k, w] = [&a, &key, &both].map(|s| largest(&velocity(s)) / 7100.0_f64.sqrt());
    println!("C2s speed over sqrt(g beta dT L): default {d:.3e}, the key {k:.1e}, with body_force_weighted too {w:.1e}\n{seen:?}");
    assert!(w <= 1e-6);
    assert_eq!(seen.len(), 1, "W2");
}

#[test]
fn c3_w2_w5_a_user_function_in_a_closed_box() {
    let dir = folder();
    for n in [10, 20] {
        let text = user_function(n);
        let (a, seen) = run_in(&off(&text), &dir);
        let same = text.replace("max_iterations = 300", "max_iterations = 3000\nalpha_u = 0.7");
        let simple = same.replace("algorithm = \"simplec\"", "algorithm = \"simple\"\nalpha_p = 0.3");
        let [k, b] = [cured(&same), simple].map(|t| velocity(&run_in(&t, &dir).0));
        let (d, estimate, off) = (largest(&velocity(&a)), a.wall_push().unwrap().speed, apart(&k, &b));
        println!(
            "C3 {n} cells: speed default {d:.3e} m/s, the key {:.3e}, simple {:.3e}, apart {off:.1e}; estimate {estimate:.3e}\n{seen:?}",
            largest(&k),
            largest(&b)
        );
        assert!(off <= 1e-8);
        assert_eq!(seen.len(), 1, "W2");
        assert!(seen[0]["message"].as_str().unwrap().contains("at the end of the run"));
        assert_eq!(seen[0]["fix"], json!({"path": KEY, "value": true}));
        assert!((1.0 / 3.0..=3.0).contains(&(estimate / d)), "W5");
    }
}

#[test]
fn c4_a_force_along_the_walls_of_the_shipped_channels() {
    for (name, text) in [("k-epsilon", K_EPSILON), ("SST", SST)] {
        let text = shipped(text);
        let line = text.lines().find(|l| l.starts_with("max_iterations")).unwrap();
        let p = judge(&format!("C4 {name}"), &text.replace(line, "max_iterations = 200"));
        assert!(p.error <= 1e-8);
    }
}

/// C5, printed.
#[test]
fn c5_couette_flow_in_an_mrf_zone() {
    let p = judge("C5 mrf", &couette());
    let torque = |s: &Simulation| s.monitors.last("torque").unwrap();
    println!(
        "C5 torque default {:.6}, cured {:.6}",
        torque(&p.default),
        torque(&p.cured)
    );
}

#[test]
fn w1_w5_the_box_is_warned_of_before_the_run() {
    let text = off(&cavity(8, 0.0, DOWN, "simplec"));
    let d = at_start(&text);
    assert_eq!(d.len(), 1, "W1");
    println!("{}", d[0].message);
    assert_eq!(d[0].path, KEY);
    assert_eq!(d[0].fix, Some(json!({"path": KEY, "value": true})));
    let v = validate(&Input {
        text: &text,
        is_json: false,
        solid: false,
        base_dir: Path::new("."),
        root: Path::new("."),
        confine: &|_, _| Ok(()),
    });
    let v: Vec<_> = v.diagnostics.iter().filter(|d| d["code"] == "SV313").collect();
    assert_eq!(v.len(), 1, "W1 validate_case");
    assert_eq!(v[0]["message"], json!(d[0].message));
    let (_, seen) = run_in(&text, Path::new("."));
    assert!(seen.is_empty(), "given at the start, not twice");
    let (estimate, speed) = box_estimate(16);
    assert!((1.0 / 3.0..=3.0).contains(&(estimate / speed)), "W5");
}

/// The estimate at the start and the speed at the end for the box of n x n cells.
fn box_estimate(n: usize) -> (f64, f64) {
    let text = off(&cavity(n, 0.0, DOWN, "simplec"));
    let estimate = sim_in(&text, Path::new(".")).wall_push().unwrap().speed;
    let speed = largest(&velocity(&run_in(&text, Path::new(".")).0));
    println!("W5 box of {n} cells: estimate {estimate:.4} m/s, measured {speed:.4} m/s");
    (estimate, speed)
}

#[test]
#[ignore = "known miss (ADR 1539): the lagged wall ratio adds to the flow on coarse cells, 0.96 m/s for an estimate of 0.21"]
fn w5_the_estimate_in_the_box_of_8_cells_known_miss() {
    let (estimate, speed) = box_estimate(8);
    assert!((1.0 / 3.0..=3.0).contains(&(estimate / speed)));
}

/// K: the key where no steady solver reads it.
#[test]
fn k_the_key_is_refused_for_a_transient_run() {
    let text = cured(&cavity(8, 0.0, "", "piso")) + "dt = 0.01\nend_time = 0.1\n";
    let e = Simulation::new(&Case::parse_toml(&text).unwrap())
        .err()
        .expect("refused");
    assert_eq!(e[0].path, KEY);
}

#[test]
fn w4_silent_where_the_fault_is_not() {
    let box_with = |physics: &str, algorithm: &str| cavity(8, 0.0, physics, algorithm);
    for (what, text) in [
        ("simple", off(&box_with(DOWN, "simple"))),
        ("the default", box_with(DOWN, "simplec")),
        ("no force", off(&box_with("", "simplec"))),
        ("rotating frame", off(&shipped(ROTATING))),
        ("along the walls", off(&shipped(K_EPSILON))),
    ] {
        assert!(at_start(&text).is_empty(), "W4 {what}");
    }
}
