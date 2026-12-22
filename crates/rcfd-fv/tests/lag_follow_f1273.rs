//! F-1273 (ADR 1316), library checks: a uniform flow whose viscosity grows after the first step, with one pressure corrector, on a
//! mesh at rest, a turning mesh, a sliding pair and an overset pair. The repeated pressure-lag estimate warns before the velocity
//! error has grown a thousandfold (G), stays silent below 1 (B), finds a mode that has moved (M), changes no bit (I) and keeps its
//! budget (K); the refusals of the overset solver (E). Limits as registered in ADR 1316 before the registered run; each test
//! prints its numbers and `met` or `MISSED` before its assertion.

use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::ale::move_mesh;
use rcfd_fv::bc::FixedValue;
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::motion_mesh::{step_explicit, Prescribed, SlidingJoin, SlidingPair};
use rcfd_fv::overset::{MassMode, OversetCoupling, OversetSolver};
use rcfd_fv::pimple::lag_follow::LagFollow;
use rcfd_fv::pimple::{LagAction, LagCheck, LagWarning, PimpleSettings, PimpleSolver};
use rcfd_fv::{FvGeometry, ScalarField, VectorField};
use rcfd_linalg::SolveControl;
use rcfd_mesh::gen::{box_2d, cylinder_ogrid, Grading};
use rcfd_mesh::motion::{moved_mesh, Pose};
use rcfd_mesh::overset::{compose, CellKind, Overset, OversetSpec};
use rcfd_mesh::sliding::SlidingInterface;
use std::f64::consts::TAU;
use std::sync::Arc;
use std::time::Instant;

const Z: Vec3 = [0.0, 0.0, 1.0];
const U0: Vec3 = [1.0, 0.5, 0.0];
const TIGHT: SolveControl = SolveControl {
    tol_abs: 1e-16,
    tol_rel: 1e-13,
    max_iter: 5000,
};
const DT: f64 = 0.01;
const Q: f64 = TAU / 720.0;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Kind {
    Rest,
    Turning,
    Sliding,
    Chimera,
}
use Kind::*;
const KINDS: [Kind; 4] = [Rest, Turning, Sliding, Chimera];

enum Solver {
    Plain(Box<PimpleSolver>),
    Sliding(Box<PimpleSolver>, Box<SlidingJoin>),
    Overset(Box<OversetSolver>),
}

struct Run {
    kind: Kind,
    s: Solver,
}

fn settings(on: bool) -> PimpleSettings {
    let mut st = PimpleSettings::piso(0.0);
    st.convection = ConvScheme::Central;
    st.momentum_solver = TIGHT;
    st.pressure_solver = TIGHT;
    st.n_correctors = 1;
    st.moving_mesh_lag = true;
    if on {
        st.pressure_lag_check = Some(LagCheck::new(0, LagAction::Warn));
        st.lag_follow = Some(LagFollow::default());
    }
    st
}

/// The uniform flow on `g`, held on `patches`, with a pseudo-random start pressure of 1e-9.
fn fields(g: &Arc<FvGeometry>, patches: &[&str]) -> (VectorField, ScalarField) {
    let mut u = VectorField::uniform("U", g, U0);
    for p in patches {
        u.set_bc(g, p, Box::new(FixedValue::vector(U0))).unwrap();
    }
    let mut p = ScalarField::uniform("p", g, 0.0);
    for (c, v) in p.values.iter_mut().enumerate() {
        *v = 1e-9 * ((c as f64 * 12.9898).sin() * 43758.5453).fract();
    }
    (u, p)
}

fn pose(t: f64) -> Pose {
    Pose {
        origin: [0.0; 3],
        axis: Z,
        angle: t,
        translation: [0.25 * t, 0.0, 0.0],
    }
}

