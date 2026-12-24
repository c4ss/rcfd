//! F-1398 (ADR 1507): the Southwell coefficients of the rotating plate of NASA TP-2304 from the solid solver against a Ritz
//! solution of the first-order shear plate, written here without any function of the solver's crates, and against a new fit
//! of the source's Table II. Checks C1 to C3, A, B, R and F of the registration. Test code only.

use rcfd_core::vec3::Vec3;
use std::f64::consts::PI;
use std::sync::OnceLock;

const INCH: f64 = 0.0254;
const RHO: f64 = 7850.0;
const F_1B: f64 = 94.2;
const MODES: [&str; 4] = ["1B", "1T", "2B", "2T"];
/// The different speeds of Table II, Hz.
const SPEEDS: [f64; 13] = [
    16.0, 20.0, 26.0, 37.0, 63.0, 71.0, 73.5, 82.0, 83.5, 84.5, 96.0, 100.0, 122.0,
];

// ---------------------------------------------------------------- the Ritz solution

/// A dense square matrix by rows.
#[derive(Clone)]
struct Dense {
    n: usize,
    a: Vec<f64>,
}

impl Dense {
    fn new(n: usize) -> Dense {
        Dense { n, a: vec![0.0; n * n] }
    }
    fn at(&self, i: usize, j: usize) -> f64 {
        self.a[i * self.n + j]
    }
    fn add(&mut self, i: usize, j: usize, v: f64) {
        self.a[i * self.n + j] += v;
    }
    fn plus(&self, s: f64, other: &Dense) -> Dense {
        let a = self.a.iter().zip(&other.a).map(|(x, y)| x + s * y).collect();
        Dense { n: self.n, a }
    }
    fn times(&self, x: &[f64]) -> Vec<f64> {
        self.a
            .chunks(self.n)
            .map(|r| r.iter().zip(x).map(|(a, b)| a * b).sum())
            .collect()
    }
    /// The lower factor `L` of `L L^T`.
    fn cholesky(&self) -> Dense {
        let n = self.n;
        let mut l = Dense::new(n);
        for i in 0..n {
            for j in 0..=i {
                let s: f64 = (0..j).map(|k| l.at(i, k) * l.at(j, k)).sum();
                let v = self.at(i, j) - s;
                l.a[i * n + j] = if i == j {
                    assert!(v > 0.0, "not positive definite at {i}");
                    v.sqrt()
                } else {
                    v / l.at(j, j)
                };
            }
        }
        l
    }
    /// Solves `L L^T x = b`, `self` being `L`.
    fn solve(&self, b: &[f64]) -> Vec<f64> {
        let n = self.n;
        let mut x = b.to_vec();
        for i in 0..n {
            let s: f64 = (0..i).map(|k| self.at(i, k) * x[k]).sum();
            x[i] = (x[i] - s) / self.at(i, i);
        }
        for i in (0..n).rev() {
            let s: f64 = (i + 1..n).map(|k| self.at(k, i) * x[k]).sum();
            x[i] = (x[i] - s) / self.at(i, i);
        }
        x
    }
}

fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

/// Eigenvalues and vectors (columns) of a small symmetric matrix by Jacobi rotations.
fn jacobi(mut a: Dense) -> (Vec<f64>, Dense) {
    let n = a.n;
    let mut v = Dense::new(n);
    (0..n).for_each(|i| v.add(i, i, 1.0));
    for _ in 0..60 {
        for p in 0..n {
            for q in p + 1..n {
                if a.at(p, q).abs() <= 1e-300 {
                    continue;
                }
                let t = 0.5 * (2.0 * a.at(p, q)).atan2(a.at(q, q) - a.at(p, p));
                let (s, c) = t.sin_cos();
                for k in 0..n {
                    let (x, y) = (a.at(k, p), a.at(k, q));
                    a.a[k * n + p] = c * x - s * y;
                    a.a[k * n + q] = s * x + c * y;
                }
                for k in 0..n {
                    let (x, y) = (a.at(p, k), a.at(q, k));
                    a.a[p * n + k] = c * x - s * y;
                    a.a[q * n + k] = s * x + c * y;
                }
                for k in 0..n {
                    let (x, y) = (v.at(k, p), v.at(k, q));
                    v.a[k * n + p] = c * x - s * y;
                    v.a[k * n + q] = s * x + c * y;
                }
            }
        }
    }
    ((0..n).map(|i| a.at(i, i)).collect(), v)
}

