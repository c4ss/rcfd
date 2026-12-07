//! F-534 (ADR 0453): rainflow residue guard and the Gerber compressive-mean message. Checks P1, P2, G1 to G3.

use rcfd_fem::fatigue::{MeanStress, MeanStressCorrection};
use rcfd_fem::FemError;

const SU: f64 = 600e6;
const SY: f64 = 400e6;

fn parts(e: &FemError) -> (&'static str, String) {
    match e {
        FemError::InvalidValue { key, reason } => (key, reason.clone()),
        _ => ("", e.to_string()),
    }
}

#[test]
fn g2_refusal_message() {
    let gerb = MeanStressCorrection::new(MeanStress::Gerber { ultimate: SU });
    let good = MeanStressCorrection::new(MeanStress::Goodman { ultimate: SU });
    let sode = MeanStressCorrection::new(MeanStress::Soderberg { yield_strength: SY });
    for (name, k, sm, strength) in [
        ("Goodman", good, SU, SU),
        ("Gerber", gerb, SU, SU),
        ("Soderberg", sode, SY, SY),
    ] {
        let e = k.equivalent_amplitude(100e6, sm).expect_err("G2 must be refused");
        let (key, msg) = parts(&e);
        let want =
            format!("mean stress {sm:e} at or above the strength {strength:e} ({name}): no equivalent amplitude");
        assert_eq!(key, "mean stress");
        assert!(!msg.contains("in modulus"), "G2 {msg}");
        assert!(msg.contains(&want), "G2 {msg} vs {want}");
        println!("G2 {name}: met");
    }
}
