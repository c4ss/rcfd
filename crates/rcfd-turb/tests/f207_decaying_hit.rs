//! ADR 1182, F-207 (part P2): decaying isotropic turbulence against the Comte-Bellot and Corrsin spectra (library level,
//! PimpleSolver with the Smagorinsky model updated every step on a triply periodic 32^3 box). Units cm and s.

mod common;

use common::sgs::ctx;
use rcfd_core::rng::Rng;
use rcfd_fv::convection::ConvScheme;
use rcfd_fv::ddt::TimeScheme;
use rcfd_fv::pimple::{PimpleSettings, PimpleSolver};
use rcfd_fv::{FvGeometry, ScalarField, VectorField};
use rcfd_mesh::gen::{box_mesh, Grading};
use rcfd_turb::{create_model, TurbulenceModel};
use std::f64::consts::PI;
use std::sync::{Arc, OnceLock};
use std::time::Instant;

const N: usize = 32;
const N3: usize = N * N * N;
/// Lowest wavenumber 2 pi / L, cm^-1.
const K0: f64 = 0.1;
/// Grid mesh M (cm) and speed U0 (cm/s) of HOM00, AGARD AR-345 p. 59.
const M_GRID: f64 = 5.08;
const U0: f64 = 1000.0;
/// nu = U0 M / R_M with R_M = 34 000 (AR-345 p. 59), cm^2/s.
const NU: f64 = U0 * M_GRID / 34_000.0;
/// One unit of tU0/M per step.
const DT: f64 = M_GRID / U0;
const SHELLS: usize = 15;
const SEED: u64 = 207;
/// Steps from tU0/M = 42 to 98 and to 171.
const STEPS: [usize; 2] = [56, 129];
/// Shells compared with the data (k = 0.2, 0.3, 0.4, 0.5, 0.7 cm^-1, below kc = 0.8).
const COMPARED: [usize; 5] = [2, 3, 4, 5, 7];

type C = (f64, f64);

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

fn mode(i: usize) -> i64 {
    if i <= N / 2 {
        i as i64
    } else {
        i as i64 - N as i64
    }
}

fn at(i: usize, j: usize, l: usize) -> usize {
    (i * N + j) * N + l
}

fn modes(p: usize) -> [i64; 3] {
    [mode(p / (N * N)), mode((p / N) % N), mode(p % N)]
}

fn m2(m: [i64; 3]) -> i64 {
    m[0] * m[0] + m[1] * m[1] + m[2] * m[2]
}

/// Shell of a mode: `n - 1/2 <= |m| < n + 1/2`.
fn shell(m: [i64; 3]) -> usize {
    (m2(m) as f64).sqrt().round() as usize
}

/// In-place separable 3D DFT, `sum_p a_p exp(sign 2 pi i m.p / N)`, unscaled.
fn dft3(a: &mut [C], sign: f64) {
    let w: Vec<C> = (0..N)
        .map(|p| {
            (
                (2.0 * PI * p as f64 / N as f64).cos(),
                sign * (2.0 * PI * p as f64 / N as f64).sin(),
            )
        })
        .collect();
    let mut line = [(0.0, 0.0); N];
    for axis in 0..3 {
        for a1 in 0..N {
            for a2 in 0..N {
                let idx = |q: usize| match axis {
                    0 => at(q, a1, a2),
                    1 => at(a1, q, a2),
                    _ => at(a1, a2, q),
                };
                for (q, v) in line.iter_mut().enumerate() {
                    *v = a[idx(q)];
                }
                for q in 0..N {
                    let mut s = (0.0, 0.0);
                    for (p, v) in line.iter().enumerate() {
                        let t = w[(p * q) % N];
                        s.0 += v.0 * t.0 - v.1 * t.1;
                        s.1 += v.0 * t.1 + v.1 * t.0;
                    }
                    a[idx(q)] = s;
                }
            }
        }
    }
}

