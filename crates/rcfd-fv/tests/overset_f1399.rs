//! F-1399 (ADR 1508): the own-frame fringe start of ADR 1500 (`OversetSolver::set_own_frame_fringe_start`, "on" below) on
//! a flow that is not linear, with the solver's other options, and the rest of the error of F-369's turning case.
//!
//! A: the Taylor-Green vortex of ADR 0219, error level and order. B: the option with every other option, on the linear
//! shear L3 of ADR 1164 (kept to rounding) and on TG_1 (no harm); L2, the shear in two dimensions; G1, donors whose
//! gradient is not determined. C: which part holds the rest of P3. D: the cost.
//!
//! Release: `cargo test --release -p rcfd-fv --test overset_f1399`. The long parts are ignored: add `-- --ignored`.

use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::ale::move_mesh;
use rcfd_fv::bc::{FixedValue, Profile};
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::ddt::TimeScheme;
use rcfd_fv::overset::{ExactParts, FringeFlux, MassMode, OversetCoupling, OversetSolver};
use rcfd_fv::pimple::{LagAction, LagCheck, PimpleSettings};
use rcfd_fv::{FvGeometry, ScalarField, VectorField};
use rcfd_linalg::SolveControl;
use rcfd_mesh::gen::{box_mesh, rectilinear_2d, warp, Grading};
use rcfd_mesh::motion::{moved_mesh, Pose};
use rcfd_mesh::overset::{compose, CellKind, DonorInterpolation, Overset, OversetSpec};
use rcfd_mesh::Mesh;
use std::f64::consts::PI;
use std::sync::Arc;
use std::time::Instant;

/// Solver controls of every set-up (ADR 0219 PS).
const SOLVE: SolveControl = SolveControl {
    tol_abs: 1e-15,
    tol_rel: 1e-12,
    max_iter: 3000,
};
const SIDES: [&str; 6] = ["xmin", "xmax", "ymin", "ymax", "zmin", "zmax"];

fn settings(nu: f64) -> PimpleSettings {
    let mut s = PimpleSettings::piso(nu);
    s.convection = ConvScheme::Central;
    s.momentum_solver = SOLVE;
    s.pressure_solver = SOLVE;
    s
}

/// A change of a solver before its run.
type Alter = fn(&mut OversetSolver);

/// What a run changes against the default solver.
#[derive(Clone, Copy)]
struct Opts {
    on: bool,
    donors: DonorInterpolation,
    mass: MassMode,
    alter: Alter,
    /// Every stencil weight times 1.001 (X1).
    weights: bool,
    /// The cells that change kind take the exact velocity before the step (K of ADR 1500).
    changed: bool,
}

fn opts(on: bool, alter: Alter) -> Opts {
    Opts {
        on,
        donors: DonorInterpolation::Linear,
        mass: MassMode::Conservative,
        alter,
        weights: false,
        changed: false,
    }
}

fn nothing(_: &mut OversetSolver) {}

/// The largest values of a run over its steps.
#[derive(Clone, Default)]
struct Run {
    e: f64,
    at: (usize, usize),
    class: [f64; 6],
    cont: f64,
    undetermined: usize,
    changes: usize,
    p_iters: usize,
    unconverged: usize,
    /// The time of `advance` alone, per step, in seconds.
    step_time: f64,
    u: Vec<Vec3>,
    kind: Vec<CellKind>,
}

const CLASSES: [&str; 6] = ["BC away", "BC next", "BF", "CC away", "CC next", "CF"];

impl Run {
    fn print(&self, name: &str) {
        let classes: Vec<String> = CLASSES
            .iter()
            .zip(self.class)
            .map(|(n, e)| format!("{n} {e:.3e}"))
            .collect();
        println!(
            "{name}: e {:.5e} at step {} cell {}; {}; continuity {:.2e}; {} kind changes; undetermined donors {}; pressure iterations {}; unconverged {}; {:.4} s per step",
            self.e,
            self.at.0,
            self.at.1,
            classes.join(", "),
            self.cont,
            self.changes,
            self.undetermined,
            self.p_iters,
            self.unconverged,
            self.step_time
        );
    }
}

struct Checks(Vec<String>);

impl Checks {
    fn new() -> Self {
        Checks(Vec::new())
    }
    fn check(&mut self, id: &str, value: f64, ok: bool, limit: &str) {
        println!(
            "{id}: {value:.4e} (limit {limit}) {}",
            if ok { "met" } else { "MISSED" }
        );
        if !ok {
            self.0.push(format!("{id}: {value:e}, limit {limit}"));
        }
    }
    fn at_most(&mut self, id: &str, value: f64, limit: f64) {
        self.check(id, value, value <= limit, &format!("<= {limit:e}"));
    }
    fn at_least(&mut self, id: &str, value: f64, limit: f64) {
        self.check(id, value, value >= limit, &format!(">= {limit:e}"));
    }
    fn finish(self) {
        assert!(self.0.is_empty(), "missed: {:?}", self.0);
    }
}

