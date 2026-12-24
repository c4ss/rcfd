//! ADR 1502, F-1395: why the LES of decaying isotropic turbulence loses energy too fast. The developed-start 64^3 case of
//! `f1218_decaying_hit_causes.rs` (ADR 1486, condition D), with one thing switched at a time: the viscosity law, the model
//! itself, the convection scheme, the coupling, the preparation of the start, the box. Units cm and s.

mod common;

use common::sgs::ctx;
use rcfd_core::rng::Rng;
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::ddt::TimeScheme;
use rcfd_fv::pimple::{transposed_stress_source, PimpleSettings, PimpleSolver};
use rcfd_fv::{FvGeometry, ScalarField, VectorField};
use rcfd_mesh::gen::{box_mesh, Grading};
use rcfd_turb::eddy::effective_viscosity;
use rcfd_turb::les::velocity_gradients;
use rcfd_turb::{create_model, TurbulenceModel};
use std::collections::BTreeMap;
use std::f64::consts::PI;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Instant;

/// Lowest wavenumber 2 pi / L of the box of ADR 1182, cm^-1.
const K0: f64 = 0.1;
/// Grid mesh M (cm) and speed U0 (cm/s) of HOM00, AGARD AR-345 p. 59.
const M_GRID: f64 = 5.08;
const U0: f64 = 1000.0;
/// nu = U0 M / R_M with R_M = 34 000 (AR-345 p. 59), cm^2/s.
const NU: f64 = U0 * M_GRID / 34_000.0;
/// One unit of tU0/M.
const UNIT: f64 = M_GRID / U0;
/// Shells of the 32^3 mesh, and of every resolved energy.
const SHELLS: usize = 15;
/// Units of tU0/M from 42 to 98 and to 171.
const STATIONS: [usize; 2] = [56, 129];
const COMPARED: [usize; 5] = [2, 3, 4, 5, 7];
const SEEDS: [u64; 8] = [207, 208, 209, 210, 211, 212, 213, 214];
/// Two turnover times 1/sqrt(k^3 E) at k = 0.5 cm^-1, in units of tU0/M (ADR 1486 D2).
const PREP: usize = 52;
/// Two-sided 95 % point of Student's distribution, 7 degrees of freedom.
const T7: f64 = 2.365;

type C = (f64, f64);
type Modes = [Vec<C>; 3];

/// Comte-Bellot and Corrsin (J.F.M. 1971) Table 3, from AGARD HOM00 `Hom00.dat`: k in cm^-1.
const K_DATA: [f64; 20] = [
    0.15, 0.2, 0.25, 0.3, 0.4, 0.5, 0.7, 1.0, 1.5, 2.0, 2.5, 3.0, 4.0, 6.0, 8.0, 10.0, 12.5, 15.0, 17.5, 20.0,
];
/// E(k) in cm^3/s^2 at tU0/M = 42, 98, 171; NaN where the table has no value.
const E_DATA: [[f64; 20]; 3] = [
    [
        f64::NAN,
        129.0,
        230.0,
        322.0,
        435.0,
        457.0,
        380.0,
        270.0,
        168.0,
        120.0,
        89.0,
        70.3,
        47.0,
        24.7,
        12.6,
        7.42,
        3.96,
        2.33,
        1.34,
        0.80,
    ],
    [
        f64::NAN,
        106.0,
        196.0,
        195.0,
        202.0,
        168.0,
        127.0,
        79.2,
        47.8,
        34.6,
        28.6,
        23.1,
        14.3,
        5.95,
        2.23,
        0.900,
        0.363,
        0.162,
        0.0660,
        0.0330,
    ],
    [
        49.7,
        92.0,
        120.0,
        125.0,
        98.0,
        81.5,
        60.2,
        39.4,
        24.1,
        16.5,
        12.5,
        9.12,
        5.62,
        1.69,
        0.520,
        0.161,
        0.0520,
        0.0141,
        f64::NAN,
        f64::NAN,
    ],
];

/// Published E at station `t` (0: 42, 1: 98, 2: 171) and wavenumber `k`: the value at a measured point, log-log linear
/// between measured points, `k^4` below the lowest one.
fn e_cbc(t: usize, k: f64) -> f64 {
    let pts: Vec<(f64, f64)> = K_DATA
        .iter()
        .zip(&E_DATA[t])
        .filter(|(_, e)| e.is_finite())
        .map(|(&k, &e)| (k, e))
        .collect();
    if let Some(&(_, e)) = pts.iter().find(|(kp, _)| (kp - k).abs() < 1e-9) {
        return e;
    }
    if k < pts[0].0 {
        return pts[0].1 * (k / pts[0].0).powi(4);
    }
    let w = pts
        .windows(2)
        .find(|w| w[0].0 <= k && k <= w[1].0)
        .expect("k inside the table");
    let s = (w[1].1 / w[0].1).ln() / (w[1].0 / w[0].0).ln();
    w[0].1 * (k / w[0].0).powf(s)
}

