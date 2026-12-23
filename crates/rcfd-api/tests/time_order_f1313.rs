//! F-1313 (ADR 1382), stage 1: why the reference of ADR 1356 is first order in time with BDF2. TG: the Taylor-Green vortex
//! (S1, S2, S3). B: the reference's block at rest (S3, S4, D1, U), from its own start and from a developed flow, and turning
//! as a whole (BT). C: the cost and L: the stability of `solver.rhie_chow.step_consistent`. Arms, measure, limits and the
//! rule of the reading as registered in ADR 1382 before this file existed. The case text is assembled, so `rules_w19c` E2
//! does not evaluate it.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_core::vec3::Vec3;
use rcfd_fv::ale::move_mesh;
use rcfd_fv::bc::FixedValue;
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::ddt::TimeScheme;
use rcfd_fv::field::{ScalarField, VectorField};
use rcfd_fv::geometry::FvGeometry;
use rcfd_fv::pimple::{PimpleSettings, PimpleSolver, PimpleState};
use rcfd_mesh::gen::box_2d;
use std::f64::consts::{PI, TAU};
use std::sync::Arc;
use std::time::Instant;

fn met(id: &str, ok: bool, what: String) -> bool {
    println!("{id}: {what} -> {}", if ok { "met" } else { "MISSED" });
    ok
}

/// What one arm changes. `outer` 0: outer iterations until the pressure settles (at most 50).
#[derive(Clone, Copy, Debug)]
struct Arm {
    scheme: TimeScheme,
    outer: usize,
    correctors: usize,
    rc: bool,
    /// `solver.component_diagonal = "corrected"` (amendment 2).
    split: bool,
}

const fn bdf2(outer: usize, rc: bool) -> Arm {
    Arm {
        scheme: TimeScheme::Bdf2,
        outer,
        correctors: 2,
        rc,
        split: false,
    }
}

const EULER: Arm = Arm {
    scheme: TimeScheme::ImplicitEuler,
    outer: 0,
    correctors: 2,
    rc: true,
    split: false,
};
/// The case defaults with BDF2: `piso`, one outer iteration.
const USER: Arm = bdf2(1, false);
const BASE: Arm = bdf2(2, false);
const CONV: Arm = bdf2(0, false);
const CAP: usize = 50;

fn apply(s: &mut PimpleSettings, a: Arm) {
    s.time_scheme = a.scheme;
    s.n_correctors = a.correctors;
    s.rhie_chow_step_consistent = a.rc;
    s.component_diagonal = a.split;
    (s.alpha_u, s.alpha_p) = (1.0, 1.0);
    (s.n_outer, s.outer_pressure_tolerance) = if a.outer == 0 {
        (CAP, Some(1e-8))
    } else {
        (a.outer, None)
    };
}

/// The outer iterations of a run: whether every step met the tolerance, the mean and the largest number.
fn outer_word(s: &PimpleSolver) -> (bool, String) {
    let r = &s.outer_record;
    if r.is_empty() {
        return (true, String::new());
    }
    let mean = r.iter().map(|x| x.used).sum::<usize>() as f64 / r.len() as f64;
    let ok = r.iter().all(|x| x.met);
    let most = r.iter().map(|x| x.used).max().unwrap();
    (
        ok,
        format!(
            " [outer mean {mean:.1}, most {most}{}]",
            if ok { "" } else { ", NOT CONVERGED" }
        ),
    )
}

/// The orders from the differences of neighbouring steps, coarse first: `log2(d1/d2)`, `log2(d2/d3)`.
fn orders(d: &[f64]) -> [f64; 2] {
    [(d[0] / d[1]).log2(), (d[1] / d[2]).log2()]
}

// ---- TG ---------------------------------------------------------------------------------------------------------------

const TG_NU: f64 = 0.1;
const TG_DTS: [f64; 4] = [0.1, 0.05, 0.025, 0.0125];

fn tg_start(n: usize, t: f64, a: Arm) -> PimpleSolver {
    let mut s = PimpleSettings::piso(TG_NU);
    s.convection = ConvScheme::LinearUpwind;
    s.linear_upwind_limiter = None;
    for c in [&mut s.momentum_solver, &mut s.pressure_solver] {
        (c.tol_abs, c.tol_rel, c.max_iter) = (1e-14, 1e-12, 5000);
    }
    apply(&mut s, a);
    let l = 2.0 * PI;
    let geom = Arc::new(FvGeometry::new(Arc::new(box_2d(n, n, l, l, true, true).unwrap())).unwrap());
    let d = (-2.0 * TG_NU * t).exp();
    let u = VectorField::from_fn("U", &geom, |x| {
        [x[0].sin() * x[1].cos() * d, -x[0].cos() * x[1].sin() * d, 0.0]
    });
    let p = ScalarField::from_fn("p", &geom, |x| 0.25 * ((2.0 * x[0]).cos() + (2.0 * x[1]).cos()) * d * d);
    PimpleSolver::new(geom, u, p, s)
}

