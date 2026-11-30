//! ADR 0950, F-1063: table, limit and brake connectors and massless DOFs of `rcfd_fv::region_dof`. Checks T1, T2, L1, L2,
//! S1, B1, B2, MS1, R2 and N2 of the registration, with the models, measurements and limits fixed there before the code
//! ran. Each test prints its numbers and `met` or `MISSED` per row before its assertions.

use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::region_dof::{
    Argument, ConnectorKind, ConnectorSpec, DofRef, DofSpec, DofSystem, Engage, EventKind, ExtraConnectorSpec,
    ExtraKind, Extrapolation, LimitAction, LimitOn, MotionSpec,
};
use rcfd_fv::sixdof::Integrator;

const Z: Vec3 = [0.0, 0.0, 1.0];
const BOTH: [(Integrator, &str); 2] = [(Integrator::Rk4, "rk4"), (Integrator::Newmark, "newmark")];

fn motion(name: &str, region: Option<&str>, dofs: Vec<DofSpec>) -> MotionSpec {
    MotionSpec {
        name: name.into(),
        region: region.map(|r| r.into()),
        dofs,
    }
}

fn con(name: &str, kind: ConnectorKind, a: (&str, &str), b: Option<(&str, &str)>) -> ConnectorSpec {
    ConnectorSpec {
        name: name.into(),
        kind,
        a: DofRef::new(a.0, a.1),
        b: b.map(|b| DofRef::new(b.0, b.1)),
    }
}

fn xcon(name: &str, kind: ExtraKind, a: (&str, &str), b: Option<(&str, &str)>) -> ExtraConnectorSpec {
    ExtraConnectorSpec {
        name: name.into(),
        kind,
        a: DofRef::new(a.0, a.1),
        b: b.map(|b| DofRef::new(b.0, b.1)),
    }
}

fn table(against: Argument, points: &[[f64; 2]], extrapolation: Extrapolation) -> ExtraKind {
    ExtraKind::Table {
        against,
        points: points.to_vec(),
        extrapolation,
    }
}

fn row(id: &str, what: &str, measured: f64, limit: f64) -> bool {
    let ok = measured <= limit;
    println!(
        "{id} {what}: measured {measured:.3e}, limit {limit:.1e}: {}",
        if ok { "met" } else { "MISSED" }
    );
    ok
}

fn flag(id: &str, what: &str, ok: bool) -> bool {
    println!("{id} {what}: {}", if ok { "met" } else { "MISSED" });
    ok
}

/// Period from the sign changes of `x` (ADR 0948, "Checks").
fn period(x: &[f64], dt: f64) -> (f64, usize) {
    let mut t = Vec::new();
    for n in 0..x.len() - 1 {
        let (a, b) = (x[n], x[n + 1]);
        if a != 0.0 && !((a > 0.0 && b > 0.0) || (a < 0.0 && b < 0.0)) {
            t.push(dt * (n as f64 + a / (a - b)));
        }
    }
    (2.0 * (t[t.len() - 1] - t[0]) / (t.len() - 1) as f64, t.len())
}

fn rel(m: f64, e: f64) -> f64 {
    (m - e).abs() / e.abs()
}

fn cup(points: &[[f64; 2]]) -> DofSystem {
    DofSystem::with_connectors(
        vec![motion(
            "cup",
            Some("cup_zone"),
            vec![DofSpec::rotation("spin", Z, vec3::ZERO, 0.5)],
        )],
        vec![],
        vec![xcon(
            "generator",
            table(Argument::Speed, points, Extrapolation::Refuse),
            ("cup", "spin"),
            None,
        )],
        false,
    )
    .unwrap()
}

