//! F-1289 (ADR 1356), check W: the carried interface defect (`SlidingJoin::set_carry_interface_defect`) together with the implicit
//! periodic partner on a sliding sector against the full ring, Euler and BDF2: the rotor turns through a re-imaging, rests and
//! turns again, one outer iteration, the interface flux kept in every run. Limits as registered in ADR 1356 before this file
//! existed; each test prints its numbers and `met` or `MISSED` before its assertion. The set-up is that of
//! `sector_keep_flux_partner_f1283.rs`.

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

fn settings(scheme: TimeScheme) -> PimpleSettings {
    let mut st = PimpleSettings::pimple(0.01, 1);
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

/// What a run has: the pair, SST or laminar, the scheme, the implicit partner, the carried defect, and the two settings of the
/// tight comparison.
#[derive(Clone, Copy)]
struct How {
    sector: bool,
    sst: bool,
    scheme: TimeScheme,
    implicit: bool,
    carry: bool,
    tight: bool,
}

struct Run {
    s: PimpleSolver,
    join: SlidingJoin,
    model: Option<Shared>,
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
        join.set_keep_interface_flux(true);
        join.set_carry_interface_defect(how.carry);
        let g = geom_of(join.mesh());
        let mut u = VectorField::from_fn("U", &g, start);
        let cf = g.mesh.face_centres();
        let turning = |f: usize| vec3::scale(vec3::cross(Z, cf[f]), OMEGA);
        let v = g.mesh.patch(walls[0]).unwrap().faces().map(turning).collect();
        u.set_bc(&g, walls[0], Box::new(FixedValue(Profile::PerFace(v))))
            .unwrap();
        u.set_bc(&g, walls[1], Box::new(FixedValue::vector(vec3::ZERO)))
            .unwrap();
        let mut st = settings(how.scheme);
        st.rotational_periodic_implicit = how.implicit;
        st.ddt_correction = !how.tight;
        st.coupled_non_orth = how.tight;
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
        }
    }

    /// One step of the rotor that turns, rests and turns again.
    fn advance(&mut self) {
        let (stop, start) = (TURNS as f64 * DT, (TURNS + RESTS) as f64 * DT);
        let angle = Box::new(move |t: f64| PSI + OMEGA * (t.min(stop) + (t - start).max(0.0)));
        let mut src = Prescribed::new(vec3::ZERO, Z, angle, Box::new(|_| vec3::ZERO));
        let join = &mut self.join;
        if let Some(model) = &self.model {
            model.lock().unwrap().m.begin_step(DT, self.s.settings.time_scheme);
            self.s
                .with_sliding_closure(Box::new(Lent(model.clone())), |s| step_explicit(&mut src, join, s, DT))
                .unwrap();
        } else {
            step_explicit(&mut src, join, &mut self.s, DT).unwrap();
        }
    }

    /// k and omega; empty for a laminar run.
    fn scalars(&self) -> Vec<Vec<f64>> {
        self.model.as_ref().map_or_else(Vec::new, |m| {
            let m = m.lock().unwrap();
            vec![m.m.k.values.clone(), m.m.omega.values.clone()]
        })
    }

    /// The bits of the velocity, the pressure and the flux.
    fn bits(&self) -> Vec<u64> {
        let u = self.s.u.values.iter().flatten();
        u.chain(&self.s.p.values)
            .chain(&self.s.phi)
            .map(|x| x.to_bits())
            .collect()
    }
}

// ---------------------------------------------------------------- W: the sector against the full annulus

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

/// The runs `sectors` against `ring` over the whole run, each `apart` at its largest over the steps.
fn against(sectors: &mut [Run], ring: &mut Run) -> Vec<Vec<f64>> {
    let mut top: Vec<Vec<f64>> = sectors.iter().map(|a| apart(a, ring)).collect();
    assert!(top.iter().flatten().all(|x| *x <= 1e-12), "the start: {top:?}");
    for n in 1..=STEPS {
        ring.advance();
        for (a, top) in sectors.iter_mut().zip(&mut top) {
            a.advance();
            assert_eq!(a.join.image(), Some(i64::from(n >= TURNS)), "step {n}");
            top.iter_mut().zip(apart(a, ring)).for_each(|(t, e)| worst(t, e));
        }
    }
    top
}

/// Without `ddt_correction` no defect is read: the sector with both is the ring to rounding, and carrying changes no bit.
#[test]
fn w1_without_the_correction_the_sector_is_the_ring() {
    let mut ok = true;
    for scheme in [EULER, BDF2] {
        let run = |sector, carry| {
            Run::new(How {
                sector,
                sst: false,
                scheme,
                implicit: true,
                carry,
                tight: true,
            })
        };
        let mut sectors = [run(true, true), run(true, false)];
        let mut ring = run(false, true);
        let e = against(&mut sectors, &mut ring)[0][0];
        let mut plain = run(false, false);
        (0..STEPS).for_each(|_| plain.advance());
        let same = [sectors[0].bits() == sectors[1].bits(), ring.bits() == plain.bits()];
        ok &= met(
            "W1",
            e <= 1e-8 && same == [true; 2],
            format!("{scheme:?}: velocity {e:.2e} (1e-8); equal bits without carrying, sector and ring: {same:?}"),
        );
    }
    assert!(ok);
}

/// With the settings of a case file: the sector with both keys, without carrying, and with the lagged partner, each against the
/// ring that carries.
#[test]
fn w2_w3_w4_the_sector_that_carries_is_near_the_ring() {
    let mut ok = true;
    for scheme in [EULER, BDF2] {
        for sst in [false, true] {
            let run = |sector, implicit, carry| {
                Run::new(How {
                    sector,
                    sst,
                    scheme,
                    implicit,
                    carry,
                    tight: false,
                })
            };
            let mut sectors = [run(true, true, true), run(true, true, false), run(true, false, true)];
            let e = against(&mut sectors, &mut run(false, true, true));
            let what = format!("{scheme:?}, SST {sst}");
            ok &= met(
                "W2",
                e[0].iter().all(|x| *x <= 2e-2),
                format!("{what}: velocity, k, omega {} (2e-2 each)", list(&e[0])),
            );
            let (dropped, lagged) = (e[0][0] / e[1][0], e[2][0] / e[0][0]);
            ok &= met(
                "W3",
                dropped < 1.0,
                format!("{what}: with carrying over without it {dropped:.3} (below 1)"),
            );
            ok &= met(
                "W4",
                lagged > 1.0,
                format!("{what}: the lagged partner over the implicit one {lagged:.2} (above 1)"),
            );
        }
    }
    assert!(ok);
}
