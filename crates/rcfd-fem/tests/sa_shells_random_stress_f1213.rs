//! F-1213 (ADR 1513): the random stress of shells by their resultants. Checks C1, C2, D1 to D3, S1, T1, E1, R1 and the
//! negative controls N1 of the registration; every value is printed. B1 is the existing tests. The strip and its helpers
//! are those of `sa_shells_random_harmonic_stress_f983.rs`. Code verification only.

use rcfd_fem::builders::hex_box;
use rcfd_fem::harmonic::{HarmonicLoad, HarmonicOptions, HarmonicSolver, ModalBasis, ModalDamping};
use rcfd_fem::modal::{modal_analysis, ModalOptions};
use rcfd_fem::random::{Excitation, RandomRequest, RandomShellStress, RandomSolver, Spectrum, SHELL_COMPONENTS};
use rcfd_fem::shell::{self, ShellStresses};
use rcfd_fem::{mass, BlockProperty, Constraint, ElementKind, Load, Material, SolidMesh, SolidModel};
use rcfd_linalg::eigen::ResidualTest;
use std::f64::consts::PI;

const KINDS: [ElementKind; 2] = [ElementKind::Shell4, ElementKind::Shell3];
/// The first root of `1 + cos s cosh s` (`docs/reference-data.d/0000-base.part`, line 2126).
const S1: f64 = 1.875104068711961;
/// `I_0, I_1, I_2, I_4` on `[0, 10]` at `zeta = 0.02` (`docs/reference-data.d/0000-base.part`, line 1915).
const I_K: [f64; 4] = [
    39.26957079652609,
    38.77258066850795,
    39.16923599186199,
    49.006230409610886,
];
const ZETA: f64 = 0.02;
const N: usize = SHELL_COMPONENTS;
/// The components of the membrane forces, moments, shear forces, top and bottom stresses.
const GROUP: [usize; N] = [0, 0, 0, 1, 1, 1, 2, 2, 3, 3, 3, 4, 4, 4];

// ------------------------------------------------------------------------------------------------------------- helpers

struct Checks(Vec<String>);

impl Checks {
    fn new() -> Checks {
        Checks(Vec::new())
    }
    fn at_most(&mut self, name: &str, value: f64, limit: f64) {
        let ok = value <= limit;
        println!(
            "{name}: {value:.4e} (limit <= {limit:e}) {}",
            if ok { "met" } else { "MISSED" }
        );
        if !ok {
            self.0.push(format!("{name} = {value:e} > {limit:e}"));
        }
    }
    fn above(&mut self, name: &str, value: f64, limit: f64) {
        let ok = value > limit;
        println!(
            "{name}: {value:.4e} (limit > {limit:e}) {}",
            if ok { "met" } else { "MISSED" }
        );
        if !ok {
            self.0.push(format!("{name} = {value:e} <= {limit:e}"));
        }
    }
    fn holds(&mut self, name: &str, ok: bool, detail: &str) {
        println!("{name}: {detail} {}", if ok { "met" } else { "MISSED" });
        if !ok {
            self.0.push(format!("{name}: {detail}"));
        }
    }
    fn finish(self) {
        assert!(self.0.is_empty(), "missed: {:#?}", self.0);
    }
}

/// A NaN misses: the larger of two values, NaN if either is.
fn nmax(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else {
        a.max(b)
    }
}

fn dot(a: &[f64], b: &[f64]) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

fn mopts(n: usize) -> ModalOptions {
    let mut o = ModalOptions::new(n)
        .residual_test(ResidualTest::Backward)
        .tolerance(1e-12);
    o.subspace_size = Some(24);
    o.max_iterations = 1000;
    o
}

fn basis(m: &SolidModel, n: usize) -> ModalBasis {
    ModalBasis::from_result(&modal_analysis(m, &mopts(n)).unwrap()).unwrap()
}

/// Composite Gauss-Legendre nodes and weights of `n` points on `[-1, 1]` (Newton on `P_n`).
fn gauss_legendre(n: usize) -> Vec<(f64, f64)> {
    (0..n)
        .map(|i| {
            let mut x = (PI * (i as f64 + 0.75) / (n as f64 + 0.5)).cos();
            let mut dp = 0.0;
            for _ in 0..100 {
                let (mut p0, mut p1) = (1.0, x);
                for k in 2..=n {
                    let p2 = ((2 * k - 1) as f64 * x * p1 - (k - 1) as f64 * p0) / k as f64;
                    p0 = p1;
                    p1 = p2;
                }
                dp = n as f64 * (x * p1 - p0) / (x * x - 1.0);
                let dx = p1 / dp;
                x -= dx;
                if dx.abs() < 1e-16 {
                    break;
                }
            }
            (x, 2.0 / ((1.0 - x * x) * dp * dp))
        })
        .collect()
}