#[test]
fn t1_table_torque_spin_up() {
    let mut ok = true;
    for (integ, name) in BOTH {
        let mut s = cup(&[[-0.5, 0.45], [1.0, 0.3], [2.0, 0.2], [3.0, 0.1], [5.0, -0.1]]);
        let mut worst: f64 = 0.0;
        for _ in 0..2500 {
            s.advance(0.01, integ, &[0.0]).unwrap();
            let exact = 4.0 * (1.0 - (-0.2 * s.time()).exp());
            worst = worst.max((s.rate(0) - exact).abs() / 4.0);
        }
        println!("T1 {name}: Omega at t = {} is {:.15}", s.time(), s.rate(0));
        let lim = match integ {
            Integrator::Rk4 => 1e-12,
            Integrator::Newmark => 3e-7,
        };
        ok &= row("T1", &format!("{name} largest error of Omega over a/b"), worst, lim);
    }
    assert!(ok, "T1 missed");
}

fn wheel(ex: Extrapolation) -> DofSystem {
    DofSystem::with_connectors(
        vec![motion(
            "wheel",
            None,
            vec![DofSpec::rotation("spin", Z, vec3::ZERO, 2.0)],
        )],
        vec![],
        vec![xcon(
            "drive",
            table(Argument::Time, &[[0.0, 1.0], [1.0, 2.0]], ex),
            ("wheel", "spin"),
            None,
        )],
        false,
    )
    .unwrap()
}

#[test]
fn t2_table_out_of_range_refuse_and_hold() {
    let mut ok = true;
    for (integ, name) in BOTH {
        // (a) hold
        let mut s = wheel(Extrapolation::Hold);
        let mut worst: f64 = 0.0;
        for _ in 0..16 {
            s.advance(0.125, integ, &[0.0]).unwrap();
            let t = s.time();
            let exact = if t <= 1.0 {
                (t + 0.5 * t * t) / 2.0
            } else {
                (1.5 + 2.0 * (t - 1.0)) / 2.0
            };
            worst = worst.max(rel(s.rate(0), exact));
        }
        ok &= row("T2", &format!("{name} (a) hold, relative error of Omega"), worst, 1e-12);
        // (b) refuse against time
        let mut s = wheel(Extrapolation::Refuse);
        let mut good = 0;
        for _ in 0..8 {
            if s.advance(0.125, integ, &[0.0]).is_ok() {
                good += 1;
            }
        }
        let before = (s.time().to_bits(), s.position(0).to_bits(), s.rate(0).to_bits());
        let r = s.advance(0.125, integ, &[0.0]);
        let after = (s.time().to_bits(), s.position(0).to_bits(), s.rate(0).to_bits());
        println!("T2 {name} (b): {good} steps, then {r:?}");
        ok &= flag(
            "T2",
            &format!("{name} (b) 8 steps, the 9th refused naming 'drive', state unchanged"),
            good == 8 && matches!(&r, Err(e) if e.contains("'drive'")) && before == after,
        );
        // (c) refuse against speed
        let mut s = cup(&[[0.0, 0.4], [2.0, 0.2]]);
        let tc = 5.0 * 2f64.ln();
        let mut refused = None;
        for _ in 0..10_000 {
            let t0 = s.time();
            let before = (s.time().to_bits(), s.position(0).to_bits(), s.rate(0).to_bits());
            if let Err(e) = s.advance(0.01, integ, &[0.0]) {
                let after = (s.time().to_bits(), s.position(0).to_bits(), s.rate(0).to_bits());
                refused = Some((t0, e, before == after));
                break;
            }
        }
        let good = match &refused {
            Some((t0, e, same)) => {
                println!("T2 {name} (c): refused at t0 = {t0}, t_c = {tc}: {e}");
                e.contains("'generator'") && *same && t0 - 1e-9 < tc && tc <= t0 + 0.01 + 1e-9
            }
            None => false,
        };
        ok &= flag(
            "T2",
            &format!("{name} (c) refused naming 'generator' in the step holding t_c, state unchanged"),
            good,
        );
    }
    assert!(ok, "T2 missed");
}

