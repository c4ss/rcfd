//! ADR 1633 (F-1528): inertia forces, rocking moment and torque over the crank angle for 1 to 6 cylinders, against the closed
//! forms derived in that record. All rows are verification; nothing here is compared with a measured engine.

use rcfd_engine::balance::{even_firing, mean, order, over_cycle, Cylinder, Row, CYCLE};
use std::f64::consts::PI;

const M: f64 = 0.45;
const R: f64 = 0.045;
const ROD: f64 = 0.144;
const A: f64 = 0.085;
const BORE: f64 = 0.075;
const N: usize = 1440;
const L: f64 = R / ROD;

/// 4000 rpm.
fn speed() -> f64 {
    4000.0 * PI / 30.0
}

/// Size of the inertia force of one cylinder, order 1.
fn unit() -> f64 {
    M * R * speed().powi(2)
}

/// Evenly spaced cylinders around place 0 with the given firing angles.
fn cylinders(firing: &[f64]) -> Vec<Cylinder> {
    let middle = (firing.len() as f64 - 1.0) / 2.0;
    firing
        .iter()
        .enumerate()
        .map(|(k, &firing_angle)| Cylinder {
            place: (k as f64 - middle) * A,
            firing_angle,
            reciprocating_mass: M,
            rotating_mass: 0.0,
        })
        .collect()
}

fn even(order: &[usize]) -> Vec<Cylinder> {
    cylinders(&even_firing(order).unwrap())
}

fn row(cylinders: Vec<Cylinder>) -> Row {
    Row::new(R, ROD, BORE, cylinders).unwrap()
}

fn three() -> Vec<Cylinder> {
    even(&[1, 3, 2])
}

fn size(p: [f64; 2]) -> f64 {
    p[0].hypot(p[1])
}

/// Amplitude of the whole order `n` of the force along the cylinders over one cylinder's `m r w^2`.
fn force_order(row: &Row, n: usize) -> f64 {
    size(order(&over_cycle(N, |t| row.shake(speed(), t).force[0]), 2 * n)) / unit()
}

/// The same of the rocking moment, m.
fn moment_order(row: &Row, n: usize) -> f64 {
    size(order(&over_cycle(N, |t| row.shake(speed(), t).moment[0]), 2 * n)) / unit()
}

fn binomial(n: usize, k: usize) -> f64 {
    (0..k).fold(1.0, |b, i| b * (n - i) as f64 / (i + 1) as f64)
}

/// `B_n` of ADR 1633: order `n` of the acceleration of one piston over `r w^2`.
fn b(n: usize) -> f64 {
    if n == 1 {
        return 1.0;
    }
    assert_eq!(n % 2, 0);
    let h = n / 2;
    let sign = if h % 2 == 0 { 1.0 } else { -1.0 };
    let mut half = 1.0; // binom(1/2, j) (-1)^j
    let mut sum = 0.0;
    for j in 1..=40 {
        half *= -(0.5 - (j as f64 - 1.0)) / j as f64;
        if j >= h {
            sum += half * L.powi(2 * j as i32 - 1) * 2.0 * sign * binomial(2 * j, j - h) / 4f64.powi(j as i32);
        }
    }
    4.0 * (h * h) as f64 * sum
}

/// `|sum weight exp(-i n f)|`.
fn phasor(c: &[Cylinder], n: usize, weight: impl Fn(&Cylinder) -> f64) -> f64 {
    let part = |f: fn(f64) -> f64| -> f64 { c.iter().map(|c| weight(c) * f(n as f64 * c.firing_angle)).sum() };
    part(f64::cos).hypot(part(f64::sin))
}

#[test]
fn a1_three_cylinders_have_no_force_of_order_one_and_two() {
    let row = row(three());
    for n in [1, 2] {
        let f = force_order(&row, n);
        println!("A1: order {n}: {f:.2e}");
        assert!(f <= 1e-12);
    }
}

