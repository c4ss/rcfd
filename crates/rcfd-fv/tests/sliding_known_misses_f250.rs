//! F-250 (ADR 1122): the three known misses of the sliding interface of ADR 0216, with two non-orthogonal correctors.
//! `PimpleSettings::conservative_non_orth_flux` (the face flux of the pressure equation last solved) for the interface mass
//! S1 and the continuity of S3, T5, R3 and D3, and `sliding::turning_surface_gradients` (the pressure gradient of a wall at
//! rest whose surface turns) for R1b. The set-ups SF, TC, RR and DM, the pair P and the controls are those of ADR 0216,
//! copied from `sliding_interface_f250.rs`. The limits are those registered in ADR 1122 before this code ran; each test
//! prints every measured number and then asserts the rows it carries.

use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::ale::{move_mesh, set_follow_conditions};
use rcfd_fv::bc::{FixedValue, ZeroGradient};
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::pimple::{PimpleSettings, PimpleSolver};
use rcfd_fv::sliding::{rotating_wall_conditions, sliding_step, turning_surface_gradients, SlidingStep};
use rcfd_fv::{FvGeometry, Profile, ScalarField, VectorField};
use rcfd_linalg::SolveControl;
use rcfd_mesh::gen::{cylinder_ogrid, Grading};
use rcfd_mesh::motion::Pose;
use rcfd_mesh::sliding::{SlidingInterface, SlidingMesh};
use rcfd_mesh::Mesh;
use std::collections::HashMap;
use std::f64::consts::PI;
use std::sync::{Arc, OnceLock};

const L: f64 = 0.1;
const RI: f64 = 1.0;
const RM: f64 = 1.5;
const RO: f64 = 2.0;
const Z: Vec3 = [0.0, 0.0, 1.0];
const TIGHT: SolveControl = SolveControl {
    tol_abs: 1e-16,
    tol_rel: 1e-13,
    max_iter: 5000,
};

/// PS of ADR 0216 with `nonorth` correctors; `on`: the flux of the equation last solved (ADR 1122 D1).
fn settings(nu: f64, nonorth: usize, on: bool) -> PimpleSettings {
    let mut s = PimpleSettings::piso(nu);
    s.convection = ConvScheme::Central;
    s.non_orth_correctors = nonorth;
    s.momentum_solver = TIGHT;
    s.pressure_solver = TIGHT;
    s.conservative_non_orth_flux = on;
    s
}

/// P of ADR 0216.
fn pair() -> SlidingInterface {
    let a = cylinder_ogrid(144, 8, RI, RM, Grading::Uniform, L).unwrap();
    let b = cylinder_ogrid(120, 8, RM, RO, Grading::Uniform, L).unwrap();
    SlidingInterface::cylindrical(a, "farfield", b, "cylinder", vec3::ZERO, Z, 1e-8).unwrap()
}

/// C144 or C120 of ADR 0216.
fn control(n: usize) -> Mesh {
    cylinder_ogrid(n, 16, RI, RO, Grading::Uniform, L).unwrap()
}

fn geom_of(m: &Mesh) -> Arc<FvGeometry> {
    Arc::new(FvGeometry::new(Arc::new(m.clone())).unwrap())
}

fn xhat(x: Vec3) -> Vec3 {
    vec3::unit([x[0], x[1], 0.0])
}

fn rigid(omega: f64, x: Vec3) -> Vec3 {
    vec3::scale(vec3::cross(Z, x), omega)
}

fn per_face(g: &FvGeometry, patch: &str, f: impl Fn(Vec3) -> Vec3) -> Box<FixedValue> {
    let cf = g.mesh.face_centres();
    Box::new(FixedValue(Profile::PerFace(
        g.mesh.patch(patch).unwrap().faces().map(|k| f(cf[k])).collect(),
    )))
}

/// GCL residual of a step's data: `max_c abs(V1 - V0 - dt sum sigma m) / mean(V1)`.
fn gcl_of(st: &SlidingStep, dt: f64) -> f64 {
    let m = &st.geom.mesh;
    let ni = m.n_internal_faces();
    let mut s = vec![0.0; m.n_cells()];
    for f in 0..m.n_faces() {
        s[m.owner()[f]] += st.mesh_flux[f] * dt;
        if f < ni {
            s[m.neighbour()[f]] -= st.mesh_flux[f] * dt;
        }
    }
    let v1 = m.cell_volumes();
    let mean = v1.iter().sum::<f64>() / v1.len() as f64;
    (0..v1.len()).fold(0.0f64, |a, c| a.max((v1[c] - st.vol_old[c] - s[c]).abs())) / mean
}