fn m2(m: [i64; 3]) -> i64 {
    m[0] * m[0] + m[1] * m[1] + m[2] * m[2]
}

/// Shell of a mode: `n - 1/2 <= |m| < n + 1/2`.
fn shell(m: [i64; 3]) -> usize {
    (m2(m) as f64).sqrt().round() as usize
}

/// Wave vectors of an `n`^3 list in its storage order.
fn wave_vectors(n: usize) -> Vec<[i64; 3]> {
    let f = |i: usize| if i <= n / 2 { i as i64 } else { i as i64 - n as i64 };
    (0..n * n * n)
        .map(|p| [f(p / (n * n)), f((p / n) % n), f(p % n)])
        .collect()
}

fn index(n: usize, m: [i64; 3]) -> usize {
    let g = |c: i64| c.rem_euclid(n as i64) as usize;
    (g(m[0]) * n + g(m[1])) * n + g(m[2])
}

/// A mesh with its transform tables.
struct Grid {
    n: usize,
    /// Box side over that of ADR 1182 (1 or 2).
    b: usize,
    /// Lowest wavenumber, `K0 / b`.
    k0: f64,
    /// Highest shell that holds energy at the start.
    top: usize,
    geom: Arc<FvGeometry>,
    /// Grid index of every cell.
    cell: Vec<usize>,
    m: Vec<[i64; 3]>,
}

/// The grids 32^3 and 64^3 in the box of ADR 1182, and 64^3 in twice that box.
fn grid(n: usize, b: usize) -> &'static Grid {
    static G: [OnceLock<Grid>; 3] = [OnceLock::new(), OnceLock::new(), OnceLock::new()];
    let slot = match (n, b) {
        (32, 1) => 0,
        (64, 1) => 1,
        (64, 2) => 2,
        _ => unreachable!(),
    };
    G[slot].get_or_init(|| {
        let k0 = K0 / b as f64;
        let l = 2.0 * PI / k0;
        let mut mesh = box_mesh([n; 3], [l; 3], [Grading::Uniform; 3]).unwrap();
        for (a, b) in [("xmin", "xmax"), ("ymin", "ymax"), ("zmin", "zmax")] {
            mesh.set_periodic(a, b).unwrap();
            mesh.set_periodic(b, a).unwrap();
        }
        let geom = Arc::new(FvGeometry::new(Arc::new(mesh)).unwrap());
        let dx = l / n as f64;
        let cell = geom
            .mesh
            .cell_centres()
            .iter()
            .map(|c| index(n, [0, 1, 2].map(|d| (c[d] / dx).floor() as i64)))
            .collect();
        Grid {
            n,
            b,
            k0,
            top: n / 2 - 1,
            geom,
            cell,
            m: wave_vectors(n),
        }
    })
}

/// In-place separable 3D DFT, `sum_p a_p exp(sign 2 pi i m.p / n)`, unscaled.
fn dft3(a: &mut [C], n: usize, sign: f64) {
    let w: Vec<C> = (0..n)
        .map(|p| {
            let t = 2.0 * PI * p as f64 / n as f64;
            (t.cos(), sign * t.sin())
        })
        .collect();
    let mut line = vec![(0.0, 0.0); n];
    for stride in [n * n, n, 1] {
        for start in (0..n * n * n).filter(|p| (p / stride) % n == 0) {
            for (q, v) in line.iter_mut().enumerate() {
                *v = a[start + q * stride];
            }
            for q in 0..n {
                let mut s = (0.0, 0.0);
                for (p, v) in line.iter().enumerate() {
                    let t = w[(p * q) % n];
                    s.0 += v.0 * t.0 - v.1 * t.1;
                    s.1 += v.0 * t.1 + v.1 * t.0;
                }
                a[start + q * stride] = s;
            }
        }
    }
}

/// `v` made normal to the wave vector `m`.
fn normal(m: [i64; 3], mut v: [C; 3]) -> [C; 3] {
    let mm = m2(m) as f64;
    let d = (
        (0..3).map(|c| m[c] as f64 * v[c].0).sum::<f64>() / mm,
        (0..3).map(|c| m[c] as f64 * v[c].1).sum::<f64>() / mm,
    );
    for c in 0..3 {
        v[c].0 -= m[c] as f64 * d.0;
        v[c].1 -= m[c] as f64 * d.1;
    }
    v
}

/// Shell spectrum `E(n k0)`, n = 0..=top, of Fourier coefficients.
fn shells(g: &Grid, u: &Modes) -> Vec<f64> {
    let mut e = vec![0.0; g.top + 1];
    for (p, &m) in g.m.iter().enumerate() {
        if let Some(e) = e.get_mut(shell(m)) {
            *e += (0..3)
                .map(|c| 0.5 * (u[c][p].0 * u[c][p].0 + u[c][p].1 * u[c][p].1))
                .sum::<f64>()
                / g.k0;
        }
    }
    e
}

