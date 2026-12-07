//! Checks M1-M9 of ADR 0040: interfacial mass-transfer closures against hand values, invariants and closed forms.

use rcfd_core::iapws::saturation_pressure;
use rcfd_fv::masstransfer::*;

struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> f64 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((self.0 >> 11) as f64) / ((1u64 << 53) as f64)
    }
}

fn rel(a: f64, b: f64) -> f64 {
    (a - b).abs() / b.abs().max(1e-300)
}

#[test]
fn m1_lee_exact_values_and_signs() {
    let m = LeeModel {
        c_evap: 0.1,
        c_cond: 0.2,
    };
    let r = m.rate(0.6, 0.4, 958.0, 0.6, 380.0, 373.15).unwrap();
    assert!(rel(r, 0.1 * 0.6 * 958.0 * (380.0 - 373.15) / 373.15) <= 1e-14, "{r}");
    let c = m.rate(0.7, 0.3, 958.0, 0.6, 360.0, 373.15).unwrap();
    assert!(rel(c, -0.2 * 0.3 * 0.6 * (373.15 - 360.0) / 373.15) <= 1e-14, "{c}");
    assert_eq!(m.rate(0.5, 0.5, 958.0, 0.6, 373.15, 373.15).unwrap(), 0.0);
    for i in 0..200 {
        let t = 343.15 + 0.3 * i as f64;
        let r = m.rate(0.5, 0.5, 958.0, 0.6, t, 373.15).unwrap();
        assert_eq!(r > 0.0, t > 373.15, "t = {t}");
        assert_eq!(r < 0.0, t < 373.15, "t = {t}");
    }
    assert_eq!(m.rate(0.0, 1.0, 958.0, 0.6, 400.0, 373.15).unwrap(), 0.0);
    assert_eq!(m.rate(1.0, 0.0, 958.0, 0.6, 350.0, 373.15).unwrap(), 0.0);
    let r1 = m.rate(0.6, 0.4, 958.0, 0.6, 383.15, 373.15).unwrap();
    let r2 = m.rate(0.6, 0.4, 958.0, 0.6, 393.15, 373.15).unwrap();
    assert!(rel(r2, 2.0 * r1) <= 1e-14);
}

#[test]
fn m3_hertz_knudsen_schrage() {
    let (mm, tl, ps, pv, ai) = (0.018015, 373.15, 101325.0, 95000.0, 100.0);
    let pre = (mm / (2.0 * std::f64::consts::PI * 8.314462618)).sqrt();
    let s = HertzKnudsen {
        sigma: 0.8,
        molar_mass: mm,
        schrage: true,
    };
    let hand = (2.0 * 0.8 / (2.0 - 0.8)) * pre * (101325.0 - 95000.0) / 373.15f64.sqrt() * 100.0;
    assert!(rel(s.rate(ps, tl, pv, tl, ai).unwrap(), hand) <= 1e-14);
    let p = HertzKnudsen { schrage: false, ..s };
    assert!(
        rel(
            p.rate(ps, tl, pv, tl, ai).unwrap(),
            0.8 * pre * (101325.0 - 95000.0) / 373.15f64.sqrt() * 100.0
        ) <= 1e-14
    );
    assert_eq!(s.flux(ps, tl, ps, tl).unwrap(), 0.0);
    assert!(s.flux(ps, tl, 1.1 * ps, tl).unwrap() < 0.0);
    // maximum one-way flux equals the kinetic-theory expression 0.25 n m vbar
    let one = HertzKnudsen {
        sigma: 1.0,
        molar_mass: mm,
        schrage: false,
    };
    let j = one.flux(ps, tl, 0.0, tl).unwrap();
    let kinetic = 0.25 * (ps * mm / (8.314462618 * tl)) * (8.0 * 8.314462618 * tl / (std::f64::consts::PI * mm)).sqrt();
    assert!(rel(j, kinetic) <= 1e-13, "{j} vs {kinetic}");
    // temperature jump with the IF97 saturation pressure: hotter liquid evaporates into saturated vapour at the cooler temperature
    let (t_v, t_l) = (373.15, 374.15);
    let p_v = saturation_pressure(t_v).unwrap();
    let j = s.flux(saturation_pressure(t_l).unwrap(), t_l, p_v, t_v).unwrap();
    assert!(j > 0.0);
    let j0 = s.flux(saturation_pressure(t_v).unwrap(), t_v, p_v, t_v).unwrap();
    assert_eq!(j0, 0.0);
}

