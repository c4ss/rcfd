//! ADR 1634 (F-1529): a car on the WLTC class 3b speed trace with a given engine map, against the tables of the law and
//! closed forms. The engine maps are invented. All rows are verification; no car was measured.

use rcfd_engine::drive_cycle::{drive, running, Car, Drive, Emission, EngineMap, Place, Running, Trace};
use std::f64::consts::PI;

const RPM: f64 = PI / 30.0;

/// A map whose fuel flow is `flow(speed, torque)` and that holds `emissions`, up to 300 N m at every speed.
fn map(flow: impl Fn(f64, f64) -> f64, emissions: &[(Emission, f64)], place: Place) -> EngineMap {
    let speeds: Vec<f64> = [800.0, 1100.0, 1700.0, 2600.0, 4000.0, 6000.0]
        .map(|n| n * RPM)
        .to_vec();
    let torques = vec![0.0, 20.0, 70.0, 150.0, 300.0];
    let table = |f: &dyn Fn(f64, f64) -> f64| -> Vec<Vec<f64>> {
        speeds
            .iter()
            .map(|w| torques.iter().map(|t| f(*w, *t)).collect())
            .collect()
    };
    EngineMap {
        full_load: vec![300.0; speeds.len()],
        fuel: table(&flow),
        emissions: emissions.iter().map(|(e, rate)| (*e, table(&|_, _| *rate))).collect(),
        place,
        speeds,
        torques,
    }
}

fn close(got: f64, want: f64, limit: f64, what: &str) {
    let e = (got / want - 1.0).abs();
    println!("{what}: {got}, closed form {want}, relative {e:.2e}");
    assert!(e <= limit, "{what}: {e:.2e} over {limit:.0e}");
}

#[test]
fn a1_duration_and_distance_of_the_law() {
    let t = Trace::wltc_class_3b();
    println!("A1: {} s, {} m", t.duration(), t.distance());
    assert_eq!(t.duration(), 1800.0);
    assert!((t.distance() - 23266.0).abs() <= 1.0);
}

#[test]
fn a2_the_checksums_of_the_law() {
    // Regulation (EU) 2017/1151, Annex XXI, Sub-Annex 1, Table A1/13, in tenths of km/h; phases of 589, 433, 455 and 323 s
    let t = Trace::wltc_class_3b();
    let tenths: Vec<f64> = t.speeds().iter().map(|v| (v * 36.0).round()).collect();
    assert_eq!(tenths.len(), 1801);
    let sum = |a: usize, b: usize| tenths[a..=b].iter().sum::<f64>();
    assert_eq!(sum(0, 589), 111_403.0);
    assert_eq!(sum(590, 1022), 171_212.0);
    assert_eq!(sum(1023, 1477), 257_822.0);
    assert_eq!(sum(1478, 1800), 297_149.0);
}

/// Speed in km/h and the gear that rule D3 gives with the default car.
const STEADY: [(f64, usize); 4] = [(30.0, 3), (50.0, 5), (100.0, 6), (130.0, 6)];

#[test]
fn a3_constant_speed_is_the_closed_form() {
    let (a, b, c, d) = (4e-5, 6e-7, 2e-7, 6.5e-8);
    let engine = map(|w, t| a + b * w + c * t + d * w * t, &[], Place::Tailpipe);
    for (kmh, gear) in STEADY {
        let v = kmh / 3.6;
        let trace = Trace::new(0.5, vec![v; 201]).unwrap();
        let car = Car::default();
        let got = drive(&car, &engine, &trace).unwrap();
        // the defaults written out, so that a change of one is seen
        let ratio = [13.5, 7.6, 4.9, 3.6, 2.85, 2.35][gear - 1];
        let force = 0.009 * 1250.0 * 9.80665 + 0.5 * 1.189 * 0.62 * v * v;
        let (w, t) = (v / 0.30 * ratio, force * 0.30 / (ratio * 0.92));
        let per_metre = (a + b * w + c * t + d * w * t) / v;
        close(got.fuel_g_per_km(), per_metre * 1e6, 1e-10, "A3 g/km");
        close(got.litres_per_100_km, per_metre / 750.0 * 1e8, 1e-10, "A3 l/100 km");
        close(got.crank_work, w * t * 100.0, 1e-10, "A3 work");
    }
}

#[test]
fn a4_a_map_of_constant_flow_returns_its_own() {
    let car = Car {
        fuel_cut: false,
        ..Car::default()
    };
    let engine = map(|_, _| 3e-4, &[(Emission::NitrogenOxides, 2e-9)], Place::Tailpipe);
    let got = drive(&car, &engine, &Trace::wltc_class_3b()).unwrap();
    let km = 83_758.6 / 3600.0;
    close(got.fuel_g_per_km(), 0.3 * 1800.0 / km, 1e-10, "A4 fuel");
    let nox = got.emission_per_km(Emission::NitrogenOxides).unwrap();
    close(nox, 2e-6 * 1800.0 / km, 1e-10, "A4 nitrogen oxides");
    assert_eq!(got.short_time, 0.0);
}