#[test]
fn l1_position_stop_with_restitution() {
    let mut ok = true;
    for (integ, name) in BOTH {
        let mut s = DofSystem::with_connectors(
            vec![motion(
                "slider",
                None,
                vec![DofSpec::translation("x", [1.0, 0.0, 0.0], 2.0).starting(0.0, 0.8)],
            )],
            vec![],
            vec![xcon(
                "end",
                ExtraKind::Limit {
                    on: LimitOn::Position,
                    min: None,
                    max: Some(0.3),
                    action: LimitAction::Stop { restitution: 0.5 },
                },
                ("slider", "x"),
                None,
            )],
            false,
        )
        .unwrap();
        for _ in 0..100 {
            s.advance(0.01, integ, &[0.0]).unwrap();
        }
        let ev = s.events().to_vec();
        println!(
            "L1 {name}: events {ev:?}; q at t = {} is {:.17}",
            s.time(),
            s.position(0)
        );
        let one = ev.len() == 1 && ev[0].kind == EventKind::Stop && ev[0].connector == "end";
        ok &= flag("L1", &format!("{name} one event Stop of 'end'"), one);
        if one {
            ok &= row(
                "L1",
                &format!("{name} event time, relative"),
                rel(ev[0].time, 0.375),
                1e-12,
            );
            ok &= row(
                "L1",
                &format!("{name} rate after, relative"),
                rel(ev[0].rate_after, -0.4),
                1e-12,
            );
        }
        ok &= row(
            "L1",
            &format!("{name} final position over 0.3"),
            (s.position(0) - 0.05).abs() / 0.3,
            1e-12,
        );
    }
    assert!(ok, "L1 missed");
}

#[test]
fn l2_position_stop_holds_under_load() {
    let ts = (10.0f64 / 3.0).sqrt();
    let mut ok = true;
    for (integ, name) in BOTH {
        let mut s = DofSystem::with_connectors(
            vec![motion(
                "flap",
                None,
                vec![DofSpec::rotation("hinge", Z, vec3::ZERO, 2.0)],
            )],
            vec![con(
                "push",
                ConnectorKind::ConstantLoad { value: 0.6 },
                ("flap", "hinge"),
                None,
            )],
            vec![xcon(
                "stop",
                ExtraKind::Limit {
                    on: LimitOn::Position,
                    min: None,
                    max: Some(0.5),
                    action: LimitAction::Stop { restitution: 0.0 },
                },
                ("flap", "hinge"),
                None,
            )],
            false,
        )
        .unwrap();
        let (mut dq, mut dv): (f64, f64) = (0.0, 0.0);
        for _ in 0..400 {
            s.advance(0.01, integ, &[0.0]).unwrap();
            if let Some(e) = s.events().first() {
                if s.time() >= e.time {
                    dq = dq.max((s.position(0) - 0.5).abs());
                    dv = dv.max(s.rate(0).abs());
                }
            }
        }
        let ev = s.events().to_vec();
        println!("L2 {name}: events {ev:?}");
        let one = ev.len() == 1 && ev[0].kind == EventKind::Stop;
        ok &= flag("L2", &format!("{name} one event Stop"), one);
        if one {
            ok &= row(
                "L2",
                &format!("{name} event time, relative"),
                rel(ev[0].time, ts),
                1e-12,
            );
        }
        ok &= row("L2", &format!("{name} largest abs(theta - 0.5) after"), dq, 1e-12);
        ok &= row("L2", &format!("{name} largest abs(Omega) after"), dv, 1e-12);
        let c = s.extra_index("stop").unwrap();
        ok &= row(
            "L2",
            &format!("{name} the stop's load, relative to -0.6"),
            rel(s.extra_load(c), -0.6),
            1e-12,
        );
    }
    assert!(ok, "L2 missed");
}

fn governed(action: LimitAction) -> DofSystem {
    DofSystem::with_connectors(
        vec![motion(
            "rotor",
            None,
            vec![DofSpec::rotation("spin", Z, vec3::ZERO, 2.0)],
        )],
        vec![con(
            "push",
            ConnectorKind::ConstantLoad { value: 0.6 },
            ("rotor", "spin"),
            None,
        )],
        vec![xcon(
            "governor",
            ExtraKind::Limit {
                on: LimitOn::Speed,
                min: None,
                max: Some(0.9),
                action,
            },
            ("rotor", "spin"),
            None,
        )],
        false,
    )
    .unwrap()
}

