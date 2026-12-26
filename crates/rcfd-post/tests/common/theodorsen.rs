//! Theodorsen's oscillating section (NACA Report 496, equations (XI), (XVIII) and (XX), without aileron): C(k), lift and
//! moment. One place for F-1055 (ADR 1576) and F-1053 (ADR 1577).
#![allow(dead_code)]

use std::f64::consts::PI;

pub type C = (f64, f64);
pub fn add(a: C, b: C) -> C {
    (a.0 + b.0, a.1 + b.1)
}
pub fn sub(a: C, b: C) -> C {
    (a.0 - b.0, a.1 - b.1)
}
pub fn mul(a: C, b: C) -> C {
    (a.0 * b.0 - a.1 * b.1, a.0 * b.1 + a.1 * b.0)
}
pub fn scale(a: C, s: f64) -> C {
    (a.0 * s, a.1 * s)
}
pub fn div(a: C, b: C) -> C {
    scale(mul(a, (b.0, -b.1)), 1.0 / (b.0 * b.0 + b.1 * b.1))
}
pub fn abs(a: C) -> f64 {
    a.0.hypot(a.1)
}
pub fn deg(a: C) -> f64 {
    a.1.atan2(a.0).to_degrees()
}
pub fn sqrt(a: C) -> C {
    let r = abs(a).sqrt();
    let (s, c) = (0.5 * a.1.atan2(a.0)).sin_cos();
    (r * c, r * s)
}
pub const ONE: C = (1.0, 0.0);

// ---- the closed form ----------------------------------------------------------------------

/// `K1(z)/(K0(z) + K1(z))` from `K0 = c int e^(-u^2)/r du` and `K1 = c int 2 u^2 e^(-u^2) r du` with `r = sqrt(1 + u^2/(2 z))`,
/// by the trapezoid rule, whose integrands are smooth and even. The step resolves the branch points at `u^2 = -2 z`, so it
/// goes down with `|z|`.
pub fn theodorsen(z: C) -> C {
    let h = (0.05 * abs(z).sqrt()).min(0.01);
    let (mut a, mut b) = ((0.0, 0.0), (0.0, 0.0));
    for i in 0..(7.0 / h) as usize {
        let u = i as f64 * h;
        let w = if i == 0 { 0.5 * h } else { h } * (-u * u).exp();
        let r = sqrt(add(ONE, div((u * u, 0.0), scale(z, 2.0))));
        a = add(a, scale(div(ONE, r), w));
        b = add(b, scale(r, 2.0 * u * u * w));
    }
    div(b, add(a, b))
}

/// Lift (up) and moment (nose up, about the axis `a`) per radian of pitch, with `h` half chords of heave (down) per radian,
/// for the time factor `z` (`i k`, or the symbol of a time scheme).
pub fn closed_form(z: C, h: C, a: f64) -> (C, C) {
    let (c, z2) = (theodorsen(z), mul(z, z));
    let q = add(add(mul(z, h), ONE), scale(z, 0.5 - a));
    let cq = mul(c, q);
    let lift = add(scale(sub(add(mul(z2, h), z), scale(z2, a)), PI), scale(cq, 2.0 * PI));
    let added = sub(sub(scale(mul(z2, h), a), scale(z, 0.5 - a)), scale(z2, 0.125 + a * a));
    (lift, add(scale(added, PI), scale(cq, 2.0 * PI * (a + 0.5))))
}
