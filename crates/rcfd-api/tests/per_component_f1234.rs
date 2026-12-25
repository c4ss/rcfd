//! F-1234 (ADR 1506): `solver.component_diagonal = "per_component"` from a case file: ADR 1233's sliding annulus (T), a steady
//! thin annulus (S), a thin layer in the variable-density kernel (V), a transient box (X), the shipped fan sector (F) and the
//! refusals (R).

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_fv::motion_mesh::{step_explicit, MeshTechnique, Prescribed, SlidingJoin, SlidingPair};
use rcfd_mesh::gen::{annulus_3d, annulus_3d_sector, Grading};
use rcfd_mesh::sliding::SlidingInterface;
use rcfd_mesh::sliding_periodic::PeriodicSlidingInterface;
use std::f64::consts::PI;

const KEY: &str = "solver.component_diagonal";
const AXIS: [f64; 3] = [0.0, 0.0, 1.0];

fn parse(text: &str) -> Case {
    let c = Case::parse_toml(text).unwrap_or_else(|e| panic!("{e:?}"));
    assert!(c.semantic_errors().is_empty(), "{:?}", c.semantic_errors());
    c
}

fn largest(it: impl IntoIterator<Item = f64>) -> f64 {
    it.into_iter().fold(
        0.0,
        |m: f64, x| if x.is_finite() { m.max(x.abs()) } else { f64::INFINITY },
    )
}

/// Largest difference of the velocities of two runs.
fn apart(a: &Simulation, b: &Simulation) -> f64 {
    let v = a
        .velocity()
        .values
        .iter()
        .flatten()
        .zip(b.velocity().values.iter().flatten());
    largest(v.map(|(x, y)| x - y))
}

// ---- T: the set-up of T0 of solved_rotation_f1066.rs, with dt = 0.01 ----

const T_CASE: &str = r#"[mesh]
@GEN@
ny = 16
nz = 1
ny_right = 8
nz_right = 1
r_in = 1.0
r_interface = 1.5
r_out = 2.0
lz = 0.1
[mesh.sliding]
angular_velocity = 1.0
rotor_walls = "rotating"
[physics]
nu = 1.0
[initial]
velocity_expression_x = "-(-0.3333333333333333 [1/s] + 1.3333333333333333 [m^2/s] / (x^2 + y^2)) * y"
velocity_expression_y = "(-0.3333333333333333 [1/s] + 1.3333333333333333 [m^2/s] / (x^2 + y^2)) * x"
[boundaries.inner]
velocity = "fixed"
[boundaries.outer]
velocity = "fixed"
[boundaries.zmin]
velocity = "symmetry"
[boundaries.zmax]
velocity = "symmetry"
[solver]
algorithm = "piso"
convection = "central"
component_diagonal = "@KEY@"
non_orthogonal_correctors = 6
momentum_rel_tol = 1e-13
pressure_rel_tol = 1e-13
pressure_abs_tol = 1e-16
momentum_max_iter = 5000
pressure_max_iter = 5000
dt = 0.01
end_time = 100.0
"#;