/// `int_a^b f` by `n`-point Gauss-Legendre on `m` equal intervals.
fn integrate(f: impl Fn(f64) -> f64, a: f64, b: f64, n: usize, m: usize) -> f64 {
    let g = gauss_legendre(n);
    let h = (b - a) / m as f64;
    (0..m)
        .map(|k| {
            let c = a + h * (k as f64 + 0.5);
            g.iter().map(|&(x, w)| w * f(c + 0.5 * h * x)).sum::<f64>() * 0.5 * h
        })
        .sum()
}

// ------------------------------------------------------------------------------------------------------------ strip S(n)

const SL: f64 = 1.0;
const SB: f64 = 0.125;
const ST: f64 = 0.01;
const SE: f64 = 2.0e11;
const SRHO: f64 = 7850.0;
const ALPHA: f64 = 1.2e-5;

/// The strip of ADR 0798 (nodes across the width first; node sets `root`, `tip`; element set `all`), with an expansion.
fn strip(kind: ElementKind, n: usize, expansion: f64) -> SolidModel {
    let w = n / 8;
    let id = |i: usize, j: usize| i * (w + 1) + j;
    let mut nodes = Vec::new();
    for i in 0..=n {
        for j in 0..=w {
            nodes.push([SL * i as f64 / n as f64, SB * j as f64 / w as f64, 0.0]);
        }
    }
    let mut conn = Vec::new();
    for i in 0..n {
        for j in 0..w {
            let q = [id(i, j), id(i + 1, j), id(i + 1, j + 1), id(i, j + 1)];
            match kind {
                ElementKind::Shell4 => conn.extend(q),
                _ => conn.extend([q[0], q[1], q[2], q[0], q[2], q[3]]),
            }
        }
    }
    let mut mesh = SolidMesh::new(nodes).unwrap();
    mesh.add_block(kind, conn).unwrap();
    mesh.set_block_property(0, BlockProperty::shell(ST).unwrap()).unwrap();
    let ne = mesh.n_elements();
    mesh.add_element_set("all", (0..ne).collect()).unwrap();
    mesh.add_node_set("root", (0..=w).map(|j| id(0, j)).collect()).unwrap();
    mesh.add_node_set("tip", (0..=w).map(|j| id(n, j)).collect()).unwrap();
    let mut m = SolidModel::new(mesh);
    m.add_material("all", Material::isotropic_elastic(SE, 0.0, SRHO, expansion).unwrap())
        .unwrap();
    for c in 0..6 {
        m.add_constraint(Constraint::displacement("root", c, 0.0)).unwrap();
    }
    m
}

/// The tip force `p` shared over the tip edge in the ratio 1/2, 1, ..., 1, 1/2.
fn tip_force(m: &SolidModel, p: f64) -> Vec<f64> {
    let d = m.dof_map();
    let tip = m.mesh().node_set("tip").unwrap();
    let w = tip.len() - 1;
    let mut f = vec![0.0; d.n_equations()];
    for (j, &n) in tip.iter().enumerate() {
        f[d.equation(n, 2).unwrap()] = p / w as f64 * if j == 0 || j == w { 0.5 } else { 1.0 };
    }
    f
}

/// `sin(1.3 j + 0.2)` on every equation of a node not in `root`.
fn sine_load(m: &SolidModel) -> Vec<f64> {
    let d = m.dof_map();
    let root = m.mesh().node_set("root").unwrap();
    let mut f = vec![0.0; d.n_equations()];
    for n in 0..m.mesh().nodes().len() {
        if root.contains(&n) {
            continue;
        }
        for c in 0..d.components(n) {
            let j = d.equation(n, c).unwrap();
            f[j] = (1.3 * j as f64 + 0.2).sin();
        }
    }
    f
}