/// Every shell scaled to the tU0/M = 42 data; the modes outside the shells set to zero.
fn scale_to_data(g: &Grid, u: &mut Modes) {
    let e = shells(g, u);
    for (p, &m) in g.m.iter().enumerate() {
        let n = shell(m);
        let f = if (1..=g.top).contains(&n) {
            (e_cbc(0, n as f64 * g.k0) / e[n]).sqrt()
        } else {
            0.0
        };
        for uc in u.iter_mut() {
            uc[p] = (uc[p].0 * f, uc[p].1 * f);
        }
    }
}

/// The random-phase start of ADR 1182. The modes of the 32^3 list come first, so that a seed gives the same shells 1 to 15 on
/// both meshes; the modes of the shells above follow (ADR 1486 D1).
fn random_modes(g: &Grid, seed: u64) -> Modes {
    let n3 = g.n * g.n * g.n;
    let mut rng = Rng::new(seed);
    let mut u = [vec![(0.0, 0.0); n3], vec![(0.0, 0.0); n3], vec![(0.0, 0.0); n3]];
    let mut draw = |list: &[[i64; 3]], lo: usize, hi: usize| {
        for &m in list {
            let first = m.iter().find(|&&c| c != 0).copied().unwrap_or(0);
            if first <= 0 || !(lo..=hi).contains(&shell(m)) {
                continue;
            }
            let v = normal(m, [(); 3].map(|_| (rng.range(-1.0, 1.0), rng.range(-1.0, 1.0))));
            let (p, neg) = (index(g.n, m), index(g.n, m.map(|c| -c)));
            for c in 0..3 {
                u[c][p] = v[c];
                u[c][neg] = (v[c].0, -v[c].1);
            }
        }
    };
    draw(&wave_vectors(32), 1, SHELLS);
    draw(&g.m, SHELLS + 1, g.top);
    scale_to_data(g, &mut u);
    u
}

/// Cell field of Fourier coefficients.
fn field(g: &Grid, mut u: Modes) -> VectorField {
    for uc in u.iter_mut() {
        dft3(uc, g.n, 1.0);
    }
    let mut f = VectorField::from_fn("U", &g.geom, |_| [0.0; 3]);
    for (v, &p) in f.values.iter_mut().zip(&g.cell) {
        *v = [u[0][p].0, u[1][p].0, u[2][p].0];
    }
    f
}

/// Forward DFT coefficients of the cell values.
fn coefficients(g: &Grid, u: &VectorField) -> Modes {
    let n3 = g.n * g.n * g.n;
    [0, 1, 2].map(|c| {
        let mut a = vec![(0.0, 0.0); n3];
        for (v, &p) in u.values.iter().zip(&g.cell) {
            a[p] = (v[c], 0.0);
        }
        dft3(&mut a, g.n, -1.0);
        a.iter().map(|v| (v.0 / n3 as f64, v.1 / n3 as f64)).collect()
    })
}

fn spectrum(g: &Grid, u: &VectorField) -> Vec<f64> {
    shells(g, &coefficients(g, u))
}

fn solver(g: &Grid, u: VectorField, p: Vec<f64>, c: Cond) -> PimpleSolver {
    let mut pf = ScalarField::from_fn("p", &g.geom, |_| 0.0);
    pf.values = p;
    let mut st = PimpleSettings::piso(NU);
    st.convection = ConvScheme::Central;
    st.time_scheme = TimeScheme::Bdf2;
    st.full_viscous_stress = true;
    match c {
        Cond::Quick => st.convection = ConvScheme::Quick,
        Cond::CentralImplicit => st.central_implicit = true,
        Cond::NoDdtCorrection => st.ddt_correction = false,
        _ => {}
    }
    PimpleSolver::new(g.geom.clone(), u, pf, st)
}

fn smagorinsky(g: &Grid) -> Box<dyn TurbulenceModel> {
    create_model("smagorinsky", &ctx(&g.geom, NU, &[])).unwrap()
}

/// Conditions that decay from the start of condition D (ADR 1502).
#[derive(Clone, Copy, PartialEq, Debug)]
enum Cond {
    Base,
    MeyersSagaut,
    NoModel,
    Quick,
    CentralImplicit,
    NoDdtCorrection,
}

/// Lilly's constant for a Kolmogorov constant of 1.5: Meyers and Sagaut, J. Fluid Mech. 569 (2006) 287, Eq. (2.8), p. 292.
fn cs_lilly() -> f64 {
    (2.0 / (3.0 * 1.5_f64)).powf(0.75) / PI
}