/// Fourier coefficients of the initial field: random, normal to m, Hermitian, each shell scaled to the 42 data.
fn initial_modes() -> [Vec<C>; 3] {
    let mut rng = Rng::new(SEED);
    let mut u = [vec![(0.0, 0.0); N3], vec![(0.0, 0.0); N3], vec![(0.0, 0.0); N3]];
    for p in 0..N3 {
        let m = modes(p);
        let n = shell(m);
        let first = m.iter().find(|&&c| c != 0).copied().unwrap_or(0);
        if n == 0 || n > SHELLS || first < 0 {
            continue;
        }
        let mut v = [(0.0, 0.0); 3];
        for c in v.iter_mut() {
            *c = (rng.range(-1.0, 1.0), rng.range(-1.0, 1.0));
        }
        let mm = m2(m) as f64;
        let d = (
            (0..3).map(|c| m[c] as f64 * v[c].0).sum::<f64>() / mm,
            (0..3).map(|c| m[c] as f64 * v[c].1).sum::<f64>() / mm,
        );
        for c in 0..3 {
            v[c].0 -= m[c] as f64 * d.0;
            v[c].1 -= m[c] as f64 * d.1;
        }
        let neg = at((N - p / (N * N)) % N, (N - (p / N) % N) % N, (N - p % N) % N);
        for c in 0..3 {
            u[c][p] = v[c];
            u[c][neg] = (v[c].0, -v[c].1);
        }
    }
    let mut e = [0.0; SHELLS + 1];
    for p in 0..N3 {
        let n = shell(modes(p));
        if n <= SHELLS {
            e[n] += (0..3)
                .map(|c| 0.5 * (u[c][p].0 * u[c][p].0 + u[c][p].1 * u[c][p].1))
                .sum::<f64>();
        }
    }
    for p in 0..N3 {
        let n = shell(modes(p));
        if (1..=SHELLS).contains(&n) {
            let f = (e_cbc(0, n as f64 * K0) * K0 / e[n]).sqrt();
            for uc in u.iter_mut() {
                uc[p].0 *= f;
                uc[p].1 *= f;
            }
        }
    }
    u
}

struct Case {
    geom: Arc<FvGeometry>,
    /// Grid index of every cell.
    cell: Vec<usize>,
    u0: VectorField,
}

fn case() -> &'static Case {
    static CASE: OnceLock<Case> = OnceLock::new();
    CASE.get_or_init(|| {
        let l = 2.0 * PI / K0;
        let mut mesh = box_mesh([N; 3], [l; 3], [Grading::Uniform; 3]).unwrap();
        for (a, b) in [("xmin", "xmax"), ("ymin", "ymax"), ("zmin", "zmax")] {
            mesh.set_periodic(a, b).unwrap();
            mesh.set_periodic(b, a).unwrap();
        }
        let geom = Arc::new(FvGeometry::new(Arc::new(mesh)).unwrap());
        let dx = l / N as f64;
        let cell: Vec<usize> = geom
            .mesh
            .cell_centres()
            .iter()
            .map(|c| {
                let g = |x: f64| (x / dx).floor() as usize;
                at(g(c[0]), g(c[1]), g(c[2]))
            })
            .collect();
        let mut u = initial_modes();
        for uc in u.iter_mut() {
            dft3(uc, 1.0);
        }
        let u0 = VectorField::from_fn("U", &geom, |c| {
            let g = |x: f64| (x / dx).floor() as usize;
            let p = at(g(c[0]), g(c[1]), g(c[2]));
            [u[0][p].0, u[1][p].0, u[2][p].0]
        });
        Case { geom, cell, u0 }
    })
}

/// Forward DFT coefficients `u^(m)` of the cell values.
fn coefficients(u: &VectorField, cell: &[usize]) -> [Vec<C>; 3] {
    let mut a = [vec![(0.0, 0.0); N3], vec![(0.0, 0.0); N3], vec![(0.0, 0.0); N3]];
    for (v, &p) in u.values.iter().zip(cell) {
        for c in 0..3 {
            a[c][p] = (v[c], 0.0);
        }
    }
    for ac in a.iter_mut() {
        dft3(ac, -1.0);
        for v in ac.iter_mut() {
            v.0 /= N3 as f64;
            v.1 /= N3 as f64;
        }
    }
    a
}