/// `I_0(10)` by 4-point Gauss-Legendre on 200 intervals split at `r = 1` (NC1).
fn i0_of(zeta: f64) -> f64 {
    let d = |r: f64| 1.0 / ((1.0 - r * r).powi(2) + (2.0 * zeta * r).powi(2));
    integrate(d, 0.0, 1.0, 4, 100) + integrate(d, 1.0, 10.0, 4, 100)
}

/// The components in the order of ADR 1513 D2.
fn flat(s: &ShellStresses) -> [f64; N] {
    let v = [&s.membrane[..], &s.bending, &s.shear, &s.top, &s.bottom].concat();
    std::array::from_fn(|i| v[i])
}

fn opts() -> HarmonicOptions {
    HarmonicOptions::new(ModalDamping::Ratio(ZETA))
}

// -------------------------------------------------------------------------------------------------- C1, C2, E1, N1 (zeta)

/// The elements of the root row: the first `count` of the mesh.
fn root_row(kind: ElementKind, n: usize) -> usize {
    n / 8 * if kind == ElementKind::Shell4 { 1 } else { 2 }
}

/// `m_0` of the moment per width at `x` of the Euler-Bernoulli cantilever under the tip force 1 N (ADR 1513 K2).
fn m0_continuum(x: f64) -> f64 {
    let b = S1 / SL;
    let c = (S1.cosh() + S1.cos()) / (S1.sinh() + S1.sin());
    let w = |x: f64| (b * x).cosh() - (b * x).cos() - c * ((b * x).sinh() - (b * x).sin());
    let w2 = b * b * ((b * x).cosh() + (b * x).cos() - c * ((b * x).sinh() + (b * x).sin()));
    let rho_a = SRHO * SB * ST;
    let omega = b * b * (SE * SB * ST.powi(3) / 12.0 / rho_a).sqrt();
    let int_w2 = integrate(|x| w(x) * w(x), 0.0, SL, 40, 50);
    let a = SE * ST.powi(3) / 12.0 * w2 * w(SL) / (rho_a * int_w2);
    omega / (2.0 * PI) * a * a * I_K[0] / omega.powi(4)
}

#[test]
fn c1_c2_e1_the_root_moment_of_one_mode() {
    let mut c = Checks::new();
    let i0_nc = i0_of(0.025);
    for kind in KINDS {
        let m = strip(kind, 32, 0.0);
        let b = basis(&m, 1);
        let lambda = b.eigenvalues()[0];
        let phi = b.modes()[0].clone();
        let f1 = lambda.sqrt() / (2.0 * PI);
        let rs = RandomSolver::with_shells(&m, b, &opts().static_correction(false)).unwrap();
        let of_mode: Vec<[f64; N]> = shell::stresses(&m, &phi)
            .unwrap()
            .iter()
            .map(|(_, s)| flat(s))
            .collect();
        let flat_spectrum = Spectrum::flat(0.0, 10.0 * f1, 1.0).unwrap();
        let row = root_row(kind, 32);
        let p = tip_force(&m, 1.0);

        // C1
        let r = rs
            .shell_stress(&m, &Excitation::force(p.clone(), flat_spectrum.clone()), 1, false)
            .unwrap();
        c.holds(
            &format!("C1 {kind:?} elements and densities"),
            r.elements == (0..m.mesh().n_elements()).collect::<Vec<_>>() && r.psd.is_empty(),
            "",
        );
        let gain = dot(&phi, &p);
        let (mut worst, mut nc) = (0.0, f64::INFINITY);
        for e in 0..row {
            for comp in [3, 8] {
                let a2 = (of_mode[e][comp] * gain).powi(2);
                let got = r.moments(e, comp).unwrap();
                for (k, (g, i)) in [
                    (0, (got.m0, I_K[0])),
                    (1, (got.m1, I_K[1])),
                    (2, (got.m2, I_K[2])),
                    (4, (got.m4, I_K[3])),
                ] {
                    let k1 = f1.powi(k + 1) * a2 * i / (lambda * lambda);
                    worst = nmax(worst, (g / k1 - 1.0).abs());
                }
                nc = f64::min(nc, (got.m0 / (f1 * a2 * i0_nc / (lambda * lambda)) - 1.0).abs());
            }
        }
        c.at_most(&format!("C1 {kind:?} m_0, m_1, m_2, m_4 against K1"), worst, 1e-5);
        c.above(&format!("N1 {kind:?} K1 at zeta 0.025"), nc, 0.1);

        // C2: M_xx along the strip from the full covariance, the row mean of the root mean squares
        let mean = (0..row)
            .map(|e| {
                let (e1, e2) = (r.axes[e][0][0], r.axes[e][1][0]);
                let w = [e1 * e1, e2 * e2, 2.0 * e1 * e2];
                let mut v = 0.0;
                for i in 0..3 {
                    for j in 0..3 {
                        v += w[i] * r.covariance[e][3 + i][3 + j] * w[j];
                    }
                }
                v.sqrt()
            })
            .sum::<f64>()
            / row as f64;
        let k2 = m0_continuum(0.5 / 32.0);
        let rel = mean * mean / k2 - 1.0;
        println!(
            "{kind:?}: root moment, root mean square {mean:.9e}, K2 {:.9e} N m/m",
            k2.sqrt()
        );
        c.at_most(
            &format!("C2 {kind:?} m_0 against K2 (signed {rel:.3e})"),
            rel.abs(),
            1e-3,
        );

        // E1
        let d = m.dof_map();
        let root = m.mesh().node_set("root").unwrap();
        let mut rigid = vec![0.0; d.n_equations()];
        for node in 0..m.mesh().nodes().len() {
            rigid[d.equation(node, 2).unwrap()] = 1.0;
        }
        let mut load = vec![0.0; d.n_equations()];
        mass::consistent(&m).unwrap().matvec(&rigid, &mut load);
        for &node in root {
            for comp in 0..d.components(node) {
                load[d.equation(node, comp).unwrap()] = 0.0;
            }
        }
        let gain = dot(&phi, &load);
        let r = rs
            .shell_stress(&m, &Excitation::base([0.0, 0.0, 1.0], flat_spectrum).unwrap(), 1, false)
            .unwrap();
        let worst = (0..row).fold(0.0, |w, e| {
            let k1 = f1 * (of_mode[e][3] * gain).powi(2) * I_K[0] / (lambda * lambda);
            nmax(w, (r.moments(e, 3).unwrap().m0 / k1 - 1.0).abs())
        });
        c.at_most(&format!("E1 {kind:?} base acceleration, m_0 against K1"), worst, 1e-5);
    }
    c.finish();
}