#[test]
fn a2_three_cylinders_rock_with_root_three() {
    let want = 3f64.sqrt() * unit() * A;
    let got = moment_order(&row(three()), 1) * unit();
    println!("A2: {got} N m, closed form {want}, relative {:.2e}", got / want - 1.0);
    assert!((got / want - 1.0).abs() <= 1e-12);
}

#[test]
fn a3_mean_torque_is_the_work_per_cycle_over_four_pi() {
    let orders: [&[usize]; 6] = [
        &[1],
        &[1, 2],
        &[1, 3, 2],
        &[1, 3, 4, 2],
        &[1, 2, 4, 5, 3],
        &[1, 5, 3, 6, 2, 4],
    ];
    for o in orders {
        let row = row(even(o));
        let (c1, c2, c3) = (8e5, 3e5, 5e5);
        let share = |k: usize| 1.0 + 0.1 * k as f64;
        let p = |k: usize, t: f64| share(k) * (c1 * t.sin() + c2 * (2.0 * t).sin() + c3 * (t / 2.0).cos());
        let got = mean(&over_cycle(N, |t| row.torque(speed(), t, p).gas));
        let one = 2.0 * PI * (PI * BORE * BORE / 4.0) * R * (c1 + c2 * b(2) / 2.0);
        let work: f64 = (0..o.len()).map(|k| share(k) * one).sum();
        let e = got / (work / (4.0 * PI)) - 1.0;
        println!("A3: {} cylinders: {got} N m, relative {e:.2e}", o.len());
        assert!(e.abs() <= 1e-10);
    }
}

#[test]
fn a4_a_heavy_piston_and_a_wrong_throw_are_seen() {
    let mut heavy = three();
    heavy[1].reciprocating_mass += 0.001;
    let mut off = three();
    off[1].firing_angle += PI / 180.0;
    for (name, c) in [("1 g heavier", heavy), ("1 degree off", off)] {
        let row = row(c);
        for n in [1, 2] {
            let f = force_order(&row, n);
            println!("A4: {name}: order {n}: {f:.2e}");
            assert!(f > 1e-4);
        }
    }
}

#[test]
fn b1_orders_of_eight_engines_against_the_closed_form() {
    let mut spread = three();
    spread[2].place += 0.03;
    let engines = [
        even(&[1]),
        even(&[1, 2]),
        three(),
        even(&[1, 3, 4, 2]),
        even(&[1, 2, 4, 5, 3]),
        even(&[1, 5, 3, 6, 2, 4]),
        cylinders(&[0.0, PI, 3.5 * PI, 2.2]),
        spread,
    ];
    for (i, c) in engines.into_iter().enumerate() {
        let row = row(c.clone());
        for n in [1, 2, 4, 6] {
            let force = force_order(&row, n) - b(n).abs() * phasor(&c, n, |_| 1.0);
            let moment = moment_order(&row, n) / A - b(n).abs() * phasor(&c, n, |c| c.place / A);
            println!("B1: engine {i} order {n}: force {force:.2e} moment {moment:.2e}");
            assert!(force.abs() <= 1e-12 && moment.abs() <= 1e-12);
        }
    }
    // what three cylinders keep: order 6, three times that of one
    let kept = force_order(&row(three()), 6);
    println!("B1: order 6 of three cylinders {kept:.3e}");
    assert!((kept - 3.0 * b(6).abs()).abs() <= 1e-12 && kept > 1e-6);
}

#[test]
fn b2_half_the_counterweight_gives_a_turning_moment_of_constant_size() {
    let mut c = three();
    c.iter_mut().for_each(|c| c.rotating_mass = -M / 2.0);
    let row = row(c);
    let part = |i: usize| order(&over_cycle(N, |t| row.shake(speed(), t).moment[i]), 2);
    let (along, across) = (part(0), part(1));
    let want = 3f64.sqrt() / 2.0 * unit() * A;
    let at = |p: [f64; 2], t: f64| p[0] * t.cos() + p[1] * t.sin();
    for i in 0..360 {
        let t = f64::from(i) * PI / 180.0;
        let (x, y) = (at(along, t), at(across, t));
        assert!((x.hypot(y) / want - 1.0).abs() <= 1e-12, "at {i} degrees");
        // it turns against the crank: the cross product with the vector a little later is negative
        let (x2, y2) = (at(along, t + 0.01), at(across, t + 0.01));
        assert!(x * y2 - y * x2 < 0.0);
    }
}

