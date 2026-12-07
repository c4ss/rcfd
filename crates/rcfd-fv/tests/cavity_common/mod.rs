//! Helpers shared by the cavity and channel tests.
#![allow(dead_code)]

/// 4-point Lagrange interpolation on sorted abscissae.
pub fn lagrange(xs: &[f64], ys: &[f64], x: f64) -> f64 {
    let n = xs.len();
    let mut j = xs.partition_point(|&v| v < x).clamp(1, n - 1);
    j = j.saturating_sub(2).min(n - 4);
    let (px, py) = (&xs[j..j + 4], &ys[j..j + 4]);
    let mut s = 0.0;
    for a in 0..4 {
        let mut l = py[a];
        for b in 0..4 {
            if a != b {
                l *= (x - px[b]) / (px[a] - px[b]);
            }
        }
        s += l;
    }
    s
}