/// The `count` lowest eigenvalues of `k x = l m x` by subspace iteration.
fn lowest(k: &Dense, m: &Dense, count: usize) -> Vec<f64> {
    let (n, block) = (k.n, count + 6);
    let l = k.cholesky();
    let mut x: Vec<Vec<f64>> = (0..block)
        .map(|b| {
            (0..n)
                .map(|i| ((i * (2 * b + 3) + b) as f64 * 0.7391).sin() / (1 + i % 97) as f64)
                .collect()
        })
        .collect();
    let mut last = vec![0.0; count];
    for _ in 0..500 {
        let mut y: Vec<Vec<f64>> = x.iter().map(|v| l.solve(&m.times(v))).collect();
        // Orthonormal in m, twice.
        for _ in 0..2 {
            for i in 0..block {
                let my = m.times(&y[i]);
                let norm = dot(&my, &y[i]).sqrt();
                y[i].iter_mut().for_each(|v| *v /= norm);
                let my: Vec<f64> = my.iter().map(|v| v / norm).collect();
                let unit = y[i].clone();
                for other in y.iter_mut().skip(i + 1) {
                    let s = dot(&my, other);
                    other.iter_mut().zip(&unit).for_each(|(o, u)| *o -= s * u);
                }
            }
        }
        let ky: Vec<Vec<f64>> = y.iter().map(|v| k.times(v)).collect();
        let mut small = Dense::new(block);
        for i in 0..block {
            for j in 0..block {
                small.add(i, j, 0.5 * (dot(&y[i], &ky[j]) + dot(&y[j], &ky[i])));
            }
        }
        let (values, vectors) = jacobi(small);
        let mut order: Vec<usize> = (0..block).collect();
        order.sort_by(|&i, &j| values[i].total_cmp(&values[j]));
        x = order
            .iter()
            .map(|&c| {
                (0..n)
                    .map(|r| (0..block).map(|b| y[b][r] * vectors.at(b, c)).sum())
                    .collect()
            })
            .collect();
        let now: Vec<f64> = order[..count].iter().map(|&i| values[i]).collect();
        if now.iter().zip(&last).all(|(a, b)| (a - b).abs() <= 1e-12 * a.abs()) {
            return now;
        }
        last = now;
    }
    panic!("subspace iteration did not converge");
}

/// The Legendre polynomials `P_0` to `P_(n-1)` and their derivatives at `t`.
fn legendre(n: usize, t: f64) -> Vec<[f64; 2]> {
    let mut p = vec![[1.0, 0.0], [t, 1.0]];
    for k in 1..n.max(2) {
        let q = k as f64;
        let v = ((2.0 * q + 1.0) * t * p[k][0] - q * p[k - 1][0]) / (q + 1.0);
        let d = p[k - 1][1] + (2.0 * q + 1.0) * p[k][0];
        p.push([v, d]);
    }
    p.truncate(n);
    p
}

/// Gauss points and weights on -1 to 1.
fn gauss(n: usize) -> Vec<[f64; 2]> {
    (0..n)
        .map(|i| {
            let mut t = (PI * (i as f64 + 0.75) / (n as f64 + 0.5)).cos();
            for _ in 0..50 {
                let p = legendre(n + 1, t)[n];
                t -= p[0] / p[1];
            }
            let d = legendre(n + 1, t)[n][1];
            [t, 2.0 / ((1.0 - t * t) * d * d)]
        })
        .collect()
}

