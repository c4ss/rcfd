//! F-1013 (ADR 0919): the Dirlik coefficients, density and broadband rate of F-566 (ADR 0497) against a published
//! statement that was read: H. Sun et al., arXiv:2311.07114v1, Eqs. 7, 8 and 9 (source 1), and the density of ranges of
//! arXiv:2311.15411, Eq. 10 (source 2). The source's equations are written here from the page, not from the library; the
//! moments of five block spectra feed both routes. Every row is printed.

use rcfd_fem::fatigue::{broadband_damage_rate, dirlik_coefficients};

struct Checks(Vec<String>);

impl Checks {
    fn row(&mut self, name: &str, ok: bool, detail: String) {
        println!("{name}: {detail} {}", if ok { "met" } else { "MISSED" });
        if !ok {
            self.0.push(format!("{name}: {detail}"));
        }
    }
    /// `rel(a, b) <= lim`, finite.
    fn rel_at_most(&mut self, name: &str, a: f64, b: f64, lim: f64) {
        let r = rel(a, b);
        self.row(
            name,
            r.is_finite() && r <= lim,
            format!("code {a:.17e} source {b:.17e} rel {r:.3e} (<= {lim:e})"),
        );
    }
    /// `rel(a, b) >= lim`, finite.
    fn rel_at_least(&mut self, name: &str, a: f64, b: f64, lim: f64) {
        let r = rel(a, b);
        self.row(
            name,
            r.is_finite() && r >= lim,
            format!("code {a:.17e} other {b:.17e} rel {r:.3e} (>= {lim:e})"),
        );
    }
}

fn rel(a: f64, b: f64) -> f64 {
    (a - b).abs() / b.abs()
}

/// A block `(f1, f2, A)` of a spectrum: one-sided `G(f) = A` on `[f1, f2]` Hz.
type Block = (f64, f64, f64);

/// The registered spectra (ADR 0919), summed over the blocks.
const SPECTRA: [(&str, &[Block]); 5] = [
    ("P1", &[(10.0, 20.0, 1.0)]),
    ("P2", &[(1.0, 100.0, 1.0)]),
    ("P3", &[(10.0, 12.0, 1.0), (90.0, 100.0, 0.05)]),
    ("P4", &[(5.0, 6.0, 1.0), (30.0, 33.0, 0.2), (200.0, 220.0, 0.002)]),
    ("P5", &[(10.0, 11.0, 1.0), (30.0, 31.0, 0.01)]),
];

/// `m_k = sum A (f2^(k+1) - f1^(k+1))/(k + 1)`, `k = 0, 1, 2, 4`.
fn moments(blocks: &[Block]) -> [f64; 4] {
    let m = |k: i32| -> f64 {
        blocks
            .iter()
            .map(|&(f1, f2, a)| a * (f2.powi(k + 1) - f1.powi(k + 1)) / f64::from(k + 1))
            .sum()
    };
    [m(0), m(1), m(2), m(4)]
}

/// Source 1, Eq. 8 (and Eq. 4 for `alpha_2`), as printed: `(x_m, alpha_2, D1, D2, D3, Q, R)`.
fn source1_eq8(m0: f64, m1: f64, m2: f64, m4: f64, q_factor: f64) -> [f64; 7] {
    let x_m = (m1 / m0) * (m2 / m4).sqrt();
    let a2 = m2 / (m0 * m4).sqrt();
    let d1 = 2.0 * (x_m - a2 * a2) / (1.0 + a2 * a2);
    let r = (a2 - x_m - d1 * d1) / (1.0 - a2 - d1 + d1 * d1);
    let d2 = (1.0 - a2 - d1 + d1 * d1) / (1.0 - r);
    let d3 = 1.0 - d1 - d2;
    let q = q_factor * (a2 - d3 - (d2 * r)) / d1;
    [x_m, a2, d1, d2, d3, q, r]
}

/// Source 2, Eq. 10: `G1, G2, G3, Q` as printed; `R` by source 1, Eq. 8 (source 2 prints a product, a misprint).
fn source2_g(m0: f64, m1: f64, m2: f64, m4: f64) -> [f64; 5] {
    let x_m = (m1 / m0) * (m2 / m4).sqrt();
    let a2 = m2 / (m0 * m4).sqrt();
    let g1 = 2.0 * (x_m - a2 * a2) / (1.0 + a2 * a2);
    let r = (a2 - x_m - g1 * g1) / (1.0 - a2 - g1 + g1 * g1);
    let g2 = (1.0 - a2 - g1 + g1 * g1) / (1.0 - r);
    let g3 = 1.0 - g1 - g2;
    let q = 1.25 * (a2 - g3 - g2 * r) / g1;
    [g1, g2, g3, q, r]
}

/// Source 1, Eq. 7: the density of the rainflow amplitude `S`, `Z = S/sigma_X`.
fn source1_eq7(c: &[f64; 7], sigma: f64, s: f64) -> f64 {
    let [_, _, d1, d2, d3, q, r] = *c;
    let z = s / sigma;
    (1.0 / sigma)
        * (d1 / q * (-z / q).exp() + d2 * z / (r * r) * (-z * z / (2.0 * r * r)).exp() + d3 * z * (-z * z / 2.0).exp())
}

/// Source 2, Eq. 10: the density of the stress range `S`, `Z = S/(2 sqrt m0)`.
fn source2_eq10(g: &[f64; 5], m0: f64, s: f64) -> f64 {
    let [g1, g2, g3, q, r] = *g;
    let z = s / (2.0 * m0.sqrt());
    1.0 / (2.0 * m0.sqrt())
        * (g1 / q * (-z / q).exp() + g2 * z / (r * r) * (-z * z / (2.0 * r * r)).exp() + g3 * z * (-z * z / 2.0).exp())
}

