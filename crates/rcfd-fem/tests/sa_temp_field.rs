//! F-613 (ADR 0534): a nodal temperature field against time on the quasi-static driver and the nonlinear transient
//! integrator, with the multiplicative thermal strain of the material's expansion. Checks FE1, FE1s, FE1c (free expansion of
//! an unconstrained cube under a temperature step), FE2 (the step-end rule under a ramp), HB1, HB1u (the held cube at finite
//! strain), TG1 (the consistent tangent), LIN-h, LIN-t, LINo (the small-strain limit against the linear thermal path), UB1,
//! NCU, UB2 (a uniform field gives the bits of ADR 0526 without expansion), FEi, V3T, NC3 (the integrator) and RF4
//! (refusals) of the registration. Every aggregated error is required finite.

mod common;
use common::bits;
use rcfd_fem::builders::hex_box;
use rcfd_fem::nl_transient::{Integrator as NlIntegrator, NlTransientOptions};
use rcfd_fem::nonlinear::NewtonOptions;
use rcfd_fem::thermal::TemperatureFieldHistory;
use rcfd_fem::transient::Rayleigh;
use rcfd_fem::{Constraint, Material, SolidMesh, SolidModel};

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
    fn holds(&mut self, name: &str, ok: bool, detail: &str) {
        println!("{name}: {detail} {}", if ok { "met" } else { "MISSED" });
        if !ok {
            self.0.push(format!("{name}: {detail}"));
        }
    }
    fn finish(self) {
        assert!(self.0.is_empty(), "missed: {:?}", self.0);
    }
}

/// `max` that keeps a NaN (b9).
fn worse(w: &mut f64, v: f64) {
    if v.is_nan() || v > *w {
        *w = v;
    }
}

fn tight() -> NewtonOptions {
    let mut o = NewtonOptions::new(1);
    o.residual_tolerance = 1e-13;
    o.energy_tolerance = 1.0;
    o
}

/// `r_b = 2 frac(0.618034 b) - 1` (arithmetic 9).
fn r(b: usize) -> f64 {
    2.0 * (0.618034 * b as f64).fract() - 1.0
}

// ------------------------------------------------------------------------------------------------- the elastic cube

const E_S: f64 = 2.0e11;
const NU_S: f64 = 0.3;
const ALPHA: f64 = 1e-4;
const REF: f64 = 300.0;
const DT: f64 = 100.0;

fn steel(alpha: f64) -> Material {
    Material::isotropic_elastic(E_S, NU_S, 7850.0, alpha).unwrap()
}

/// The node of `mesh` at `x` (exact within 1e-12).
fn node_at(mesh: &SolidMesh, x: [f64; 3]) -> usize {
    mesh.nodes()
        .iter()
        .position(|p| (0..3).all(|i| (p[i] - x[i]).abs() < 1e-12))
        .expect("a node at the point")
}

/// The 3-2-1 support of ADR 0281 arithmetic 3 at the corners A = 0, B = (lx, 0, 0), C = (0, ly, 0).
fn three_two_one(mut mesh: SolidMesh, lx: f64, ly: f64, material: Material) -> SolidModel {
    let a = node_at(&mesh, [0.0, 0.0, 0.0]);
    let b = node_at(&mesh, [lx, 0.0, 0.0]);
    let c = node_at(&mesh, [0.0, ly, 0.0]);
    mesh.add_node_set("A", vec![a]).unwrap();
    mesh.add_node_set("B", vec![b]).unwrap();
    mesh.add_node_set("C", vec![c]).unwrap();
    let mut m = SolidModel::new(mesh);
    m.add_material("all", material).unwrap();
    for comp in 0..3 {
        m.add_constraint(Constraint::displacement("A", comp, 0.0)).unwrap();
    }
    m.add_constraint(Constraint::displacement("B", 1, 0.0)).unwrap();
    m.add_constraint(Constraint::displacement("B", 2, 0.0)).unwrap();
    m.add_constraint(Constraint::displacement("C", 2, 0.0)).unwrap();
    m
}