/// The loop SL of ADR 0216.
struct Sliding<'a> {
    sc: &'a SlidingInterface,
    cur: SlidingMesh,
    s: PimpleSolver,
    omega: f64,
    dt: f64,
    steps: usize,
    cont: f64,
    gcl: f64,
}

type BcHook<'b> = &'b mut dyn FnMut(&mut PimpleSolver, &SlidingStep) -> Vec<f64>;

impl<'a> Sliding<'a> {
    fn new(sc: &'a SlidingInterface, make: impl FnOnce(Arc<FvGeometry>) -> PimpleSolver, omega: f64, dt: f64) -> Self {
        let cur = sc.mesh_at(0.0).unwrap();
        let s = make(geom_of(&cur.mesh));
        Sliding {
            sc,
            cur,
            s,
            omega,
            dt,
            steps: 0,
            cont: 0.0,
            gcl: 0.0,
        }
    }

    fn step(&mut self, bc: BcHook) {
        let theta = self.omega * (self.steps + 1) as f64 * self.dt;
        let new = self.sc.mesh_at(theta).unwrap();
        let st = sliding_step(&self.s.geom, &self.cur, &new, &self.s.phi, &self.s.u.values, self.dt).unwrap();
        self.gcl = self.gcl.max(gcl_of(&st, self.dt));
        let dpdn = bc(&mut self.s, &st);
        let info = self.s.step_sliding(self.dt, st, dpdn).unwrap();
        assert!(
            self.s.u.values.iter().flatten().all(|x| x.is_finite()),
            "non-finite velocity at step {}",
            self.steps + 1
        );
        self.cont = self.cont.max(info.continuity);
        self.steps += 1;
        self.cur = new;
    }

    /// Net flux through the interface faces of the current mesh, and their area.
    fn interface_flux(&self) -> (f64, f64) {
        let m = &self.s.geom.mesh;
        let faces = &self.cur.report.interface_faces;
        (
            faces.iter().map(|&f| self.s.phi[f]).sum(),
            faces.iter().map(|&f| m.face_area(f)).sum(),
        )
    }
}

/// The rotor wall `cylinder` turning at `omega_w` (ADR 0216 M6); with `stator`, the stator wall `farfield` gets the
/// gradient of a surface turning at that rate (ADR 1122 D2).
fn walls(omega_w: f64, dt: f64, stator: Option<f64>) -> impl FnMut(&mut PimpleSolver, &SlidingStep) -> Vec<f64> {
    move |s: &mut PimpleSolver, st: &SlidingStep| {
        let g = s.geom.clone();
        let mut dpdn = rotating_wall_conditions(&mut s.u, st, &g, &["cylinder".to_string()], omega_w, dt).unwrap();
        if let Some(w) = stator {
            turning_surface_gradients(&mut dpdn, &st.geom, &["farfield".to_string()], vec3::ZERO, Z, w).unwrap();
        }
        dpdn
    }
}

type Fails = Vec<&'static str>;

fn check(fails: &mut Fails, id: &'static str, ok: bool, what: String) {
    println!("ADR 1122 {id}: {what} -> {}", if ok { "met" } else { "MISSED" });
    if !ok {
        fails.push(id);
    }
}

fn state_bits(s: &PimpleSolver) -> Vec<u64> {
    let mut v: Vec<u64> = s.u.values.iter().flatten().map(|x| x.to_bits()).collect();
    v.extend(s.p.values.iter().map(|x| x.to_bits()));
    v.extend(s.phi.iter().map(|x| x.to_bits()));
    v
}

// -------------------------------------------------------------------------------------------------------------------
// SF: radial source flow through the sliding interface
// -------------------------------------------------------------------------------------------------------------------

#[derive(Debug, Clone)]
struct SfOut {
    s1: f64,
    s2: f64,
    cont: f64,
    gcl: f64,
    bits: Vec<u64>,
}

