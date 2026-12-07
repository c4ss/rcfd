//! ADR 0053 Part 2 (F-129): the special functions behind the mixture-fraction tools (ln Gamma, the regularised incomplete
//! beta function, erf and the inverse of erfc). The limits are those registered in the ADR.

use rcfd_reactor::mixfrac::*;
use std::f64::consts::PI;

// ------------------------------------------------------------------------------------------------ the Burke-Schumann toy

// ------------------------------------------------------------------------------------------------ B1 .. B7

#[test]
fn b3_special_functions() {
    let rel = |a: f64, b: f64| (a - b).abs() / b.abs();
    let mut w = 0.0_f64;
    w = w.max(rel(ln_gamma(5.0), 24.0_f64.ln()));
    w = w.max(rel(ln_gamma(0.5).exp(), PI.sqrt()));
    // Gamma(21/2) = 19!!/2^10 sqrt(pi) = 654729075 sqrt(pi)/1024 (the ADR text printed 945 sqrt(pi)/1024, a transcription slip: that is Gamma(11/2)/32)
    w = w.max(rel(ln_gamma(10.5).exp(), 654729075.0 * PI.sqrt() / 1024.0));
    println!("B3 ln Gamma worst relative error {w:.3e} (1e-13)");
    assert!(w <= 1e-13);
    let mut wi = 0.0_f64;
    for &x in &[0.05, 0.3, 0.5, 0.77, 0.95] {
        wi = wi.max((reg_inc_beta(x, 1.0, 1.0) - x).abs());
        wi = wi.max((reg_inc_beta(x, 2.0, 1.0) - x * x).abs());
        wi = wi.max((reg_inc_beta(x, 1.0, 3.0) - (1.0 - (1.0 - x).powi(3))).abs());
        wi = wi.max((reg_inc_beta(x, 0.5, 0.5) - 2.0 / PI * x.sqrt().asin()).abs());
        for &(a, b) in &[(2.3, 4.1), (0.7, 5.5), (12.0, 3.0), (0.2, 0.4)] {
            wi = wi.max((reg_inc_beta(x, a, b) - (1.0 - reg_inc_beta(1.0 - x, b, a))).abs());
        }
    }
    println!("B3 incomplete beta worst absolute error {wi:.3e} (1e-12)");
    assert!(wi <= 1e-12);
    let e1 = rel(erf(1.0), 0.8427007929497149);
    let mut we = 0.0_f64;
    for &y in &[1e-8, 1e-4, 0.01, 0.1, 0.4, 0.9, 1.0, 1.3, 1.9, 1.999] {
        let x = erfc_inv(y);
        we = we.max(rel(erfc(x), y));
    }
    println!("B3 erf(1) relative error {e1:.3e} (1e-12); erfc round trip worst {we:.3e} (1e-12)");
    assert!(e1 <= 1e-12);
    assert!(we <= 1e-12);
}
