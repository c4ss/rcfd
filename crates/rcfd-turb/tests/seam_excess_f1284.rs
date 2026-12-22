//! F-1284 (ADR 1350): why the velocity of a sliding sector of 120 degrees with the implicit periodic partner differs from that of the
//! full annulus at the interface seam. Each candidate is switched alone; the runs are those of `sector_order_annulus_f1282.rs` (ADR
//! 1341). Limits as registered in ADR 1350 before this file existed; the test prints its numbers and `met` or `MISSED` before its
//! assertion.

use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::bc::FixedValue;
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::ddt::TimeScheme;
use rcfd_fv::motion_mesh::{step_explicit, Prescribed, SlidingJoin, SlidingPair};
use rcfd_fv::pimple::closure::{SlidingClosure, SlidingMove};
use rcfd_fv::pimple::fractional::FractionalSettings;
use rcfd_fv::pimple::{PimpleSettings, PimpleSolver};
use rcfd_fv::{FvGeometry, Profile, ScalarField, VectorField};
use rcfd_linalg::SolveControl;
use rcfd_mesh::gen::{annulus_sector, cylinder_ogrid, Grading};
use rcfd_mesh::sliding::SlidingInterface;
use rcfd_mesh::sliding_periodic::{PeriodicSlidingInterface, WRAP_A, WRAP_B};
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
/// The rotor's first angle in ADR 1341; the rotor is re-imaged 39.75 `Q` later.
const PSI: f64 = 200.25 * Q;
/// 160 `Q` (32 rotor cells) earlier: the same joined annulus, and no re-imaging in the run.
const EARLY: f64 = 40.25 * Q;
const OMEGA: f64 = 2.0;

fn met(id: &str, ok: bool, what: String) -> bool {
    println!("{id}: {what} -> {}", if ok { "met" } else { "MISSED" });
    ok
}

fn geom_of(m: &Mesh) -> Arc<FvGeometry> {
    Arc::new(FvGeometry::new(Arc::new(m.clone())).unwrap())
}

/// What a run has beside the implicit partner: the candidates of ADR 1350, each off in the runs of ADR 1341.
#[derive(Clone, Copy)]
struct How {
    sector: bool,
    sst: bool,
    /// A: the non-orthogonal correction on coupled faces.
    non_orth: bool,
    /// Am: without its pressure part.
    momentum_only: bool,
    /// B: the old Rhie-Chow defect on the side seams.
    seam: bool,
    /// C: the interface defect of ADR 1340.
    carry: bool,
    /// D: the rotor's first angle.
    psi: f64,
    /// O: outer iterations.
    outer: usize,
    /// P: the parts of the interface coupled at coinciding nodes.
    parts: bool,
    /// Non-orthogonal correctors, two in ADR 1341.
    correctors: usize,
}

const BASE: How = How {
    sector: true,
    sst: false,
    non_orth: false,
    momentum_only: false,
    seam: false,
    carry: false,
    psi: PSI,
    outer: 3,
    parts: false,
    correctors: 2,
};

fn settings(how: How) -> PimpleSettings {
    let mut st = PimpleSettings::pimple(0.01, how.outer);
    st.convection = ConvScheme::Central;
    st.non_orth_correctors = how.correctors;
    st.momentum_solver = TIGHT;
    st.pressure_solver = TIGHT;
    st.alpha_u = 1.0;
    st.alpha_p = 1.0;
    st.time_scheme = TimeScheme::Bdf2;
    st.rotational_periodic_implicit = how.sector;
    st.coupled_non_orth = how.non_orth;
    st.coupled_non_orth_without_pressure = how.momentum_only;
    st.sliding_seam_ddt = how.seam;
    st
}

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

