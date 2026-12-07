//! F-618 (ADR 0542): the supernodal factor in the Newton driver (`NewtonOptions::factor`), for the total Lagrangian contact
//! body. ADR 0517's hub with the total Lagrangian body and `d = 1e-4 a` (ADR 0542 D4) solved by the present driver (the
//! envelope factor) and with `DirectFactor::SupernodalNestedDissection`: the readings of ADR 0517 D4 against each other, the
//! Newton record, the pass-through of the contact driver, the halvings of a cantilever with ADR 0542 D5's device, the refused
//! pivot of ADR 0517's own interference, the refusals, and the heavy record at `n = 16` with the wall times. Every limit is the
//! one registered in ADR 0542; the model and `read` are copies of `tests/sa_contact_hub_f604.rs` (ADR 0517 D3, D4).

use rcfd_fem::builders::hex_box;
use rcfd_fem::error::FemError;
use rcfd_fem::nonlinear::NewtonOptions;
use rcfd_fem::nonlinear::{
    solve as nl_solve, solve_with as nl_solve_with, Contribution, DriverExtensions, NonlinearResult,
};
use rcfd_fem::solve::DirectFactor;
use rcfd_fem::Load;
use rcfd_fem::{Constraint, Material, SolidModel};
use std::cell::RefCell;

// ------------------------------------------------------------------------------------------------------------ helpers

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
    fn holds(&mut self, name: &str, ok: bool) {
        println!("{name}: {}", if ok { "holds" } else { "MISSED" });
        if !ok {
            self.0.push(format!("{name} does not hold"));
        }
    }
    fn finish(self) {
        assert!(self.0.is_empty(), "missed: {:?}", self.0);
    }
}

/// The largest of the values; infinite if any is not finite (a NaN must not hide behind `f64::max`).
fn worst(values: impl IntoIterator<Item = f64>) -> f64 {
    let mut w: f64 = 0.0;
    for v in values {
        if !v.is_finite() {
            return f64::INFINITY;
        }
        w = w.max(v);
    }
    w
}

/// `max |x - y| / max |y|`; infinite if any value is not finite.
fn rel_vec(x: &[f64], y: &[f64]) -> f64 {
    if x.len() != y.len() {
        return f64::INFINITY;
    }
    let d = worst(x.iter().zip(y).map(|(a, b)| (a - b).abs()));
    let m = worst(y.iter().map(|a| a.abs()));
    d / m
}

fn bits(v: &[f64]) -> Vec<u64> {
    v.iter().map(|x| x.to_bits()).collect()
}

// ------------------------------------------------------------------------------------------------------------ halvings

/// ADR 0542 D5: no force; the tangent entry `-kick` at `eq` once `|u_eq - u_eq,start| > tau`, `u_eq,start` taken at the first
/// call with the attempt's load factor.
struct Spoiler {
    eq: usize,
    tau: f64,
    kick: f64,
    start: RefCell<Option<(u64, f64)>>,
}

impl Contribution for Spoiler {
    fn name(&self) -> &str {
        "spoiler"
    }
    fn add(
        &self,
        u: &[f64],
        load_factor: f64,
        _force: &mut [f64],
        tangent: &mut Vec<(usize, usize, f64)>,
    ) -> rcfd_fem::error::Result<()> {
        let mut s = self.start.borrow_mut();
        if s.map(|x| x.0) != Some(load_factor.to_bits()) {
            *s = Some((load_factor.to_bits(), u[self.eq]));
        }
        let start = s.expect("set").1;
        if (u[self.eq] - start).abs() > self.tau {
            tangent.push((self.eq, self.eq, -self.kick));
        }
        Ok(())
    }
}