/// Give `st` the velocity and flux of `older`, `dt` before it, as the older level of BDF2; none starts with an Euler step.
fn with_older(mut st: PimpleState, older: Option<(&[Vec3], &[f64])>, dt: f64) -> PimpleState {
    for (k, h) in st.hist_u.iter_mut().enumerate() {
        h.older = older.map(|(u, _)| u.iter().map(|v| v[k]).collect());
        h.dt_old = older.map(|_| dt);
        (h.oldest, h.dt_older) = (None, None);
    }
    st.phi_hist.older = older.map(|(_, phi)| phi.to_vec());
    st.phi_hist.dt_old = older.map(|_| dt);
    (st.phi_hist.oldest, st.phi_hist.dt_older) = (None, None);
    st
}

fn tg_run(n: usize, a: Arm, dt: f64, exact: bool) -> PimpleSolver {
    let mut s = tg_start(n, 0.0, a);
    if exact {
        let before = tg_start(n, -dt, a);
        let st = with_older(s.snapshot(), Some((&before.u.values, &before.phi)), dt);
        s.restore(&st).unwrap();
    }
    for _ in 0..(1.0 / dt).round() as usize {
        s.step(dt);
        assert!(s.diverged.is_none(), "TG stopped at dt {dt}: {a:?}");
    }
    s
}

/// The order `p` of the velocity on TG; NaN if the outer iterations did not settle.
fn tg_order(n: usize, a: Arm, exact: bool) -> f64 {
    let runs: Vec<PimpleSolver> = TG_DTS.iter().map(|&dt| tg_run(n, a, dt, exact)).collect();
    let v = runs[0].geom.mesh.cell_volumes().to_vec();
    let d: Vec<f64> = runs
        .windows(2)
        .map(|w| apart(&state(&w[0]), &state(&w[1]), &v)[0])
        .collect();
    let (ok, word) = runs
        .iter()
        .map(outer_word)
        .fold((true, String::new()), |x, y| (x.0 && y.0, y.1));
    let p = orders(&d);
    println!(
        "TG {n} {a:?} {} start: d {:.3e} {:.3e} {:.3e}, order {:.3} {:.3}{word}",
        if exact { "exact" } else { "Euler" },
        d[0],
        d[1],
        d[2],
        p[0],
        p[1]
    );
    if ok {
        p[1]
    } else {
        f64::NAN
    }
}

/// S1, S2 and the Euler control of S3 on TG.
#[test]
fn s_taylor_green_orders() {
    let half = |p: f64| (0.5..=1.5).contains(&p);
    let p = tg_order(16, CONV, false);
    let mut ok = met("S1", half(p), format!("TG 16, default flux, order {p:.3} (0.5 to 1.5)"));
    let p = tg_order(16, bdf2(0, true), false);
    ok &= met("S2", p >= 1.9, format!("TG 16, step_consistent, order {p:.3} (1.9)"));
    let p = tg_order(16, EULER, false);
    ok &= met("S3 TG", half(p), format!("TG 16, Euler, order {p:.3} (0.5 to 1.5)"));
    assert!(ok);
}

#[test]
#[ignore = "record of ADR 1382, run once: every arm of TG on 16 and 32 cells (a minute)"]
fn tg_arms_record() {
    for n in [16, 32] {
        for rc in [false, true] {
            for outer in [2, 4, 8, 0] {
                tg_order(n, bdf2(outer, rc), false);
            }
        }
        tg_order(n, bdf2(0, true), true);
        tg_order(n, EULER, false);
    }
}

// ---- B ----------------------------------------------------------------------------------------------------------------

/// The time in which the rotor of ADR 1356 turns by one of its cells, at 1 rad/s.
const PITCH: f64 = TAU / 144.0;
const TURNS: usize = 6;
const AROUND: usize = 144;
const STEPS: [usize; 4] = [4, 8, 16, 32];
/// The steps in `PITCH` of the run that develops the flow.
const FINE: usize = 64;

const BLOCK: &str = r#"[mesh]
generator = "annulus_3d"
nx = 144
ny = @NY@
nz = 1
r_in = 1.0
r_out = 2.0
lz = 0.1

[physics]
nu = 0.01

[initial]
velocity_expression_x = "@UX@"
velocity_expression_y = "@UY@"

[boundaries.inner]
velocity = "fixed"

[boundaries.outer]
velocity = "fixed"

[boundaries.zmin]
velocity = "symmetry"

[boundaries.zmax]
velocity = "symmetry"

[solver]
algorithm = "piso"
time_scheme = "bdf2"
convection = "central"
non_orthogonal_correctors = 6
momentum_rel_tol = 1e-10
pressure_rel_tol = 1e-10
pressure_abs_tol = 1e-14
momentum_max_iter = 5000
pressure_max_iter = 5000
dt = 0.01
end_time = 1000.0
"#;

/// The block of ADR 1356's reference with `radial` cells across, as its case builds it.
fn block_sim(radial: usize) -> Simulation {
    block_sim_deep(radial, 1)
}

/// [`block_sim`] with `deep` cells in z.
fn block_sim_deep(radial: usize, deep: usize) -> Simulation {
    let (m, c, q) = (3.0, 0.1, "((R^2 - 1) * (4 - R^2))");
    let (ur, ut) = (
        format!("{:?} * {q}^2 / R * cos({m:?} * T)", c * m),
        format!("{:?} * {q} * R * (5 - 2 * R^2) * sin({m:?} * T)", -4.0 * c),
    );
    let place = |e: String| {
        e.replace('R', "sqrt((x / 1 [m])^2 + (y / 1 [m])^2)")
            .replace('T', "atan2(y / 1 [m], x / 1 [m])")
    };
    let text = BLOCK
        .replace("@NY@", &radial.to_string())
        .replace("nz = 1", &format!("nz = {deep}"))
        .replace("@UX@", &place(format!("1 [m/s] * ({ur} * cos(T) - ({ut}) * sin(T))")))
        .replace("@UY@", &place(format!("1 [m/s] * ({ur} * sin(T) + ({ut}) * cos(T))")));
    let case = Case::parse_toml(&text).unwrap_or_else(|e| panic!("{e:?}\n{text}"));
    Simulation::new(&case).unwrap_or_else(|e| panic!("{e:?}\n{text}"))
}