/// The subgrid viscosity at a finite Reynolds number, from that of [`cs_lilly`]: the same paper, Eq. (2.29), p. 298.
fn meyers_sagaut(nu_lilly: f64, nu: f64) -> f64 {
    nu_lilly.hypot(nu) - nu
}

/// The subgrid part of a condition: gives the face viscosity of a state.
struct Closure {
    c: Cond,
    m: Box<dyn TurbulenceModel>,
}

impl Closure {
    fn new(g: &Grid, c: Cond) -> Self {
        let mut m = smagorinsky(g);
        if c == Cond::MeyersSagaut {
            m.set_coefficient("cs", cs_lilly()).unwrap();
        }
        Closure { c, m }
    }

    fn nu_face(&mut self, g: &Grid, u: &VectorField, phi: &[f64]) -> Vec<f64> {
        if self.c == Cond::NoModel {
            return vec![NU; g.geom.mesh.n_faces()];
        }
        self.m.update(u, phi);
        if self.c == Cond::MeyersSagaut {
            let nut: Vec<f64> = self.m.nut().iter().map(|&v| meyers_sagaut(v, NU)).collect();
            return effective_viscosity(&g.geom, NU, &nut, &[]);
        }
        self.m.nu_face()
    }
}

/// One step, the face viscosity set before it; the largest Courant number.
fn step(g: &Grid, s: &mut PimpleSolver, m: &mut Closure, dt: f64) -> f64 {
    s.nu_face = Some(m.nu_face(g, &s.u, &s.phi));
    s.step(dt).courant
}

/// Visit the faces: `(face, own cell, other cell, |S|/d, weight of the own cell, both sides)`. An internal face is visited once
/// for both of its cells, a periodic face once from each side, as its two halves can have different viscosities.
fn half_faces(g: &FvGeometry, mut visit: impl FnMut(usize, usize, usize, f64, f64, bool)) {
    let mesh = &g.mesh;
    let (own, nei, sf) = (mesh.owner(), mesh.neighbour(), mesh.face_area_vectors());
    let area = |f: usize| sf[f].iter().map(|v| v * v).sum::<f64>().sqrt();
    for f in 0..g.n_internal {
        visit(f, own[f], nei[f], g.lap_coeff[f], g.weights[f], true);
    }
    for (pi, patch) in mesh.patches().iter().enumerate() {
        let map = g.periodic_partner[pi].as_ref().expect("a periodic box");
        for (i, f) in patch.faces().enumerate() {
            let (a, b) = (g.dn[f - g.n_internal], g.dn[map[i] - g.n_internal]);
            visit(f, own[f], own[map[i]], area(f) / (a + b), b / (a + b), false);
        }
    }
}

/// Work of the discrete viscous term against the flow, per mass, from the faces: (molecular, model) (ADR 1502 D2).
fn viscous_work(g: &Grid, u: &VectorField, nu_face: &[f64]) -> (f64, f64) {
    let grad = velocity_gradients(&g.geom, u);
    let sf = g.geom.mesh.face_area_vectors();
    let (mut mol, mut model) = (0.0, 0.0);
    half_faces(&g.geom, |f, o, q, coeff, w, both| {
        let mut work = 0.0;
        for i in 0..3 {
            let transposed: f64 = (0..3)
                .map(|j| (w * grad[o][j][i] + (1.0 - w) * grad[q][j][i]) * sf[f][j])
                .sum();
            let flux = coeff * (u.values[q][i] - u.values[o][i]) + transposed;
            work += flux * (if both { u.values[q][i] } else { 0.0 } - u.values[o][i]);
        }
        mol += NU * work;
        model += (nu_face[f] - NU) * work;
    });
    let v = g.geom.mesh.total_volume();
    (mol / v, model / v)
}

/// The discrete viscous acceleration of every cell.
fn viscous_acceleration(g: &Grid, u: &VectorField, nu_face: &[f64]) -> VectorField {
    let mut a = u.clone();
    a.values = transposed_stress_source(&g.geom, u, nu_face);
    let vol = g.geom.mesh.cell_volumes();
    half_faces(&g.geom, |f, o, q, coeff, _, both| {
        for i in 0..3 {
            let flux = nu_face[f] * coeff * (u.values[q][i] - u.values[o][i]);
            a.values[o][i] += flux / vol[o];
            if both {
                a.values[q][i] -= flux / vol[q];
            }
        }
    });
    a
}

/// Loss of energy of every shell to the viscous term, per mass and time; all modes of the mesh.
fn shell_losses(g: &Grid, u: &VectorField, nu_face: &[f64]) -> Vec<f64> {
    let (uh, ah) = (
        coefficients(g, u),
        coefficients(g, &viscous_acceleration(g, u, nu_face)),
    );
    let mut d = vec![0.0; 2 * g.n];
    for (p, &m) in g.m.iter().enumerate() {
        d[shell(m)] -= (0..3)
            .map(|c| uh[c][p].0 * ah[c][p].0 + uh[c][p].1 * ah[c][p].1)
            .sum::<f64>();
    }
    d
}

