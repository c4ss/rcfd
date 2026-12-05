//! F-1145 (ADR 1044): the second-order wall force of ADR 1024 as the component `total_second_order` of `force` and
//! `force_coefficient` reports.
//!
//! The case is the cylinder of ADR 0763 as a case file (`f1145_data/cylinder_adr0763.toml`: O-grid 90 x 70, far field at
//! 30 D, Re = 100, PISO with BDF2, linear upwind, dt 0.025). The reference of every value is
//! `rcfd_post::integrals::wall_force_and_moment_second_order` on the fields of the same simulation.
//!
//! * `c1_...` (C1, N1): 40 steps; after each, the four reports of the component against the reference, relative
//!   difference at most 1e-12; after the last, the component differs from the default `cd` by at least 1e-8.
//! * `c2_...` (C2): the same with `physics.rho = 1.2`, 5 steps.
//! * `e1_...` (E1): a moment report, a turbulence model and an unknown patch are refused.
//!
//! Every limit is registered in ADR 1044 and is not changed after a run.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_core::vec3::{self, Vec3};
use rcfd_post::integrals::{force_coefficient, wall_force_and_moment_second_order};
use std::path::PathBuf;

const NU: f64 = 0.01;
const A_REF: f64 = 0.1;
const U_REF: f64 = 1.0;
/// Clause a3 of F-1145 (C1, C2).
const LIMIT: f64 = 1e-12;
/// N1: the component differs from the default by at least this (row "Same discrete problem by two routes", the other way).
const N1_MIN: f64 = 1e-8;

fn case_text() -> String {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/f1145_data/cylinder_adr0763.toml");
    std::fs::read_to_string(p).unwrap()
}

fn sim_of(text: &str) -> Simulation {
    let case = Case::parse_toml(text).unwrap_or_else(|e| panic!("{e:?}"));
    Simulation::new(&case).unwrap_or_else(|e| panic!("{e:?}"))
}

fn value(sim: &Simulation, name: &str) -> Result<f64, String> {
    let all = sim.report_values();
    let (_, v) = all.into_iter().find(|(n, _)| n == name).expect("report present");
    v.map(|r| r.value)
}

fn rel(a: f64, b: f64) -> f64 {
    if b == 0.0 {
        (a - b).abs()
    } else {
        ((a - b) / b).abs()
    }
}

/// The reference values of cd2, cl2, fx2, fy2 on the current fields.
fn reference(sim: &Simulation, rho: f64) -> [(&'static str, f64); 4] {
    let (f, _) = wall_force_and_moment_second_order(
        &sim.geom,
        "cylinder",
        sim.velocity(),
        &sim.pressure().values,
        NU,
        rho,
        vec3::ZERO,
    )
    .unwrap();
    let t = f.total();
    let (x, y): (Vec3, Vec3) = ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
    [
        ("cd2", force_coefficient(t, x, rho, U_REF, A_REF)),
        ("cl2", force_coefficient(t, y, rho, U_REF, A_REF)),
        ("fx2", vec3::dot(t, x)),
        ("fy2", vec3::dot(t, y)),
    ]
}

/// Steps `n` times; after each, the worst relative difference of the four reports from the reference.
fn worst_over_steps(sim: &mut Simulation, rho: f64, n: usize) -> f64 {
    let mut worst: f64 = 0.0;
    for step in 1..=n {
        sim.step();
        for (name, want) in reference(sim, rho) {
            let got = value(sim, name).unwrap_or_else(|e| panic!("step {step}, {name}: {e}"));
            let d = rel(got, want);
            assert!(got.is_finite() && want.is_finite(), "step {step}, {name}: {got} {want}");
            if step == n || d > worst {
                println!("step {step} {name}: report {got:.15e} reference {want:.15e} rel {d:.3e}");
            }
            worst = worst.max(d);
        }
    }
    worst
}

#[test]
fn c1_the_report_component_equals_the_second_order_integral_on_the_cylinder_of_adr_0763() {
    let mut sim = sim_of(&case_text());
    let worst = worst_over_steps(&mut sim, 1.0, 40);
    let (cd2, cd) = (value(&sim, "cd2").unwrap(), value(&sim, "cd").unwrap());
    let n1 = rel(cd2, cd);
    println!("C1: worst relative difference over 40 steps x 4 reports {worst:.3e} (limit {LIMIT:e})");
    println!("N1: cd2 {cd2:.10} cd {cd:.10} relative difference {n1:.3e} (at least {N1_MIN:e})");
    assert!(worst <= LIMIT, "C1: {worst:e} above {LIMIT:e}");
    assert!(n1 >= N1_MIN, "N1: {n1:e} below {N1_MIN:e}");
}

#[test]
fn c2_the_component_takes_the_density_of_the_case() {
    let text = case_text().replace("nu = 0.01", "nu = 0.01\nrho = 1.2");
    assert!(text.contains("rho = 1.2"));
    let mut sim = sim_of(&text);
    let worst = worst_over_steps(&mut sim, 1.2, 5);
    println!("C2: worst relative difference over 5 steps x 4 reports {worst:.3e} (limit {LIMIT:e})");
    assert!(worst <= LIMIT, "C2: {worst:e} above {LIMIT:e}");
}

#[test]
fn e1_the_component_is_refused_on_moments_turbulence_and_unknown_patches() {
    let moment = case_text()
        + "\n[reports.m2]\ntype = \"moment\"\npatch = \"cylinder\"\ndirection = [0.0, 0.0, 1.0]\ncomponent = \"total_second_order\"\n";
    let s = sim_of(&moment);
    let e_i = value(&s, "m2");
    println!("E1 (i) moment: {e_i:?}");

    let turb = case_text() + "\n[turbulence]\nmodel = \"smagorinsky\"\n";
    let s = sim_of(&turb);
    let (e_ii, cd_ii) = (value(&s, "cd2"), value(&s, "cd"));
    println!("E1 (ii) smagorinsky: cd2 {e_ii:?}; cd {cd_ii:?}");

    let unknown =
        case_text() + "\n[reports.fn]\ntype = \"force\"\npatch = \"nope\"\ncomponent = \"total_second_order\"\n";
    let e_iii = match Case::parse_toml(&unknown).map(|c| Simulation::new(&c)) {
        Ok(Ok(s)) => value(&s, "fn"),
        Ok(Err(d)) => Err(format!("simulation refused: {d:?}")),
        Err(d) => Err(format!("case refused: {d:?}")),
    };
    println!("E1 (iii) unknown patch: {e_iii:?}");

    assert!(e_i.is_err(), "E1 (i): a moment report gave {e_i:?}");
    assert!(
        e_ii.is_err(),
        "E1 (ii): with a turbulence model the component gave {e_ii:?}"
    );
    assert!(cd_ii.is_ok(), "E1 (ii): the default component is a value: {cd_ii:?}");
    assert!(e_iii.is_err(), "E1 (iii): an unknown patch gave {e_iii:?}");
}
