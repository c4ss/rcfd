//! F-739 (ADR 0658): the driver's line search with the opt-in backtracking of the incompatible-mode update of ADR 0655 (the
//! remedy R) for the stabilised incompatible-modes Hex8 (rule L of ADR 0630) on the eight distorted meshes of ADR 0649 and on
//! the `8^3` block at `0.25 h` with three further seeds, against the F-bar Hex8 (RB, RC, RS, SLR, FR3); the opt-in
//! sufficient-decrease test of the mode update of ADR 0658 D1 measured beside it without the line search (S); its record at
//! the trial state of element 475 (DT0, DT1a, DT1b); the negative controls NC1, NCB, NCS, NC4. Every aggregated value is
//! required finite before it is compared; a failed solve is a non-finite measure. The helpers are copies of those of
//! `si_eas_hg5.rs` and `si_eas_hg6.rs` (existing tests are not edited).

use rcfd_core::vec3::Vec3;
use rcfd_fem::builders::{hex_box, BOX_FACES};
use rcfd_fem::element::ElementState;
use rcfd_fem::material::{HyperelasticEnergy, PointContext};
use rcfd_fem::nl_incompatible::{
    mode_iteration_record, IncompatibleModeUpdate, IncompatibleStabilisation, ModeIterate, DECREASE_FRACTION,
};
use rcfd_fem::nonlinear::{solve, NewtonOptions, NonlinearResult};
use rcfd_fem::{BlockProperty, Constraint, Material, SolidFormulation, SolidMesh, SolidModel};
use std::collections::BTreeSet;

/// Measured values against their limits; every value is printed, the test fails at the end if any missed. A value that is
/// not finite misses.
struct Checks(Vec<String>);

impl Checks {
    fn new() -> Checks {
        Checks(Vec::new())
    }
    fn at_most(&mut self, name: &str, value: f64, limit: f64) {
        let ok = value.is_finite() && value <= limit;
        println!(
            "{name}: {value:.4e} (limit <= {limit:e}) {}",
            if ok { "met" } else { "MISSED" }
        );
        if !ok {
            self.0.push(format!("{name} = {value:e} > {limit:e}"));
        }
    }
    fn above(&mut self, name: &str, value: f64, limit: f64) {
        let ok = value.is_finite() && value > limit;
        println!(
            "{name}: {value:.4e} (limit > {limit:e}) {}",
            if ok { "met" } else { "MISSED" }
        );
        if !ok {
            self.0.push(format!("{name} = {value:e} <= {limit:e}"));
        }
    }
    fn equals(&mut self, name: &str, value: usize, expected: usize) {
        let ok = value == expected;
        println!(
            "{name}: {value} (expected {expected}) {}",
            if ok { "met" } else { "MISSED" }
        );
        if !ok {
            self.0.push(format!("{name} = {value} != {expected}"));
        }
    }
    fn finish(self) {
        assert!(self.0.is_empty(), "missed: {:#?}", self.0);
    }
}

/// The largest of finite values; NaN if any is not finite or there is none.
fn worst<I: IntoIterator<Item = f64>>(values: I) -> f64 {
    let mut w = f64::NEG_INFINITY;
    for v in values {
        if !v.is_finite() {
            return f64::NAN;
        }
        w = w.max(v);
    }
    if w == f64::NEG_INFINITY {
        f64::NAN
    } else {
        w
    }
}

/// SplitMix64 from a seed.
struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Rng {
        Rng(seed)
    }
    fn uniform(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;
        (z >> 11) as f64 * (1.0 / (1u64 << 53) as f64)
    }
}

fn rebuild(mesh: &SolidMesh, nodes: Vec<Vec3>) -> SolidMesh {
    let mut out = SolidMesh::new(nodes).unwrap();
    for b in mesh.blocks() {
        out.add_block(b.kind(), b.connectivity().to_vec()).unwrap();
    }
    for name in mesh.node_set_names() {
        out.add_node_set(name, mesh.node_set(name).unwrap().to_vec()).unwrap();
    }
    for name in mesh.element_set_names() {
        out.add_element_set(name, mesh.element_set(name).unwrap().to_vec())
            .unwrap();
    }
    for name in mesh.surface_set_names() {
        out.add_surface_set(name, mesh.surface_set(name).unwrap().to_vec())
            .unwrap();
    }
    out
}