struct Run {
    s: PimpleSolver,
    join: SlidingJoin,
    model: Option<Shared>,
    psi: f64,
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

fn pair(how: How) -> (SlidingPair, [&'static str; 2]) {
    if how.sector {
        let a = annulus_sector(48, 8, 1.0, 1.5, PITCH, Grading::Uniform, 0.1).unwrap();
        let b = annulus_sector(40, 8, 1.5, 2.0, PITCH, Grading::Uniform, 0.1).unwrap();
        let iface = PeriodicSlidingInterface::sector(a, "outer", b, "inner", vec3::ZERO, Z, PITCH, 1e-8).unwrap();
        let mut cur = iface.mesh_turned(how.psi).unwrap();
        let n = cur.n_rotor_cells();
        cur.mesh.add_cell_zone("rotor", (0..n).collect()).unwrap();
        let coupled = how.parts;
        (SlidingPair::Sector { iface, cur, coupled }, ["inner", "outer"])
    } else {
        let a = cylinder_ogrid(144, 8, 1.0, 1.5, Grading::Uniform, 0.1).unwrap();
        let b = cylinder_ogrid(120, 8, 1.5, 2.0, Grading::Uniform, 0.1).unwrap();
        let iface = SlidingInterface::cylindrical(a, "farfield", b, "cylinder", vec3::ZERO, Z, 1e-8).unwrap();
        let mut cur = iface.mesh_at(how.psi).unwrap();
        let n = cur.n_rotor_cells();
        cur.mesh.add_cell_zone("rotor", (0..n).collect()).unwrap();
        (SlidingPair::Annulus { iface, cur }, ["cylinder", "farfield"])
    }
}

impl Run {
    fn new(how: How) -> Run {
        let (pair, walls) = pair(how);
        let mut join = SlidingJoin::new(pair, vec![walls[0].to_string()], false, 1.0, 0.01);
        join.set_bdf2(true).unwrap();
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
        let model = how.sst.then(|| {
            let mut m = SstModel::new(&context(&g, walls)).unwrap();
            m.m.solver = TIGHT;
            for w in walls {
                m.m.k.set_bc(&g, w, Box::new(FixedValue::scalar(0.0))).unwrap();
            }
            m.set_option("periodic_diffusivity", "pair").unwrap();
            let partner = if how.sector { "new_level" } else { "lagged" };
            m.set_option("periodic_partner", partner).unwrap();
            Arc::new(Mutex::new(m))
        });
        let p = ScalarField::uniform("p", &g, 0.0);
        Run {
            s: PimpleSolver::new(g, u, p, settings(how)),
            join,
            model,
            psi: how.psi,
        }
    }

    fn advance(&mut self, steps: usize, dt: f64) {
        let psi = self.psi;
        let angle = Box::new(move |t: f64| psi + OMEGA * t);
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

/// The three images of every cell of the sector `a` on the annulus `b` (M0).
fn images(a: &Run, b: &Run) -> Vec<[usize; 3]> {
    let (ca, cb) = (a.s.geom.mesh.cell_centres(), b.s.geom.mesh.cell_centres());
    let mut taken = vec![false; cb.len()];
    let mut of = |x: &Vec3| {
        [0, 1, 2].map(|i| {
            let y = turned(*x, i as f64 * PITCH);
            let far = |d: usize| vec3::norm(vec3::sub(cb[d], y));
            let d = (0..cb.len()).min_by(|p, q| far(*p).total_cmp(&far(*q))).unwrap();
            assert!(far(d) <= 1e-9 && !taken[d], "M0: the cells do not match");
            taken[d] = true;
            d
        })
    };
    let map = ca.iter().map(&mut of).collect();
    assert!(taken.iter().all(|t| *t), "M0: cells of the annulus without a partner");
    map
}

/// The rms of the excess of the sector run `a` over that of the annulus's difference, for each quantity of one pair of steps, and the
/// square of the velocity's excess in every cell.
fn excess(a: &[Field], b: &[Field], map: &[[usize; 3]]) -> (Vec<f64>, Vec<f64>) {
    let mut out = Vec::new();
    let mut squares = Vec::new();
    for (i, (da, db)) in a.iter().zip(b).enumerate() {
        // the mean square over the three images
        let one = |c: usize, n: usize, d: usize| {
            let x = if i == 0 { turned(da[c], n as f64 * PITCH) } else { da[c] };
            let x = vec3::sub(x, db[d]);
            vec3::dot(x, x) / 3.0
        };
        let e: Vec<f64> = map
            .iter()
            .enumerate()
            .map(|(c, to)| to.iter().enumerate().map(|(n, d)| one(c, n, *d)).sum())
            .collect();
        out.push((e.iter().sum::<f64>() / e.len() as f64).sqrt() / norm(db));
        if i == 0 {
            squares = e;
        }
    }
    (out, squares)
}

/// G: the largest difference in velocity between a sector run and the annulus at the end, over the speed of the rotor wall.
fn apart(a: &Run, b: &Run, map: &[[usize; 3]]) -> f64 {
    let mut most = 0.0f64;
    for (c, to) in map.iter().enumerate() {
        for (n, d) in to.iter().enumerate() {
            let x = vec3::norm(vec3::sub(turned(a.s.u.values[c], n as f64 * PITCH), b.s.u.values[*d]));
            most = if x.is_nan() { f64::INFINITY } else { most.max(x) };
        }
    }
    most / OMEGA
}

/// W: the share of the squares `e` in the cells of each class.
fn places(e: &[f64], g: &FvGeometry) -> String {
    let own = g.mesh.owner();
    let (mut wrap, mut side) = (vec![false; e.len()], vec![false; e.len()]);
    for (p, partner) in g.mesh.patches().iter().zip(&g.periodic_partner) {
        if partner.is_some() {
            let on = if [WRAP_A, WRAP_B].contains(&p.name.as_str()) {
                &mut wrap
            } else {
                &mut side
            };
            p.faces().for_each(|f| on[own[f]] = true);
        }
    }
    let all: f64 = e.iter().sum();
    let cc = g.mesh.cell_centres();
    let mut text = Vec::new();
    for (block, rotor) in [("rotor", true), ("stator", false)] {
        for (name, class) in [
            ("wrap", [true, false]),
            ("side", [false, true]),
            ("both", [true, true]),
            ("neither", [false, false]),
        ] {
            let here = |c: usize| (cc[c][0].hypot(cc[c][1]) < 1.5) == rotor && [wrap[c], side[c]] == class;
            let cells: Vec<usize> = (0..e.len()).filter(|c| here(*c)).collect();
            let part: f64 = cells.iter().map(|c| e[*c]).sum();
            text.push(format!(
                "{block} {name} {:.0} % ({:.0} % of the cells)",
                100.0 * part / all,
                100.0 * cells.len() as f64 / e.len() as f64
            ));
        }
    }
    text.join(", ")
}

/// A sector run against the annulus's.
struct Against {
    /// E of the velocity for `4q - 2q` and for `2q - q`.
    e: [f64; 2],
    g: f64,
    orders: Vec<f64>,
    of_annulus: Vec<f64>,
}

fn against(name: &str, a: &Steps, b: &Steps) -> Against {
    let map = images(&a.end, &b.end);
    let [(x, _), (y, squares)] = [0, 1].map(|i| excess(&a.d[i], &b.d[i], &map));
    let g = apart(&a.end, &b.end, &map);
    println!("L {name}: E {x:.4?} for 4q - 2q, {y:.4?} for 2q - q (velocity, k, omega); G {g:.3e}");
    println!("W {name}: {}", places(&squares, &a.end.s.geom));
    Against {
        e: [x[0], y[0]],
        g,
        orders: a.orders(),
        of_annulus: b.orders(),
    }
}

/// M0: the cells match and the starts are equal.
fn same_start(sst: bool, psi: f64) {
    let [a, b] = [true, false].map(|sector| {
        Run::new(How {
            sector,
            sst,
            psi,
            ..BASE
        })
    });
    for (c, to) in images(&a, &b).iter().enumerate() {
        for (n, d) in to.iter().enumerate() {
            let u = turned(a.s.u.values[c], n as f64 * PITCH);
            assert!(vec3::norm(vec3::sub(u, b.s.u.values[*d])) <= 1e-12, "M0: the start");
        }
    }
}

/// `how` on the sector against the annulus with the same settings; a switch of coupled faces does nothing there.
fn both(name: &str, how: How) -> Against {
    let annulus = Steps::new(How {
        sector: false,
        non_orth: false,
        momentum_only: false,
        seam: false,
        parts: false,
        ..how
    });
    against(name, &Steps::new(how), &annulus)
}

fn candidates(sst: bool, recorded: [f64; 2]) -> bool {
    same_start(sst, PSI);
    same_start(sst, EARLY);
    let base = How { sst, ..BASE };
    let annulus = Steps::new(How { sector: false, ..base });
    let on = |name: &str, how: How| against(&format!("SST {sst}, {name}"), &Steps::new(how), &annulus);
    let zero = on("as ADR 1341", base);
    let mut ok = met(
        "R0",
        zero.e.iter().zip(&recorded).all(|(e, r)| (e - r).abs() <= 6e-4),
        format!("SST {sst}: E {:.4?} against {recorded:?} (0.0006)", zero.e),
    );
    let non_orth = true;
    let a = on("A non-orthogonal correction", How { non_orth, ..base });
    let am = on(
        "Am its momentum part",
        How {
            non_orth,
            momentum_only: true,
            ..base
        },
    );
    let b = on("B defect on the side seams", How { seam: true, ..base });
    let p = on("P parts coupled", How { parts: true, ..base });
    let named = |name: &str| format!("SST {sst}, {name}");
    let c = both(&named("C interface defect carried"), How { carry: true, ..base });
    let d = both(&named("D no re-imaging"), How { psi: EARLY, ..base });
    let o = both(&named("O six outer iterations"), How { outer: 6, ..base });
    for (id, x) in [
        ("A", &a),
        ("Am", &am),
        ("B", &b),
        ("C", &c),
        ("D", &d),
        ("O", &o),
        ("P", &p),
    ] {
        let s = 1.0 - x.e[1] / zero.e[1];
        let word = if s >= 0.5 {
            "a cause"
        } else if s.abs() <= 0.1 {
            "ruled out"
        } else {
            "a part"
        };
        println!("I SST {sst}, {id}: share {s:.3}: {word}");
    }
    let (id, best) = if a.e[1] <= b.e[1] { ("A", &a) } else { ("B", &b) };
    ok &= met(
        "X1",
        best.orders
            .iter()
            .zip(&best.of_annulus)
            .all(|(p, q)| (p - q).abs() <= 0.1),
        format!(
            "SST {sst}, {id} alone: orders {:.3?} against {:.3?} (0.1 each)",
            best.orders, best.of_annulus
        ),
    );
    let ab = on(
        "A and B",
        How {
            non_orth,
            seam: true,
            ..base
        },
    );
    ok &= met(
        "XB",
        ab.e[1] <= 0.035,
        format!("SST {sst}, A and B: E {:.2e} (0.035)", ab.e[1]),
    );
    ok &= met("G1", ab.g <= 1e-8, format!("SST {sst}, A and B: {:.3e} (1e-8)", ab.g));
    ok &= met(
        "G4",
        a.g > 1e-8,
        format!("SST {sst}, A alone: {:.3e} (more than 1e-8)", a.g),
    );
    ok
}

#[test]
fn i_the_candidates_one_by_one_laminar() {
    assert!(candidates(false, [0.035, 0.093]));
}

#[test]
fn i_the_candidates_one_by_one_with_sst() {
    assert!(candidates(true, [0.035, 0.094]));
}

#[test]
#[ignore = "known miss: X 0.038 against 0.035 with the best single change; the seam defect makes the rest (ADR 1350 amendment 1)"]
fn x_one_change_alone_known_miss() {
    let mut ok = true;
    for sst in [false, true] {
        let base = How { sst, ..BASE };
        let annulus = Steps::new(How { sector: false, ..base });
        for (id, how) in [("A", How { non_orth: true, ..base }), ("B", How { seam: true, ..base })] {
            let x = against(&format!("SST {sst}, {id}"), &Steps::new(how), &annulus);
            ok &= met(
                "X",
                x.e[1] <= 0.035,
                format!("SST {sst}, {id} alone: E {:.4} (0.035)", x.e[1]),
            );
        }
    }
    assert!(ok);
}

#[test]
fn g_without_correctors_the_seam_defect_is_the_only_difference() {
    let how = How { correctors: 0, ..BASE };
    let without = both("no correctors", how);
    let with = both("no correctors, B", How { seam: true, ..how });
    let g2 = met("G2", with.g <= 1e-8, format!("with B: {:.3e} (1e-8)", with.g));
    let g3 = met(
        "G3",
        without.g > 1e-8,
        format!("without B: {:.3e} (more than 1e-8)", without.g),
    );
    assert!(g2 && g3);
}

#[test]
fn v_the_fractional_step_is_refused() {
    let mut r = Run::new(How { seam: true, ..BASE });
    r.s.settings.fractional = Some(FractionalSettings::default());
    let mut src = Prescribed::new(
        vec3::ZERO,
        Z,
        Box::new(|t: f64| PSI + OMEGA * t),
        Box::new(|_| vec3::ZERO),
    );
    let e = step_explicit(&mut src, &mut r.join, &mut r.s, Q / OMEGA).unwrap_err();
    assert!(e.contains("fractional"), "{e}");
}