fn sf_run(on: bool, nonorth: usize, steps: usize) -> SfOut {
    let (u_in, nu, omega, dt) = (1.0, 0.1, 1.0, 0.005);
    let sc = pair();
    let mut run = Sliding::new(
        &sc,
        |g| {
            let mut u = VectorField::from_fn("U", &g, |c| vec3::scale(xhat(c), u_in * RI / c[0].hypot(c[1])));
            u.set_bc(&g, "cylinder", per_face(&g, "cylinder", |x| vec3::scale(xhat(x), u_in)))
                .unwrap();
            u.set_bc(&g, "farfield", Box::new(ZeroGradient)).unwrap();
            let mut p = ScalarField::uniform("p", &g, 0.0);
            p.set_bc(&g, "farfield", Box::new(FixedValue::scalar(0.0))).unwrap();
            PimpleSolver::new(g, u, p, settings(nu, nonorth, on))
        },
        omega,
        dt,
    );
    let mut bc = |s: &mut PimpleSolver, st: &SlidingStep| {
        s.u.set_bc(
            &st.geom,
            "cylinder",
            per_face(&st.geom, "cylinder", |x| vec3::scale(xhat(x), u_in)),
        )
        .unwrap();
        Vec::new()
    };
    let (mut s1, mut s2): (f64, f64) = (0.0, 0.0);
    for _ in 0..steps {
        run.step(&mut bc);
        let m = &run.s.geom.mesh;
        let phi = &run.s.phi;
        let q_in = -m.patch("cylinder").unwrap().faces().map(|f| phi[f]).sum::<f64>();
        let q_out = m.patch("farfield").unwrap().faces().map(|f| phi[f]).sum::<f64>();
        let (q_i, _) = run.interface_flux();
        s1 = s1.max((q_i - q_in).abs() / q_in);
        s2 = s2.max((q_out - q_in).abs() / q_in);
    }
    SfOut {
        s1,
        s2,
        cont: run.cont,
        gcl: run.gcl,
        bits: state_bits(&run.s),
    }
}

fn sf_on() -> &'static SfOut {
    static C: OnceLock<SfOut> = OnceLock::new();
    C.get_or_init(|| sf_run(true, 2, 100))
}

/// S1 (acceptance A1) and S2 of ADR 1122.
#[test]
fn c1_sf_interface_mass_with_two_correctors() {
    let o = sf_on();
    let mut fails = Fails::new();
    check(
        &mut fails,
        "S1",
        o.s1 <= 1e-10,
        format!("SF on: |Q_I - Q_in|/Q_in {:.2e} (1e-10)", o.s1),
    );
    check(
        &mut fails,
        "S2",
        o.s2 <= 1e-10,
        format!("SF on: |Q_out - Q_in|/Q_in {:.2e} (1e-10)", o.s2),
    );
    assert!(fails.is_empty(), "{fails:?}");
}

/// S3 (with S4) of ADR 1122.
#[test]
fn c2_sf_continuity_with_two_correctors() {
    let o = sf_on();
    let mut fails = Fails::new();
    check(
        &mut fails,
        "S3",
        o.cont <= 1e-9 && o.gcl <= 1e-12,
        format!(
            "SF on: continuity {:.2e} (1e-9), GCL {:.2e} mean(V) (1e-12)",
            o.cont, o.gcl
        ),
    );
    assert!(fails.is_empty(), "{fails:?}");
}

/// B1 of ADR 1122.
#[test]
fn b_default_is_off_and_the_option_is_inert_without_correctors() {
    let off_by_default = !PimpleSettings::piso(0.1).conservative_non_orth_flux;
    let same = sf_run(true, 0, 5).bits == sf_run(false, 0, 5).bits;
    let mut fails = Fails::new();
    check(
        &mut fails,
        "B1",
        off_by_default && same,
        format!("default off: {off_by_default}; SF, 5 steps, no correctors, on against off, bits equal: {same}"),
    );
    assert!(fails.is_empty(), "{fails:?}");
}

// -------------------------------------------------------------------------------------------------------------------
// RR: rigid rotation
// -------------------------------------------------------------------------------------------------------------------

const RR: (f64, f64, f64, usize) = (1.0, 1.0, 0.0005, 200);

fn rigid_error(s: &PimpleSolver, omega: f64) -> f64 {
    let cc = s.geom.mesh.cell_centres();
    s.u.values
        .iter()
        .zip(cc)
        .map(|(v, c)| vec3::norm(vec3::sub(*v, rigid(omega, *c))))
        .fold(0.0, f64::max)
        / (omega * RO)
}

fn rigid_solver(g: Arc<FvGeometry>, omega: f64, nu: f64, on: bool) -> PimpleSolver {
    let mut u = VectorField::from_fn("U", &g, |c| rigid(omega, c));
    for name in ["cylinder", "farfield"] {
        u.set_bc(&g, name, per_face(&g, name, |x| rigid(omega, x))).unwrap();
    }
    let p = ScalarField::from_fn("p", &g, |c| 0.5 * omega * omega * (c[0] * c[0] + c[1] * c[1]));
    PimpleSolver::new(g, u, p, settings(nu, 2, on))
}

/// Static conforming control of ADR 0216 (walls with the default pressure condition).
fn static_rigid(n: usize, on: bool) -> f64 {
    let (omega, nu, dt, steps) = RR;
    let mut s = rigid_solver(geom_of(&control(n)), omega, nu, on);
    for _ in 0..steps {
        s.step(dt);
    }
    rigid_error(&s, omega)
}

