//! ADR 1484 (F-1384), row K1: the case key `turbulence.sa.destruction`. At its default a case keeps its hash, its text and every
//! bit of its fields; `newton` reaches the model and gives the same solution; another model refuses it. Row C7, ignored: the
//! aerofoil of ADR 1027 with both forms. Its mesh is built by `python scripts/w49d_aoa_sweep_fixed.py mesh <rcfd> <work>`, and
//! `F1384_MESH_DIR` names the folder that holds `M1w-far500`.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;

const KEY: &str = "turbulence.sa.destruction";

/// A steady channel with SA; `sa` is the text after `[turbulence]`.
fn channel_text(model: &str, sa: &str, iterations: usize) -> String {
    format!(
        r#"[mesh]
generator = "box_2d"
nx = 12
ny = 16
lx = 4.0
ly = 1.0
[physics]
nu = 1e-4
[initial]
velocity = [1.0, 0.0, 0.0]
[boundaries.xmin]
velocity = "fixed"
velocity_value = [1.0, 0.0, 0.0]
turbulence = "inlet"
[boundaries.xmax]
velocity = "zero_gradient"
pressure = "fixed"
[boundaries.ymin]
velocity = "fixed"
turbulence = "wall"
[boundaries.ymax]
velocity = "fixed"
turbulence = "wall"
[solver]
algorithm = "simplec"
max_iterations = {iterations}
tolerance_u = 1e-11
tolerance_p = 1e-11
[turbulence]
model = "{model}"
{sa}"#
    )
}

fn channel(model: &str, sa: &str, iterations: usize) -> Case {
    Case::parse_toml(&channel_text(model, sa, iterations)).unwrap_or_else(|e| panic!("{e:?}"))
}

fn sa(value: &str) -> String {
    if value.is_empty() {
        String::new()
    } else {
        format!("[turbulence.sa]\ndestruction = \"{value}\"\n")
    }
}

/// nuTilda after `n` iterations.
fn nutilda(value: &str, n: usize) -> Vec<f64> {
    let case = channel("spalart_allmaras", &sa(value), n);
    assert!(case.semantic_errors().is_empty(), "{:?}", case.semantic_errors());
    let mut s = Simulation::new(&case).unwrap_or_else(|e| panic!("{e:?}"));
    s.run(n);
    s.field("nuTilda").unwrap()
}

fn largest(a: &[f64], b: &[f64]) -> f64 {
    let top = b.iter().fold(0.0f64, |m, v| m.max(v.abs()));
    a.iter().zip(b).map(|(a, b)| (a - b).abs()).fold(0.0, f64::max) / top
}

#[test]
fn k1_hash_and_text_at_the_default() {
    let of = |v: &str| channel("spalart_allmaras", &sa(v), 5);
    let (none, lagged, newton) = (of(""), of("lagged"), of("newton"));
    assert_eq!(none.tree.content_hash(), lagged.tree.content_hash());
    assert_eq!(none.to_toml(), lagged.to_toml());
    assert!(!none.to_toml().contains("destruction"));
    assert_ne!(none.tree.content_hash(), newton.tree.content_hash());
    let read = Case::parse_toml(&newton.to_toml()).unwrap();
    assert_eq!(read.tree.get(KEY).unwrap(), serde_json::json!("newton"));
}

#[test]
fn k1_the_key_reaches_the_model_and_keeps_the_solution() {
    let bits = |v: &[f64]| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
    let (none, lagged, newton) = (nutilda("", 5), nutilda("lagged", 5), nutilda("newton", 5));
    assert_eq!(bits(&none), bits(&lagged));
    let early = largest(&newton, &none);
    let old = nutilda("", 4000);
    let settled = largest(&nutilda("", 3000), &old);
    let end = largest(&nutilda("newton", 4000), &old);
    println!(
        "K1: difference after 5 iterations {early:.2e}, after 4000 {end:.2e}; lagged from 3000 to 4000 {settled:.2e}"
    );
    assert!(early > 1e-6 && settled <= 1e-6 && end <= 1e-6);
}

#[test]
fn k1_another_model_refuses_it() {
    let errors = |v: &str| match Case::parse_toml(&channel_text("k_epsilon", &sa(v), 5)) {
        Ok(case) => format!("{:?}", case.semantic_errors()),
        Err(e) => format!("{e:?}"),
    };
    assert!(errors("newton").contains(KEY), "{}", errors("newton"));
    assert!(!errors("lagged").contains(KEY), "{}", errors("lagged"));
}

/// C7: SA-a13 or SA-a16 of ADR 1027 (`relax_nut` 0.5) with `value`: iterations, converged, effective lift coefficient.
fn aerofoil(alpha: u32, value: &str) -> (usize, bool, f64) {
    let form = if value == "newton" { "NW" } else { "LG" };
    let path = format!(
        "{}/../../docs/investigations/f1384-sa-destruction/cases/{form}-SA-a{alpha}.toml",
        env!("CARGO_MANIFEST_DIR")
    );
    let dir = std::env::var("F1384_MESH_DIR")
        .expect("F1384_MESH_DIR")
        .replace('\\', "/");
    let text = std::fs::read_to_string(path)
        .unwrap()
        .replace("../meshes/M1w-far500", &format!("{dir}/M1w-far500"));
    let mut s = Simulation::new(&Case::parse_toml(&text).unwrap()).unwrap_or_else(|e| panic!("{e:?}"));
    s.run(8000);
    let cl = s
        .step_report_values()
        .into_iter()
        .find(|(n, _)| n == "cl_eff")
        .unwrap()
        .1;
    println!(
        "C7 {alpha} degrees, {value}: {} iterations, converged {}, cl_eff {cl:.9}",
        s.iteration(),
        s.is_converged()
    );
    (s.iteration(), s.is_converged(), cl)
}

fn c7(alpha: u32) {
    let (new, old) = std::thread::scope(|s| {
        let a = s.spawn(|| aerofoil(alpha, "newton"));
        let b = s.spawn(|| aerofoil(alpha, "lagged"));
        (a.join().unwrap(), b.join().unwrap())
    });
    assert!(new.1 && old.1, "not converged: {new:?} {old:?}");
    assert!(
        (new.2 - old.2).abs() <= 1e-4 && new.0 as f64 <= 1.5 * old.0 as f64,
        "{new:?} {old:?}"
    );
}

#[test]
#[ignore = "heavy: 32768 cells, needs F1384_MESH_DIR (ADR 1484, C7)"]
fn c7_aerofoil_at_13_degrees() {
    c7(13);
}

#[test]
#[ignore = "ADR 1484 C7 known miss: at 16 degrees newton is still separated after 8000 iterations, lagged converges in 2011"]
fn c7_aerofoil_at_16_degrees_known_miss() {
    c7(16);
}
