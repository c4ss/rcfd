//! ADR 1642 (F-1537): burnt gas in chemical equilibrium. The rows A1 to A3, B1 to B6, C1, V1 and V2 and their limits are
//! those registered there before any run. A1 to A3 compare with another program (NASA RP-1311, part II, Example 3), nothing
//! here with a measurement.

use rcfd_engine::burn::Burn;
use rcfd_engine::cycle::{ClosedCycle, Trace};
use rcfd_engine::dissociation::{equilibrium, species, Atoms, BurntTable, Given, Mixture};
use rcfd_engine::gas::Gas;
use rcfd_engine::geometry::Cylinder;
use rcfd_engine::wall::Wall;
use rcfd_reactor::mech::{Mechanism, R_GAS};
use std::f64::consts::PI;

fn deg(d: f64) -> f64 {
    d.to_radians()
}

/// Atoms in 1 kg of the air of Example 3: N 1.56170, O 0.41959, Ar 0.00937, C 0.00032, 28.9651785 g/mol.
fn air() -> [f64; 5] {
    [0.00032, 0.0, 0.41959, 1.56170, 0.00937].map(|n| n / 28.965_178_5e-3)
}

/// `fuel` kg of a fuel, given by its atoms per kg, and 1 kg of air.
fn mixture(fuel: f64, atoms: [f64; 2]) -> Atoms {
    let mut a = air();
    a[0] += fuel * atoms[0];
    a[1] += fuel * atoms[1];
    Atoms(a)
}

/// Atoms of C and H in 1 kg of a hydrocarbon.
fn hydrocarbon(c: f64, h: f64) -> [f64; 2] {
    let mass = Atoms([c, h, 0.0, 0.0, 0.0]).mass();
    [c / mass, h / mass]
}

/// Example 3: 17 kg of air per kg of fuel, the fuel 0.4 toluene and 0.6 octane by mass.
fn example_3() -> Atoms {
    let (toluene, octane) = (hydrocarbon(7.0, 8.0), hydrocarbon(8.0, 18.0));
    mixture(1.0 / 17.0, [0, 1].map(|i| 0.4 * toluene[i] + 0.6 * octane[i]))
}

/// Octane with just the air it needs.
fn stoichiometric() -> Atoms {
    let octane = hydrocarbon(8.0, 18.0);
    let a = air();
    mixture((a[2] - 2.0 * a[0]) / (2.0 * octane[0] + octane[1] / 2.0), octane)
}

/// Pressure in Pa, temperature in K, molar mass in g/mol, heat capacity in kJ/(kg K), isentropic exponent: RP-1311, p. 123.
const PRINTED: [[f64; 5]; 3] = [
    [1.0e7, 2419.334, 29.023, 1.6068, 1.2260],
    [1.0e6, 2391.604, 28.962, 1.8127, 1.2064],
    [1.0e5, 2340.157, 28.849, 2.2013, 1.1803],
];

/// Mole fractions: RP-1311, p. 124.
const FRACTIONS: [(&str, [f64; 3]); 12] = [
    ("AR", [8.8668e-3, 8.8483e-3, 8.8139e-3]),
    ("CO", [1.6811e-3, 4.3275e-3, 9.2288e-3]),
    ("CO2", [1.1537e-1, 1.1248e-1, 1.0712e-1]),
    ("H", [2.7692e-5, 1.2480e-4, 4.5990e-4]),
    ("H2", [2.5156e-4, 6.6471e-4, 1.4948e-3]),
    ("H2O", [1.0288e-1, 1.0154e-1, 9.9280e-2]),
    ("N", [1.1572e-8, 2.7706e-8, 5.1386e-8]),
    ("NO", [6.7922e-3, 6.5768e-3, 6.1768e-3]),
    ("N2", [7.3550e-1, 7.3408e-1, 7.3142e-1]),
    ("O", [1.5576e-4, 4.3417e-4, 1.0769e-3]),
    ("OH", [2.1257e-3, 3.4565e-3, 5.1814e-3]),
    ("O2", [2.6302e-2, 2.7452e-2, 2.9742e-2]),
];

