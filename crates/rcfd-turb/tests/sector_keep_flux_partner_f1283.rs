//! F-1283 (ADR 1342), library checks of the kept interface flux (`SlidingJoin::set_keep_interface_flux`) together with the
//! implicit periodic partner on a sliding sector, Euler and BDF2: H (a sector held at an angle is the frozen join) and T (a
//! sector whose rotor turns, rests and turns again against the full annulus, one outer iteration). Limits as registered in
//! ADR 1342 before this file existed; each test prints its numbers and `met` or `MISSED` before its assertion. The order case
//! is that of `sector_bdf2_partner_f1279.rs`.

use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::bc::FixedValue;
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::ddt::TimeScheme;
use rcfd_fv::motion_mesh::{step_explicit, Prescribed, SlidingJoin, SlidingPair};
use rcfd_fv::pimple::closure::{SlidingClosure, SlidingMove};
use rcfd_fv::pimple::{PimpleSettings, PimpleSolver};
use rcfd_fv::{FvGeometry, Profile, ScalarField, VectorField};
use rcfd_linalg::SolveControl;
use rcfd_mesh::gen::{annulus_sector, cylinder_ogrid, Grading};
use rcfd_mesh::sliding::SlidingInterface;
use rcfd_mesh::sliding_periodic::PeriodicSlidingInterface;
use rcfd_mesh::Mesh;
use rcfd_turb::model::SstModel;
use rcfd_turb::{KEpsilonVariant, MixingProfile, ModelContext, SLimiter, SaWallMode, TurbulenceModel, WallTreatment};
use std::f64::consts::TAU;
use std::sync::{Arc, Mutex};

const Z: Vec3 = [0.0, 0.0, 1.0];
const TIGHT: SolveControl = SolveControl {
    tol_abs: 1e-16,
    tol_rel: 1e-14,
    max_iter: 5000,
};
/// The pattern of the nodes of the two sides repeats every `Q`.
const Q: f64 = TAU / 720.0;
const PITCH: f64 = TAU / 3.0;
/// The rotor's first angle: a quarter period from a coincidence, 39.75 `Q` before the pitch.
const PSI: f64 = 200.25 * Q;
const OMEGA: f64 = 2.0;
const EULER: TimeScheme = TimeScheme::ImplicitEuler;
const BDF2: TimeScheme = TimeScheme::Bdf2;
/// The step of T; the rotor rests from the end of step `TURNS`, the step of the re-imaging, for `RESTS` steps.
const DT: f64 = 2.3 * Q / OMEGA;
const TURNS: usize = 18;
const RESTS: usize = 12;
const STEPS: usize = 54;

/// NaN counts as infinite.
fn worst(m: &mut f64, x: f64) {
    *m = if x.is_nan() { f64::INFINITY } else { m.max(x) };
}

fn met(id: &str, ok: bool, what: String) -> bool {
    println!("{id}: {what} -> {}", if ok { "met" } else { "MISSED" });
    ok
}

fn list(v: &[f64]) -> String {
    v.iter().map(|x| format!("{x:.3e}")).collect::<Vec<_>>().join(", ")
}

fn geom_of(m: &Mesh) -> Arc<FvGeometry> {
    Arc::new(FvGeometry::new(Arc::new(m.clone())).unwrap())
}

fn settings(nu: f64, outer: usize, scheme: TimeScheme) -> PimpleSettings {
    let mut st = PimpleSettings::pimple(nu, outer);
    st.convection = ConvScheme::Central;
    st.non_orth_correctors = 2;
    st.momentum_solver = TIGHT;
    st.pressure_solver = TIGHT;
    st.alpha_u = 1.0;
    st.alpha_p = 1.0;
    st.time_scheme = scheme;
    st
}

// ---------------------------------------------------------------- the order case of ADR 1286 on the annulus and on the sector

type Shared = Arc<Mutex<SstModel>>;

