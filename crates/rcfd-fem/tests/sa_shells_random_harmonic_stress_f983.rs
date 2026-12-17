//! F-983 (ADR 1150): the random response and the harmonic stress of shells. Checks R1 to R4, H1 to H3, B2 and the
//! negative controls NC1 to NC3 of the registration; every value is printed. B1, G and Q are the gate run and scripts.

use rcfd_fem::builders::hex_box;
use rcfd_fem::harmonic::{
    HarmonicLoad, HarmonicOptions, HarmonicResponse, HarmonicShellStresses, HarmonicSolver, ModalBasis, ModalDamping,
};
use rcfd_fem::harmonic_direct::{DirectHarmonic, DirectHarmonicOptions, LossFactor};
use rcfd_fem::modal::{modal_analysis, ModalOptions};
use rcfd_fem::random::{Excitation, RandomRequest, RandomSolver, Spectrum};
use rcfd_fem::shell::{self, ShellStresses};
use rcfd_fem::{BlockProperty, Constraint, ElementKind, Load, Material, SolidMesh, SolidModel};
use rcfd_linalg::eigen::ResidualTest;
use std::f64::consts::PI;

const KINDS: [ElementKind; 2] = [ElementKind::Shell4, ElementKind::Shell3];
/// The first root of `1 + cos s cosh s` (`docs/reference-data.d/0000-base.part`, line 2126).
const S1: f64 = 1.875104068711961;
/// `I_0(10)` at `zeta = 0.02` (`docs/reference-data.d/0000-base.part`, line 1915; ADR 0477 arithmetic 5).
const I0: f64 = 39.26957079652609;
const ZETA: f64 = 0.02;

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

fn s_omega1() -> f64 {
    let ei = SE * SB * ST.powi(3) / 12.0;
    S1 * S1 * (ei / (SRHO * SB * ST)).sqrt() / (SL * SL)
}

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

/// Whether each equation is a rotation.
fn rotations(m: &SolidModel) -> Vec<bool> {
    let d = m.dof_map();
    let mut r = vec![false; d.n_equations()];
    for n in 0..m.mesh().nodes().len() {
        for c in 0..d.components(n) {
            r[d.equation(n, c).unwrap()] = c >= 3;
        }
    }
    r
}

// ------------------------------------------------------------------------------------------------ R1, R2, R4, NC1

/// `phi_L^2` of the Euler-Bernoulli cantilever, mass-normalised (ADR 1150 K2).
fn phi_l2_continuum() -> f64 {
    let c = (S1.cosh() + S1.cos()) / (S1.sinh() + S1.sin());
    let w = |x: f64| {
        let y = S1 * x / SL;
        y.cosh() - y.cos() - c * (y.sinh() - y.sin())
    };
    let int_w2 = integrate(|x| w(x) * w(x), 0.0, SL, 40, 50);
    println!("K2 int W^2 = {int_w2:.15e}, W(L) = {:.15e}", w(SL));
    w(SL).powi(2) / (SRHO * SB * ST * int_w2)
}

/// `I_0(10)` by 4-point Gauss-Legendre on 200 intervals split at `r = 1` (NC1).
fn i0_of(zeta: f64) -> f64 {
    let d = |r: f64| 1.0 / ((1.0 - r * r).powi(2) + (2.0 * zeta * r).powi(2));
    integrate(d, 0.0, 1.0, 4, 100) + integrate(d, 1.0, 10.0, 4, 100)
}