#[test]
fn a1_the_composition_is_the_published_one() {
    let gas = species();
    let mut worst = [0.0_f64; 3];
    for (k, row) in PRINTED.iter().enumerate() {
        let m = equilibrium(&gas, &example_3(), row[1], row[0]).unwrap();
        let total: f64 = m.moles.iter().sum();
        for (name, printed) in FRACTIONS {
            let x = m.moles[gas.species_index(name).unwrap()] / total;
            let error = (x / printed[k] - 1.0).abs();
            println!(
                "A1 {:.0} bar {name}: {x:.4e} against {:.4e}, {error:.1e}",
                row[0] / 1e5,
                printed[k]
            );
            let class = [1e-2, 1e-4].iter().filter(|b| printed[k] < **b).count();
            worst[class] = worst[class].max(error);
        }
    }
    println!("A1: {:.2e}, {:.2e}, {:.2e}", worst[0], worst[1], worst[2]);
    assert!(worst[0] <= 1e-2 && worst[1] <= 0.15);
}

#[test]
fn a2_a3_the_properties_are_the_published_ones() {
    let gas = species();
    let atoms = example_3();
    // enthalpy from the elements: that of CO2 and H2O at 298.15 K added again
    let formation = (atoms.0[0] * -393_510.0 + atoms.0[1] / 2.0 * -241_826.0) / atoms.mass();
    let at = |t: f64, p: f64| equilibrium(&gas, &atoms, t, p).unwrap();
    for [p, t, mass, cp, exponent] in PRINTED {
        let m = at(t, p);
        let (up, down) = (at(t + 1.0, p), at(t - 1.0, p));
        let heat = (up.enthalpy - down.enthalpy) / 2.0;
        let (high, low) = (at(t, p * 1.001), at(t, p / 1.001));
        // d ln v / d ln T at constant p and d ln v / d ln p at constant T
        let by_t = 1.0 + t / m.r * (up.r - down.r) / 2.0;
        let by_p = -1.0 + (high.r - low.r) / m.r / (2.0 * 1.001_f64.ln());
        let gamma = -1.0 / (by_p + m.r * by_t * by_t / heat);
        let errors = [
            R_GAS / m.r * 1e3 / mass - 1.0,
            heat / 1e3 / cp - 1.0,
            gamma / exponent - 1.0,
        ];
        let enthalpy = m.enthalpy + formation - 317.83e3;
        println!(
            "A2 {:.0} bar: molar mass {:.1e}, cp {:.1e}, exponent {:.1e}; A3: {:.2} kJ/kg, {:.2} K",
            p / 1e5,
            errors[0],
            errors[1],
            errors[2],
            enthalpy / 1e3,
            enthalpy / heat
        );
        for (error, limit) in errors.iter().zip([5e-4, 3e-2, 1e-2]) {
            assert!(error.abs() <= limit, "{error:e}");
        }
        assert!(enthalpy.abs() <= 10e3 && (enthalpy / heat).abs() <= 5.0);
    }
}

#[test]
fn b1_the_law_of_mass_action_holds() {
    let gas = species();
    let atoms = stoichiometric();
    let k = |name: &str| gas.species_index(name).unwrap();
    let reactions: [&[(&str, f64)]; 5] = [
        &[("CO2", -1.0), ("CO", 1.0), ("O2", 0.5)],
        &[("H2O", -1.0), ("H2", 1.0), ("O2", 0.5)],
        &[("H2O", -1.0), ("OH", 1.0), ("H", 1.0)],
        &[("N2", -1.0), ("O2", -1.0), ("NO", 2.0)],
        &[("O2", -1.0), ("O", 2.0)],
    ];
    let (mut action, mut balance) = (0.0_f64, 0.0_f64);
    for t in [1500.0, 2200.0, 3000.0] {
        for p in [1.0e5, 50.0e5] {
            let m = equilibrium(&gas, &atoms, t, p).unwrap();
            let total: f64 = m.moles.iter().sum();
            for reaction in reactions {
                let sum: f64 = reaction
                    .iter()
                    .map(|&(name, nu)| {
                        let s = &gas.species[k(name)];
                        nu * (s.h_rt(t) - s.s_r(t) + (m.moles[k(name)] / total * p / 101_325.0).ln())
                    })
                    .sum();
                action = action.max(sum.abs());
            }
            for (e, n) in atoms.0.iter().enumerate() {
                let found: f64 = m.moles.iter().zip(&gas.species).map(|(x, s)| x * s.atoms[e]).sum();
                balance = balance.max((found / n - 1.0).abs());
            }
        }
    }
    println!("B1: mass action {action:.3e}, atoms {balance:.3e}");
    assert!(action <= 1e-8 && balance <= 1e-10);
}