/// An overset solver at `pose` with the fields `u0`, `p0` and the options `o`.
fn solver(
    ov: Overset,
    pose: Pose,
    nu: f64,
    o: &Opts,
    fields: impl Fn(&Arc<FvGeometry>) -> (VectorField, ScalarField),
) -> OversetSolver {
    try_solver(ov, pose, nu, o, fields).unwrap()
}

fn try_solver(
    mut ov: Overset,
    pose: Pose,
    nu: f64,
    o: &Opts,
    fields: impl Fn(&Arc<FvGeometry>) -> (VectorField, ScalarField),
) -> Result<OversetSolver, String> {
    if o.donors != DonorInterpolation::Linear {
        ov.set_donor_interpolation(o.donors);
    }
    let mesh = moved_mesh(&ov.composite.mesh, ov.composite.points_at(&pose)).unwrap();
    let geom = Arc::new(FvGeometry::new(Arc::new(mesh)).unwrap());
    let (u, p) = fields(&geom);
    let coupling = OversetCoupling { overset: ov, pose };
    let mut s = OversetSolver::new(geom, u, p, settings(nu), o.mass, Some(coupling))?;
    (o.alter)(&mut s);
    s.set_own_frame_fringe_start(o.on);
    Ok(s)
}

/// One step onto `pose`, with the changes of `o` between `prepare` and `advance`; adds to `r`.
fn step(s: &mut OversetSolver, dt: f64, pose: Pose, o: &Opts, exact: &dyn Fn(Vec3) -> Vec3, r: &mut Run) {
    let mut st = s.prepare(dt, pose, &[]).unwrap();
    if o.weights {
        for (_, stn) in st.conn.stencils.iter_mut() {
            stn.weights.iter_mut().for_each(|w| *w *= 1.001);
        }
    }
    if o.changed {
        for c in 0..s.conn.kind.len() {
            if s.conn.kind[c] != st.conn.kind[c] {
                s.u.values[c] = exact(s.geom.mesh.cell_centres()[c]);
            }
        }
    }
    let t0 = Instant::now();
    let info = s.advance(dt, st).unwrap();
    r.step_time += t0.elapsed().as_secs_f64();
    r.cont = r.cont.max(info.continuity);
    r.changes += info.n_changed;
    r.p_iters += info.p_iters;
    r.unconverged += info.unconverged;
    r.undetermined += s.own_frame_undetermined_donors();
}

/// The largest error over the non-hole cells against `exact`, over `scale`, per class of cell.
fn take(s: &OversetSolver, k: usize, exact: &dyn Fn(Vec3) -> Vec3, scale: f64, r: &mut Run) {
    let (kind, g, nb) = (&s.conn.kind, &s.geom, s.conn.n_background_cells);
    let mut next = vec![false; kind.len()];
    for f in 0..g.n_internal {
        let (a, b) = (g.mesh.owner()[f], g.mesh.neighbour()[f]);
        next[a] |= kind[b] == CellKind::Fringe;
        next[b] |= kind[a] == CellKind::Fringe;
    }
    for c in 0..kind.len() {
        let i = match kind[c] {
            CellKind::Hole => continue,
            CellKind::Fringe => 2,
            CellKind::Calculated => usize::from(next[c]),
        } + if c < nb { 0 } else { 3 };
        let e = vec3::norm(vec3::sub(s.u.values[c], exact(g.mesh.cell_centres()[c]))) / scale;
        r.class[i] = r.class[i].max(e);
        if e > r.e {
            r.e = e;
            r.at = (k, c);
        }
    }
}

fn dirichlet(u: &mut VectorField, geom: &FvGeometry, at: &FvGeometry, exact: &dyn Fn(Vec3) -> Vec3) {
    for name in SIDES {
        let Some(patch) = at.mesh.patch(name) else { continue };
        let v: Vec<Vec3> = patch.faces().map(|f| exact(at.mesh.face_centres()[f])).collect();
        u.set_bc(geom, name, Box::new(FixedValue(Profile::PerFace(v)))).unwrap();
    }
}

// ---- the linear shears L3, L2, P3 and the uniform flow G1 -----------------------------------------------------------------

const DT: f64 = 0.005;
const STEPS: usize = 40;

#[derive(Clone, Copy, PartialEq)]
enum Shear {
    /// ADR 1164 RT; `true`: the component turns as well (P3).
    L3(bool),
    L2,
    /// L2 with `b . U0 = 0`, so that the pressure is constant (ADR 1508 amendment 2).
    L2c,
    /// P3 on the warped meshes B3d of ADR 0264 (ADR 1508 amendment 4).
    W3,
}

/// The flow F of ADR 0264, and the shear of L2.
fn shear(case: Shear, x: Vec3) -> Vec3 {
    let (a, b, u0) = match case {
        Shear::L3(_) | Shear::W3 => (vec3::unit([1.0, 2.0, 1.0]), vec3::unit([0.0, 1.0, -2.0]), U3),
        Shear::L2 => (vec3::unit([1.0, 1.0, 0.0]), vec3::unit([1.0, -1.0, 0.0]), U2),
        Shear::L2c => (vec3::unit([2.0, 1.0, 0.0]), vec3::unit([1.0, -2.0, 0.0]), U2),
    };
    let x0 = [
        1.2,
        1.2,
        if matches!(case, Shear::L3(_) | Shear::W3) {
            1.2
        } else {
            0.0
        },
    ];
    vec3::add(u0, vec3::scale(a, 0.5 * vec3::dot(b, vec3::sub(x, x0))))
}
const U3: Vec3 = [1.0, 0.5, 0.25];
const U2: Vec3 = [1.0, 0.5, 0.0];

