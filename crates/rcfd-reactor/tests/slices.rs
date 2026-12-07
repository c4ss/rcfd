//! ADR 0027 library-level check K12 (NASA-9).
//! Limits are those registered in the ADR before any run.

use rcfd_reactor::mech::Nasa9Range;
use rcfd_reactor::toy;

fn rel(a: f64, b: f64) -> f64 {
    (a - b).abs() / b.abs().max(1e-300)
}

// ---------- K12 ----------

#[test]
fn k12a_nasa9_consistency_and_mapping() {
    let r = Nasa9Range {
        t_low: 200.0,
        t_high: 6000.0,
        a: [1.2e3, -5.0e1, 3.1, 2.0e-3, -1.5e-7, 4.0e-11, -2.0e-15],
        b: [-8.0e3, 4.5],
    };
    let mut worst = 0.0_f64;
    for t in [400.0, 1500.0, 4000.0] {
        let h = 1.0e-3;
        let dh = ((t + h) * r.h_rt(t + h) - (t - h) * r.h_rt(t - h)) / (2.0 * h);
        let ds = (r.s_r(t + h) - r.s_r(t - h)) / (2.0 * h);
        let e1 = rel(dh, r.cp_r(t));
        let e2 = rel(ds, r.cp_r(t) / t);
        println!("K12a T {t}: d(h/RT*T)/dT vs cp/R {e1:.3e}, d(s/R)/dT vs cp/(R T) {e2:.3e} (limit 1e-7)");
        worst = worst.max(e1).max(e2);
    }
    assert!(worst <= 1e-7);
    // mapping of a NASA-7 species
    let mut m = toy::isomer(1.0, 0.0, 0.0, false);
    let sp = &mut m.species[0];
    sp.low = [3.5, -1.0e-3, 2.0e-6, -1.0e-9, 3.0e-13, -1.0e3, 3.0];
    sp.high = [2.9, 1.5e-3, -5.0e-7, 4.0e-11, -2.0e-15, -9.0e2, 5.0];
    let mut s9 = sp.clone();
    s9.nasa9 = Some(sp.to_nasa9());
    let mut worst = 0.0_f64;
    for t in [300.0, 1000.0, 3000.0] {
        worst = worst
            .max(rel(s9.cp_r(t), sp.cp_r(t)))
            .max(rel(s9.h_rt(t), sp.h_rt(t)))
            .max(rel(s9.s_r(t), sp.s_r(t)));
    }
    println!("K12a mapping: max relative difference {worst:.3e} (limit 1e-14)");
    assert!(worst <= 1e-14);
}