fn with_formulation(mut mesh: SolidMesh, f: SolidFormulation) -> SolidMesh {
    if f != SolidFormulation::Full {
        mesh.set_block_property(0, BlockProperty::solid(f)).unwrap();
    }
    mesh
}

fn element_coords(mesh: &SolidMesh, e: usize) -> Vec<Vec3> {
    mesh.element_nodes(e).iter().map(|&n| mesh.nodes()[n]).collect()
}

fn boundary_nodes(mesh: &SolidMesh) -> BTreeSet<usize> {
    let mut s = BTreeSet::new();
    for f in BOX_FACES {
        s.extend(mesh.node_set(f).unwrap().iter().copied());
    }
    s
}

// ============================================================================ the distorted meshes (ADR 0649 D2)

/// The interior nodes (on none of the six box faces) moved by `amp h_c (2U - 1)` per component, `h_c = lengths[c] / div[c]`,
/// three draws per interior node in node order; returns the mesh and the number of moved nodes.
fn distort(mesh: &SolidMesh, lengths: Vec3, div: [usize; 3], amp: f64, seed: u64) -> (SolidMesh, usize) {
    let boundary = boundary_nodes(mesh);
    let mut rng = Rng::new(seed);
    let h: [f64; 3] = std::array::from_fn(|c| lengths[c] / div[c] as f64);
    let mut nodes = mesh.nodes().to_vec();
    let mut moved = 0;
    for (i, p) in nodes.iter_mut().enumerate() {
        if !boundary.contains(&i) {
            moved += 1;
            for (c, v) in p.iter_mut().enumerate() {
                *v += amp * h[c] * (2.0 * rng.uniform() - 1.0);
            }
        }
    }
    (rebuild(mesh, nodes), moved)
}

// ============================================================================ the material and the elements

const MU: f64 = 1.0e6;
const NU: f64 = 0.49;
const INC: SolidFormulation = SolidFormulation::Incompatible;

const LIN: IncompatibleStabilisation = IncompatibleStabilisation::LinearStress;

fn kappa_of(nu: f64) -> f64 {
    2.0 * MU * (1.0 + nu) / (3.0 * (1.0 - 2.0 * nu))
}

fn material(nu: f64) -> Material {
    Material::hyperelastic(HyperelasticEnergy::neo_hookean(MU, kappa_of(nu)).unwrap(), 1000.0).unwrap()
}

/// An element of the comparison (ADR 0636 D2).
#[derive(Clone, Copy)]
struct Kind {
    name: &'static str,
    formulation: SolidFormulation,
    rule: IncompatibleStabilisation,
}

const K_L: Kind = Kind {
    name: "L",
    formulation: INC,
    rule: LIN,
};

/// The options of a solve: the driver's line search (ADR 0607 D1), the backtracking of the modes (ADR 0655 D1) and its
/// sufficient-decrease test (ADR 0658 D1).
#[derive(Clone, Copy)]
struct Opts {
    name: &'static str,
    backtracking: bool,
    decrease: bool,
}

/// The backtracking alone (ADR 0655 c4; NCB, and the states of DT).
const BT: Opts = Opts {
    name: "backtracking",
    backtracking: true,
    decrease: false,
};

fn model_of(mesh: SolidMesh, kind: Kind, opts: Opts) -> SolidModel {
    let mut m = SolidModel::new(with_formulation(mesh, kind.formulation));
    m.set_incompatible_stabilisation(kind.rule);
    m.set_incompatible_mode_backtracking(opts.backtracking);
    m.set_incompatible_mode_decrease(opts.decrease);
    m.add_material("all", material(NU)).unwrap();
    m
}

fn newton() -> NewtonOptions {
    NewtonOptions::new(10).threads(4)
}

/// The nodes of a set whose coordinates pass a filter.
fn nodes_where(mesh: &SolidMesh, set: &str, keep: impl Fn(&Vec3) -> bool) -> Vec<usize> {
    mesh.node_set(set)
        .unwrap()
        .iter()
        .copied()
        .filter(|&n| keep(&mesh.nodes()[n]))
        .collect()
}