/// The motion of ADR 0255 for L3 and P3; its part in the plane for L2 and G1.
fn lin_pose(case: Shear, t: f64) -> Pose {
    match case {
        Shear::L3(_) | Shear::W3 => Pose {
            origin: [0.7; 3],
            axis: vec3::unit([1.0, 2.0, 3.0]),
            angle: 0.3 + if case == Shear::L3(false) { 0.0 } else { 0.5 * t },
            translation: [0.53 - 0.25 * t, 0.52 + 0.25 * t, 0.49 + 0.25 * t],
        },
        _ => Pose {
            origin: [0.7, 0.7, 0.0],
            axis: [0.0, 0.0, 1.0],
            angle: 0.3,
            translation: [0.53 - 0.25 * t, 0.52 + 0.25 * t, 0.0],
        },
    }
}

fn overset(bg: &Mesh, comp: &Mesh, outer: &[&str], dims: usize) -> Overset {
    let spec = OversetSpec {
        outer_patches: outer.iter().map(|s| s.to_string()).collect(),
        hole: Arc::new(move |x: Vec3| (0..dims).map(|d| (x[d] - 0.7).abs()).fold(0.0, f64::max) < 0.15),
    };
    Overset::new(compose(bg, comp, "c_").unwrap(), spec).unwrap()
}

const OUTER_2D: [&str; 4] = ["c_xmin", "c_xmax", "c_ymin", "c_ymax"];

/// The meshes of B3, `n` cells of 0.1 each way; `warped`: of B3d, the distortion of `overset_f368.rs`.
fn box3(n: usize, warped: bool) -> Mesh {
    let hi = 0.1 * n as f64;
    let mesh = box_mesh([n; 3], [hi; 3], [Grading::Uniform; 3]).unwrap();
    if !warped {
        return mesh;
    }
    let jitter = |x: Vec3, seed: f64| {
        let v = (x[0] * 127.1 + x[1] * 311.7 + x[2] * 74.7 + seed).sin() * 43758.5453;
        2.0 * (v - v.floor()) - 1.0
    };
    warp(&mesh, move |p| {
        if p.iter().any(|&x| x < 1e-9 * hi || hi - x < 1e-9 * hi) {
            return p;
        }
        [0, 1, 2].map(|d| p[d] + 0.015 * jitter(p, 1.0 + d as f64))
    })
    .unwrap()
}

fn lin_overset(case: Shear) -> Overset {
    match case {
        Shear::L3(_) | Shear::W3 => overset(
            &box3(24, case == Shear::W3),
            &box3(14, case == Shear::W3),
            &["c_xmin", "c_xmax", "c_ymin", "c_ymax", "c_zmin", "c_zmax"],
            3,
        ),
        _ => {
            let (b, c) = (uniform(0.0, 2.4, 24), uniform(0.0, 1.4, 14));
            overset(
                &rectilinear_2d(&b, &b, 0.1).unwrap(),
                &rectilinear_2d(&c, &c, 0.1).unwrap(),
                &OUTER_2D,
                2,
            )
        }
    }
}

fn lin_run_steps(name: &str, case: Shear, o: Opts, steps: usize) -> Run {
    let dt = DT * STEPS as f64 / steps as f64;
    let exact = move |x: Vec3| shear(case, x);
    let mut s = solver(lin_overset(case), lin_pose(case, 0.0), 0.01, &o, |g| {
        let mut u = VectorField::from_fn("U", g, exact);
        dirichlet(&mut u, g, g, &exact);
        (u, ScalarField::uniform("p", g, 0.0))
    });
    let scale = vec3::norm(if matches!(case, Shear::L3(_) | Shear::W3) {
        U3
    } else {
        U2
    });
    let mut r = Run::default();
    for k in 1..=steps {
        step(&mut s, dt, lin_pose(case, k as f64 * dt), &o, &exact, &mut r);
        take(&s, k, &exact, scale, &mut r);
    }
    r.step_time /= steps as f64;
    r.print(name);
    r
}

fn lin_run(name: &str, case: Shear, o: Opts) -> Run {
    lin_run_steps(name, case, o, STEPS)
}

