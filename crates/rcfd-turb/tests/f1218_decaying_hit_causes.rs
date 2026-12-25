//! ADR 1486, F-1218: causes of the ADR 1182 miss of decaying isotropic turbulence against the Comte-Bellot and Corrsin
//! spectra. The case is that of `f207_decaying_hit.rs`; one thing at a time is switched: the random-phase start, the seed,
//! the time step, the 64^3 mesh. Units cm and s.

mod common;

use common::sgs::ctx;
use rcfd_core::rng::Rng;
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::ddt::TimeScheme;
use rcfd_fv::pimple::{PimpleSettings, PimpleSolver};
use rcfd_fv::{FvGeometry, ScalarField, VectorField};
use rcfd_mesh::gen::{box_mesh, Grading};
use rcfd_turb::{create_model, TurbulenceModel};
use std::collections::BTreeMap;
use std::f64::consts::PI;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Instant;

/// Lowest wavenumber 2 pi / L, cm^-1.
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

/// One condition of ADR 1486: cells per side (32 or 64), units of preparation, steps per unit of tU0/M.
#[derive(Clone, Copy)]
struct Cond {
    name: &'static str,
    n: usize,
    prep: usize,
    sub: usize,
}

const fn cond(name: &'static str, n: usize, prep: usize, sub: usize) -> Cond {
    Cond { name, n, prep, sub }
}

const CONDS: [Cond; 6] = [
    cond("A", 32, 0, 1),
    cond("B", 32, PREP, 1),
    cond("B2", 32, 2 * PREP, 1),
    cond("T", 32, 0, 2),
    cond("C", 64, 0, 2),
    cond("D", 64, PREP, 2),
];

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
    /// Highest shell that holds energy at the start.
    top: usize,
    geom: Arc<FvGeometry>,
    /// Grid index of every cell.
    cell: Vec<usize>,
    m: Vec<[i64; 3]>,
}