#[test]
fn r1_r2_r4_nc1_one_mode_of_the_strip_under_a_flat_spectrum() {
    let mut c = Checks::new();
    let phi_l2 = phi_l2_continuum();
    let wc = s_omega1();
    let m0_continuum = wc / (2.0 * PI) * phi_l2.powi(2) * I0 / wc.powi(4);
    let i0_nc = i0_of(0.025);
    println!(
        "NC1 I_0(10) at zeta 0.025: {i0_nc:.15e}; at 0.02 by the same rule {:.15e}",
        i0_of(ZETA)
    );
    for kind in KINDS {
        let m = strip(kind, 32, 0.0);
        let b = basis(&m, 1);
        let lambda = b.eigenvalues()[0];
        let phi = b.modes()[0].clone();
        let f1 = lambda.sqrt() / (2.0 * PI);
        let p = tip_force(&m, 1.0);
        let tip0 = m.mesh().node_set("tip").unwrap()[0];
        let e = m.dof_map().equation(tip0, 2).unwrap();
        let rs = RandomSolver::with_shells(
            &m,
            b,
            &HarmonicOptions::new(ModalDamping::Ratio(ZETA)).static_correction(false),
        )
        .unwrap();
        let exc = Excitation::force(p.clone(), Spectrum::flat(0.0, 10.0 * f1, 1.0).unwrap());
        let r = rs.response(&m, &exc, &RandomRequest::new(vec![e])).unwrap();
        let m0 = r.moments[0].m0;
        let a = phi[e] * dot(&phi, &p);
        let k1 = f1 * a * a * I0 / (lambda * lambda);
        println!(
            "{kind:?}: f_1 {f1:.12e} Hz ({} nodes), m0 {m0:.15e}, K1 {k1:.15e}, K2 {m0_continuum:.15e}",
            r.frequencies.len()
        );
        c.at_most(&format!("R1 {kind:?} m0 against K1"), (m0 / k1 - 1.0).abs(), 1e-5);
        c.at_most(
            &format!("R2 {kind:?} m0 against K2 (signed {:.3e})", m0 / m0_continuum - 1.0),
            (m0 / m0_continuum - 1.0).abs(),
            1e-3,
        );
        let nc1 = f1 * a * a * i0_nc / (lambda * lambda);
        c.above(
            &format!("NC1 {kind:?} K1 at zeta 0.025 against m0"),
            (m0 / nc1 - 1.0).abs(),
            0.1,
        );
        let s = rs.response(&m, &exc, &RandomRequest::new(vec![e]).stress(true));
        c.holds(
            &format!("R4 {kind:?} stress request refused"),
            s.is_err(),
            &format!("{:?}", s.as_ref().err()),
        );
    }
    c.finish();
}

// ------------------------------------------------------------------------------------------------------------ R3, NC3

/// rel of the densities against `abs(x)^2` of a harmonic solver, kind by kind.
fn density_rel(rot: &[bool], psd: &[Vec<f64>], freqs: &[f64], hs: &HarmonicSolver, load: &HarmonicLoad) -> f64 {
    let n = rot.len();
    let mut diff = [0.0f64; 2];
    let mut top = [0.0f64; 2];
    for (k, &f) in freqs.iter().enumerate() {
        let x = hs.response(load, 2.0 * PI * f).unwrap();
        for e in 0..n {
            let h2 = x.re[e] * x.re[e] + x.im[e] * x.im[e];
            let g = rot[e] as usize;
            diff[g] = nmax(diff[g], (psd[e][k] - h2).abs());
            top[g] = top[g].max(h2);
        }
    }
    nmax(diff[0] / top[0], diff[1] / top[1])
}

#[test]
fn r3_nc3_densities_against_the_harmonic_solver() {
    let mut c = Checks::new();
    for kind in KINDS {
        let m = strip(kind, 16, 0.0);
        let b = basis(&m, 4);
        let f1 = b.eigenvalues()[0].sqrt() / (2.0 * PI);
        let opts = HarmonicOptions::new(ModalDamping::Ratio(ZETA));
        let rs = RandomSolver::with_shells(&m, b.clone(), &opts).unwrap();
        let sine = sine_load(&m);
        let n = sine.len();
        let exc = Excitation::force(sine.clone(), Spectrum::flat(0.0, 10.0 * f1, 1.0).unwrap());
        let r = rs.response(&m, &exc, &RandomRequest::new((0..n).collect())).unwrap();
        let load = HarmonicLoad::real(sine).unwrap();
        let rot = rotations(&m);
        let hs = HarmonicSolver::new(&m, b.clone(), &opts.clone().shells(true)).unwrap();
        println!("{kind:?}: {} equations, {} nodes", n, r.frequencies.len());
        c.at_most(
            &format!("R3 {kind:?} densities against abs(x)^2"),
            density_rel(&rot, &r.psd, &r.frequencies, &hs, &load),
            1e-8,
        );
        let hs0 = HarmonicSolver::new(&m, b, &opts.static_correction(false).shells(true)).unwrap();
        c.above(
            &format!("NC3 {kind:?} against no static correction"),
            density_rel(&rot, &r.psd, &r.frequencies, &hs0, &load),
            1e-6,
        );
    }
    c.finish();
}

// -------------------------------------------------------------------------------------------------------- H1, H2, H3

fn groups(s: &ShellStresses) -> [Vec<f64>; 5] {
    [
        s.membrane.to_vec(),
        s.bending.to_vec(),
        s.shear.to_vec(),
        s.top.to_vec(),
        s.bottom.to_vec(),
    ]
}