/// PC1 of ADR 1164: the component alone, turning, the exact velocity on its six patches.
fn component_alone(steps: usize) -> Run {
    let dt = DT * STEPS as f64 / steps as f64;
    let case = Shear::L3(true);
    let exact = |x: Vec3| shear(case, x);
    let reference = box3(14, false);
    let at = |t: f64| -> Vec<Vec3> { reference.points().iter().map(|&x| lin_pose(case, t).apply(x)).collect() };
    let geom = Arc::new(FvGeometry::new(Arc::new(moved_mesh(&reference, at(0.0)).unwrap())).unwrap());
    let mut u = VectorField::from_fn("U", &geom, exact);
    dirichlet(&mut u, &geom, &geom, &exact);
    let p = ScalarField::uniform("p", &geom, 0.0);
    let mut s = OversetSolver::new(geom, u, p, settings(0.01), MassMode::Conservative, None).unwrap();
    let mut r = Run::default();
    for k in 1..=steps {
        let ms = move_mesh(&s.geom, at(k as f64 * dt), dt).unwrap();
        let g = s.geom.clone();
        dirichlet(&mut s.u, &g, &ms.geom, &exact);
        r.cont = r.cont.max(s.advance_mesh(dt, ms, Vec::new()).unwrap().continuity);
        take(&s, k, &exact, vec3::norm(U3), &mut r);
    }
    r.print(&format!("PC1, {steps} steps"));
    r
}

// ---- TG_L of ADR 0219 -------------------------------------------------------------------------------------------------------

const NU_TG: f64 = 0.1;
const T_END: f64 = 0.5;

fn uniform(x0: f64, len: f64, n: usize) -> Vec<f64> {
    (0..=n).map(|i| x0 + len * i as f64 / n as f64).collect()
}

fn tg_u(x: Vec3, t: f64) -> Vec3 {
    let e = (-2.0 * NU_TG * t).exp();
    [-x[0].cos() * x[1].sin() * e, x[0].sin() * x[1].cos() * e, 0.0]
}

fn tg_p(x: Vec3) -> f64 {
    -((2.0 * x[0]).cos() + (2.0 * x[1]).cos()) / 4.0
}

fn tg_pose(t: f64) -> Pose {
    Pose {
        origin: [0.0; 3],
        axis: [0.0, 0.0, 1.0],
        angle: t,
        translation: [PI / 2.0 - 0.3 + 0.5 * t, PI / 2.0 - 0.2 + 0.3 * t, 0.0],
    }
}

fn decay() -> f64 {
    (-2.0 * NU_TG * T_END).exp()
}

/// TG_L in `steps` steps to `t = 0.5`; `e` is the error at the end over the decay factor.
fn tg_run(name: &str, level: usize, steps: usize, o: Opts) -> Run {
    let dt = T_END / steps as f64;
    let (b, c) = (uniform(0.0, PI, 40 * level), uniform(-0.6, 1.2, 20 * level));
    let composite = compose(
        &rectilinear_2d(&b, &b, 0.1).unwrap(),
        &rectilinear_2d(&c, &c, 0.1).unwrap(),
        "c_",
    )
    .unwrap();
    let spec = OversetSpec {
        outer_patches: OUTER_2D.map(String::from).to_vec(),
        hole: Arc::new(|x: Vec3| x[0].abs().max(x[1].abs()) < 0.25),
    };
    let ov = Overset::new(composite, spec).unwrap();
    let mut s = solver(ov, tg_pose(0.0), NU_TG, &o, |g| {
        let mut u = VectorField::from_fn("U", g, |x| tg_u(x, 0.0));
        dirichlet(&mut u, g, g, &|x| tg_u(x, 0.0));
        (u, ScalarField::from_fn("p", g, tg_p))
    });
    let mut r = Run::default();
    for k in 1..=steps {
        let t = k as f64 * dt;
        let g = s.geom.clone();
        dirichlet(&mut s.u, &g, &g, &|x| tg_u(x, t));
        step(&mut s, dt, tg_pose(t), &o, &|x| tg_u(x, t - dt), &mut r);
    }
    take(&s, steps, &|x| tg_u(x, T_END), decay(), &mut r);
    r.step_time /= steps as f64;
    r.u = s.u.values.clone();
    r.kind = s.conn.kind.clone();
    r.print(&format!("TG_{level}, {steps} steps, {name}"));
    r
}

/// `d_N` of ADR 0232: the largest velocity difference of two runs over the non-hole cells, over the decay factor.
fn difference(a: &Run, b: &Run) -> f64 {
    assert!(a.kind == b.kind, "the two runs end at different kinds");
    (0..a.u.len())
        .filter(|&c| a.kind[c] != CellKind::Hole)
        .map(|c| vec3::norm(vec3::sub(a.u[c], b.u[c])) / decay())
        .fold(0.0, f64::max)
}

fn bdf2_3(s: &mut OversetSolver) {
    s.set_time_scheme(TimeScheme::Bdf2).unwrap();
    s.set_outer_iterations(3, 1.0, 1.0).unwrap();
}

// ---- the fast tests ---------------------------------------------------------------------------------------------------------

fn two_dimensions(tag: &str, case: Shear) {
    let on = lin_run(&format!("{tag} on"), case, opts(true, nothing));
    let off = lin_run(&format!("{tag} off"), case, opts(false, nothing));
    let mut c = Checks::new();
    c.at_most("B3 E, on", on.e, 1e-10);
    c.at_least("B4 E, off", off.e, 1e-5);
    c.at_most("B5 undetermined donors", on.undetermined as f64, 0.0);
    c.finish();
}