#[test]
fn s1_speed_limit_stop_and_end_run() {
    let mut ok = true;
    for (integ, name) in BOTH {
        let mut s = governed(LimitAction::Stop { restitution: 0.0 });
        let mut worst: f64 = 0.0;
        for _ in 0..1000 {
            s.advance(0.007, integ, &[0.0]).unwrap();
            worst = worst.max((s.rate(0) - (0.3 * s.time()).min(0.9)).abs() / 0.9);
        }
        let ev = s.events().to_vec();
        println!("S1 {name} (a): events {ev:?}");
        let one = ev.len() == 1 && ev[0].kind == EventKind::SpeedHeld;
        ok &= flag("S1", &format!("{name} (a) one event SpeedHeld"), one);
        if one {
            ok &= row(
                "S1",
                &format!("{name} (a) event time, relative"),
                rel(ev[0].time, 3.0),
                1e-12,
            );
        }
        ok &= row(
            "S1",
            &format!("{name} (a) largest error of Omega over 0.9"),
            worst,
            1e-12,
        );
        let mut s = governed(LimitAction::EndRun);
        let mut steps = 0;
        while s.run_ended().is_none() && steps < 1000 {
            s.advance(0.007, integ, &[0.0]).unwrap();
            steps += 1;
        }
        let ev = s.events().to_vec();
        let next = s.advance(0.007, integ, &[0.0]);
        println!(
            "S1 {name} (b): after {steps} steps, events {ev:?}, time {}, next {next:?}",
            s.time()
        );
        let good = ev.len() == 1
            && ev[0].kind == EventKind::EndRun
            && s.time() == ev[0].time
            && matches!(&next, Err(e) if e.contains("'governor'"));
        ok &= flag(
            "S1",
            &format!("{name} (b) the run ends at the event, the next step refused naming 'governor'"),
            good,
        );
        if ev.len() == 1 {
            ok &= row(
                "S1",
                &format!("{name} (b) event time, relative"),
                rel(ev[0].time, 3.0),
                1e-12,
            );
        }
    }
    assert!(ok, "S1 missed");
}

fn drum(q: f64, engage: Engage) -> DofSystem {
    DofSystem::with_connectors(
        vec![motion(
            "drum",
            None,
            vec![DofSpec::rotation("spin", Z, vec3::ZERO, 2.0)],
        )],
        vec![con(
            "load",
            ConnectorKind::ConstantLoad { value: q },
            ("drum", "spin"),
            None,
        )],
        vec![xcon(
            "brake",
            ExtraKind::Brake { torque: 1.0, engage },
            ("drum", "spin"),
            None,
        )],
        false,
    )
    .unwrap()
}

#[test]
fn b1_brake_sticks_below_and_slips_above_its_torque() {
    let mut ok = true;
    for (integ, name) in BOTH {
        let mut s = drum(0.6, Engage::AtTime(0.0));
        let mut worst: f64 = 0.0;
        for _ in 0..1000 {
            s.advance(0.01, integ, &[0.0]).unwrap();
            worst = worst.max(s.rate(0).abs());
        }
        ok &= row(
            "B1",
            &format!("{name} (a) largest abs(Omega) under Q = 0.6 < T"),
            worst,
            1e-14,
        );
        let c = s.extra_index("brake").unwrap();
        ok &= row(
            "B1",
            &format!("{name} (a) brake load, relative to -0.6"),
            rel(s.extra_load(c), -0.6),
            1e-12,
        );
        let mut s = drum(1.5, Engage::AtTime(0.5));
        let mut worst: f64 = 0.0;
        for _ in 0..1000 {
            s.advance(0.01, integ, &[0.0]).unwrap();
            let t = s.time();
            let exact = if t <= 0.5 { 0.75 * t } else { 0.375 + 0.25 * (t - 0.5) };
            worst = worst.max(rel(s.rate(0), exact));
        }
        let ev = s.events().to_vec();
        println!("B1 {name} (b): events {ev:?}");
        let one = ev.len() == 1 && ev[0].kind == EventKind::BrakeEngaged;
        ok &= flag("B1", &format!("{name} (b) one event BrakeEngaged"), one);
        if one {
            ok &= row(
                "B1",
                &format!("{name} (b) engagement time, relative"),
                rel(ev[0].time, 0.5),
                1e-12,
            );
        }
        ok &= row(
            "B1",
            &format!("{name} (b) largest relative error of Omega in slip"),
            worst,
            1e-12,
        );
        let c = s.extra_index("brake").unwrap();
        ok &= row(
            "B1",
            &format!("{name} (b) brake load, relative to -1.0"),
            rel(s.extra_load(c), -1.0),
            1e-12,
        );
    }
    assert!(ok, "B1 missed");
}