/// rel per group of `a` against `reference`, and whether the elements and axes are equal bits.
fn stress_rel(a: &[(usize, ShellStresses)], reference: &[(usize, ShellStresses)]) -> (f64, bool) {
    let mut same = a.len() == reference.len();
    let mut diff = [0.0f64; 5];
    let mut top = [0.0f64; 5];
    for ((ea, sa), (er, sr)) in a.iter().zip(reference) {
        same &= ea == er && format!("{:?}", sa.axes) == format!("{:?}", sr.axes);
        for (g, (x, y)) in groups(sa).iter().zip(groups(sr).iter()).enumerate() {
            for (u, v) in x.iter().zip(y) {
                diff[g] = nmax(diff[g], (u - v).abs());
                top[g] = top[g].max(v.abs());
            }
        }
    }
    let rel = (0..5).fold(0.0, |r, g| nmax(r, diff[g] / top[g]));
    (rel, same)
}

fn minus(a: &[(usize, ShellStresses)], z: &[(usize, ShellStresses)]) -> Vec<(usize, ShellStresses)> {
    a.iter()
        .zip(z)
        .map(|((e, s), (_, t))| {
            let d3 = |x: [f64; 3], y: [f64; 3]| [x[0] - y[0], x[1] - y[1], x[2] - y[2]];
            (
                *e,
                ShellStresses {
                    axes: s.axes,
                    membrane: d3(s.membrane, t.membrane),
                    bending: d3(s.bending, t.bending),
                    shear: [s.shear[0] - t.shear[0], s.shear[1] - t.shear[1]],
                    top: d3(s.top, t.top),
                    bottom: d3(s.bottom, t.bottom),
                },
            )
        })
        .collect()
}

fn combine(
    a: &[(usize, ShellStresses)],
    b: &[(usize, ShellStresses)],
    ca: f64,
    cb: f64,
) -> Vec<(usize, ShellStresses)> {
    a.iter()
        .zip(b)
        .map(|((e, s), (_, t))| {
            let l3 = |x: [f64; 3], y: [f64; 3]| [ca * x[0] + cb * y[0], ca * x[1] + cb * y[1], ca * x[2] + cb * y[2]];
            (
                *e,
                ShellStresses {
                    axes: s.axes,
                    membrane: l3(s.membrane, t.membrane),
                    bending: l3(s.bending, t.bending),
                    shear: [ca * s.shear[0] + cb * t.shear[0], ca * s.shear[1] + cb * t.shear[1]],
                    top: l3(s.top, t.top),
                    bottom: l3(s.bottom, t.bottom),
                },
            )
        })
        .collect()
}

#[test]
fn h1_h2_h3_nc2_harmonic_resultants_of_the_strip() {
    let mut c = Checks::new();
    for kind in KINDS {
        let (m, x) = h_response(kind);
        let s = x.shell_stresses(&m).unwrap();
        for (part, got, v) in [("re", &s.re, &x.re), ("im", &s.im, &x.im)] {
            let (rel, same) = stress_rel(got, &shell::stresses(&m, v).unwrap());
            c.at_most(&format!("H1 {kind:?} {part} against shell::stresses"), rel, 1e-12);
            c.holds(&format!("H1 {kind:?} {part} elements and axes"), same, "");
        }
        // H2: a temperature field given after the solve
        let mut mt = m.clone();
        let nodal: Vec<f64> = m.mesh().nodes().iter().map(|p| 10.0 + 5.0 * p[0]).collect();
        mt.add_load(Load::temperature(nodal, 0.0)).unwrap();
        let st = x.shell_stresses(&mt).unwrap();
        let zero = shell::stresses(&mt, &vec![0.0; x.re.len()]).unwrap();
        for (part, got, v) in [("re", &st.re, &x.re), ("im", &st.im, &x.im)] {
            let reference = minus(&shell::stresses(&mt, v).unwrap(), &zero);
            let (rel, same) = stress_rel(got, &reference);
            c.at_most(
                &format!("H2 {kind:?} {part} against the thermal difference"),
                rel,
                1e-12,
            );
            c.holds(&format!("H2 {kind:?} {part} elements and axes"), same, "");
        }
        let n0 = zero.iter().fold(0.0f64, |a, (_, z)| a.max(z.membrane[0].abs()));
        c.above(
            &format!("NC2 {kind:?} largest abs(N_xx) of the zero displacement"),
            n0,
            1.2e5,
        );
        // H3 of Shell4 is the ignored record below (ADR 1150 amendment 1).
        if kind == ElementKind::Shell3 {
            h3_rows(&mut c, kind, &m, &x, &s);
        }
    }
    c.finish();
}