type Fields = (Vec<Vec3>, Vec<f64>);

fn state(s: &PimpleSolver) -> Fields {
    (s.u.values.clone(), s.p.values.clone())
}

/// The measure of ADR 1356 at one time: the difference of velocity and of pressure (each less its mean) over the size of `b`.
fn apart(a: &Fields, b: &Fields, volume: &[f64]) -> [f64; 2] {
    let total: f64 = volume.iter().sum();
    let mean = |p: &[f64]| volume.iter().zip(p).map(|(v, p)| v * p).sum::<f64>() / total;
    let (ma, mb) = (mean(&a.1), mean(&b.1));
    let (mut d, mut top) = ([0.0; 2], [0.0; 2]);
    for (c, v) in volume.iter().enumerate() {
        for k in 0..3 {
            d[0] += v * (a.0[c][k] - b.0[c][k]).powi(2);
            top[0] += v * b.0[c][k].powi(2);
        }
        d[1] += v * ((a.1[c] - ma) - (b.1[c] - mb)).powi(2);
        top[1] += v * (b.1[c] - mb).powi(2);
    }
    [0, 1].map(|i| (d[i] / top[i]).sqrt())
}

/// The root mean square of [`apart`] over the times of two runs.
fn measure(a: &[Fields], b: &[Fields], volume: &[f64]) -> [f64; 2] {
    let e: Vec<[f64; 2]> = a.iter().zip(b).map(|(x, y)| apart(x, y, volume)).collect();
    [0, 1].map(|i| (e.iter().map(|x| x[i] * x[i]).sum::<f64>() / e.len() as f64).sqrt())
}

/// A developed flow: its state, and the velocity and flux of each of the last 16 steps of size `PITCH / FINE`, newest first.
struct Developed {
    state: PimpleState,
    before: Vec<(Vec<Vec3>, Vec<f64>)>,
}

fn developed(radial: usize) -> Developed {
    developed_with(radial, bdf2(0, true))
}

fn developed_with(radial: usize, a: Arm) -> Developed {
    let mut sim = block_sim(radial);
    let s = sim.pimple_solver_mut().unwrap();
    apply(&mut s.settings, a);
    let mut before = Vec::new();
    for _ in 0..2 * FINE {
        before.insert(0, (s.u.values.clone(), s.phi.clone()));
        before.truncate(FINE / STEPS[0]);
        s.step(PITCH / FINE as f64);
        assert!(s.diverged.is_none());
    }
    let (ok, word) = outer_word(s);
    println!("developed {radial}:{word}");
    assert!(ok, "the developed flow did not converge its outer iterations");
    Developed {
        state: s.snapshot(),
        before,
    }
}

/// How a run of B starts.
#[derive(Clone, Copy)]
enum Start<'a> {
    Cold,
    /// From a developed flow, with an Euler first step or with the true older level.
    From(&'a Developed, bool),
}

struct Run {
    at: Vec<Fields>,
    volume: Vec<f64>,
    centres: Vec<Vec3>,
    converged: bool,
    word: String,
}

fn block_run(radial: usize, a: Arm, steps: usize, start: Start, turning: bool) -> Run {
    let mut sim = block_sim(radial);
    let s = sim.pimple_solver_mut().unwrap();
    apply(&mut s.settings, a);
    let dt = PITCH / steps as f64;
    if let Start::From(d, exact) = start {
        let older = exact.then(|| &d.before[FINE / steps - 1]);
        let st = with_older(d.state.clone(), older.map(|(u, phi)| (&u[..], &phi[..])), dt);
        s.restore(&st).unwrap();
    }
    let points = s.geom.mesh.points().to_vec();
    if turning {
        s.set_moving_mesh_time_scheme(a.scheme).unwrap();
    }
    let mut at = Vec::new();
    for n in 1..=TURNS * steps {
        if turning {
            let (sin, cos) = (n as f64 * dt).sin_cos();
            let turned = points
                .iter()
                .map(|x| [cos * x[0] - sin * x[1], sin * x[0] + cos * x[1], x[2]])
                .collect();
            let m = move_mesh(&s.geom, turned, dt).unwrap();
            s.step_ale(dt, m.geom, m.mesh_flux).unwrap();
        } else {
            s.step(dt);
        }
        assert!(s.diverged.is_none(), "B stopped: {a:?}, {steps} steps");
        if n % steps == 0 {
            at.push(state(s));
        }
    }
    let (converged, word) = outer_word(s);
    Run {
        at,
        volume: s.geom.mesh.cell_volumes().to_vec(),
        centres: s.geom.mesh.cell_centres().to_vec(),
        converged,
        word,
    }
}

