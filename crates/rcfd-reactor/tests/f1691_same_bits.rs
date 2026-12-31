//! ADR 1776 (F-1691), L5: prints the flames from the default first speed bit by bit. The hosted run compares the lines of the commit
//! before the change with those after it; bits differ between systems, so none are kept here.

use rcfd_reactor::flame::*;

mod f1691_states;
use f1691_states::*;

#[test]
#[ignore = "thirteen flames, several minutes; ADR 1776 says how it is run"]
fn l5_the_flames_from_the_default_first_speed() {
    let Some((m, model)) = gri() else { return };
    for s in STATES {
        eprintln!("STATE {s:?}");
        let f = solve(&m, &model, &fresh(&m, s), &FlameOptions::default()).unwrap();
        let (v, bits) = (f.speed(), f.speed().to_bits());
        println!(
            "L5 {s:?}: {v} m/s, bits {bits:x}, {} nodes, {} steps",
            f.x.len(),
            f.time_steps
        );
        assert!(v.is_finite() && v > 0.0);
    }
}
