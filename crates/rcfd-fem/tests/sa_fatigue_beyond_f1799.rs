//! F-1799 (ADR 1855): a mean stress at or above the strength, judged and not refused. The safety factor against the closed form
//! (V2), and back in the specification that refuses (V3). Every value is printed.

use rcfd_fem::fatigue::{Equivalent, FatigueSpec, MeanStress, MeanStressCorrection, SnCurve};

const S: f64 = 4e8;
const LIFE: f64 = 1e6;

fn axial(x: f64) -> [f64; 6] {
    [x, 0.0, 0.0, 0.0, 0.0, 0.0]
}

fn spec(kind: MeanStress) -> FatigueSpec {
    let curve = SnCurve::basquin(9e8, -0.09).unwrap();
    FatigueSpec::new(curve, MeanStressCorrection::new(kind), Equivalent::VonMises).with_design_life(LIFE)
}

/// The factor by hand: the root of `f a / s + (f m / S)^n = 1`, `n` 2 for Gerber and 1 for the others.
fn by_hand(a: f64, m: f64, gerber: bool) -> f64 {
    let s = 9e8 * (2.0 * LIFE).powf(-0.09);
    let (a, m) = (a / s, m / S);
    if gerber {
        ((a * a + 4.0 * m * m).sqrt() - a) / (2.0 * m * m)
    } else {
        1.0 / (a + m)
    }
}

#[test]
fn v2_v3_the_factor_below_at_and_above_the_strength() {
    let rules = [
        (MeanStress::Goodman { ultimate: S }, false),
        (MeanStress::Gerber { ultimate: S }, true),
        (MeanStress::Soderberg { yield_strength: S }, false),
    ];
    for (kind, gerber) in rules {
        let refusing = spec(kind);
        let judging = spec(kind).judging_beyond();
        for share in [0.5, 1.0, 1.5] {
            for amplitude in [0.0, 1e7, 2e8] {
                let mean = share * S;
                let pair = |f: f64| [axial(f * (mean + amplitude)), axial(f * (mean - amplitude))];
                let [x, y] = pair(1.0);
                let r = judging.evaluate_pair(&x, &y).unwrap();
                let (got, want) = (r.safety_factor.unwrap(), by_hand(amplitude, mean, gerber));
                let off = (got / want - 1.0).abs();
                println!("{kind:?} mean {share} S, amplitude {amplitude:e}: {got} by hand {want}, {off:e} off");
                assert!(off <= 1e-12);
                let old = refusing.evaluate_pair(&x, &y);
                if share < 1.0 {
                    assert!(!r.is_beyond_strength());
                    assert_eq!(old.unwrap(), r);
                } else {
                    assert!(old.unwrap_err().to_string().contains("at or above the strength"));
                    assert!(r.is_beyond_strength());
                    assert_eq!((r.life, r.damage_per_cycle), (0.0, f64::INFINITY));
                    assert!(got <= S / mean * (1.0 + 1e-12));
                }
                // V3: without an amplitude the factor leads to the strength itself, which is refused
                if amplitude > 0.0 {
                    let [x, y] = pair(got);
                    let life = refusing.evaluate_pair(&x, &y).unwrap().life;
                    println!("  times the factor: life {life:e}, {:e} off", life / LIFE - 1.0);
                    assert!((life / LIFE - 1.0).abs() <= 1e-9);
                }
            }
        }
        // of two without end the one with the larger mean is the worse one; no strength, no judgement
        let at = |m: f64| judging.evaluate_pair(&axial(m), &axial(m)).unwrap();
        assert!(at(1.5 * S).is_worse_than(&at(1.2 * S)) && !at(1.2 * S).is_worse_than(&at(1.5 * S)));
        assert!(judging.evaluate_pair(&axial(f64::NAN), &axial(0.0)).is_err());
    }
}
