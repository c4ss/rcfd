//! ADR 0953, F-1064: controller connectors of `rcfd_fv::region_dof`, a PI law on a measured position or speed with output
//! limits and clamping anti-windup, and an expression of the measured quantities and `t`. Checks P1, E1, W1, W2, P2, N3
//! and K0 of the registration, with the models, measurements and limits fixed there before the code ran. Each test prints
//! its numbers and `met` or `MISSED` per row before its assertions.

use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::region_dof::{
    Argument, ConnectorKind, ConnectorSpec, ControlLaw, DofRef, DofSpec, DofSystem, Engage, EventKind,
    ExtraConnectorSpec, ExtraKind, Extrapolation, LimitAction, LimitOn, Measure, MotionSpec,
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

fn rel(m: f64, e: f64) -> f64 {
    (m - e).abs() / e.abs()
}

#[allow(clippy::too_many_arguments)]
fn pi(
    measured: (&str, &str),
    quantity: Measure,
    setpoint: f64,
    kp: f64,
    ki: f64,
    min: Option<f64>,
    max: Option<f64>,
) -> ExtraKind {
    ExtraKind::Controller(ControlLaw::Pi {
        measured: DofRef::new(measured.0, measured.1),
        quantity,
        setpoint,
        kp,
        ki,
        min,
        max,
    })
}

fn expression(source: &str) -> ExtraKind {
    ExtraKind::Controller(ControlLaw::Expression { source: source.into() })
}

/// P1's plant: `wheel.spin`, `I = 0.5`, at rest, the damper `bearing` (0.1) and the constant load `load`, with the
/// controller `governor`.
fn wheel(load: f64, governor: ExtraKind) -> Result<DofSystem, String> {
    DofSystem::with_connectors(
        vec![motion(
            "wheel",
            None,
            vec![DofSpec::rotation("spin", Z, vec3::ZERO, 0.5)],
        )],
        vec![
            con(
                "bearing",
                ConnectorKind::Damper { damping: 0.1 },
                ("wheel", "spin"),
                None,
            ),
            con(
                "load",
                ConnectorKind::ConstantLoad { value: load },
                ("wheel", "spin"),
                None,
            ),
        ],
        vec![xcon("governor", governor, ("wheel", "spin"), None)],
        false,
    )
}

const I: f64 = 0.5;
const C: f64 = 0.1;
const KP: f64 = 1.0;
const KI: f64 = 0.8;
const WS: f64 = 2.0;
const Q: f64 = -0.2;

/// The error `e` of the speed PI law without limits from `e(0) = e0`, `e'(0) = de0` (ADR 0953, "Closed forms").
fn e_linear(t: f64, e0: f64, de0: f64) -> f64 {
    let s = (C + KP) / (2.0 * I);
    let wd = (KI / I - s * s).sqrt();
    (-s * t).exp() * (e0 * (wd * t).cos() + (de0 + s * e0) / wd * (wd * t).sin())
}

fn w_p1(t: f64) -> f64 {
    WS - e_linear(t, WS, -(Q + KP * WS) / I)
}

const UMAX: f64 = 0.6;

fn t_sw() -> f64 {
    let w_inf = (Q + UMAX) / C;
    let w_sw = WS - UMAX / KP;
    (I / C) * (w_inf / (w_inf - w_sw)).ln()
}

fn w_w1(t: f64) -> f64 {
    let w_inf = (Q + UMAX) / C;
    let ts = t_sw();
    if t <= ts {
        w_inf * (1.0 - (-C * t / I).exp())
    } else {
        let w_sw = WS - UMAX / KP;
        WS - e_linear(t - ts, UMAX / KP, (C * w_sw - Q - UMAX) / I)
    }
}

fn governor_pi(min: Option<f64>, max: Option<f64>, setpoint: f64) -> ExtraKind {
    pi(("wheel", "spin"), Measure::Speed, setpoint, KP, KI, min, max)
}

#[test]
fn p1_pi_speed_against_closed_form() {
    let mut ok = true;
    for (integ, name) in BOTH {
        let mut s = wheel(Q, governor_pi(None, None, WS)).unwrap();
        let mut worst: f64 = 0.0;
        for _ in 0..1500 {
            s.advance(0.01, integ, &[0.0]).unwrap();
            worst = worst.max((s.rate(0) - w_p1(s.time())).abs() / WS);
        }
        println!(
            "P1 {name}: w(15) {:.15}, closed form {:.15}, z {:.15}",
            s.rate(0),
            w_p1(s.time()),
            s.controller_integral(0).unwrap()
        );
        let lim = match integ {
            Integrator::Rk4 => 3e-10,
            Integrator::Newmark => 3e-5,
        };
        ok &= row("P1", &format!("{name} largest abs(w - closed form)/w_s"), worst, lim);
    }
    assert!(ok, "P1 missed");
}

#[test]
fn e1_expression_equals_pi_law() {
    let mut ok = true;
    for (integ, name) in BOTH {
        let mut p = wheel(Q, governor_pi(None, None, WS)).unwrap();
        let mut e = wheel(
            Q,
            expression("1.0 * (2.0 - wheel.spin.speed) + 0.8 * (2.0 * t - wheel.spin.position)"),
        )
        .unwrap();
        let (mut dw, mut dq, mut dl): (f64, f64, f64) = (0.0, 0.0, 0.0);
        let (mut sq, mut sl): (f64, f64) = (0.0, 0.0);
        for _ in 0..1500 {
            p.advance(0.01, integ, &[0.0]).unwrap();
            e.advance(0.01, integ, &[0.0]).unwrap();
            dw = dw.max((e.rate(0) - p.rate(0)).abs() / WS);
            dq = dq.max((e.position(0) - p.position(0)).abs());
            dl = dl.max((e.extra_load(0) - p.extra_load(0)).abs());
            sq = sq.max(p.position(0).abs());
            sl = sl.max(p.extra_load(0).abs());
        }
        ok &= row("E1", &format!("{name} largest abs(w_E - w_P)/w_s"), dw, 1e-12);
        ok &= row(
            "E1",
            &format!("{name} largest abs(q_E - q_P)/max abs(q_P)"),
            dq / sq,
            1e-12,
        );
        ok &= row(
            "E1",
            &format!("{name} largest abs(L_E - L_P)/max abs(L_P)"),
            dl / sl,
            1e-12,
        );
    }
    assert!(ok, "E1 missed");
}

/// Runs W1 (or its mirror W2): the speeds, the loads and the integral states after every step, and the system.
fn limited(mirror: bool, integ: Integrator) -> (Vec<f64>, Vec<f64>, Vec<f64>, Vec<f64>, DofSystem) {
    let g = if mirror {
        governor_pi(Some(-UMAX), None, -WS)
    } else {
        governor_pi(None, Some(UMAX), WS)
    };
    let mut s = wheel(if mirror { -Q } else { Q }, g).unwrap();
    let (mut t, mut w, mut l, mut z) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for _ in 0..1500 {
        s.advance(0.01, integ, &[0.0]).unwrap();
        t.push(s.time());
        w.push(s.rate(0));
        l.push(s.extra_load(0));
        // The integral while no release has been recorded yet; NaN after.
        let released = s.events().iter().any(|e| e.kind == EventKind::Unsaturated);
        z.push(if released {
            f64::NAN
        } else {
            s.controller_integral(0).unwrap()
        });
    }
    (t, w, l, z, s)
}

#[test]
fn w1_output_limit_does_not_wind_up() {
    let ts = t_sw();
    let mut ok = true;
    for (integ, name) in BOTH {
        let (t, w, l, z, s) = limited(false, integ);
        let ev = s.events().to_vec();
        println!("W1 {name}: events {ev:?}; t_sw {ts:.16}");
        let two = ev.len() == 2
            && ev[0].kind == EventKind::Saturated
            && ev[0].time == 0.0
            && ev[1].kind == EventKind::Unsaturated;
        ok &= flag(
            "W1",
            &format!("{name} (a) events Saturated at 0 then Unsaturated, no other"),
            two,
        );
        let lim = match integ {
            Integrator::Rk4 => 1e-10,
            Integrator::Newmark => 3e-6,
        };
        if two {
            ok &= row(
                "W1",
                &format!("{name} (a) release time, relative"),
                rel(ev[1].time, ts),
                lim,
            );
        }
        let held: Vec<f64> = z.iter().copied().filter(|x| !x.is_nan()).collect();
        let frozen = !held.is_empty() && held.iter().all(|x| x.to_bits() == 0f64.to_bits());
        ok &= flag(
            "W1",
            &format!(
                "{name} (b) integral 0 bit for bit over the {} steps before the release",
                held.len()
            ),
            frozen,
        );
        let top = l.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        println!("W1 {name} (c) largest load {top:.17}");
        ok &= flag(
            "W1",
            &format!("{name} (c) load at most 0.6 (1 + 1e-12) after every step"),
            top <= UMAX * (1.0 + 1e-12),
        );
        let worst = t
            .iter()
            .zip(&w)
            .map(|(t, w)| (w - w_w1(*t)).abs() / WS)
            .fold(0.0, f64::max);
        ok &= row(
            "W1",
            &format!("{name} (d) largest abs(w - piecewise closed form)/w_s"),
            worst,
            lim,
        );
    }
    assert!(ok, "W1 missed");
}

#[test]
fn w2_lower_limit_mirrors_upper() {
    let mut ok = true;
    for (integ, name) in BOTH {
        let (_, w1, l1, _, s1) = limited(false, integ);
        let (_, w2, l2, _, s2) = limited(true, integ);
        let ev = s2.events().to_vec();
        println!("W2 {name}: events {ev:?}");
        let two = ev.len() == 2 && ev[0].kind == EventKind::Saturated && ev[1].kind == EventKind::Unsaturated;
        ok &= flag(
            "W2",
            &format!("{name} events Saturated then Unsaturated, no other"),
            two,
        );
        if two && s1.events().len() == 2 {
            ok &= row(
                "W2",
                &format!("{name} release time against W1's, relative"),
                rel(ev[1].time, s1.events()[1].time),
                1e-12,
            );
        }
        let dw = w1.iter().zip(&w2).map(|(a, b)| (a + b).abs() / WS).fold(0.0, f64::max);
        let dl = l1
            .iter()
            .zip(&l2)
            .map(|(a, b)| (a + b).abs() / UMAX)
            .fold(0.0, f64::max);
        ok &= row("W2", &format!("{name} largest abs(w_W2 + w_W1)/w_s"), dw, 1e-12);
        ok &= row("W2", &format!("{name} largest abs(L_W2 + L_W1)/0.6"), dl, 1e-12);
    }
    assert!(ok, "W2 missed");
}

#[test]
fn p2_pi_position_against_closed_form() {
    let cf = |t: f64| 1.0 - (-2.25 * (-t).exp() + 7.5 * (-2.0 * t).exp() - 4.25 * (-3.0 * t).exp());
    let mut ok = true;
    for (integ, name) in BOTH {
        let mut s = DofSystem::with_connectors(
            vec![motion(
                "arm",
                None,
                vec![DofSpec::rotation("swing", Z, vec3::ZERO, 1.0)],
            )],
            vec![
                con(
                    "friction",
                    ConnectorKind::Damper { damping: 6.0 },
                    ("arm", "swing"),
                    None,
                ),
                con(
                    "weight",
                    ConnectorKind::ConstantLoad { value: -0.5 },
                    ("arm", "swing"),
                    None,
                ),
            ],
            vec![xcon(
                "positioner",
                pi(("arm", "swing"), Measure::Position, 1.0, 11.0, 6.0, None, None),
                ("arm", "swing"),
                None,
            )],
            false,
        )
        .unwrap();
        let mut worst: f64 = 0.0;
        for _ in 0..1000 {
            s.advance(0.01, integ, &[0.0]).unwrap();
            worst = worst.max((s.position(0) - cf(s.time())).abs());
        }
        let lim = match integ {
            Integrator::Rk4 => 3e-8,
            Integrator::Newmark => 1.2e-4,
        };
        ok &= row("P2", &format!("{name} largest abs(q - closed form)/q_s"), worst, lim);
    }
    assert!(ok, "P2 missed");
}

#[test]
fn n3_controller_set_up_errors_are_refused_with_names() {
    let cases: Vec<(&str, ExtraKind, &str)> = vec![
        ("unknown DOF", expression("2.0 - wheel.axle.speed"), "wheel.axle.speed"),
        ("unknown motion", expression("2.0 - hub.spin.speed"), "hub.spin.speed"),
        (
            "unknown quantity",
            expression("2.0 - wheel.spin.torque"),
            "wheel.spin.torque",
        ),
        ("syntax error", expression("1.0 +"), ""),
        ("dimensional result", expression("2 [m]"), ""),
        (
            "not finite at the initial state",
            expression("1.0 / wheel.spin.speed"),
            "",
        ),
        (
            "PI measured DOF unknown",
            pi(("wheel", "axle"), Measure::Speed, 2.0, 1.0, 0.8, None, None),
            "axle",
        ),
        (
            "PI min above max",
            pi(("wheel", "spin"), Measure::Speed, 2.0, 1.0, 0.8, Some(1.0), Some(0.0)),
            "",
        ),
        (
            "PI kp NaN",
            pi(("wheel", "spin"), Measure::Speed, 2.0, f64::NAN, 0.8, None, None),
            "",
        ),
        (
            "PI setpoint infinite",
            pi(("wheel", "spin"), Measure::Speed, f64::INFINITY, 1.0, 0.8, None, None),
            "",
        ),
    ];
    let mut n = 0;
    for (what, kind, also) in &cases {
        let r = wheel(Q, kind.clone());
        let good = match &r {
            Err(m) => m.contains("'governor'") && m.contains(also),
            Ok(_) => false,
        };
        println!(
            "N3 {what}: {:?}: {}",
            r.as_ref().err(),
            if good { "met" } else { "MISSED" }
        );
        n += usize::from(good);
    }
    let controls = wheel(Q, governor_pi(None, None, WS)).is_ok()
        && wheel(
            Q,
            expression("1.0 * (2.0 - wheel.spin.speed) + 0.8 * (2.0 * t - wheel.spin.position)"),
        )
        .is_ok();
    let ok = flag(
        "N3",
        &format!("{n} of {} refused naming the connector", cases.len()),
        n == cases.len(),
    ) & flag("N3", "the controls (P1's and E1's systems) build", controls);
    assert!(ok, "N3 missed");
}

#[test]
fn k0_models_without_a_controller_keep_their_bits() {
    let f = k0_fingerprint();
    let ok = flag(
        "K0",
        &format!("fingerprint {f:016x} equal to the base commit's 19f1f61871c9a17b"),
        f == 0x19f1_f618_71c9_a17b,
    );
    assert!(ok, "K0 missed");
}

/// FNV-1a, 64 bits, over bytes.
fn fnv(h: &mut u64, bytes: &[u8]) {
    for b in bytes {
        *h ^= u64::from(*b);
        *h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
}

fn fnv_f64(h: &mut u64, x: f64) {
    fnv(h, &x.to_bits().to_le_bytes());
}

/// Runs `s` for `n` steps of `dt` and folds the time, every position and rate and the work of every named connector after
/// each step, and the events at the end, into `h`.
fn fold(h: &mut u64, mut s: DofSystem, integ: Integrator, dt: f64, n: usize, linear: &[&str], extra: &[&str]) {
    let nd = s.n_dofs();
    let ext = vec![0.0; nd];
    for _ in 0..n {
        s.advance(dt, integ, &ext).unwrap();
        fnv_f64(h, s.time());
        for i in 0..nd {
            fnv_f64(h, s.position(i));
            fnv_f64(h, s.rate(i));
        }
        for c in linear {
            fnv_f64(h, s.connector_work(s.connector_index(c).unwrap()));
        }
        for c in extra {
            fnv_f64(h, s.extra_work(s.extra_index(c).unwrap()));
        }
    }
    for e in s.events() {
        fnv(h, e.connector.as_bytes());
        fnv(h, format!("{:?}", e.kind).as_bytes());
        fnv_f64(h, e.time);
        fnv_f64(h, e.rate_before);
        fnv_f64(h, e.rate_after);
    }
}

/// The K0 models (ADR 0953): F-1062's nine connectors by `new`; a table spin-up, a stop under load, a brake engaged at
/// speed and a massless DOF by `with_connectors`; each with each integrator. Returns the fingerprint.
fn k0_fingerprint() -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    let tors = |k: f64, rest: f64| ConnectorKind::TorsionalSpring { stiffness: k, rest };
    for (integ, _) in BOTH {
        // F-1062: three motions, nine connectors.
        let r = ("rotor", "spin");
        let f = ("flywheel", "spin");
        let sl = ("slider", "stroke");
        let nine = DofSystem::new(
            vec![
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
            ],
            vec![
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
            ],
        )
        .unwrap();
        fold(
            &mut h,
            nine,
            integ,
            0.01,
            500,
            &[
                "shaft",
                "rotor_spring",
                "flywheel_damper",
                "shaft_damper",
                "motor",
                "slider_damper",
            ],
            &[],
        );
        // F-1063: a table torque against speed.
        let cup = DofSystem::with_connectors(
            vec![motion("cup", None, vec![DofSpec::rotation("spin", Z, vec3::ZERO, 0.5)])],
            vec![],
            vec![xcon(
                "generator",
                ExtraKind::Table {
                    against: Argument::Speed,
                    points: vec![[-0.5, 0.45], [1.0, 0.3], [2.0, 0.2], [3.0, 0.1], [5.0, -0.1]],
                    extrapolation: Extrapolation::Refuse,
                },
                ("cup", "spin"),
                None,
            )],
            false,
        )
        .unwrap();
        fold(&mut h, cup, integ, 0.01, 500, &[], &["generator"]);
        // F-1063: a stop under a constant load.
        let flap = DofSystem::with_connectors(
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
        fold(&mut h, flap, integ, 0.01, 400, &["push"], &["stop"]);
        // F-1063: a brake engaged at speed that slips to rest and sticks.
        let drum = DofSystem::with_connectors(
            vec![motion(
                "drum",
                None,
                vec![DofSpec::rotation("spin", Z, vec3::ZERO, 2.0)],
            )],
            vec![con(
                "load",
                ConnectorKind::ConstantLoad { value: 0.6 },
                ("drum", "spin"),
                None,
            )],
            vec![xcon(
                "brake",
                ExtraKind::Brake {
                    torque: 1.0,
                    engage: Engage::AtSpeed(0.9),
                },
                ("drum", "spin"),
                None,
            )],
            false,
        )
        .unwrap();
        fold(&mut h, drum, integ, 0.007, 1500, &["load"], &["brake"]);
        // F-1063: a massless DOF between two springs.
        let massless = DofSystem::with_connectors(
            vec![
                motion(
                    "rotor",
                    None,
                    vec![DofSpec::rotation("spin", Z, vec3::ZERO, 2.0).starting(0.1, 0.0)],
                ),
                motion("node", None, vec![DofSpec::rotation("spin", Z, vec3::ZERO, 0.0)]),
            ],
            vec![
                con("shaft", tors(30.0, 0.0), ("rotor", "spin"), Some(("node", "spin"))),
                con("mount", tors(20.0, 0.0), ("node", "spin"), None),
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
        .unwrap();
        fold(&mut h, massless, integ, 0.01, 500, &["shaft", "mount"], &[]);
    }
    h
}