/// Known miss of the registered run (ADR 0950, addendum "Amendment 1"): RK4 recorded the engagement only, no stick
/// (largest error of Omega 3.000e-3 over 0.9, largest abs(Omega) after t_s 2.700e-3); Newmark refused a step (the
/// fixed-point iteration did not converge). The slip load's sign was taken per stage, so the friction chattered about zero
/// inside a step. Limits intact.
#[test]
#[ignore = "known miss of ADR 0950's registered run (B2); see Amendment 1"]
fn b2_brake_engaged_at_speed_slips_to_rest_and_sticks_known_miss() {
    let mut ok = true;
    for (integ, name) in BOTH {
        let mut s = drum(0.6, Engage::AtSpeed(0.9));
        let (mut worst, mut rest): (f64, f64) = (0.0, 0.0);
        for _ in 0..1500 {
            s.advance(0.007, integ, &[0.0]).unwrap();
            let t = s.time();
            let exact = if t <= 3.0 {
                0.3 * t
            } else if t <= 7.5 {
                0.9 - 0.2 * (t - 3.0)
            } else {
                0.0
            };
            worst = worst.max((s.rate(0) - exact).abs() / 0.9);
            if t > 7.5 {
                rest = rest.max(s.rate(0).abs());
            }
        }
        let ev = s.events().to_vec();
        println!("B2 {name}: events {ev:?}");
        let two = ev.len() == 2 && ev[0].kind == EventKind::BrakeEngaged && ev[1].kind == EventKind::BrakeStick;
        ok &= flag(
            "B2",
            &format!("{name} events BrakeEngaged then BrakeStick, no other"),
            two,
        );
        if two {
            ok &= row(
                "B2",
                &format!("{name} engagement time, relative"),
                rel(ev[0].time, 3.0),
                1e-12,
            );
            ok &= row(
                "B2",
                &format!("{name} stick time, relative"),
                rel(ev[1].time, 7.5),
                1e-12,
            );
        }
        ok &= row("B2", &format!("{name} largest error of Omega over 0.9"), worst, 1e-12);
        ok &= row("B2", &format!("{name} largest abs(Omega) after t_s"), rest, 1e-14);
    }
    assert!(ok, "B2 missed");
}

/// B2 again on the corrected slip law (ADR 0950, Amendment 1), with B2's model and limits.
#[test]
fn b2a1_brake_engaged_at_speed_slips_to_rest_and_sticks() {
    let mut ok = true;
    for (integ, name) in BOTH {
        let mut s = drum(0.6, Engage::AtSpeed(0.9));
        let (mut worst, mut rest): (f64, f64) = (0.0, 0.0);
        for _ in 0..1500 {
            s.advance(0.007, integ, &[0.0]).unwrap();
            let t = s.time();
            let exact = if t <= 3.0 {
                0.3 * t
            } else if t <= 7.5 {
                0.9 - 0.2 * (t - 3.0)
            } else {
                0.0
            };
            worst = worst.max((s.rate(0) - exact).abs() / 0.9);
            if t > 7.5 {
                rest = rest.max(s.rate(0).abs());
            }
        }
        let ev = s.events().to_vec();
        println!("B2-A1 {name}: events {ev:?}");
        let two = ev.len() == 2 && ev[0].kind == EventKind::BrakeEngaged && ev[1].kind == EventKind::BrakeStick;
        ok &= flag(
            "B2-A1",
            &format!("{name} events BrakeEngaged then BrakeStick, no other"),
            two,
        );
        if two {
            ok &= row(
                "B2-A1",
                &format!("{name} engagement time, relative"),
                rel(ev[0].time, 3.0),
                1e-12,
            );
            ok &= row(
                "B2-A1",
                &format!("{name} stick time, relative"),
                rel(ev[1].time, 7.5),
                1e-12,
            );
        }
        ok &= row(
            "B2-A1",
            &format!("{name} largest error of Omega over 0.9"),
            worst,
            1e-12,
        );
        ok &= row("B2-A1", &format!("{name} largest abs(Omega) after t_s"), rest, 1e-14);
    }
    assert!(ok, "B2-A1 missed");
}

