//! F-1055 (ADR 1576): lift, moment and pitch damping of a pitching thin section in laminar flow against Theodorsen's closed
//! form. T1 to T3 check the closed form alone; F1 is the fast flow run; the others are ignored records.

use rcfd_fv::ddt::TimeScheme;
use rcfd_post::aerodamp_points::BaseSettings;
use std::f64::consts::PI;

#[path = "common/section.rs"]
mod section;
#[path = "common/theodorsen.rs"]
mod theodorsen;
use section::*;
use theodorsen::*;

#[test]
fn t_the_closed_form_has_its_limits() {
    let mut ch = Checks::default();
    let k = 1e-5;
    let slow = {
        // ln(i k/2) = ln(k/2) + i pi/2
        let l = ((k / 2.0f64).ln() + 0.577_215_664_901_532_9, PI / 2.0);
        add(ONE, mul((0.0, k), l))
    };
    ch.at_most("T1 slow", abs(sub(theodorsen((0.0, k)), slow)), 1e-6);
    let fast = add((0.5, 0.0), div(ONE, (0.0, 800.0)));
    ch.at_most("T1 fast", abs(sub(theodorsen((0.0, 100.0)), fast)), 1e-5);
    for a in [0.0, -0.5] {
        let (l, m) = closed_form((0.0, k), (0.0, 0.0), a);
        ch.at_most(
            &format!("T2 slow lift a={a}"),
            abs(sub(l, (2.0 * PI, 0.0))) / (2.0 * PI),
            1e-3,
        );
        let quasi = (2.0 * PI * (a + 0.5), 0.0);
        ch.at_most(&format!("T2 slow moment a={a}"), abs(sub(m, quasi)) / PI, 1e-3);
        let (_, m) = closed_form((0.0, 1e3), (0.0, 0.0), a);
        let mass = PI * (0.125 + a * a) * 1e6;
        ch.at_most(&format!("T2 fast moment a={a}"), abs(sub(m, (mass, 0.0))) / mass, 1e-2);
    }
    for (k, row) in [
        (0.2, [0.7466, -1.2, 2.4562, -16.0, 0.6782]),
        (0.5, [0.6826, 21.4, 2.2387, -20.6, 0.7892]),
        (1.0, [0.8920, 48.6, 2.4735, -24.8, 1.0385]),
    ] {
        let (l, m) = closed_form((0.0, k), (0.0, 0.0), 0.0);
        let got = [abs(l) / (2.0 * PI), deg(l), abs(m), deg(m), -m.1];
        let worst = got.iter().zip(&row).zip([1e-4, 0.1, 1e-4, 0.1, 1e-4]);
        let ok = worst.clone().all(|((x, y), e)| (x - y).abs() <= 0.501 * e);
        ch.row(&format!("T3 table k={k}"), ok, format!("{got:.4?}"));
        // the work as the sum of moment times turn over a cycle of cos(t), per alpha0^2
        let n = 64;
        let sum: f64 = (0..n)
            .map(|i| {
                let (s, c) = (2.0 * PI * i as f64 / n as f64).sin_cos();
                (m.0 * c - m.1 * s) * -s * 2.0 * PI / n as f64
            })
            .sum();
        ch.at_most(&format!("T3 work k={k}"), (sum / (PI * m.1) - 1.0).abs(), 1e-12);
    }
    let (l, m) = closed_form((0.0, 0.5), (0.0, 1.0), 0.0);
    let work = m.1 - mul(l, (0.0, -1.0)).1;
    ch.row("T3 pitch with heave", (work - 1.563).abs() < 5e-4, format!("{work:.4}"));
    ch.finish();
}

/// 64 and 128 steps and their extrapolation against the closed form: L1, M1, X1, X2, S2.
fn frequency(ch: &mut Checks, section: &mut Section, s: &Setup, k: f64) -> (Run, Run) {
    let a = driven(section, s, "64", k, 64, false);
    let b = driven(section, s, "128", k, 128, false);
    let e = extrapolated(&a, &b);
    compare(ch, &format!("k={k}"), &e, (0.0, k), [0.1, 5.0, 0.1]);
    for r in [&a, &b] {
        ch.at_most(&format!("X2 work k={k}"), r.faces, 1e-2);
    }
    ch.at_most(&format!("S2 step k={k}"), (a.xi / b.xi - 1.0).abs(), 1e-2);
    (a, e)
}