#[test]
fn a5_a_map_of_constant_consumption_returns_its_own() {
    // 240 g/kWh
    let engine = map(|w, t| 0.240 / 3.6e6 * w * t, &[], Place::Tailpipe);
    let got = drive(&Car::default(), &engine, &Trace::wltc_class_3b()).unwrap();
    println!(
        "V1: work at the crank {:.4} kWh, at the wheels {:.4} kWh; idle {} s, fuel cut {} s",
        got.crank_work / 3.6e6,
        got.wheel_work / 3.6e6,
        got.idle_time,
        got.cut_time
    );
    let km = 83_758.6 / 3600.0;
    close(got.fuel_g_per_km(), 240.0 * got.crank_work / 3.6e6 / km, 1e-10, "A5");
    // the clutch only adds to the work through the driveline
    assert!(got.crank_work >= got.wheel_work / 0.92 * (1.0 - 1e-12));
    assert!(got.crank_work <= got.wheel_work / 0.92 * 1.05);
    assert_eq!(got.short_time, 0.0);
}

#[test]
fn b1_the_work_at_the_wheels_is_that_of_the_road_load() {
    let trace = Trace::wltc_class_3b();
    let got = drive(&Car::default(), &map(|_, _| 0.0, &[], Place::Tailpipe), &trace).unwrap();
    let road: f64 = trace
        .speeds()
        .windows(2)
        .map(|w| 0.5 * (w[0] + w[1]))
        .map(|v| 0.009 * 1250.0 * 9.80665 * v + 0.5 * 1.189 * 0.62 * v * v * v)
        .sum();
    close(got.wheel_work - got.braking_work, road, 1e-10, "B1");
}

#[test]
fn b2_gears_and_full_load() {
    let car = Car::default();
    let mut engine = map(|_, _| 0.0, &[], Place::Tailpipe);
    for (kmh, want) in STEADY {
        let v = kmh / 3.6;
        match running(&car, &engine, v, car.road_load(v)).unwrap() {
            Running::Driving { gear, missing, .. } => assert_eq!((gear, missing), (want, 0.0), "{kmh} km/h"),
            other => panic!("{other:?}"),
        }
    }
    // rolling away: first gear at idle speed, the clutch slips
    match running(&car, &engine, 0.5, 1000.0).unwrap() {
        Running::Driving { gear, speed, .. } => assert_eq!((gear, speed), (1, car.idle_speed)),
        other => panic!("{other:?}"),
    }
    // braking: in gear when fast, clutch open when slow, idle at rest
    let brake = |v: f64| running(&car, &engine, v, -500.0).unwrap();
    assert!(matches!(brake(20.0), Running::Overrun { .. }));
    assert_eq!(brake(1.0), Running::Idle);
    assert_eq!(brake(0.0), Running::Idle);
    // 100 N m at every speed: 1500 N at 50 km/h needs 171.6 N m in fifth, 135.9 in fourth, 99.8 in third
    engine.full_load = vec![100.0; 6];
    match running(&car, &engine, 50.0 / 3.6, 1500.0).unwrap() {
        Running::Driving { gear, missing, .. } => assert_eq!((gear, missing), (3, 0.0)),
        other => panic!("{other:?}"),
    }
    let heavy = Car { mass: 5000.0, ..car };
    let got = drive(&heavy, &engine, &Trace::wltc_class_3b()).unwrap();
    println!(
        "B2: short for {} s, by {} N m at most",
        got.short_time, got.missing_torque
    );
    assert!(got.short_time > 0.0 && got.missing_torque > 0.0);
    assert!(got.to_string().contains("did not follow the trace"));
}

#[test]
fn b3_the_map_is_linear_between_its_nodes() {
    let f = |w: f64, t: f64| 1.0 + 0.02 * w + 0.3 * t + 0.004 * w * t;
    let m = map(f, &[], Place::Tailpipe);
    for (i, w) in m.speeds.iter().enumerate() {
        for (j, t) in m.torques.iter().enumerate() {
            let e = m.value(&m.fuel, *w, *t).unwrap() / m.fuel[i][j] - 1.0;
            assert!(e.abs() <= 1e-12);
        }
    }
    for (w, t) in [(100.0, 10.0), (200.0, 99.0), (555.0, 222.0)] {
        assert!((m.value(&m.fuel, w, t).unwrap() / f(w, t) - 1.0).abs() <= 1e-12);
    }
    assert_eq!(m.value(&m.fuel, 799.0 * RPM, 10.0), None);
    assert_eq!(m.value(&m.fuel, 6001.0 * RPM, 10.0), None);
    assert_eq!(m.value(&m.fuel, 200.0, 301.0), None);
    let fast = Trace::new(1.0, vec![100.0; 3]).unwrap();
    let slow_engine = EngineMap {
        speeds: [800.0, 1000.0, 1200.0, 1400.0, 1500.0, 1600.0]
            .map(|n| n * RPM)
            .to_vec(),
        ..m
    };
    let e = drive(&Car::default(), &slow_engine, &fast).unwrap_err();
    assert!(e.contains("no gear keeps the engine within the map"), "{e}");
}

