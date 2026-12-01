//! F-573 (ADR 0972): the cylinder clause of F-573 by the shell-capable Newton driver of F-578 (ADR 0490). The quarter-ring
//! strip of ADR 0487 D3 under the follower internal pressure of `FollowerPressure::on_shells`, `p_ref = E t (1.51^2 - 1)/(2
//! R)` in 20 steps by `nonlinear::solve_with`: at every converged step `|p/p_thin(lambda) - 1| <= 1e-2` (ADR 0487 C1, the
//! limit of the acceptance) and the last mean stretch `>= 1.5`, on Shell4 (C1) and on the strip cut into Shell3 (C1-3).
//! The computation is that of ADR 0487's ignored record `c1_cylinder_follower_internal_pressure_known_miss` in
//! `sa_shell_follower.rs`, whose helpers are copied here; that record is not edited. The registered run is made once; every
//! value is printed.

use rcfd_fem::follower::FollowerPressure;
use rcfd_fem::nonlinear::{solve_with, Contribution, DriverExtensions, NewtonOptions};
use rcfd_fem::{BlockProperty, Constraint, ElementKind, Material, SolidMesh, SolidModel};
use std::cell::RefCell;
use std::f64::consts::PI;

/// Measured values against their limits; every value is printed, the test fails at the end if any missed.
struct Checks(Vec<String>);

impl Checks {
    fn new() -> Checks {
        Checks(Vec::new())
    }
    fn at_most(&mut self, name: &str, value: f64, limit: f64) {
        let ok = value <= limit;
        println!(
            "{name}: {value:.4e} (limit <= {limit:e}) {}",
            if ok { "met" } else { "MISSED" }
        );
        if !ok {
            self.0.push(format!("{name} = {value:e} > {limit:e}"));
        }
    }
    fn at_least(&mut self, name: &str, value: f64, limit: f64) {
        let ok = value >= limit;
        println!(
            "{name}: {value:.4e} (limit >= {limit:e}) {}",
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
        assert!(self.0.is_empty(), "missed: {:#?}", self.0);
    }
}

const E: f64 = 2.0e11;
const RHO: f64 = 7850.0;
const T: f64 = 0.01;
const R: f64 = 1.0;
const BW: f64 = 0.05;
const NQ: usize = 24;

fn material() -> Material {
    Material::isotropic_elastic(E, 0.0, RHO, 0.0).unwrap()
}

/// A shell model of one block, every element in the set "all".
fn shell_mesh_model(kind: ElementKind, nodes: Vec<[f64; 3]>, conn: Vec<usize>) -> SolidModel {
    let ne = conn.len() / if kind == ElementKind::Shell4 { 4 } else { 3 };
    let mut mesh = SolidMesh::new(nodes).unwrap();
    mesh.add_block(kind, conn).unwrap();
    mesh.set_block_property(0, BlockProperty::shell(T).unwrap()).unwrap();
    mesh.add_element_set("all", (0..ne).collect()).unwrap();
    let mut m = SolidModel::new(mesh);
    m.add_material("all", material()).unwrap();
    m
}

/// Quads `(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)` of a grid of `(ni + 1) x (nj + 1)` nodes, node `j (ni + 1) + i`;
/// cut along the diagonal from the first to the third corner when `tri`.
fn grid_conn(ni: usize, nj: usize, tri: bool) -> Vec<usize> {
    let cols = ni + 1;
    let idx = |i: usize, j: usize| j * cols + i;
    let mut conn = Vec::new();
    for j in 0..nj {
        for i in 0..ni {
            let (a, b, c, d) = (idx(i, j), idx(i + 1, j), idx(i + 1, j + 1), idx(i, j + 1));
            if tri {
                conn.extend_from_slice(&[a, b, c, a, c, d]);
            } else {
                conn.extend_from_slice(&[a, b, c, d]);
            }
        }
    }
    conn
}

fn kind_of(tri: bool) -> ElementKind {
    if tri {
        ElementKind::Shell3
    } else {
        ElementKind::Shell4
    }
}

/// The quarter-ring strip of ADR 0487 D3: 24 elements over the quarter, 1 across the width, the plane and the symmetry held.
fn strip(tri: bool) -> SolidModel {
    let mut nodes = Vec::new();
    for k in 0..=1 {
        for i in 0..=NQ {
            let th = 0.5 * PI * i as f64 / NQ as f64;
            nodes.push([R * th.cos(), R * th.sin(), BW * k as f64]);
        }
    }
    let mut m = shell_mesh_model(kind_of(tri), nodes, grid_conn(NQ, 1, tri));
    let mut mesh = m.mesh().clone();
    mesh.add_node_set("nodes", (0..2 * (NQ + 1)).collect()).unwrap();
    mesh.add_node_set("th0", vec![0, NQ + 1]).unwrap();
    mesh.add_node_set("th90", vec![NQ, 2 * NQ + 1]).unwrap();
    m = SolidModel::new(mesh);
    m.add_material("all", material()).unwrap();
    for c in [2, 3, 4] {
        m.add_constraint(Constraint::displacement("nodes", c, 0.0)).unwrap();
    }
    m.add_constraint(Constraint::displacement("th0", 1, 0.0)).unwrap();
    m.add_constraint(Constraint::displacement("th0", 5, 0.0)).unwrap();
    m.add_constraint(Constraint::displacement("th90", 0, 0.0)).unwrap();
    m.add_constraint(Constraint::displacement("th90", 5, 0.0)).unwrap();
    m
}

/// The thin law of the acceptance, `p = E t (lambda^2 - 1)/(2 R)`.
fn p_thin(lambda: f64) -> f64 {
    E * T * (lambda * lambda - 1.0) / (2.0 * R)
}

/// Records the displacement of every call with its load factor, then delegates.
struct Recorder<'a> {
    inner: &'a FollowerPressure,
    calls: RefCell<Vec<(f64, Vec<f64>)>>,
}