/// B3c, B4c, B5 (ADR 1508 amendment 2): the linear shear in two dimensions.
#[test]
fn b3c_the_option_keeps_the_linear_field_in_two_dimensions() {
    two_dimensions("L2c", Shear::L2c);
}

/// B3 as registered: a defective set-up, the flow needs a pressure gradient (amendment 2).
#[test]
#[ignore = "record of a defective set-up, ADR 1508 amendment 2: B3 E(L2) 1.83e-2 with and without the option (limit 1e-10)"]
fn b3_registered_set_up_record() {
    two_dimensions("L2", Shear::L2);
}

/// A1, A8, B5 and X1 at level 1.
#[test]
fn a1_taylor_green_level_1_with_the_option_and_the_control() {
    let off = tg_run("off", 1, 200, opts(false, nothing));
    let on = tg_run("on", 1, 200, opts(true, nothing));
    let mut x = opts(true, nothing);
    x.weights = true;
    let x1 = tg_run("on, weights 1.001", 1, 200, x);
    let mut c = Checks::new();
    c.at_most(
        "K1 e(TG_1), off, against 1.0785e-3",
        (off.e / 1.0785e-3 - 1.0).abs(),
        5e-3,
    );
    c.at_most("A1 e(on) / e(off), TG_1", on.e / off.e, 1.02);
    c.at_most("A2 e(TG_1), on, over the background alone", on.e / 7.682e-4, 2.0);
    c.at_most("A8 continuity", on.cont.max(off.cont), 1e-9);
    c.at_most("B5 undetermined donors", on.undetermined as f64, 0.0);
    c.check(
        "X1 e(weights 1.001) / e(off)",
        x1.e / off.e,
        x1.e / off.e > 1.02,
        "> 1.02",
    );
    c.finish();
}

/// G1 at its start: a mesh one cell thick with ordinary patches in `z`, a uniform flow.
fn g1() -> Result<OversetSolver, String> {
    let g = |n: usize, len: f64| box_mesh([n, n, 1], [len, len, 0.1], [Grading::Uniform; 3]).unwrap();
    let ov = overset(&g(24, 2.4), &g(14, 1.4), &OUTER_2D, 2);
    let o = opts(true, nothing);
    try_solver(ov, lin_pose(Shear::L2, 0.0), 0.01, &o, |g| {
        let mut u = VectorField::uniform("U", g, U2);
        for p in g.mesh.patches().to_vec() {
            if !p.name.starts_with("c_x") && !p.name.starts_with("c_y") {
                u.set_bc(g, &p.name, Box::new(FixedValue::vector(U2))).unwrap();
            }
        }
        (u, ScalarField::uniform("p", g, 0.0))
    })
}

/// B6c (ADR 1508 amendments 2, 3): the donor weights cannot be made in a mesh one cell thick, and the error says where. The
/// count of donors without a gradient is checked in `overset.rs`, `b6d_a_donor_without_a_determined_gradient_is_counted`.
#[test]
fn b6c_a_mesh_one_cell_thick_is_refused_with_the_cell() {
    let e = g1().err().expect("refused");
    println!("B6c: {e}");
    assert!(e.contains("fringe cell") && e.contains(" at ("), "{e}");
}

/// B6 as registered: a defective set-up, the mesh is refused (amendment 2).
#[test]
#[ignore = "record of a defective set-up, ADR 1508 amendment 2: B6 G1 is refused, degenerate stencil"]
fn b6_registered_set_up_record() {
    let mut s = g1().unwrap();
    let o = opts(true, nothing);
    let exact = |_: Vec3| U2;
    let pose = |t: f64| lin_pose(Shear::L2, t);
    let mut r = Run::default();
    for k in 1..=STEPS {
        step(&mut s, DT, pose(k as f64 * DT), &o, &exact, &mut r);
        take(&s, k, &exact, vec3::norm(U2), &mut r);
    }
    r.print("G1");
    let mut c = Checks::new();
    c.at_least("B6 undetermined donors", r.undetermined as f64, 1.0);
    c.at_most("B6 velocity error", r.e, 1e-10);
    c.finish();
}

fn exact_parts(edit: fn(&mut ExactParts)) -> ExactParts {
    let mut e = ExactParts {
        field: Arc::new(|x| shear(Shear::L3(true), x)),
        start_background: false,
        start_component: false,
        velocity: false,
        hby_a: false,
        own_r_au: false,
    };
    edit(&mut e);
    e
}