fn free_cube(material: Material) -> SolidModel {
    three_two_one(hex_box([0.0; 3], [1.0; 3], [2, 2, 2]).unwrap(), 1.0, 1.0, material)
}

/// `max |u_i - a X_i| / L` over the nodes and components (`X_A = 0`, `L = 1`).
fn expansion_error(model: &SolidModel, u: &[f64], a: f64) -> f64 {
    let dofs = model.dof_map();
    let mut w: f64 = 0.0;
    for (node, x) in model.mesh().nodes().iter().enumerate() {
        for c in 0..3 {
            let q = dofs.equation(node, c).unwrap();
            worse(&mut w, (u[q] - a * x[c]).abs());
        }
    }
    w
}

fn uniform(model: &SolidModel, t: f64) -> Vec<f64> {
    vec![t; model.mesh().nodes().len()]
}

// ------------------------------------------------------------------------------------------------- the tangent

// ------------------------------------------------------------------------------------------------- the small-strain limit

// ------------------------------------------------------------------------------------------------- ADR 0526 set-ups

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

// ------------------------------------------------------------------------------------------------- the rod (ADR 0526 V2T)

/// A run of the integrator: `u` and the bits of `u`, `v`, `a`, the internal force at every step end, the largest halving
/// count, the state bytes at the end.
#[derive(Default)]
struct Run {
    u: Vec<Vec<f64>>,
    bits: Vec<Vec<u64>>,
    halvings: usize,
    bytes: Vec<u8>,
}

fn advance(it: &mut NlIntegrator, steps: usize, run: &mut Run) {
    for _ in 0..steps {
        let r = it.run(1).map(|r| r[0]).unwrap();
        run.halvings = run.halvings.max(r.halvings);
        let st = it.state().unwrap();
        let mut v = st.u.clone();
        v.extend_from_slice(&st.v);
        v.extend_from_slice(&st.a);
        v.extend_from_slice(&st.internal_force);
        run.bits.push(bits(&v));
        run.u.push(st.u);
    }
    run.bytes = it.state().unwrap().to_bytes();
}

fn vibrate(model: &SolidModel, options: &NlTransientOptions, u0: &[f64], v0: &[f64], steps: usize) -> Run {
    let mut it = NlIntegrator::new(model, &[], options).unwrap();
    it.start(0.0, u0, v0).unwrap();
    let mut run = Run::default();
    advance(&mut it, steps, &mut run);
    run
}

// ------------------------------------------------------------------------------------------------- the integrator

/// The bar of S3e of ADR 0526: `[1, 0.2, 0.2]` of `[3, 1, 1]` Hex8, three symmetry planes.
fn bar(material: Material) -> SolidModel {
    let mesh = hex_box([0.0; 3], [1.0, 0.2, 0.2], [3, 1, 1]).unwrap();
    let mut m = SolidModel::new(mesh);
    m.add_material("all", material).unwrap();
    m.add_constraint(Constraint::displacement("xmin", 0, 0.0)).unwrap();
    m.add_constraint(Constraint::displacement("ymin", 1, 0.0)).unwrap();
    m.add_constraint(Constraint::displacement("zmin", 2, 0.0)).unwrap();
    m
}