/// Shell spectrum `E(n k0)`, n = 0..=SHELLS.
fn spectrum(u: &VectorField, cell: &[usize]) -> Vec<f64> {
    let a = coefficients(u, cell);
    let mut e = vec![0.0; SHELLS + 1];
    for p in 0..N3 {
        let n = shell(modes(p));
        if n <= SHELLS {
            e[n] += (0..3)
                .map(|c| 0.5 * (a[c][p].0 * a[c][p].0 + a[c][p].1 * a[c][p].1))
                .sum::<f64>()
                / K0;
        }
    }
    e
}

fn shells_energy(e: &[f64]) -> f64 {
    e[1..=SHELLS].iter().sum::<f64>() * K0
}

fn solver(c: &Case) -> PimpleSolver {
    let p = ScalarField::from_fn("p", &c.geom, |_| 0.0);
    let mut st = PimpleSettings::piso(NU);
    st.convection = ConvScheme::Central;
    st.time_scheme = TimeScheme::Bdf2;
    st.full_viscous_stress = true;
    PimpleSolver::new(c.geom.clone(), c.u0.clone(), p, st)
}

fn smagorinsky(c: &Case) -> Box<dyn TurbulenceModel> {
    create_model("smagorinsky", &ctx(&c.geom, NU, &[])).unwrap()
}

fn ke(s: &PimpleSolver) -> f64 {
    s.kinetic_energy() / s.geom.mesh.total_volume()
}

/// One step, the model (if any) updated before it.
fn step(s: &mut PimpleSolver, m: &mut Option<Box<dyn TurbulenceModel>>) -> f64 {
    if let Some(m) = m.as_mut() {
        m.update(&s.u, &s.phi);
        s.nu_face = Some(m.nu_face());
    }
    s.step(DT).courant
}

fn finite(s: &PimpleSolver) -> bool {
    s.u.values.iter().all(|v| v.iter().all(|x| x.is_finite()))
}

#[test]
fn c3_initial_shell_spectrum_is_the_42_data() {
    let c = case();
    let e = spectrum(&c.u0, &c.cell);
    let worst = (1..=SHELLS)
        .map(|n| (e[n] / e_cbc(0, n as f64 * K0) - 1.0).abs())
        .fold(0.0, f64::max);
    println!(
        "C3 initial shells' energy {:.4} cm2/s2 (data 405.6); largest relative difference {worst:.3e} (limit 1e-12)",
        shells_energy(&e)
    );
    assert!(worst <= 1e-12);
}

#[test]
fn c4_initial_field_is_solenoidal() {
    let c = case();
    let a = coefficients(&c.u0, &c.cell);
    let mut worst: f64 = 0.0;
    for p in 0..N3 {
        let m = modes(p);
        let n = shell(m);
        if n == 0 || n > SHELLS {
            continue;
        }
        let d = (
            (0..3).map(|k| m[k] as f64 * a[k][p].0).sum::<f64>(),
            (0..3).map(|k| m[k] as f64 * a[k][p].1).sum::<f64>(),
        );
        let amp = (0..3)
            .map(|k| a[k][p].0 * a[k][p].0 + a[k][p].1 * a[k][p].1)
            .sum::<f64>()
            .sqrt();
        worst = worst.max((d.0 * d.0 + d.1 * d.1).sqrt() / ((m2(m) as f64).sqrt() * amp));
    }
    println!("C4 largest |m.u^|/(|m||u^|) over shells 1..15: {worst:.3e} (limit 1e-12)");
    assert!(worst <= 1e-12);
}

#[test]
fn f1_twenty_steps_with_and_without_the_model() {
    let c = case();
    let t0 = Instant::now();
    let mut out = Vec::new();
    for with_model in [true, false] {
        let mut s = solver(c);
        let mut m = with_model.then(|| smagorinsky(c));
        let k0 = ke(&s);
        let mut co: f64 = 0.0;
        for _ in 0..20 {
            co = co.max(step(&mut s, &mut m));
        }
        let k20 = ke(&s);
        println!(
            "F1 model {with_model}: K(0) {k0:.4}, K(20) {k20:.4} cm2/s2, largest Courant {co:.3}, finite {}",
            finite(&s)
        );
        assert!(finite(&s) && k20.is_finite());
        assert!(k20 < k0);
        out.push(k20);
    }
    let t_s = t0.elapsed().as_secs_f64() / 40.0;
    println!(
        "F1 K_smag(20) {:.4} < K_none(20) {:.4}; timing probe t_s {t_s:.3} s per step, 258 t_s = {:.1} s",
        out[0],
        out[1],
        258.0 * t_s
    );
    assert!(out[0] < out[1]);
}

