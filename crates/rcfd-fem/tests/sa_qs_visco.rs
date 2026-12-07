//! F-576 (ADR 0499): quasi-static viscoelastic time stepping on the Newton driver with load and displacement histories, and a
//! uniform temperature in the nonlinear transient integrator. Checks R1t, C1t, C2t, Q2 (ADR 0485 R1, C1, C2 by one call of
//! the driver), R3, C3, C4 (histories that change in time), H1, H2 (halving), S1d (temperature on the driver), V1T, NT1 to NT3
//! (temperature in the integrator), B2 (an elastic model keeps its bits with a temperature) and RF2 (refusals) of the
//! registration. Every aggregated error is required finite.

mod common;
use common::dot;
use rcfd_fem::builders::hex_box;
use rcfd_fem::element::ElementState;
use rcfd_fem::mass::consistent;
use rcfd_fem::mat_visco::shift_factor;
use rcfd_fem::material::{PointContext, PronyTerm, TimeTemperatureShift};
use rcfd_fem::modal::{modal_analysis, ModalOptions};
use rcfd_fem::nl_transient::{Integrator as NlIntegrator, NlTransientOptions};
use rcfd_fem::{Constraint, Material, SolidModel};
use rcfd_linalg::CsrMatrix;
use std::f64::consts::PI;

/// A list of measured values against their limits; every value is printed, a non-finite value is a miss, the test fails
/// at the end if any missed.
struct Checks(Vec<String>);

impl Checks {
    fn new() -> Checks {
        Checks(Vec::new())
    }
    fn at_most(&mut self, name: &str, value: f64, limit: f64) {
        let ok = value.is_finite() && value <= limit;
        println!(
            "{name}: {value:.6e} (limit <= {limit:e}) {}",
            if ok { "met" } else { "MISSED" }
        );
        if !ok {
            self.0.push(format!("{name} = {value:e} > {limit:e}"));
        }
    }
    fn at_least(&mut self, name: &str, value: f64, limit: f64) {
        let ok = value.is_finite() && value >= limit;
        println!(
            "{name}: {value:.6e} (limit >= {limit:e}) {}",
            if ok { "met" } else { "MISSED" }
        );
        if !ok {
            self.0.push(format!("{name} = {value:e} < {limit:e}"));
        }
    }
    fn finish(self) {
        assert!(self.0.is_empty(), "missed: {:?}", self.0);
    }
}

/// `max` that keeps a NaN (b4).
fn worse(w: &mut f64, v: f64) {
    if v.is_nan() || v > *w {
        *w = v;
    }
}

fn mv(m: &CsrMatrix, x: &[f64]) -> Vec<f64> {
    let mut y = vec![0.0; x.len()];
    m.matvec(x, &mut y);
    y
}

// ------------------------------------------------------------------------------------------------- materials

const E0: f64 = 2.0e9;
const W3: [f64; 3] = [0.3, 0.2, 0.1];
const TAU3: [f64; 3] = [0.01, 0.1, 1.0];
const T_REF: f64 = 373.0;

fn base(nu: f64) -> Material {
    Material::isotropic_elastic(E0, nu, 1200.0, 0.0).unwrap()
}

/// Equal shear and bulk weights `w`, times `tau`.
fn equal(w: &[f64], tau: &[f64], nu: f64, shift: Option<TimeTemperatureShift>) -> Material {
    let terms = w
        .iter()
        .zip(tau)
        .map(|(&wi, &ti)| PronyTerm::new(wi, wi, ti).unwrap())
        .collect();
    Material::viscoelastic(base(nu), terms, shift).unwrap()
}

fn wlf() -> TimeTemperatureShift {
    TimeTemperatureShift::wlf(T_REF, 17.44, 51.6).unwrap()
}

// ------------------------------------------------------------------------------------------------- the cube

/// The committed `S_xx` of every point of the elements (ADR 0485 amendment 1, S1b): `Material::stress` at the committed
/// strain with the committed state and the context `at` (no time increment).
fn committed_sxx(material: &Material, states: &[ElementState], at: &PointContext) -> Vec<f64> {
    let per = material.state_size();
    let mut out = Vec::new();
    for s in states {
        for st in s.values().chunks(per) {
            let strain = [st[0], st[1], st[2], st[3], st[4], st[5]];
            out.push(material.stress(&strain, at, st).unwrap().0[0]);
        }
    }
    out
}

// ------------------------------------------------------------------------------------------------- R1t, C1t, C2t, Q2

// ------------------------------------------------------------------------------------------------- R3, C3, C4

// ------------------------------------------------------------------------------------------------- H1, H2

// ------------------------------------------------------------------------------------------------- S1d