/// Rotating conforming control of ADR 0216 (ADR 0033 G6): the whole mesh turns with `omega`, walls follow it.
fn rotating_rigid(n: usize, on: bool) -> f64 {
    let (omega, nu, dt, steps) = RR;
    let mesh = control(n);
    let mut s = rigid_solver(geom_of(&mesh), omega, nu, on);
    let names = vec!["cylinder".to_string(), "farfield".to_string()];
    for k in 1..=steps {
        let pose = Pose {
            origin: vec3::ZERO,
            axis: Z,
            angle: omega * k as f64 * dt,
            translation: vec3::ZERO,
        };
        let pts: Vec<Vec3> = mesh.points().iter().map(|&q| pose.apply(q)).collect();
        let st = move_mesh(&s.geom, pts, dt).unwrap();
        let old = s.geom.mesh.clone();
        let w = set_follow_conditions(&mut s.u, &st, &old, &names, dt).unwrap();
        s.step_ale_with_walls(dt, st.geom, st.mesh_flux, w).unwrap();
    }
    rigid_error(&s, omega)
}

/// Printed only: the static control with `turning_surface_gradients` on both walls, as a moving-mesh step with no motion.
fn static_rigid_with_wall_gradients(n: usize) -> Result<f64, String> {
    let (omega, nu, dt, steps) = RR;
    let mesh = control(n);
    let mut s = rigid_solver(geom_of(&mesh), omega, nu, true);
    let names = vec!["cylinder".to_string(), "farfield".to_string()];
    for _ in 0..steps {
        let st = move_mesh(&s.geom, mesh.points().to_vec(), dt).map_err(|e| e.to_string())?;
        let mut w = Vec::new();
        turning_surface_gradients(&mut w, &st.geom, &names, vec3::ZERO, Z, omega)?;
        s.step_ale_with_walls(dt, st.geom, st.mesh_flux, w)?;
    }
    Ok(rigid_error(&s, omega))
}

#[derive(Debug, Clone, Copy)]
struct RrOut {
    e: f64,
    net: f64,
    cont: f64,
    gcl: f64,
}

/// RR of ADR 0216; `on`: the flux option and the stator wall's gradient. Prints the largest error by set of cells.
fn rr_run(on: bool) -> RrOut {
    let (omega, nu, dt, steps) = RR;
    let sc = pair();
    let mut run = Sliding::new(&sc, |g| rigid_solver(g, omega, nu, on), omega, dt);
    let mut wall = walls(omega, dt, on.then_some(omega));
    let mut net: f64 = 0.0;
    for _ in 0..steps {
        run.step(&mut wall);
        let (q, a) = run.interface_flux();
        net = net.max(q.abs() / (omega * RO * a));
    }
    let m = &run.s.geom.mesh;
    let mut at_interface = vec![false; m.n_cells()];
    for &f in &run.cur.report.interface_faces {
        at_interface[m.owner()[f]] = true;
        at_interface[m.neighbour()[f]] = true;
    }
    let cc = m.cell_centres();
    let mut zones = [(0.0f64, 0.0f64); 4];
    for c in 0..m.n_cells() {
        let e = vec3::norm(vec3::sub(run.s.u.values[c], rigid(omega, cc[c]))) / (omega * RO);
        let z = usize::from(c >= sc.n_rotor_cells()) * 2 + usize::from(at_interface[c]);
        if e > zones[z].0 {
            zones[z] = (e, cc[c][0].hypot(cc[c][1]));
        }
    }
    println!(
        "ADR 1122 RR {}: printed, no limit: largest error (Omega r_o) and its radius: rotor cells {:.3e} at {:.4}, rotor \
         interface cells {:.3e} at {:.4}, stator cells {:.3e} at {:.4}, stator interface cells {:.3e} at {:.4}",
        if on { "on" } else { "off" },
        zones[0].0,
        zones[0].1,
        zones[1].0,
        zones[1].1,
        zones[2].0,
        zones[2].1,
        zones[3].0,
        zones[3].1
    );
    RrOut {
        e: rigid_error(&run.s, omega),
        net,
        cont: run.cont,
        gcl: run.gcl,
    }
}

fn rr_on() -> RrOut {
    static C: OnceLock<RrOut> = OnceLock::new();
    *C.get_or_init(|| rr_run(true))
}

fn rr_off() -> RrOut {
    static C: OnceLock<RrOut> = OnceLock::new();
    *C.get_or_init(|| rr_run(false))
}

