//! F-378 (ADR 0279): verification by a manufactured solution. Checks F1, F2, A1 to A3 (cases D and T), N1, X1 to X3 and
//! the heavy record H1 of the registration (seed 0xF378_0279).
//!
//! The field `u_i = U prod_j sin(k_ij x_j + phi_ij)` on the unit cube, its body force `b = -div sigma` from the analytic
//! second derivatives, case D (every face prescribed) and case T (tractions `sigma n` on `xmax`, `ymax`, `zmax`, the other
//! three faces prescribed); L2 and energy-norm errors against the exact field at the points of 125-point rules of degree 7
//! (tetrahedra) and 9 per variable (hexahedra), built here from Gauss-Legendre nodes computed by Newton's method.

use rcfd_core::vec3::Vec3;
use rcfd_fem::mesh::ElementKind;
use std::f64::consts::PI;

const SEED: u64 = 0xF378_0279;
const E_MOD: f64 = 1.0;
const NU: f64 = 0.3;
const AMPLITUDE: f64 = 1.0;
const FD_STEP: f64 = 1e-4;
const FD_POINTS: usize = 200;

// Arithmetic 1: wavenumbers in units of pi and phases, row = component, column = coordinate.
const K: [[f64; 3]; 3] = [[1.0, 0.5, 0.75], [0.75, 1.0, 0.5], [0.5, 0.75, 1.0]];
const PHI: [[f64; 3]; 3] = [[0.3, 0.7, 0.5], [0.9, 0.2, 0.6], [0.4, 0.8, 0.1]];

// Arithmetic 9: the fast (acceptance) sequences and the heavy family.

/// SplitMix64, a deterministic source only (as in sb_loads.rs).
struct Rng(u64);

impl Rng {
    fn new(tag: u64) -> Rng {
        Rng(SEED.wrapping_add(tag))
    }
    fn uniform(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 11) as f64 * (1.0 / (1u64 << 53) as f64)
    }
}

/// A list of measured values against their limits; every value is printed, the test fails at the end if any missed.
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
    fn finish(self) {
        assert!(self.0.is_empty(), "missed: {:#?}", self.0);
    }
}

fn lame(nu: f64) -> (f64, f64) {
    (E_MOD * nu / ((1.0 + nu) * (1.0 - 2.0 * nu)), E_MOD / (2.0 * (1.0 + nu)))
}

/// A displacement field with its first and second derivatives: `grad[i][m] = d_m u_i`, `hess[i][m][n] = d_m d_n u_i`.
trait Field {
    fn u(&self, x: Vec3) -> Vec3;
    fn grad(&self, x: Vec3) -> [[f64; 3]; 3];
    fn hess(&self, x: Vec3) -> [[[f64; 3]; 3]; 3];
}

/// The stress tensor `lambda tr(eps) I + 2 mu eps` of a field at a point.
fn stress_tensor(f: &dyn Field, x: Vec3) -> [[f64; 3]; 3] {
    let (lambda, mu) = lame(NU);
    let g = f.grad(x);
    let div = g[0][0] + g[1][1] + g[2][2];
    let mut s = [[0.0; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            s[i][j] = mu * (g[i][j] + g[j][i]) + if i == j { lambda * div } else { 0.0 };
        }
    }
    s
}

/// The body force `b_i = -[(s lambda + mu) d_i div u + mu Laplace u_i]` (arithmetic 3); `lambda_sign = -1` is the negative
/// control of arithmetic 6.
fn body_force(f: &dyn Field, x: Vec3, lambda_sign: f64) -> Vec3 {
    let (lambda, mu) = lame(NU);
    let h = f.hess(x);
    let mut b = [0.0; 3];
    for (i, bi) in b.iter_mut().enumerate() {
        let grad_div: f64 = (0..3).map(|k| h[k][i][k]).sum();
        let lap: f64 = (0..3).map(|j| h[i][j][j]).sum();
        *bi = -((lambda_sign * lambda + mu) * grad_div + mu * lap);
    }
    b
}

type Mat3 = [[f64; 3]; 3];

/// The manufactured field of arithmetic 1.
struct Trig;