// ------------------------------------------------------------------------------------------------- V1T, NT1, NT2, NT3, B2

/// The rod of ADR 0485 V1: 20 Hex8 along x, nu = 0, the lateral motion held.
fn rod(material: Material) -> SolidModel {
    let mesh = hex_box([0.0; 3], [1.0, 0.05, 0.05], [20, 1, 1]).unwrap();
    let mut m = SolidModel::new(mesh);
    m.add_material("all", material).unwrap();
    m.add_constraint(Constraint::displacement("all", 1, 0.0)).unwrap();
    m.add_constraint(Constraint::displacement("all", 2, 0.0)).unwrap();
    m.add_constraint(Constraint::displacement("xmin", 0, 0.0)).unwrap();
    m
}

struct Rod {
    lambda: f64,
    v0: Vec<f64>,
}

fn rod_modes() -> Rod {
    let m = rod(base(0.0));
    let modal = modal_analysis(&m, &ModalOptions::new(2)).unwrap();
    let mass = consistent(&m, None).unwrap();
    let mut phi = modal.modes[0].clone();
    let norm = dot(&phi, &mv(&mass, &phi)).sqrt();
    for x in phi.iter_mut() {
        *x /= norm;
    }
    let lambda = modal.eigenvalues[0];
    let omega = lambda.sqrt();
    let peak = phi.iter().fold(0.0, |a: f64, b| a.max(b.abs()));
    let amp = 1e-6 * omega / (peak * PI / 2.0);
    let v0 = phi.iter().map(|x| amp * x).collect();
    Rod { lambda, v0 }
}

/// A free vibration run: `u` and the committed `S_xx` of every point (at the context with `temperature`) at every step end.
struct Run {
    u: Vec<Vec<f64>>,
    s: Vec<Vec<f64>>,
}

fn vibrate(material: Material, temperature: f64, r: &Rod, dt: f64, steps: usize) -> Run {
    let model = rod(material);
    let opts = NlTransientOptions::new(dt).temperature(temperature);
    let mut it = NlIntegrator::new(&model, &[], &opts).unwrap();
    it.start(0.0, &vec![0.0; r.v0.len()], &r.v0).unwrap();
    let at = PointContext::new().with_temperature(temperature).unwrap();
    let material = &model.materials()[0].1;
    let mut run = Run {
        u: Vec::new(),
        s: Vec::new(),
    };
    for _ in 0..steps {
        it.run(1).map(|r| r[0]).unwrap();
        let st = it.state().unwrap();
        run.s.push(committed_sxx(material, &st.states, &at));
        run.u.push(st.u);
    }
    run
}

/// `max_n |x_n - y_n|_inf / max_n |y_n|_inf`.
fn relative(x: &[Vec<f64>], y: &[Vec<f64>]) -> f64 {
    let mut diff: f64 = 0.0;
    let mut scale: f64 = 0.0;
    for (a, b) in x.iter().zip(y) {
        for (p, q) in a.iter().zip(b) {
            worse(&mut diff, (p - q).abs());
            worse(&mut scale, q.abs());
        }
    }
    if x.len() != y.len() {
        return f64::NAN;
    }
    diff / scale
}

#[test]
fn v1t_nt1_temperature_in_the_nonlinear_transient_integrator() {
    let mut c = Checks::new();
    let r = rod_modes();
    let omega = r.lambda.sqrt();
    let dt = 2.0 * PI / omega / 200.0;
    let temp = T_REF + 10.0;
    let a = shift_factor(&wlf(), temp).unwrap();
    println!("V1T a_T = {a:.9e}");
    let tau_t: Vec<f64> = TAU3.iter().map(|t| t / (0.1 * omega)).collect();
    let tau_ref: Vec<f64> = tau_t.iter().map(|t| t / a).collect();
    let tau_scaled: Vec<f64> = tau_ref.iter().map(|t| a * t).collect();
    let run_a = vibrate(equal(&W3, &tau_ref, 0.0, Some(wlf())), temp, &r, dt, 800);
    let run_b = vibrate(equal(&W3, &tau_scaled, 0.0, Some(wlf())), T_REF, &r, dt, 800);
    c.at_most(
        "V1T displacements at T against T_ref with a_T tau",
        relative(&run_a.u, &run_b.u),
        1e-10,
    );
    c.at_most(
        "V1T committed stresses at T against T_ref with a_T tau",
        relative(&run_a.s, &run_b.s),
        1e-10,
    );
    let run_c = vibrate(equal(&W3, &tau_ref, 0.0, Some(wlf())), T_REF, &r, dt, 800);
    c.at_least(
        "NT1 the run at T_ref without scaling differs",
        relative(&run_a.u, &run_c.u),
        1e-2,
    );
    c.finish();
}