/// I1: twice the outer iterations against the run `a` at 64 steps.
fn iterations(ch: &mut Checks, section: &mut Section, s: &Setup, k: f64, a: &Run) {
    let s = Setup {
        n_outer: 2 * s.n_outer,
        ..s.clone()
    };
    let r = driven(section, &s, "I1 twice the outer iterations", k, 64, false);
    let d = |x: C, y: C| abs(sub(div(x, y), ONE));
    ch.at_most(&format!("I1 k={k}"), d(r.lift, a.lift).max(d(r.moment, a.moment)), 1e-2);
}

fn differs(id: &str, r: &Run, base: &Run) -> f64 {
    let d = |a: C, b: C| abs(sub(div(a, b), ONE));
    let v = [
        d(r.lift, base.lift),
        d(r.moment, base.moment),
        (r.xi / base.xi - 1.0).abs(),
    ];
    println!(
        "{id}: change of lift {:.2e}, moment {:.2e}, Xi {:.2e}",
        v[0], v[1], v[2]
    );
    v[0].max(v[1]).max(v[2])
}

#[test]
#[ignore = "known miss of ADR 1576: lift met; Xi 15 % low, limit 10 %"]
fn record_k02_known_miss() {
    let mut ch = Checks::default();
    let slow = Setup { n_outer: 40, ..RECORD };
    let mut section = based(&slow);
    let (a, _) = frequency(&mut ch, &mut section, &slow, 0.2);
    iterations(&mut ch, &mut section, &slow, 0.2, &a);
    let s = Setup {
        radius: 0.5 * slow.radius,
        ..slow
    };
    let r = driven(&mut based(&s), &s, "V4 half the domain", 0.2, 64, false);
    differs("V4", &r, &a);
    ch.finish();
}

#[test]
#[ignore = "known miss of ADR 1576: lift 15 % low and 5.2 deg late, Xi 24 % low, E1 12 % low; limits 10 %, 5 deg"]
fn record_k05_known_miss() {
    let mut ch = Checks::default();
    let mut section = based(&RECORD);
    let (a, _) = frequency(&mut ch, &mut section, &RECORD, 0.5);
    let r = driven(&mut section, &RECORD, "E1 with heave", 0.5, 64, true);
    let (l, m) = closed_form((0.0, 0.5), (0.0, 1.0), 0.0);
    let work = m.1 - mul(l, (0.0, -1.0)).1;
    ch.row("E1 the fluid gives energy", -r.xi > 0.0, format!("{:+.4}", -r.xi));
    ch.at_most(
        &format!("E1 value (closed form {work:+.4})"),
        (-r.xi / work - 1.0).abs(),
        0.1,
    );
    ch.at_most("X2 work E1", r.faces, 1e-2);
    let s = Setup {
        alpha0: 2.0 * RECORD.alpha0,
        ..RECORD
    };
    let r = driven(&mut section, &s, "V3 twice the amplitude", 0.5, 64, false);
    ch.at_most("V3", differs("V3", &r, &a), 2e-2);
    ch.finish();
}

#[test]
#[ignore = "known miss of ADR 1576: lift 19 % low, moment phase 7.1 deg, Xi 31 % low; limits 10 %, 5 deg"]
fn record_k10_known_miss() {
    let mut ch = Checks::default();
    let mut section = based(&RECORD);
    let (a, e) = frequency(&mut ch, &mut section, &RECORD, 1.0);
    let s = Setup {
        scheme: TimeScheme::ImplicitEuler,
        ..RECORD
    };
    let r = driven(&mut section, &s, "S1 Euler", 1.0, 64, false);
    let form = |z| closed_form(z, (0.0, 0.0), 0.0).0;
    let (got, want) = (
        div(r.lift, e.lift),
        div(form(symbol(TimeScheme::ImplicitEuler, 1.0, 64)), form((0.0, 1.0))),
    );
    println!("S1 ratio {got:.4?}, closed form {want:.4?}; Xi {:.4}", r.xi / e.xi);
    ch.at_most("S1", abs(sub(got, want)), 1e-2);
    iterations(&mut ch, &mut section, &RECORD, 1.0, &a);
    ch.finish();
}