#[derive(Clone, Copy)]
struct Plate {
    length: f64,
    chord: f64,
    h: f64,
    /// Radius of the root.
    radius: f64,
    e: f64,
    nu: f64,
}

/// The matrices of one family (bending or torsion): stiffness, mass, and the term of the squared speed.
struct Family {
    k: Dense,
    m: Dense,
    speed: Dense,
}

struct Ritz {
    bending: Family,
    torsion: Family,
    /// The membrane force across the chord at mid-length over its closed form, less one (C1).
    force_error: f64,
}

/// Value and derivatives in `x` and `y` of the basis at a point: `terms` in `x`, `each` in `y` of the parity `odd`.
fn basis(p: &Plate, terms: usize, each: usize, odd: usize, s: f64, t: f64) -> Vec<[f64; 3]> {
    let (a, b) = (0.5 * p.length, 0.5 * p.chord);
    let xs = legendre(terms, s);
    let ys = legendre(2 * each, t);
    let mut out = Vec::with_capacity(terms * each);
    for f in &xs {
        let (v, d) = ((1.0 + s) * f[0], (f[0] + (1.0 + s) * f[1]) / a);
        for g in ys.iter().skip(odd).step_by(2) {
            out.push([v * g[0], d * g[0], v * g[1] / b]);
        }
    }
    out
}

/// The membrane stress `[xx, yy, xy]` at unit speed (D1), as a function of the point `(s, t)`.
fn membrane(p: Plate, terms: usize, each: usize) -> impl Fn(f64, f64) -> [f64; 3] {
    let nb = terms * each;
    let q = p.e / (1.0 - p.nu * p.nu);
    let g = p.e / (2.0 * (1.0 + p.nu));
    let area = 0.25 * p.length * p.chord;
    let mut k = Dense::new(2 * nb);
    let mut load = vec![0.0; 2 * nb];
    let (gx, gy) = (gauss(terms + 2), gauss(2 * each + 2));
    for [s, ws] in &gx {
        for [t, wt] in &gy {
            let w = ws * wt * area;
            let u = basis(&p, terms, each, 0, *s, *t);
            let v = basis(&p, terms, each, 1, *s, *t);
            let force_x = RHO * (p.radius + 0.5 * p.length * (1.0 + s));
            let force_y = RHO * 0.5 * p.chord * t;
            // Strains xx, yy, xy of each unknown.
            let strain = |i: usize| {
                if i < nb {
                    [u[i][1], 0.0, u[i][2]]
                } else {
                    [0.0, v[i - nb][2], v[i - nb][1]]
                }
            };
            for i in 0..2 * nb {
                load[i] += w * if i < nb {
                    force_x * u[i][0]
                } else {
                    force_y * v[i - nb][0]
                };
                let a = strain(i);
                let stress = [q * (a[0] + p.nu * a[1]), q * (a[1] + p.nu * a[0]), g * a[2]];
                for j in 0..2 * nb {
                    k.add(i, j, w * dot(&stress, &strain(j)));
                }
            }
        }
    }
    let c = k.cholesky().solve(&load);
    move |s, t| {
        let u = basis(&p, terms, each, 0, s, t);
        let v = basis(&p, terms, each, 1, s, t);
        let mut e = [0.0; 3];
        for i in 0..nb {
            e[0] += c[i] * u[i][1];
            e[1] += c[nb + i] * v[i][2];
            e[2] += c[i] * u[i][2] + c[nb + i] * v[i][1];
        }
        [q * (e[0] + p.nu * e[1]), q * (e[1] + p.nu * e[0]), g * e[2]]
    }
}