impl Contribution for Recorder<'_> {
    fn name(&self) -> &str {
        "recorder"
    }
    fn add(
        &self,
        u: &[f64],
        load_factor: f64,
        force: &mut [f64],
        tangent: &mut Vec<(usize, usize, f64)>,
    ) -> rcfd_fem::Result<()> {
        self.calls.borrow_mut().push((load_factor, u.to_vec()));
        self.inner.add(u, load_factor, force, tangent)
    }
}

/// The mean over the nodes of the current distance from the axis over `R`.
fn mean_stretch(model: &SolidModel, u: &[f64]) -> f64 {
    let dofs = model.dof_map();
    let nodes = model.mesh().nodes();
    let mut s = 0.0;
    for (node, x) in nodes.iter().enumerate() {
        let a = x[0] + u[dofs.equation(node, 0).unwrap()];
        let b = x[1] + u[dofs.equation(node, 1).unwrap()];
        s += (a * a + b * b).sqrt() / R;
    }
    s / nodes.len() as f64
}

/// C1 (Shell4) or C1-3 (Shell3): the strip under the follower internal pressure by the Newton driver, 20 steps.
fn cylinder_by_the_newton_driver(ck: &mut Checks, tri: bool) {
    let label = if tri { "C1-3 Shell3" } else { "C1 Shell4" };
    let m = strip(tri);
    let p_ref = p_thin(1.51);
    let fp = FollowerPressure::on_shells(&m, "all", p_ref).unwrap();
    let rec = Recorder {
        inner: &fp,
        calls: RefCell::new(Vec::new()),
    };
    let ext = DriverExtensions {
        contributions: vec![&rec],
        step_control: None,
    };
    match solve_with(&m, &[], &[], &NewtonOptions::new(20), ext) {
        Err(e) => ck.holds(
            &format!("{label}: the Newton driver solves the shell strip"),
            false,
            &format!("{e:?}"),
        ),
        Ok(r) => {
            let calls = rec.calls.borrow();
            let mut last = 0.0;
            let mut worst: f64 = 0.0;
            for s in &r.steps {
                let u = &calls
                    .iter()
                    .rev()
                    .find(|(l, _)| l.to_bits() == s.load_factor.to_bits())
                    .unwrap()
                    .1;
                let lam = mean_stretch(&m, u);
                let p = s.load_factor * p_ref;
                let dev = (p / p_thin(lam) - 1.0).abs();
                ck.at_most(
                    &format!("{label} step {} lambda {lam:.5}: |p/p_thin - 1|", s.step),
                    dev,
                    1e-2,
                );
                if dev.is_nan() || dev > worst {
                    worst = dev;
                }
                last = lam;
            }
            println!(
                "{label}: {} converged steps, largest |p/p_thin - 1| {worst:.4e}, last lambda {last:.5}",
                r.steps.len()
            );
            ck.at_least(&format!("{label} last stretch"), last, 1.5);
        }
    }
}

#[test]
fn c1_cylinder_follower_internal_pressure_by_the_newton_driver() {
    let mut ck = Checks::new();
    cylinder_by_the_newton_driver(&mut ck, false);
    cylinder_by_the_newton_driver(&mut ck, true);
    ck.finish();
}