impl Run {
    fn new(kind: Kind, on: bool) -> Run {
        let both = ["cylinder", "farfield"];
        let s = match kind {
            Rest | Turning => {
                let g = cylinder_ogrid(72, 8, 1.0, 2.0, Grading::Uniform, 0.1).unwrap();
                let g = Arc::new(FvGeometry::new(Arc::new(g)).unwrap());
                let (u, p) = fields(&g, &both);
                Solver::Plain(Box::new(PimpleSolver::new(g, u, p, settings(on))))
            }
            Sliding => {
                let a = cylinder_ogrid(144, 4, 1.0, 1.5, Grading::Uniform, 0.1).unwrap();
                let b = cylinder_ogrid(120, 4, 1.5, 2.0, Grading::Uniform, 0.1).unwrap();
                let iface = SlidingInterface::cylindrical(a, "farfield", b, "cylinder", vec3::ZERO, Z, 1e-8).unwrap();
                let cur = iface.mesh_at(0.25 * Q).unwrap();
                let g = Arc::new(FvGeometry::new(Arc::new(cur.mesh.clone())).unwrap());
                let join = SlidingJoin::new(SlidingPair::Annulus { iface, cur }, vec![], false, 1.0, 0.0);
                let (u, p) = fields(&g, &both);
                Solver::Sliding(Box::new(PimpleSolver::new(g, u, p, settings(on))), Box::new(join))
            }
            Chimera => {
                let bg = box_2d(24, 24, 3.0, 3.0, false, false).unwrap();
                let bg = moved_mesh(
                    &bg,
                    bg.points().iter().map(|x| [x[0] - 1.5, x[1] - 1.5, x[2]]).collect(),
                )
                .unwrap();
                let comp = cylinder_ogrid(36, 8, 0.25, 1.0, Grading::Uniform, 0.125).unwrap();
                let spec = OversetSpec {
                    outer_patches: vec!["c_farfield".into()],
                    hole: Arc::new(|x: Vec3| x[0].hypot(x[1]) < 0.5),
                };
                let ov = Overset::new(compose(&bg, &comp, "c_").unwrap(), spec).unwrap();
                let p0 = pose(0.0);
                let mesh = moved_mesh(&ov.composite.mesh, ov.composite.points_at(&p0)).unwrap();
                let g = Arc::new(FvGeometry::new(Arc::new(mesh)).unwrap());
                let (u, p) = fields(&g, &["xmin", "xmax", "ymin", "ymax", "c_cylinder"]);
                let cp = Some(OversetCoupling { overset: ov, pose: p0 });
                Solver::Overset(Box::new(
                    OversetSolver::new(g, u, p, settings(on), MassMode::Conservative, cp).unwrap(),
                ))
            }
        };
        Run { kind, s }
    }

    fn step(&mut self, nu: f64) {
        match &mut self.s {
            Solver::Plain(s) => {
                s.settings.nu = nu;
                if self.kind == Rest {
                    s.step(DT);
                } else {
                    let (sin, cos) = DT.sin_cos();
                    let turn = |x: &Vec3| [x[0] * cos - x[1] * sin, x[0] * sin + x[1] * cos, x[2]];
                    let m = move_mesh(&s.geom, s.geom.mesh.points().iter().map(turn).collect(), DT).unwrap();
                    s.step_ale(DT, m.geom, m.mesh_flux).unwrap();
                }
            }
            Solver::Sliding(s, join) => {
                s.settings.nu = nu;
                let angle = Box::new(|t| 0.25 * Q + t);
                let mut src = Prescribed::new(vec3::ZERO, Z, angle, Box::new(|_| vec3::ZERO));
                step_explicit(&mut src, &mut **join, s, DT).unwrap();
            }
            Solver::Overset(s) => {
                s.settings.nu = nu;
                let to = pose(s.time + DT);
                s.step(DT, to, &[]).unwrap();
            }
        }
    }

    fn u(&self) -> &[Vec3] {
        match &self.s {
            Solver::Plain(s) | Solver::Sliding(s, _) => &s.u.values,
            Solver::Overset(s) => &s.u.values,
        }
    }