/// B7: what is refused names its setting.
#[test]
fn b7_refused_combinations_name_the_setting() {
    let cases: [(&str, Alter); 6] = [
        ("FringeFlux::Prescribed", |s| s.set_fringe_flux(FringeFlux::Prescribed)),
        ("ExactParts::start_background", |s| {
            s.set_exact_coupling_parts(Some(exact_parts(|e| e.start_background = true)))
        }),
        ("ExactParts::start_background", |s| {
            s.set_exact_coupling_parts(Some(exact_parts(|e| e.start_component = true)))
        }),
        ("ADR 0367", |s| {
            s.set_geometry_corrections(true);
            s.set_time_scheme(TimeScheme::Bdf2).unwrap();
        }),
        ("ADR 0367", |s| {
            s.set_geometry_corrections(true);
            s.set_fringe_flux(FringeFlux::PrescribedOwnGradient);
        }),
        ("ADR 0367", |s| {
            s.set_geometry_corrections(true);
            s.settings.rhie_chow_step_consistent = true;
        }),
    ];
    for (names, alter) in cases {
        let case = Shear::L2;
        let mut s = solver(lin_overset(case), lin_pose(case, 0.0), 0.01, &opts(true, alter), |g| {
            let mut u = VectorField::uniform("U", g, U2);
            dirichlet(&mut u, g, g, &|_| U2);
            (u, ScalarField::uniform("p", g, 0.0))
        });
        let e = s.step(DT, lin_pose(case, DT), &[]).expect_err("refused");
        assert!(e.contains(names), "{e}");
    }
}

// ---- the long parts ---------------------------------------------------------------------------------------------------------

/// The three level-2 runs with the options `o`, and `d_200`, `d_400`.
fn level_2(name: &str, o: Opts) -> ([Run; 3], f64, f64) {
    let r = [200, 400, 800].map(|n| tg_run(name, 2, n, o));
    let (d2, d4) = (difference(&r[0], &r[2]), difference(&r[1], &r[2]));
    println!("{name}: d_200 {d2:.4e}, d_400 {d4:.4e}, ratio {:.4}", d2 / d4);
    (r, d2, d4)
}

fn harm(c: &mut Checks, id: &str, on: &([Run; 3], f64, f64), off: &([Run; 3], f64, f64)) {
    for (i, n) in [200, 400, 800].iter().enumerate() {
        c.at_most(
            &format!("{id} e(on) / e(off), TG_2, {n} steps"),
            on.0[i].e / off.0[i].e,
            1.02,
        );
    }
    c.at_most(&format!("{id} d_200(on) / d_200(off)"), on.1 / off.1, 1.02);
    let cont = on.0.iter().chain(&off.0).map(|r| r.cont).fold(0.0, f64::max);
    c.at_most(&format!("{id} A8 continuity"), cont, 1e-9);
    let und: usize = on.0.iter().map(|r| r.undetermined).sum();
    c.at_most(&format!("{id} B5 undetermined donors"), und as f64, 0.0);
}

/// K1, A1 to A6, A8.
#[test]
#[ignore = "long: twelve hundred to fourteen hundred level-2 steps each way (ADR 1508 part A), about 5 minutes"]
fn a_taylor_green_level_and_order() {
    let (off, on) = (level_2("off", opts(false, nothing)), level_2("on", opts(true, nothing)));
    let (off1, on1) = (
        tg_run("off", 1, 200, opts(false, nothing)),
        tg_run("on", 1, 200, opts(true, nothing)),
    );
    let mut c = Checks::new();
    c.at_most(
        "K1 e(TG_2, 800), off, against 3.514e-4",
        (off.0[2].e / 3.514e-4 - 1.0).abs(),
        5e-3,
    );
    c.at_most(
        "K1 d_200, off, against 4.4936e-4",
        (off.1 / 4.4936e-4 - 1.0).abs(),
        5e-3,
    );
    harm(&mut c, "A1, A6", &on, &off);
    c.at_most(
        "A2 e(TG_2, 800), on, over the background alone",
        on.0[2].e / 1.930e-4,
        2.0,
    );
    let order = |a: &Run, b: &Run| (a.e / b.e).log2();
    let (oon, ooff) = (order(&on1, &on.0[2]), order(&off1, &off.0[2]));
    println!("order in space: on {oon:.4}, off {ooff:.4} (ADR 0219 T1c asked for 1.7)");
    c.at_least("A3 order in space, on", oon, 1.5);
    c.at_least("A4 order in space, on - off", oon - ooff, -0.1);
    let r = on.1 / on.2;
    c.check("A5 d_200 / d_400, on", r, (2.5..=3.5).contains(&r), "in [2.5, 3.5]");
    c.finish();
}

/// A7, A8 with BDF2 and three outer iterations.
#[test]
#[ignore = "long: the level-2 runs with BDF2 and three outer iterations (ADR 1508 A7), about 12 minutes"]
fn a7_taylor_green_with_bdf2() {
    let (off, on) = (
        level_2("BDF2, off", opts(false, bdf2_3)),
        level_2("BDF2, on", opts(true, bdf2_3)),
    );
    let mut c = Checks::new();
    harm(&mut c, "A7", &on, &off);
    c.finish();
}

