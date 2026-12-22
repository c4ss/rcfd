//! F-1047 (ADR 1286): BDF2 on `[mesh.sliding]` through `Simulation::set_sliding_time_scheme`, with a solved rotor and k-omega
//! SST. I1 (one sub-iteration is the explicit step), I2 (two trials at one speed are one), I3 (a step that stops leaves the
//! state of its start), I4 (the run is not Euler's) and R1 (refusals). Limits as registered in ADR 1286 before this code ran.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_fv::ddt::TimeScheme;
use rcfd_fv::fsi::Relaxation;
use rcfd_fv::motion_coupling::RotationCoupling;

/// The flows of ADR 1283's T, a solved rotor from speed 1.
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
@KIND@
axis = [0.0, 0.0, 1.0]

[physics]
nu = 1e-3

[initial]
velocity_expression_x = "@UX@"
velocity_expression_y = "@UY@"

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
const AITKEN: Relaxation = Relaxation::Aitken { initial: 0.5, max: 2.0 };

fn text(sector: bool, kind: &str) -> String {
    // the plane strain on the annulus, ADR 0646's field on the sector
    let (ux, uy) = if sector {
        let e = |s: &str| {
            s.replace('R', "sqrt((x / 1 [m])^2 + (y / 1 [m])^2)")
                .replace('T', "atan2(y / 1 [m], x / 1 [m])")
        };
        (
            e("0.08333333333333333 [m/s] * (6 * (R^2 - 1) * (4 - R^2) / R * cos(6 * T) * cos(T) + 2 * R * (5 - 2 * R^2) * sin(6 * T) * sin(T))"),
            e("0.08333333333333333 [m/s] * (6 * (R^2 - 1) * (4 - R^2) / R * cos(6 * T) * sin(T) - 2 * R * (5 - 2 * R^2) * sin(6 * T) * cos(T))"),
        )
    } else {
        ("0.5 [1/s] * x".to_string(), "-0.5 [1/s] * y".to_string())
    };
    CASE.replace("@GEN@", if sector { SECTOR } else { ANNULUS })
        .replace("@KIND@", kind)
        .replace("@UX@", &ux)
        .replace("@UY@", &uy)
}

fn build(text: &str) -> Result<Simulation, String> {
    let c = Case::parse_toml(text).map_err(|e| format!("{e:?}"))?;
    Simulation::new(&c).map_err(|e| format!("{e:?}"))
}

fn with(relaxation: Relaxation, max_iterations: usize) -> Option<RotationCoupling> {
    Some(RotationCoupling {
        relaxation,
        tolerance: 1e-10,
        torque_scale: 1e-3,
        max_iterations,
    })
}

fn sim(sector: bool, inertia: f64, scheme: TimeScheme, coupling: Option<RotationCoupling>) -> Simulation {
    let kind = format!("kind = \"solved\"\ninertia = {inertia:?}\ninitial = {{ angular_velocity = 1.0 }}");
    let mut s = build(&text(sector, &kind)).unwrap();
    s.set_sliding_time_scheme(scheme).unwrap();
    s.set_rotation_coupling(coupling).unwrap();
    s
}

fn step(s: &mut Simulation) {
    s.step();
    assert!(s.failure().is_none(), "{:?}", s.failure());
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
    let own = bits(a);
    own.iter().zip(b).filter(|(x, y)| x != y).map(|(x, _)| x.0).collect()
}

const BDF2: TimeScheme = TimeScheme::Bdf2;

#[test]
fn i1_i4_one_sub_iteration_is_the_explicit_step_and_not_eulers() {
    for sector in [false, true] {
        let mut explicit = sim(sector, 1e-3, BDF2, None);
        let mut one = sim(sector, 1e-3, BDF2, with(AITKEN, 1));
        let mut euler = sim(sector, 1e-3, TimeScheme::ImplicitEuler, None);
        for n in 0..10 {
            [&mut explicit, &mut one, &mut euler].into_iter().for_each(step);
            let d = differ(&one, &bits(&explicit));
            assert!(d.is_empty(), "I1 sector {sector} step {n}: {d:?} differ");
        }
        let d = differ(&euler, &bits(&explicit));
        println!("I1 sector {sector}: 10 steps, equal bits; I4: {d:?} differ from Euler's");
        assert!(["velocity", "pressure", "flux", "k", "omega", "motion"]
            .iter()
            .all(|x| d.contains(x)));
    }
}

/// V1 with SST: the first BDF2 step after Euler steps is the Euler step (added after the run, ADR 1286 addendum).
#[test]
fn v1_the_first_step_after_euler_steps_is_the_euler_step() {
    let euler = TimeScheme::ImplicitEuler;
    let (mut a, mut b) = (sim(false, 1e-3, euler, None), sim(false, 1e-3, euler, None));
    for _ in 0..3 {
        step(&mut a);
        step(&mut b);
    }
    a.set_sliding_time_scheme(BDF2).unwrap();
    step(&mut a);
    step(&mut b);
    let d = differ(&a, &bits(&b));
    assert!(d.is_empty(), "V1: {d:?} differ");
    step(&mut a);
    step(&mut b);
    assert!(differ(&a, &bits(&b)).contains(&"omega"));
}