    /// The largest velocity error over the solved cells.
    fn err(&self) -> f64 {
        let solved = |c: usize| match &self.s {
            Solver::Overset(s) => s.conn.kind[c] == CellKind::Calculated,
            _ => true,
        };
        let e = self.u().iter().enumerate().filter(|(c, _)| solved(*c));
        largest(e.map(|(_, v)| vec3::norm(vec3::sub(*v, U0))))
    }

    fn records(&self) -> (&[LagWarning], &[LagWarning]) {
        match &self.s {
            Solver::Plain(s) | Solver::Sliding(s, _) => (&s.lag_estimates, &s.lag_warnings),
            Solver::Overset(s) => (&s.lag_estimates, &s.lag_warnings),
        }
    }

    fn bits(&self) -> Vec<u64> {
        let (p, phi) = match &self.s {
            Solver::Plain(s) | Solver::Sliding(s, _) => (&s.p.values, &s.phi),
            Solver::Overset(s) => (&s.p.values, &s.phi),
        };
        let u = self.u().iter().flatten();
        u.chain(p).chain(phi).map(|x| x.to_bits()).collect()
    }
}

fn largest(v: impl Iterator<Item = f64>) -> f64 {
    v.fold(0.0, |a: f64, b| if b.is_nan() { f64::INFINITY } else { a.max(b) })
}

fn met(id: &str, ok: bool, what: String) -> bool {
    println!("{id}: {what} {}", if ok { "met" } else { "MISSED" });
    ok
}

fn list(e: &[LagWarning]) -> String {
    e.iter().map(|w| format!(" {}:{:.2}", w.step, w.rho)).collect()
}

/// The viscosity of step `i` (from 0): 0.02, growing by a tenth per step up to `cap`.
fn grown(i: usize, cap: f64) -> f64 {
    (0.02 * 1.1f64.powi(i as i32)).min(cap)
}

/// The viscosity below which the estimate of the set-up stays under 1.
fn below(kind: Kind) -> f64 {
    match kind {
        Rest | Turning => 0.2,
        Sliding => 0.08,
        Chimera => 0.1,
    }
}

#[test]
fn g_growing_viscosity_is_warned_of_in_time() {
    let mut ok = true;
    for kind in KINDS {
        let mut r = Run::new(kind, true);
        let (mut low, mut at_warning, mut end) = (f64::INFINITY, None, 0.0);
        for i in 0..80 {
            r.step(grown(i, f64::INFINITY));
            end = r.err();
            low = low.min(end);
            if at_warning.is_none() && !r.records().1.is_empty() {
                at_warning = Some(end / low);
            }
            if end > 1.0 {
                break;
            }
        }
        let (est, warn) = r.records();
        let factor = at_warning.unwrap_or(f64::INFINITY);
        ok &= met(
            "G",
            factor <= 1e3 && warn.len() == 1 && warn[0].step > 1 && est[0].rho < 1.0,
            format!(
                "{kind:?}: warned at step {:?}, the error grown by {factor:.1e} (limit 1e3); estimates{}",
                warn.first().map(|w| w.step),
                list(est)
            ),
        );
        ok &= met(
            "G0",
            end > 1.0,
            format!("{kind:?}: the run diverges, error {end:.1e} (limit > 1), least {low:.1e}"),
        );
    }
    assert!(ok);
}

#[test]
fn b_no_warning_below_one() {
    let mut ok = true;
    for kind in KINDS {
        let mut r = Run::new(kind, true);
        let mut e = Vec::new();
        for i in 0..120 {
            r.step(grown(i, below(kind)));
            e.push(r.err());
        }
        let (est, warn) = r.records();
        ok &= met(
            "B",
            warn.is_empty() && est.len() >= 2 && e[119] <= e[0],
            format!(
                "{kind:?}: {} warnings (limit 0), errors {:.1e} to {:.1e}; estimates{}",
                warn.len(),
                e[0],
                e[119],
                list(est)
            ),
        );
    }
    assert!(ok);
}