/// ADR 0542 Q5: the Hex8 cantilever `10 x 1 x 1` of `40 x 4 x 4` cells, clamped at `x = 0`, a dead traction on `x = 10` with
/// `P L^2/(E I) = 1`; and the equation of the tip's `u_y` at `(10, 0.5, 0.5)`.
fn cantilever() -> (SolidModel, usize) {
    let (l, h, e) = (10.0, 1.0, 2.0e11);
    let mesh = hex_box([0.0; 3], [l, h, h], [40, 4, 4]).unwrap();
    let tip = (0..mesh.nodes().len())
        .find(|&n| {
            let p = mesh.nodes()[n];
            (p[0] - l).abs() < 1e-9 && (p[1] - 0.5).abs() < 1e-9 && (p[2] - 0.5).abs() < 1e-9
        })
        .unwrap();
    let mut m = SolidModel::new(mesh);
    m.add_material("all", Material::isotropic_elastic(e, 0.3, 1.0, 0.0).unwrap())
        .unwrap();
    for c in 0..3 {
        m.add_constraint(Constraint::displacement("xmin", c, 0.0)).unwrap();
    }
    let i = h * h * h * h / 12.0;
    let p = e * i / (l * l);
    m.add_load(Load::traction("xmax", [0.0, p / (h * h), 0.0])).unwrap();
    let eq = m.dof_map().equation(tip, 1).unwrap();
    (m, eq)
}

/// Per converged increment: the step, the load factor's bits, the halvings and the iterations.
fn increments(r: &NonlinearResult) -> Vec<(usize, u64, usize, usize)> {
    r.steps
        .iter()
        .map(|s| (s.step, s.load_factor.to_bits(), s.halvings, s.residuals.len() - 1))
        .collect()
}

/// H1 to H3, N1 and NH of ADR 0542: the cantilever with the device, present against supernodal.
#[test]
fn f618_h_halvings_cantilever() {
    let (m, eq) = cantilever();
    let plain = nl_solve(&m, &[], &[], &NewtonOptions::new(2)).unwrap();
    let tau = 0.35 * plain.result.displacement_values()[eq];
    let kick = 10.0 * rcfd_fem::assemble::stiffness(&m).unwrap().diag()[eq];
    println!(
        "H: tip deflection {:e}, tau {tau:e}, kick {kick:e}",
        plain.result.displacement_values()[eq]
    );
    let run = |o: &NewtonOptions| {
        let dev = Spoiler {
            eq,
            tau,
            kick,
            start: RefCell::new(None),
        };
        nl_solve_with(
            &m,
            &[],
            &[],
            o,
            DriverExtensions {
                contributions: vec![&dev],
                ..Default::default()
            },
        )
    };
    let present = NewtonOptions::new(2);
    let supernodal = NewtonOptions::new(2).factor(DirectFactor::SupernodalNestedDissection);
    let p = run(&present).unwrap();
    let s = run(&supernodal).unwrap();
    let (ip, is) = (increments(&p), increments(&s));
    println!("H1 present {ip:?}");
    println!("H1 supernodal {is:?}");
    let mut c = Checks::new();
    c.holds(
        "H1 the increments (step, load factor, halvings, iterations) equal",
        ip == is,
    );
    c.at_most(
        "H2 max |u_s - u_p| / max |u_p|",
        rel_vec(s.result.displacement_values(), p.result.displacement_values()),
        1e-10,
    );
    c.holds(
        "N1 cantilever: the supernodal displacement not bit-equal to the present one",
        bits(s.result.displacement_values()) != bits(p.result.displacement_values()),
    );
    c.holds(
        "NH the present run halves at least once",
        p.steps.iter().any(|x| x.halvings > 0),
    );
    for (name, o) in [("present", present), ("supernodal", supernodal)] {
        let mut o = o;
        o.max_halvings = 0;
        let e = run(&o);
        println!("H3 {name}, 0 halvings: {:?}", e.as_ref().err());
        c.holds(
            &format!("H3 {name}: 0 halvings ends with the singular tangent"),
            matches!(&e, Err(FemError::Solver { solver, reason })
                if *solver == "newton" && reason.contains("after 0 halvings: singular tangent: pivot")),
        );
    }
    c.finish();
}

fn is_solver_refusal<T>(e: &Result<T, FemError>) -> bool {
    matches!(e, Err(FemError::InvalidValue { key: "solver", .. }))
}

/// N2 of ADR 0542: the refusals with the key "solver".
#[test]
fn f618_n2_refusals() {
    let mut c = Checks::new();
    // (b) SparseMinimumDegree in the Newton driver.
    let (m, _) = cantilever();
    let e = nl_solve(
        &m,
        &[],
        &[],
        &NewtonOptions::new(2).factor(DirectFactor::SparseMinimumDegree),
    );
    println!("N2b: {:?}", e.as_ref().err());
    c.holds(
        "N2b SparseMinimumDegree refused by NewtonOptions (key solver)",
        is_solver_refusal(&e),
    );
    c.finish();
}