/// The rows of part B: number, name, options, and whether the row keeps a linear field (B1).
fn rows() -> Vec<(usize, &'static str, Opts, bool)> {
    use DonorInterpolation::{Continuous, Quadratic};
    let row = |alter: Alter| opts(true, alter);
    let donors = |alter: Alter, donors| Opts { donors, ..row(alter) };
    vec![
        (1, "BDF2", row(|s| s.set_time_scheme(TimeScheme::Bdf2).unwrap()), true),
        (2, "BDF2, three outer iterations", row(bdf2_3), true),
        (
            3,
            "two outer iterations",
            row(|s| s.set_outer_iterations(2, 1.0, 1.0).unwrap()),
            true,
        ),
        (
            4,
            "geometry corrections",
            row(|s| s.set_geometry_corrections(true)),
            true,
        ),
        (
            5,
            "geometry corrections, least-squares pressure gradient",
            row(|s| {
                s.set_geometry_corrections(true);
                s.set_least_squares_pressure_gradient(true);
            }),
            true,
        ),
        (
            6,
            "consistent geometry corrections",
            row(|s| {
                s.set_geometry_corrections(true);
                s.set_consistent_geometry_corrections(true);
            }),
            true,
        ),
        (
            7,
            "Prescribed",
            row(|s| s.set_fringe_flux(FringeFlux::Prescribed)),
            true,
        ),
        (
            8,
            "PrescribedOwnGradient",
            row(|s| s.set_fringe_flux(FringeFlux::PrescribedOwnGradient)),
            true,
        ),
        (
            9,
            "PrescribedOwnGradient, second-order ring gradient",
            row(|s| {
                s.set_fringe_flux(FringeFlux::PrescribedOwnGradient);
                s.set_second_order_ring_gradient(true);
            }),
            true,
        ),
        (10, "quadratic donors", donors(nothing, Quadratic), true),
        (11, "continuous donors", donors(nothing, Continuous), true),
        (
            12,
            "MassMode::Interpolated",
            Opts {
                mass: MassMode::Interpolated,
                ..row(nothing)
            },
            true,
        ),
        (
            13,
            "rhie_chow_step_consistent",
            row(|s| s.settings.rhie_chow_step_consistent = true),
            true,
        ),
        (14, "upwind", row(|s| s.settings.convection = ConvScheme::Upwind), false),
        (
            15,
            "blended 0.5",
            row(|s| s.settings.convection = ConvScheme::Blended(0.5)),
            false,
        ),
        (
            16,
            "BDF2, PrescribedOwnGradient, quadratic donors",
            donors(
                |s| {
                    s.set_time_scheme(TimeScheme::Bdf2).unwrap();
                    s.set_fringe_flux(FringeFlux::PrescribedOwnGradient);
                },
                Quadratic,
            ),
            true,
        ),
        (
            17,
            "quadratic donors, geometry corrections",
            donors(|s| s.set_geometry_corrections(true), Quadratic),
            true,
        ),
        (
            18,
            "component_diagonal",
            row(|s| s.settings.component_diagonal = true),
            true,
        ),
        (
            19,
            "pressure_lag_check, one corrector",
            row(|s| {
                s.settings.n_correctors = 1;
                s.settings.pressure_lag_check = Some(LagCheck::new(0, LagAction::Warn));
            }),
            true,
        ),
    ]
}

/// B1, B5.
#[test]
#[ignore = "long: sixteen three-dimensional runs (ADR 1508 B1), about 5 minutes"]
fn b1_every_option_keeps_the_linear_field() {
    let mut c = Checks::new();
    for (n, name, o, linear) in rows() {
        if linear && n != 7 {
            let r = lin_run(&format!("L3, row {n}, {name}"), Shear::L3(false), o);
            c.at_most(&format!("B1 row {n} {name}"), r.e, 1e-10);
            c.at_most(&format!("B5 row {n} undetermined donors"), r.undetermined as f64, 0.0);
        }
    }
    c.finish();
}

/// B1 row 7 as registered. `FringeFlux::Prescribed` diverges with the option off as well; the pair is now refused.
#[test]
#[ignore = "known miss, ADR 1508 amendment 4: B1 row 7 E 3.61e5 (limit 1e-10), unstable without the option too; refused since"]
fn b1_row_7_prescribed_known_miss() {
    let (_, name, o, _) = rows().swap_remove(6);
    let r = lin_run(name, Shear::L3(false), o);
    let mut c = Checks::new();
    c.at_most("B1 row 7", r.e, 1e-10);
    c.finish();
}

/// B8, B9, B5 (amendment 4): the corrections on warped meshes, where they are not zero.
#[test]
#[ignore = "long: eleven three-dimensional runs on warped meshes (ADR 1508 B8), about 3 minutes"]
fn b8_the_corrections_on_warped_meshes() {
    let none = lin_run("W3, no corrections, on", Shear::W3, opts(true, nothing));
    let mut cases: Vec<(String, Opts, bool)> = rows()
        .into_iter()
        .filter(|r| [4, 5, 6, 17].contains(&r.0))
        .map(|(n, name, o, _)| (format!("row {n} {name}"), o, n == 4 || n == 6))
        .collect();
    let quadratic = Opts {
        donors: DonorInterpolation::Quadratic,
        ..cases[2].1
    };
    cases.push(("row 6 with quadratic donors".into(), quadratic, false));
    let mut c = Checks::new();
    for (name, o, acts) in cases {
        let off = lin_run(&format!("W3, {name}, off"), Shear::W3, Opts { on: false, ..o });
        let on = lin_run(&format!("W3, {name}, on"), Shear::W3, o);
        c.at_most(&format!("B8 {name}: E(on) / E(off)"), on.e / off.e, 1.02);
        c.at_most(&format!("B5 {name}: undetermined donors"), on.undetermined as f64, 0.0);
        if acts {
            c.at_least(&format!("B9 {name}"), (on.e - none.e).abs() / none.e, 1e-3);
        }
    }
    c.finish();
}