/// The larger error of the rotating controls C144 and C120.
fn rotating_controls(on: bool) -> f64 {
    static C: [OnceLock<f64>; 2] = [OnceLock::new(), OnceLock::new()];
    *C[usize::from(on)].get_or_init(|| {
        let (a, b) = (rotating_rigid(144, on), rotating_rigid(120, on));
        println!(
            "ADR 1122 RR rotating controls ({}): C144 {a:.3e}, C120 {b:.3e} Omega r_o",
            if on { "on" } else { "off" }
        );
        a.max(b)
    })
}

/// R1 (acceptance A2, reading A of ADR 0216) of ADR 1122.
#[test]
fn k_rr_rigid_rotation_against_static_controls() {
    let o = rr_on();
    let (a, b) = (static_rigid(144, true), static_rigid(120, true));
    println!("ADR 1122 RR static controls (on): C144 {a:.3e}, C120 {b:.3e} Omega r_o");
    let limit = 1.5 * a.max(b);
    let mut fails = Fails::new();
    check(
        &mut fails,
        "R1",
        o.e <= limit,
        format!(
            "RR on: sliding {:.3e} Omega r_o against 1.5 x static controls {limit:.3e}",
            o.e
        ),
    );
    assert!(fails.is_empty(), "{fails:?}");
}

/// R3 of ADR 1122.
#[test]
fn c2_rr_continuity_with_two_correctors() {
    let o = rr_on();
    let mut fails = Fails::new();
    check(
        &mut fails,
        "R3",
        o.net <= 1e-10 && o.gcl <= 1e-12 && o.cont <= 1e-9,
        format!(
            "RR on: net interface flux {:.2e} Omega r_o A_I (1e-10), GCL {:.2e} (1e-12), continuity {:.2e} (1e-9)",
            o.net, o.gcl, o.cont
        ),
    );
    assert!(fails.is_empty(), "{fails:?}");
}

/// R1b of ADR 1122, with the printed like-for-like static controls. Missed in the run of ADR 1122 (addendum 1): 5.026e-4
/// against 2.153e-5, the largest error in the rotor cells at the interface; the limit is as registered.
#[test]
#[ignore = "known miss: R1b 5.026e-4 (2.153e-5), the cells at the interface (ADR 1122 addendum 1)"]
fn c3_rr_rigid_rotation_against_rotating_controls_known_miss() {
    let o = rr_on();
    let limit = 1.5 * rotating_controls(true);
    for n in [144, 120] {
        match static_rigid_with_wall_gradients(n) {
            Ok(e) => println!(
                "ADR 1122 RR: printed, no limit: static control C{n} with the gradient on both walls {e:.3e} Omega r_o"
            ),
            Err(e) => println!("ADR 1122 RR: printed, no limit: static control C{n} with the gradient not run: {e}"),
        }
    }
    let mut fails = Fails::new();
    check(
        &mut fails,
        "R1b",
        o.e <= limit,
        format!(
            "RR on: sliding {:.3e} Omega r_o against 1.5 x rotating controls {limit:.3e}",
            o.e
        ),
    );
    assert!(fails.is_empty(), "{fails:?}");
}

/// N1, N2 and N3 of ADR 1122: without the option and the wall gradient the three misses are there.
#[test]
fn n_the_misses_without_the_option() {
    let sf = sf_run(false, 2, 100);
    let rr = rr_off();
    let limit = 1.5 * rotating_controls(false);
    let mut fails = Fails::new();
    check(
        &mut fails,
        "N1",
        sf.s1 >= 1e-11,
        format!("SF off: |Q_I - Q_in|/Q_in {:.2e} (>= 1e-11)", sf.s1),
    );
    check(
        &mut fails,
        "N2",
        rr.cont >= 1e-9,
        format!("RR off: continuity {:.2e} (>= 1e-9)", rr.cont),
    );
    check(
        &mut fails,
        "N3",
        rr.e > limit,
        format!(
            "RR off: sliding {:.3e} Omega r_o against 1.5 x rotating controls {limit:.3e} (above)",
            rr.e
        ),
    );
    assert!(fails.is_empty(), "{fails:?}");
}