/// The sum of the driver's reactions over a node set's component.
fn reaction_sum(r: &NonlinearResult, nodes: &[usize], comp: usize) -> f64 {
    let re = r.result.reactions().unwrap();
    let dofs = r.result.dofs();
    nodes.iter().map(|&n| re[dofs.equation(n, comp).unwrap()]).sum()
}

/// A model and its solve.
struct Run {
    model: SolidModel,
    result: Option<NonlinearResult>,
}

fn constrain(m: &mut SolidModel, bcs: &[(&str, usize, f64)]) {
    for &(set, comp, value) in bcs {
        m.add_constraint(Constraint::displacement(set, comp, value)).unwrap();
    }
}

/// The unknowns of element `e` from the global field.
fn element_u(m: &SolidModel, u: &[f64], e: usize) -> Vec<f64> {
    let dofs = m.dof_map();
    let mut out = Vec::with_capacity(24);
    for &n in m.mesh().element_nodes(e) {
        for c in 0..3 {
            out.push(u[dofs.equation(n, c).unwrap()]);
        }
    }
    out
}

/// The block mesh on `n^3` with the punch and corner sets, moved at amplitude `amp` with `seed`.
fn block_mesh(n: usize, amp: f64, seed: u64) -> (SolidMesh, usize) {
    let mut mesh = hex_box([0.0; 3], [1.0, 1.0, 1.0], [n, n, n]).unwrap();
    let tol = 1e-9;
    let punch = nodes_where(&mesh, "zmax", |p| p[0] <= 0.5 + tol && p[1] <= 0.5 + tol);
    let corner = nodes_where(&mesh, "zmax", |p| (p[0] - 1.0).abs() < tol && (p[1] - 1.0).abs() < tol);
    mesh.add_node_set("punch", punch).unwrap();
    mesh.add_node_set("corner", corner).unwrap();
    distort(&mesh, [1.0, 1.0, 1.0], [n, n, n], amp, seed)
}

/// The step record of a solve, printed.
fn steps_text(r: &NonlinearResult) -> String {
    let halved = r.steps.iter().filter(|s| s.halvings > 0).count();
    format!("increments {}, halved {halved}", r.steps.len())
}

/// The block of ADR 0636 reading c1 on a mesh, the punch at `delta`, 10 increments; `(R, w_c)` or NaN with the error.
fn run_block(mesh: &SolidMesh, tag: &str, delta: f64, kind: Kind, opts: Opts) -> Run {
    let mut m = model_of(mesh.clone(), kind, opts);
    constrain(
        &mut m,
        &[
            ("xmin", 0, 0.0),
            ("xmax", 0, 0.0),
            ("ymin", 1, 0.0),
            ("ymax", 1, 0.0),
            ("zmin", 2, 0.0),
            ("punch", 2, -delta),
        ],
    );
    let result = match solve(&m, &[], &[], &newton()) {
        Ok(r) => {
            let punch = m.mesh().node_set("punch").unwrap().to_vec();
            let corner = m.mesh().node_set("corner").unwrap()[0];
            let rz = -reaction_sum(&r, &punch, 2) / MU;
            let wc = r.result.displacement(corner)[2];
            println!(
                "{tag} delta {delta} {} {}: R/mu {rz:.8}, w_c {wc:+.8}, {}",
                kind.name,
                opts.name,
                steps_text(&r)
            );
            Some(r)
        }
        Err(e) => {
            println!("{tag} delta {delta} {} {}: solve failed: {e}", kind.name, opts.name);
            None
        }
    };
    Run { model: m, result }
}

/// The largest ratio of consecutive `|r|_2` over the accepted iterates of a record (NaN if fewer than two).
fn largest_rise(rec: &[ModeIterate]) -> f64 {
    worst(rec.windows(2).map(|w| w[1].residual_norm / w[0].residual_norm))
}

