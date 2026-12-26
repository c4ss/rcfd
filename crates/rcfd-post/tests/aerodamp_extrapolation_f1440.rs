//! F-1440 (ADR 1575 D6): the aerodynamic damping extrapolated over two time steps, on a mock whose added-mass force lags as
//! the implicit Euler step of a flow does. It has no damping of its own: checks E1 (the closed form) and E2 (what is left).

use rcfd_core::vec3::Vec3;
use rcfd_fv::cosim::{Fluid, Participant};
use rcfd_post::aerodamp_extrapolation::run_point_extrapolated;
use rcfd_post::aerodamp_points::{force_digest, BaseSettings, DrivenMode, DriverSettings, OperatingPoint};
use std::f64::consts::PI;

const ADDED: f64 = 0.7;
const MASS: f64 = 2.0;
const OMEGA: f64 = 11.0;
const Q0: f64 = 1e-2;

/// `-m_a (V_n - V_(n-1))/dt` along y on one face; time, displacement, velocity, force.
#[derive(Default)]
struct Mock {
    now: [f64; 4],
    kept: [f64; 4],
}

impl Participant for Mock {
    fn name(&self) -> &str {
        "mock"
    }
    fn time(&self) -> f64 {
        self.now[0]
    }
    fn checkpoint(&mut self) -> Result<(), String> {
        self.kept = self.now;
        Ok(())
    }
    fn restore(&mut self) -> Result<(), String> {
        self.now = self.kept;
        Ok(())
    }
}

impl Fluid for Mock {
    fn point_coordinates(&self) -> Vec<Vec3> {
        vec![[0.0; 3], [1.0, 0.0, 0.0], [1.0, 0.0, 1.0], [0.0, 0.0, 1.0]]
    }
    fn face_points(&self) -> Vec<Vec<usize>> {
        vec![vec![0, 1, 2, 3]]
    }
    fn forces(&self) -> Result<Vec<Vec3>, String> {
        Ok(vec![[0.0, self.now[3], 0.0]])
    }
    fn advance(&mut self, dt: f64, displacements: &[Vec3]) -> Result<Vec<Vec3>, String> {
        let d = displacements.iter().map(|p| p[1]).sum::<f64>() / 4.0;
        let v = (d - self.now[1]) / dt;
        self.now = [self.now[0] + dt, d, v, -ADDED * (v - self.now[2]) / dt];
        self.forces()
    }
}

/// Added mass and damping at `n` steps per cycle: the second backward difference lags by one step.
fn closed_form(n: f64) -> [f64; 2] {
    let theta = 2.0 * PI / n;
    let size = ADDED * (2.0 * (0.5 * theta).sin() / theta).powi(2);
    [size * theta.cos(), OMEGA * size * theta.sin()]
}

#[test]
fn e_the_extrapolation_takes_the_first_order_of_the_step_out() {
    let settings = DriverSettings::new(BaseSettings {
        dt: 0.01,
        max_steps: 10,
        settled_steps: 2,
        tolerance: 0.0,
    });
    let point = OperatingPoint {
        name: "rest".into(),
        inflow_speed: 0.0,
        rotation_speed: 0.0,
    };
    let mode = DrivenMode {
        name: "heave".into(),
        shape: vec![[0.0, 1.0, 0.0]; 4],
        shape_imag: None,
        omega: OMEGA,
        modal_mass: MASS,
        amplitude: Q0,
    };
    let mut result = run_point_extrapolated(&mut Mock::default(), &point, &[mode], &settings, force_digest).unwrap();
    let r = result.modes.remove(0).1.unwrap();

    let (one, two) = (closed_form(40.0), closed_form(80.0));
    let [added, damping] = [0, 1].map(|i| 2.0 * two[i] - one[i]);
    let ratio = |m: f64, c: f64| c / (2.0 * OMEGA * (MASS + m));
    let single = ratio(one[0], one[1]);
    let rows = [
        ("added mass", r.added_mass, added),
        ("stiffness", r.stiffness, -OMEGA * OMEGA * added),
        ("damping", r.damping, damping),
        ("work", r.work_per_cycle, -PI * OMEGA * Q0 * Q0 * damping),
        ("damping ratio", r.damping_ratio, ratio(added, damping)),
        ("share", r.step_share, 1.0 - ratio(added, damping) / single),
        ("single run", r.coarse.damping_ratio, single),
        (
            "share of the finer run",
            r.step_share_fine,
            1.0 - ratio(added, damping) / ratio(two[0], two[1]),
        ),
    ];
    let mut missed = Vec::new();
    for (name, got, want) in rows {
        let error = ((got - want) / want).abs();
        println!("E1: {name}: {got:.12e}, closed form {want:.12e}, {error:.2e}");
        if error.is_nan() || error > 1e-10 {
            missed.push(format!("{name}: {error:e}"));
        }
    }
    let left = (r.damping / r.coarse.damping).abs();
    println!(
        "E2: {left:.3e} of the damping of the single run is left; its share was estimated as {:.3}",
        r.coarse.step_share_estimate
    );
    assert!(missed.is_empty(), "E1: {missed:?}");
    assert!(left <= 0.05, "E2: {left:e}");
}