/// `Gamma(1 + k)` and `Gamma(1 + k/2)` in closed form for `k = 3, 5`.
fn gammas(k: i32) -> (f64, f64) {
    let sp = std::f64::consts::PI.sqrt();
    match k {
        3 => (6.0, 3.0 * sp / 4.0),
        5 => (120.0, 15.0 * sp / 8.0),
        _ => unreachable!(),
    }
}

/// The bracket of source 1, Eq. 9; `abs_r` replaces `R^k` by `|R|^k` (ADR 0919, the derivation).
fn source1_eq9_bracket(c: &[f64; 7], k: i32, abs_r: bool) -> f64 {
    let [_, _, d1, d2, d3, q, r] = *c;
    let (g1k, g1k2) = gammas(k);
    let rk = if abs_r { r.abs().powi(k) } else { r.powi(k) };
    d1 * q.powi(k) * g1k + std::f64::consts::SQRT_2.powi(k) * g1k2 * (d2 * rk + d3)
}

/// Source 1, Eq. 9: `(nu_p/C) sigma_X^k [...]`, `nu_p = sqrt(m4/m2)` in Hz moments, `sigma_X = sqrt(m0)`.
fn source1_eq9(mo: &[f64; 4], c: &[f64; 7], k: i32, cc: f64, abs_r: bool) -> f64 {
    let [m0, _, m2, m4] = *mo;
    (m4 / m2).sqrt() / cc * m0.sqrt().powi(k) * source1_eq9_bracket(c, k, abs_r)
}

const NAMES: [&str; 7] = ["x_m", "gamma", "D1", "D2", "D3", "Q", "R"];
const Z_POINTS: [f64; 6] = [0.1, 0.5, 1.0, 2.0, 3.0, 5.0];
const C_CURVE: f64 = 1e12;

#[test]
fn s1_coefficients_against_the_source() {
    let mut ch = Checks(Vec::new());
    for (name, blocks) in SPECTRA {
        let [m0, m1, m2, m4] = moments(blocks);
        let k = dirlik_coefficients(m0, m1, m2, m4).unwrap();
        let code = [k.x_m, k.gamma, k.d1, k.d2, k.d3, k.q, k.r];
        let src = source1_eq8(m0, m1, m2, m4, 1.25);
        // C1: each coefficient against source 1, Eq. 8.
        for i in 0..7 {
            ch.rel_at_most(&format!("C1 {name} {}", NAMES[i]), code[i], src[i], 1e-12);
        }
        // N1: Q with 1.25 (1 + 1e-9) is told from the library's Q.
        let off = source1_eq8(m0, m1, m2, m4, 1.25 * (1.0 + 1e-9));
        ch.rel_at_least(&format!("N1 {name} Q of 1.25 (1 + 1e-9)"), k.q, off[5], 1e-10);
    }
    assert!(ch.0.is_empty(), "missed: {:?}", ch.0);
}

#[test]
fn s2_density_moment_and_rate_against_the_source() {
    let mut ch = Checks(Vec::new());
    for (name, blocks) in SPECTRA {
        let mo = moments(blocks);
        let [m0, m1, m2, m4] = mo;
        let k = dirlik_coefficients(m0, m1, m2, m4).unwrap();
        let src = source1_eq8(m0, m1, m2, m4, 1.25);
        let g = source2_g(m0, m1, m2, m4);
        let sigma = m0.sqrt();
        for z in Z_POINTS {
            let code = k.density(z) / sigma;
            // C2: source 1, Eq. 7, at the amplitude S = z sigma_X.
            ch.rel_at_most(
                &format!("C2 {name} z {z}"),
                code,
                source1_eq7(&src, sigma, z * sigma),
                1e-12,
            );
            // C3: source 2, Eq. 10, at the range S = 2 z sqrt(m0), times 2.
            ch.rel_at_most(
                &format!("C3 {name} z {z}"),
                code,
                2.0 * source2_eq10(&g, m0, 2.0 * z * m0.sqrt()),
                1e-12,
            );
        }
        let negative_r = src[6] < 0.0;
        let id = if negative_r { "C5" } else { "C4" };
        for kk in [3, 5] {
            // C4 (R > 0): source 1, Eq. 9 as printed; C5 (R < 0): with |R|^k.
            let m = f64::from(kk);
            ch.rel_at_most(
                &format!("{id} {name} E[Z^{kk}]"),
                k.amplitude_moment(m).unwrap(),
                source1_eq9_bracket(&src, kk, negative_r),
                1e-12,
            );
            ch.rel_at_most(
                &format!("{id} {name} rate k {kk}"),
                broadband_damage_rate(m0, m1, m2, m4, m, C_CURVE).unwrap(),
                source1_eq9(&mo, &src, kk, C_CURVE, negative_r),
                1e-12,
            );
        }
        if negative_r {
            // X1: the literal R^k of source 1, Eq. 9 is told from the library's rate.
            ch.rel_at_least(
                &format!("X1 {name} literal R^3"),
                broadband_damage_rate(m0, m1, m2, m4, 3.0, C_CURVE).unwrap(),
                source1_eq9(&mo, &src, 3, C_CURVE, false),
                1e-6,
            );
        }
    }
    assert!(ch.0.is_empty(), "missed: {:?}", ch.0);
}