#[test]
fn i_fields_are_bit_identical_with_warn_and_off() {
    let mut ok = true;
    for kind in KINDS {
        let (mut a, mut b) = (Run::new(kind, true), Run::new(kind, false));
        for i in 0..60 {
            a.step(grown(i, f64::INFINITY));
            b.step(grown(i, f64::INFINITY));
            if a.err() > 1.0 {
                break;
            }
        }
        let n = a.records().0.len();
        ok &= met(
            "I",
            a.bits() == b.bits() && n >= 2 && b.records().0.is_empty(),
            format!("{kind:?}: bits equal after {n} estimates"),
        );
    }
    assert!(ok);
}

/// The estimate of step `step` of the growing run with 200 tight iterations.
fn converged(kind: Kind, step: usize) -> f64 {
    let mut r = Run::new(kind, true);
    let c = LagCheck {
        every: 0,
        start: step,
        iterations: 200,
        action: LagAction::Warn,
    };
    let st = match &mut r.s {
        Solver::Plain(s) | Solver::Sliding(s, _) => &mut s.settings,
        Solver::Overset(s) => &mut s.settings,
    };
    (st.pressure_lag_check, st.lag_follow) = (Some(c), None);
    (0..step).for_each(|i| r.step(grown(i, f64::INFINITY)));
    r.records().0[0].rho
}

#[test]
fn v_the_repeated_estimate_is_the_converged_one() {
    let mut ok = true;
    for kind in KINDS {
        let mut r = Run::new(kind, true);
        let mut i = 0;
        while r.records().1.is_empty() && i < 80 {
            r.step(grown(i, f64::INFINITY));
            i += 1;
        }
        let rho = r.records().1.first().map_or(f64::NAN, |w| w.rho);
        let full = converged(kind, i);
        let off = rho / full - 1.0;
        ok &= met(
            "V",
            off.abs() <= 0.1,
            format!("{kind:?}: step {i}, {rho:.3} against {full:.3} converged (limit 10 percent)"),
        );
    }
    assert!(ok);
}

/// A face viscosity on the mesh at rest: `base`, and `top` within 0.5 of the angle `at`.
fn spot(s: &PimpleSolver, base: f64, top: f64, at: f64) -> Vec<f64> {
    let near = |x: &Vec3| (x[0] * at.cos() + x[1] * at.sin()) / x[0].hypot(x[1]) > 0.5f64.cos();
    let cf = s.geom.mesh.face_centres();
    cf.iter().map(|x| if near(x) { top } else { base }).collect()
}

/// The run at the constant viscosity `nu`: the converged estimate of its first step, and the growth of the error per step while
/// it goes from 1e-7 to 1e-3.
fn growth(kind: Kind, nu: f64) -> (f64, f64) {
    let mut r = Run::new(kind, true);
    if let Solver::Plain(s) | Solver::Sliding(s, _) = &mut r.s {
        s.settings.pressure_lag_check.as_mut().unwrap().iterations = 200;
    }
    if let Solver::Overset(s) = &mut r.s {
        s.settings.pressure_lag_check.as_mut().unwrap().iterations = 200;
    }
    let mut e = Vec::new();
    while e.len() < 300 && e.last().map_or(true, |&x| x < 1e-3) {
        r.step(nu);
        e.push(r.err());
    }
    let from = e.iter().rposition(|&x| x < 1e-7).unwrap_or(0);
    let rate = (e[e.len() - 1] / e[from]).powf(1.0 / (e.len() - 1 - from).max(1) as f64);
    (r.records().0[0].rho, rate)
}

#[test]
fn r_the_overset_estimate_is_the_growth_of_the_error() {
    let mut ok = true;
    for nu in [0.25, 0.3, 0.4, 0.6] {
        let (rho, rate) = growth(Chimera, nu);
        ok &= met(
            "R",
            (rho / rate - 1.0).abs() <= 0.1,
            format!("viscosity {nu}: estimate {rho:.3}, growth per step {rate:.3} (limit 10 percent)"),
        );
    }
    assert!(ok);
}