// ------------------------------------------------------------------------------------------------- D1 to D3, S1, T1, N1

/// The components (re, im) of every element at one frequency.
type Resultants = Vec<[(f64, f64); N]>;

/// The harmonic resultants of `load` at every node, `[node][element][component]` as (re, im) (ADR 1150 D2).
fn harmonic(hs: &HarmonicSolver, m: &SolidModel, load: &[f64], nodes: &[f64]) -> Vec<Resultants> {
    let load = HarmonicLoad::real(load.to_vec()).unwrap();
    nodes
        .iter()
        .map(|f| {
            let s = hs.response(&load, 2.0 * PI * f).unwrap().shell_stresses(m).unwrap();
            s.re.iter()
                .zip(&s.im)
                .map(|((_, re), (_, im))| {
                    let (re, im) = (flat(re), flat(im));
                    std::array::from_fn(|i| (re[i], im[i]))
                })
                .collect()
        })
        .collect()
}

/// rel of the densities, group by group.
fn density_rel(psd: &[Vec<f64>], z: &[Resultants]) -> f64 {
    let (mut diff, mut top) = ([0.0f64; 5], [0.0f64; 5]);
    for (k, at) in z.iter().enumerate() {
        for (e, el) in at.iter().enumerate() {
            for (i, (re, im)) in el.iter().enumerate() {
                let s = re * re + im * im;
                let g = GROUP[i];
                diff[g] = nmax(diff[g], (psd[e * N + i][k] - s).abs());
                top[g] = top[g].max(s);
            }
        }
    }
    (0..5).fold(0.0, |r, g| nmax(r, diff[g] / top[g]))
}

type Matrix = [[f64; N]; N];

/// rel of the covariances, entry by entry over the root of the largest variances of the two groups.
fn covariance_rel(got: &[Matrix], reference: &[Matrix]) -> f64 {
    assert_eq!(got.len(), reference.len());
    let mut top = [0.0f64; 5];
    for r in reference {
        for i in 0..N {
            top[GROUP[i]] = top[GROUP[i]].max(r[i][i]);
        }
    }
    let mut worst = 0.0;
    for (g, r) in got.iter().zip(reference) {
        for i in 0..N {
            for j in 0..N {
                worst = nmax(
                    worst,
                    (g[i][j] - r[i][j]).abs() / (top[GROUP[i]] * top[GROUP[j]]).sqrt(),
                );
            }
        }
    }
    worst
}