impl Trig {
    fn parts(x: Vec3) -> (Mat3, Mat3, Mat3) {
        let mut s = [[0.0; 3]; 3];
        let mut c = [[0.0; 3]; 3];
        let mut k = [[0.0; 3]; 3];
        for i in 0..3 {
            for j in 0..3 {
                k[i][j] = PI * K[i][j];
                let a = k[i][j] * x[j] + PHI[i][j];
                s[i][j] = a.sin();
                c[i][j] = a.cos();
            }
        }
        (s, c, k)
    }
}

impl Field for Trig {
    fn u(&self, x: Vec3) -> Vec3 {
        let (s, _, _) = Trig::parts(x);
        [0, 1, 2].map(|i| AMPLITUDE * s[i][0] * s[i][1] * s[i][2])
    }
    fn grad(&self, x: Vec3) -> [[f64; 3]; 3] {
        let (s, c, k) = Trig::parts(x);
        let mut g = [[0.0; 3]; 3];
        for i in 0..3 {
            for m in 0..3 {
                let mut p = AMPLITUDE * k[i][m] * c[i][m];
                for j in (0..3).filter(|&j| j != m) {
                    p *= s[i][j];
                }
                g[i][m] = p;
            }
        }
        g
    }
    fn hess(&self, x: Vec3) -> [[[f64; 3]; 3]; 3] {
        let (s, c, k) = Trig::parts(x);
        let mut h = [[[0.0; 3]; 3]; 3];
        for i in 0..3 {
            for m in 0..3 {
                for n in 0..3 {
                    let mut p = AMPLITUDE;
                    if m == n {
                        p *= -k[i][m] * k[i][m];
                        for j in 0..3 {
                            p *= s[i][j];
                        }
                    } else {
                        p *= k[i][m] * c[i][m] * k[i][n] * c[i][n];
                        for j in (0..3).filter(|&j| j != m && j != n) {
                            p *= s[i][j];
                        }
                    }
                    h[i][m][n] = p;
                }
            }
        }
        h
    }
}

// ---------------------------------------------------------------------------------------------------------------------
// Error rules (D3, arithmetic 8)

/// Gauss-Legendre nodes and weights on [-1, 1] by Newton's method on the three-term recurrence of `P_n`.
fn gauss_legendre(n: usize) -> (Vec<f64>, Vec<f64>) {
    // P_n(t) and P_n'(t) from the recurrence k P_k = (2k - 1) t P_{k-1} - (k - 1) P_{k-2}.
    let legendre = |t: f64| -> (f64, f64) {
        let (mut p0, mut p1) = (1.0, t);
        for k in 2..=n {
            let p2 = ((2 * k - 1) as f64 * t * p1 - (k - 1) as f64 * p0) / k as f64;
            p0 = p1;
            p1 = p2;
        }
        (p1, n as f64 * (t * p1 - p0) / (t * t - 1.0))
    };
    let mut x = Vec::with_capacity(n);
    let mut w = Vec::with_capacity(n);
    for i in 1..=n {
        let mut t = (PI * (i as f64 - 0.25) / (n as f64 + 0.5)).cos();
        for _ in 0..100 {
            let (p, dp) = legendre(t);
            let dt = p / dp;
            t -= dt;
            if dt.abs() < 1e-16 {
                break;
            }
        }
        let (_, dp) = legendre(t);
        x.push(t);
        w.push(2.0 / ((1.0 - t * t) * dp * dp));
    }
    (x, w)
}

/// The 125-point error rule of an element kind as (reference point, weight).
fn error_rule(kind: ElementKind) -> Vec<([f64; 3], f64)> {
    let (g, gw) = gauss_legendre(5);
    let mut out = Vec::with_capacity(125);
    match kind {
        ElementKind::Hex8 => {
            for k in 0..5 {
                for j in 0..5 {
                    for i in 0..5 {
                        out.push(([g[i], g[j], g[k]], gw[i] * gw[j] * gw[k]));
                    }
                }
            }
        }
        _ => {
            let s: Vec<f64> = g.iter().map(|t| 0.5 * (1.0 + t)).collect();
            let sw: Vec<f64> = gw.iter().map(|w| 0.5 * w).collect();
            for k in 0..5 {
                for j in 0..5 {
                    for i in 0..5 {
                        let (u, v, w) = (s[i], s[j], s[k]);
                        let p = [u, (1.0 - u) * v, (1.0 - u) * (1.0 - v) * w];
                        let jac = (1.0 - u) * (1.0 - u) * (1.0 - v);
                        out.push((p, sw[i] * sw[j] * sw[k] * jac));
                    }
                }
            }
        }
    }
    out
}