/// Skewness of the velocity increment over one cell along its own direction, mean of the three directions.
fn skewness(g: &Grid, u: &VectorField) -> f64 {
    let mut a = vec![[0.0; 3]; g.cell.len()];
    for (v, &p) in u.values.iter().zip(&g.cell) {
        a[p] = *v;
    }
    let n = g.n;
    (0..3)
        .map(|d| {
            let (mut s2, mut s3) = (0.0, 0.0);
            for p in 0..a.len() {
                let mut i = [(p / (n * n)) as i64, ((p / n) % n) as i64, (p % n) as i64];
                i[d] += 1;
                let du = a[index(n, i)][d] - a[p][d];
                s2 += du * du;
                s3 += du * du * du;
            }
            let c = a.len() as f64;
            (s3 / c) / (s2 / c).powf(1.5)
        })
        .sum::<f64>()
        / 3.0
}

/// The modes of a field made normal to their wave vectors, every shell scaled to the tU0/M = 42 data.
fn reset_spectrum(g: &Grid, u: &VectorField) -> VectorField {
    let mut a = coefficients(g, u);
    for (q, &w) in g.m.iter().enumerate() {
        if m2(w) > 0 {
            let v = normal(w, [a[0][q], a[1][q], a[2][q]]);
            for c in 0..3 {
                a[c][q] = v[c];
            }
        }
    }
    scale_to_data(g, &mut a);
    field(g, a)
}

/// The start of ADR 1486 D2: random phases, then `PREP` units of LES with the spectrum held after every step.
fn held_start(g: &Grid, seed: u64, sub: usize) -> VectorField {
    let mut u = field(g, random_modes(g, seed));
    let mut p = vec![0.0; g.cell.len()];
    let mut m = Closure::new(g, Cond::Base);
    for _ in 0..PREP * sub {
        let mut s = solver(g, u, p, Cond::Base);
        step(g, &mut s, &mut m, UNIT / sub as f64);
        u = reset_spectrum(g, &s.u);
        p = s.p.values;
    }
    u
}

/// The other preparation (condition R): the same time of free decay, then the spectrum set once.
fn free_start(g: &Grid, seed: u64, sub: usize) -> VectorField {
    let mut s = solver(g, field(g, random_modes(g, seed)), vec![0.0; g.cell.len()], Cond::Base);
    let mut m = Closure::new(g, Cond::Base);
    for _ in 0..PREP * sub {
        step(g, &mut s, &mut m, UNIT / sub as f64);
    }
    reset_spectrum(g, &s.u)
}

/// The larger of two values; one that is not a number counts as infinite.
fn worst(a: f64, b: f64) -> f64 {
    if b.is_nan() {
        f64::INFINITY
    } else {
        a.max(b)
    }
}

/// Largest relative difference of a start's shell spectrum from the tU0/M = 42 data (S1).
fn off_data(g: &Grid, a: &Modes) -> f64 {
    let e = shells(g, a);
    (1..=g.top)
        .map(|n| (e[n] / e_cbc(0, n as f64 * g.k0) - 1.0).abs())
        .fold(0.0, worst)
}

/// One decay from tU0/M = 42 to 171.
struct Decay {
    /// Ten points (98 first) and the energies of k <= 1.55 cm^-1 at 98 and 171, relative differences from the data.
    diff: Vec<f64>,
    /// E over the data at 171, k = 3.0 cm^-1 (64^3, single box).
    high: f64,
    /// At 98 and 171: loss of K, molecular part, model part (ADR 1502 D2).
    budget: [[f64; 3]; 2],
    /// At 98 and 171, by shell 1 to 15: loss of energy, and its part taken by the viscous term (ADR 1502 D3).
    by_shell: [Vec<[f64; 2]>; 2],
}

fn mean_energy(u: &VectorField) -> f64 {
    u.values
        .iter()
        .map(|v| 0.5 * (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]))
        .sum::<f64>()
        / u.values.len() as f64
}

