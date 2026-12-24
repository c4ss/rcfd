//! ADR 1484 (F-1384), row K1: the case key `turbulence.sa.destruction`. At its default a case keeps its hash, its text and every
//! bit of its fields; `newton` reaches the model and gives the same solution; another model refuses it.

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
