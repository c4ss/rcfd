//! ADR 1674, amendment 1 (F-1591): burnt gas, rich and lean, at fixed enthalpy and pressure and at fixed energy and volume.
//! The limits are those registered there before any of these checks was run. The gas is a toy; no published data is used.

use rcfd_reactor::equil::{equilibrium, equilibrium_tp, Constraint, Equilibrium};
use rcfd_reactor::mech::{Mechanism, R_GAS};
use rcfd_reactor::toy;

/// `sum n (h - pv RT)`: enthalpy for `pv` 0, internal energy for `pv` 1.
fn energy(m: &Mechanism, n: &[f64], t: f64, pv: f64) -> f64 {
    m.species
        .iter()
        .zip(n)
        .map(|(s, n)| n * R_GAS * t * (s.h_rt(t) - pv))
        .sum()
}

/// All 104 states under `constraint`: mole fractions and temperature before, pressure, state.
fn states(m: &Mechanism, constraint: Constraint) -> Vec<(Vec<f64>, f64, f64, Equilibrium)> {
    let (mut found, mut missing) = (Vec::new(), Vec::new());
    for air in toy::BURNT_AIR_RATIOS {
        let x0 = toy::burnt_gas_mix(m, air);
        for p in toy::BURNT_PRESSURES {
            for t0 in [300.0, 600.0] {
                match equilibrium(m, &x0, t0, p, constraint) {
                    Ok(eq) => found.push((x0.clone(), t0, p, eq)),
                    Err(e) => missing.push(format!("air ratio {air}, {t0} K, {p} Pa: {e}")),
                }
            }
        }
    }
    assert!(
        missing.is_empty(),
        "{constraint:?}: {} missing, first {}",
        missing.len(),
        missing[0]
    );
    found
}

#[test]
fn c7_c8_fixed_enthalpy() {
    let m = toy::burnt_gas();
    let (mut worst, mut balance) = (0.0_f64, 0.0_f64);
    for (x0, t0, p, eq) in states(&m, Constraint::HP) {
        let h0 = energy(&m, &x0, t0, 0.0);
        worst = worst.max((energy(&m, &eq.n, eq.t, 0.0) - h0).abs() / (h0.abs() + 3.5 * R_GAS * t0));
        for e in 0..m.elements.len() {
            let sum = |n: &[f64]| -> f64 { m.species.iter().zip(n).map(|(s, n)| n * s.atoms[e]).sum() };
            balance = balance.max((sum(&eq.n) / sum(&x0) - 1.0).abs());
        }
        assert_eq!(eq, equilibrium_tp(&m, &x0, eq.t, p).unwrap());
    }
    println!("C7: enthalpy {worst:.2e}; C8: elements {balance:.2e}");
    assert!(worst <= 1e-10, "{worst:e}");
    assert!(balance <= 1e-9, "{balance:e}");
}

#[test]
fn c11_fixed_energy_and_volume() {
    let m = toy::burnt_gas();
    let mut worst = 0.0_f64;
    for (x0, t0, _, eq) in states(&m, Constraint::UV) {
        let u0 = energy(&m, &x0, t0, 1.0);
        worst = worst.max((energy(&m, &eq.n, eq.t, 1.0) - u0).abs() / (u0.abs() + 2.5 * R_GAS * t0));
    }
    println!("C11: energy {worst:.2e}");
    assert!(worst <= 1e-10, "{worst:e}");
}
