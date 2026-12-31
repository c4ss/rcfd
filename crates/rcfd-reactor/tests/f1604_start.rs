//! ADR 1689, addendum 3 (F-1604), K16: the flame is found from a first speed that is far off. Closed form of ADR 1668, C1.

use rcfd_reactor::flame::*;
use rcfd_reactor::mech::{Mechanism, P_STD, R_GAS};
use rcfd_reactor::toy;

const GAMMA: f64 = 5e-5;

#[test]
fn k16_the_flame_is_found_from_a_first_speed_that_is_far_off() {
    // A + 2 B => 3 B with rate k T^3: the source of B is K c^2 (1 - c) and the flux of the front sqrt(gamma K / 2)
    let (k_cgs, w) = (1.8e5, 0.020);
    let text = format!("ELEMENTS X/20.0/ END\nSPECIES A B END\nREACTIONS\nA + 2B => 3B  {k_cgs:E} 3.0 0.0\nEND\n");
    let e = [("A", 0.0, 4.0), ("B", -3150.0, 24.0)].map(|(n, h, s)| (n, vec![("X", 1.0)], 3.5, h, s));
    let mech = Mechanism::from_chemkin(&text, Some(&toy::thermo_text(&e))).unwrap();
    let exact = (0.5 * GAMMA * k_cgs * 1e-12 * w * (P_STD / R_GAS).powi(3)).sqrt();
    let fresh = Fresh {
        p: P_STD,
        t: 300.0,
        y: vec![1.0, 0.0],
    };
    let speed = exact / (P_STD * w / (R_GAS * fresh.t));
    let mut missed = Vec::new();
    for factor in [1.0 / 64.0, 1.0 / 16.0, 0.25, 1.0, 4.0, 16.0] {
        let o = FlameOptions {
            speed_guess: factor * speed,
            grad: 0.02,
            curv: 0.03,
            ..FlameOptions::default()
        };
        match solve(&mech, &Model::Constant(GAMMA), &fresh, &o) {
            Ok(f) => {
                let e = f.m[0] / exact - 1.0;
                println!(
                    "K16 first speed {factor} times the exact one: relative error {e:e}, steps {}",
                    f.time_steps
                );
                if e.abs() > 1e-3 {
                    missed.push(factor);
                }
            }
            Err(e) => {
                println!("K16 first speed {factor} times the exact one: {e}");
                missed.push(factor);
            }
        }
    }
    assert!(missed.is_empty(), "K16 missed at {missed:?}");
}
