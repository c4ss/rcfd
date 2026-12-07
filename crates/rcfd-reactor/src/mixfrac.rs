//! Mixture-fraction approach for non-premixed combustion (roadmap F-129): unity-Lewis adiabatic mixing of two streams,
//! equilibrium state tables over the mixture fraction `Z`, beta presumed PDF integration (exact for the piecewise-linear table
//! interpolant), the Burke-Schumann closed form, the variance source terms, and the special functions they need.
//!
//! `Z` is the mass fraction of fuel-stream material: `Z = 0` is the oxidiser stream, `Z = 1` the fuel stream. At equal diffusivities
//! the species mass fractions of an inert mixture and the enthalpy are linear in `Z` (derived in the ADR); the chemistry only moves
//! mass between species and so leaves the element mass fractions linear in `Z`.

use std::f64::consts::PI;

// ------------------------------------------------------------------------------------------------ special functions

/// `ln Gamma(x)` for `x > 0`: upward recurrence to `x >= 15` and the Stirling series.
pub fn ln_gamma(x: f64) -> f64 {
    assert!(x > 0.0, "ln_gamma needs x > 0");
    let mut x = x;
    let mut acc = 0.0;
    while x < 15.0 {
        acc += x.ln();
        x += 1.0;
    }
    let ix = 1.0 / x;
    let ix2 = ix * ix;
    let series = ix * (1.0 / 12.0 - ix2 * (1.0 / 360.0 - ix2 * (1.0 / 1260.0 - ix2 * (1.0 / 1680.0 - ix2 / 1188.0))));
    (x - 0.5) * x.ln() - x + 0.5 * (2.0 * PI).ln() + series - acc
}

fn betacf(x: f64, a: f64, b: f64) -> f64 {
    const FPMIN: f64 = 1e-300;
    let qab = a + b;
    let qap = a + 1.0;
    let qam = a - 1.0;
    let mut c = 1.0;
    let mut d = 1.0 - qab * x / qap;
    if d.abs() < FPMIN {
        d = FPMIN;
    }
    d = 1.0 / d;
    let mut h = d;
    for m in 1..200_000 {
        let m = m as f64;
        let m2 = 2.0 * m;
        let aa = m * (b - m) * x / ((qam + m2) * (a + m2));
        d = 1.0 + aa * d;
        if d.abs() < FPMIN {
            d = FPMIN;
        }
        c = 1.0 + aa / c;
        if c.abs() < FPMIN {
            c = FPMIN;
        }
        d = 1.0 / d;
        h *= d * c;
        let aa = -(a + m) * (qab + m) * x / ((a + m2) * (qap + m2));
        d = 1.0 + aa * d;
        if d.abs() < FPMIN {
            d = FPMIN;
        }
        c = 1.0 + aa / c;
        if c.abs() < FPMIN {
            c = FPMIN;
        }
        d = 1.0 / d;
        let del = d * c;
        h *= del;
        if (del - 1.0).abs() < 3e-16 {
            break;
        }
    }
    h
}

/// Regularised incomplete beta function `I_x(a, b)` (`a, b > 0`), continued fraction by the modified Lentz method.
pub fn reg_inc_beta(x: f64, a: f64, b: f64) -> f64 {
    if x <= 0.0 {
        return 0.0;
    }
    if x >= 1.0 {
        return 1.0;
    }
    let lbeta = ln_gamma(a + b) - ln_gamma(a) - ln_gamma(b);
    let bt = (lbeta + a * x.ln() + b * (-x).ln_1p()).exp();
    if x < (a + 1.0) / (a + b + 2.0) {
        bt * betacf(x, a, b) / a
    } else {
        1.0 - bt * betacf(1.0 - x, b, a) / b
    }
}

/// Error function: positive-term series `erf x = 2/sqrt(pi) e^{-x^2} sum 2^n x^{2n+1}/(1 3 ... (2n+1))` for `|x| < 2`, else `1 - erfc`.
pub fn erf(x: f64) -> f64 {
    if x < 0.0 {
        return -erf(-x);
    }
    if x < 2.0 {
        let mut term = x;
        let mut sum = x;
        let mut n = 0.0;
        while term.abs() > 1e-18 * sum.abs() {
            n += 1.0;
            term *= 2.0 * x * x / (2.0 * n + 1.0);
            sum += term;
        }
        2.0 / PI.sqrt() * (-x * x).exp() * sum
    } else {
        1.0 - erfc(x)
    }
}

/// Complementary error function: `1 - erf x` for `x < 2`, the Laplace continued fraction (modified Lentz) for `x >= 2`;
/// 0 at `+inf` and 2 at `-inf` exactly.
pub fn erfc(x: f64) -> f64 {
    if x < 2.0 {
        return 1.0 - erf(x);
    }
    if x == f64::INFINITY {
        return 0.0; // the limit: the continued fraction forms inf * 0
    }
    // erfc x = e^{-x^2}/sqrt(pi) * 1/(x + (1/2)/(x + 1/(x + (3/2)/(x + ...))))
    const FPMIN: f64 = 1e-300;
    let mut f = x;
    let mut c = x;
    let mut d = 0.0;
    for n in 1..2000 {
        let a = 0.5 * n as f64;
        d = x + a * d;
        if d.abs() < FPMIN {
            d = FPMIN;
        }
        c = x + a / c;
        if c.abs() < FPMIN {
            c = FPMIN;
        }
        d = 1.0 / d;
        let del = c * d;
        f *= del;
        if (del - 1.0).abs() < 1e-16 {
            break;
        }
    }
    (-x * x).exp() / PI.sqrt() / f
}

/// Inverse of `erfc` on `(0, 2)`: bisection to a bracket, then Newton polishing.
pub fn erfc_inv(y: f64) -> f64 {
    assert!(y > 0.0 && y < 2.0, "erfc_inv needs 0 < y < 2");
    let (mut lo, mut hi) = (-6.0_f64, 27.0_f64); // erfc decreasing
    for _ in 0..80 {
        let mid = 0.5 * (lo + hi);
        if erfc(mid) > y {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let mut x = 0.5 * (lo + hi);
    for _ in 0..4 {
        let d = -2.0 / PI.sqrt() * (-x * x).exp();
        if d == 0.0 {
            break;
        }
        x -= (erfc(x) - y) / d;
    }
    x
}

// ------------------------------------------------------------------------------------------------ tables and the beta PDF

// ------------------------------------------------------------------------------------------------ streams

// ------------------------------------------------------------------------------------------------ Burke-Schumann

// ------------------------------------------------------------------------------------------------ variance sources
