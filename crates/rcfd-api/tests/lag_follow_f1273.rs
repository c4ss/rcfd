//! F-1273 (ADR 1316), case checks: `solver.pressure_lag_check` at its default follows an eddy viscosity that enters after the first
//! step on a mesh at rest and on a moving one (W1, W2), looks at `[dynamic_mesh]` (W3), at a later step of `[mesh.sliding]` (W4)
//! and at `[mesh.overset]` (O), and changes no bit (D). Limits as registered in ADR 1316 before the registered run; each test
//! prints its numbers before its assertion.

use rcfd_api::case::Case;
use rcfd_api::runctl::{self, RunOptions, RunOutcome};
use rcfd_api::sim::Simulation;
use serde_json::Value;
use std::sync::Mutex;

/// The channel of ADR 1295 with one corrector; the eddy viscosity `@K@` of the inlet enters a channel that starts with 1e-3.
const BASE: &str = r#"[mesh]
generator = "box_2d"
nx = 40
ny = 16
lx = 4.0
ly = 1.0
[physics]
nu = 1e-4
rho = 1.0
[initial]
velocity = [@IN@, 0.0, 0.0]
[boundaries.xmin]
velocity = "fixed"
velocity_value = [@IN@, 0.0, 0.0]
turbulence = "inlet"
turbulence_spec = "values"
k_value = @K@
omega_value = 1.0
[boundaries.xmax]
velocity = "zero_gradient"
pressure = "fixed"
pressure_value = 0.0
[boundaries.ymin]
velocity = "fixed"
velocity_value = [@WALL@, 0.0, 0.0]
turbulence = "wall"
[boundaries.ymax]
velocity = "fixed"
velocity_value = [@WALL@, 0.0, 0.0]
turbulence = "wall"
[solver]
algorithm = "pimple"
n_outer = 2
n_correctors = 1
alpha_u = 1.0
alpha_p = 1.0
@KEY@
convection = "linear_upwind"
non_orthogonal_correctors = 3
momentum_rel_tol = 1e-13
pressure_rel_tol = 1e-13
pressure_abs_tol = 1e-16
momentum_max_iter = 5000
pressure_max_iter = 5000
dt = 0.02
end_time = 1000.0
"#;

/// The overset case of ADR 1163 with one corrector.
const OV: &str = r#"[mesh]
generator = "box_2d"
nx = 80
ny = 40
lx = 4.0
ly = 2.0

[mesh.overset]
n_theta = 48
n_r = 14
r_in = 0.25
r_out = 0.6
hole_radius = 0.4
centre = [1.5, 1.0, 0.0]
velocity = [0.5, 0.0, 0.0]
angular_velocity = 1.0

[physics]
nu = @NU@

[initial]
velocity = [1.0, 0.0, 0.0]

[boundaries.xmin]
velocity = "fixed"
velocity_value = [1.0, 0.0, 0.0]

[boundaries.ymin]
velocity = "fixed"
velocity_value = [1.0, 0.0, 0.0]

[boundaries.ymax]
velocity = "fixed"
velocity_value = [1.0, 0.0, 0.0]

[boundaries.xmax]
velocity = "zero_gradient"
pressure = "fixed"
pressure_value = 0.0

[boundaries.c_cylinder]
velocity = "fixed"

[boundaries.c_farfield]
velocity = "zero_gradient"

[solver]
algorithm = "piso"
n_correctors = 1
@KEY@
convection = "central"
momentum_rel_tol = 1e-12
pressure_rel_tol = 1e-12
pressure_abs_tol = 1e-15
momentum_max_iter = 3000
pressure_max_iter = 3000
dt = 0.005
end_time = 1.0
"#;

const SST: &str = "[turbulence]\nmodel = \"k_omega_sst\"\nk_initial = 0.005\nomega_initial = 5.0\n";
const V: f64 = -0.6;
const OFF: &str = "pressure_lag_check = \"off\"";

/// The channel whose walls move at `v`, with the eddy viscosity `k` at its inlet.
fn channel(v: f64, k: f64, key: &str) -> String {
    BASE.replace("@IN@", &format!("{:?}", 1.0 + v))
        .replace("@WALL@", &format!("{v:?}"))
        .replace("@K@", &format!("{k:?}"))
        .replace("@KEY@", key)
}

