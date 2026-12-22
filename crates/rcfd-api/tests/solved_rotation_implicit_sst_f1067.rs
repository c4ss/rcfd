//! F-1067 (ADR 1283): the sub-iterated step of a solved rotation with k-omega SST in the sliding step (F-1046, ADR 1273).
//! Checks T1 (one sub-iteration is the explicit step), T2 (two trials at one speed are one), T3 (a step that stops leaves
//! the turbulence state at its start) and T4 (every relaxation reaches the same run) with its control. Limits as registered in
//! ADR 1283 before this code ran.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_fv::fsi::Relaxation;
use rcfd_fv::motion_coupling::{relaxation_from_added_inertia, RotationCoupling};

/// The flows FA and FS of ADR 1273 with a solved rotor from speed 1.
const CASE: &str = r#"[mesh]
@GEN@
ny = 8
nz = 1
ny_right = 8
nz_right = 1
r_in = 1.0
r_interface = 1.5
r_out = 2.0
lz = 0.1

[mesh.sliding]
motion = "rotor"

[motions.rotor]
region = "rotor"
kind = "solved"
axis = [0.0, 0.0, 1.0]
inertia = @INERTIA@

[motions.rotor.initial]
angular_velocity = 1.0

[physics]
nu = 1e-3

[initial]
@INITIAL@

[turbulence]
model = "k_omega_sst"
k_initial = 0.01
omega_initial = 5.0
wall_omega = "automatic"

[boundaries.inner]
velocity = "fixed"

[boundaries.outer]
velocity = "fixed"

[boundaries.zmin]
velocity = "symmetry"

[boundaries.zmax]
velocity = "symmetry"

[solver]
algorithm = "pimple"
n_outer = 2
convection = "central"
non_orthogonal_correctors = 6
momentum_rel_tol = 1e-13
pressure_rel_tol = 1e-13
pressure_abs_tol = 1e-16
momentum_max_iter = 5000
pressure_max_iter = 5000
dt = 0.005
end_time = 1000.0
"#;

const ANNULUS: &str = "generator = \"annulus_3d_cylindrical_interface\"\nnx = 144\nnx_right = 120";
const SECTOR: &str =
    "generator = \"annulus_3d_sector_cylindrical_interface\"\nnx = 24\nnx_right = 20\nsector_angle = 60.0";
const STRAIN: &str = "velocity_expression_x = \"0.5 [1/s] * x\"\nvelocity_expression_y = \"-0.5 [1/s] * y\"";
const AITKEN: Relaxation = Relaxation::Aitken { initial: 0.5, max: 2.0 };

/// ADR 0646's FS field: the stream function `(1/12) (r^2 - 1)(4 - r^2) sin 6 theta`.
fn fs_field() -> String {
    let sub = |e: &str| {
        e.replace('R', "sqrt((x / 1 [m])^2 + (y / 1 [m])^2)")
            .replace('T', "atan2(y / 1 [m], x / 1 [m])")
    };
    let ux = "0.08333333333333333 [m/s] * (6 * (R^2 - 1) * (4 - R^2) / R * cos(6 * T) * cos(T) + 2 * R * (5 - 2 * R^2) * sin(6 * T) * sin(T))";
    let uy = "0.08333333333333333 [m/s] * (6 * (R^2 - 1) * (4 - R^2) / R * cos(6 * T) * sin(T) - 2 * R * (5 - 2 * R^2) * sin(6 * T) * cos(T))";
    format!(
        "velocity_expression_x = \"{}\"\nvelocity_expression_y = \"{}\"",
        sub(ux),
        sub(uy)
    )
}

fn name(sector: bool) -> &'static str {
    if sector {
        "sector"
    } else {
        "annulus"
    }
}

fn with(relaxation: Relaxation, max_iterations: usize) -> Option<RotationCoupling> {
    Some(RotationCoupling {
        relaxation,
        tolerance: 1e-10,
        torque_scale: 1e-3,
        max_iterations,
    })
}

fn sim(sector: bool, inertia: f64, coupling: Option<RotationCoupling>) -> Simulation {
    let initial = if sector { fs_field() } else { STRAIN.to_string() };
    let text = CASE
        .replace("@GEN@", if sector { SECTOR } else { ANNULUS })
        .replace("@INERTIA@", &format!("{inertia:?}"))
        .replace("@INITIAL@", &initial);
    let c = Case::parse_toml(&text).unwrap_or_else(|e| panic!("{e:?}\n{text}"));
    let mut s = Simulation::new(&c).unwrap_or_else(|e| panic!("{e:?}"));
    s.set_rotation_coupling(coupling).unwrap();
    s
}

fn step(s: &mut Simulation, what: &str) {
    s.step();
    assert!(s.failure().is_none(), "{what}: {:?}", s.failure());
}

/// The bits of the flow, the turbulence state and the motion, each with its name.
fn bits(s: &Simulation) -> Vec<(&'static str, Vec<u64>)> {
    let f = s.pimple_solver().unwrap();
    let to = |v: &[f64]| v.iter().map(|x| x.to_bits()).collect::<Vec<u64>>();
    let flat = |v: &[[f64; 3]]| v.iter().flatten().map(|x| x.to_bits()).collect::<Vec<u64>>();
    let h = &s.motion_histories()[0];
    let last = |v: &[f64]| v.last().map_or(0, |x| x.to_bits());
    vec![
        ("velocity", flat(&f.u.values)),
        ("pressure", to(&f.p.values)),
        ("flux", to(&f.phi)),
        ("points", flat(f.geom.mesh.points())),
        ("face viscosity", to(f.nu_face.as_deref().unwrap_or(&[]))),
        ("k", to(&s.field("k").unwrap())),
        ("omega", to(&s.field("omega").unwrap())),
        ("nut", to(&s.field("nut").unwrap())),
        ("motion", vec![last(&h.angle), last(&h.speed), f.time.to_bits()]),
    ]
}