/// `sum_k w_k f_k^power sum_ab g_ab Re(z_ia conj z_jb)`.
fn covariance(r: &RandomShellStress, z: &[&[Resultants]], g: &[Vec<f64>], power: i32) -> Vec<Matrix> {
    let mut out = vec![[[0.0; N]; N]; r.elements.len()];
    for (k, (f, w)) in r.frequencies.iter().zip(&r.weights).enumerate() {
        for (a, za) in z.iter().enumerate() {
            for (b, zb) in z.iter().enumerate() {
                let c = w * f.powi(power) * g[a][b];
                for (e, m) in out.iter_mut().enumerate() {
                    for i in 0..N {
                        for j in 0..N {
                            m[i][j] += c * (za[k][e][i].0 * zb[k][e][j].0 + za[k][e][i].1 * zb[k][e][j].1);
                        }
                    }
                }
            }
        }
    }
    out
}

#[test]
fn d1_d2_d3_s1_t1_against_the_harmonic_resultants() {
    let mut c = Checks::new();
    for kind in KINDS {
        let m = strip(kind, 16, ALPHA);
        let b = basis(&m, 4);
        let f1 = b.eigenvalues()[0].sqrt() / (2.0 * PI);
        let rs = RandomSolver::with_shells(&m, b.clone(), &opts()).unwrap();
        let hs = HarmonicSolver::new(&m, b.clone(), &opts().shells(true)).unwrap();
        let sine = sine_load(&m);
        let spectrum = |g: f64| Spectrum::flat(0.0, 10.0 * f1, g).unwrap();
        let one = Excitation::force(sine.clone(), spectrum(1.0));
        let r = rs.shell_stress(&m, &one, 1, true).unwrap();
        println!("{kind:?}: {} elements, {} nodes", r.elements.len(), r.frequencies.len());

        let z = harmonic(&hs, &m, &sine, &r.frequencies);
        c.at_most(&format!("D1 {kind:?} densities"), density_rel(&r.psd, &z), 1e-8);
        let hs0 = HarmonicSolver::new(&m, b, &opts().static_correction(false).shells(true)).unwrap();
        c.above(
            &format!("N1 {kind:?} densities without static correction"),
            density_rel(&r.psd, &harmonic(&hs0, &m, &sine, &r.frequencies)),
            1e-6,
        );
        for (power, got) in [
            (0, &r.covariance),
            (1, &r.first_covariance),
            (2, &r.rate_covariance),
            (4, &r.fourth_covariance),
        ] {
            let reference = covariance(&r, &[&z], &[vec![1.0]], power);
            c.at_most(&format!("D2 {kind:?} C_{power}"), covariance_rel(got, &reference), 1e-8);
        }

        // D3: spectra 1 and 4, correlation 0.5, so G_12 = 0.5 sqrt(4) = 1
        let tip = tip_force(&m, 1.0);
        let two = |rho: f64| {
            let exc = Excitation::forces(
                vec![sine.clone(), tip.clone()],
                vec![spectrum(1.0), spectrum(4.0)],
                Some(vec![vec![1.0, rho], vec![rho, 1.0]]),
            )
            .unwrap();
            rs.shell_stress(&m, &exc, 1, false).unwrap()
        };
        let r2 = two(0.5);
        let same = r2.frequencies == r.frequencies;
        c.holds(&format!("D3 {kind:?} the same nodes"), same, "");
        let zt = harmonic(&hs, &m, &tip, &r2.frequencies);
        let zs = harmonic(&hs, &m, &sine, &r2.frequencies);
        let reference = covariance(&r2, &[&zs, &zt], &[vec![1.0, 1.0], vec![1.0, 4.0]], 0);
        c.at_most(
            &format!("D3 {kind:?} C_0 of two patterns"),
            covariance_rel(&r2.covariance, &reference),
            1e-8,
        );
        c.above(
            &format!("N1 {kind:?} C_0 with correlation 0"),
            covariance_rel(&two(0.0).covariance, &reference),
            1e-3,
        );

        // S1: sigma = N/t +- 6 M/t^2, applied to the covariance of N, M and Q
        let mut l = [[0.0; N]; N];
        for (i, row) in l.iter_mut().enumerate().take(8) {
            row[i] = 1.0;
        }
        for i in 0..3 {
            for (first, sign) in [(8, 1.0), (11, -1.0)] {
                l[first + i][i] = 1.0 / ST;
                l[first + i][3 + i] = sign * 6.0 / (ST * ST);
            }
        }
        let formed: Vec<Matrix> = r2
            .covariance
            .iter()
            .map(|m| {
                std::array::from_fn(|i| {
                    std::array::from_fn(|j| {
                        (0..8)
                            .flat_map(|p| (0..8).map(move |q| (p, q)))
                            .map(|(p, q)| l[i][p] * m[p][q] * l[j][q])
                            .sum()
                    })
                })
            })
            .collect();
        c.at_most(
            &format!("S1 {kind:?} surface stresses from N and M"),
            covariance_rel(&r2.covariance, &formed),
            1e-8,
        );

        // T1
        let mut mt = m.clone();
        let nodal: Vec<f64> = m.mesh().nodes().iter().map(|p| 10.0 + 5.0 * p[0]).collect();
        mt.add_load(Load::temperature(nodal, 0.0)).unwrap();
        let rt = rs.shell_stress(&mt, &one, 1, false).unwrap();
        c.at_most(
            &format!("T1 {kind:?} C_0 with a temperature field"),
            covariance_rel(&rt.covariance, &r.covariance),
            1e-8,
        );
        let zero = shell::stresses(&mt, &vec![0.0; sine.len()]).unwrap();
        let n0 = zero.iter().fold(0.0f64, |a, (_, z)| a.max(z.membrane[0].abs()));
        c.above(&format!("N1 {kind:?} largest N_xx at zero displacement"), n0, 1.2e5);
    }
    c.finish();
}