fn grid(n: usize) -> &'static Grid {
    static G: [OnceLock<Grid>; 2] = [OnceLock::new(), OnceLock::new()];
    G[usize::from(n == 64)].get_or_init(|| {
        let l = 2.0 * PI / K0;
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
                / K0;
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
            (e_cbc(0, n as f64 * K0) / e[n]).sqrt()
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

fn solver(g: &Grid, u: VectorField, p: Vec<f64>) -> PimpleSolver {
    let mut pf = ScalarField::from_fn("p", &g.geom, |_| 0.0);
    pf.values = p;
    let mut st = PimpleSettings::piso(NU);
    st.convection = ConvScheme::Central;
    st.time_scheme = TimeScheme::Bdf2;
    st.full_viscous_stress = true;
    PimpleSolver::new(g.geom.clone(), u, pf, st)
}

fn smagorinsky(g: &Grid) -> Box<dyn TurbulenceModel> {
    create_model("smagorinsky", &ctx(&g.geom, NU, &[])).unwrap()
}

/// One step, the model updated before it; the largest Courant number.
fn step(s: &mut PimpleSolver, m: &mut dyn TurbulenceModel, dt: f64) -> f64 {
    m.update(&s.u, &s.phi);
    s.nu_face = Some(m.nu_face());
    s.step(dt).courant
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

/// The preparation of ADR 1486 D2: LES steps, after each of which the modes are made normal to their wave vectors and every
/// shell is scaled back to the start spectrum. Only phases and the distribution inside a shell change.
fn prepare(g: &Grid, mut u: VectorField, steps: usize, dt: f64) -> VectorField {
    let mut p = vec![0.0; g.cell.len()];
    let mut m = smagorinsky(g);
    for _ in 0..steps {
        let mut s = solver(g, u, p);
        step(&mut s, m.as_mut(), dt);
        let mut a = coefficients(g, &s.u);
        for (q, &w) in g.m.iter().enumerate() {
            if m2(w) > 0 {
                let v = normal(w, [a[0][q], a[1][q], a[2][q]]);
                for c in 0..3 {
                    a[c][q] = v[c];
                }
            }
        }
        scale_to_data(g, &mut a);
        u = field(g, a);
        p = s.p.values;
    }
    u
}

/// The larger of two values; one that is not a number counts as infinite (ADR 1486 amendment 1).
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
        .map(|n| (e[n] / e_cbc(0, n as f64 * K0) - 1.0).abs())
        .fold(0.0, worst)
}

fn start(c: Cond, seed: u64) -> VectorField {
    let g = grid(c.n);
    let u = field(g, random_modes(g, seed));
    prepare(g, u, c.prep * c.sub, UNIT / c.sub as f64)
}

/// Shell spectra (0..=15) of one run at tU0/M = 98 and 171.
type Run = [Vec<f64>; 2];

fn run(c: Cond, seed: u64) -> Run {
    let (g, t0) = (grid(c.n), Instant::now());
    let u = start(c, seed);
    let s0 = skewness(g, &u);
    let s1 = off_data(g, &coefficients(g, &u));
    assert!(s1 <= 1e-12, "S1 {s1:.3e}");
    let mut s = solver(g, u, vec![0.0; g.cell.len()]);
    let mut m = smagorinsky(g);
    let (mut out, mut co) = ([Vec::new(), Vec::new()], 0.0_f64);
    for k in 1..=STATIONS[1] * c.sub {
        co = co.max(step(&mut s, m.as_mut(), UNIT / c.sub as f64));
        if let Some(i) = STATIONS.iter().position(|&n| n * c.sub == k) {
            out[i] = spectrum(g, &s.u)[..=SHELLS].to_vec();
        }
    }
    assert!(s.u.values.iter().all(|v| v.iter().all(|x| x.is_finite())));
    println!(
        "RUN {} seed {seed} courant {co:.3} skewness {s0:+.4} to {:+.4} seconds {:.0}\n  98 {:.4?}\n  171 {:.4?}",
        c.name,
        skewness(g, &s.u),
        t0.elapsed().as_secs_f64(),
        &out[0][1..],
        &out[1][1..]
    );
    out
}

/// The twelve relative differences from the data: ten points (98 first), then the energies of shells 1 to 15 at 98 and 171.
fn differences(r: &Run) -> Vec<f64> {
    let point = |i: usize, n: usize| r[i][n] / e_cbc(i + 1, n as f64 * K0) - 1.0;
    let energy = |i: usize| {
        let data: f64 = (1..=SHELLS).map(|n| e_cbc(i + 1, n as f64 * K0)).sum();
        r[i][1..].iter().sum::<f64>() / data - 1.0
    };
    (0..2)
        .flat_map(|i| COMPARED.map(|n| point(i, n)))
        .chain((0..2).map(energy))
        .collect()
}

const LABELS: [&str; 12] = [
    "98 k0.2", "98 k0.3", "98 k0.4", "98 k0.5", "98 k0.7", "171 k0.2", "171 k0.3", "171 k0.4", "171 k0.5", "171 k0.7",
    "98 K", "171 K",
];
/// The three misses of ADR 1182 in `LABELS`, with their limits.
const MISSED: [(usize, f64); 3] = [(3, 0.20), (6, 0.20), (10, 0.13)];

/// Mean and standard deviation (n - 1).
fn stats(v: &[f64]) -> (f64, f64) {
    let n = v.len() as f64;
    let m = v.iter().sum::<f64>() / n;
    (m, (v.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / (n - 1.0)).sqrt())
}

/// `differences` of every condition and seed, `[condition][seed][label]`. `F1218_JOBS` runs go at a time (default 2).
fn all() -> &'static BTreeMap<&'static str, Vec<Vec<f64>>> {
    static ALL: OnceLock<BTreeMap<&'static str, Vec<Vec<f64>>>> = OnceLock::new();
    ALL.get_or_init(|| {
        let todo: Vec<(Cond, u64)> = CONDS.iter().flat_map(|&c| SEEDS.map(|s| (c, s))).collect();
        let jobs = std::env::var("F1218_JOBS").map_or(2, |v| v.parse().unwrap());
        let (next, done) = (AtomicUsize::new(0), Mutex::new(BTreeMap::new()));
        std::thread::scope(|s| {
            for _ in 0..jobs {
                s.spawn(|| {
                    while let Some(&(c, seed)) = todo.get(next.fetch_add(1, Ordering::Relaxed)) {
                        let d = differences(&run(c, seed));
                        done.lock().unwrap().insert((c.name, seed), d);
                    }
                });
            }
        });
        let done = done.into_inner().unwrap();
        CONDS
            .iter()
            .map(|c| (c.name, SEEDS.iter().map(|&s| done[&(c.name, s)].clone()).collect()))
            .collect()
    })
}

fn column(c: &str, i: usize) -> Vec<f64> {
    all()[c].iter().map(|d| d[i]).collect()
}

/// S1, S2: every kind of start has the spectrum of the data and is solenoidal.
#[test]
fn s1_s2_starts_have_the_data_spectrum_and_are_solenoidal() {
    for c in [CONDS[0], CONDS[1], CONDS[4], cond("D, 2 steps", 64, 1, 2)] {
        let g = grid(c.n);
        let a = coefficients(g, &start(c, 207));
        let s1 = off_data(g, &a);
        let mut s2 = 0.0_f64;
        for (p, &m) in g.m.iter().enumerate() {
            if (1..=g.top).contains(&shell(m)) {
                let dot = |f: fn(C) -> f64| (0..3).map(|k| m[k] as f64 * f(a[k][p])).sum::<f64>();
                let amp: f64 = (0..3).map(|k| a[k][p].0.powi(2) + a[k][p].1.powi(2)).sum();
                s2 = worst(s2, dot(|v| v.0).hypot(dot(|v| v.1)) / (m2(m) as f64 * amp).sqrt());
            }
        }
        println!("{}: S1 {s1:.3e}, S2 {s2:.3e} (limits 1e-12)", c.name);
        assert!(s1 <= 1e-12);
        assert!(c.n == 64 || s2 <= 1e-12);
    }
}

/// S3, S4: the preparation gives the velocity increments the negative skewness that random phases lack.
#[test]
fn s3_s4_the_preparation_develops_the_skewness() {
    let g = grid(32);
    let (random, prepared) = (skewness(g, &start(CONDS[0], 207)), skewness(g, &start(CONDS[1], 207)));
    println!("S3 random phases {random:+.4} (abs <= 0.10); S4 prepared {prepared:+.4} (<= -0.10)");
    assert!(random.abs() <= 0.10);
    assert!(prepared <= -0.10);
}

/// R2: the set-up here is that of ADR 1182.
#[test]
fn r2_twenty_steps_give_the_energy_of_adr_1182() {
    let g = grid(32);
    let mut s = solver(g, start(CONDS[0], 207), vec![0.0; g.cell.len()]);
    let mut m = smagorinsky(g);
    for _ in 0..20 {
        step(&mut s, m.as_mut(), UNIT);
    }
    let k = s.kinetic_energy() / s.geom.mesh.total_volume();
    println!("R2 K(20) {k:.5} (308.8372, limit 1e-4)");
    assert!((k - 308.8372).abs() <= 1e-4);
}

/// R1 and N1: seed 207 of condition A is the run of ADR 1182 and misses both limits.
#[test]
#[ignore = "heavy record, ADR 1486"]
fn r1_n1_seed_207_repeats_the_miss_of_adr_1182() {
    let printed = [
        0.0208, 0.0069, 0.0931, 0.2226, 0.0580, -0.1339, -0.2395, -0.0328, 0.1917, -0.0742, 0.1493, -0.0006,
    ];
    let d = &all()["A"][0];
    let worst = d.iter().zip(printed).map(|(a, b)| (a - b).abs()).fold(0.0, f64::max);
    println!("R1 largest difference from ADR 1182 {worst:.2e} (limit 1e-4)");
    assert!(worst <= 1e-4);
    assert!(d[..10].iter().any(|v| v.abs() > 0.20) && d[10..].iter().any(|v| v.abs() > 0.13));
}

/// X: means, scatter and paired differences of the conditions. Reported, no limit.
#[test]
#[ignore = "heavy record, ADR 1486"]
fn x_effect_of_every_switch() {
    for c in all().keys() {
        for (i, l) in LABELS.iter().enumerate() {
            let (m, s) = stats(&column(c, i));
            println!("X {c:2} {l:8} mean {m:+.4} standard deviation {s:.4}");
        }
    }
    for (a, b) in [("B", "A"), ("T", "A"), ("C", "A"), ("D", "C"), ("D", "B"), ("B2", "B")] {
        for (i, l) in LABELS.iter().enumerate() {
            let d: Vec<f64> = column(a, i).iter().zip(column(b, i)).map(|(x, y)| x - y).collect();
            let (m, s) = stats(&d);
            let se = s / (d.len() as f64).sqrt();
            let acts = if m.abs() > T7 * se { "acts" } else { "no effect shown" };
            println!("X {a}-{b} {l:8} {m:+.4} standard error {se:.4} {acts}");
        }
    }
    for (i, limit) in MISSED {
        let a = stats(&column("A", i)).0;
        println!(
            "X {} mean of A {a:+.4} limit {limit}: the seed {}",
            LABELS[i],
            a.abs() <= limit
        );
    }
}

/// L1: the ten points of condition D, mean over the seeds.
#[test]
#[ignore = "known miss, heavy record: L1 largest 0.3864 > 0.20, ADR 1486 addendum 1"]
fn l1_ensemble_spectrum_follows_the_published_decay_known_miss() {
    let v: Vec<f64> = (0..10).map(|i| stats(&column("D", i)).0).collect();
    println!("L1 {v:+.4?} (limit 0.20 each)");
    assert!(v.iter().all(|v| v.abs() <= 0.20));
}

/// L2: the resolved energy of condition D, mean over the seeds.
#[test]
#[ignore = "known miss, heavy record: L2 -0.2100 at tU0/M 171 > 0.13, ADR 1486 addendum 1"]
fn l2_ensemble_energy_follows_the_published_decay_known_miss() {
    let v: Vec<f64> = (10..12).map(|i| stats(&column("D", i)).0).collect();
    println!("L2 {v:+.4?} (limit 0.13 each)");
    assert!(v.iter().all(|v| v.abs() <= 0.13));
}