/// The default car on the WLTC with a map of constant fuel flow and emission rates, kg/s or particles per s.
fn with_emissions(emissions: &[(Emission, f64)], place: Place) -> Drive {
    let car = Car {
        fuel_cut: false,
        ..Car::default()
    };
    drive(&car, &map(|_, _| 3e-4, emissions, place), &Trace::wltc_class_3b()).unwrap()
}

#[test]
fn c1_every_text_says_what_it_is_not() {
    // rates that give 41 mg/km, 1500 mg/km and 3e11 per km
    let per_km = 83_758.6 / 3600.0 / 1800.0;
    let rates = [
        (Emission::NitrogenOxides, 41e-6 * per_km),
        (Emission::CarbonMonoxide, 1500e-6 * per_km),
        (Emission::ParticleNumber, 3e11 * per_km),
    ];
    let tail = with_emissions(&rates, Place::Tailpipe);
    let raw = with_emissions(&rates, Place::BeforeCatalyst);
    let none = with_emissions(&[], Place::Tailpipe);
    println!("{tail}\n{raw}");
    for text in [&tail, &raw, &none].map(|d| d.to_string()) {
        for want in [
            "Calculated for an assumed car",
            "not a test and not an approval",
            "the cold start is not covered",
            "hydrocarbons: not calculated",
        ] {
            assert!(text.contains(want), "no '{want}' in {text}");
        }
        let low = text.to_lowercase();
        for word in ["complian", "complies", "certif", "meets", "passes"] {
            assert!(!low.contains(word), "'{word}' in {text}");
        }
    }
    let text = tail.to_string();
    for want in [
        "nitrogen oxides: 41.0 of 60.0 mg/km, calculated below the Euro 6 limit (margin 32 %)",
        "carbon monoxide: 1500.0 of 1000.0 mg/km, calculated above the Euro 6 limit (margin -50 %)",
        "particle number: 3.0e11 of 6.0e11 per km, calculated below the Euro 6 limit (margin 50 %; the limit holds for direct injection only)",
    ] {
        assert!(text.contains(want), "no '{want}' in {text}");
    }
    let margin = tail.euro6_margin(Emission::NitrogenOxides).unwrap();
    assert!((margin - (1.0 - 41.0 / 60.0)).abs() <= 1e-10);
    assert_eq!(raw.euro6_margin(Emission::NitrogenOxides), None);
    assert!(raw
        .to_string()
        .contains("nitrogen oxides: 41.0 mg/km before the catalyst"));
    assert!(!raw.to_string().contains("Euro 6"));
    assert!(none.to_string().contains("nitrogen oxides: not calculated"));
}

#[test]
fn c2_input_without_sense_is_refused_by_name() {
    let says = |e: String, want: &str| assert!(e.contains(want), "'{e}' does not say '{want}'");
    says(Trace::new(0.0, vec![1.0; 3]).unwrap_err(), "time step");
    says(Trace::new(1.0, vec![1.0]).unwrap_err(), "two speeds");
    says(Trace::new(1.0, vec![1.0, -1.0]).unwrap_err(), "speed -1");
    says(Trace::new(1.0, vec![1.0, f64::NAN]).unwrap_err(), "speed NaN");

    let trace = Trace::new(1.0, vec![10.0; 3]).unwrap();
    let engine = map(|_, _| 0.0, &[], Place::Tailpipe);
    let with_car = |edit: fn(&mut Car)| {
        let mut car = Car::default();
        edit(&mut car);
        drive(&car, &engine, &trace).unwrap_err()
    };
    says(with_car(|c| c.mass = 0.0), "mass");
    says(with_car(|c| c.drag_area = f64::NAN), "drag area");
    says(with_car(|c| c.driveline_efficiency = 1.1), "driveline efficiency");
    says(with_car(|c| c.shift_speed = 10.0), "shift speed");
    says(with_car(|c| c.ratios.reverse()), "gear ratios");
    says(with_car(|c| c.ratios.clear()), "gear ratios");
    says(with_car(|c| c.idle_speed = 700.0 * RPM), "outside the map");
    let with_map = |edit: fn(&mut EngineMap)| {
        let mut m = map(|_, _| 0.0, &[(Emission::NitrogenOxides, 0.0)], Place::Tailpipe);
        edit(&mut m);
        drive(&Car::default(), &m, &trace).unwrap_err()
    };
    says(with_map(|m| m.speeds.reverse()), "speeds must rise");
    says(with_map(|m| m.torques[0] = 1.0), "torques must rise from 0");
    says(with_map(|m| m.full_load[2] = 301.0), "full load");
    says(with_map(|m| m.fuel[1][1] = -1.0), "fuel needs");
    says(with_map(|m| m.emissions[0].1.truncate(2)), "nitrogen oxides needs");
    says(with_map(|m| m.emissions.push(m.emissions[0].clone())), "appears twice");
    let rest = Trace::new(1.0, vec![0.0; 3]).unwrap();
    says(drive(&Car::default(), &engine, &rest).unwrap_err(), "no distance");
}