fn sim(t: &str) -> Simulation {
    let c = Case::parse_toml(t).unwrap_or_else(|e| panic!("{e:?}\n{t}"));
    Simulation::new(&c).unwrap_or_else(|e| panic!("{e:?}\n{t}"))
}

fn at_rest(k: f64, key: &str) -> Simulation {
    sim(&(channel(0.0, k, key) + SST))
}

/// The channel that translates with its mesh.
fn moving(k: f64, key: &str) -> Simulation {
    let mut s = sim(&(channel(V, k, key) + SST));
    let turbulent = |l: &&str| l.starts_with("turbulence") || l.starts_with("k_value") || l.starts_with("omega_value");
    let mut t: String = (channel(V, k, key)
        .lines()
        .filter(|l| !turbulent(l))
        .map(|l| format!("{l}\n")))
    .collect();
    t += &format!(
        "[dynamic_mesh]\nenabled = true\nmoving_patches = [\"ymin\", \"ymax\"]\ndeformation = \"rigid\"\ndisplacement_expression_x = \"{V:?} [m/s] * t\"\n"
    );
    s.set_dynamic_mesh_of(&Case::parse_toml(&t).unwrap()).unwrap();
    s
}

/// A laminar channel whose lower wall closes it to a fifth: the cells get thin after the first step.
fn squeezed(key: &str) -> Simulation {
    let t: String = channel(0.0, 0.0, key)
        .replace("nu = 1e-4", "nu = 0.03")
        .lines()
        .filter(|l| !(l.starts_with("turbulence") || l.starts_with("k_value") || l.starts_with("omega_value")))
        .map(|l| format!("{l}\n"))
        .collect();
    sim(&(t + "[dynamic_mesh]\nenabled = true\nmoving_patches = [\"ymin\"]\nfixed_patches = [\"ymax\"]\ndeformation = \"smoothing\"\ndisplacement_expression_y = \"0.4 [m] * (1 - cos(3.141592653589793 [1/s] * t))\"\n"))
}

fn sliding(key: &str) -> Simulation {
    sim(&format!(
        "[mesh]\ngenerator = \"annulus_3d_cylindrical_interface\"\nnx = 72\nny = 4\nnx_right = 60\nny_right = 4\nnz = 1\nnz_right = 1\nr_in = 1.0\nr_interface = 1.5\nr_out = 2.0\nlz = 0.1\n[mesh.sliding]\nangular_velocity = 1.0\n[physics]\nnu = 0.01\n[boundaries.inner]\nvelocity = \"fixed\"\n[boundaries.outer]\nvelocity = \"fixed\"\n[boundaries.zmin]\nvelocity = \"symmetry\"\n[boundaries.zmax]\nvelocity = \"symmetry\"\n[solver]\nalgorithm = \"piso\"\nn_correctors = 1\nconvection = \"central\"\ndt = 0.01\nend_time = 100.0\n{key}\n"
    ))
}

fn overset(nu: f64, key: &str) -> Simulation {
    sim(&OV.replace("@NU@", &format!("{nu:?}")).replace("@KEY@", key))
}

/// `steps` driven steps: the outcome and the `pressure_lag` warnings.
fn drive(s: Simulation, steps: usize) -> (RunOutcome, Vec<Value>, Simulation) {
    let opts = RunOptions {
        max_steps: Some(steps),
        ..RunOptions::default()
    };
    let mut warnings = Vec::new();
    let s = Mutex::new(s);
    let out = runctl::drive(&s, &opts, &|| false, &mut |e| {
        if e["event"] == "warning" && e["kind"] == "pressure_lag" {
            warnings.push(e.clone());
        }
    });
    (out, warnings, s.into_inner().unwrap())
}

fn estimates(s: &Simulation) -> String {
    let e = &s.pimple_solver().unwrap().lag_estimates;
    e.iter().map(|w| format!(" {}:{:.2}", w.step, w.rho)).collect()
}