/// `c_h / c - 1`: the mean torque of the last 100 of 200 steps at speed 1.
fn torque(sector: bool, key: &str) -> f64 {
    let gen = if sector {
        "generator = \"annulus_3d_sector_cylindrical_interface\"\nnx = 24\nnx_right = 20\nsector_angle = 60.0"
    } else {
        "generator = \"annulus_3d_cylindrical_interface\"\nnx = 144\nnx_right = 120"
    };
    let mut sim = Simulation::new(&parse(&T_CASE.replace("@GEN@", gen).replace("@KEY@", key))).unwrap();
    let u = Grading::Uniform;
    let pair = if sector {
        let angle = 60f64.to_radians();
        let a = annulus_3d_sector(24, 16, 1, 1.0, 1.5, 0.1, angle, u).unwrap();
        let b = annulus_3d_sector(20, 8, 1, 1.5, 2.0, 0.1, angle, u).unwrap();
        let iface = PeriodicSlidingInterface::sector(a, "outer", b, "inner", [0.0; 3], AXIS, angle, 1e-8).unwrap();
        let mut cur = iface.mesh_turned(0.0).unwrap();
        let n = cur.n_rotor_cells();
        cur.mesh.add_cell_zone("rotor", (0..n).collect()).unwrap();
        SlidingPair::Sector {
            iface,
            cur,
            coupled: false,
        }
    } else {
        let a = annulus_3d(144, 16, 1, 1.0, 1.5, 0.1, 0.0, u).unwrap();
        let b = annulus_3d(120, 8, 1, 1.5, 2.0, 0.1, 0.0, u).unwrap();
        let iface = SlidingInterface::cylindrical(a, "outer", b, "inner", [0.0; 3], AXIS, 1e-8).unwrap();
        let mut cur = iface.mesh_at(0.0).unwrap();
        let n = cur.n_rotor_cells();
        cur.mesh.add_cell_zone("rotor", (0..n).collect()).unwrap();
        SlidingPair::Annulus { iface, cur }
    };
    let s = sim.pimple_solver_mut().unwrap();
    let mut join = SlidingJoin::new(pair, vec!["inner".to_string()], false, 1.0, 1.0);
    join.set_wall_speed(s, 1.0).unwrap();
    let mut src = Prescribed::constant_speed([0.0; 3], AXIS, 1.0);
    let mut sum = 0.0;
    for n in 0..200 {
        if let Err(e) = step_explicit(&mut src, &mut join, s, 0.01) {
            println!("T stopped at step {n}: {e}");
            return f64::INFINITY;
        }
        if n >= 100 {
            sum -= if sector { 6.0 } else { 1.0 } * join.load(s, [0.0; 3]).unwrap().moment[2];
        }
    }
    let c = 4.0 * PI * 0.1 * 4.0 / 3.0;
    let e = sum / 100.0 / c - 1.0;
    println!("T sector {sector}, {key}: c_h/c - 1 = {e:.4e}");
    if e.is_finite() {
        e
    } else {
        f64::INFINITY
    }
}

#[test]
fn t_the_sliding_annulus_has_the_couette_torque() {
    assert!(torque(false, "per_component").abs() <= 2.35e-2);
}

#[test]
fn t_the_sliding_sector_has_the_couette_torque() {
    assert!(torque(true, "per_component").abs() <= 2.35e-2);
}

#[test]
fn tc_the_default_brakes_the_annulus() {
    assert!(torque(false, "averaged").abs() > 0.5);
}

// ---- S: steady Couette flow in a thin annulus ----

/// Iterations, converged, largest error of the velocity over the wall speed.
fn couette(algorithm: &str, key: &str, lz: f64) -> (u64, bool, f64) {
    // amendment 2 of ADR 1506: the case defaults are those of simplec, and simple runs away with them in any annulus
    // amendment 3 of ADR 1506: the axial velocity is zero, and the reference norm divides its rounding error by itself
    let (alpha_u, alpha_p, norm) = if algorithm == "simple" {
        (0.7, 0.3, "scaled")
    } else {
        (0.9, 1.0, "reference")
    };
    let text = format!(
        r#"[mesh]
generator = "annulus_3d"
nx = 96
ny = 24
nz = 1
r_in = 1.0
r_out = 2.0
lz = {lz:?}
[physics]
nu = 1.0
[boundaries.inner]
velocity = "fixed"
velocity_expression_x = "-1.0 [1/s] * y"
velocity_expression_y = "1.0 [1/s] * x"
[boundaries.outer]
velocity = "fixed"
[boundaries.zmin]
velocity = "symmetry"
[boundaries.zmax]
velocity = "symmetry"
[solver]
algorithm = "{algorithm}"
convection = "central"
component_diagonal = "{key}"
alpha_u = {alpha_u:?}
alpha_p = {alpha_p:?}
residual_norm = "{norm}"
max_iterations = 5000
tolerance_u = 1e-8
tolerance_p = 1e-8
"#
    );
    let mut sim = Simulation::new(&parse(&text)).unwrap();
    let n = sim.run(5000) as u64;
    let last = *sim.simple_solver().unwrap().history.last().unwrap();
    let met = last.res_u < 1e-8 && last.res_p < 1e-8;
    let e = largest(
        sim.velocity()
            .values
            .iter()
            .zip(sim.geom.mesh.cell_centres())
            .flat_map(|(u, x)| {
                let w = -1.0 / 3.0 + 4.0 / 3.0 / (x[0] * x[0] + x[1] * x[1]);
                [u[0] + w * x[1], u[1] - w * x[0], u[2]]
            }),
    );
    println!(
        "S {algorithm}, {key}, height {lz}: {n} iterations, converged {met}, error {e:.2e}, {:?}",
        sim.stop_reason()
    );
    (n, met, e)
}