fn massless_system() -> Result<DofSystem, String> {
    let spring = |k: f64| ConnectorKind::TorsionalSpring {
        stiffness: k,
        rest: 0.0,
    };
    DofSystem::with_connectors(
        vec![
            motion(
                "rotor",
                None,
                vec![DofSpec::rotation("spin", Z, vec3::ZERO, 2.0).starting(0.1, 0.0)],
            ),
            motion("node", None, vec![DofSpec::rotation("spin", Z, vec3::ZERO, 0.0)]),
        ],
        vec![
            con("shaft", spring(30.0), ("rotor", "spin"), Some(("node", "spin"))),
            con("mount", spring(20.0), ("node", "spin"), None),
            con(
                "preload",
                ConnectorKind::ConstantLoad { value: 0.5 },
                ("node", "spin"),
                None,
            ),
        ],
        vec![],
        true,
    )
}

#[test]
fn ms1_massless_dof_by_static_condensation() {
    let t_exact = 2.0 * std::f64::consts::PI / 6f64.sqrt();
    let dt = t_exact / 250.0;
    let mut ok = true;
    for (integ, name) in BOTH {
        let mut s = massless_system().unwrap();
        let (o, m) = (
            s.dof_index("rotor", "spin").unwrap(),
            s.dof_index("node", "spin").unwrap(),
        );
        let ident = |s: &DofSystem| (s.position(m) - (30.0 * s.position(o) + 0.5) / 50.0).abs();
        let mut d = vec![s.position(o) - 0.025];
        let mut worst = ident(&s);
        for _ in 0..2505 {
            s.advance(dt, integ, &[0.0, 0.0]).unwrap();
            d.push(s.position(o) - 0.025);
            worst = worst.max(ident(&s));
        }
        let (t, nt) = period(&d, dt);
        println!("MS1 {name}: T {t:.15} from {nt} sign changes, closed form {t_exact:.15}");
        let lim = match integ {
            Integrator::Rk4 => 1e-8,
            Integrator::Newmark => 1e-4,
        };
        ok &= row(
            "MS1",
            &format!("{name} period of theta - theta*, relative"),
            rel(t, t_exact),
            lim,
        );
        ok &= row(
            "MS1",
            &format!("{name} largest condensation identity residual"),
            worst,
            1e-14,
        );
    }
    assert!(ok, "MS1 missed");
}

fn nine() -> (Vec<MotionSpec>, Vec<ConnectorSpec>) {
    let ms = vec![
        motion(
            "rotor",
            Some("rotor_zone"),
            vec![DofSpec::rotation("spin", Z, vec3::ZERO, 1.0).starting(0.2, 1.0)],
        ),
        motion(
            "flywheel",
            None,
            vec![DofSpec::rotation("spin", Z, vec3::ZERO, 3.0).starting(-0.1, 0.0)],
        ),
        motion(
            "slider",
            Some("piston_zone"),
            vec![DofSpec::translation("stroke", [1.0, 0.0, 0.0], 2.0).starting(0.0, -0.5)],
        ),
    ];
    let r = ("rotor", "spin");
    let f = ("flywheel", "spin");
    let sl = ("slider", "stroke");
    let tors = |k: f64, rest: f64| ConnectorKind::TorsionalSpring { stiffness: k, rest };
    let cons = vec![
        con("shaft", tors(12.0, 0.0), r, Some(f)),
        con("rotor_spring", tors(5.0, 0.1), r, None),
        con("flywheel_damper", ConnectorKind::Damper { damping: 0.3 }, f, None),
        con("shaft_damper", ConnectorKind::Damper { damping: 0.1 }, r, Some(f)),
        con("rotor_drive", ConnectorKind::ConstantLoad { value: 0.7 }, r, None),
        con("motor", ConnectorKind::ConstantLoad { value: 0.2 }, r, Some(f)),
        con(
            "slider_spring",
            ConnectorKind::LinearSpring {
                stiffness: 8.0,
                rest: 0.05,
            },
            sl,
            None,
        ),
        con("slider_damper", ConnectorKind::Damper { damping: 0.2 }, sl, None),
        con("slider_push", ConnectorKind::ConstantLoad { value: 0.4 }, sl, None),
    ];
    (ms, cons)
}