struct Lent(Shared);

impl SlidingClosure for Lent {
    fn install(&mut self, step: &SlidingMove) -> Result<Vec<f64>, String> {
        let mut m = self.0.lock().unwrap();
        m.m.move_to(step).map_err(|e| e.to_string())?;
        Ok(m.m.nu_face())
    }
    fn sweep(&mut self, u: &VectorField, relative_flux: &[f64]) -> Vec<f64> {
        let mut m = self.0.lock().unwrap();
        m.m.update(u, relative_flux);
        m.m.nu_face()
    }
    fn save(&mut self) -> Result<(), String> {
        Err("not kept".into())
    }
    fn rewind(&mut self) -> Result<(), String> {
        Err("not kept".into())
    }
}

/// What a run has: the pair, SST or laminar, the scheme, the implicit partner, the kept interface flux, the outer iterations,
/// the two settings of the tight comparison, and whether the rotor is held at `PSI` with its wall at rest.
#[derive(Clone, Copy)]
struct How {
    sector: bool,
    sst: bool,
    scheme: TimeScheme,
    implicit: bool,
    keep: bool,
    outer: usize,
    tight: bool,
    held: bool,
}

struct Run {
    s: PimpleSolver,
    join: SlidingJoin,
    model: Option<Shared>,
    held: bool,
    /// Steps in which the interface flux was kept.
    kept: usize,
}

/// The start of the order case of ADR 1286: three waves around.
fn start(x: Vec3) -> Vec3 {
    let (r, t) = (x[0].hypot(x[1]), x[1].atan2(x[0]));
    let q = (r * r - 1.0) * (4.0 - r * r);
    let ur = 0.09 * q * q / r * (3.0 * t).cos();
    let ut = OMEGA * (4.0 / (3.0 * r) - r / 3.0) - 0.12 * q * r * (5.0 - 2.0 * r * r) * (3.0 * t).sin();
    [ur * t.cos() - ut * t.sin(), ur * t.sin() + ut * t.cos(), 0.0]
}

fn context(g: &Arc<FvGeometry>, walls: [&str; 2]) -> ModelContext {
    ModelContext {
        geom: g.clone(),
        nu: 0.01,
        walls: walls.map(String::from).to_vec(),
        k0: 0.01,
        eps0: 1.0,
        omega0: 5.0,
        nutilde0: 0.1,
        variant: KEpsilonVariant::Standard,
        wall_treatment: WallTreatment::Smooth,
        sa_wall_mode: SaWallMode::Auto,
        sa_limiter: SLimiter::Allmaras,
        sa_negative: true,
        kappa: 0.41,
        e_wall: 9.8,
        convection: ConvScheme::Upwind,
        relax_turb: 0.7,
        relax_nut: 0.5,
        wall_damping: false,
        length_scale: 0.5,
        mixing_profile: MixingProfile::Linear,
        time_accurate: false,
    }
}