/// One warning, at a step of `steps`, that names the two settings.
fn one(id: &str, (out, w, s): (RunOutcome, Vec<Value>, Simulation), steps: std::ops::RangeInclusive<u64>) {
    println!(
        "{id}: {} after {}, estimates{}; {w:?}",
        out.state,
        out.iterations,
        estimates(&s)
    );
    assert_eq!(w.len(), 1, "{id}");
    assert!(steps.contains(&w[0]["step"].as_u64().unwrap()), "{id}");
    let m = w[0]["message"].as_str().unwrap();
    assert!(
        m.contains("solver.n_correctors") && m.contains("solver.dt"),
        "{id}: {m}"
    );
}

fn none(id: &str, (out, w, s): (RunOutcome, Vec<Value>, Simulation)) {
    println!(
        "{id}: {} after {}, estimates{}, {} warnings",
        out.state,
        out.iterations,
        estimates(&s),
        w.len()
    );
    assert!(w.is_empty() && out.state != "diverged", "{id}: {w:?} {}", out.reason);
}

#[test]
fn w1_eddy_viscosity_that_enters_a_mesh_at_rest() {
    one("W1", drive(at_rest(1.0, ""), 40), 2..=40);
    none("W1 small", drive(at_rest(0.005, ""), 40));
}

#[test]
fn w2_eddy_viscosity_that_enters_a_moving_mesh() {
    one("W2", drive(moving(1.0, ""), 40), 2..=40);
    none("W2 small", drive(moving(0.005, ""), 40));
}

#[test]
fn w3_a_dynamic_mesh_whose_cells_get_thin() {
    one("W3", drive(squeezed(""), 45), 2..=45);
    none("W3 off", drive(squeezed(OFF), 5));
}

#[test]
fn w4_a_sliding_run_whose_viscosity_grows() {
    let mut s = sliding("");
    let mut warned = 0;
    for _ in 0..80 {
        s.step();
        warned += s
            .take_runtime_warnings()
            .iter()
            .filter(|w| w["kind"] == "pressure_lag")
            .count();
        s.pimple_solver_mut().unwrap().settings.nu *= 1.1;
        if warned > 0 {
            break;
        }
    }
    let first = s.pimple_solver().unwrap().lag_warnings.first().map(|w| w.step);
    println!("W4: {warned} warnings, step {first:?}, estimates{}", estimates(&s));
    assert!(warned == 1 && first > Some(1));
}

#[test]
fn o_overset_runs_with_the_default_key() {
    one("O1", drive(overset(0.2, ""), 3), 1..=1);
    none("O2", drive(overset(0.01, ""), 20));
    none("O3 off", drive(overset(0.01, OFF), 3));
    let (out, _, _) = drive(overset(0.2, "pressure_lag_check = \"raise\""), 3);
    println!("O4: {} after {}: {}", out.state, out.iterations, out.reason);
    assert_eq!((out.state, out.iterations), ("diverged", 1));
    assert!(out.reason.contains("pressure-lag check"));
}

#[test]
fn d_the_check_changes_no_bit() {
    type Make = fn(&str) -> Simulation;
    let makes: [(&str, Make, usize); 5] = [
        ("rest", |k| at_rest(1.0, k), 15),
        ("moving", |k| moving(1.0, k), 15),
        ("squeezed", squeezed, 30),
        ("overset", |k| overset(0.01, k), 10),
        ("overset, warned", |k| overset(0.2, k), 3),
    ];
    for (id, make, steps) in makes {
        let bits = |key: &str| {
            let mut s = make(key);
            (0..steps).for_each(|_| {
                s.step();
            });
            let p = s.pimple_solver().unwrap();
            let u = p.u.values.iter().flatten();
            let v: Vec<u64> = u.chain(&p.p.values).chain(&p.phi).map(|x| x.to_bits()).collect();
            (v, p.lag_estimates.len())
        };
        let (on, off) = (bits(""), bits(OFF));
        println!("D {id}: equal {}, estimates {} and {}", on.0 == off.0, on.1, off.1);
        assert!(on.0 == off.0 && on.1 >= 1 && off.1 == 0, "{id}");
    }
}