fn history(mut s: DofSystem, integ: Integrator) -> Vec<Vec<f64>> {
    let dt = std::f64::consts::PI / 2.0 / 250.0;
    let mut h = Vec::new();
    for _ in 0..2500 {
        s.advance(dt, integ, &[0.0, 0.0, 0.0]).unwrap();
        h.push((0..3).flat_map(|i| [s.position(i), s.rate(i)]).collect());
    }
    h
}

#[test]
fn r2_f1062_connectors_keep_their_results() {
    let mut ok = true;
    for (integ, name) in BOTH {
        let (m, c) = nine();
        let base = history(DofSystem::new(m.clone(), c.clone()).unwrap(), integ);
        let same = history(
            DofSystem::with_connectors(m.clone(), c.clone(), vec![], false).unwrap(),
            integ,
        );
        let zero = xcon(
            "zero",
            table(Argument::Time, &[[0.0, 0.0], [100.0, 0.0]], Extrapolation::Hold),
            ("rotor", "spin"),
            None,
        );
        let path = history(DofSystem::with_connectors(m, c, vec![zero], false).unwrap(), integ);
        let bits = base
            .iter()
            .zip(&same)
            .all(|(a, b)| a.iter().zip(b).all(|(x, y)| x.to_bits() == y.to_bits()));
        ok &= flag(
            "R2",
            &format!("{name} new and with_connectors without extras equal bit for bit"),
            bits,
        );
        let mut worst: f64 = 0.0;
        for k in 0..6 {
            let scale = base.iter().map(|r| r[k].abs()).fold(0.0, f64::max);
            let diff = base
                .iter()
                .zip(&path)
                .map(|(a, b)| (a[k] - b[k]).abs())
                .fold(0.0, f64::max);
            worst = worst.max(diff / scale);
        }
        ok &= row(
            "R2",
            &format!("{name} the path of D6 with a zero table against new, relative"),
            worst,
            1e-13,
        );
    }
    assert!(ok, "R2 missed");
}

