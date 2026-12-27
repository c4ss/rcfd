//! ADR 1630 (F-1525): one closed engine cylinder with two gas zones. The rows A1 to A5, B1 to B4, C1 and V1 and their limits
//! are those registered there before any run. All rows are verification; none compares with a measured engine.

use rcfd_engine::burn::Burn;
use rcfd_engine::cycle::{ClosedCycle, Point, Trace};
use rcfd_engine::gas::Gas;
use rcfd_engine::geometry::Cylinder;
use rcfd_engine::wall::Wall;
use std::f64::consts::PI;

fn deg(d: f64) -> f64 {
    d.to_radians()
}

fn cylinder(compression: f64) -> Cylinder {
    Cylinder::new(0.075, 0.09, 0.144, compression).unwrap()
}

/// One gas of constant properties, no wall, no burning, from bottom to bottom dead centre at 1500 rpm.
fn plain(gamma: f64, compression: f64, step: f64) -> ClosedCycle {
    let gas = Gas::constant(gamma, 287.0).unwrap();
    ClosedCycle {
        cylinder: cylinder(compression),
        speed: 1500.0 * 2.0 * PI / 60.0,
        unburnt: gas,
        burnt: gas,
        heat: 2.8e6,
        burn: None,
        wall: None,
        angles: (-PI, PI),
        start: (1.0e5, 330.0),
        step: deg(step),
    }
}

/// Start and duration in degrees, exponent, share burnt.
const WIEBE: (f64, f64, i32, f64) = (-20.0, 50.0, 3, 0.999);

fn wiebe() -> Option<Burn> {
    Some(Burn::Wiebe {
        start: deg(WIEBE.0),
        duration: deg(WIEBE.1),
        exponent: f64::from(WIEBE.2),
        burnt: WIEBE.3,
    })
}

/// The case of A3: burning, wall heat, two gases with heat capacities that vary. The coefficients are made up.
fn fired(step: f64) -> ClosedCycle {
    let cu = [950.0, 0.2, 0.0, 0.0, 0.0];
    let cb = [980.0, 0.3, -4.0e-5, 0.0, 0.0];
    ClosedCycle {
        unburnt: Gas::new(280.0, 1000.0, cu, cu).unwrap(),
        burnt: Gas::new(290.0, 1000.0, cb, cb).unwrap(),
        burn: wiebe(),
        wall: Some(Wall::eichelberg(450.0)),
        ..plain(1.4, 12.0, step)
    }
}

/// Energy of both zones from their masses and temperatures.
fn energy(c: &ClosedCycle, p: &Point) -> f64 {
    let of = |g: &Gas, m: f64, t: Option<f64>| t.map_or(0.0, |t| m * (g.enthalpy(t) - g.r() * t));
    of(&c.unburnt, p.unburnt.mass, p.unburnt.temperature) + of(&c.burnt, p.burnt.mass, p.burnt.temperature)
}

/// Largest error of the first law over all steps, over the heat set free.
fn first_law_error(c: &ClosedCycle, t: &Trace) -> f64 {
    let start = energy(c, &t.points[0]);
    let worst = t.points.iter().fold(0.0_f64, |w, p| {
        w.max((energy(c, p) - start + p.work + p.wall_heat - c.heat * p.burnt.mass).abs())
    });
    worst / t.heat_released
}

#[test]
fn a1_without_heat_the_isentrope_holds() {
    for gamma in [1.3, 1.4] {
        let t = plain(gamma, 12.0, 0.5).run().unwrap();
        let k = |p: &Point| p.pressure * p.volume.powf(gamma);
        let k0 = k(&t.points[0]);
        let worst = t.points.iter().fold(0.0_f64, |w, p| w.max((k(p) / k0 - 1.0).abs()));
        println!("A1 gamma {gamma}: {worst:.3e}, peak {:.4e} Pa", t.peak_pressure().0);
        assert!(worst <= 1e-6, "{worst:e}");
    }
}

#[test]
fn a2_all_heat_at_top_dead_centre_gives_the_otto_efficiency() {
    for r in [8.0_f64, 12.0] {
        for gamma in [1.3, 1.4] {
            let burn = Some(Burn::AtOnce { angle: 0.0 });
            let t = ClosedCycle {
                burn,
                ..plain(gamma, r, 0.5)
            }
            .run()
            .unwrap();
            let exact = 1.0 - r.powf(1.0 - gamma);
            let error = (t.efficiency() - exact).abs();
            println!(
                "A2 compression {r} gamma {gamma}: {:.9} against {exact:.9}, {error:.3e}",
                t.efficiency()
            );
            assert!(error <= 1e-6, "{error:e}");
        }
    }
}

