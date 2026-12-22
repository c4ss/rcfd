//! F-1282 (ADR 1341): the order in time of BDF2 on a sliding sector of 120 degrees against the full annulus, laminar and with
//! k-omega SST, and where the run with the lagged periodic partner differs from the annulus. The runs are set-up O of
//! `sector_bdf2_partner_f1279.rs` (ADR 1332). Limits as registered in ADR 1341 before this file existed; the test prints its
//! numbers and `met` or `MISSED` before its assertion.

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

fn met(id: &str, ok: bool, what: String) -> bool {
    println!("{id}: {what} -> {}", if ok { "met" } else { "MISSED" });
    ok
}

fn geom_of(m: &Mesh) -> Arc<FvGeometry> {
    Arc::new(FvGeometry::new(Arc::new(m.clone())).unwrap())
}

fn settings(nu: f64, scheme: TimeScheme) -> PimpleSettings {
    let mut st = PimpleSettings::pimple(nu, 3);
    st.convection = ConvScheme::Central;
    st.non_orth_correctors = 2;
    st.momentum_solver = TIGHT;
    st.pressure_solver = TIGHT;
    st.alpha_u = 1.0;
    st.alpha_p = 1.0;
    st.time_scheme = scheme;
    st
}

// ---------------------------------------------------------------- G: the order case on the annulus and on the sector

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

/// What a run of G has: the pair, SST or laminar, the scheme and the implicit partner.
#[derive(Clone, Copy)]
struct How {
    sector: bool,
    sst: bool,
    scheme: TimeScheme,
    implicit: bool,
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
        let g = geom_of(join.mesh());
        let mut u = VectorField::from_fn("U", &g, start);
        let cf = g.mesh.face_centres();
        let turning = |f: usize| vec3::scale(vec3::cross(Z, cf[f]), OMEGA);
        let v = g.mesh.patch(walls[0]).unwrap().faces().map(turning).collect();
        u.set_bc(&g, walls[0], Box::new(FixedValue(Profile::PerFace(v))))
            .unwrap();
        u.set_bc(&g, walls[1], Box::new(FixedValue::vector(vec3::ZERO)))
            .unwrap();
        let mut st = settings(0.01, how.scheme);
        st.rotational_periodic_implicit = how.implicit;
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

    fn advance(&mut self, steps: usize, dt: f64) {
        let angle = Box::new(|t: f64| PSI + OMEGA * t);
        let mut src = Prescribed::new(vec3::ZERO, Z, angle, Box::new(|_| vec3::ZERO));
        for _ in 0..steps {
            let join = &mut self.join;
            let Some(model) = &self.model else {
                step_explicit(&mut src, join, &mut self.s, dt).unwrap();
                continue;
            };
            model.lock().unwrap().m.begin_step(dt, self.s.settings.time_scheme);
            self.s
                .with_sliding_closure(Box::new(Lent(model.clone())), |s| step_explicit(&mut src, join, s, dt))
                .unwrap();
        }
    }

    /// k and omega; empty for a laminar run.
    fn scalars(&self) -> Vec<Vec<f64>> {
        self.model.as_ref().map_or_else(Vec::new, |m| {
            let m = m.lock().unwrap();
            vec![m.m.k.values.clone(), m.m.omega.values.clone()]
        })
    }
}

fn turned(x: Vec3, a: f64) -> Vec3 {
    let (s, c) = a.sin_cos();
    [c * x[0] - s * x[1], s * x[0] + c * x[1], x[2]]
}

/// A quantity in every cell; k and omega have one component.
type Field = Vec<Vec3>;

fn norm(v: &[Vec3]) -> f64 {
    (v.iter().map(|x| vec3::dot(*x, *x)).sum::<f64>() / v.len() as f64).sqrt()
}

/// The differences of the runs with steps of 4 and 2 `Q` and of 2 and 1 `Q`, for the velocity and, with SST, k and omega.
struct Steps {
    end: Run,
    d: [Vec<Field>; 2],
}

impl Steps {
    fn new(how: How) -> Steps {
        let [a, b, c] = [4, 2, 1].map(|m| {
            let mut r = Run::new(how);
            r.advance(128 / m, m as f64 * Q / OMEGA);
            r
        });
        let fields = |r: &Run| {
            let mut all: Vec<Field> = vec![r.s.u.values.clone()];
            all.extend(r.scalars().iter().map(|q| q.iter().map(|x| [*x, 0.0, 0.0]).collect()));
            all
        };
        let less = |a: &Run, b: &Run| -> Vec<Field> {
            let pairs = fields(a).into_iter().zip(fields(b));
            pairs
                .map(|(a, b)| a.iter().zip(&b).map(|(a, b)| vec3::sub(*a, *b)).collect())
                .collect()
        };
        let d = [less(&a, &b), less(&b, &c)];
        Steps { end: c, d }
    }

    fn orders(&self) -> Vec<f64> {
        let pairs = self.d[0].iter().zip(&self.d[1]);
        pairs.map(|(a, b)| (norm(a) / norm(b)).log2()).collect()
    }
}

/// The three images of every cell of the sector `a` on the annulus `b` (N0).
fn images(a: &Run, b: &Run) -> Vec<[usize; 3]> {
    let (ca, cb) = (a.s.geom.mesh.cell_centres(), b.s.geom.mesh.cell_centres());
    let mut taken = vec![false; cb.len()];
    let mut of = |x: &Vec3| {
        [0, 1, 2].map(|i| {
            let y = turned(*x, i as f64 * PITCH);
            let far = |d: usize| vec3::norm(vec3::sub(cb[d], y));
            let d = (0..cb.len()).min_by(|p, q| far(*p).total_cmp(&far(*q))).unwrap();
            assert!(far(d) <= 1e-9 && !taken[d], "N0: the cells do not match");
            taken[d] = true;
            d
        })
    };
    let map = ca.iter().map(&mut of).collect();
    assert!(taken.iter().all(|t| *t), "N0: cells of the annulus without a partner");
    map
}

