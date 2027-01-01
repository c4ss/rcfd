//! Trial of ADR 1834 (F-1778), rows D1 to D6. Run only, in no shipped branch.

use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::bc::{FixedValue, Profile};
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::ddt::TimeScheme;
use rcfd_fv::gradient::{green_gauss, least_squares, limiter, Limiter};
use rcfd_fv::pressure::divergence;
use rcfd_fv::simple::Coupling;
use rcfd_fv::varden::{
    DensityMode, EddyClosure, IdealGas, Property, StepInfo, TransientSettings, VarDensitySolver, VdSettings,
};
use rcfd_fv::{FvGeometry, ScalarField, VectorField};
use rcfd_linalg::SolveControl;
use rcfd_mesh::gen::box_2d;
use rcfd_turb::les::{strain_magnitude, velocity_gradients};
use rcfd_turb::sst::variable_density::VarDensitySst;
use rcfd_turb::sst::{blend_constant, cross_diffusion, limited_production, BETA_STAR};
use std::sync::{Arc, Mutex};

const GAS: IdealGas = IdealGas { r: 287.0, cp: 1004.5 };
const P0: f64 = 1e5;
const T0: f64 = 300.0;
const MU: f64 = 1.8e-5;
const PR: f64 = 0.71;
const SPEED: f64 = 20.0;
const SIDES: [&str; 4] = ["xmin", "xmax", "ymin", "ymax"];