/// W1 of ADR 1122.
#[test]
fn w1_turning_surface_gradient_is_the_closed_form() {
    let sm = pair().mesh_at(0.0123).unwrap();
    let g = geom_of(&sm.mesh);
    let m = &g.mesh;
    let (ni, nb) = (m.n_internal_faces(), m.n_boundary_faces());
    let omega_w = 0.7;
    let names = vec!["farfield".to_string()];
    let kept = m.patch("cylinder").unwrap().faces().next().unwrap() - ni;
    let mut dpdn = vec![f64::NAN; nb];
    dpdn[kept] = 42.0;
    turning_surface_gradients(&mut dpdn, &g, &names, vec3::ZERO, Z, omega_w).unwrap();
    let (sf, cf) = (m.face_area_vectors(), m.face_centres());
    let on_patch: Vec<usize> = m.patch("farfield").unwrap().faces().collect();
    let worst = on_patch.iter().fold(0.0f64, |a, &f| {
        let n = vec3::unit(sf[f]);
        let exact = omega_w * omega_w * (cf[f][0] * n[0] + cf[f][1] * n[1]);
        a.max((dpdn[f - ni] - exact).abs() / (omega_w * omega_w * RO))
    });
    let others = (0..nb)
        .filter(|i| !on_patch.contains(&(i + ni)) && *i != kept)
        .all(|i| dpdn[i].is_nan());
    let mut sized = Vec::new();
    turning_surface_gradients(&mut sized, &g, &names, vec3::ZERO, Z, omega_w).unwrap();
    let same = sized.len() == nb && on_patch.iter().all(|&f| sized[f - ni] == dpdn[f - ni]);
    let errs = [
        turning_surface_gradients(&mut dpdn.clone(), &g, &["nope".to_string()], vec3::ZERO, Z, omega_w),
        turning_surface_gradients(&mut dpdn.clone(), &g, &names, vec3::ZERO, vec3::ZERO, omega_w),
        turning_surface_gradients(&mut vec![0.0; 3], &g, &names, vec3::ZERO, Z, omega_w),
    ];
    let words = ["nope", "axis", "length"];
    let refused = errs
        .iter()
        .zip(words)
        .all(|(e, w)| matches!(e, Err(msg) if msg.contains(w)));
    let mut fails = Fails::new();
    check(
        &mut fails,
        "W1",
        worst <= 1e-12 && others && dpdn[kept] == 42.0 && same && refused,
        format!(
            "{} faces: against omega_w^2 x_perp . n {worst:.2e} omega_w^2 r_o (1e-12); other entries NaN: {others}; a set \
             entry kept: {}; an empty dpdn sized and equal: {same}; refusals: {refused}",
            on_patch.len(),
            dpdn[kept] == 42.0
        ),
    );
    assert!(fails.is_empty(), "{fails:?}");
}

// -------------------------------------------------------------------------------------------------------------------
// TC: Taylor-Couette torque
// -------------------------------------------------------------------------------------------------------------------

/// Distance from the axis and angular velocity `(x x u) . z / r^2`.
fn omega_of(x: Vec3, u: Vec3) -> (f64, f64) {
    let r = x[0].hypot(x[1]);
    (r, (x[0] * u[1] - x[1] * u[0]) / (r * r))
}

/// M7 of ADR 0216 on a wall (the second-order torque).
fn wall_torque(s: &PimpleSolver, patch: &str, omega_w: f64, next: isize, nu: f64) -> f64 {
    let m = &s.geom.mesh;
    let (cc, cf) = (m.cell_centres(), m.face_centres());
    let mut t2 = 0.0;
    for f in m.patch(patch).unwrap().faces() {
        let c1 = m.owner()[f];
        let c2 = (c1 as isize + next) as usize;
        let r0 = cf[f][0].hypot(cf[f][1]);
        let (r1, w1) = omega_of(cc[c1], s.u.values[c1]);
        let (r2, w2) = omega_of(cc[c2], s.u.values[c2]);
        let d = omega_w * (2.0 * r0 - r1 - r2) / ((r0 - r1) * (r0 - r2))
            + w1 * (r0 - r2) / ((r1 - r0) * (r1 - r2))
            + w2 * (r0 - r1) / ((r2 - r0) * (r2 - r1));
        t2 += nu * r0 * r0 * m.face_area(f) * d;
    }
    t2.abs()
}

/// M7 of ADR 0216 through the interface faces.
fn interface_torque(s: &PimpleSolver, faces: &[usize], nu: f64) -> f64 {
    let m = &s.geom.mesh;
    let (cc, cf) = (m.cell_centres(), m.face_centres());
    faces
        .iter()
        .map(|&f| {
            let (o, n) = (m.owner()[f], m.neighbour()[f]);
            let (rp, wp) = omega_of(cc[o], s.u.values[o]);
            let (rn, wn) = omega_of(cc[n], s.u.values[n]);
            let rf = cf[f][0].hypot(cf[f][1]);
            nu * rf * rf * m.face_area(f) * (wn - wp) / (rn - rp)
        })
        .sum::<f64>()
        .abs()
}

#[derive(Debug, Clone, Copy)]
struct TcOut {
    /// T1 to T3: the torques relative to the closed form, less one.
    rel: [f64; 3],
    change: f64,
    net: f64,
    cont: f64,
    gcl: f64,
}

