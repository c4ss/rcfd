//! F-1322 (ADR 1394): with `[mesh.sliding] sector_as_annulus = true` a sliding sector is the full annulus with the convection schemes
//! that need a gradient too. O: ADR 1341's order case with the settings of a case (G1). D: 60 degrees on the second set-up of ADR
//! 1357 (G2, G3, N). R: the same with a pitch of 90 degrees (G4), where the limited schemes can hold: they limit each Cartesian
//! component by itself, so that at another pitch the full annulus is not periodic by the pitch (L). S: the exact swirl (E). Limits as
//! registered in ADR 1394 before this file existed; every number is printed before its assertion.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::bc::FixedValue;
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::motion_mesh::{step_explicit, Prescribed, SlidingJoin, SlidingPair};
use rcfd_fv::pimple::closure::{SlidingClosure, SlidingMove};
use rcfd_fv::pimple::{PimpleSettings, PimpleSolver};
use rcfd_fv::{FvGeometry, Profile, ScalarField, VectorField};
use rcfd_linalg::SolveControl;
use rcfd_mesh::gen::{annulus_sector, cylinder_ogrid, Grading};
use rcfd_mesh::sliding::SlidingInterface;
use rcfd_mesh::sliding_periodic::PeriodicSlidingInterface;
use rcfd_turb::model::SstModel;
use rcfd_turb::{KEpsilonVariant, MixingProfile, ModelContext, SLimiter, SaWallMode, TurbulenceModel, WallTreatment};
use std::f64::consts::TAU;
use std::sync::{Arc, Mutex};

const Z: Vec3 = [0.0, 0.0, 1.0];
const OMEGA: f64 = 2.0;
const LIMIT: f64 = 1e-8;

/// The schemes that are linear in the field, which turn with it.
const LINEAR: [&str; 2] = ["linear_upwind", "quick"];
/// The limited schemes.
const LIMITED: [&str; 9] = [
    "tvd_minmod",
    "tvd_van_leer",
    "tvd_van_albada",
    "tvd_superbee",
    "tvd_muscl",
    "tvd_koren",
    "high_resolution",
    "compressive",
    "bounded_central",
];

fn met(id: &str, ok: bool, what: String) -> bool {
    println!("{id}: {what} -> {}", if ok { "met" } else { "MISSED" });
    ok
}

/// NaN counts as infinite.
fn worst(m: &mut f64, x: f64) {
    *m = if x.is_nan() { f64::INFINITY } else { m.max(x) };
}

fn turned(x: Vec3, a: f64) -> Vec3 {
    let (s, c) = a.sin_cos();
    [c * x[0] - s * x[1], s * x[0] + c * x[1], x[2]]
}

/// The `n` images of every cell of the sector `a` on the annulus `b` (D0: one to one, `1e-9` in place).
fn images(a: &FvGeometry, b: &FvGeometry, n: usize) -> Vec<Vec<usize>> {
    let (ca, cb) = (a.mesh.cell_centres(), b.mesh.cell_centres());
    let mut taken = vec![false; cb.len()];
    let mut of = |x: &Vec3| -> Vec<usize> {
        let one = |i: usize| {
            let y = turned(*x, i as f64 * TAU / n as f64);
            let far = |d: usize| vec3::norm(vec3::sub(cb[d], y));
            let d = (0..cb.len()).min_by(|p, q| far(*p).total_cmp(&far(*q))).unwrap();
            assert!(far(d) <= 1e-9, "D0: the cells do not match");
            d
        };
        let to: Vec<usize> = (0..n).map(one).collect();
        for d in &to {
            assert!(!taken[*d], "D0: two cells on one");
            taken[*d] = true;
        }
        to
    };
    let map = ca.iter().map(&mut of).collect();
    assert!(taken.iter().all(|t| *t), "D0: cells of the annulus without a partner");
    map
}