/// DT1a's measure: the largest `|r_{j+1}|_2^2 / ((1 - 2 c t_j) |r_j|_2^2)`, `t_j = 2^-m` of the step (NaN if fewer than two).
fn largest_decrease_ratio(rec: &[ModeIterate]) -> f64 {
    worst(rec.windows(2).map(|w| {
        let t = 0.5f64.powi(w[1].halvings as i32);
        (w[1].residual_norm * w[1].residual_norm)
            / ((1.0 - 2.0 * DECREASE_FRACTION * t) * w[0].residual_norm * w[0].residual_norm)
    }))
}

fn print_record(tag: &str, rec: &[ModeIterate]) {
    let norms: Vec<String> = rec.iter().map(|i| format!("{:.3e}", i.residual_norm)).collect();
    let halvings: Vec<usize> = rec.iter().map(|i| i.halvings).collect();
    println!("{tag}: {} iterates, |r|_2 {norms:?}, halvings {halvings:?}", rec.len());
}

#[test]
/// DT0, DT1a, DT1b at the trial `u_T` of element 475 (ADR 0655 E1; ADR 0658 arithmetic 6).
fn dt_decrease_record_at_the_trial_of_element_475() {
    let mut ch = Checks::new();
    let (mesh, _) = block_mesh(8, 0.25, 0xF719_0008);
    let e475 = 475;
    let x = element_coords(&mesh, e475);
    let r88 = run_block(&mesh, "DT", 0.088, K_L, BT);
    let r89 = run_block(&mesh, "DT", 0.089, K_L, BT);
    let ut = match (r89.result.as_ref(), r88.result.as_ref()) {
        (Some(a), Some(b)) => {
            let ua = element_u(&r89.model, a.result.displacement_values(), e475);
            let ub = element_u(&r88.model, b.result.displacement_values(), e475);
            Some(ua.iter().zip(&ub).map(|(p, q)| p + 0.2 * (p - q)).collect::<Vec<f64>>())
        }
        _ => {
            println!("DT: a backtracked solve to 0.088 or 0.089 failed; no trial");
            None
        }
    };
    let mat = material(NU);
    let ctx = PointContext::default();
    let st = ElementState::new(Vec::new());
    let record = |update| {
        ut.as_ref()
            .and_then(|u| mode_iteration_record(&x, &mat, u, &st, &ctx, LIN, update).ok())
    };
    let plain = record(IncompatibleModeUpdate::Backtracking);
    let dec = record(IncompatibleModeUpdate::BacktrackingWithDecrease);
    let rise = plain.as_ref().map(|(r, _)| largest_rise(r)).unwrap_or(f64::NAN);
    let ratio = dec.as_ref().map(|(r, _)| largest_decrease_ratio(r)).unwrap_or(f64::NAN);
    let converged = dec.as_ref().map(|(_, o)| o.is_ok()).unwrap_or(false);
    if let Some((r, o)) = plain.as_ref() {
        print_record("DT domain-only record", r);
        println!(
            "DT domain-only outcome: {}",
            o.as_ref()
                .map(|_| "converged".to_string())
                .unwrap_or_else(|e| e.to_string())
        );
    }
    if let Some((r, o)) = dec.as_ref() {
        print_record("DT decrease record", r);
        println!(
            "DT decrease outcome: {}",
            o.as_ref()
                .map(|_| "converged".to_string())
                .unwrap_or_else(|e| e.to_string())
        );
    }
    ch.above("DT0 domain-only record: largest |r_{j+1}|_2 / |r_j|_2", rise, 1.0);
    ch.at_most(
        "DT1a decrease record: largest |r_{j+1}|_2^2 / ((1 - 2 c t_j) |r_j|_2^2)",
        ratio,
        1.0,
    );
    ch.equals("DT1b decrease record converged (1 = yes)", converged as usize, 1);
    if let (Some((_, Ok(a))), Some((_, Ok(b)))) = (plain.as_ref(), dec.as_ref()) {
        let amax = a.iter().fold(0.0f64, |w, v| w.max(v.abs()));
        let d = a.iter().zip(b).fold(0.0f64, |w, (p, q)| w.max((p - q).abs()));
        println!(
            "report DT: max |alpha_domain - alpha_decrease| / |alpha_domain|_inf {:.4e}",
            d / amax
        );
    }
    ch.finish();
}