/// B2, B5.
#[test]
#[ignore = "long: thirty-six level-1 runs (ADR 1508 B2), about 5 minutes"]
fn b2_no_option_makes_the_vortex_worse() {
    let mut c = Checks::new();
    for (n, name, o, _) in rows().into_iter().filter(|r| r.0 != 7) {
        let off = tg_run(&format!("row {n}, {name}, off"), 1, 200, Opts { on: false, ..o });
        let on = tg_run(&format!("row {n}, {name}, on"), 1, 200, o);
        c.at_most(&format!("B2 row {n} {name}: e(on) / e(off)"), on.e / off.e, 1.02);
        c.at_most(&format!("B5 row {n} undetermined donors"), on.undetermined as f64, 0.0);
    }
    c.finish();
}

/// C0 to C3.
#[test]
#[ignore = "long: fifteen three-dimensional runs (ADR 1508 part C), about 5 minutes"]
fn c_which_part_holds_the_rest_of_the_turning_case() {
    let p3 = Shear::L3(true);
    let g: Alter = |s| s.set_fringe_flux(FringeFlux::PrescribedOwnGradient);
    let runs: [(&str, Opts); 10] = [
        (
            "S",
            opts(false, |s| {
                s.set_exact_coupling_parts(Some(exact_parts(|e| {
                    e.start_background = true;
                    e.start_component = true;
                })))
            }),
        ),
        (
            "V",
            opts(true, |s| {
                s.set_exact_coupling_parts(Some(exact_parts(|e| e.velocity = true)))
            }),
        ),
        (
            "H",
            opts(true, |s| {
                s.set_exact_coupling_parts(Some(exact_parts(|e| e.hby_a = true)))
            }),
        ),
        (
            "A",
            opts(true, |s| {
                s.set_exact_coupling_parts(Some(exact_parts(|e| e.own_r_au = true)))
            }),
        ),
        (
            "K",
            Opts {
                changed: true,
                ..opts(true, nothing)
            },
        ),
        ("RF", opts(true, |s| s.set_fixed_fringe_pressure(Some(0.0)))),
        (
            "RK",
            opts(true, |s| {
                s.set_exact_changed_face_velocity(Some(Arc::new(|x| shear(Shear::L3(true), x))))
            }),
        ),
        ("G", opts(true, g)),
        ("O2", opts(true, |s| s.set_outer_iterations(2, 1.0, 1.0).unwrap())),
        (
            "GV",
            opts(true, |s| {
                s.set_fringe_flux(FringeFlux::PrescribedOwnGradient);
                s.set_exact_coupling_parts(Some(exact_parts(|e| e.velocity = true)));
            }),
        ),
    ];
    let w3 = lin_run("W3", p3, opts(true, nothing));
    let pc1 = component_alone(STEPS);
    let rest = w3.e - pc1.e;
    println!("rest X = {rest:.4e}");
    let mut c = Checks::new();
    c.at_most("C0 |E(W3) - 3.1667e-4|", (w3.e - 3.1667e-4).abs(), 5e-9);
    c.at_most("C0 |E(PC1) - 2.1267e-4|", (pc1.e - 2.1267e-4).abs(), 5e-9);
    let (mut best, mut cont) = ((f64::NEG_INFINITY, ""), w3.cont.max(pc1.cont));
    for (name, o) in runs {
        let r = lin_run(name, p3, o);
        let s = (w3.e - r.e) / rest;
        println!("share s_{name} = {s:.4}");
        if name != "O2" && name != "GV" && s > best.0 {
            best = (s, name);
        }
        cont = cont.max(r.cont);
    }
    let (w, p) = (
        lin_run_steps("W3, 80 steps", p3, opts(true, nothing), 2 * STEPS),
        component_alone(2 * STEPS),
    );
    println!("rest with half the step over the rest: {:.4}", (w.e - p.e) / rest);
    c.at_least(&format!("C1 largest share, run {}", best.1), best.0, 0.5);
    c.at_most("C3 continuity", cont, 1e-9);
    c.finish();
}

/// D1.
#[test]
#[ignore = "timing (ADR 1508 D1), about 2 minutes: run it alone"]
fn d1_cost_per_step() {
    let mut ratios: Vec<f64> = (0..5)
        .map(|k| {
            let off = lin_run("P3 off", Shear::L3(true), opts(false, nothing));
            let on = lin_run("P3 on", Shear::L3(true), opts(true, nothing));
            println!("pair {k}: ratio {:.4}", on.step_time / off.step_time);
            on.step_time / off.step_time
        })
        .collect();
    ratios.sort_by(f64::total_cmp);
    let mut c = Checks::new();
    c.at_most("D1 median time per step, on / off", ratios[2], 1.05);
    c.finish();
}