/// With the inertia 1e200 the torque does not move the speed, so every trial of a step is the explicit step.
#[test]
fn i2_two_trials_at_one_speed_are_one() {
    for sector in [false, true] {
        let mut explicit = sim(sector, 1e200, BDF2, None);
        let mut two = sim(sector, 1e200, BDF2, with(Relaxation::Fixed(1.0), 20));
        for n in 0..5 {
            step(&mut explicit);
            step(&mut two);
            let d = differ(&two, &bits(&explicit));
            let i = *two.motion_histories()[0].coupling_iterations.last().unwrap();
            println!("I2 sector {sector} step {n}: {i} iterations, differ: {d:?}");
            assert!(d.is_empty() && i == 2);
        }
    }
}

#[test]
fn i3_a_step_that_stops_leaves_the_state_of_its_start() {
    for sector in [false, true] {
        let good = with(AITKEN, 20);
        let (mut run, mut clean) = (sim(sector, 1e-3, BDF2, good), sim(sector, 1e-3, BDF2, good));
        for _ in 0..3 {
            step(&mut run);
            step(&mut clean);
        }
        let before = bits(&run);
        run.set_rotation_coupling(with(Relaxation::Fixed(0.1), 3)).unwrap();
        run.step();
        let e = run.failure().expect("I3: the step converged").to_string();
        assert!(e.contains("did not converge in 3 iterations"), "I3: {e}");
        let d = differ(&run, &before);
        assert!(d.is_empty(), "I3 sector {sector}: {d:?} not restored");
        run.set_rotation_coupling(good).unwrap();
        for n in 0..3 {
            run.step();
            step(&mut clean);
            let d = differ(&run, &bits(&clean));
            assert!(d.is_empty(), "I3 sector {sector} step {n} after the stop: {d:?} differ");
        }
        println!("I3 sector {sector}: restored, three further steps equal");
    }
}

/// The planar slider of ADR 1035.
const PLANAR: &str = r#"[mesh]
generator = "box_2d"
nx = 20
ny = 16
lx = 1.0
ly = 1.0
periodic_x = true

[mesh.sliding]

[mesh.sliding.planar]
slide_velocity = 1.0
stator_nx = 16

[physics]
nu = 0.1

[boundaries.ymin]
velocity = "fixed"

[boundaries.ymax]
velocity = "fixed"

[solver]
algorithm = "piso"
dt = 0.00493
end_time = 10.0
"#;

/// Every combination is refused by the case or by the switch; the switch then leaves the run on Euler.
#[test]
fn r1_unchecked_combinations_are_refused() {
    let turning = "kind = \"prescribed\"\nangular_velocity = 1.0";
    let base = text(false, turning);
    let sst =
        "[turbulence]\nmodel = \"k_omega_sst\"\nk_initial = 0.01\nomega_initial = 5.0\nwall_omega = \"automatic\"\n";
    let laminar = base.replace(sst, "");
    assert_ne!(base, laminar);
    let sliding = "[mesh.sliding]\nmotion = \"rotor\"\n";
    let mut s = build(&laminar).unwrap();
    s.set_sliding_time_scheme(BDF2).unwrap();
    assert!(s.set_sliding_time_scheme(TimeScheme::Bdf2Bounded).is_err());
    s.set_sliding_time_scheme(TimeScheme::ImplicitEuler).unwrap();
    let solver = |k: &str| laminar.replace("[solver]\n", &format!("[solver]\n{k}\n"));
    let cases = [
        ("the planar slider", PLANAR.to_string()),
        ("a frozen join", laminar.replace(sliding, "").replace(
            &format!("[motions.rotor]\nregion = \"rotor\"\n{turning}\naxis = [0.0, 0.0, 1.0]\n"), "")),
        ("an angle expression", text(false, "kind = \"prescribed\"\nangle_expression = \"0.5 * sin(t / 1 [s])\"")),
        ("a radial inlet", laminar.replace(sliding, &format!("{sliding}\n[mesh.sliding.radial_inlet]\nvelocity = 0.1\n"))),
        ("a turning wall at rest", laminar
            .replace(sliding, &format!("{sliding}\n[mesh.sliding.pressure]\nturning_walls = [\"outer\"]\n"))
            .replace("[boundaries.outer]\nvelocity = \"fixed\"", "[boundaries.outer]\nvelocity = \"moving_wall\"\nwall_rotation_rate = 0.5\nwall_velocity_projection = \"tangential\"")),
        ("step doubling", solver("error_tolerance = 1e-3")),
        ("the adaptive corrector count", solver("corrector_control = \"adaptive\"")),
        ("the consistent correctors", laminar.replace("[solver]\n", "[solver.consistent_correctors]\nenabled = true\n\n[solver]\n")),
        ("the fractional step", solver("time_advance = \"fractional_step\"").replace("\"pimple\"\nn_outer = 2", "\"piso\"")),
        ("the case key", solver("time_scheme = \"bdf2\"")),
    ];
    for (what, t) in cases {
        assert_ne!(t, laminar, "{what}");
        let said = match build(&t) {
            Err(e) => format!("by the case: {e}"),
            Ok(mut s) => {
                let e = s.set_sliding_time_scheme(BDF2).expect_err(what);
                assert_eq!(
                    s.pimple_solver().unwrap().settings.time_scheme,
                    TimeScheme::ImplicitEuler
                );
                format!("by the switch: {e}")
            }
        };
        println!("R1 {what}: {}", said.chars().take(230).collect::<String>());
    }
}
