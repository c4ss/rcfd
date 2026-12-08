//! F-566 (ADR 0882): check G1, the refusal of `gamma = m2/sqrt(m0 m4) > 1` (the Cauchy-Schwarz bound `m2^2 <= m0 m4`) by the
//! broadband rate of ADR 0497, told from the refusal of a Dirlik coefficient out of range by its text. Every row is printed.

use rcfd_fem::fatigue::{broadband_damage_rate, broadband_damage_rate_curve, dirlik_coefficients, SnCurve};
use rcfd_fem::random::Moments;
use rcfd_fem::FemError;

struct Checks(Vec<String>);

impl Checks {
    fn holds(&mut self, name: &str, ok: bool, detail: &str) {
        println!("{name}: {detail} {}", if ok { "met" } else { "MISSED" });
        if !ok {
            self.0.push(format!("{name}: {detail}"));
        }
    }
}

/// Refused by the gamma test: key `"broadband"`, the text contains `gamma = m2/sqrt(m0 m4)` and `exceeds 1` and does not
/// contain `Dirlik coefficient`.
fn by_gamma_test<T: std::fmt::Debug>(r: rcfd_fem::Result<T>) -> (bool, String) {
    match r {
        Ok(v) => (false, format!("accepted: {v:?}")),
        Err(e) => {
            let s = format!("{e}");
            let key_ok = matches!(&e, FemError::InvalidValue { key, .. } if *key == "broadband");
            let ok = key_ok
                && s.contains("gamma = m2/sqrt(m0 m4)")
                && s.contains("exceeds 1")
                && !s.contains("Dirlik coefficient");
            (ok, s)
        }
    }
}

#[test]
fn g1_gamma_refusal_names_the_cauchy_schwarz_bound() {
    let mut c = Checks(Vec::new());
    let (m0, m1, m2) = (4.0e-7, 4.0e-5, 5.0e-3);
    // G1a: gamma = 250.
    let m4 = 1.0e-3;
    let (ok, msg) = by_gamma_test(broadband_damage_rate(m0, m1, m2, m4, 3.0, 1.0));
    c.holds("G1a broadband_damage_rate, gamma 250", ok, &msg);
    // G1b: the same moments through the other entries.
    let (ok, msg) = by_gamma_test(dirlik_coefficients(m0, m1, m2, m4));
    c.holds("G1b dirlik_coefficients, gamma 250", ok, &msg);
    let curve = SnCurve::power(3.0, 1.0).unwrap();
    let (ok, msg) = by_gamma_test(broadband_damage_rate_curve(m0, m1, m2, m4, &curve));
    c.holds("G1b broadband_damage_rate_curve, gamma 250", ok, &msg);
    let mut mo = Moments::default();
    mo.m0 = m0;
    mo.m1 = m1;
    mo.m2 = m2;
    mo.m4 = m4;
    let (ok, msg) = by_gamma_test(mo.broadband_damage_rate(3.0, 1.0));
    c.holds("G1b Moments::broadband_damage_rate, gamma 250", ok, &msg);
    // G1c: gamma = 1 + 1e-9, above the bound's 1 + 1e-12.
    let m4c = m2 * m2 / (m0 * (1.0 + 1e-9) * (1.0 + 1e-9));
    let gc = m2 / (m0 * m4c).sqrt();
    let (ok, msg) = by_gamma_test(broadband_damage_rate(m0, m1, m2, m4c, 3.0, 1.0));
    c.holds(&format!("G1c broadband_damage_rate, gamma {gc:.12}"), ok, &msg);
    // G1d (positive control): admissible moments are accepted.
    let r = broadband_damage_rate(m0, m1, m2, 116.0, 3.0, 1.0);
    let ok = matches!(r, Ok(v) if v.is_finite() && v > 0.0);
    c.holds(
        "G1d the base moments of C7 accepted (gamma 0.734)",
        ok,
        &format!("{r:?}"),
    );
    assert!(c.0.is_empty(), "missed: {:?}", c.0);
}