/// The largest difference in velocity between the sector and its images.
fn apart(ua: &[Vec3], ub: &[Vec3], map: &[Vec<usize>]) -> f64 {
    let mut most = 0.0;
    for (c, to) in map.iter().enumerate() {
        for (i, d) in to.iter().enumerate() {
            let u = turned(ua[c], i as f64 * TAU / to.len() as f64);
            worst(&mut most, vec3::norm(vec3::sub(u, ub[*d])));
        }
    }
    most
}

/// The largest difference of a scalar over its largest value.
fn scalar_apart(a: &[f64], b: &[f64], map: &[Vec<usize>]) -> f64 {
    let (mut most, mut top) = (0.0, 0.0);
    for (c, to) in map.iter().enumerate() {
        for d in to {
            worst(&mut most, (a[c] - b[*d]).abs());
            worst(&mut top, b[*d].abs());
        }
    }
    most / top
}

/// The largest difference between the annulus and itself turned by one pitch, over the rotor wall's speed.
fn from_itself(s: &PimpleSolver, sectors: usize) -> f64 {
    let (cc, u) = (s.geom.mesh.cell_centres(), &s.u.values);
    let a = TAU / sectors as f64;
    let mut most = 0.0;
    for (c, x) in cc.iter().enumerate() {
        let y = turned(*x, a);
        let far = |d: usize| vec3::norm(vec3::sub(cc[d], y));
        let d = (0..cc.len()).min_by(|p, q| far(*p).total_cmp(&far(*q))).unwrap();
        assert!(far(d) <= 1e-9, "L: the cells do not match");
        worst(&mut most, vec3::norm(vec3::sub(turned(u[c], a), u[d])));
    }
    most / OMEGA
}

// ---------------------------------------------------------------- the case files

/// A case of a pair: the rotor's and the stator's cells around the whole annulus and across, the sectors in a turn, `nu`.
#[derive(Clone, Copy)]
struct Set {
    around: [usize; 2],
    across: [usize; 2],
    sectors: usize,
    nu: f64,
    /// Times the start's stream function; the start has this many waves around.
    waves: usize,
}

/// ADR 1341's order case.
const ORDER: Set = Set {
    around: [144, 120],
    across: [8, 8],
    sectors: 3,
    nu: 0.01,
    waves: 3,
};
/// D: the second mesh and Reynolds number.
const SECOND: Set = Set {
    around: [180, 132],
    across: [12, 10],
    sectors: 6,
    nu: 0.001,
    waves: 6,
};
/// R: the same with a quarter turn as the pitch.
const QUARTER: Set = Set {
    sectors: 4,
    waves: 4,
    ..SECOND
};
/// S: the order case's cells with no waves: the exact swirl.
const SWIRL: Set = Set { waves: 0, ..ORDER };
/// The node pattern of `SECOND` repeats every `TAU / 1980`; the rotor turns 6.382 of them in a step.
const DT: f64 = 6.382 * TAU / 1980.0 / OMEGA;

/// The schemes, the lines and the pair of a run.
#[derive(Clone, Copy)]
struct Has<'a> {
    /// `solver.convection`.
    scheme: &'a str,
    /// `turbulence.convection` of k-omega SST.
    sst: Option<&'a str>,
    /// More solver lines.
    more: &'a str,
    /// More lines of `[turbulence]`.
    turbulence: &'a str,
    dt: f64,
}

fn laminar(scheme: &str) -> Has<'_> {
    Has {
        scheme,
        sst: None,
        more: "",
        turbulence: "",
        dt: DT,
    }
}