#[test]
fn m_a_mode_that_moves_is_found() {
    let mut r = Run::new(Rest, true);
    let (mut low, mut at_warning) = (f64::INFINITY, f64::INFINITY);
    for i in 0..120 {
        let Solver::Plain(s) = &mut r.s else { unreachable!() };
        // a spot at angle 0 grows to 0.2 and stays, then one on the other side grows past the limit
        let near = grown(i, 0.2);
        let far = if i < 40 { 0.02 } else { grown(i - 40, f64::INFINITY) };
        let (a, b) = (spot(s, 0.02, near, 0.0), spot(s, 0.0, far, 3.0));
        s.nu_face = Some(a.iter().zip(&b).map(|(x, y)| x.max(*y)).collect());
        r.step(0.0);
        low = low.min(r.err());
        if !r.records().1.is_empty() {
            at_warning = r.err() / low;
            break;
        }
    }
    let (est, warn) = r.records();
    let x = warn.first().map_or(0.0, |w| match &r.s {
        Solver::Plain(s) => s.geom.mesh.cell_centres()[w.cell][0],
        _ => 0.0,
    });
    assert!(met(
        "M",
        at_warning <= 1e3 && x < 0.0,
        format!("the error grown by {at_warning:.1e} (limit 1e3) at the warning, its cell at x = {x:.2} (limit < 0); estimates{}", list(est))
    ));
}

/// 1000 steps with a spot that moves on in every step, so that a repeated estimate is asked for whenever one is allowed.
fn budget_run(on: bool) -> (Run, f64) {
    let mut r = Run::new(Rest, on);
    let t = Instant::now();
    for i in 0..1000 {
        let Solver::Plain(s) = &mut r.s else { unreachable!() };
        s.nu_face = Some(spot(s, 0.02, 0.2 + 1e-4 * i as f64, 2.4 * i as f64));
        r.step(0.0);
    }
    (r, t.elapsed().as_secs_f64())
}

#[test]
fn k_the_budget_of_the_estimates() {
    let (r, _) = budget_run(true);
    let (est, warn) = r.records();
    let applications = 20 + 6 * (est.len() - 1);
    assert!(met(
        "K",
        warn.is_empty() && (6..=7).contains(&est.len()) && applications <= 56,
        format!("{} estimates in 1000 steps (limit 6 to 7), {applications} map applications (limit 56), {} warnings (0); estimates{}", est.len(), warn.len(), list(est))
    ));
}

#[test]
#[ignore = "a timing: a quiet machine only (ADR 1316, row T)"]
fn t_cost_of_the_estimates() {
    let mut d: Vec<f64> = (0..3)
        .map(|_| {
            let (on, off) = (budget_run(true).1, budget_run(false).1);
            println!("T: with {on:.2} s, without {off:.2} s");
            on / off - 1.0
        })
        .collect();
    d.sort_by(f64::total_cmp);
    assert!(met(
        "T",
        d[1] <= 0.05,
        format!("the estimates cost {:.1} percent (limit 5), median of 3", 100.0 * d[1])
    ));
}

#[test]
fn e_the_overset_solver_names_the_check() {
    let mut ok = true;
    let mut refused = |what: &str, change: &dyn Fn(&mut OversetSolver)| {
        let Solver::Overset(mut s) = Run::new(Chimera, true).s else {
            unreachable!()
        };
        s.settings.nu = 0.02;
        change(&mut s);
        let e = s.step(DT, pose(DT), &[]).err().unwrap_or_default();
        ok &= met("E", e.contains("pressure_lag_check"), format!("{what}: {e:?}"));
    };
    refused("two correctors", &|s| s.settings.n_correctors = 2);
    refused("corrections", &|s| s.set_geometry_corrections(true));
    refused("fixed fringe pressure", &|s| s.set_fixed_fringe_pressure(Some(0.0)));
    assert!(ok);
}