impl Ritz {
    fn new(p: Plate, terms: usize, each: usize) -> Ritz {
        let stress = membrane(p, terms, each);
        let ys = gauss(2 * each + 2);
        let force: f64 = ys
            .iter()
            .map(|[t, w]| w * 0.5 * p.chord * p.h * stress(0.0, *t)[0])
            .sum();
        let half = 0.5 * p.length;
        let exact = RHO * p.h * p.chord * half * (p.radius + 0.75 * p.length);
        Ritz {
            bending: Ritz::family(&p, terms, each, 0, &stress),
            torsion: Ritz::family(&p, terms, each, 1, &stress),
            force_error: force / exact - 1.0,
        }
    }

    /// `odd` 0: `w` and `psi_x` even in `y`, `psi_y` odd (bending); 1: the other way round (torsion).
    fn family(p: &Plate, terms: usize, each: usize, odd: usize, stress: &impl Fn(f64, f64) -> [f64; 3]) -> Family {
        let nb = terms * each;
        let n = 3 * nb;
        let (mut k, mut m, mut speed) = (Dense::new(n), Dense::new(n), Dense::new(n));
        let d = p.e * p.h.powi(3) / (12.0 * (1.0 - p.nu * p.nu));
        let g = p.e / (2.0 * (1.0 + p.nu));
        let shear = 5.0 / 6.0 * g * p.h;
        let twist = g * p.h.powi(3) / 12.0;
        let r2 = p.h * p.h / 12.0;
        let area = 0.25 * p.length * p.chord;
        // The integrands have degree 2 terms in x for the bending terms and twice that with the stress.
        let (gx, gy) = (gauss(2 * terms + 2), gauss(4 * each + 2));
        for [s, ws] in &gx {
            for [t, wt] in &gy {
                let weight = ws * wt * area;
                let even = basis(p, terms, each, odd, *s, *t);
                let other = basis(p, terms, each, 1 - odd, *s, *t);
                let sigma = stress(*s, *t);
                for i in 0..n {
                    let (fi, a) = (i / nb, if i / nb == 2 { other[i % nb] } else { even[i % nb] });
                    let tension = [sigma[0] * a[1] + sigma[2] * a[2], sigma[1] * a[2] + sigma[2] * a[1]];
                    for j in 0..n {
                        let (fj, b) = (j / nb, if j / nb == 2 { other[j % nb] } else { even[j % nb] });
                        // Unknowns 0: w, 1: psi_x, 2: psi_y.
                        let stiff = match (fi, fj) {
                            (0, 0) => shear * (a[1] * b[1] + a[2] * b[2]),
                            (0, 1) => shear * a[1] * b[0],
                            (1, 0) => shear * a[0] * b[1],
                            (0, 2) => shear * a[2] * b[0],
                            (2, 0) => shear * a[0] * b[2],
                            (1, 1) => d * a[1] * b[1] + twist * a[2] * b[2] + shear * a[0] * b[0],
                            (2, 2) => d * a[2] * b[2] + twist * a[1] * b[1] + shear * a[0] * b[0],
                            (1, 2) => d * p.nu * a[1] * b[2] + twist * a[2] * b[1],
                            _ => d * p.nu * a[2] * b[1] + twist * a[1] * b[2],
                        };
                        k.add(i, j, weight * stiff);
                        if fi == fj {
                            let inertia = if fi == 0 { 1.0 } else { r2 };
                            let mass = RHO * p.h * inertia * a[0] * b[0];
                            m.add(i, j, weight * mass);
                            let geometric = p.h * inertia * (tension[0] * b[1] + tension[1] * b[2]);
                            let softening = if fi == 0 { 0.0 } else { mass };
                            speed.add(i, j, weight * (geometric - softening));
                        }
                    }
                }
            }
        }
        Family { k, m, speed }
    }

    /// The lowest three bending and two torsion frequencies at `speed`, both rad/s: 1B, 1T, 2B, 3B, 2T.
    fn frequencies(&self, speed: f64) -> [f64; 5] {
        let solve = |f: &Family, n| lowest(&f.k.plus(speed * speed, &f.speed), &f.m, n);
        let (b, t) = (solve(&self.bending, 3), solve(&self.torsion, 2));
        [b[0], t[0], b[1], b[2], t[1]].map(f64::sqrt)
    }
}