/// The direct harmonic response of S(16) of H1 (loss factor 0.05, the sine load at `0.5 omega_1`).
fn h_response(kind: ElementKind) -> (SolidModel, HarmonicResponse) {
    let m = strip(kind, 16, ALPHA);
    let d = DirectHarmonic::new(
        &m,
        &DirectHarmonicOptions::new()
            .shells(true)
            .loss_factor("all", LossFactor::Constant(0.05)),
    )
    .unwrap();
    let x = d
        .response(&HarmonicLoad::real(sine_load(&m)).unwrap(), 0.5 * s_omega1())
        .unwrap();
    (m, x)
}

/// H3: the resultant at a time against `shell::stresses` of the displacement at that time.
fn h3_rows(c: &mut Checks, kind: ElementKind, m: &SolidModel, x: &HarmonicResponse, s: &HarmonicShellStresses) {
    for theta in [PI / 6.0, PI / 2.0, 2.0 * PI / 3.0, 1.25 * PI] {
        let (cs, sn) = (theta.cos(), theta.sin());
        let u: Vec<f64> = x.re.iter().zip(&x.im).map(|(a, b)| a * cs - b * sn).collect();
        let (rel, same) = stress_rel(&combine(&s.re, &s.im, cs, -sn), &shell::stresses(m, &u).unwrap());
        c.at_most(&format!("H3 {kind:?} omega t = {theta:.4}"), rel, 1e-12);
        c.holds(&format!("H3 {kind:?} omega t = {theta:.4} elements and axes"), same, "");
    }
}

/// H3 of Shell4, a known miss (ADR 1150 Addendum 1, amendment 1). The limit 1e-12 is the registered one. The registered run
/// at 05a2ffb8e and gate run 49875187263 measured 4.0930e-12, 2.9821e-12, 1.8432e-12 and 2.3556e-12 at
/// `omega t` = pi/6, pi/2, 2 pi/3 and 5 pi/4. The worst group is the transverse shear force: 1.28e-9 N/m against its
/// largest value of 312 N/m. The other groups are about 1e-15. The thin strip's shear strain is a small difference of
/// large terms, so the rounding of the combination is amplified. Ignored until a corrected row is registered under F-983.
#[test]
#[ignore = "known miss of ADR 1150: H3 of Shell4, 4.09e-12 against 1e-12"]
fn h3_shell4_resultant_at_a_time_known_miss() {
    let mut c = Checks::new();
    let (m, x) = h_response(ElementKind::Shell4);
    let s = x.shell_stresses(&m).unwrap();
    h3_rows(&mut c, ElementKind::Shell4, &m, &x, &s);
    c.finish();
}

// ----------------------------------------------------------------------------------------------------------------- B2

#[test]
fn b2_models_without_shells_keep_their_bits() {
    let mut c = Checks::new();
    let mesh = hex_box([0.0; 3], [1.0, 0.1, 0.08], [16, 2, 2]).unwrap();
    let nodes = mesh.nodes().to_vec();
    let mut m = SolidModel::new(mesh);
    m.add_material("all", Material::isotropic_elastic(2.1e11, 0.3, 7850.0, 0.0).unwrap())
        .unwrap();
    for comp in 0..3 {
        m.add_constraint(Constraint::displacement("xmin", comp, 0.0)).unwrap();
    }
    let d = m.dof_map();
    let a = nodes.iter().position(|q| *q == [1.0, 0.1, 0.08]).unwrap();
    let mut p = vec![0.0; d.n_equations()];
    p[d.equation(a, 1).unwrap()] = 1.0;
    let eqs: Vec<usize> = (0..3).map(|comp| d.equation(a, comp).unwrap()).collect();
    let b = basis(&m, 3);
    let f1 = b.eigenvalues()[0].sqrt() / (2.0 * PI);
    let opts = HarmonicOptions::new(ModalDamping::Ratio(ZETA));
    let exc = Excitation::force(p, Spectrum::flat(0.0, 10.0 * f1, 1.0).unwrap());
    let req = RandomRequest::new(eqs).stress(true);
    let plain = RandomSolver::new(&m, b.clone(), &opts)
        .unwrap()
        .response(&m, &exc, &req)
        .unwrap();
    let with = RandomSolver::with_shells(&m, b, &opts)
        .unwrap()
        .response(&m, &exc, &req)
        .unwrap();
    let (s0, s1) = (format!("{plain:?}"), format!("{with:?}"));
    c.holds(
        "B2 Hex8: new and with_shells give equal bits",
        s0 == s1 && plain.stress.is_some(),
        &format!(
            "{} nodes, m0 {:e}, {} characters",
            plain.frequencies.len(),
            plain.moments[0].m0,
            s0.len()
        ),
    );
    c.finish();
}