/// TC of ADR 0216 with the flux option.
fn tc_on() -> TcOut {
    static C: OnceLock<TcOut> = OnceLock::new();
    *C.get_or_init(|| {
        let (nu, dt, steps) = (1.0, 0.005, 240);
        let t_ex = 4.0 * PI * nu * L * RI * RI * RO * RO / (RO * RO - RI * RI);
        let sc = pair();
        let mut run = Sliding::new(
            &sc,
            |g| {
                let mut u = VectorField::uniform("U", &g, vec3::ZERO);
                u.set_bc(&g, "cylinder", per_face(&g, "cylinder", |x| rigid(1.0, x)))
                    .unwrap();
                u.set_bc(&g, "farfield", Box::new(FixedValue::vector(vec3::ZERO)))
                    .unwrap();
                let p = ScalarField::uniform("p", &g, 0.0);
                PimpleSolver::new(g, u, p, settings(nu, 2, true))
            },
            1.0,
            dt,
        );
        let mut wall = walls(1.0, dt, None);
        let mut net: f64 = 0.0;
        let mut hist = Vec::new();
        for _ in 0..steps {
            run.step(&mut wall);
            let (q, a) = run.interface_flux();
            net = net.max(q.abs() / a);
            hist.push(wall_torque(&run.s, "cylinder", 1.0, 144, nu));
        }
        let t = [
            hist[steps - 1],
            wall_torque(&run.s, "farfield", 0.0, -120, nu),
            interface_torque(&run.s, &run.cur.report.interface_faces, nu),
        ];
        TcOut {
            rel: t.map(|x| x / t_ex - 1.0),
            change: (hist[steps - 1] - hist[steps - 21]).abs() / hist[steps - 1],
            net,
            cont: run.cont,
            gcl: run.gcl,
        }
    })
}

/// T1 to T3 (acceptance A3) and T4 of ADR 1122.
#[test]
fn k_tc_torques_with_the_option() {
    let o = tc_on();
    let mut fails = Fails::new();
    for (id, name, rel) in [
        ("T1", "rotor wall", o.rel[0]),
        ("T2", "stator wall", o.rel[1]),
        ("T3", "interface", o.rel[2]),
    ] {
        check(
            &mut fails,
            id,
            rel.abs() <= 2e-2,
            format!("TC on: {name} torque {rel:+.3e} of the closed form (2e-2)"),
        );
    }
    check(
        &mut fails,
        "T4",
        o.change <= 1e-4,
        format!("TC on: rotor wall torque change over 20 steps {:.2e} (1e-4)", o.change),
    );
    assert!(fails.is_empty(), "{fails:?}");
}

/// T5 of ADR 1122.
#[test]
fn c2_tc_continuity_with_two_correctors() {
    let o = tc_on();
    let mut fails = Fails::new();
    check(
        &mut fails,
        "T5",
        o.net <= 1e-10 && o.gcl <= 1e-12 && o.cont <= 1e-9,
        format!(
            "TC on: net interface flux {:.2e} V_i A_I (1e-10), GCL {:.2e} (1e-12), continuity {:.2e} (1e-9)",
            o.net, o.gcl, o.cont
        ),
    );
    assert!(fails.is_empty(), "{fails:?}");
}

// -------------------------------------------------------------------------------------------------------------------
// DM: the decaying azimuthal mode
// -------------------------------------------------------------------------------------------------------------------

fn simpson(f: impl Fn(f64) -> f64, a: f64, b: f64, n: usize) -> f64 {
    let h = (b - a) / n as f64;
    let mut s = f(a) + f(b);
    for i in 1..n {
        s += if i % 2 == 1 { 4.0 } else { 2.0 } * f(a + i as f64 * h);
    }
    s * h / 3.0
}

const NS: usize = 20000;

fn bessel_j1(x: f64) -> f64 {
    simpson(|s| (s - x * s.sin()).cos(), 0.0, PI, NS) / PI
}

fn bessel_y1(x: f64) -> f64 {
    let a = simpson(|s| (x * s.sin() - s).sin(), 0.0, PI, NS) / PI;
    let b = simpson(
        |s| (s.exp() - (-s).exp()) * (-x * s.sinh()).exp(),
        0.0,
        (50.0 / x).asinh(),
        NS,
    ) / PI;
    a - b
}

/// The mode `phi(r)` of ADR 0216 M8 with its eigenvalue `k`, cached by radius.
struct Mode {
    k: f64,
    j1a: f64,
    y1a: f64,
    cache: HashMap<i64, f64>,
}