fn with_sst<'a>(scheme: &'a str, turbulence: &'a str) -> Has<'a> {
    Has {
        sst: Some(turbulence),
        ..laminar(scheme)
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Pair {
    Annulus,
    /// The implicit partner, without the key.
    Sector,
    /// With the key.
    Key,
}

/// The start of ADR 1341: the flow between the turning wall and the wall at rest, and waves of the stream function
/// `c (r^2 - 1)^2 (4 - r^2)^2 sin m theta` with `m c = 0.09`.
fn start(waves: usize) -> String {
    let (a, c) = if waves == 0 {
        (0.0, 0.0)
    } else {
        (0.09, 0.09 / waves as f64)
    };
    let q = "((R^2 - 1) * (4 - R^2))";
    let ur = format!("({a:?} * {q}^2 / R * cos({waves} * T))");
    let ut = format!(
        "(2 * (4 / (3 * R) - R / 3) - {:?} * {q} * R * (5 - 2 * R^2) * sin({waves} * T))",
        4.0 * c
    );
    let sub = |e: String| {
        e.replace('R', "sqrt((x / 1 [m])^2 + (y / 1 [m])^2)")
            .replace('T', "atan2(y / 1 [m], x / 1 [m])")
    };
    format!(
        "velocity_expression_x = \"{}\"\nvelocity_expression_y = \"{}\"\n",
        sub(format!("1 [m/s] * ({ur} * cos(T) - {ut} * sin(T))")),
        sub(format!("1 [m/s] * ({ur} * sin(T) + {ut} * cos(T))"))
    )
}

fn text(set: &Set, pair: Pair, has: Has) -> String {
    let sector = pair != Pair::Annulus;
    let [nx, nx_right] = set.around.map(|n| if sector { n / set.sectors } else { n });
    let generator = if sector {
        format!(
            "generator = \"annulus_3d_sector_cylindrical_interface\"\nsector_angle = {:?}",
            360.0 / set.sectors as f64
        )
    } else {
        "generator = \"annulus_3d_cylindrical_interface\"".into()
    };
    let key = if pair == Pair::Key {
        "sector_as_annulus = true\n"
    } else {
        ""
    };
    let partner = if sector {
        "periodic_partner = \"implicit\"\n"
    } else {
        ""
    };
    let seam = if sector {
        "[turbulence.periodic_seam]\ndiffusivity = \"pair\"\n"
    } else {
        ""
    };
    let model = has.sst.map_or(String::new(), |c| {
        format!("[turbulence]\nmodel = \"k_omega_sst\"\nk_initial = 0.01\nomega_initial = 5.0\nwall_omega = \"automatic\"\nconvection = \"{c}\"\n{}{seam}", has.turbulence)
    });
    let [ny, ny_right] = set.across;
    format!(
        r#"[mesh]
{generator}
nx = {nx}
nx_right = {nx_right}
ny = {ny}
ny_right = {ny_right}
nz = 1
nz_right = 1
r_in = 1.0
r_interface = 1.5
r_out = 2.0
lz = 0.1
[mesh.sliding]
{key}angular_velocity = 2.0
[physics]
nu = {:?}
[initial]
{}{model}[boundaries.inner]
velocity = "fixed"
[boundaries.outer]
velocity = "fixed"
[boundaries.zmin]
velocity = "symmetry"
[boundaries.zmax]
velocity = "symmetry"
[solver]
{partner}{}time_scheme = "bdf2"
algorithm = "pimple"
n_outer = 3
convection = "{}"
non_orthogonal_correctors = 2
component_diagonal = "corrected"
momentum_rel_tol = 1e-13
pressure_rel_tol = 1e-13
pressure_abs_tol = 1e-16
momentum_max_iter = 5000
pressure_max_iter = 5000
dt = {:?}
end_time = 1000.0
"#,
        set.nu,
        start(set.waves),
        has.more,
        has.scheme,
        has.dt
    )
}

fn build(text: &str) -> Simulation {
    let case = Case::parse_toml(text).unwrap_or_else(|d| panic!("{d:#?}\n{text}"));
    let mut s = Simulation::new(&case).unwrap_or_else(|d| panic!("{d:#?}\n{text}"));
    if let Some(m) = s.turbulence_model_mut() {
        m.set_option("linear_tolerance", "1e-14").unwrap();
    }
    s
}

/// The largest differences of a sector run and the annulus's over the steps: the velocity over the rotor wall's speed; the
/// pressure less its mean, k and omega, each over its largest value.
#[derive(Default, Debug)]
struct Gap {
    u: f64,
    p: f64,
    turbulence: Vec<f64>,
}

/// Numbers for a printed line.
fn sci(v: &[f64]) -> String {
    let all: Vec<String> = v.iter().map(|x| format!("{x:.3e}")).collect();
    format!("[{}]", all.join(", "))
}

fn less_mean(s: &PimpleSolver) -> Vec<f64> {
    let v = s.geom.mesh.cell_volumes();
    let mean = s.p.values.iter().zip(v).map(|(p, v)| p * v).sum::<f64>() / v.iter().sum::<f64>();
    s.p.values.iter().map(|p| p - mean).collect()
}

fn gap(sector: &mut Simulation, annulus: &mut Simulation, n: usize, steps: usize) -> Gap {
    let mut out = Gap::default();
    let start = {
        let (a, b) = (sector.pimple_solver().unwrap(), annulus.pimple_solver().unwrap());
        apart(&a.u.values, &b.u.values, &images(&a.geom, &b.geom, n))
    };
    assert!(start <= 1e-12, "D0: the starts differ by {start:e}");
    for _ in 0..steps {
        for s in [&mut *sector, &mut *annulus] {
            s.step();
            assert!(s.failure().is_none(), "{:?}", s.failure());
        }
        let (a, b) = (sector.pimple_solver().unwrap(), annulus.pimple_solver().unwrap());
        let map = images(&a.geom, &b.geom, n);
        worst(&mut out.u, apart(&a.u.values, &b.u.values, &map) / OMEGA);
        worst(&mut out.p, scalar_apart(&less_mean(a), &less_mean(b), &map));
        let now: Vec<f64> = ["k", "omega"]
            .iter()
            .filter_map(|q| Some(scalar_apart(&sector.field(q).ok()?, &annulus.field(q).ok()?, &map)))
            .collect();
        out.turbulence.resize(now.len(), 0.0);
        out.turbulence.iter_mut().zip(now).for_each(|(m, x)| worst(m, x));
    }
    out
}

/// A sector of `set` against the annulus, by case files alone; the run of the annulus is the last value.
fn against(set: &Set, pair: Pair, has: Has, steps: usize) -> (Gap, Simulation) {
    let mut annulus = build(&text(set, Pair::Annulus, has));
    let g = gap(&mut build(&text(set, pair, has)), &mut annulus, set.sectors, steps);
    (g, annulus)
}

/// The largest of `G`, k and omega.
fn most(g: &Gap) -> f64 {
    g.turbulence.iter().fold(g.u, |a, b| a.max(*b))
}

/// One row: the sector with the key against the limit, without it above.
fn row(id: &str, set: &Set, has: Has, steps: usize) -> bool {
    let (with, annulus) = against(set, Pair::Key, has, steps);
    let (without, _) = against(set, Pair::Sector, has, steps);
    let name = format!("{} {}, k and omega {:?}", has.scheme, has.more.trim(), has.sst);
    let own = from_itself(annulus.pimple_solver().unwrap(), set.sectors);
    let a = met(
        id,
        most(&with) <= LIMIT && with.turbulence.len() == if has.sst.is_some() { 2 } else { 0 },
        format!(
            "{name}: G {:.3e}, k and omega {} (1e-8 each); pressure {:.3e}; the annulus from itself {own:.3e}",
            with.u,
            sci(&with.turbulence),
            with.p
        ),
    );
    let c = met(
        "C1",
        most(&without) > LIMIT,
        format!(
            "{name}, without the key: G {:.3e}, k and omega {} (above 1e-8)",
            without.u,
            sci(&without.turbulence)
        ),
    );
    a && c
}

#[test]
fn g2_the_second_mesh_with_the_linear_schemes() {
    let mut ok = true;
    for c in LINEAR {
        ok &= row("G2", &SECOND, laminar(c), 60);
    }
    ok &= row("G2", &SECOND, with_sst("quick", "quick"), 60);
    ok &= row("G2b", &SECOND, with_sst("linear_upwind", "tvd_van_leer"), 60);
    assert!(ok);
}

/// ADR 1394, amendment 2: omega of the full annulus itself runs away at step 23 with this scheme, which has no limiter; until then
/// the two agree to 3.2e-13. The corrected set-up is G2b, above.
#[test]
#[ignore = "KNOWN MISS (set-up defect): G 5.0e-1 against 1e-8, since omega of the annulus itself runs away at step 23"]
fn g2_linear_upwind_for_k_and_omega_known_miss() {
    let has = Has {
        turbulence: "stop_on_runaway = false\n",
        ..with_sst("linear_upwind", "linear_upwind")
    };
    assert!(row("G2", &SECOND, has, 60));
}

#[test]
fn g3_every_scheme_for_k_and_omega() {
    let mut ok = true;
    for c in LINEAR.iter().chain(&LIMITED) {
        ok &= row("G3", &SECOND, with_sst("linear_upwind", c), 20);
    }
    assert!(ok);
}

const BARTH_JESPERSEN: &str = "linear_upwind_limiter = \"barth_jespersen\"\n";

/// The set-ups of G4 and N: the limited schemes for the velocity.
fn limited() -> Vec<Has<'static>> {
    let mut all: Vec<Has> = LIMITED.iter().map(|c| laminar(c)).collect();
    all.push(Has {
        more: BARTH_JESPERSEN,
        ..laminar("linear_upwind")
    });
    all
}

#[test]
fn g4_a_quarter_turn_with_the_limited_schemes() {
    let mut ok = true;
    for has in limited() {
        ok &= row("G4", &QUARTER, has, 80);
    }
    ok &= row("G4", &QUARTER, with_sst("tvd_van_leer", "tvd_van_leer"), 80);
    assert!(ok);
}

#[test]
fn l_n_the_annulus_against_itself() {
    let mut ok = true;
    for set in [SECOND, QUARTER] {
        let linear = LINEAR.map(|c| (laminar(c), true));
        let quarter = set.sectors == 4;
        for (has, periodic) in linear.into_iter().chain(limited().into_iter().map(|h| (h, quarter))) {
            let (g, annulus) = against(&set, Pair::Key, has, 20);
            let own = from_itself(annulus.pimple_solver().unwrap(), set.sectors);
            ok &= met(
                "L",
                (own <= LIMIT) == periodic,
                format!(
                    "1/{} turn, {} {}: the annulus from itself {own:.3e} (1e-8: {periodic})",
                    set.sectors,
                    has.scheme,
                    has.more.trim()
                ),
            );
            if !periodic {
                println!(
                    "N: {} {}: G {:.3e} with the key, pressure {:.3e} (recorded)",
                    has.scheme,
                    has.more.trim(),
                    g.u,
                    g.p
                );
            }
        }
    }
    assert!(ok);
}

// ---------------------------------------------------------------- the exact swirl

/// The largest and the rms error of the velocity against the swirl, over the cells beside the coupled faces and over all.
fn swirl_error(s: &PimpleSolver, beside: &[bool]) -> [f64; 4] {
    let g = &s.geom.mesh;
    let (mut top, mut sum, mut vol) = ([0.0; 2], [0.0; 2], [0.0; 2]);
    for (c, x) in g.cell_centres().iter().enumerate() {
        let r = x[0].hypot(x[1]);
        let ut = OMEGA * (4.0 / (3.0 * r) - r / 3.0);
        let e = vec3::norm(vec3::sub(s.u.values[c], [-ut * x[1] / r, ut * x[0] / r, 0.0])) / OMEGA;
        for (i, _) in [beside[c], true].iter().enumerate().filter(|x| *x.1) {
            worst(&mut top[i], e);
            sum[i] += e * e * g.cell_volumes()[c];
            vol[i] += g.cell_volumes()[c];
        }
    }
    [top[0], (sum[0] / vol[0]).sqrt(), top[1], (sum[1] / vol[1]).sqrt()]
}

#[test]
#[ignore = "heavy record (ADR 1394, row E): the exact swirl on two meshes; the fast tests are the rows G"]
fn e_the_exact_swirl() {
    let mut ok = true;
    for (fine, scheme) in [(1, "linear_upwind"), (2, "linear_upwind"), (1, "quick"), (2, "quick")] {
        let set = Set {
            around: ORDER.around.map(|n| n * fine),
            across: ORDER.across.map(|n| n * fine),
            ..SWIRL
        };
        let steps = 240 * fine;
        let has = Has {
            dt: 1.0 / steps as f64,
            ..laminar(scheme)
        };
        let run = |t: &str, old: bool| {
            let mut s = build(t);
            if old {
                s.pimple_solver_mut().unwrap().settings.coupled_convection = false;
            }
            for _ in 0..steps {
                s.step();
                assert!(s.failure().is_none(), "{:?}", s.failure());
            }
            s
        };
        let annulus = run(&text(&set, Pair::Annulus, has), false);
        let new = run(&text(&set, Pair::Key, has), false);
        let old = run(&text(&set, Pair::Key, has), true);
        let (b, a) = (annulus.pimple_solver().unwrap(), new.pimple_solver().unwrap());
        let map = images(&a.geom, &b.geom, set.sectors);
        let (g, own) = (&a.geom, a.geom.mesh.owner());
        let mut beside = vec![false; g.n_cells()];
        (g.n_internal..g.mesh.n_faces())
            .filter(|f| g.coupled_face[f - g.n_internal])
            .for_each(|f| beside[own[f]] = true);
        let mut around = vec![false; b.geom.n_cells()];
        for (c, to) in map.iter().enumerate() {
            to.iter().for_each(|d| around[*d] = beside[c]);
        }
        println!(
            "E {scheme}, mesh {fine}: largest and rms beside the coupled faces, largest and rms of all: annulus {}, the key {}, the key of ADR 1357 {} (recorded)",
            sci(&swirl_error(b, &around)),
            sci(&swirl_error(a, &beside)),
            sci(&swirl_error(old.pimple_solver().unwrap(), &beside))
        );
        let gap = apart(&a.u.values, &b.u.values, &map) / OMEGA;
        ok &= met("E", gap <= LIMIT, format!("{scheme}, mesh {fine}: G {gap:.3e} (1e-8)"));
    }
    assert!(ok);
}

// ---------------------------------------------------------------- the order case of ADR 1341

const TIGHT: SolveControl = SolveControl {
    tol_abs: 1e-16,
    tol_rel: 1e-14,
    max_iter: 5000,
};
const Q: f64 = TAU / 720.0;
/// The rotor's first angle; the sector is re-imaged 39.75 `Q` later.
const PSI: f64 = 200.25 * Q;

/// The settings that the case of `pair` gives its solver.
fn settings(pair: Pair, scheme: &str) -> PimpleSettings {
    let has = Has {
        more: "alpha_u = 1.0\nalpha_p = 1.0\n",
        ..laminar(scheme)
    };
    let s = build(&text(&ORDER, pair, has));
    let mut st = s.pimple_solver().unwrap().settings.clone();
    st.momentum_solver = TIGHT;
    st.pressure_solver = TIGHT;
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

fn context(g: &Arc<FvGeometry>, walls: [&str; 2], convection: ConvScheme) -> ModelContext {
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
        convection,
        relax_turb: 0.7,
        relax_nut: 0.5,
        wall_damping: false,
        length_scale: 0.5,
        mixing_profile: MixingProfile::Linear,
        time_accurate: false,
    }
}

/// The start of ADR 1341.
fn waves(x: Vec3) -> Vec3 {
    let (r, t) = (x[0].hypot(x[1]), x[1].atan2(x[0]));
    let q = (r * r - 1.0) * (4.0 - r * r);
    let ur = 0.09 * q * q / r * (3.0 * t).cos();
    let ut = OMEGA * (4.0 / (3.0 * r) - r / 3.0) - 0.12 * q * r * (5.0 - 2.0 * r * r) * (3.0 * t).sin();
    [ur * t.cos() - ut * t.sin(), ur * t.sin() + ut * t.cos(), 0.0]
}

fn sliding_pair(sector: bool) -> (SlidingPair, [&'static str; 2]) {
    let pitch = TAU / 3.0;
    if sector {
        let a = annulus_sector(48, 8, 1.0, 1.5, pitch, Grading::Uniform, 0.1).unwrap();
        let b = annulus_sector(40, 8, 1.5, 2.0, pitch, Grading::Uniform, 0.1).unwrap();
        let iface = PeriodicSlidingInterface::sector(a, "outer", b, "inner", vec3::ZERO, Z, pitch, 1e-8).unwrap();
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

/// The end of the order case, 128 steps of `Q`, with the settings of the case of `pair`; k and omega take the same scheme.
fn order_run(pair: Pair, sst: bool, scheme: &str) -> PimpleSolver {
    let st = settings(pair, scheme);
    let implicit = st.rotational_periodic_implicit;
    assert_eq!(implicit, pair != Pair::Annulus);
    let (joined, walls) = sliding_pair(pair != Pair::Annulus);
    let mut join = SlidingJoin::new(joined, vec![walls[0].to_string()], false, 1.0, 0.01);
    join.set_bdf2(true).unwrap();
    let g = Arc::new(FvGeometry::new(Arc::new(join.mesh().clone())).unwrap());
    let mut u = VectorField::from_fn("U", &g, waves);
    let cf = g.mesh.face_centres();
    let turning = |f: usize| vec3::scale(vec3::cross(Z, cf[f]), OMEGA);
    let v = g.mesh.patch(walls[0]).unwrap().faces().map(turning).collect();
    u.set_bc(&g, walls[0], Box::new(FixedValue(Profile::PerFace(v))))
        .unwrap();
    u.set_bc(&g, walls[1], Box::new(FixedValue::vector(vec3::ZERO)))
        .unwrap();
    let s_convection = st.convection;
    let model = sst.then(|| {
        let mut m = SstModel::new(&context(&g, walls, s_convection)).unwrap();
        m.m.solver = TIGHT;
        for w in walls {
            m.m.k.set_bc(&g, w, Box::new(FixedValue::scalar(0.0))).unwrap();
        }
        m.set_option("periodic_diffusivity", "pair").unwrap();
        let partner = if implicit { "new_level" } else { "lagged" };
        m.set_option("periodic_partner", partner).unwrap();
        // what the key gives the model of a case
        let faces = if pair == Pair::Key { "internal" } else { "central" };
        m.set_option("periodic_scheme", faces).unwrap();
        Arc::new(Mutex::new(m))
    });
    let p = ScalarField::uniform("p", &g, 0.0);
    let mut s = PimpleSolver::new(g, u, p, st);
    let angle = Box::new(|t: f64| PSI + OMEGA * t);
    let mut src = Prescribed::new(vec3::ZERO, Z, angle, Box::new(|_| vec3::ZERO));
    let dt = Q / OMEGA;
    for _ in 0..128 {
        let Some(model) = &model else {
            step_explicit(&mut src, &mut join, &mut s, dt).unwrap();
            continue;
        };
        model.lock().unwrap().m.begin_step(dt, s.settings.time_scheme);
        let join = &mut join;
        s.with_sliding_closure(Box::new(Lent(model.clone())), |s| step_explicit(&mut src, join, s, dt))
            .unwrap();
    }
    s
}

#[test]
fn g1_the_order_case_with_the_linear_schemes() {
    let mut ok = true;
    for (c, sst) in LINEAR.iter().flat_map(|c| [(c, false), (c, true)]) {
        let [key, plain, annulus] = [Pair::Key, Pair::Sector, Pair::Annulus].map(|p| order_run(p, sst, c));
        let g = |a: &PimpleSolver| apart(&a.u.values, &annulus.u.values, &images(&a.geom, &annulus.geom, 3)) / OMEGA;
        let (with, without) = (g(&key), g(&plain));
        ok &= met("G1", with <= LIMIT, format!("{c}, SST {sst}: {with:.3e} (1e-8)"));
        ok &= met(
            "C1",
            without > LIMIT,
            format!("{c}, SST {sst}, without the key: {without:.3e} (above 1e-8)"),
        );
    }
    assert!(ok);
}