#[test]
fn n2_set_up_errors_are_refused_with_names() {
    let rot = |n: &str, i: f64| DofSpec::rotation(n, Z, vec3::ZERO, i);
    let one = |extra: ExtraConnectorSpec| {
        DofSystem::with_connectors(vec![motion("a", None, vec![rot("r", 1.0)])], vec![], vec![extra], false)
    };
    let lim = |min: Option<f64>, max: Option<f64>, on: LimitOn, e: f64| ExtraKind::Limit {
        on,
        min,
        max,
        action: LimitAction::Stop { restitution: e },
    };
    let k = |n: &str, kind: ExtraKind| xcon(n, kind, ("a", "r"), None);
    let spring = ConnectorKind::TorsionalSpring {
        stiffness: 10.0,
        rest: 0.0,
    };
    let with_node = |cons: Vec<ConnectorSpec>, extras: Vec<ExtraConnectorSpec>| {
        DofSystem::with_connectors(
            vec![
                motion("a", None, vec![rot("r", 1.0)]),
                motion("node", None, vec![rot("spin", 0.0)]),
            ],
            cons,
            extras,
            true,
        )
    };
    let cases: Vec<(&str, &str, Result<DofSystem, String>)> = vec![
        (
            "a table with one point",
            "'t'",
            one(k("t", table(Argument::Speed, &[[0.0, 1.0]], Extrapolation::Hold))),
        ),
        (
            "a repeated argument",
            "'t'",
            one(k(
                "t",
                table(
                    Argument::Speed,
                    &[[0.0, 1.0], [1.0, 2.0], [1.0, 3.0]],
                    Extrapolation::Hold,
                ),
            )),
        ),
        (
            "a decreasing argument",
            "'t'",
            one(k(
                "t",
                table(Argument::Position, &[[0.0, 1.0], [-1.0, 2.0]], Extrapolation::Hold),
            )),
        ),
        (
            "a NaN in a table",
            "'t'",
            one(k(
                "t",
                table(Argument::Time, &[[0.0, f64::NAN], [1.0, 2.0]], Extrapolation::Hold),
            )),
        ),
        (
            "an initial speed outside a refuse table",
            "'t'",
            one(k(
                "t",
                table(Argument::Speed, &[[1.0, 1.0], [2.0, 2.0]], Extrapolation::Refuse),
            )),
        ),
        (
            "a limit with min above max",
            "'l'",
            one(k("l", lim(Some(1.0), Some(0.5), LimitOn::Position, 0.0))),
        ),
        (
            "a limit with no bound",
            "'l'",
            one(k("l", lim(None, None, LimitOn::Position, 0.0))),
        ),
        (
            "a restitution of 1.5",
            "'l'",
            one(k("l", lim(None, Some(1.0), LimitOn::Position, 1.5))),
        ),
        (
            "a speed limit with a restitution",
            "'l'",
            one(k("l", lim(None, Some(1.0), LimitOn::Speed, 0.5))),
        ),
        (
            "an initial position beyond the stop",
            "'l'",
            one(k("l", lim(None, Some(-0.5), LimitOn::Position, 0.0))),
        ),
        (
            "a negative brake torque",
            "'b'",
            one(k(
                "b",
                ExtraKind::Brake {
                    torque: -1.0,
                    engage: Engage::AtTime(0.0),
                },
            )),
        ),
        (
            "a negative engagement speed",
            "'b'",
            one(k(
                "b",
                ExtraKind::Brake {
                    torque: 1.0,
                    engage: Engage::AtSpeed(-1.0),
                },
            )),
        ),
        (
            "a brake on a massless DOF",
            "'b'",
            with_node(
                vec![con("k", spring, ("node", "spin"), Some(("a", "r")))],
                vec![xcon(
                    "b",
                    ExtraKind::Brake {
                        torque: 1.0,
                        engage: Engage::AtTime(0.0),
                    },
                    ("node", "spin"),
                    None,
                )],
            ),
        ),
        (
            "a damper on a massless DOF",
            "'d'",
            with_node(
                vec![
                    con("k", spring, ("node", "spin"), Some(("a", "r"))),
                    con("d", ConnectorKind::Damper { damping: 1.0 }, ("node", "spin"), None),
                ],
                vec![],
            ),
        ),
        (
            "a massless DOF held by a constant load only",
            "'node', DOF 'spin'",
            with_node(
                vec![con(
                    "p",
                    ConnectorKind::ConstantLoad { value: 1.0 },
                    ("node", "spin"),
                    None,
                )],
                vec![],
            ),
        ),
        (
            "an extra name used by a linear connector",
            "'k'",
            DofSystem::with_connectors(
                vec![motion("a", None, vec![rot("r", 1.0)])],
                vec![con("k", spring, ("a", "r"), None)],
                vec![k("k", lim(None, Some(1.0), LimitOn::Position, 0.0))],
                false,
            ),
        ),
    ];
    let mut n = 0;
    for (what, name, r) in &cases {
        match r {
            Err(e) if e.contains(name) => {
                n += 1;
                println!("N2 {what}: refused: {e}");
            }
            Err(e) => println!("N2 {what}: refused without naming {name}: {e}"),
            Ok(_) => println!("N2 {what}: NOT refused"),
        }
    }
    let control = massless_system().is_ok();
    let ok = n == cases.len() && n == 16 && control;
    println!(
        "N2: {n} of {} refused with names; control builds: {control}: {}",
        cases.len(),
        if ok { "met" } else { "MISSED" }
    );
    assert!(ok, "N2 missed");
}