#[test]
fn fei_v3t_nc3_the_integrator() {
    let mut c = Checks::new();

    // FEi: the cube at its thermal equilibrium.
    let a = ALPHA * DT;
    let model = free_cube(steel(ALPHA));
    let n = model.dof_map().n_equations();
    let dofs = model.dof_map();
    let mut u0 = vec![0.0; n];
    for (node, x) in model.mesh().nodes().iter().enumerate() {
        for comp in 0..3 {
            u0[dofs.equation(node, comp).unwrap()] = a * x[comp];
        }
    }
    let field = TemperatureFieldHistory::constant(REF, uniform(&model, REF + DT), 0.0, 1.0).unwrap();
    let damping = Rayleigh {
        mass: 10.0,
        stiffness: 1e-6,
    };
    let o = NlTransientOptions::new(1e-5)
        .damping(damping)
        .newton(tight())
        .temperature_field(field);
    let run = vibrate(&model, &o, &u0, &vec![0.0; n], 50);
    let mut fei: f64 = 0.0;
    for u in &run.u {
        worse(&mut fei, expansion_error(&model, u, a));
    }
    c.holds(
        "FEi set-up (50 steps)",
        run.u.len() == 50,
        &format!("{} steps", run.u.len()),
    );
    c.at_most(
        "FEi integrator at the thermal equilibrium, |u - alpha dT X|/L",
        fei,
        1e-12,
    );

    // V3T: a non-uniform field step against the restart.
    let b = bar(steel(1e-5));
    let nb = b.dof_map().n_equations();
    let nn = b.mesh().nodes().len();
    let f1: Vec<f64> = (0..nn).map(|k| REF + 50.0 + 20.0 * r(k)).collect();
    let f2: Vec<f64> = (0..nn).map(|k| REF + 120.0 - 30.0 * r(k)).collect();
    let mut vb = vec![0.0; nb];
    for &nd in b.mesh().node_set("xmax").unwrap() {
        vb[b.dof_map().equation(nd, 0).unwrap()] = 40.0;
    }
    let dt = 2e-6;
    let jd = Rayleigh {
        mass: 20.0,
        stiffness: 2.0e-8,
    };
    let o = NlTransientOptions::new(dt).damping(jd);
    let step = TemperatureFieldHistory::new(
        REF,
        vec![
            (0.0, f1.clone()),
            (20.0 * dt, f1.clone()),
            (21.0 * dt, f2.clone()),
            (80.0 * dt, f2.clone()),
        ],
    )
    .unwrap();
    let zero = vec![0.0; nb];
    let run_a = vibrate(&b, &o.clone().temperature_field(step), &zero, &vb, 40);
    let mut run_b = Run::default();
    let mut first = NlIntegrator::new(
        &b,
        &[],
        &o.clone()
            .temperature_field(TemperatureFieldHistory::constant(REF, f1.clone(), 0.0, 80.0 * dt).unwrap()),
    )
    .unwrap();
    first.start(0.0, &zero, &vb).unwrap();
    advance(&mut first, 20, &mut run_b);
    let mut second = NlIntegrator::new(
        &b,
        &[],
        &o.clone()
            .temperature_field(TemperatureFieldHistory::constant(REF, f2, 0.0, 80.0 * dt).unwrap()),
    )
    .unwrap();
    second.restore(first.state().unwrap()).unwrap();
    advance(&mut second, 20, &mut run_b);
    let first_diff = run_a.bits.iter().zip(&run_b.bits).position(|(x, y)| x != y);
    c.holds(
        "V3T non-uniform field step against the restart: bits of u, v, a, f_int and the state bytes; no halving",
        run_a.bits.len() == 40
            && run_b.bits.len() == 40
            && first_diff.is_none()
            && run_a.bytes == run_b.bytes
            && run_a.halvings == 0
            && run_b.halvings == 0,
        &format!(
            "{} and {} steps, first differing {first_diff:?}, bytes equal {}, halvings {} and {}",
            run_a.bits.len(),
            run_b.bits.len(),
            run_a.bytes == run_b.bytes,
            run_a.halvings,
            run_b.halvings
        ),
    );
    let run_c = vibrate(
        &b,
        &o.temperature_field(TemperatureFieldHistory::constant(REF, f1, 0.0, 80.0 * dt).unwrap()),
        &zero,
        &vb,
        40,
    );
    c.at_least(
        "NC3 the step run differs from the constant F1",
        relative(&run_a.u, &run_c.u),
        1e-2,
    );
    c.finish();
}

// ------------------------------------------------------------------------------------------------- refusals