/// The orders `p` of velocity and pressure of one arm on 64 cells across, and its `d3`; NaN if not converged.
fn block_order(name: &str, a: Arm, start: Start, turning: bool) -> ([f64; 2], [f64; 2]) {
    let clock = Instant::now();
    let runs: Vec<Run> = STEPS.iter().map(|&n| block_run(64, a, n, start, turning)).collect();
    let d: Vec<[f64; 2]> = runs
        .windows(2)
        .map(|w| measure(&w[0].at, &w[1].at, &w[1].volume))
        .collect();
    let mut p = [f64::NAN; 2];
    for (i, field) in ["velocity", "pressure"].into_iter().enumerate() {
        let e = [d[0][i], d[1][i], d[2][i]];
        let o = orders(&e);
        println!(
            "B {name}: {field} d {:.3e} {:.3e} {:.3e}, order {:.3} {:.3}",
            e[0], e[1], e[2], o[0], o[1]
        );
        if runs.iter().all(|r| r.converged) {
            p[i] = o[1];
        }
    }
    let words: Vec<&str> = runs.iter().map(|r| r.word.as_str()).collect();
    println!("B {name}:{} {:.0} s", words.concat(), clock.elapsed().as_secs_f64());
    (p, d[2])
}

const DEVELOPED_FROM: [(&str, Arm); 2] = [("base", BASE), ("conv + rc", bdf2(0, true))];

/// The arms of B with BDF2, S3 and S4; D1 is met if one of them has the order 2 in both fields.
#[test]
#[ignore = "record of ADR 1382, run once: the arms of B (minutes)"]
fn b_arms_record() {
    let half = |p: [f64; 2]| p.iter().all(|x| (0.5..=1.5).contains(x));
    let six = Arm { correctors: 6, ..BASE };
    let mut best = Vec::new();
    let (p, d) = block_order("base", BASE, Start::Cold, false);
    let mut ok = met(
        "S4",
        half(p),
        format!("B base, order {:.3} {:.3} (0.5 to 1.5)", p[0], p[1]),
    );
    let mut arm = |name: &str, a: Arm, start: Start| {
        let (p, e) = block_order(name, a, start, false);
        println!("B {name}: d3 over that of base {:.3} {:.3}", e[0] / d[0], e[1] / d[1]);
        if p.iter().all(|x| *x >= 1.9) {
            best.push(name.to_string());
        }
    };
    arm("outer 4", bdf2(4, false), Start::Cold);
    arm("outer 8", bdf2(8, false), Start::Cold);
    arm("conv", CONV, Start::Cold);
    arm("six correctors", six, Start::Cold);
    arm("base + rc", bdf2(2, true), Start::Cold);
    arm("conv + rc", bdf2(0, true), Start::Cold);
    let flow = developed(64);
    for (name, a) in DEVELOPED_FROM {
        arm(&format!("{name}, developed, Euler first"), a, Start::From(&flow, false));
        arm(&format!("{name}, developed, exact first"), a, Start::From(&flow, true));
    }
    let (p, _) = block_order("Euler, developed", EULER, Start::From(&flow, false), false);
    ok &= met(
        "S3 B",
        half(p),
        format!("B Euler, order {:.3} {:.3} (0.5 to 1.5)", p[0], p[1]),
    );
    ok &= met(
        "D1",
        !best.is_empty(),
        format!("arms of B with order 1.9 in both fields: {best:?}"),
    );
    assert!(ok);
}

/// `fine` averaged over the cells of `coarse`, which has half its cells across.
fn halved(fine: &Run, coarse: &Run) -> Vec<Fields> {
    let place = |r: &Run, x: Vec3, half: usize| {
        let radial = r.volume.len() / AROUND;
        let k = (x[1].atan2(x[0]).rem_euclid(TAU) / TAU * AROUND as f64) as usize;
        ((x[0].hypot(x[1]) - 1.0) * radial as f64) as usize / half * AROUND + k
    };
    let mut of = vec![usize::MAX; coarse.volume.len()];
    for (c, x) in coarse.centres.iter().enumerate() {
        let k = place(coarse, *x, 1);
        assert_eq!(of[k], usize::MAX, "two cells at one place");
        of[k] = c;
    }
    let to: Vec<usize> = fine.centres.iter().map(|x| of[place(fine, *x, 2)]).collect();
    let mut volume = vec![0.0; of.len()];
    to.iter().zip(&fine.volume).for_each(|(&c, v)| volume[c] += v);
    fine.at
        .iter()
        .map(|(u, p)| {
            let mut m = (vec![[0.0; 3]; of.len()], vec![0.0; of.len()]);
            for (i, &c) in to.iter().enumerate() {
                let w = fine.volume[i] / volume[c];
                (0..3).for_each(|k| m.0[c][k] += w * u[i][k]);
                m.1[c] += w * p[i];
            }
            m
        })
        .collect()
}

#[test]
#[ignore = "not run: ADR 1382 amendment 4 has k_meshes_record in its place"]
fn b_meshes_record() {
    let flows = [32, 64, 128].map(developed);
    for (name, a) in DEVELOPED_FROM {
        for cold in [true, false] {
            let runs: Vec<Run> = [32, 64, 128]
                .into_iter()
                .zip(&flows)
                .map(|(n, f)| block_run(n, a, 8, if cold { Start::Cold } else { Start::From(f, false) }, false))
                .collect();
            let e = [0, 1].map(|i| measure(&halved(&runs[i + 1], &runs[i]), &runs[i].at, &runs[i].volume));
            println!(
                "B meshes, {name}, {}: 32 to 64 {:.3e} {:.3e}, 64 to 128 {:.3e} {:.3e}, growth {:.3} {:.3}{}",
                if cold { "cold" } else { "developed" },
                e[0][0],
                e[0][1],
                e[1][0],
                e[1][1],
                e[1][0] / e[0][0],
                e[1][1] / e[0][1],
                runs[2].word
            );
        }
    }
}