fn decay(name: &str, g: &Grid, seed: u64, sub: usize, c: Cond, start: &VectorField) -> Decay {
    let (t0, dt) = (Instant::now(), UNIT / sub as f64);
    let s1 = off_data(g, &coefficients(g, start));
    assert!(s1 <= 1e-12, "S1 {s1:.3e}");
    let mut s = solver(g, start.clone(), vec![0.0; g.cell.len()], c);
    let mut m = Closure::new(g, c);
    let shells_too = matches!(c, Cond::Base | Cond::NoModel);
    let (k_start, e_start) = (mean_energy(start), spectrum(g, start));
    let nu0 = m.nu_face(g, &s.u, &s.phi);
    let mut work = viscous_work(g, start, &nu0);
    let mut lost = shells_too.then(|| shell_losses(g, start, &nu0));
    let (mut sum, mut shell_sum, mut since) = ((0.0, 0.0), vec![0.0; 2 * g.n], 0);
    let mut spectra = [Vec::new(), Vec::new()];
    let mut budget = [[0.0; 3]; 2];
    let mut by_shell = [Vec::new(), Vec::new()];
    let mut co = 0.0_f64;
    for k in 1..=STATIONS[1] * sub {
        co = co.max(step(g, &mut s, &mut m, dt));
        let nu_face = s.nu_face.clone().unwrap();
        let w = viscous_work(g, &s.u, &nu_face);
        sum.0 += 0.5 * dt * (work.0 + w.0);
        sum.1 += 0.5 * dt * (work.1 + w.1);
        work = w;
        since += 1;
        let at = STATIONS.iter().position(|&n| n * sub == k);
        if let Some(old) = lost.as_mut().filter(|_| since == 8 || at.is_some()) {
            let new = shell_losses(g, &s.u, &nu_face);
            for ((t, a), b) in shell_sum.iter_mut().zip(old.iter()).zip(&new) {
                *t += 0.5 * dt * since as f64 * (a + b);
            }
            *old = new;
            since = 0;
        }
        if let Some(i) = at {
            spectra[i] = spectrum(g, &s.u);
            budget[i] = [k_start - mean_energy(&s.u), sum.0, sum.1];
            by_shell[i] = (1..=SHELLS)
                .map(|n| [(e_start[n] - spectra[i][n]) * g.k0, shell_sum[n]])
                .collect();
        }
    }
    assert!(s.u.values.iter().all(|v| v.iter().all(|x| x.is_finite())));
    let data = |i: usize, n: usize| e_cbc(i + 1, n as f64 * g.k0);
    let band = SHELLS * g.b;
    let energy =
        |i: usize| spectra[i][1..=band].iter().sum::<f64>() / (1..=band).map(|n| data(i, n)).sum::<f64>() - 1.0;
    let diff: Vec<f64> = (0..2)
        .flat_map(|i| COMPARED.map(|n| (i, n * g.b)))
        .map(|(i, n)| spectra[i][n] / data(i, n) - 1.0)
        .chain((0..2).map(energy))
        .collect();
    println!(
        "RUN {name} seed {seed} courant {co:.3} skewness {:+.4} seconds {:.0} diff {diff:.4?} budget {budget:.3?}\n  98 {:.3?}\n  171 {:.3?}",
        skewness(g, start),
        t0.elapsed().as_secs_f64(),
        &spectra[0][1..],
        &spectra[1][1..]
    );
    let high = spectra[1].get(30).map_or(0.0, |e| e / data(1, 30));
    Decay {
        diff,
        high,
        budget,
        by_shell,
    }
}

/// `F1395_JOBS` seeds at a time (default 2); every result by condition, in the order of the seeds.
fn ensemble(one: impl Fn(u64) -> Vec<(&'static str, Decay)> + Sync) -> BTreeMap<&'static str, Vec<Decay>> {
    let jobs = std::env::var("F1395_JOBS").map_or(2, |v| v.parse().unwrap());
    let (next, done) = (AtomicUsize::new(0), Mutex::new(BTreeMap::new()));
    std::thread::scope(|s| {
        for _ in 0..jobs {
            s.spawn(|| {
                while let Some(&seed) = SEEDS.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let r = one(seed);
                    done.lock().unwrap().insert(seed, r);
                }
            });
        }
    });
    let mut out: BTreeMap<&'static str, Vec<Decay>> = BTreeMap::new();
    for (_, r) in done.into_inner().unwrap() {
        for (name, d) in r {
            out.entry(name).or_default().push(d);
        }
    }
    out
}

type Results = BTreeMap<&'static str, Vec<Decay>>;

/// Conditions D, M, N, Q.
fn models() -> &'static Results {
    static R: OnceLock<Results> = OnceLock::new();
    R.get_or_init(|| {
        ensemble(|seed| {
            let g = grid(64, 1);
            let u = held_start(g, seed, 2);
            [
                ("D", Cond::Base),
                ("M", Cond::MeyersSagaut),
                ("N", Cond::NoModel),
                ("Q", Cond::Quick),
            ]
            .map(|(n, c)| (n, decay(n, g, seed, 2, c, &u)))
            .into()
        })
    })
}

