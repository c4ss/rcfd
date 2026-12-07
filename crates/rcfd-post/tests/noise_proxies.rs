//! ADR 0066 checks P1-P3 (identities and scaling exponents only; the proxies are NOT validated against measured
//! noise) and the proxy part of M5.

use rcfd_post::noise_proxies::*;

#[test]
fn p3_trailing_edge_scaling() {
    let base = trailing_edge_power(1.0, 1.2, 10.0, 0.3, 0.01, 340.0).unwrap();
    let r = |k: f64, u: f64, c: f64| trailing_edge_power(k, 1.2, u, 0.3, 0.01, c).unwrap() / base;
    assert!((r(1.0, 20.0, 340.0) / 32.0 - 1.0).abs() <= 1e-12);
    assert!((r(1.0, 10.0, 680.0) * 4.0 - 1.0).abs() <= 1e-12);
    assert!((r(2.5, 10.0, 340.0) / 2.5 - 1.0).abs() <= 1e-12);
}
