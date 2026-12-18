//! ADR 1166, F-111: the opt-in air viscosity of Kadoya, Matsunaga and Nagashima, J. Phys. Chem. Ref. Data 14, 947
//! (1985), Eq. (3), against its own Table 8 (transcription, T1), against Huber's CRC/NIST table at 300-500 K (the 1 %
//! of F-111's acceptance, V1), and the default Sutherland law as the negative control (N1). Limits and estimates are
//! registered in ADR 1166.

use rcfd_core::fluids::{air_viscosity_kadoya, air_viscosity_law, R_UNIVERSAL};

/// Molar mass of dry air, kg/mol (Kadoya et al. Table 3, p. 950).
const M_AIR: f64 = 28.9644e-3;

fn ideal_density(t: f64, p: f64) -> f64 {
    p * M_AIR / (R_UNIVERSAL * t)
}

/// Huber, CRC Handbook (NIST pub_id 926439), air at 100 kPa, uPa s (`docs/reference-data.d/0000-base.part`).
const HUBER: [(f64, f64); 3] = [(300.0, 18.5), (400.0, 23.1), (500.0, 27.1)];

#[test]
fn kadoya_eq3_reproduces_table_8_at_0p01_and_0p1_mpa() {
    // Kadoya et al. Table 8, p. 954, uPa s, at 300, 350, ..., 650 K
    let t = [300.0, 350.0, 400.0, 450.0, 500.0, 550.0, 600.0, 650.0];
    let rows: [(f64, [f64; 8]); 2] = [
        (1e4, [18.56, 20.90, 23.09, 25.16, 27.13, 29.01, 30.82, 32.56]),
        (1e5, [18.57, 20.90, 23.10, 25.17, 27.13, 29.02, 30.82, 32.57]),
    ];
    let mut worst: f64 = 0.0;
    for (p, vals) in rows {
        for (t, v) in t.iter().zip(vals) {
            let got = air_viscosity_kadoya(*t, ideal_density(*t, p)) * 1e6;
            eprintln!("T1 p = {p} Pa, T = {t} K: {got:.5} vs {v}: {:+.5}", got - v);
            worst = worst.max((got - v).abs());
        }
    }
    eprintln!("T1 max |diff| = {worst:.5} uPa s (limit 0.0051)");
    assert!(worst <= 0.0051, "T1: {worst}");
}

#[test]
fn kadoya_air_viscosity_within_1pct_of_huber_300_to_500_k() {
    for (t, m_ref) in HUBER {
        let got = air_viscosity_kadoya(t, ideal_density(t, 1e5)) * 1e6;
        let rel = got / m_ref - 1.0;
        eprintln!("V1 T = {t} K: {got:.4} vs {m_ref}: {:+.3} %", 100.0 * rel);
        assert!(rel.abs() <= 0.01, "V1 at {t} K: {rel}");
    }
    // reported, not asserted (ADR 1166)
    for (t, m_ref) in [(200.0, 13.3), (600.0, 30.8)] {
        let got = air_viscosity_kadoya(t, ideal_density(t, 1e5)) * 1e6;
        eprintln!(
            "V1 (report) T = {t} K: {got:.4} vs {m_ref}: {:+.3} %",
            100.0 * (got / m_ref - 1.0)
        );
    }
}

#[test]
fn sutherland_misses_1pct_at_500_k_against_huber_and_kadoya() {
    let t = 500.0;
    let s = air_viscosity_law().eval(t) * 1e6;
    let k = air_viscosity_kadoya(t, ideal_density(t, 1e5)) * 1e6;
    let (vs_huber, vs_kadoya) = (s / 27.1 - 1.0, s / k - 1.0);
    eprintln!(
        "N1 Sutherland at 500 K: {s:.4}; vs Huber {:+.3} %, vs Kadoya {:+.3} %",
        100.0 * vs_huber,
        100.0 * vs_kadoya
    );
    assert!(vs_huber <= -0.01 && vs_kadoya <= -0.01, "N1: {vs_huber} {vs_kadoya}");
}