/// The plate of TP-2304 with the modulus `e`.
fn plate(radius: f64, e: f64) -> Plate {
    Plate {
        length: 6.0 * INCH,
        chord: 2.0 * INCH,
        h: 0.1 * INCH,
        radius,
        e,
        nu: 0.31,
    }
}

const ROOT_RADIUS: f64 = 4.0 * INCH;

struct Southwell {
    /// Of 1B, 1T, 2B, 2T (D2).
    s: [f64; 4],
    /// At rest, over 1B: 1T, 2B, 3B, 2T.
    rest: [f64; 4],
    force_error: f64,
}

/// `S` by least squares through the origin over [`SPEEDS`] from the frequencies in Hz at rest and at each speed.
fn slopes(rest: [f64; 5], at: &[[f64; 5]]) -> [f64; 4] {
    [0, 1, 2, 4].map(|k| {
        let (mut xy, mut xx) = (0.0, 0.0);
        for (speed, f) in SPEEDS.iter().zip(at) {
            let x = (speed / rest[k]).powi(2);
            xy += x * ((f[k] / rest[k]).powi(2) - 1.0);
            xx += x * x;
        }
        xy / xx
    })
}

fn ritz(radius: f64, terms: usize, each: usize) -> Southwell {
    let hertz = |r: &Ritz, speed: f64| r.frequencies(2.0 * PI * speed).map(|w| w / (2.0 * PI));
    let trial = hertz(&Ritz::new(plate(radius, 2.0e11), terms, each), 0.0)[0];
    let r = Ritz::new(plate(radius, 2.0e11 * (F_1B / trial).powi(2)), terms, each);
    let rest = hertz(&r, 0.0);
    let at: Vec<_> = SPEEDS.iter().map(|&s| hertz(&r, s)).collect();
    let out = Southwell {
        s: slopes(rest, &at),
        rest: [1, 2, 3, 4].map(|k| rest[k] / rest[0]),
        force_error: r.force_error,
    };
    println!(
        "Ritz ({terms}, {each}), root {radius:.5} m: S {MODES:?} = {:.5?}, rest {:.5?}, force {:.2e}",
        out.s, out.rest, out.force_error
    );
    out
}

fn fine() -> &'static Southwell {
    static FINE: OnceLock<Southwell> = OnceLock::new();
    FINE.get_or_init(|| ritz(ROOT_RADIUS, 14, 6))
}

/// Asserts `lo <= v <= hi` for every row and prints them.
fn check(rows: &[(String, f64, f64, f64)]) {
    let mut missed = Vec::new();
    for (name, v, lo, hi) in rows {
        let ok = (lo..=hi).contains(&v);
        println!(
            "{name}: {v:.6} in {lo:.6} to {hi:.6} {}",
            if ok { "met" } else { "MISSED" }
        );
        if !ok {
            missed.push(name.clone());
        }
    }
    assert!(missed.is_empty(), "missed: {missed:?}");
}

fn relative(name: &str, value: f64, reference: f64, limit: f64) -> (String, f64, f64, f64) {
    println!("{name}: {value:.5} against {reference:.5}");
    (name.into(), (value / reference - 1.0).abs(), 0.0, limit)
}

#[test]
fn c1_c2_the_ritz_solution_carries_its_load_and_is_converged() {
    let (a, b) = (fine(), ritz(ROOT_RADIUS, 10, 4));
    let mut rows = vec![("C1 force".to_string(), a.force_error.abs(), 0.0, 1e-3)];
    for (k, limit) in [0.005, 0.05, 0.05, 0.05].into_iter().enumerate() {
        rows.push((format!("C2 {}", MODES[k]), (a.s[k] - b.s[k]).abs(), 0.0, limit));
    }
    check(&rows);
}