/// Conditions D, I, P, R, B, X.
fn flows() -> &'static Results {
    static R: OnceLock<Results> = OnceLock::new();
    R.get_or_init(|| {
        ensemble(|seed| {
            let g = grid(64, 1);
            let u = held_start(g, seed, 2);
            let mut out: Vec<_> = [
                ("D", Cond::Base),
                ("I", Cond::CentralImplicit),
                ("P", Cond::NoDdtCorrection),
            ]
            .map(|(n, c)| (n, decay(n, g, seed, 2, c, &u)))
            .into();
            out.push(("R", decay("R", g, seed, 2, Cond::Base, &free_start(g, seed, 2))));
            for (n, g) in [("B", grid(32, 1)), ("X", grid(64, 2))] {
                out.push((n, decay(n, g, seed, 1, Cond::Base, &held_start(g, seed, 1))));
            }
            out
        })
    })
}

const LABELS: [&str; 12] = [
    "98 k0.2", "98 k0.3", "98 k0.4", "98 k0.5", "98 k0.7", "171 k0.2", "171 k0.3", "171 k0.4", "171 k0.5", "171 k0.7",
    "98 K", "171 K",
];
/// P1 to P5, the misses of condition D, in `LABELS`, with the limits recommended by ADR 1182.
const MISSED: [(usize, f64); 5] = [(1, 0.20), (5, 0.20), (6, 0.20), (9, 0.20), (11, 0.13)];
/// Means of condition D in ADR 1486, addendum 1 and its hosted run.
const ADR_1486: [f64; 12] = [
    -0.0875, -0.2521, -0.1543, -0.0496, -0.1495, -0.2015, -0.3864, -0.0972, -0.0651, -0.2062, -0.1237, -0.2100,
];

/// Mean and standard error of the mean.
fn stats(v: &[f64]) -> (f64, f64) {
    let n = v.len() as f64;
    let m = v.iter().sum::<f64>() / n;
    let var = v.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / (n - 1.0);
    (m, (var / n).sqrt())
}

fn column(r: &Results, c: &str, i: usize) -> Vec<f64> {
    r[c].iter().map(|d| d.diff[i]).collect()
}

fn check_repeat(r: &Results) {
    let off = (0..12)
        .map(|i| (stats(&column(r, "D", i)).0 - ADR_1486[i]).abs())
        .fold(0.0, worst);
    println!("R1 largest difference of the means of D from ADR 1486 {off:.2e} (limit 1e-4)");
    assert!(off <= 1e-4);
}

/// Y: differences and verdicts of every condition of `r` against its pair, and the budgets.
fn report(r: &Results) {
    for (c, runs) in r {
        for (i, l) in LABELS.iter().enumerate() {
            let (m, s) = stats(&column(r, c, i));
            println!("Y {c} {l:8} mean {m:+.4} standard error {s:.4}");
        }
        for (i, t) in [(0, 98), (1, 171)] {
            let part = |f: &dyn Fn([f64; 3]) -> f64| stats(&runs.iter().map(|d| f(d.budget[i])).collect::<Vec<_>>());
            let (loss, mol, model) = (part(&|b| b[0]), part(&|b| b[1] / b[0]), part(&|b| b[2] / b[0]));
            let scheme = part(&|b| (b[0] - b[1] - b[2]) / b[0]);
            println!(
                "Y budget {c} {t}: loss {:.2} cm2/s2, molecular {:.4}, model {:.4}, scheme {:+.4} ({:.4})",
                loss.0, mol.0, model.0, scheme.0, scheme.1
            );
            if c == &"D" || c == &"N" {
                for n in 0..SHELLS {
                    let p = |j: usize| stats(&runs.iter().map(|d| d.by_shell[i][n][j]).collect::<Vec<_>>()).0;
                    println!(
                        "Y shell {c} {t} n {:2}: loss {:+.3}, to the viscous term {:+.3}",
                        n + 1,
                        p(0),
                        p(1)
                    );
                }
            }
        }
    }
    for c in r.keys().filter(|c| !["D", "B"].contains(c)) {
        let base = if *c == "X" { "B" } else { "D" };
        for (i, limit) in MISSED {
            let (a, b) = (column(r, c, i), column(r, base, i));
            let ((ma, sa), (mb, sb)) = (stats(&a), stats(&b));
            let d: Vec<f64> = a.iter().zip(&b).map(|(x, y)| x - y).collect();
            let (m, se) = if *c == "X" { (ma - mb, sa.hypot(sb)) } else { stats(&d) };
            println!(
                "Y {c}-{base} {:8} {m:+.4} standard error {se:.4} acts {} towards the data {} enough {}",
                LABELS[i],
                m.abs() > T7 * se,
                m * mb < 0.0,
                ma.abs() <= limit && mb.abs() > limit
            );
        }
    }
}