// ----------------------------------------------------------------------------------------------------------------- R1

#[test]
fn r1_refusals() {
    let mut c = Checks::new();
    let mut hex = SolidModel::new(hex_box([0.0; 3], [1.0, 0.1, 0.08], [8, 1, 1]).unwrap());
    hex.add_material("all", Material::isotropic_elastic(2.1e11, 0.3, 7850.0, 0.0).unwrap())
        .unwrap();
    for comp in 0..3 {
        hex.add_constraint(Constraint::displacement("xmin", comp, 0.0)).unwrap();
    }
    let spectrum = Spectrum::flat(0.0, 100.0, 1.0).unwrap();
    let refused = |c: &mut Checks, name: &str, error: Option<String>, word: &str| {
        let ok = error.as_ref().is_some_and(|e| e.contains(word));
        c.holds(name, ok, &format!("{error:?}"));
    };
    let rs = RandomSolver::with_shells(&hex, basis(&hex, 1), &opts()).unwrap();
    let load = Excitation::force(vec![1.0; hex.dof_map().n_equations()], spectrum.clone());
    let e = rs.shell_stress(&hex, &load, 1, false).err().map(|e| e.to_string());
    refused(&mut c, "R1 a model without shells", e, "no Shell4 or Shell3");

    for kind in KINDS {
        let m = strip(kind, 8, 0.0);
        let rs = RandomSolver::with_shells(&m, basis(&m, 1), &opts()).unwrap();
        let short = Excitation::force(vec![1.0; 3], spectrum.clone());
        let e = rs.shell_stress(&m, &short, 1, false).err().map(|e| e.to_string());
        refused(&mut c, &format!("R1 a short pattern, {kind:?}"), e, "random load");
        let load = Excitation::force(tip_force(&m, 1.0), spectrum.clone());
        let e = rs
            .response(&m, &load, &RandomRequest::new(vec![]).stress(true))
            .err()
            .map(|e| e.to_string());
        refused(
            &mut c,
            &format!("R1 the integration-point stress of a shell, {kind:?}"),
            e,
            "",
        );
        let r = rs.shell_stress(&m, &load, 1, false).unwrap();
        c.holds(
            &format!("R1 an entry or component out of range, {kind:?}"),
            r.moments(r.elements.len(), 0).is_err() && r.moments(0, N).is_err(),
            "",
        );
    }
    c.finish();
}