/// Shell spectra at tU0/M = 98 and 171 with the model and without it.
struct Long {
    les: [Vec<f64>; 2],
    none: [Vec<f64>; 2],
}

fn long() -> &'static Long {
    static L: OnceLock<Long> = OnceLock::new();
    L.get_or_init(|| {
        let c = case();
        let run = |with_model: bool| {
            let mut s = solver(c);
            let mut m = with_model.then(|| smagorinsky(c));
            let mut out = [Vec::new(), Vec::new()];
            let mut co: f64 = 0.0;
            for k in 1..=STEPS[1] {
                co = co.max(step(&mut s, &mut m));
                if let Some(i) = STEPS.iter().position(|&n| n == k) {
                    out[i] = spectrum(&s.u, &c.cell);
                }
            }
            println!(
                "long run model {with_model}: largest Courant {co:.3}, finite {}",
                finite(&s)
            );
            assert!(finite(&s));
            out
        };
        let les = run(true);
        let none = run(false);
        for (i, t) in [(0, 98), (1, 171)] {
            println!("tU0/M {t}: n, k, E_les, E_none, E_cbc");
            for n in 1..=SHELLS {
                println!(
                    "  {n:2} {:.1} {:10.4} {:10.4} {:10.4}",
                    n as f64 * K0,
                    les[i][n],
                    none[i][n],
                    e_cbc(i + 1, n as f64 * K0)
                );
            }
        }
        Long { les, none }
    })
}

#[test]
#[ignore = "known miss, heavy record: C1 largest 0.2395 > 0.20, ADR 1182 addendum 1"]
fn c1_shell_spectrum_follows_the_published_decay_known_miss() {
    let l = long();
    let mut worst: f64 = 0.0;
    for (i, t) in [(0, 98), (1, 171)] {
        for n in COMPARED {
            let r = l.les[i][n] / e_cbc(i + 1, n as f64 * K0) - 1.0;
            println!(
                "C1 tU0/M {t} k {:.1}: E_les/E_cbc - 1 = {r:+.4} (limit 0.20)",
                n as f64 * K0
            );
            worst = worst.max(r.abs());
        }
    }
    println!("C1 largest {worst:.4}");
    assert!(worst <= 0.20);
}

#[test]
#[ignore = "known miss, heavy record: C2 +0.1493 at tU0/M 98 > 0.13, ADR 1182 addendum 1"]
fn c2_resolved_energy_follows_the_published_decay_known_miss() {
    let l = long();
    let mut worst: f64 = 0.0;
    for (i, t) in [(0, 98), (1, 171)] {
        let kc: f64 = (1..=SHELLS).map(|n| e_cbc(i + 1, n as f64 * K0) * K0).sum();
        let r = shells_energy(&l.les[i]) / kc - 1.0;
        println!(
            "C2 tU0/M {t}: K_les {:.3}, K_cbc {kc:.3} cm2/s2, ratio - 1 = {r:+.4} (limit 0.13)",
            shells_energy(&l.les[i])
        );
        worst = worst.max(r.abs());
    }
    assert!(worst <= 0.13);
}

#[test]
#[ignore = "heavy record, ADR 1182"]
fn n1_without_the_model_energy_piles_up_at_high_wavenumbers() {
    let l = long();
    let mut ok = true;
    for n in [10, 15] {
        let (en, el, ec) = (l.none[1][n], l.les[1][n], e_cbc(2, n as f64 * K0));
        println!(
            "N1 tU0/M 171 k {:.1}: E_none/E_cbc {:.4} (limit >= 1.20), E_none {en:.4} > E_les {el:.4}",
            n as f64 * K0,
            en / ec
        );
        ok &= en / ec >= 1.20 && en > el;
    }
    assert!(ok);
}