/// The internal faces between every cell and the nearest one that owns a face of a periodic patch.
fn layers(g: &FvGeometry) -> Vec<usize> {
    let (own, nei) = (g.mesh.owner(), g.mesh.neighbour());
    let mut layer = vec![usize::MAX; g.n_cells()];
    for (p, partner) in g.mesh.patches().iter().zip(&g.periodic_partner) {
        if partner.is_some() {
            p.faces().for_each(|f| layer[own[f]] = 0);
        }
    }
    for n in 0.. {
        let mut grown = false;
        for f in 0..g.n_internal {
            for (a, b) in [(own[f], nei[f]), (nei[f], own[f])] {
                if layer[a] == n && layer[b] > n + 1 {
                    layer[b] = n + 1;
                    grown = true;
                }
            }
        }
        if !grown {
            break;
        }
    }
    layer
}

/// N3: prints where the differences of the sector run `a` exceed those of the annulus `b`; the rms of the excess over that of
/// the annulus's difference, for each quantity of each pair of steps.
fn excess(name: &str, a: &Steps, b: &Steps, map: &[[usize; 3]]) -> Vec<f64> {
    let g = &a.end.s.geom;
    let layer = layers(g);
    let near = layer.iter().filter(|l| **l < 2).count() as f64 / layer.len() as f64;
    let mut out = Vec::new();
    for (pair, da, db) in [("4q - 2q", &a.d[0], &b.d[0]), ("2q - q", &a.d[1], &b.d[1])] {
        for (i, quantity) in ["velocity", "k", "omega"].iter().enumerate().take(da.len()) {
            // the mean square over the three images
            let e: Vec<f64> = map
                .iter()
                .enumerate()
                .map(|(c, to)| {
                    let one = |(n, d): (usize, &usize)| {
                        let x = if i == 0 {
                            turned(da[i][c], n as f64 * PITCH)
                        } else {
                            da[i][c]
                        };
                        let x = vec3::sub(x, db[i][*d]);
                        vec3::dot(x, x) / 3.0
                    };
                    to.iter().enumerate().map(one).sum()
                })
                .collect();
            let all: f64 = e.iter().sum();
            let close: f64 = e.iter().zip(&layer).filter(|x| *x.1 < 2).map(|x| x.0).sum();
            let top = (0..e.len()).max_by(|p, q| e[*p].total_cmp(&e[*q])).unwrap();
            let x = g.mesh.cell_centres()[top];
            let r = x[0].hypot(x[1]);
            let rms = (all / e.len() as f64).sqrt() / norm(&db[i]);
            println!(
                "N3 {name}, {quantity}, {pair}: excess {rms:.3e} of the annulus's difference; {:.0} % of its squares in layers 0 and 1 ({:.0} % of the cells); largest {:.2e} at r {r:.3} ({}), layer {}",
                100.0 * close / all,
                100.0 * near,
                e[top].sqrt(),
                if r < 1.5 { "rotor" } else { "stator" },
                layer[top]
            );
            out.push(rms);
        }
    }
    out
}

#[test]
fn n_the_order_on_the_sector_is_that_of_the_annulus() {
    let mut ok = true;
    for sst in [false, true] {
        let how = |sector, scheme, implicit| How {
            sector,
            sst,
            scheme,
            implicit,
        };
        let start = [true, false].map(|sector| Run::new(how(sector, BDF2, false)));
        for (c, to) in images(&start[0], &start[1]).iter().enumerate() {
            for (n, d) in to.iter().enumerate() {
                let u = turned(start[0].s.u.values[c], n as f64 * PITCH);
                assert!(
                    vec3::norm(vec3::sub(u, start[1].s.u.values[*d])) <= 1e-12,
                    "N0: the start"
                );
            }
        }
        let annulus = Steps::new(how(false, BDF2, false));
        let implicit = Steps::new(how(true, BDF2, true));
        let lagged = Steps::new(how(true, BDF2, false));
        let euler = Steps::new(how(true, EULER, true));
        let [p, q, l, e] = [&annulus, &implicit, &lagged, &euler].map(Steps::orders);
        println!("SST {sst}: orders annulus {p:.3?}, implicit {q:.3?}, lagged {l:.3?}, Euler {e:.3?}");
        ok &= met(
            "N1",
            p.iter().zip(&q).all(|(p, q)| (p - q).abs() <= 0.1),
            format!("SST {sst}: {q:.3?} against {p:.3?} (0.1 each)"),
        );
        ok &= met(
            "N2",
            (p[0] - e[0]).abs() > 0.1,
            format!("SST {sst}: Euler {:.3} against {:.3} (more than 0.1)", e[0], p[0]),
        );
        let map = images(&implicit.end, &annulus.end);
        let with = excess(&format!("SST {sst}, implicit"), &implicit, &annulus, &map);
        let without = excess(&format!("SST {sst}, lagged"), &lagged, &annulus, &map);
        let ratio: Vec<f64> = without.iter().zip(&with).map(|(a, b)| a / b).collect();
        ok &= met(
            "N4",
            ratio.iter().all(|r| *r > 1.0),
            format!("SST {sst}: lagged over implicit {ratio:.2?} (above 1 each)"),
        );
    }
    assert!(ok);
}