#[test]
#[ignore = "record of ADR 1576, hosted only"]
fn record_section_and_reynolds() {
    let a = driven(&mut based(&RECORD), &RECORD, "64", 0.5, 64, false);
    let thick = Setup {
        e: 0.06,
        d: 0.04,
        ..RECORD
    };
    let r = driven(&mut based(&thick), &thick, "V1 thick", 0.5, 64, false);
    differs("V1", &r, &a);
    let slow = Setup {
        reynolds: 0.25 * RECORD.reynolds,
        ..RECORD
    };
    let r = driven(&mut based(&slow), &slow, "V2 a quarter of Re", 0.5, 64, false);
    differs("V2", &r, &a);
}

#[test]
#[ignore = "record of ADR 1576, hosted only"]
fn record_mesh() {
    let mut ch = Checks::default();
    let a = driven(&mut based(&RECORD), &RECORD, "64", 0.5, 64, false);
    let fine = Setup {
        cells: (RECORD.cells.0 * 3 / 2, RECORD.cells.1 * 3 / 2),
        first: RECORD.first / 1.5,
        ..RECORD
    };
    let r = driven(&mut based(&fine), &fine, "V5 fine", 0.5, 64, false);
    ch.at_most("V5", differs("V5", &r, &a), 3e-2);
    ch.finish();
}

/// The coarse mesh and the short history of the fast test.
fn fast_run() -> Run {
    let s = Setup {
        cells: (128, 48),
        radius: 40.0,
        cycles: 3,
        base: BaseSettings {
            tolerance: 1e-3,
            ..RECORD.base
        },
        ..RECORD
    };
    driven(&mut based(&s), &s, "F1", 1.0, 32, false)
}

#[test]
fn f1_a_short_coarse_run_is_near_the_closed_form() {
    let mut ch = Checks::default();
    let r = fast_run();
    // the value of Xi is the known miss below
    compare(
        &mut ch,
        "F1",
        &r,
        symbol(TimeScheme::Bdf2, 1.0, 32),
        [0.2, 10.0, f64::INFINITY],
    );
    ch.at_most("X2 work F1", r.faces, 1e-2);
    ch.finish();
}

#[test]
#[ignore = "known miss of ADR 1576: Xi 29 % low, limit 20 %"]
fn f1_the_damping_of_the_short_coarse_run_known_miss() {
    let (_, m) = closed_form(symbol(TimeScheme::Bdf2, 1.0, 32), (0.0, 0.0), 0.0);
    let mut ch = Checks::default();
    ch.at_most("X1 Xi F1", (fast_run().xi / -m.1 - 1.0).abs(), 0.2);
    ch.finish();
}

/// V6, V7 (ADR 1576, amendment 2): the section with a tail four times thinner, and that section at four times the
/// Reynolds number. Recorded; the prediction is judged in the ADR.
#[test]
#[ignore = "record of ADR 1576, hosted only"]
fn record_sharp_tail() {
    let sharp = Setup {
        d: 0.005,
        n_outer: 40,
        ..RECORD
    };
    let thin_layer = Setup {
        reynolds: 4.0 * RECORD.reynolds,
        first: 0.5 * RECORD.first,
        ..sharp.clone()
    };
    for (id, s, ks) in [("V6", sharp, &[0.5, 1.0, 0.2][..]), ("V7", thin_layer, &[0.5][..])] {
        let mut section = based(&s);
        for &k in ks {
            let r = driven(&mut section, &s, id, k, 64, false);
            // printed against the registered limits, judged nowhere
            compare(
                &mut Checks::default(),
                &format!("{id} k={k}"),
                &r,
                (0.0, k),
                [0.1, 5.0, 0.1],
            );
        }
    }
}
