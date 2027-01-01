//! F-1796 (ADR 1852), row H1: the law of the wall for heat at its two ends.

use rcfd_turb::wall::SpaldingLaw;

#[test]
fn h1_the_law_of_the_wall_for_heat_at_its_two_ends() {
    let law = SpaldingLaw::default();
    let mut off: f64 = 0.0;
    for y_plus in [0.3, 1.0, 5.0, 11.0, 30.0, 100.0, 1000.0] {
        let u_plus = law.u_plus(y_plus);
        for pr in [0.71, 0.9, 5.0] {
            off = off.max((law.t_plus(u_plus, pr, pr) / (pr * u_plus) - 1.0).abs());
        }
    }
    // far inside the viscous layer the eddy viscosity is of the order (kappa u+)^3
    for pr in [0.71, 5.0] {
        let u_plus = law.u_plus(1e-4);
        off = off.max((law.t_plus(u_plus, pr, 0.9) / (pr * 1e-4) - 1.0).abs());
    }
    println!("H1 off by {off:.2e}, limit 1e-9");
    assert!(off <= 1e-9, "{off}");
}