#[test]
fn b3_inertia_torque_is_the_loss_of_kinetic_energy() {
    let row = row(cylinders(&[0.0]));
    let torque = |t: f64| row.torque(speed(), t, |_, _| 0.0).inertia;
    let scale = M * (R * speed()).powi(2);
    let steps = 2000;
    let h = PI / 2.0 / f64::from(steps);
    let weighted = |i: i32| {
        let weight = match i {
            _ if i == 0 || i == steps => 1.0,
            _ if i % 2 == 1 => 4.0,
            _ => 2.0,
        };
        weight * torque(f64::from(i) * h)
    };
    let simpson = (0..=steps).map(weighted).sum::<f64>() * h / 3.0;
    // the piston speed from the angle of the rod
    let energy = |t: f64| {
        let rod = (L * t.sin()).asin();
        0.5 * M * (R * speed() * (t + rod).sin() / rod.cos()).powi(2)
    };
    let e = (simpson - (energy(0.0) - energy(PI / 2.0))) / scale;
    let m = mean(&over_cycle(N, torque)) / scale;
    println!("B3: integral {e:.2e}, mean {m:.2e}");
    assert!(e.abs() <= 1e-10 && m.abs() <= 1e-10);
}

#[test]
fn b4_the_pulses_come_in_the_firing_order() {
    // the sample at which the torque of cylinder k alone, under a pulse after its combustion, is largest
    let peak = |row: &Row, k: usize| {
        let pulse = |j: usize, own: f64| if j == k && own < PI { own.sin().powi(2) } else { 0.0 };
        let t = over_cycle(N, |t| row.torque(speed(), t, pulse).gas);
        (0..N).max_by(|&i, &j| t[i].total_cmp(&t[j])).unwrap()
    };
    let orders: [&[usize]; 4] = [&[1, 3, 2], &[1, 3, 4, 2], &[1, 2, 4, 5, 3], &[1, 5, 3, 6, 2, 4]];
    for o in orders {
        let row = row(even(o));
        let first = peak(&row, 0);
        for (i, &number) in o.iter().enumerate() {
            let got = peak(&row, number - 1);
            assert!(got.abs_diff(first + i * N / o.len()) <= 1, "{o:?}: cylinder {number}");
        }
    }
}

#[test]
fn c1_input_without_sense_is_refused_by_name() {
    let says = |r: Result<Row, String>, want: &str| {
        let e = r.unwrap_err();
        assert!(e.contains(want), "'{e}' does not say '{want}'");
    };
    says(Row::new(R, ROD, BORE, vec![]), "0 cylinders");
    says(Row::new(R, ROD, BORE, cylinders(&[0.0; 7])), "7 cylinders");
    says(Row::new(R, R, BORE, three()), "rod length");
    says(Row::new(0.0, ROD, BORE, three()), "crank radius");
    says(Row::new(R, ROD, f64::NAN, three()), "bore");
    let with = |edit: fn(&mut Cylinder)| {
        let mut c = three();
        edit(&mut c[1]);
        Row::new(R, ROD, BORE, c)
    };
    says(with(|c| c.place = f64::NAN), "cylinder 2: place");
    says(with(|c| c.firing_angle = CYCLE), "cylinder 2: firing angle");
    says(with(|c| c.firing_angle = f64::NAN), "cylinder 2: firing angle");
    says(with(|c| c.reciprocating_mass = -0.1), "cylinder 2: reciprocating mass");
    says(with(|c| c.rotating_mass = f64::INFINITY), "cylinder 2: rotating mass");
    for o in [&[1, 1, 2][..], &[0, 1, 2], &[1, 2, 4]] {
        assert!(even_firing(o).unwrap_err().contains("firing order"));
    }
}