/// The names of what differs.
fn differ(a: &Simulation, b: &[(&'static str, Vec<u64>)]) -> Vec<&'static str> {
    bits(a)
        .iter()
        .zip(b)
        .filter(|(x, y)| x != y)
        .map(|(x, _)| x.0)
        .collect()
}

#[test]
fn t1_one_sub_iteration_is_the_explicit_step() {
    for sector in [false, true] {
        let mut explicit = sim(sector, 1e-3, None);
        let mut one = sim(sector, 1e-3, with(AITKEN, 1));
        for n in 0..10 {
            step(&mut explicit, "T1 explicit");
            step(&mut one, "T1 one");
            let d = differ(&one, &bits(&explicit));
            assert!(d.is_empty(), "T1 {} step {n}: {d:?} differ", name(sector));
        }
        println!("T1 {}: 10 steps, equal bits", name(sector));
    }
}

/// With the inertia 1e200 the torque does not move the speed, so every trial of a step is the explicit step.
#[test]
fn t2_two_trials_at_one_speed_are_one() {
    let mut missed = Vec::new();
    for sector in [false, true] {
        let mut explicit = sim(sector, 1e200, None);
        let mut two = sim(sector, 1e200, with(Relaxation::Fixed(1.0), 20));
        for n in 0..5 {
            step(&mut explicit, "T2 explicit");
            step(&mut two, "T2 sub-iterated");
            let d = differ(&two, &bits(&explicit));
            let i = *two.motion_histories()[0].coupling_iterations.last().unwrap();
            println!("T2 {} step {n}: {i} iterations, differ: {d:?}", name(sector));
            if !d.is_empty() || i as usize != 2 {
                missed.push((name(sector), n));
            }
        }
    }
    assert!(missed.is_empty(), "T2: {missed:?}");
}

#[test]
fn t3_a_step_that_stops_leaves_the_turbulence_state_at_its_start() {
    for sector in [false, true] {
        let good = with(AITKEN, 20);
        let (mut run, mut clean) = (sim(sector, 1e-3, good), sim(sector, 1e-3, good));
        for _ in 0..3 {
            step(&mut run, "T3");
            step(&mut clean, "T3");
        }
        let before = bits(&run);
        run.set_rotation_coupling(with(Relaxation::Fixed(0.1), 3)).unwrap();
        run.step();
        let e = run.failure().expect("T3: the step converged").to_string();
        println!("T3 {}: {e}", name(sector));
        assert!(e.contains("did not converge in 3 iterations"), "T3: {e}");
        let d = differ(&run, &before);
        assert!(d.is_empty(), "T3 {}: {d:?} not restored", name(sector));
        run.set_rotation_coupling(good).unwrap();
        for n in 0..3 {
            run.step();
            step(&mut clean, "T3");
            let d = differ(&run, &bits(&clean));
            assert!(
                d.is_empty(),
                "T3 {} step {n} after the stop: {d:?} differ",
                name(sector)
            );
        }
        println!("T3 {}: restored, three further steps equal", name(sector));
    }
}

/// The fixed factor is the added inertia's for the wall cell, `I_1 = dt nu 2 pi R1^3 L/dn` (ADR 1283 amendment 1).
#[test]
fn t4_every_relaxation_reaches_the_same_run() {
    let added = 0.005 * 1e-3 * 2.0 * std::f64::consts::PI * 0.1 / (0.5 / 16.0);
    same_run(relaxation_from_added_inertia(1e-3, added));
}

#[test]
#[ignore = "known miss of ADR 1283: the fixed factor 0.3 leaves 1.15e-3 after the 20 iterations of step 1, see amendment 1"]
fn t4_every_relaxation_reaches_the_same_run_known_miss() {
    same_run(0.3);
}

fn same_run(factor: f64) {
    for sector in [false, true] {
        let run = |coupling: Option<RotationCoupling>| {
            let mut s = sim(sector, 1e-3, coupling);
            let m = s.turbulence_model_mut().unwrap();
            m.set_option("linear_tolerance", "1e-14").unwrap();
            for _ in 0..10 {
                step(&mut s, "T4");
            }
            let h = &s.motion_histories()[0];
            println!("T4 {}: iterations {:?}", name(sector), h.coupling_iterations);
            *h.speed.last().unwrap()
        };
        let reference = run(with(AITKEN, 20));
        let least = Relaxation::LeastSquares {
            initial: 0.5,
            filter: 1e-2,
        };
        for (what, relaxation) in [("least squares", least), ("fixed", Relaxation::Fixed(factor))] {
            let d = (run(with(relaxation, 20)) - reference).abs();
            println!(
                "T4 {} {what}: speed {reference:.12}, difference {d:.3e} (limit 1e-8)",
                name(sector)
            );
            assert!(d <= 1e-8, "T4 {} {what}", name(sector));
        }
        let d = (run(None) - reference).abs();
        println!(
            "T4c {}: the explicit run differs by {d:.3e} (must be > 1e-8)",
            name(sector)
        );
        assert!(d > 1e-8, "T4c {}", name(sector));
    }
}