/// S1 at 32^3, V2: both starts have the spectrum of the data; the viscous work from the faces is that of all the modes.
#[test]
fn s1_v2_starts_and_the_two_routes_of_the_viscous_work() {
    let g = grid(32, 1);
    for (name, u) in [("held", held_start(g, 207, 1)), ("free", free_start(g, 207, 1))] {
        let s1 = off_data(g, &coefficients(g, &u));
        println!("S1 {name} {s1:.3e} (limit 1e-12), skewness {:+.4}", skewness(g, &u));
        assert!(s1 <= 1e-12);
    }
    let s = solver(g, field(g, random_modes(g, 207)), vec![0.0; g.cell.len()], Cond::Base);
    let nu_face = Closure::new(g, Cond::Base).nu_face(g, &s.u, &s.phi);
    let (mol, model) = viscous_work(g, &s.u, &nu_face);
    let modes: f64 = shell_losses(g, &s.u, &nu_face).iter().sum();
    let off = ((mol + model) / modes - 1.0).abs();
    println!("V2 molecular {mol:.3}, model {model:.3}, modes {modes:.3}: {off:.3e} (limit 1e-10)");
    assert!(off <= 1e-10);
}

/// V1: a shear wave loses energy to the viscous term only, so nothing is left for the scheme.
#[test]
fn v1_the_budget_of_a_shear_wave_closes() {
    let g = grid(32, 1);
    for c in [Cond::NoModel, Cond::Base] {
        let u = VectorField::from_fn("U", &g.geom, |x| [10.0 * (4.0 * K0 * x[1]).sin(), 0.0, 0.0]);
        let k0 = mean_energy(&u);
        let mut s = solver(g, u, vec![0.0; g.cell.len()], c);
        let mut m = Closure::new(g, c);
        let mut w = viscous_work(g, &s.u, &m.nu_face(g, &s.u, &s.phi));
        let mut sum = (0.0, 0.0);
        for _ in 0..20 {
            step(g, &mut s, &mut m, UNIT);
            let new = viscous_work(g, &s.u, s.nu_face.as_ref().unwrap());
            sum.0 += 0.5 * UNIT * (w.0 + new.0);
            sum.1 += 0.5 * UNIT * (w.1 + new.1);
            w = new;
        }
        let loss = k0 - mean_energy(&s.u);
        let scheme = (loss - sum.0 - sum.1) / loss;
        println!(
            "V1 {c:?}: loss {loss:.5}, molecular {:.5}, model {:.5}, scheme {scheme:+.3e} (limit 1e-3)",
            sum.0, sum.1
        );
        assert!(scheme.abs() <= 1e-3);
    }
}

/// V3: the viscosity law of Meyers and Sagaut (2006), Eq. (2.29).
#[test]
fn v3_the_viscosity_law_of_meyers_and_sagaut() {
    assert!((cs_lilly() - 0.173).abs() <= 5e-4);
    assert_eq!(meyers_sagaut(0.0, NU), 0.0);
    for q in [0.1_f64, 1.0, 10.0] {
        let r = meyers_sagaut(q * NU, NU) / NU;
        let off = (r - ((q * q + 1.0).sqrt() - 1.0)).abs();
        println!("V3 Q {q}: R {r:.6}, off {off:.1e} (limit 1e-12)");
        assert!(off <= 1e-12 && r < q);
    }
}

/// R1, Y: conditions D, M, N, Q.
#[test]
#[ignore = "heavy record, ADR 1502"]
fn models_y_report() {
    report(models());
    check_repeat(models());
}

/// R1, Y: conditions D, I, P, R, B, X.
#[test]
#[ignore = "heavy record, ADR 1502"]
fn flows_y_report() {
    report(flows());
    check_repeat(flows());
}

/// N1: without a model the energy piles up at the highest shells.
#[test]
#[ignore = "heavy record, ADR 1502"]
fn models_n1_without_the_model_energy_piles_up() {
    let high = stats(&models()["N"].iter().map(|d| d.high).collect::<Vec<_>>()).0;
    println!("N1 E over the data at 171, k 3.0: {high:.3} (limit >= 1.20)");
    assert!(high >= 1.20);
}

/// L1: the ten points of condition M, mean over the seeds.
#[test]
#[ignore = "known miss, heavy record: L1 largest 0.4007 > 0.20, ADR 1502 addendum 1"]
fn models_l1_spectrum_with_the_sourced_viscosity_known_miss() {
    let v: Vec<f64> = (0..10).map(|i| stats(&column(models(), "M", i)).0).collect();
    println!("L1 {v:+.4?} (limit 0.20 each)");
    assert!(v.iter().all(|v| v.abs() <= 0.20));
}

/// L2: the energy of condition M, mean over the seeds.
#[test]
#[ignore = "known miss, heavy record: L2 0.2400 at tU0/M 171 > 0.13, ADR 1502 addendum 1"]
fn models_l2_energy_with_the_sourced_viscosity_known_miss() {
    let v: Vec<f64> = (10..12).map(|i| stats(&column(models(), "M", i)).0).collect();
    println!("L2 {v:+.4?} (limit 0.13 each)");
    assert!(v.iter().all(|v| v.abs() <= 0.13));
}