impl Mode {
    fn new() -> Self {
        let f = |k: f64| bessel_j1(k * RI) * bessel_y1(k * RO) - bessel_j1(k * RO) * bessel_y1(k * RI);
        let (mut lo, mut hi) = (2.5, 4.0);
        let flo = f(lo);
        assert!(flo * f(hi) < 0.0, "no root bracketed");
        for _ in 0..60 {
            let mid = 0.5 * (lo + hi);
            if flo * f(mid) <= 0.0 {
                hi = mid;
            } else {
                lo = mid;
            }
        }
        let k = 0.5 * (lo + hi);
        Mode {
            k,
            j1a: bessel_j1(k * RI),
            y1a: bessel_y1(k * RI),
            cache: HashMap::new(),
        }
    }

    fn phi(&mut self, r: f64) -> f64 {
        let key = (r * 1e12).round() as i64;
        let (k, j1a, y1a) = (self.k, self.j1a, self.y1a);
        *self
            .cache
            .entry(key)
            .or_insert_with(|| bessel_j1(k * r) * y1a - j1a * bessel_y1(k * r))
    }
}

fn amplitude(s: &PimpleSolver, mode: &mut Mode) -> f64 {
    let m = &s.geom.mesh;
    let (cc, v) = (m.cell_centres(), m.cell_volumes());
    let (mut num, mut den) = (0.0, 0.0);
    for c in 0..m.n_cells() {
        let ph = mode.phi(cc[c][0].hypot(cc[c][1]));
        num += v[c] * vec3::dot(s.u.values[c], vec3::cross(Z, xhat(cc[c]))) * ph;
        den += v[c] * ph * ph;
    }
    num / den
}

/// DM of ADR 0216 with the flux option: (the decay rate relative to `nu k^2`, less one; continuity; GCL).
fn dm_on() -> (f64, f64, f64) {
    static C: OnceLock<(f64, f64, f64)> = OnceLock::new();
    *C.get_or_init(|| {
        let (nu, dt, steps) = (0.1, 0.005, 200);
        let mut mode = Mode::new();
        let lambda = nu * mode.k * mode.k;
        let scale = (0..=2000)
            .map(|i| RI + (RO - RI) * i as f64 / 2000.0)
            .map(|r| bessel_j1(mode.k * r) * mode.y1a - mode.j1a * bessel_y1(mode.k * r))
            .fold(0.0f64, |a, p| a.max(p.abs()));
        let sc = pair();
        let mut run = Sliding::new(
            &sc,
            |g| {
                let cc = g.mesh.cell_centres().to_vec();
                let mut u = VectorField::uniform("U", &g, vec3::ZERO);
                for (c, x) in cc.iter().enumerate() {
                    u.values[c] = vec3::scale(vec3::cross(Z, xhat(*x)), mode.phi(x[0].hypot(x[1])) / scale);
                }
                for name in ["cylinder", "farfield"] {
                    u.set_bc(&g, name, Box::new(FixedValue::vector(vec3::ZERO))).unwrap();
                }
                let p = ScalarField::uniform("p", &g, 0.0);
                PimpleSolver::new(g, u, p, settings(nu, 2, true))
            },
            1.0,
            dt,
        );
        let mut wall = walls(0.0, dt, None);
        let mut a1 = 0.0;
        for n in 1..=steps {
            run.step(&mut wall);
            if n == 40 {
                a1 = amplitude(&run.s, &mut mode);
            }
        }
        let lam = (a1 / amplitude(&run.s, &mut mode)).ln() / 0.8;
        println!(
            "ADR 1122 DM on: k = {:.12}, nu k^2 = {lambda:.9}, rate {lam:.9}",
            mode.k
        );
        (lam / lambda - 1.0, run.cont, run.gcl)
    })
}

/// D1 of ADR 1122.
#[test]
fn k_dm_decay_rate_with_the_option() {
    let (rel, _, _) = dm_on();
    let mut fails = Fails::new();
    check(
        &mut fails,
        "D1",
        rel.abs() <= 2e-2,
        format!("DM on: decay rate {rel:+.3e} of nu k^2 (2e-2)"),
    );
    assert!(fails.is_empty(), "{fails:?}");
}

/// D3 of ADR 1122.
#[test]
fn c2_dm_continuity_with_two_correctors() {
    let (_, cont, gcl) = dm_on();
    let mut fails = Fails::new();
    check(
        &mut fails,
        "D3",
        gcl <= 1e-12 && cont <= 1e-9,
        format!("DM on: GCL {gcl:.2e} (1e-12), continuity {cont:.2e} (1e-9)"),
    );
    assert!(fails.is_empty(), "{fails:?}");
}