#[test]
#[ignore = "record of ADR 1382, amendment 2, run once: base on 32, 64 and 128 cells with the corrected diagonal (minutes)"]
fn k_meshes_record() {
    let runs = [32, 64, 128].map(|n| block_run(n, split(BASE), 8, Start::Cold, false));
    let e = [0, 1].map(|i| measure(&halved(&runs[i + 1], &runs[i]), &runs[i].at, &runs[i].volume));
    println!(
        "K meshes, base, cold: 32 to 64 {:.3e} {:.3e}, 64 to 128 {:.3e} {:.3e}, growth {:.3} {:.3}",
        e[0][0],
        e[0][1],
        e[1][0],
        e[1][1],
        e[1][0] / e[0][0],
        e[1][1] / e[0][1]
    );
}

#[test]
#[ignore = "record of ADR 1382, amendment 2, run once: B turning with the corrected diagonal (minutes)"]
fn k_turning_record() {
    for (name, a) in DEVELOPED_FROM {
        block_order(&format!("turning, corrected, {name}"), split(a), Start::Cold, true);
    }
}

#[test]
#[ignore = "not run: ADR 1382 amendment 4 has k_turning_record in its place"]
fn bt_turning_record() {
    for (name, a) in DEVELOPED_FROM {
        block_order(&format!("turning, {name}"), a, Start::Cold, true);
    }
}

/// U: the order a user gets who chooses BDF2 and nothing else.
#[test]
#[ignore = "known miss, ADR 1382: TG 32 order 1.791, B 1.465 (1.9): cargo test --release -p rcfd-api --test time_order_f1313 u_second -- --ignored --nocapture"]
fn u_second_order_with_the_defaults_known_miss() {
    let p = tg_order(32, USER, false);
    let mut ok = met("U TG", p >= 1.9, format!("TG 32, order {p:.3} (1.9)"));
    let (p, _) = block_order("user", USER, Start::Cold, false);
    ok &= met(
        "U B",
        p[0] >= 1.9,
        format!("B, order of the velocity {:.3} (1.9)", p[0]),
    );
    // beside it: the same with the key alone
    tg_order(32, bdf2(1, true), false);
    block_order("user + rc", bdf2(1, true), Start::Cold, false);
    assert!(ok);
}

/// The case's own step and the solver's are the same step, so the arms run what a case runs.
#[test]
fn the_block_case_steps_as_its_solver() {
    let mut a = block_sim(16);
    let mut b = block_sim(16);
    let dt = b.pimple_solver().unwrap().settings.clone();
    assert_eq!(
        (dt.n_outer, dt.n_correctors, dt.rhie_chow_step_consistent),
        (1, 2, false)
    );
    for _ in 0..3 {
        a.step();
        b.pimple_solver_mut().unwrap().step(0.01);
    }
    let bits = |s: &Simulation| -> Vec<u64> {
        let s = s.pimple_solver().unwrap();
        s.u.values
            .iter()
            .flatten()
            .chain(&s.p.values)
            .map(|x| x.to_bits())
            .collect()
    };
    assert!(bits(&a) == bits(&b), "the case and its solver differ");
}

// ---- X, Q (ADR 1382, amendment 1) ------------------------------------------------------------------------------------

/// X: TG from a flow of the same mesh, whose older level is that of the same run and not the exact one.
#[test]
#[ignore = "record of ADR 1382, amendment 1, run once: BDF2 on TG with the older level of its own mesh (a minute)"]
fn x_older_level_of_the_mesh() {
    let (fine, per) = (TG_DTS[3] / 8.0, 128);
    let mut ok = true;
    for n in [16, 32] {
        let a = bdf2(0, true);
        let mut s = tg_start(n, 0.0, a);
        let start = state(&s);
        let v = s.geom.mesh.cell_volumes().to_vec();
        let mut before = Vec::new();
        for k in 0..per {
            before.push((s.u.values.clone(), s.phi.clone()));
            s.step(fine);
            if k == 0 {
                // the rate of the mesh against that of the flow over the first fine step
                let d = (-2.0 * TG_NU * fine).exp();
                let exact = (
                    start.0.iter().map(|u| u.map(|x| x * d)).collect(),
                    start.1.iter().map(|p| p * d * d).collect(),
                );
                println!("X {n}: rates differ by {:.3e}", apart(&state(&s), &exact, &v)[0] / fine);
            }
        }
        assert!(s.diverged.is_none() && outer_word(&s).0);
        let flow = s.snapshot();
        let ends: Vec<Fields> = TG_DTS
            .iter()
            .map(|&dt| {
                let (u, phi) = &before[per - (dt / fine).round() as usize];
                let mut s = tg_start(n, 0.0, a);
                s.restore(&with_older(flow.clone(), Some((u, phi)), dt)).unwrap();
                for _ in 0..(1.0 / dt).round() as usize {
                    s.step(dt);
                }
                assert!(s.diverged.is_none() && outer_word(&s).0);
                state(&s)
            })
            .collect();
        let d: Vec<f64> = ends.windows(2).map(|w| apart(&w[0], &w[1], &v)[0]).collect();
        let p = orders(&d);
        ok &= met(
            "X",
            p[1] >= 1.9,
            format!(
                "TG {n}, d {:.3e} {:.3e} {:.3e}, order {:.3} {:.3} (1.9)",
                d[0], d[1], d[2], p[0], p[1]
            ),
        );
    }
    assert!(ok);
}