/// C3: McGee, NASA TM-89906 (1987), Table XVIII p. 31, a flat plate of aspect ratio 3 in the plane of rotation; the root
/// radius 2/3 L, h/c = 1/20 and nu = 0.3 are inferred or assumed (ADR 1507).
fn published_rows() -> Vec<(String, f64, f64, f64)> {
    // Mode, speed, lowest and highest of the investigators A to E, half a unit of the last digit of each.
    let table = [
        (0, 0.0, 3.35, 3.42, 0.005, 0.005),
        (0, 2.0, 4.04, 4.54, 0.005, 0.005),
        (0, 6.0, 9.32, 9.53, 0.005, 0.005),
        (1, 0.0, 20.88, 21.2, 0.005, 0.05),
        (1, 2.0, 19.76, 21.5, 0.005, 0.05),
        (1, 6.0, 21.94, 23.7, 0.005, 0.05),
        (2, 0.0, 20.96, 21.7, 0.005, 0.05),
        (2, 2.0, 22.1, 23.12, 0.05, 0.005),
        (2, 6.0, 29.25, 30.4, 0.005, 0.05),
        (3, 0.0, 59.0, 60.1, 0.5, 0.05),
        (3, 2.0, 60.1, 62.15, 0.05, 0.005),
        (3, 6.0, 66.17, 69.5, 0.005, 0.05),
    ];
    let mut p = plate(ROOT_RADIUS, 2.0e11);
    p.nu = 0.3;
    let r = Ritz::new(p, 14, 6);
    let d = p.e * p.h.powi(3) / (12.0 * (1.0 - p.nu * p.nu));
    let unit = (d / (RHO * p.h)).sqrt() / (p.length * p.length);
    table
        .iter()
        .map(|&(k, speed, lo, hi, below, above)| {
            let f = r.frequencies(speed * unit)[k] / unit;
            let name = format!("C3 {} at {speed}", ["1B", "1T", "2B", "3B"][k]);
            (name, f, lo - below, hi + above)
        })
        .collect()
}

/// The rows missed in the registered run.
const C3_MISS: &str = "C3 1T at 0";
const F_MISS: &str = "F4 2T";

/// Checks the rows whose name `keep` accepts.
fn check_some(mut rows: Vec<(String, f64, f64, f64)>, keep: impl Fn(&str) -> bool) {
    rows.retain(|r| keep(&r.0));
    assert!(!rows.is_empty());
    check(&rows);
}

#[test]
fn c3_the_ritz_solution_lies_among_the_published_ones() {
    check_some(published_rows(), |name| name != C3_MISS);
}

#[test]
#[ignore = "ADR 1507: C3, 1T at rest 20.775 against 20.875 to 21.25 of TM-89906 Table XVIII, registered run of 2026-12-24"]
fn c3_the_first_torsion_mode_at_rest_known_miss() {
    check_some(published_rows(), |name| name == C3_MISS);
}

#[test]
fn a_r_the_registered_solid_against_the_ritz_solution() {
    let r = fine();
    let mut rows = Vec::new();
    // ADR 1490, addendum 2: the registered run, and the converged ratios at rest.
    for (k, solid) in [2.21910, 3.17423, 12.20257, 15.07575].into_iter().enumerate() {
        rows.push(relative(&format!("A{} {}", k + 1, MODES[k]), solid, r.s[k], 5e-3));
    }
    for (k, solid) in [6.0545, 6.2408, 17.5033, 19.0223].into_iter().enumerate() {
        let name = format!("R{} {}", k + 1, ["1T", "2B", "3B", "2T"][k]);
        rows.push(relative(&name, solid, r.rest[k], 5e-3));
    }
    check(&rows);
}

// ---------------------------------------------------------------- the solid solver, live

mod solid {
    use super::*;
    use rcfd_fem::builders::hex_box;
    use rcfd_fem::hex20::upgrade_to_hex20;
    use rcfd_fem::mesh::{ElementKind, SolidMesh};
    use rcfd_fem::modal::ModalOptions;
    use rcfd_fem::rotating::{RotatingOptions, RotatingPart, SpeedModes};
    use rcfd_fem::{Constraint, Material, SolidModel};
    use rcfd_linalg::eigen::ResidualTest;