#[test]
fn b2_the_table_is_the_solver_between_its_nodes() {
    let gas = species();
    let atoms = stoichiometric();
    let table = BurntTable::dissociating(&atoms).unwrap();
    let (mut enthalpy, mut constant) = (0.0_f64, 0.0_f64);
    for i in 0..60 {
        for j in 0..30 {
            let t = 625.0 + 50.0 * f64::from(i);
            let p = 2.0e4 * 2000.0_f64.powf((f64::from(j) + 0.5) / 30.0);
            let (a, b) = (table.at(t, p), equilibrium(&gas, &atoms, t, p).unwrap());
            enthalpy = enthalpy.max((a.h - b.enthalpy).abs() / (1300.0 * t));
            constant = constant.max((a.r / b.r - 1.0).abs());
        }
    }
    println!("B2: enthalpy {enthalpy:.3e}, gas constant {constant:.3e}");
    assert!(enthalpy <= 1e-5 && constant <= 1e-5);
}

/// The case of ADR 1630, A3: 1500 rpm, burning and wall heat. The coefficients of its gases are made up.
fn fired(step: f64) -> ClosedCycle {
    let cu = [950.0, 0.2, 0.0, 0.0, 0.0];
    let cb = [980.0, 0.3, -4.0e-5, 0.0, 0.0];
    ClosedCycle {
        cylinder: Cylinder::new(0.075, 0.09, 0.144, 12.0).unwrap(),
        speed: 1500.0 * 2.0 * PI / 60.0,
        unburnt: Gas::new(280.0, 1000.0, cu, cu).unwrap(),
        burnt: Gas::new(290.0, 1000.0, cb, cb).unwrap(),
        heat: 2.8e6,
        burn: Some(Burn::Wiebe {
            start: deg(-20.0),
            duration: deg(50.0),
            exponent: 3.0,
            burnt: 0.999,
        }),
        wall: Some(Wall::eichelberg(450.0)),
        angles: (-PI, PI),
        start: (1.0e5, 330.0),
        step: deg(step),
    }
}

#[test]
fn b3_a_charge_burnt_at_once_ends_in_equilibrium() {
    let gas = species();
    let atoms = stoichiometric();
    let table = BurntTable::dissociating(&atoms).unwrap();
    let c = ClosedCycle {
        burn: Some(Burn::AtOnce { angle: 0.0 }),
        wall: None,
        ..fired(0.5)
    };
    let t = c.run_with(&table).unwrap();
    let k = t.points.iter().position(|p| p.burnt.mass > 0.0).unwrap();
    let (before, after) = (t.points[k - 1], t.points[k]);
    let (mass, hot) = (after.burnt.mass, after.burnt.temperature.unwrap());
    let m = equilibrium(&gas, &atoms, hot, after.pressure).unwrap();
    let state = (mass * m.r * hot / (after.pressure * after.volume) - 1.0).abs();
    let heat = c.heat * mass;
    let first = mass * c.unburnt.energy(before.unburnt.temperature.unwrap());
    let energy = ((mass * (m.enthalpy - m.r * hot) - first - heat) / heat).abs();
    println!(
        "B3: state {state:.3e}, energy {energy:.3e}; {hot:.1} K, {:.2} bar",
        after.pressure / 1e5
    );
    assert!(state <= 1e-5 && energy <= 1e-5);
}

#[test]
fn b4_a_table_of_the_frozen_gas_gives_the_frozen_cycle() {
    let c = fired(0.1);
    let table = BurntTable::tabulate(|t, _| Ok((c.burnt.enthalpy(t), c.burnt.r()))).unwrap();
    let (a, b) = (c.run().unwrap(), c.run_with(&table).unwrap());
    assert_eq!(a.points.len(), b.points.len());
    let worst = a
        .points
        .iter()
        .zip(&b.points)
        .fold(0.0_f64, |w, (p, q)| w.max((p.pressure / q.pressure - 1.0).abs()));
    println!("B4: {worst:.3e}");
    assert!(worst <= 1e-8, "{worst:e}");
}

/// Largest error of the first law over all steps, over the heat set free.
fn first_law_error(c: &ClosedCycle, table: &BurntTable, t: &Trace) -> f64 {
    let mut start = None;
    let mut worst = 0.0_f64;
    for p in &t.points {
        let unburnt = p
            .unburnt
            .temperature
            .map_or(0.0, |t| p.unburnt.mass * c.unburnt.energy(t));
        let burnt = p.burnt.temperature.map_or(0.0, |t| {
            let q = table.at(t, p.pressure);
            p.burnt.mass * (q.h - q.r * t)
        });
        let sum = unburnt + burnt + p.work + p.wall_heat - c.heat * p.burnt.mass;
        worst = worst.max((sum - *start.get_or_insert(sum)).abs());
    }
    worst / t.heat_released
}