/// One settled BDF2 step of the block from its developed flow: the solver after it.
fn settled_step(
    radial: usize,
    flow: &Developed,
    steps: usize,
    correctors: usize,
    tol: f64,
    passes: usize,
) -> Simulation {
    let mut sim = block_sim(radial);
    let s = sim.pimple_solver_mut().unwrap();
    apply(&mut s.settings, Arm { correctors, ..CONV });
    (s.settings.n_outer, s.settings.outer_pressure_tolerance) = (200, Some(tol));
    s.settings.non_orth_correctors = passes;
    let dt = PITCH / steps as f64;
    let (u, phi) = &flow.before[FINE / steps - 1];
    s.restore(&with_older(flow.state.clone(), Some((u, phi)), dt)).unwrap();
    s.step(dt);
    assert!(s.diverged.is_none());
    sim
}

/// Q: a step whose outer iterations have settled does not depend on the number of pressure correctors.
#[test]
#[ignore = "known miss, ADR 1382: 1.890e-3 (1e-8), the averaged component diagonal between symmetry planes: cargo test --release -p rcfd-api --test time_order_f1313 q_settled -- --ignored --nocapture"]
fn q_settled_step_whatever_the_correctors_known_miss() {
    let mut worst = 0.0f64;
    for radial in [16, 32, 64] {
        let flow = developed(radial);
        for steps in [4, 32] {
            for (tol, passes) in [(1e-12, 6), (1e-8, 6), (1e-12, 0)] {
                let two = settled_step(radial, &flow, steps, 2, tol, passes);
                let a = two.pimple_solver().unwrap();
                let v = a.geom.mesh.cell_volumes();
                for correctors in [3, 6] {
                    let other = settled_step(radial, &flow, steps, correctors, tol, passes);
                    let b = other.pimple_solver().unwrap();
                    let e = apart(&state(a), &state(b), v);
                    let far = |x: &[f64], y: &[f64]| x.iter().zip(y).fold(0.0f64, |m, (x, y)| m.max((x - y).abs()));
                    let flux = far(&a.phi, &b.phi) / a.phi.iter().fold(0.0f64, |m, x| m.max(x.abs()));
                    let gap = |c: &usize| {
                        (0..3)
                            .map(|k| (a.u.values[*c][k] - b.u.values[*c][k]).powi(2))
                            .sum::<f64>()
                    };
                    let c = (0..v.len()).max_by(|x, y| gap(x).total_cmp(&gap(y))).unwrap();
                    let x = a.geom.mesh.cell_centres()[c];
                    println!(
                        "Q {radial}, P/{steps}, settled {tol:e}, {passes} passes, 2 against {correctors}: velocity {:.3e}, \
                         pressure {:.3e}, flux {flux:.3e}, largest at r {:.4}{}{}",
                        e[0],
                        e[1],
                        x[0].hypot(x[1]),
                        outer_word(a).1,
                        outer_word(b).1
                    );
                    if tol < 1e-10 && passes == 6 {
                        worst = worst.max(e[0]);
                    }
                }
            }
        }
    }
    assert!(met(
        "Q",
        worst <= 1e-8,
        format!("largest velocity distance {worst:.3e} (1e-8)")
    ));
}

#[test]
#[ignore = "record of ADR 1382, amendment 1, run once: B with two against six correctors (minutes)"]
fn q_runs_record() {
    let six = Arm { correctors: 6, ..BASE };
    for n in STEPS {
        let (a, b) = (
            block_run(64, BASE, n, Start::Cold, false),
            block_run(64, six, n, Start::Cold, false),
        );
        let e = measure(&a.at, &b.at, &a.volume);
        println!(
            "Q runs, {n} steps: base against six correctors {:.3e} {:.3e}",
            e[0], e[1]
        );
    }
    block_order(
        "six correctors, settled",
        Arm { correctors: 6, ..CONV },
        Start::Cold,
        false,
    );
}

// ---- K (ADR 1382, amendment 2) ---------------------------------------------------------------------------------------

/// `a` with `solver.component_diagonal = "corrected"`.
fn split(a: Arm) -> Arm {
    Arm { split: true, ..a }
}