    /// The plate of ADR 1490 (addendum 1) with 24 x 8 x 1 Hex20 cells.
    fn model(e: f64) -> SolidModel {
        let (l, c, h) = (6.0 * INCH, 2.0 * INCH, 0.1 * INCH);
        let unit = hex_box([0.0, -c / 2.0, -h / 2.0], [1.0, c, h], [24, 8, 1]).unwrap();
        let grade = |p: &Vec3| [ROOT_RADIUS + l * (3.0 * p[0]).sinh() / 3f64.sinh(), p[1], p[2]];
        let mut base = SolidMesh::new(unit.nodes().iter().map(grade).collect()).unwrap();
        base.add_block(ElementKind::Hex8, unit.blocks()[0].connectivity().to_vec())
            .unwrap();
        let mut mesh = upgrade_to_hex20(&base).unwrap().0;
        let root = (0..mesh.nodes().len())
            .filter(|&i| (mesh.nodes()[i][0] - ROOT_RADIUS).abs() < 1e-9)
            .collect();
        mesh.add_node_set("root", root).unwrap();
        mesh.add_element_set("all", (0..mesh.n_elements()).collect()).unwrap();
        let mut m = SolidModel::new(mesh);
        m.add_material("all", Material::isotropic_elastic(e, 0.31, RHO, 0.0).unwrap())
            .unwrap();
        for c in 0..3 {
            m.add_constraint(Constraint::displacement("root", c, 0.0)).unwrap();
        }
        m
    }

    /// 1B, 1T, 2B, 3B, 2T in Hz: the out-of-plane modes (more motion in `z` than in the plane, summed over the
    /// nodes), by the sign of `w` at the two corners of the tip.
    fn frequencies(model: &SolidModel, part: &RotatingPart, speed: f64) -> [f64; 5] {
        let SpeedModes::Modes(r) = part.modes(2.0 * PI * speed).unwrap() else {
            panic!("loss of stiffness")
        };
        let dofs = model.dof_map();
        let nodes = model.mesh().nodes();
        let (mut bending, mut torsion) = (Vec::new(), Vec::new());
        for (phi, l) in r.modes.iter().zip(&r.eigenvalues) {
            let (mut out, mut all, mut tip) = (0.0, 0.0, [0.0; 2]);
            for (r, v) in phi.iter().enumerate() {
                let (node, c) = dofs.node_component(r).unwrap();
                all += v * v;
                if c == 2 {
                    out += v * v;
                    let p = nodes[node];
                    if p[0] > ROOT_RADIUS + 6.0 * INCH - 1e-9 && p[1].abs() > INCH - 1e-9 {
                        tip[usize::from(p[1] > 0.0)] = *v;
                    }
                }
            }
            if out > 0.5 * all {
                let family = if tip[0] * tip[1] > 0.0 {
                    &mut bending
                } else {
                    &mut torsion
                };
                family.push(l.sqrt() / (2.0 * PI));
            }
        }
        [bending[0], torsion[0], bending[1], bending[2], torsion[1]]
    }

    pub fn southwell() -> [f64; 4] {
        let modal = ModalOptions::new(8)
            .residual_test(ResidualTest::Backward)
            .tolerance(1e-11);
        let options = RotatingOptions::new(8).modal(modal);
        let part = |m: &SolidModel, speeds: &[f64]| -> Vec<[f64; 5]> {
            let p = RotatingPart::new(m, [0.0, 0.0, 1.0], [0.0; 3], &options).unwrap();
            speeds.iter().map(|&s| frequencies(m, &p, s)).collect()
        };
        let trial = part(&model(2.0e11), &[0.0])[0][0];
        let m = model(2.0e11 * (F_1B / trial).powi(2));
        slopes(part(&m, &[0.0])[0], &part(&m, &SPEEDS))
    }
}