#[test]
fn m2_conservation_all_models() {
    let lee = LeeModel {
        c_evap: 0.1,
        c_cond: 0.3,
    };
    let hks = HertzKnudsen {
        sigma: 0.7,
        molar_mass: 0.018015,
        schrage: true,
    };
    let mut rng = Lcg(7);
    for _ in 0..2000 {
        let h_fg = 2.0e6 + 5.0e5 * rng.next();
        let a_l = rng.next();
        let a_v = 1.0 - a_l;
        let t = 330.0 + 80.0 * rng.next();
        let t_sat = 373.0;
        let s = lee.source(a_l, a_v, 958.0, 0.6, t, t_sat, h_fg).unwrap();
        assert_eq!(s.liquid + s.vapour, 0.0);
        assert_eq!(s.energy, -s.rate() * h_fg);
        assert_eq!(s.rate() > 0.0, t > t_sat);

        let p_v = 5.0e4 + 1.0e5 * rng.next();
        let psat = 1.0e5;
        let s = hks.source(psat, t, p_v, t, 50.0 + 100.0 * rng.next(), h_fg).unwrap();
        assert_eq!(s.liquid + s.vapour, 0.0);
        assert_eq!(s.energy, -s.rate() * h_fg);
        assert_eq!(s.rate() > 0.0, p_v < psat);
    }
}

#[test]
fn m6_henry() {
    let h = Henry {
        h0: 4.3e9,
        t0: 298.15,
        c: 1700.0,
    };
    assert_eq!(h.at(298.15).unwrap(), 4.3e9);
    let (u1, u2) = (1.0 / 330.0 - 5e-7, 1.0 / 330.0 + 5e-7);
    let slope = ((h.at(1.0 / u1).unwrap()).ln() - (h.at(1.0 / u2).unwrap()).ln()) / (u1 - u2);
    assert!(rel(slope, -1700.0) <= 1e-6, "{slope}");
    let mut last = 0.0;
    for i in 0..100 {
        let v = h.at(280.0 + i as f64).unwrap();
        assert!(v > last);
        last = v;
    }
    let flat = Henry { c: 0.0, ..h };
    for t in [250.0, 300.0, 400.0] {
        assert_eq!(flat.at(t).unwrap(), 4.3e9);
    }
    let x = h.liquid_fraction(0.21, 1.0e5, 298.15).unwrap();
    assert!(rel(x, 0.21 * 1.0e5 / 4.3e9) <= 1e-14);
}

#[test]
fn m9_located_input_errors() {
    let lee = LeeModel {
        c_evap: 0.1,
        c_cond: 0.1,
    };
    assert!(lee
        .rate(1.5, 0.0, 958.0, 0.6, 380.0, 373.0)
        .unwrap_err()
        .contains("alpha_l"));
    assert!(lee
        .rate(0.5, 0.5, 0.0, 0.6, 380.0, 373.0)
        .unwrap_err()
        .contains("rho_l"));
    assert!(lee
        .rate(0.5, 0.5, 958.0, 0.6, 380.0, 0.0)
        .unwrap_err()
        .contains("t_sat"));
    assert!(lee
        .rate(0.5, 0.5, 958.0, 0.6, f64::NAN, 373.0)
        .unwrap_err()
        .contains('t'));
    let neg = LeeModel {
        c_evap: -1.0,
        c_cond: 0.1,
    };
    assert!(neg
        .rate(0.5, 0.5, 958.0, 0.6, 380.0, 373.0)
        .unwrap_err()
        .contains("c_evap"));
    for sigma in [0.0, 1.5, f64::NAN, -0.1] {
        let h = HertzKnudsen {
            sigma,
            molar_mass: 0.018,
            schrage: true,
        };
        assert!(h.flux(1e5, 373.0, 1e5, 373.0).unwrap_err().contains("sigma"));
    }
    let h = HertzKnudsen {
        sigma: 1.0,
        molar_mass: 0.018,
        schrage: false,
    };
    assert!(h.flux(1e5, 373.0, -1.0, 373.0).unwrap_err().contains("p_v"));
    assert!(h.source(1e5, 373.0, 9e4, 373.0, 1.0, 0.0).unwrap_err().contains("h_fg"));
    assert!(Henry {
        h0: 0.0,
        t0: 298.0,
        c: 0.0
    }
    .at(300.0)
    .unwrap_err()
    .contains("h0"));
}