/// K1: with the corrected component diagonal a settled step does not depend on the number of pressure correctors.
#[test]
#[ignore = "record of ADR 1382, amendment 2, run once: Q with the corrected component diagonal (minutes)"]
fn k1_settled_step_with_the_corrected_diagonal() {
    let mut worst = 0.0f64;
    for radial in [16, 32, 64] {
        let flow = developed_with(radial, split(bdf2(0, true)));
        for steps in [4, 32] {
            let dt = PITCH / steps as f64;
            let one = |correctors: usize, tol: f64| {
                let mut sim = block_sim(radial);
                let s = sim.pimple_solver_mut().unwrap();
                apply(
                    &mut s.settings,
                    Arm {
                        correctors,
                        ..split(CONV)
                    },
                );
                (s.settings.n_outer, s.settings.outer_pressure_tolerance) = (200, Some(tol));
                let (u, phi) = &flow.before[FINE / steps - 1];
                s.restore(&with_older(flow.state.clone(), Some((u, phi)), dt)).unwrap();
                s.step(dt);
                assert!(s.diverged.is_none());
                (state(s), outer_word(s), s.geom.mesh.cell_volumes().to_vec())
            };
            // the distance at the tighter tolerance that settles
            let mut last = [f64::INFINITY; 2];
            for tol in [1e-8, 1e-10] {
                let two = one(2, tol);
                for (i, correctors) in [3, 6].into_iter().enumerate() {
                    let other = one(correctors, tol);
                    let e = apart(&two.0, &other.0, &two.2);
                    println!(
                        "K1 {radial}, P/{steps}, settled {tol:e}, 2 against {correctors}: velocity {:.3e}, pressure {:.3e}{}{}",
                        e[0], e[1], two.1 .1, other.1 .1
                    );
                    if two.1 .0 && other.1 .0 {
                        last[i] = e[0];
                    }
                }
            }
            worst = worst.max(last[0]).max(last[1]);
        }
    }
    assert!(met(
        "K1",
        worst <= 1e-8,
        format!("largest velocity distance {worst:.3e} (1e-8)")
    ));
}

/// K2: BDF2 is second order on the block with the corrected component diagonal; K3 and the runs beside them.
#[test]
#[ignore = "record of ADR 1382, amendment 2, run once: the order of B with the corrected component diagonal (minutes)"]
fn k2_order_with_the_corrected_diagonal() {
    let flow = developed_with(64, split(bdf2(0, true)));
    let (p, _) = block_order(
        "corrected, conv + rc, developed, exact first",
        split(bdf2(0, true)),
        Start::From(&flow, true),
        false,
    );
    let ok = met(
        "K2",
        p.iter().all(|x| *x >= 1.9),
        format!("B corrected, order {:.3} {:.3} (1.9)", p[0], p[1]),
    );
    for (name, a) in [
        ("base", BASE),
        ("user", USER),
        ("base + rc", bdf2(2, true)),
        ("conv + rc", bdf2(0, true)),
    ] {
        block_order(&format!("corrected, {name}, cold"), split(a), Start::Cold, false);
    }
    let six = Arm { correctors: 6, ..BASE };
    let energy = |r: &Run, t: usize| -> f64 {
        let u = &r.at[t].0;
        u.iter()
            .zip(&r.volume)
            .map(|(u, v)| v * (u[0] * u[0] + u[1] * u[1]))
            .sum()
    };
    let run = |a: Arm| block_run(64, a, 32, Start::Cold, false);
    let (with, without) = (run(split(six)), run(six));
    let time = (TURNS - 1) as f64 * PITCH;
    let rate = |r: &Run| (energy(r, 0) / energy(r, TURNS - 1)).ln() / time;
    let sink = (rate(&without) - rate(&with)) / (2.0 * 4.0 * 0.01 / 0.01 / 3.0);
    met(
        "K3",
        (0.8..=1.2).contains(&sink),
        format!("sink over the derived one {sink:.3} (0.8 to 1.2)"),
    );
    let (with, without) = (run(split(BASE)), run(BASE));
    let e = measure(&without.at, &with.at, &with.volume);
    println!("K base, 32 steps: averaged against corrected {:.3e} {:.3e}", e[0], e[1]);
    assert!(ok);
}

// ---- N (ADR 1382, amendment 3) ---------------------------------------------------------------------------------------

/// The velocity distance between 2 and 6 correctors after two settled steps (Euler, then BDF2) of the averaged diagonal, on
/// the block with two cells in z whose ends are a periodic pair or symmetry planes.
fn ends(radial: usize, periodic: bool, tol: f64) -> f64 {
    let run = |correctors: usize| {
        let mut sim = block_sim_deep(radial, 2);
        let s = sim.pimple_solver_mut().unwrap();
        let mut set = s.settings.clone();
        apply(&mut set, Arm { correctors, ..CONV });
        (set.n_outer, set.outer_pressure_tolerance) = (200, Some(tol));
        let mut own = None;
        if periodic {
            let mut mesh = (*s.geom.mesh).clone();
            mesh.set_periodic("zmin", "zmax").unwrap();
            let g = Arc::new(FvGeometry::new(Arc::new(mesh)).unwrap());
            let mut u = VectorField::uniform("U", &g, [0.0; 3]);
            u.values.clone_from(&s.u.values);
            for wall in ["inner", "outer"] {
                u.set_bc(&g, wall, Box::new(FixedValue::vector([0.0; 3]))).unwrap();
            }
            let p = ScalarField::uniform("p", &g, 0.0);
            own = Some(PimpleSolver::new(g, u, p, set.clone()));
        }
        s.settings = set;
        let s = own.as_mut().unwrap_or(s);
        (0..2).for_each(|_| {
            s.step(PITCH / 4.0);
        });
        assert!(s.diverged.is_none() && outer_word(s).0, "the steps did not settle");
        (state(s), s.geom.mesh.cell_volumes().to_vec())
    };
    let (two, six) = (run(2), run(6));
    apart(&two.0, &six.0, &two.1)[0]
}