#[test]
fn s1_s2_steady_kernels_converge_in_the_thin_annulus() {
    for algorithm in ["simple", "simplec"] {
        let (_, met, e) = couette(algorithm, "per_component", 0.1);
        assert!(met, "S1 {algorithm}");
        assert!(e <= 1e-2, "S2 {algorithm}");
    }
}

/// Printed, no limit.
#[test]
#[ignore = "record of ADR 1506 (S3), minutes"]
fn s3_the_other_values_and_a_thinner_annulus() {
    for algorithm in ["simple", "simplec"] {
        couette(algorithm, "per_component", 0.01);
        for key in ["averaged", "corrected"] {
            for lz in [0.1, 0.01] {
                couette(algorithm, key, lz);
            }
        }
    }
}

// ---- V: a thin layer in the variable-density kernel ----

/// The first step without a finite velocity, and the largest Courant number (largest speed times the step over the cell length).
fn layer(key: &str) -> (Option<usize>, f64) {
    let text = format!(
        r#"[mesh]
generator = "box_3d"
nx = 20
ny = 8
nz = 1
lx = 0.1
ly = 0.01
lz = 2.5e-5
[physics]
rho = 1000.0
[fluid]
density = "ideal_gas"
mode = "low_mach"
gas_constant = 0.33775
gamma = 1.4
viscosity = 1.0
conductivity = 1.0
reference_pressure = 101325.0
[initial]
velocity_expression_x = "0.015 [m/s] * (1 - (y / 0.01 [m])^2)"
temperature = 300.0
[boundaries.xmin]
velocity = "fixed"
velocity_expression_x = "0.015 [m/s] * (1 - (y / 0.01 [m])^2)"
temperature = "fixed"
temperature_value = 300.0
[boundaries.xmax]
velocity = "zero_gradient"
pressure = "fixed"
[boundaries.ymin]
velocity = "symmetry"
[boundaries.ymax]
velocity = "fixed"
[boundaries.zmin]
velocity = "symmetry"
[boundaries.zmax]
velocity = "symmetry"
[energy]
enabled = true
[solver]
algorithm = "pimple"
component_diagonal = "{key}"
dt = 0.01
end_time = 2.0
"#
    );
    let mut sim = Simulation::new(&parse(&text)).unwrap();
    let (mut n, mut courant) = (0, 0.0_f64);
    while !sim.is_done() {
        sim.step();
        n += 1;
        courant = courant.max(largest(sim.velocity().values.iter().map(|u| u[0])) * 0.01 / 0.005);
        if !courant.is_finite() {
            break;
        }
    }
    let bad = (!courant.is_finite() || n < 200).then_some(n);
    println!(
        "V {key}: {n} steps, first bad step {bad:?}, Courant {courant:.2e}, {:?}",
        sim.stop_reason()
    );
    (bad, courant)
}

#[test]
fn v_the_key_reaches_the_variable_density_kernel() {
    let (bad, courant) = layer("per_component");
    assert!(bad.is_none() && courant <= 1.0);
    assert!(layer("averaged").0.is_some(), "Vc");
}

// ---- X: a transient box ----

fn lid_box(key: &str, sides: &str) -> (Simulation, usize) {
    let text = format!(
        r#"[mesh]
generator = "box_3d"
nx = 12
ny = 12
nz = 6
lx = 1.0
ly = 1.0
lz = 0.5
[physics]
nu = 0.01
[boundaries.xmin]
velocity = "fixed"
[boundaries.xmax]
velocity = "fixed"
[boundaries.ymin]
velocity = "fixed"
[boundaries.ymax]
velocity = "fixed"
velocity_value = [1.0, 0.0, 0.0]
[boundaries.zmin]
velocity = "{sides}"
[boundaries.zmax]
velocity = "{sides}"
[solver]
algorithm = "piso"
component_diagonal = "{key}"
dt = 0.02
end_time = 1.0
"#
    );
    let mut sim = Simulation::new(&parse(&text)).unwrap();
    while !sim.is_done() {
        sim.step();
    }
    let h = &sim.pimple_solver().unwrap().history;
    assert_eq!(h.len(), 50);
    let iters = h.iter().map(|i| i.p_iters).sum();
    (sim, iters)
}