fn control(tol_abs: f64, tol_rel: f64, max_iter: usize) -> SolveControl {
    SolveControl {
        tol_abs,
        tol_rel,
        max_iter,
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Scheme {
    Limited,
    Upwind,
}

#[derive(Clone, Copy)]
struct Case {
    mode: DensityMode,
    scheme: Scheme,
    n: usize,
    tol: f64,
    seed: f64,
    alpha: f64,
    flux_side: bool,
    cut: usize,
    laminar: bool,
}

struct Run {
    flow: VarDensitySolver,
    model: Arc<Mutex<VarDensitySst>>,
    dt: f64,
}

fn start(c: Case, keep: bool) -> Run {
    let size = 0.384;
    let g = Arc::new(FvGeometry::new(Arc::new(box_2d(c.n, c.n, size, size, false, false).unwrap())).unwrap());
    let mut u = VectorField::uniform("U", &g, [-SPEED, 0.0, 0.0]);
    let mut t = ScalarField::uniform("T", &g, T0);
    for p in SIDES {
        u.set_bc(&g, p, Box::new(FixedValue::vector([0.0; 3]))).unwrap();
        t.set_bc(&g, p, Box::new(FixedValue::scalar(1.2 * T0))).unwrap();
    }
    for (i, v) in u.values.iter_mut().enumerate() {
        v[1] += c.seed * SPEED * ((i * 7919 % 1000) as f64 / 500.0 - 1.0);
    }
    let mut s = VdSettings::new(
        GAS,
        Property::Constant(MU),
        Property::Constant(MU * GAS.cp / PR),
        Coupling::Simplec,
    );
    s.mode = c.mode;
    s.reference_pressure = P0;
    s.alpha_h = 1.0;
    s.component_diag_correction = true;
    s.transient = Some(TransientSettings {
        scheme: TimeScheme::ImplicitEuler,
        max_inner: 400,
        tol: c.tol,
    });
    s.momentum_solver = control(1e-13, 1e-8, 2000);
    s.pressure_solver = control(1e-14, 1e-8, 20_000);
    s.energy_solver = control(1e-14, 1e-10, 2000);
    match c.scheme {
        Scheme::Limited => s.linear_upwind_limiter = Some(Limiter::BarthJespersen),
        Scheme::Upwind => (s.convection, s.energy_convection) = (ConvScheme::Upwind, ConvScheme::Upwind),
    }
    s.keep_diagonal = keep;
    s.alpha_u = c.alpha;
    s.pressure_upwind_of_flux = c.flux_side;
    let p = ScalarField::uniform("p", &g, if c.mode == DensityMode::LowMach { 0.0 } else { P0 });
    let mut model = VarDensitySst::with_walls(g.clone(), &SIDES, 4.0, 4.0 * 1.2 / (10.0 * MU)).unwrap();
    model.k.solver = control(1e-14, 1e-10, 500);
    model.omega.solver = control(1e-14, 1e-10, 500);
    let model = Arc::new(Mutex::new(model));
    let mut flow = VarDensitySolver::new(g, u, p, t, s).unwrap();
    if !c.laminar {
        flow.closure = Some(model.clone());
    }
    Run {
        flow,
        model,
        dt: 0.01 * size / SPEED * 32.0 / (c.n * c.cut) as f64,
    }
}

fn largest(v: impl IntoIterator<Item = f64>) -> f64 {
    v.into_iter()
        .fold(0.0, |a, x| if x.is_nan() { f64::NAN } else { a.max(x.abs()) })
}

fn max_inner(r: &mut Run, m: usize) {
    r.flow.settings.transient.as_mut().unwrap().max_inner = m;
}

fn step(r: &mut Run) -> StepInfo {
    r.flow.advance(r.dt).unwrap()
}

/// Everything of a state, by name.
fn state(r: &Run) -> Vec<(&'static str, Vec<f64>)> {
    let m = r.model.lock().unwrap();
    let f = &r.flow;
    vec![
        ("flux", f.phi.clone()),
        ("p", f.p.values.clone()),
        ("u", f.u.values.as_flattened().to_vec()),
        ("T", f.t.values.clone()),
        ("rho", f.rho.clone()),
        ("k", m.k.field.values.clone()),
        ("omega", m.omega.field.values.clone()),
        ("mu_t", m.mu_t.clone()),
    ]
}

/// The distance of two states over the size of each quantity; the pressure over what it varies by.
fn apart(a: &Run, b: &Run) -> Vec<(&'static str, f64)> {
    state(a)
        .into_iter()
        .zip(state(b))
        .map(|((name, x), (_, y))| {
            let mid = if name == "p" {
                x.iter().sum::<f64>() / x.len() as f64
            } else {
                0.0
            };
            let by = largest(x.iter().map(|v| v - mid)).max(1e-300);
            (name, largest(x.iter().zip(&y).map(|(a, b)| a - b)) / by)
        })
        .collect()
}

fn text(v: &[(&'static str, f64)]) -> String {
    v.iter()
        .map(|(n, e)| format!("{n} {e:.1e}"))
        .collect::<Vec<_>>()
        .join(", ")
}

/// Friction and heat of every wall face.
fn walls(r: &Run) -> [Vec<f64>; 2] {
    let (m, flow) = (r.model.lock().unwrap(), &r.flow);
    let g = &flow.geom;
    let nf = g.mesh.n_faces();
    let (mu_t, heat) = (m.mu_t_faces(), m.scalar_diffusivity(&vec![MU; nf], PR, m.prandtl_t));
    let (ub, tb) = (flow.u.boundary_values(g), flow.t.boundary_values(g));
    let (mut friction, mut flux) = (Vec::new(), Vec::new());
    for f in SIDES.iter().flat_map(|p| g.mesh.patch(p).unwrap().faces()) {
        let (i, c, n) = (f - g.n_internal, g.mesh.owner()[f], g.normal(f));
        let v = vec3::sub(flow.u.values[c], ub[i]);
        let along = vec3::sub(v, vec3::scale(n, vec3::dot(v, n)));
        friction.extend([0, 1].map(|k| (MU + mu_t[f]) * along[k] / g.dn[i]));
        flux.push(GAS.cp * heat[f] * (tb[i] - flow.t.values[c]) / g.dn[i]);
    }
    [friction, flux]
}

fn walls_apart(a: &Run, b: &Run) -> [f64; 2] {
    let (a, b) = (walls(a), walls(b));
    [0, 1].map(|i| largest(a[i].iter().zip(&b[i]).map(|(x, y)| x - y)) / largest(a[i].iter().cloned()))
}

/// The old state of a step.
struct Old {
    rho: Vec<f64>,
    u: Vec<Vec3>,
    p: Vec<f64>,
    t: Vec<f64>,
    k: Vec<f64>,
    w: Vec<f64>,
}

fn old(r: &Run) -> Old {
    let m = r.model.lock().unwrap();
    let f = &r.flow;
    Old {
        rho: f.rho.clone(),
        u: f.u.values.clone(),
        p: f.p.values.clone(),
        t: f.t.values.clone(),
        k: m.k.field.values.clone(),
        w: m.omega.field.values.clone(),
    }
}

/// What is left of `d_t(rho q) + div(phi q) - div(gamma grad d) - source` in the cells `of`, over the largest single term.
/// `d` is what diffuses (`q`, but the temperature part for the energy); `high` the limited slopes of `q`.
#[allow(clippy::too_many_arguments)]
fn left(
    g: &FvGeometry,
    dt: f64,
    rho: [&[f64]; 2],
    q: [&[f64]; 2],
    phi: &[f64],
    high: Option<&[Vec3]>,
    gamma: &[f64],
    (d, d_b): (&[f64], &[f64]),
    source: &[f64],
    skip: &[bool],
) -> (f64, usize) {
    let m = &g.mesh;
    let (own, nei, vol) = (m.owner(), m.neighbour(), m.cell_volumes());
    let n = g.n_cells();
    let (mut r, mut term) = (vec![0.0; n], 0.0_f64);
    for c in 0..n {
        let t = vol[c] * (rho[1][c] * q[1][c] - rho[0][c] * q[0][c]) / dt;
        r[c] += t - vol[c] * source[c];
        term = term.max(t.abs()).max((vol[c] * source[c]).abs());
    }
    for f in 0..m.n_faces() {
        if g.empty[f] {
            continue;
        }
        let o = own[f];
        if f < g.n_internal {
            let b = nei[f];
            let up = if phi[f] >= 0.0 { o } else { b };
            let mut v = q[1][up];
            if let Some(s) = high {
                v += vec3::dot(s[up], vec3::sub(m.face_centres()[f], m.cell_centres()[up]));
            }
            let flux = phi[f] * v - gamma[f] * g.lap_coeff[f] * (d[b] - d[o]);
            r[o] += flux;
            r[b] -= flux;
            term = term.max((phi[f] * v).abs());
        } else {
            let i = f - g.n_internal;
            let area = vec3::norm(m.face_area_vectors()[f]);
            r[o] -= gamma[f] * area / g.dn[i] * (d_b[i] - d[o]);
        }
    }
    let worst = (0..n)
        .filter(|&c| !skip[c])
        .fold(0, |a, c| if r[c].abs() > r[a].abs() || skip[a] { c } else { a });
    (r[worst].abs() / term, worst)
}

/// D1: every equation of the step put together anew from the state at its end.
fn residuals(r: &Run, o: &Old, c: Case) -> String {
    let m = r.model.lock().unwrap();
    let f = &r.flow;
    let g = &f.geom;
    let (n, nb, nf) = (g.n_cells(), g.mesh.n_boundary_faces(), g.mesh.n_faces());
    let vol = g.mesh.cell_volumes();
    let (none, rho, phi) = (vec![false; n], [&o.rho[..], &f.rho[..]], &f.phi[..]);
    let slopes = |q: &[f64], b: &[f64]| {
        (c.scheme == Scheme::Limited).then(|| {
            let gr = least_squares(g, q, b);
            let psi = limiter(g, q, b, &gr, Limiter::BarthJespersen);
            gr.iter().zip(psi).map(|(v, p)| vec3::scale(*v, p)).collect::<Vec<_>>()
        })
    };
    let mut out = Vec::new();
    // mass
    let div = divergence(g, phi);
    let big = largest(phi.iter().cloned());
    out.push((
        "mass",
        largest((0..n).map(|c| vol[c] * (rho[1][c] - rho[0][c]) / r.dt + div[c])) / big,
    ));
    // momentum
    let mu: Vec<f64> = m.mu_t_faces().iter().map(|t| MU + t).collect();
    let gp = green_gauss(g, &f.p.values, &f.p.boundary_values(g), 0);
    let ub = f.u.boundary_values(g);
    for k in 0..2 {
        let of = |v: &[Vec3]| v.iter().map(|v| v[k]).collect::<Vec<f64>>();
        let (q0, q1, qb) = (of(&o.u), of(&f.u.values), of(&ub));
        let source: Vec<f64> = gp.iter().map(|g| -g[k]).collect();
        let s = slopes(&q1, &qb);
        let e = left(
            g,
            r.dt,
            rho,
            [&q0, &q1],
            phi,
            s.as_deref(),
            &mu,
            (&q1, &qb),
            &source,
            &none,
        );
        out.push((["u", "v"][k], e.0));
    }
    // energy: total enthalpy, of which the temperature part diffuses; in low_mach the temperature
    let gamma = m.scalar_diffusivity(&vec![MU; nf], PR, m.prandtl_t);
    let tb = f.t.boundary_values(g);
    let gas = c.mode == DensityMode::Compressible;
    let h = |t: &[f64], u: &[Vec3]| -> Vec<f64> {
        t.iter()
            .zip(u)
            .map(|(t, u)| GAS.cp * t + if gas { 0.5 * vec3::dot(*u, *u) } else { 0.0 })
            .collect()
    };
    let (h0, h1, hb) = (h(&o.t, &o.u), h(&f.t.values, &f.u.values), h(&tb, &ub));
    let (d, db) = (h(&f.t.values, &vec![[0.0; 3]; n]), h(&tb, &vec![[0.0; 3]; nb]));
    if gas {
        let source: Vec<f64> = f.p.values.iter().zip(&o.p).map(|(a, b)| (a - b) / r.dt).collect();
        let s = slopes(&h1, &hb);
        let e = left(
            g,
            r.dt,
            rho,
            [&h0, &h1],
            phi,
            s.as_deref(),
            &gamma,
            (&d, &db),
            &source,
            &none,
        );
        out.push(("energy", e.0));
    }
    // k and omega, without the cells at a wall, whose production comes from the law of the wall
    let mut at_wall = vec![false; n];
    for f in SIDES.iter().flat_map(|p| g.mesh.patch(p).unwrap().faces()) {
        at_wall[g.mesh.owner()[f]] = true;
    }
    let (k, w) = (&m.k.field.values, &m.omega.field.values);
    let (kb, wb) = (m.k.field.boundary_values(g), m.omega.field.boundary_values(g));
    let rb: Vec<f64> = {
        let pb = f.p.boundary_values(g);
        (0..nb)
            .map(|i| (if gas { pb[i] } else { f.p_th }) / (GAS.r * tb[i]))
            .collect()
    };
    let own = g.mesh.owner();
    let face = |q: &[f64], b: &dyn Fn(usize) -> f64| -> Vec<f64> {
        (0..nf)
            .map(|f| {
                if f < g.n_internal {
                    g.weights[f] * q[own[f]] + (1.0 - g.weights[f]) * q[g.mesh.neighbour()[f]]
                } else {
                    b(f)
                }
            })
            .collect()
    };
    let rho_f = face(rho[1], &|f| rb[f - g.n_internal]);
    let vf: Vec<f64> = phi.iter().zip(&rho_f).map(|(p, r)| p / r).collect();
    let dil: Vec<f64> = divergence(g, &vf).iter().zip(vol).map(|(d, v)| d / v).collect();
    let gr = velocity_gradients(g, &f.u);
    let s2: Vec<f64> = (0..n)
        .map(|c| (strain_magnitude(&gr[c]).powi(2) - 2.0 / 3.0 * dil[c] * dil[c]).max(0.0))
        .collect();
    let nut: Vec<f64> = (0..n).map(|c| m.mu_t[c] / rho[1][c]).collect();
    let made: Vec<f64> = (0..n).map(|c| limited_production(nut[c] * s2[c], k[c], w[c])).collect();
    let (gk, gw) = (green_gauss(g, k, &kb, 0), green_gauss(g, w, &wb, 0));
    let f1 = m.f1();
    for (name, q0, q1, qb, sigma) in [("k", &o.k, k, &kb, [0.85, 1.0]), ("omega", &o.w, w, &wb, [0.5, 0.856])] {
        let cells: Vec<f64> = (0..n).map(|c| blend_constant(f1[c], sigma) * m.mu_t[c]).collect();
        let gamma: Vec<f64> = face(&cells, &|f| cells[own[f]]).iter().map(|v| v + MU).collect();
        let source: Vec<f64> = (0..n)
            .map(|c| {
                let s = if name == "k" {
                    made[c] - BETA_STAR * k[c] * w[c]
                } else {
                    blend_constant(f1[c], [5.0 / 9.0, 0.44]) * made[c] / nut[c]
                        + (1.0 - f1[c]) * cross_diffusion(gk[c], gw[c], w[c])
                        - blend_constant(f1[c], [0.075, 0.0828]) * w[c] * w[c]
                };
                rho[1][c] * (s - 2.0 / 3.0 * dil[c] * q1[c])
            })
            .collect();
        let e = left(g, r.dt, rho, [q0, q1], phi, None, &gamma, (q1, qb), &source, &at_wall);
        out.push((name, e.0));
    }
    text(&out)
}

const LIMITED: Case = Case {
    mode: DensityMode::Compressible,
    scheme: Scheme::Limited,
    n: 32,
    tol: 1e-11,
    seed: 0.0,
    alpha: 0.9,
    flux_side: false,
    cut: 1,
    laminar: false,
};
const UPWIND: Case = Case {
    scheme: Scheme::Upwind,
    ..LIMITED
};
const SLOW: Case = Case {
    mode: DensityMode::LowMach,
    ..LIMITED
};

fn cases() -> [(&'static str, Case); 3] {
    [("limited", LIMITED), ("upwind", UPWIND), ("low_mach", SLOW)]
}

#[test]
fn d1_what_is_left() {
    for (name, c) in cases() {
        for keep in [false, true] {
            let mut r = start(c, keep);
            for n in 1..=50 {
                let o = old(&r);
                let i = step(&mut r);
                if i.change > c.tol {
                    println!("D1 {name} keep {keep} step {n}: NOT settled, {:.1e}", i.change);
                }
                if [1, 2, 10, 50].contains(&n) {
                    println!(
                        "D1 {name} keep {keep} step {n} ({} passes): {}",
                        i.inner,
                        residuals(&r, &o, c)
                    );
                }
            }
        }
    }
}

#[test]
fn d2_where_they_part() {
    for (name, c) in cases() {
        for m in 1..=6 {
            let (mut a, mut b) = (start(c, false), start(c, true));
            max_inner(&mut a, m);
            max_inner(&mut b, m);
            step(&mut a);
            step(&mut b);
            println!("D2 {name} step 1, {m} passes: {}", text(&apart(&a, &b)));
        }
        let (mut a, mut b) = (start(c, false), start(c, true));
        for n in 1..=50 {
            let before = a.flow.rho.clone();
            step(&mut a);
            step(&mut b);
            if n <= 5 || n % 10 == 0 {
                let drho = largest(before.iter().zip(&a.flow.rho).map(|(x, y)| y / x - 1.0));
                println!(
                    "D2 {name} step {n}: walls {:?}; density of a cell changes by {drho:.1e}; {}",
                    walls_apart(&a, &b),
                    text(&apart(&a, &b))
                );
            }
        }
    }
}

#[test]
fn d3_a_tighter_tolerance() {
    for (name, c) in cases() {
        for n in [1, 2, 5, 10, 30] {
            for tol in [1e-8, 1e-11, 1e-13] {
                // the same start for both: the steps before with `net`, to 1e-11
                let fork = |keep: bool| {
                    let mut r = start(c, false);
                    for _ in 1..n {
                        step(&mut r);
                    }
                    r.flow.settings.keep_diagonal = keep;
                    r.flow.settings.transient.as_mut().unwrap().tol = tol;
                    let i = step(&mut r);
                    (r, i)
                };
                let ((a, i), (b, j)) = (fork(false), fork(true));
                println!(
                    "D3 {name} one step, number {n}, tolerance {tol:.0e} (ends {:.1e}, {:.1e}): walls {:?}; {}",
                    i.change,
                    j.change,
                    walls_apart(&a, &b),
                    text(&apart(&a, &b))
                );
            }
        }
    }
}

fn fifty(c: Case, keep: bool) -> Run {
    let mut r = start(c, keep);
    for n in 1..=50 * c.n / 32 * c.cut {
        let i = step(&mut r);
        if i.change > c.tol {
            println!("   n {} keep {keep} step {n}: NOT settled, {:.1e}", c.n, i.change);
        }
    }
    r
}

#[test]
fn d4_a_disturbed_start() {
    for (name, c) in cases() {
        for keep in [false, true] {
            let a = fifty(c, keep);
            for seed in [1e-13, 1e-9] {
                let b = fifty(Case { seed, ..c }, keep);
                println!(
                    "D4 {name} keep {keep} disturbed {seed:.0e}: walls {:?}; {}",
                    walls_apart(&a, &b),
                    text(&apart(&a, &b))
                );
            }
        }
    }
}

/// D5 in a process of its own: it sets the switch of the trial.
#[test]
fn d5_kept_with_the_face_flux_of_net() {
    for (name, c) in cases() {
        std::env::remove_var("FLUX_NET");
        let a = fifty(c, false);
        let b = fifty(c, true);
        std::env::set_var("FLUX_NET", "1");
        let t = fifty(c, true);
        println!("D5 {name} net against kept: walls {:?}", walls_apart(&a, &b));
        println!(
            "D5 {name} net against kept with the flux of net: walls {:?}; {}",
            walls_apart(&a, &t),
            text(&apart(&a, &t))
        );
    }
}

#[test]
fn d6_finer_meshes() {
    let top = std::env::var("TOP").ok().and_then(|v| v.parse().ok()).unwrap_or(128);
    for (name, c) in cases() {
        for n in [16, 32, 64, 128].into_iter().filter(|n| *n <= top) {
            let c = Case { n, ..c };
            let (a, b) = (fifty(c, false), fifty(c, true));
            let total = |r: &Run| {
                let w = walls(r);
                let by = 0.384 / n as f64;
                let x = w[0].iter().step_by(2).sum::<f64>() * by;
                [x, w[1].iter().sum::<f64>() * by]
            };
            println!(
                "D6 {name} {n} cells: walls {:?}; force along x and heat: net {:?}, kept {:?}",
                walls_apart(&a, &b),
                total(&a),
                total(&b)
            );
        }
    }
}

#[test]
fn d7_the_side_of_the_old_pressure() {
    for (name, c) in cases().into_iter().take(2) {
        let c = Case { flux_side: true, ..c };
        for keep in [false, true] {
            let mut r = start(c, keep);
            for n in 1..=50 {
                let o = old(&r);
                let i = step(&mut r);
                if i.change > c.tol {
                    println!("D7 {name} keep {keep} step {n}: NOT settled, {:.1e}", i.change);
                }
                if [1, 2, 10, 20, 50].contains(&n) {
                    println!(
                        "D7 {name} keep {keep} step {n} ({} passes): {}",
                        i.inner,
                        residuals(&r, &o, c)
                    );
                }
            }
        }
        let (a, b) = (fifty(c, false), fifty(c, true));
        println!(
            "D7b {name} net against kept, both flux: walls {:?}; {}",
            walls_apart(&a, &b),
            text(&apart(&a, &b))
        );
        let b = fifty(Case { flux_side: false, ..c }, false);
        println!(
            "D7b {name} flux against predicted, net: walls {:?}; {}",
            walls_apart(&a, &b),
            text(&apart(&a, &b))
        );
    }
}

#[test]
fn d8_d9_the_relaxation_inside_a_step() {
    for (name, c) in cases() {
        for laminar in [false, true] {
            // the answers of one alpha_u with the step before, twice as long
            let mut before: Vec<Option<Run>> = vec![None, None, None];
            for cut in [1, 2, 4, 8] {
                let now: Vec<Run> = [1.0, 0.9, 0.7]
                    .into_iter()
                    .map(|alpha| {
                        fifty(
                            Case {
                                alpha,
                                cut,
                                laminar,
                                ..c
                            },
                            false,
                        )
                    })
                    .collect();
                for (i, alpha) in [(1, 0.9), (2, 0.7)] {
                    println!(
                        "D8 {name} laminar {laminar} step over {cut}: alpha_u {alpha} against 1.0: walls {:?}; {}",
                        walls_apart(&now[0], &now[i]),
                        text(&apart(&now[0], &now[i]))
                    );
                }
                for (i, alpha) in [(0, 1.0), (1, 0.9), (2, 0.7)] {
                    if let Some(b) = &before[i] {
                        println!(
                            "D9 {name} laminar {laminar} alpha_u {alpha} step over {cut} against twice as long: walls {:?}",
                            walls_apart(&now[i], b)
                        );
                    }
                }
                before = now.into_iter().map(Some).collect();
            }
        }
    }
}

#[test]
fn d8b_the_relaxation_on_other_meshes() {
    for (name, c) in cases() {
        for laminar in [false, true] {
            for n in [16, 64, 128] {
                let run = |alpha| fifty(Case { alpha, laminar, n, ..c }, false);
                let (a, b) = (run(1.0), run(0.9));
                println!(
                    "D8b {name} laminar {laminar} {n} cells: alpha_u 0.9 against 1.0: walls {:?}; {}",
                    walls_apart(&a, &b),
                    text(&apart(&a, &b))
                );
            }
        }
    }
}

/// D10: loss of total pressure (Pa), wall heat (W per metre of depth), gas that flows back (kg/s), worst open mass of a cell over
/// the flow, iterations, last change of the speed.
fn widening(fine: usize, turbulent: bool, flux_side: bool) -> [f64; 6] {
    let (nx, ny) = (100 * fine, 20 * fine);
    let g = Arc::new(FvGeometry::new(Arc::new(box_2d(nx, ny, 1.0, 0.1, false, false).unwrap())).unwrap());
    let mu = if turbulent { MU } else { 0.02 };
    let mut u = VectorField::uniform("U", &g, [0.0; 3]);
    let mut t = ScalarField::uniform("T", &g, T0);
    let mut p = ScalarField::uniform("p", &g, P0);
    let enters: Vec<Vec3> = (g.mesh.patch("xmin").unwrap().faces())
        .map(|f| [if g.mesh.face_centres()[f][1] < 0.05 { 50.0 } else { 0.0 }, 0.0, 0.0])
        .collect();
    u.set_bc(&g, "xmin", Box::new(FixedValue(Profile::PerFace(enters))))
        .unwrap();
    t.set_bc(&g, "xmin", Box::new(FixedValue::scalar(T0))).unwrap();
    for w in ["ymin", "ymax"] {
        u.set_bc(&g, w, Box::new(FixedValue::vector([0.0; 3]))).unwrap();
        t.set_bc(&g, w, Box::new(FixedValue::scalar(360.0))).unwrap();
    }
    p.set_bc(&g, "xmax", Box::new(FixedValue::scalar(P0))).unwrap();
    let mut s = VdSettings::new(
        GAS,
        Property::Constant(mu),
        Property::Constant(mu * GAS.cp / PR),
        Coupling::Simple,
    );
    s.mode = DensityMode::Compressible;
    s.reference_pressure = P0;
    s.component_diag_correction = true;
    s.linear_upwind_limiter = Some(Limiter::BarthJespersen);
    s.pressure_upwind_of_flux = flux_side;
    let mut flow = VarDensitySolver::new(g.clone(), u, p, t, s).unwrap();
    let model = Arc::new(Mutex::new(
        VarDensitySst::with_walls(g.clone(), &["ymin", "ymax"], 9.4, 2000.0).unwrap(),
    ));
    if turbulent {
        {
            let mut m = model.lock().unwrap();
            m.k.field.set_bc(&g, "xmin", Box::new(FixedValue::scalar(9.4))).unwrap();
            m.omega
                .field
                .set_bc(&g, "xmin", Box::new(FixedValue::scalar(2000.0)))
                .unwrap();
        }
        flow.closure = Some(model.clone());
    }
    let (mut passes, mut change) = (0, f64::INFINITY);
    while passes < 6000 && change > 1e-9 {
        change = flow.iterate().max_du;
        passes += 1;
        if !change.is_finite() {
            return [f64::NAN, f64::NAN, f64::NAN, f64::NAN, passes as f64, change];
        }
    }
    let m = model.lock().unwrap();
    let (ub, tb, pb) = (
        flow.u.boundary_values(&g),
        flow.t.boundary_values(&g),
        flow.p.boundary_values(&g),
    );
    let sf = g.mesh.face_area_vectors();
    // mean total pressure of a side, weighted with the flow
    let total = |side: &str| {
        let (mut a, mut b) = (0.0, 0.0);
        for f in g.mesh.patch(side).unwrap().faces() {
            let i = f - g.n_internal;
            let rho = pb[i] / (GAS.r * tb[i]);
            a += flow.phi[f] * (pb[i] - P0 + 0.5 * rho * vec3::dot(ub[i], ub[i]));
            b += flow.phi[f];
        }
        (a / b, b.abs())
    };
    let ((inlet, mass), (outlet, _)) = (total("xmin"), total("xmax"));
    let gamma = m.scalar_diffusivity(&vec![mu; g.mesh.n_faces()], PR, m.prandtl_t);
    let heat: f64 = (["ymin", "ymax"].iter())
        .flat_map(|w| g.mesh.patch(w).unwrap().faces())
        .map(|f| {
            let i = f - g.n_internal;
            GAS.cp * gamma[f] * (tb[i] - flow.t.values[g.mesh.owner()[f]]) / g.dn[i] * vec3::norm(sf[f])
        })
        .sum();
    // through the section at x = 0.1 m, against the flow
    let back: f64 = (0..g.n_internal)
        .filter(|&f| sf[f][0].abs() > 0.5 * vec3::norm(sf[f]) && (g.mesh.face_centres()[f][0] - 0.1).abs() < 1e-6)
        .map(|f| (-flow.phi[f] * sf[f][0].signum()).max(0.0))
        .sum();
    let open = largest(divergence(&g, &flow.phi)) / mass;
    [inlet - outlet, heat, back, open, passes as f64, change]
}

#[test]
fn d10_a_sudden_widening() {
    for turbulent in [false, true] {
        for fine in [1, 2] {
            let (a, b) = (widening(fine, turbulent, false), widening(fine, turbulent, true));
            println!(
                "D10 turbulent {turbulent} mesh {fine} predicted: loss, heat, back, open, iterations, change {a:?}"
            );
            println!(
                "D10 turbulent {turbulent} mesh {fine} flux:      loss, heat, back, open, iterations, change {b:?}"
            );
            println!(
                "D10 turbulent {turbulent} mesh {fine} apart: loss {:.2e}, heat {:.2e}, back {:.2e}",
                b[0] / a[0] - 1.0,
                b[1] / a[1] - 1.0,
                b[2] / a[2] - 1.0
            );
        }
    }
}