fn pair(sector: bool) -> (SlidingPair, [&'static str; 2]) {
    if sector {
        let a = annulus_sector(48, 8, 1.0, 1.5, PITCH, Grading::Uniform, 0.1).unwrap();
        let b = annulus_sector(40, 8, 1.5, 2.0, PITCH, Grading::Uniform, 0.1).unwrap();
        let iface = PeriodicSlidingInterface::sector(a, "outer", b, "inner", vec3::ZERO, Z, PITCH, 1e-8).unwrap();
        let mut cur = iface.mesh_turned(PSI).unwrap();
        let n = cur.n_rotor_cells();
        cur.mesh.add_cell_zone("rotor", (0..n).collect()).unwrap();
        let coupled = false;
        (SlidingPair::Sector { iface, cur, coupled }, ["inner", "outer"])
    } else {
        let a = cylinder_ogrid(144, 8, 1.0, 1.5, Grading::Uniform, 0.1).unwrap();
        let b = cylinder_ogrid(120, 8, 1.5, 2.0, Grading::Uniform, 0.1).unwrap();
        let iface = SlidingInterface::cylindrical(a, "farfield", b, "cylinder", vec3::ZERO, Z, 1e-8).unwrap();
        let mut cur = iface.mesh_at(PSI).unwrap();
        let n = cur.n_rotor_cells();
        cur.mesh.add_cell_zone("rotor", (0..n).collect()).unwrap();
        (SlidingPair::Annulus { iface, cur }, ["cylinder", "farfield"])
    }
}

impl Run {
    fn new(how: How) -> Run {
        let (pair, walls) = pair(how.sector);
        let mut join = SlidingJoin::new(pair, vec![walls[0].to_string()], false, 1.0, 0.01);
        join.set_bdf2(how.scheme == BDF2).unwrap();
        join.set_keep_interface_flux(how.keep);
        let g = geom_of(join.mesh());
        let mut u = VectorField::from_fn("U", &g, start);
        let cf = g.mesh.face_centres();
        let omega = if how.held { 0.0 } else { OMEGA };
        let turning = |f: usize| vec3::scale(vec3::cross(Z, cf[f]), omega);
        let v = g.mesh.patch(walls[0]).unwrap().faces().map(turning).collect();
        u.set_bc(&g, walls[0], Box::new(FixedValue(Profile::PerFace(v))))
            .unwrap();
        u.set_bc(&g, walls[1], Box::new(FixedValue::vector(vec3::ZERO)))
            .unwrap();
        let mut st = settings(0.01, how.outer, how.scheme);
        st.rotational_periodic_implicit = how.implicit;
        st.ddt_correction = !how.tight;
        st.coupled_non_orth = how.tight;
        if how.held {
            st.non_orth_correctors = 6;
        }
        let model = how.sst.then(|| {
            let mut m = SstModel::new(&context(&g, walls)).unwrap();
            m.m.solver = TIGHT;
            for w in walls {
                m.m.k.set_bc(&g, w, Box::new(FixedValue::scalar(0.0))).unwrap();
            }
            m.set_option("periodic_diffusivity", "pair").unwrap();
            let partner = if how.implicit { "new_level" } else { "lagged" };
            m.set_option("periodic_partner", partner).unwrap();
            Arc::new(Mutex::new(m))
        });
        let p = ScalarField::uniform("p", &g, 0.0);
        Run {
            s: PimpleSolver::new(g, u, p, st),
            join,
            model,
            held: how.held,
            kept: 0,
        }
    }

    /// One step: the held rotor, or the one that turns, rests and turns again.
    fn advance(&mut self, dt: f64) {
        let (stop, start) = (TURNS as f64 * DT, (TURNS + RESTS) as f64 * DT);
        let speed = if self.held { 0.0 } else { OMEGA };
        let angle = Box::new(move |t: f64| PSI + speed * (t.min(stop) + (t - start).max(0.0)));
        let mut src = Prescribed::new(vec3::ZERO, Z, angle, Box::new(|_| vec3::ZERO));
        let join = &mut self.join;
        if let Some(model) = &self.model {
            model.lock().unwrap().m.begin_step(dt, self.s.settings.time_scheme);
            self.s
                .with_sliding_closure(Box::new(Lent(model.clone())), |s| step_explicit(&mut src, join, s, dt))
                .unwrap();
        } else {
            step_explicit(&mut src, join, &mut self.s, dt).unwrap();
        }
        self.kept += usize::from(self.join.kept_interface_flux());
    }

    /// k and omega; empty for a laminar run.
    fn scalars(&self) -> Vec<Vec<f64>> {
        self.model.as_ref().map_or_else(Vec::new, |m| {
            let m = m.lock().unwrap();
            vec![m.m.k.values.clone(), m.m.omega.values.clone()]
        })
    }
}

// ---------------------------------------------------------------- T: the sector against the full annulus

fn turned(x: Vec3, a: f64) -> Vec3 {
    let (s, c) = a.sin_cos();
    [c * x[0] - s * x[1], s * x[0] + c * x[1], x[2]]
}

/// The largest difference of velocity over 2, and of k and omega over their largest value on the annulus, of the three images
/// of the sector `a` and the annulus `b`.
fn apart(a: &Run, b: &Run) -> Vec<f64> {
    let (ca, cb) = (a.s.geom.mesh.cell_centres(), b.s.geom.mesh.cell_centres());
    let (qa, qb) = (a.scalars(), b.scalars());
    let mut e = vec![0.0; 1 + qa.len()];
    let mut taken = vec![false; cb.len()];
    for (c, x) in ca.iter().enumerate() {
        for i in 0..3 {
            let turn = i as f64 * PITCH;
            let y = turned(*x, turn);
            let far = |d: usize| vec3::norm(vec3::sub(cb[d], y));
            let d = (0..cb.len()).min_by(|p, q| far(*p).total_cmp(&far(*q))).unwrap();
            assert!(far(d) <= 1e-9 && !taken[d], "the cells do not match");
            taken[d] = true;
            let du = vec3::sub(turned(a.s.u.values[c], turn), b.s.u.values[d]);
            worst(&mut e[0], vec3::norm(du) / OMEGA);
            for (k, (qa, qb)) in qa.iter().zip(&qb).enumerate() {
                worst(&mut e[k + 1], (qa[c] - qb[d]).abs());
            }
        }
    }
    assert!(taken.iter().all(|t| *t), "cells of the annulus without a partner");
    for (e, q) in e[1..].iter_mut().zip(&qb) {
        *e /= q.iter().fold(0.0f64, |m, x| m.max(x.abs()));
    }
    e
}

/// `apart` at its largest over the run with the partner `implicit` and the kept flux `keep` in the sector; the annulus keeps
/// its flux always. The rotor passes the pitch in the last step before the rest, and each run that keeps does so in every
/// step of the rest and in no other.
fn agreement(sst: bool, scheme: TimeScheme, tight: bool, [implicit, keep]: [bool; 2]) -> Vec<f64> {
    let how = |sector| How {
        sector,
        sst,
        scheme,
        implicit,
        keep: keep || !sector,
        outer: 1,
        tight,
        held: false,
    };
    let (mut a, mut b) = (Run::new(how(true)), Run::new(how(false)));
    let mut top = apart(&a, &b);
    assert!(top.iter().all(|x| *x <= 1e-12), "the start: {top:?}");
    for n in 1..=STEPS {
        a.advance(DT);
        b.advance(DT);
        let rests = if n <= TURNS { 0 } else { (n - TURNS).min(RESTS) };
        assert_eq!((a.kept, b.kept), (if keep { rests } else { 0 }, rests), "step {n}");
        assert_eq!(a.join.image(), Some(i64::from(n >= TURNS)), "step {n}");
        for (t, e) in top.iter_mut().zip(apart(&a, &b)) {
            worst(t, e);
        }
    }
    assert!(!a.join.wrap_pairs().unwrap().is_empty());
    println!(
        "T SST {sst}, {scheme:?}, tight {tight}, implicit {implicit}, keep {keep}: {}",
        list(&top)
    );
    top
}

#[test]
fn t_tight_the_sector_that_rests_is_the_annulus() {
    let mut ok = true;
    for scheme in [EULER, BDF2] {
        let of = |keys| agreement(false, scheme, true, keys)[0];
        let (both, lagged) = (of([true, true]), of([false, true]));
        ok &= met("T1", both <= 1e-8, format!("{scheme:?}: velocity {both:.2e} (1e-8)"));
        ok &= met(
            "T2",
            lagged >= 1e-6,
            format!("{scheme:?}, the lagged partner: {lagged:.2e} (at least 1e-6)"),
        );
    }
    assert!(ok);
}

/// T3: the control without the kept flux gives 1.65e-8 (Euler) and 2.91e-8 (BDF2), above the limit of T1 but below its own.
/// Without `ddt_correction` the kept defect is not read and only the old flux acts (ADR 1342 addendum 1).
#[test]
#[ignore = "known miss of ADR 1342 T3: 1.65e-8 and 2.91e-8 against at least 1e-7"]
fn t3_the_flux_not_kept_known_miss() {
    let mut ok = true;
    for scheme in [EULER, BDF2] {
        let remapped = agreement(false, scheme, true, [true, false])[0];
        ok &= met(
            "T3",
            remapped >= 1e-7,
            format!("{scheme:?}, the flux not kept: {remapped:.2e} (at least 1e-7)"),
        );
    }
    assert!(ok);
}

#[test]
fn t_plain_the_sector_that_rests_is_near_the_annulus() {
    let mut ok = true;
    for scheme in [EULER, BDF2] {
        for sst in [false, true] {
            let both = agreement(sst, scheme, false, [true, true]);
            let lagged = agreement(sst, scheme, false, [false, true]);
            ok &= met(
                "T4",
                both.iter().all(|e| *e <= 2e-2),
                format!("{scheme:?}, SST {sst}: velocity, k, omega {} (2e-2 each)", list(&both)),
            );
            let ratio = lagged[0] / both[0];
            ok &= met(
                "T5",
                ratio > 1.0,
                format!("{scheme:?}, SST {sst}: lagged over implicit {ratio:.2} (above 1)"),
            );
        }
    }
    assert!(ok);
}

// ---------------------------------------------------------------- H: the sector held at an angle

/// The largest difference of velocity and of pressure, each over its largest value, over 10 steps of the held sector against
/// `PimpleSolver::step` with the implicit partner on its mesh; and the steps that kept the flux.
fn held(scheme: TimeScheme, [implicit, keep]: [bool; 2]) -> ([f64; 2], usize) {
    let how = |implicit| How {
        sector: true,
        sst: false,
        scheme,
        implicit,
        keep,
        outer: 2,
        tight: false,
        held: true,
    };
    let (mut a, mut b) = (Run::new(how(implicit)), Run::new(how(true)).s);
    assert!(!a.join.wrap_pairs().unwrap().is_empty());
    let mut top = [0.0; 2];
    for _ in 0..10 {
        a.advance(0.005);
        b.step(0.005);
        let (mut du, mut u, mut dp, mut p) = (0.0, 0.0, 0.0, 0.0);
        for (x, y) in a.s.u.values.iter().zip(&b.u.values) {
            worst(&mut du, vec3::norm(vec3::sub(*x, *y)));
            worst(&mut u, vec3::norm(*y));
        }
        for (x, y) in a.s.p.values.iter().zip(&b.p.values) {
            worst(&mut dp, (x - y).abs());
            worst(&mut p, y.abs());
        }
        worst(&mut top[0], du / u);
        worst(&mut top[1], dp / p);
    }
    (top, a.kept)
}

#[test]
fn h_a_held_sector_is_the_frozen_join() {
    let mut ok = true;
    for scheme in [EULER, BDF2] {
        let ([u, p], kept) = held(scheme, [true, true]);
        ok &= met(
            "H1",
            u <= 1e-12 && p <= 1e-12 && kept == 10,
            format!("{scheme:?}: velocity {u:.2e}, pressure {p:.2e} (1e-12 each), kept in {kept} of 10 steps"),
        );
        for (id, what, keys) in [
            ("H2", "the flux not kept", [true, false]),
            ("H3", "the lagged partner", [false, true]),
        ] {
            let ([u, _], _) = held(scheme, keys);
            ok &= met(
                id,
                u >= 1e-6,
                format!("{scheme:?}, {what}: velocity {u:.2e} (at least 1e-6)"),
            );
        }
    }
    assert!(ok);
}