#[test]
fn a3_the_first_law_holds_at_every_step() {
    let c = fired(0.1);
    let clock = std::time::Instant::now();
    let t = c.run().unwrap();
    println!(
        "V1: {} steps in {:.2} ms",
        t.points.len() - 1,
        clock.elapsed().as_secs_f64() * 1e3
    );
    let error = first_law_error(&c, &t);
    let (p, at) = t.peak_pressure();
    println!(
        "A3: {error:.3e}; work {:.3} J, wall {:.3} J, heat {:.3} J, peak {:.2} bar at {:.1} degrees",
        t.work(),
        t.wall_heat(),
        t.heat_released,
        p / 1e5,
        at.to_degrees()
    );
    assert!(t.wall_heat() > 0.02 * t.heat_released, "the case needs wall heat");
    assert!(error <= 1e-8, "{error:e}");
}

#[test]
fn a4_the_integration_is_of_order_four() {
    let runs = [1.0, 0.5, 0.25].map(|step| {
        let c = fired(step);
        let t = c.run().unwrap();
        [t.work(), t.wall_heat(), first_law_error(&c, &t)]
    });
    let by_differences = |i: usize| ((runs[0][i] - runs[1][i]) / (runs[1][i] - runs[2][i])).abs().log2();
    let (work, wall) = (by_differences(0), by_differences(1));
    let law = (runs[1][2] / runs[2][2]).log2();
    println!("A4: order of work {work:.3}, wall heat {wall:.3}, first law {law:.3}; {runs:?}");
    for order in [work, wall, law] {
        assert!(order >= 3.5, "{order}");
    }
}

#[test]
fn a5_the_same_input_gives_the_same_bits() {
    let bits = |t: &Trace| -> Vec<u64> {
        let of = |p: &Point| {
            let temperature = |t: Option<f64>| t.map_or(0, f64::to_bits);
            [
                p.angle.to_bits(),
                p.volume.to_bits(),
                p.pressure.to_bits(),
                p.unburnt.mass.to_bits(),
                temperature(p.unburnt.temperature),
                p.burnt.mass.to_bits(),
                temperature(p.burnt.temperature),
                p.work.to_bits(),
                p.wall_heat.to_bits(),
            ]
        };
        t.points.iter().flat_map(of).collect()
    };
    let (a, b) = (fired(0.1).run().unwrap(), fired(0.1).run().unwrap());
    assert_eq!(bits(&a), bits(&b));
}

/// Burnt share by the closed form of D5, and its change with the angle in rad.
fn wiebe_share(angle: f64) -> (f64, f64) {
    let (start, duration, n, f) = WIEBE;
    let a = -(1.0 - f).ln();
    let z = ((angle - deg(start)) / deg(duration)).clamp(0.0, 1.0);
    let left = (-a * z.powi(n)).exp();
    (1.0 - left, left * a * f64::from(n) * z.powi(n - 1) / deg(duration))
}

#[test]
fn b1_b2_burning_against_a_second_route() {
    let gamma = 1.35;
    let c = ClosedCycle {
        burn: wiebe(),
        ..plain(gamma, 12.0, 0.1)
    };
    let t = c.run().unwrap();
    let first = t.points[0];
    let last = t.points[t.points.len() - 1];
    let mass = first.unburnt.mass;

    // B1: d(p V^gamma) = (gamma - 1) V^(gamma - 1) dQ, summed by Simpson's rule
    let n = 4000;
    let h = deg(WIEBE.1) / f64::from(n);
    let sum: f64 = (0..=n)
        .map(|i| {
            let angle = deg(WIEBE.0) + f64::from(i) * h;
            let weight = if i == 0 || i == n {
                1.0
            } else {
                2.0 + 2.0 * f64::from(i % 2)
            };
            weight * c.cylinder.volume(angle).powf(gamma - 1.0) * wiebe_share(angle).1
        })
        .sum();
    let exact = first.pressure * first.volume.powf(gamma) + (gamma - 1.0) * c.heat * mass * sum * h / 3.0;
    let b1 = (last.pressure * last.volume.powf(gamma) / exact - 1.0).abs();

    let (mut share, mut isentrope) = (0.0_f64, 0.0_f64);
    for p in &t.points {
        share = share.max((p.burnt.mass / mass - wiebe_share(p.angle).0).abs());
        let expected = c.start.1 * (p.pressure / first.pressure).powf((gamma - 1.0) / gamma);
        isentrope = isentrope.max((p.unburnt.temperature.unwrap() / expected - 1.0).abs());
    }
    println!("B1: {b1:.3e}; B2: burnt share {share:.3e}, unburnt temperature {isentrope:.3e}");
    assert!(b1 <= 1e-8, "{b1:e}");
    assert!(share <= 1e-8, "{share:e}");
    assert!(isentrope <= 1e-8, "{isentrope:e}");
}