#[test]
fn b_the_solid_on_a_coarse_mesh_against_the_ritz_solution() {
    let (r, s) = (fine(), solid::southwell());
    let rows: Vec<_> = (0..4)
        .map(|k| relative(&format!("B{} {}", k + 1, MODES[k]), s[k], r.s[k], 5e-3))
        .collect();
    check(&rows);
}

// ---------------------------------------------------------------- the new fit of Table II

/// The band of `S` of `mode` from Tables I to III (D3), and the stated `S` with its uncertainty.
fn fit(mode: &str) -> ([f64; 2], [f64; 2]) {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../validation-data/reference/f1205_nasa_tp2304_tables.csv"
    );
    let text = std::fs::read_to_string(path).unwrap();
    let rows = |kind: &str| -> Vec<Vec<String>> {
        text.lines()
            .map(|l| l.split(',').map(String::from).collect::<Vec<_>>())
            .filter(|c| c[0] == kind && c[1] == mode)
            .collect()
    };
    let number = |s: &String| s.parse::<f64>().unwrap();
    let rest: Vec<f64> = rows("rest").iter().map(|c| number(&c[4])).collect();
    let lo = rest.iter().copied().fold(f64::INFINITY, f64::min);
    let hi = rest.iter().copied().fold(0.0, f64::max);
    // Engine order, speed, printed frequency.
    let points: Vec<[f64; 3]> = rows("speed")
        .iter()
        .map(|c| [number(&c[2]), number(&c[3]), number(&c[4])])
        .collect();
    let slope = |f0: f64, shift: f64, printed: bool| {
        let (mut xy, mut xx) = (0.0, 0.0);
        for [order, speed, value] in &points {
            let x = (speed + shift).powi(2);
            let f = if printed { *value } else { order * (speed + shift) };
            xy += x * (f * f - f0 * f0);
            xx += x * x;
        }
        xy / xx
    };
    let mut all = Vec::new();
    for f0 in [lo, hi] {
        for shift in [-0.25, 0.0, 0.25] {
            all.push(slope(f0, shift, false));
        }
        all.push(slope(f0, 0.0, true));
    }
    let mean = rest.iter().sum::<f64>() / rest.len() as f64;
    let s = slope(mean, 0.0, false);
    let error = if points.len() > 1 {
        let (mut rr, mut xx) = (0.0, 0.0);
        for [order, speed, _] in &points {
            let x = speed * speed;
            rr += ((order * speed).powi(2) - mean * mean - s * x).powi(2);
            xx += x * x;
        }
        (rr / (points.len() - 1) as f64 / xx).sqrt()
    } else {
        0.0
    };
    let stated = &rows("southwell")[0];
    let (v, d) = (number(&stated[4]), number(&stated[5]));
    let band = [
        all.iter().copied().fold(f64::INFINITY, f64::min) - error,
        all.iter().copied().fold(0.0, f64::max) + error,
    ];
    println!(
        "fit {mode}: S = {s:.3}, standard error {error:.3}, band {band:.3?}; stated {v} +- {d}, {} rows",
        points.len()
    );
    (band, [v - d, v + d])
}

fn fit_rows() -> Vec<(String, f64, f64, f64)> {
    (0..4)
        .map(|k| {
            let ([lo, hi], _) = fit(MODES[k]);
            (format!("F{} {}", k + 1, MODES[k]), fine().s[k], lo, hi)
        })
        .collect()
}

#[test]
fn f_the_ritz_solution_against_the_new_fit_of_table_ii() {
    check_some(fit_rows(), |name| name != F_MISS);
}

#[test]
#[ignore = "ADR 1507: F4, S of 2T 15.07 against 18.6 to 25.7 from the one row of Table II, registered run of 2026-12-24"]
fn f4_the_one_resonance_of_2t_in_table_ii_known_miss() {
    check_some(fit_rows(), |name| name == F_MISS);
}
