//! F-572 (ADR 0560): arc-length with a follower reference load (L1 to L3: the ring of ADR 0480 under the follower pressure
//! alone, against the load-controlled path of ADR 0480 at the common load factors), the unsymmetric factor of the tangent on
//! a free-edged follower load (U1 to U5: the cantilever plate, its quadratic rate, the symmetric control, the arc-length
//! trace with both options), and the refusals (C2). Each registered run is made once; a miss stays as an ignored
//! `*_known_miss` test with its limit.

use rcfd_fem::builders::hex_box;
use rcfd_fem::follower::FollowerPressure;
use rcfd_fem::hex20::upgrade_to_hex20;
use rcfd_fem::nonlinear::{solve_with, DriverExtensions, NewtonOptions};
use rcfd_fem::{Constraint, Material, SolidModel};

struct Checks {
    failed: Vec<String>,
}

impl Checks {
    fn new() -> Checks {
        Checks { failed: Vec::new() }
    }
    fn at_most(&mut self, name: &str, value: f64, limit: f64) {
        let ok = value <= limit;
        println!(
            "{name}: {value:.6e} (limit <= {limit:e}) {}",
            if ok { "met" } else { "MISSED" }
        );
        if !ok {
            self.failed.push(format!("{name}: {value:e} > {limit:e}"));
        }
    }
    fn at_least(&mut self, name: &str, value: f64, limit: f64) {
        let ok = value >= limit;
        println!(
            "{name}: {value:.6e} (limit >= {limit:e}) {}",
            if ok { "met" } else { "MISSED" }
        );
        if !ok {
            self.failed.push(format!("{name}: {value:e} < {limit:e}"));
        }
    }
    fn holds(&mut self, name: &str, ok: bool, detail: &str) {
        println!("{name}: {detail} {}", if ok { "met" } else { "MISSED" });
        if !ok {
            self.failed.push(format!("{name}: {detail}"));
        }
    }
    fn finish(self) {
        assert!(self.failed.is_empty(), "missed: {:?}", self.failed);
    }
}

const E: f64 = 2.0e11;

fn material() -> Material {
    Material::isotropic_elastic(E, 0.0, 7850.0, 0.0).unwrap()
}

fn max_abs(v: &[f64]) -> f64 {
    v.iter().fold(0.0f64, |m, x| m.max(x.abs()))
}

fn rel_diff(a: &[f64], b: &[f64]) -> f64 {
    let d = a.iter().zip(b).fold(0.0f64, |m, (x, y)| m.max((x - y).abs()));
    d / max_abs(b)
}

/// `Q = max r_(k+1) / r_k^2` over `k >= 1` with `r_k <= 1e-2` (reading (a3)).
fn quadratic_constant<'a>(histories: impl IntoIterator<Item = &'a Vec<f64>>) -> f64 {
    let mut q: f64 = 0.0;
    for r in histories {
        for k in 1..r.len().saturating_sub(1) {
            if r[k] <= 1e-2 {
                q = q.max(r[k + 1] / (r[k] * r[k]));
            }
        }
    }
    q
}

fn fmt_residuals(r: &[f64]) -> String {
    r.iter().map(|x| format!("{x:.2e}")).collect::<Vec<_>>().join(" ")
}

// ------------------------------------------------------------------------------------------------------- plate

/// The cantilever plate of D5.
fn plate() -> SolidModel {
    let mesh = hex_box([0.0; 3], [1.0, 0.1, 0.05], [10, 1, 1]).unwrap();
    let mesh = upgrade_to_hex20(&mesh).unwrap().0;
    let mut m = SolidModel::new(mesh);
    m.add_material("all", material()).unwrap();
    for c in 0..3 {
        m.add_constraint(Constraint::displacement("xmin", c, 0.0)).unwrap();
    }
    m
}

/// `p = E t^3/(2 L^3)` of D5.
fn p_plate() -> f64 {
    E * 0.05f64.powi(3) / 2.0
}

#[test]
fn u1_u2_u3_plate_unsymmetric_factor_rate() {
    let mut ck = Checks::new();
    let model = plate();
    let fp = FollowerPressure::new(&model, "zmax", p_plate()).unwrap();
    let run = |o: NewtonOptions| {
        let ext = DriverExtensions {
            contributions: vec![&fp],
            step_control: None,
        };
        solve_with(&model, &[], &[], &o, ext)
    };
    let u1 = run(NewtonOptions::new(5).unsymmetric(true));
    let u2 = run(NewtonOptions::new(5));
    match (&u1, &u2) {
        (Ok(a), Ok(b)) => {
            for (name, r) in [("U1 unsymmetric", a), ("U2 symmetric", b)] {
                for s in &r.steps {
                    println!(
                        "{name} lambda {:.3} halvings {}: {}",
                        s.load_factor,
                        s.halvings,
                        fmt_residuals(&s.residuals)
                    );
                }
            }
            ck.at_most(
                "U1 Q unsymmetric",
                quadratic_constant(a.steps.iter().map(|s| &s.residuals)),
                1e4,
            );
            let its = a.steps.iter().map(|s| s.residuals.len() - 1).max().unwrap();
            ck.at_most("U1i iterations per step (largest)", its as f64, 7.0);
            ck.at_least(
                "U2 Q symmetric (control)",
                quadratic_constant(b.steps.iter().map(|s| &s.residuals)),
                1e5,
            );
            ck.at_most(
                "U3 final states of U1 and U2",
                rel_diff(a.result.displacement_values(), b.result.displacement_values()),
                1e-6,
            );
        }
        _ => ck.holds(
            "U1, U2 runs",
            false,
            &format!("{:?} {:?}", u1.as_ref().err(), u2.as_ref().err()),
        ),
    }
    ck.finish();
}