#[test]
fn b3_gas_in_a_fixed_volume_cools_as_an_exponential() {
    // a stroke of 1 nm under a clearance of 0.4 litres
    let swept = PI * 0.075_f64.powi(2) / 4.0 * 1e-9;
    let c = ClosedCycle {
        cylinder: Cylinder::new(0.075, 1e-9, 0.144, 1.0 + swept / 4e-4).unwrap(),
        speed: 100.0,
        wall: Some(Wall {
            temperature: 400.0,
            constant: 500.0,
            eichelberg: 0.0,
        }),
        angles: (0.0, 2.0 * PI),
        start: (1.0e5, 800.0),
        ..plain(1.4, 12.0, 0.5)
    };
    let t = c.run().unwrap();
    let cv = 287.0 / 0.4;
    let rate = 500.0 * c.cylinder.crown_area / (t.points[0].unburnt.mass * cv);
    let worst = t.points.iter().fold(0.0_f64, |w, p| {
        let exact = 400.0 * (-rate * p.angle / 100.0).exp();
        w.max(((p.unburnt.temperature.unwrap() - 400.0) / exact - 1.0).abs())
    });
    let last = t.points[t.points.len() - 1].unburnt.temperature.unwrap();
    println!("B3: {worst:.3e}, cooled to {last:.1} K");
    assert!(worst <= 1e-6, "{worst:e}");
}

#[test]
fn b4_the_coefficient_is_that_of_the_nasa_report() {
    // 1.250427e-5 cal/(cm2 s K) with v = 800 cm/s, p in atm, T in K; 1 cal/(cm2 s K) = 41840 W/(m2 K)
    let hand = 1.250427e-5 * 41840.0 * 800.0_f64.powf(1.0 / 3.0) * (20e5 / 101325.0 * 1000.0_f64).sqrt();
    let got = Wall::eichelberg(400.0).coefficient(8.0, 20e5, 1000.0);
    println!("B4: {got:.4} against {hand:.4} W/(m2 K)");
    assert!((got / hand - 1.0).abs() <= 1e-4);
}

#[test]
fn c1_input_without_sense_is_refused_by_name() {
    let refused = |c: ClosedCycle, name: &str| {
        let e = c.run().unwrap_err();
        assert!(e.contains(name), "{name}: {e}");
    };
    let good = fired(1.0);
    let cylinder = |compression: f64, rod: f64| Cylinder {
        compression,
        rod,
        ..good.cylinder
    };
    let burn = |start: f64, burnt: f64| {
        Some(Burn::Wiebe {
            start: deg(start),
            duration: deg(50.0),
            exponent: 3.0,
            burnt,
        })
    };
    let with_cylinder = |cylinder| ClosedCycle { cylinder, ..good };
    let with_burn = |burn| ClosedCycle { burn, ..good };
    refused(with_cylinder(cylinder(1.0, 0.144)), "compression");
    refused(with_cylinder(cylinder(12.0, 0.04)), "rod");
    refused(with_burn(burn(-20.0, 1.0)), "burnt share");
    refused(with_burn(burn(150.0, 0.99)), "closed part");
    refused(with_burn(burn(f64::NAN, 0.99)), "closed part");
    refused(ClosedCycle { step: 0.0, ..good }, "step");
}

/// Not a registered row: the parts of D3 that the cycles above do not reach.
#[test]
fn the_gas_has_no_step_and_mixes_by_mass() {
    let above = [1100.0, 0.05, 0.0, 0.0, 0.0];
    let a = Gas::new(280.0, 1000.0, [950.0, 0.2, 0.0, 0.0, 0.0], above).unwrap();
    let b = Gas::constant(1.3, 290.0).unwrap();
    assert!((a.enthalpy(1000.0 + 1e-6) - a.enthalpy(1000.0)).abs() < 1e-2);
    assert!(a.enthalpy(298.15).abs() < 1e-9);
    let m = a.mixed(&b, 0.25).unwrap();
    for t in [300.0, 900.0, 1500.0, 2800.0] {
        let h = 0.75 * a.enthalpy(t) + 0.25 * b.enthalpy(t);
        assert!((m.enthalpy(t) - h).abs() <= 1e-9 * h.abs().max(1e5));
        for g in [a, b, m] {
            assert!((g.temperature(g.enthalpy(t)) / t - 1.0).abs() <= 1e-12);
            assert!((g.temperature_of_energy(g.energy(t)) / t - 1.0).abs() <= 1e-12);
        }
    }
    assert!(a.mixed(&b, 1.5).is_err());
    assert!(Gas::new(280.0, 1000.0, [200.0, 0.0, 0.0, 0.0, 0.0], above).is_err());
}