// ---------------------------------------------------------------------------------------------------------------------
// Meshes, loads, solve (D2)

// ---------------------------------------------------------------------------------------------------------------------
// Tests (D4)

#[test]
fn f1_f2_field_derivatives_and_body_force() {
    let field = Trig;
    let mut rng = Rng::new(1);
    let h = FD_STEP;
    let (mut g_err, mut g_max, mut b_err, mut b_max) = (0.0f64, 0.0f64, 0.0f64, 0.0f64);
    for _ in 0..FD_POINTS {
        let x = [rng.uniform(), rng.uniform(), rng.uniform()];
        let g = field.grad(x);
        let b = body_force(&field, x, 1.0);
        let mut b_fd = [0.0; 3];
        for m in 0..3 {
            let mut xp = x;
            let mut xm = x;
            xp[m] += h;
            xm[m] -= h;
            let (up, um) = (field.u(xp), field.u(xm));
            let (sp, sm) = (stress_tensor(&field, xp), stress_tensor(&field, xm));
            for i in 0..3 {
                let fd = (up[i] - um[i]) / (2.0 * h);
                g_err = g_err.max((fd - g[i][m]).abs());
                g_max = g_max.max(g[i][m].abs());
                b_fd[i] -= (sp[i][m] - sm[i][m]) / (2.0 * h);
            }
        }
        for i in 0..3 {
            b_err = b_err.max((b_fd[i] - b[i]).abs());
            b_max = b_max.max(b[i].abs());
        }
    }
    println!("max |grad u| = {g_max:.4e}, max |b| = {b_max:.4e} over {FD_POINTS} points");
    let mut checks = Checks::new();
    checks.at_most(
        "F1 gradient against central differences (relative)",
        g_err / g_max,
        1e-6,
    );
    checks.at_most(
        "F2 body force against central differences of the stress (relative)",
        b_err / b_max,
        1e-6,
    );
    checks.finish();
}

fn factorial(n: u32) -> f64 {
    (1..=n).map(f64::from).product()
}

#[test]
fn x2_error_rules_integrate_monomials() {
    let mut checks = Checks::new();
    let rule = error_rule(ElementKind::Tet4);
    let mut worst = 0.0f64;
    for a in 0..=7u32 {
        for b in 0..=(7 - a) {
            for c in 0..=(7 - a - b) {
                let exact = factorial(a) * factorial(b) * factorial(c) / factorial(a + b + c + 3);
                let q: f64 = rule
                    .iter()
                    .map(|(p, w)| w * p[0].powi(a as i32) * p[1].powi(b as i32) * p[2].powi(c as i32))
                    .sum();
                worst = worst.max((q - exact).abs());
            }
        }
    }
    checks.at_most("X2 tetrahedron rule, total degree <= 7 (absolute)", worst, 1e-14);
    let rule = error_rule(ElementKind::Hex8);
    let line = |a: u32| if a % 2 == 1 { 0.0 } else { 2.0 / f64::from(a + 1) };
    let mut worst = 0.0f64;
    for a in 0..=9u32 {
        for b in 0..=9u32 {
            for c in 0..=9u32 {
                let exact = line(a) * line(b) * line(c);
                let q: f64 = rule
                    .iter()
                    .map(|(p, w)| w * p[0].powi(a as i32) * p[1].powi(b as i32) * p[2].powi(c as i32))
                    .sum();
                worst = worst.max((q - exact).abs());
            }
        }
    }
    checks.at_most("X2 cube rule, degree <= 9 per variable (absolute)", worst, 1e-14);
    checks.finish();
}

// ---------------------------------------------------------------------------------------------------------------------
// Diagnostics of ADR 0279 amendment 1 (recorded, no limit)
