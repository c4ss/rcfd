//! Helpers shared by the VOF tests.
#![allow(dead_code)]

use rcfd_fv::vof::VofSolver;

pub const YC_REF: f64 = 1.0813;

pub const V_REF: f64 = 0.2417;

/// Area of the disc of radius `r` centred at the origin intersected with `[x0, x1] x [y0, y1]` (exact up to round-off). Copy of
/// `disc_rect` in `vof_height_function_w42b.rs` (verified there by ADR 0106 H1).
pub fn disc_rect(x0: f64, x1: f64, y0: f64, y1: f64, r: f64) -> f64 {
    let f = |x: f64| {
        let x = x.clamp(-r, r);
        0.5 * (x * (r * r - x * x).max(0.0).sqrt() + r * r * (x / r).asin())
    };
    let (a, b) = (x0.max(-r), x1.min(r));
    if a >= b || y0 >= y1 {
        return 0.0;
    }
    let mut pts = vec![a, b];
    for y in [y0, y1] {
        if y.abs() < r {
            let xb = (r * r - y * y).sqrt();
            pts.extend([-xb, xb].into_iter().filter(|&x| x > a && x < b));
        }
    }
    pts.sort_by(f64::total_cmp);
    let mut area = 0.0;
    for w in pts.windows(2) {
        let (p, q) = (w[0], w[1]);
        let m = 0.5 * (p + q);
        let sm = (r * r - m * m).max(0.0).sqrt();
        if y1.min(sm) <= y0.max(-sm) {
            continue;
        }
        let up = if y1 < sm { y1 * (q - p) } else { f(q) - f(p) };
        let lo = if y0 > -sm { y0 * (q - p) } else { -(f(q) - f(p)) };
        area += up - lo;
    }
    area
}

pub const A: f64 = 0.05715;

pub const G: f64 = 9.81;

pub const NX: usize = 120;

pub const NY: usize = 40;

/// Front position: the rightmost bottom-row cell with alpha > 0.5, interpolated linearly to alpha = 0.5 with the next cell.
pub fn front(s: &VofSolver) -> f64 {
    let dx = 12.0 * A / NX as f64;
    let a = &s.transport.alpha.values;
    let mut i = NX - 1;
    while i > 0 && a[i] <= 0.5 {
        i -= 1;
    }
    let xc = (i as f64 + 0.5) * dx;
    if i + 1 < NX && a[i] > a[i + 1] {
        xc + dx * (a[i] - 0.5) / (a[i] - a[i + 1])
    } else {
        xc
    }
}