#[test]
fn x_the_box_is_unchanged_and_costs_no_more() {
    for (row, sides, other, limit) in [
        ("Xa", "fixed", "averaged", 1e-10),
        ("Xb", "symmetry", "corrected", 1e-2),
    ] {
        let ((a, na), (b, nb)) = (lid_box("per_component", sides), lid_box(other, sides));
        let (d, r) = (apart(&a, &b), na as f64 / nb as f64);
        println!("{row}: against {other} {d:.2e}; pressure iterations {na} and {nb}, ratio {r:.3}");
        assert!(d <= limit, "{row}");
        assert!(r <= 1.25, "Xc {row}");
    }
}

// ---- F: the shipped fan sector ----

#[test]
fn f_the_fan_sector_is_unchanged_and_costs_no_more() {
    let text = include_str!("../../../cases/axial_fan_sector/axial_fan_sector.toml");
    let run = |key: &str| {
        let t = text.replace(
            "algorithm = \"simplec\"",
            &format!("algorithm = \"simplec\"\ncomponent_diagonal = \"{key}\""),
        );
        let mut sim = Simulation::new(&parse(&t)).unwrap();
        let n = sim.run(6000);
        let last = *sim.simple_solver().unwrap().history.last().unwrap();
        let (m, p) = (&sim.geom.mesh, sim.field("p").unwrap());
        let (mut sum, mut area) = (0.0, 0.0);
        for f in m.patch("inlet").unwrap().faces() {
            sum += p[m.owner()[f]] * m.face_area(f);
            area += m.face_area(f);
        }
        let fastest = largest(sim.velocity().values.iter().map(|u| rcfd_core::vec3::norm(*u)));
        let met = last.res_u < 1e-10 && last.res_p < 1e-10;
        println!(
            "F {key}: {n} iterations, converged {met}, inlet pressure {:.9e}, fastest {fastest:.9e}, {:?}",
            sum / area,
            sim.stop_reason()
        );
        (n, met, sum / area, fastest)
    };
    let (a, b) = (run("per_component"), run("averaged"));
    assert!(a.1, "F1");
    assert!(a.0 as f64 <= 1.25 * b.0 as f64, "F2");
    let d = [(a.2 / b.2 - 1.0).abs(), (a.3 / b.3 - 1.0).abs()];
    println!("F3: inlet pressure {:.2e}, fastest {:.2e}", d[0], d[1]);
    assert!(d.iter().all(|d| *d <= 1e-2), "F3");
}

// ---- R: the refusals ----

#[test]
fn r_each_refusal_is_located_and_named() {
    let base = "[mesh]\ngenerator = \"cavity_2d\"\n[solver]\ncomponent_diagonal = \"per_component\"\n";
    let ok = Case::parse_toml(&format!("{base}algorithm = \"piso\"\n")).unwrap();
    assert!(!ok.semantic_errors().iter().any(|d| d.path == KEY));
    for (more, name) in [
        ("algorithm = \"coupled\"\n", "coupled solver"),
        ("algorithm = \"compressible\"\n", "density-based"),
        (
            "algorithm = \"piso\"\ntime_advance = \"fractional_step\"\n",
            "fractional_step",
        ),
        ("algorithm = \"piso\"\n[multiphase]\nenabled = true\n", "VOF"),
        ("algorithm = \"piso\"\n[mesh.overset]\nn_theta = 32\n", "overset"),
        ("algorithm = \"simplec\"\n[mesh.adapt]\n", "adapted"),
        ("algorithm = \"piso\"\n[cosim]\n", "co-simulation"),
        ("algorithm = \"simplec\"\n[components.fan]\n", "lumped"),
        (
            "algorithm = \"piso\"\n[solver.consistent_correctors]\nenabled = true\n",
            "consistent_correctors",
        ),
        (
            "algorithm = \"piso\"\n[solver.rhie_chow]\nstep_consistent = true\n",
            "rhie_chow",
        ),
        (
            "algorithm = \"simplec\"\n[fluid]\ndensity = \"ideal_gas\"\n[physics]\ngravity = [0.0, -9.81, 0.0]\n",
            "gravity",
        ),
    ] {
        let found = match Case::parse_toml(&format!("{base}{more}")) {
            Ok(c) => c.semantic_errors(),
            Err(e) => e,
        };
        let hit = found.iter().find(|d| d.path == KEY);
        println!("R {name}: {hit:?}");
        assert!(hit.is_some_and(|d| d.message.contains(name)), "{name}: {found:?}");
    }
}