fn hottest(t: &Trace) -> f64 {
    t.points.iter().filter_map(|p| p.burnt.temperature).fold(0.0, f64::max)
}

#[test]
fn b5_the_first_law_holds_with_dissociation() {
    let atoms = stoichiometric();
    let clock = std::time::Instant::now();
    let table = BurntTable::dissociating(&atoms).unwrap();
    println!("V1: table built in {:.1} ms", clock.elapsed().as_secs_f64() * 1e3);
    let c = fired(0.1);
    let t = c.run_with(&table).unwrap();
    let error = first_law_error(&c, &table, &t);
    let finer = fired(0.05).run_with(&table).unwrap();
    let change = (t.work() / finer.work() - 1.0).abs();
    println!("B5: first law {error:.3e}, work at half the step {change:.3e}");

    let frozen = c.run_with(&BurntTable::frozen(&atoms).unwrap()).unwrap();
    for (name, r) in [("frozen", &frozen), ("equilibrium", &t)] {
        println!(
            "V2 {name}: work {:.2} J, efficiency {:.4}, peak {:.2} bar, {:.0} K",
            r.work(),
            r.efficiency(),
            r.peak_pressure().0 / 1e5,
            hottest(r)
        );
    }
    let coarse = fired(0.5);
    let time = |f: &dyn Fn() -> Result<Trace, String>| {
        let clock = std::time::Instant::now();
        for _ in 0..20 {
            f().unwrap();
        }
        clock.elapsed().as_secs_f64() * 50.0
    };
    println!(
        "V1: closed cycle in steps of 0.5 degrees: frozen gas {:.3} ms, table {:.3} ms",
        time(&|| coarse.run()),
        time(&|| coarse.run_with(&table))
    );
    assert!(error <= 1e-6, "{error:e}");
    assert!(change <= 1e-6, "{change:e}");
}

#[test]
fn b6_the_same_input_gives_the_same_bits() {
    let bits = || -> Vec<u64> {
        let table = BurntTable::dissociating(&stoichiometric()).unwrap();
        let t = fired(0.5).run_with(&table).unwrap();
        let of = |p: &rcfd_engine::cycle::Point| [p.pressure, p.work, p.wall_heat, p.burnt.mass].map(f64::to_bits);
        t.points.iter().flat_map(of).collect()
    };
    assert_eq!(bits(), bits());
}

/// The part of D1 and D4 the cycles do not reach: the state from an enthalpy or an energy, beside another gas.
#[test]
fn the_state_comes_back_from_enthalpy_and_from_energy() {
    let table = BurntTable::dissociating(&stoichiometric()).unwrap();
    let (m, t, p, other) = (3e-4, 2650.0, 6.0e6, 40.0);
    let q = table.at(t, p);
    let v = (other + m * q.r * t) / p;
    for given in [Given::Enthalpy(q.h), Given::Energy(q.h - q.r * t)] {
        let (a, b) = table.state(m, given, v, other);
        assert!((a / t - 1.0).abs() < 1e-10 && (b / p - 1.0).abs() < 1e-10, "{a} {b}");
    }
}

#[test]
fn c1_input_without_sense_is_refused_by_name() {
    let gas: Mechanism = species();
    let refused = |r: Result<Mixture, String>, name: &str| {
        let m = r.unwrap_err();
        assert!(m.contains(name), "{name}: {m}");
    };
    let sooting = Atoms([2.0, 1.0, 1.0, 1.0, 0.0]);
    refused(equilibrium(&gas, &sooting, 2000.0, 1e6), "as much oxygen as carbon");
    let negative = Atoms([1.0, -1.0, 3.0, 1.0, 0.0]);
    refused(equilibrium(&gas, &negative, 2000.0, 1e6), "must not be negative");
    let rich = Atoms([1.0, 2.0, 2.5, 8.0, 0.0]);
    let m = BurntTable::frozen(&rich).unwrap_err();
    assert!(m.contains("enough oxygen"), "{m}");
    // so much heat that the gas is hotter than the table reaches
    let table = BurntTable::dissociating(&stoichiometric()).unwrap();
    let c = ClosedCycle {
        heat: 9.0e6,
        ..fired(0.5)
    };
    let m = c.run_with(&table).unwrap_err();
    assert!(m.contains("left the table"), "{m}");
}
