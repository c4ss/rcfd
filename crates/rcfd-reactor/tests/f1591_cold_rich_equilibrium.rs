//! ADR 1674 (F-1591): the equilibrium of cold burnt gas, rich and lean, is found and is the right one. The limits are those
//! registered in ADR 1674 before any of these checks was run. The gas is a toy; no published data is used.

use rcfd_reactor::equil::{equilibrium, equilibrium_tp, Constraint, Equilibrium};
use rcfd_reactor::mech::{Mechanism, P_STD, R_GAS};
use rcfd_reactor::toy;

/// Moles of each element in the amounts `n`.
fn elements(m: &Mechanism, n: &[f64]) -> Vec<f64> {
    (0..m.elements.len())
        .map(|e| m.species.iter().zip(n).map(|(s, n)| n * s.atoms[e]).sum())
        .collect()
}

/// Largest `|sum nu mu / RT|` of six independent reactions among the ten species.
fn mass_action(m: &Mechanism, eq: &Equilibrium) -> f64 {
    let mu = |name: &str| {
        let k = m.species_index(name).unwrap();
        let s = &m.species[k];
        s.h_rt(eq.t) - s.s_r(eq.t) + eq.x[k].ln() + (eq.p / P_STD).ln()
    };
    [
        mu("CO") + mu("H2O") - mu("CO2") - mu("H2"),
        2.0 * mu("H2O") - 2.0 * mu("H2") - mu("O2"),
        2.0 * mu("NO") - mu("N2") - mu("O2"),
        2.0 * mu("OH") - mu("H2") - mu("O2"),
        2.0 * mu("H") - mu("H2"),
        2.0 * mu("O") - mu("O2"),
    ]
    .iter()
    .fold(0.0, |a, v| a.max(v.abs()))
}

#[test]
fn c1_c2_cold_gas_rich_and_lean() {
    let m = toy::burnt_gas();
    let (mut missing, mut balance, mut action) = (Vec::new(), 0.0_f64, 0.0_f64);
    for air in toy::BURNT_AIR_RATIOS {
        let x0 = toy::burnt_gas_mix(&m, air);
        let b = elements(&m, &x0);
        for p in toy::BURNT_PRESSURES {
            for t in (300..=600).step_by(50).map(f64::from) {
                match equilibrium_tp(&m, &x0, t, p) {
                    Ok(eq) => {
                        for (got, want) in elements(&m, &eq.n).iter().zip(&b) {
                            balance = balance.max((got / want - 1.0).abs());
                        }
                        action = action.max(mass_action(&m, &eq));
                    }
                    Err(e) => missing.push(format!("air ratio {air}, {t} K, {p} Pa: {e}")),
                }
            }
        }
    }
    println!(
        "C1: {} missing, elements {balance:.2e}; C2: {action:.2e}",
        missing.len()
    );
    assert!(missing.is_empty(), "{} missing, first {}", missing.len(), missing[0]);
    assert!(balance <= 1e-9, "{balance:e}");
    assert!(action <= 1e-9, "{action:e}");
}

#[test]
fn c5_rich_gas_at_fixed_volume_and_energy() {
    let m = toy::burnt_gas();
    let x0 = toy::burnt_gas_mix(&m, 0.95);
    let energy = |n: &[f64], t: f64| -> f64 {
        let u = m.species.iter().zip(n).map(|(s, n)| n * R_GAS * t * (s.h_rt(t) - 1.0));
        u.sum()
    };
    let eq = equilibrium(&m, &x0, 300.0, 1e5, Constraint::UV).unwrap();
    let u0 = energy(&x0, 300.0);
    let miss = (energy(&eq.n, eq.t) - u0).abs() / (u0.abs() + 2.5 * R_GAS * 300.0);
    println!("C5: {:.1} K, energy {miss:.2e}", eq.t);
    assert!(miss <= 1e-9, "{miss:e}");
}