/// N1, N2: without a condition on one component alone the averaged diagonal is every component's own.
fn control(cells: &[usize], tol: f64) {
    let mut ok = true;
    for &radial in cells {
        let (p, s) = (ends(radial, true, tol), ends(radial, false, tol));
        ok &= met(
            "N1",
            p <= 1e-8,
            format!("{radial} cells, periodic in z: {p:.3e} (1e-8)"),
        );
        ok &= met(
            "N2",
            s >= 1e-6,
            format!("{radial} cells, symmetry planes: {s:.3e} (at least 1e-6)"),
        );
    }
    assert!(ok);
}

#[test]
#[ignore = "superseded, ADR 1382 amendment 5: the same with the tighter test 1e-10 (16 cells: N1 2.0e-12, N2 3.1e-3, met; 32 cells: as the known miss)"]
fn n_as_first_registered_defective_setup() {
    control(&[16, 32], 1e-10);
}

#[test]
fn n_the_correctors_agree_without_symmetry_planes() {
    control(&[16], 1e-8);
}

/// The registered control at 32 cells: the periodic block diverges in its first step, with 2 and with 6 correctors.
#[test]
#[ignore = "known miss, ADR 1382: N1 has no value at 32 cells, the periodic block with two cells in z diverges (N2 6.2e-3 is met): cargo test --release -p rcfd-api --test time_order_f1313 n_at_32 -- --ignored --nocapture"]
fn n_at_32_cells_known_miss() {
    control(&[32], 1e-8);
}

// ---- C, L -------------------------------------------------------------------------------------------------------------

/// `steps` steps: seconds, pressure iterations, and whether the run stopped or passed twice the start's largest speed.
fn go(s: &mut PimpleSolver, dt: f64, steps: usize) -> (f64, usize, bool) {
    let top = |s: &PimpleSolver| s.u.values.iter().map(|v| v[0].hypot(v[1])).fold(0.0, f64::max);
    let start = top(s);
    let (clock, mut p, mut lost) = (Instant::now(), 0, false);
    for _ in 0..steps {
        p += s.step(dt).p_iters;
        lost |= s.diverged.is_some() || s.u.values.iter().flatten().any(|x| !x.is_finite()) || top(s) > 2.0 * start;
        if lost {
            break;
        }
    }
    (clock.elapsed().as_secs_f64(), p, lost)
}

fn block_go(a: Arm, dt: f64, steps: usize) -> (f64, usize, bool) {
    let mut sim = block_sim(64);
    let s = sim.pimple_solver_mut().unwrap();
    apply(&mut s.settings, a);
    go(s, dt, steps)
}

#[test]
#[ignore = "record of ADR 1382, run once, alone on the machine: the cost of step_consistent (minutes)"]
fn c_cost_record() {
    type Go<'a> = &'a dyn Fn(bool) -> (f64, usize, bool);
    let tg = |rc| go(&mut tg_start(32, 0.0, bdf2(1, rc)), 0.0125, 80);
    let user = |rc| block_go(split(bdf2(1, rc)), PITCH / 16.0, 96);
    let base = |rc| block_go(split(bdf2(2, rc)), PITCH / 16.0, 96);
    let all: [(&str, Go); 3] = [("TG 32 user", &tg), ("B user", &user), ("B base", &base)];
    for (name, f) in all {
        let (mut t, mut p) = ([Vec::new(), Vec::new()], [0; 2]);
        for _ in 0..3 {
            for (i, rc) in [false, true].into_iter().enumerate() {
                let r = f(rc);
                assert!(!r.2, "{name} was lost");
                t[i].push(r.0);
                p[i] = r.1;
            }
        }
        t.iter_mut().for_each(|x| x.sort_by(f64::total_cmp));
        println!(
            "C {name}: median {:.2} s without, {:.2} s with ({:.3}); all {:.2?}; pressure iterations {} and {} ({:.3})",
            t[0][1],
            t[1][1],
            t[1][1] / t[0][1],
            t,
            p[0],
            p[1],
            p[1] as f64 / p[0] as f64
        );
    }
}

#[test]
#[ignore = "record of ADR 1382, run once: small and large steps with and without step_consistent (minutes)"]
fn l_stable_where_the_default_is() {
    let mut worse = Vec::new();
    let mut row = |name: String, f: &dyn Fn(bool) -> (f64, usize, bool)| {
        let lost = [false, true].map(|rc| f(rc).2);
        println!("L {name}: lost without {}, with {}", lost[0], lost[1]);
        if lost[1] && !lost[0] {
            worse.push(name);
        }
    };
    for dt in [0.0125, 0.1, 0.4, 1.6] {
        row(format!("TG 32 user, dt {dt}"), &|rc| {
            go(&mut tg_start(32, 0.0, bdf2(1, rc)), dt, 24)
        });
    }
    for outer in [1, 2] {
        for pitches in [1.0 / 32.0, 0.125, 0.5, 1.0, 2.0, 4.0] {
            row(format!("B, {outer} outer, dt {pitches} P"), &|rc| {
                block_go(split(bdf2(outer, rc)), pitches * PITCH, 24)
            });
        }
    }
    assert!(met(
        "L",
        worse.is_empty(),
        format!("lost with the key alone: {worse:?}")
    ));
}
