//! ADR 0948, F-1062: solved rigid DOFs of a motion with named linear connectors (`rcfd_fv::region_dof`). Checks C1 to C6,
//! X1, U1 and N1 of the registration, with the models, measurements and limits fixed there before the code ran. Each
//! test prints its numbers and `met` or `MISSED` per row before its assertions.

use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::region_dof::{ConnectorKind, ConnectorSpec, DofRef, DofSpec, DofSystem, MotionSpec};
use rcfd_fv::sixdof::{Body, BodySpec, BodyState, Integrator, Rotation};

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

fn row(id: &str, what: &str, measured: f64, limit: f64) -> bool {
    let ok = measured <= limit;
    println!(
        "{id} {what}: measured {measured:.3e}, limit {limit:.1e}: {}",
        if ok { "met" } else { "MISSED" }
    );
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

/// Logarithmic decrement from the interior maxima refined by a parabola (ADR 0948, "Checks").
fn decrement(x: &[f64]) -> (f64, usize) {
    let mut p = Vec::new();
    for n in 1..x.len() - 1 {
        let (a, b, c) = (x[n - 1], x[n], x[n + 1]);
        if b > a && b >= c && b > 0.0 {
            p.push(b - (a - c) * (a - c) / (8.0 * (a - 2.0 * b + c)));
        }
    }
    ((p[0] / p[p.len() - 1]).ln() / (p.len() - 1) as f64, p.len())
}

fn rel(m: f64, e: f64) -> f64 {
    (m - e).abs() / e.abs()
}

#[test]
fn c1_free_rotation_keeps_its_speed() {
    let (dt, steps, omega0) = (1e-3, 100_000usize, 7.3);
    let mut ok = true;
    for (integ, name) in BOTH {
        let m = motion(
            "spinner",
            None,
            vec![DofSpec::rotation("spin", Z, vec3::ZERO, 0.5).starting(0.0, omega0)],
        );
        let mut s = DofSystem::new(vec![m], vec![]).unwrap();
        let mut worst: f64 = 0.0;
        for _ in 0..steps {
            s.advance(dt, integ, &[0.0]).unwrap();
            worst = worst.max(rel(s.rate(0), omega0));
        }
        ok &= row(
            "C1",
            &format!("{name} speed, largest relative change over {steps} steps"),
            worst,
            1e-15,
        );
        let angle = rel(s.position(0), omega0 * steps as f64 * dt);
        ok &= row(
            "C1",
            &format!("{name} angle against Omega0 t at the last step"),
            angle,
            1e-9,
        );
    }
    assert!(ok, "C1 missed");
}

#[test]
fn c2_constant_torque_gives_q_t_over_i() {
    let (dt, steps, inertia, q) = (1e-3, 1000usize, 2.0, 0.6);
    let mut ok = true;
    for (integ, name) in BOTH {
        for by_connector in [true, false] {
            let m = motion(
                "rotor",
                Some("rotor_zone"),
                vec![DofSpec::rotation("spin", Z, vec3::ZERO, inertia)],
            );
            let (cons, loads) = if by_connector {
                (
                    vec![con(
                        "drive",
                        ConnectorKind::ConstantLoad { value: q },
                        ("rotor", "spin"),
                        None,
                    )],
                    [0.0],
                )
            } else {
                (vec![], [q])
            };
            let mut s = DofSystem::new(vec![m], cons).unwrap();
            let mut worst: f64 = 0.0;
            for n in 1..=steps {
                s.advance(dt, integ, &loads).unwrap();
                worst = worst.max(rel(s.rate(0), q * (n as f64 * dt) / inertia));
            }
            let how = if by_connector {
                "(a) connector"
            } else {
                "(b) external load"
            };
            ok &= row(
                "C2",
                &format!("{name} {how}, largest relative error of Omega"),
                worst,
                1e-12,
            );
        }
    }
    assert!(ok, "C2 missed");
}

fn flap(axis: Vec3, origin: Vec3) -> DofSystem {
    let m = motion(
        "flap",
        None,
        vec![DofSpec::rotation("hinge", axis, origin, 2.0).starting(0.1, 0.0)],
    );
    let cons = vec![
        con(
            "spring",
            ConnectorKind::TorsionalSpring {
                stiffness: 50.0,
                rest: 0.0,
            },
            ("flap", "hinge"),
            None,
        ),
        con(
            "damper",
            ConnectorKind::Damper { damping: 1.0 },
            ("flap", "hinge"),
            None,
        ),
    ];
    DofSystem::new(vec![m], cons).unwrap()
}

#[test]
fn c3_torsional_spring_and_damper_frequency_and_decrement() {
    let (inertia, k, c, dt, steps) = (2.0f64, 50.0f64, 1.0f64, 0.005, 2600usize);
    let g = c / (2.0 * inertia);
    let wd = (k / inertia - g * g).sqrt();
    let td = 2.0 * std::f64::consts::PI / wd;
    let delta = g * td;
    println!("C3 closed form: w_d {wd:.15}, T_d {td:.15}, delta {delta:.15}");
    let mut ok = true;
    for (integ, name) in BOTH {
        let mut s = flap([1.0, 2.0, 2.0], [0.5, 0.0, 0.0]);
        let mut x = vec![s.position(0)];
        for _ in 0..steps {
            s.advance(dt, integ, &[0.0]).unwrap();
            x.push(s.position(0));
        }
        let (t, nt) = period(&x, dt);
        let (d, nd) = decrement(&x);
        println!("C3 {name}: T {t:.15} from {nt} sign changes, delta {d:.15} from {nd} maxima");
        let (lt, ld) = match integ {
            Integrator::Rk4 => (1e-6, 1e-6),
            Integrator::Newmark => (2e-4, 3e-4),
        };
        ok &= row("C3", &format!("{name} damped period, relative"), rel(t, td), lt);
        ok &= row(
            "C3",
            &format!("{name} logarithmic decrement, relative"),
            rel(d, delta),
            ld,
        );
    }
    assert!(ok, "C3 missed");
}

#[test]
fn c4_shaft_spring_between_two_inertias() {
    let (i1, i2, k) = (1.0f64, 3.0f64, 12.0f64);
    let w = (k * (i1 + i2) / (i1 * i2)).sqrt();
    let t_exact = 2.0 * std::f64::consts::PI / w;
    let dt = t_exact / 250.0;
    let mut ok = true;
    for (integ, name) in BOTH {
        let ms = vec![
            motion(
                "rotor",
                Some("rotor_zone"),
                vec![DofSpec::rotation("spin", Z, vec3::ZERO, i1).starting(0.0, 0.5)],
            ),
            motion("flywheel", None, vec![DofSpec::rotation("spin", Z, vec3::ZERO, i2)]),
        ];
        let cons = vec![con(
            "shaft",
            ConnectorKind::TorsionalSpring {
                stiffness: k,
                rest: 0.0,
            },
            ("rotor", "spin"),
            Some(("flywheel", "spin")),
        )];
        let mut s = DofSystem::new(ms, cons).unwrap();
        let (a, b) = (
            s.dof_index("rotor", "spin").unwrap(),
            s.dof_index("flywheel", "spin").unwrap(),
        );
        let mut d = vec![s.position(a) - s.position(b)];
        for _ in 0..2505 {
            s.advance(dt, integ, &[0.0, 0.0]).unwrap();
            d.push(s.position(a) - s.position(b));
        }
        let (t, nt) = period(&d, dt);
        println!("C4 {name}: T {t:.15} from {nt} sign changes, closed form {t_exact:.15}");
        let lim = match integ {
            Integrator::Rk4 => 1e-8,
            Integrator::Newmark => 1e-4,
        };
        ok &= row(
            "C4",
            &format!("{name} period of theta1 - theta2, relative"),
            rel(t, t_exact),
            lim,
        );
    }
    assert!(ok, "C4 missed");
}

fn nine_connectors() -> DofSystem {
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
    let cons = vec![
        con(
            "shaft",
            ConnectorKind::TorsionalSpring {
                stiffness: 12.0,
                rest: 0.0,
            },
            r,
            Some(f),
        ),
        con(
            "rotor_spring",
            ConnectorKind::TorsionalSpring {
                stiffness: 5.0,
                rest: 0.1,
            },
            r,
            None,
        ),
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
    DofSystem::new(ms, cons).unwrap()
}

const SPRINGS: [&str; 3] = ["shaft", "rotor_spring", "slider_spring"];

#[test]
fn c5_connector_work_balances_kinetic_and_spring_energy() {
    let dt = std::f64::consts::PI / 2.0 / 250.0;
    let mut ok = true;
    for (integ, name) in BOTH {
        let mut s = nine_connectors();
        let nc = 9;
        let spring: Vec<bool> = (0..nc)
            .map(|c| SPRINGS.iter().any(|n| s.connector_index(n) == Some(c)))
            .collect();
        let ke0 = s.kinetic_energy();
        let pe0: Vec<f64> = (0..nc).map(|c| s.spring_energy(c)).collect();
        let (mut r1, mut r2, mut r3, mut scale) = (0.0f64, 0.0f64, 0.0f64, 0.0f64);
        for _ in 0..2500 {
            s.advance(dt, integ, &[0.0, 0.0, 0.0]).unwrap();
            let ke = s.kinetic_energy();
            let pe: Vec<f64> = (0..nc).map(|c| s.spring_energy(c)).collect();
            let dpe: f64 = (0..nc).map(|c| pe[c] - pe0[c]).sum();
            let w_other: f64 = (0..nc).filter(|&c| !spring[c]).map(|c| s.connector_work(c)).sum();
            let w_all: f64 = (0..nc).map(|c| s.connector_work(c)).sum();
            scale = scale.max(ke + pe.iter().sum::<f64>());
            r1 = r1.max((ke - ke0 + dpe - w_other).abs());
            r2 = r2.max((ke - ke0 - w_all).abs());
            for c in (0..nc).filter(|&c| spring[c]) {
                r3 = r3.max((s.connector_work(c) + pe[c] - pe0[c]).abs());
            }
        }
        println!(
            "C5 {name}: largest energy {scale:.6e}; residuals over it: KE+PE-W(other) {:.3e}, KE-W(all) {:.3e}, \
             springs {:.3e}; final time {:.6}",
            r1 / scale,
            r2 / scale,
            r3 / scale,
            s.time()
        );
        let lim = match integ {
            Integrator::Rk4 => 1e-8,
            Integrator::Newmark => 1e-12,
        };
        ok &= row(
            "C5",
            &format!("{name} energy residual over ten periods"),
            r1.max(r2).max(r3) / scale,
            lim,
        );
    }
    assert!(ok, "C5 missed");
}

#[test]
fn c6_zero_inertia_without_connector_is_refused() {
    let flywheel = |i: f64| motion("flywheel", None, vec![DofSpec::rotation("spin", Z, vec3::ZERO, i)]);
    let rotor = motion(
        "rotor",
        Some("rotor_zone"),
        vec![DofSpec::rotation("spin", Z, vec3::ZERO, 1.0)],
    );
    let ground_spring = con(
        "rotor_spring",
        ConnectorKind::TorsionalSpring {
            stiffness: 1.0,
            rest: 0.0,
        },
        ("rotor", "spin"),
        None,
    );
    let a = DofSystem::new(vec![rotor.clone(), flywheel(0.0)], vec![ground_spring.clone()]);
    let b = DofSystem::new(vec![flywheel(0.0)], vec![]);
    let control = DofSystem::new(vec![rotor, flywheel(1e-6)], vec![ground_spring]);
    let mut refused = 0;
    for (what, r) in [("(a)", a), ("(b)", b)] {
        match r {
            Err(e) => {
                println!("C6 {what}: refused: {e}");
                if e.contains("flywheel") && e.contains("spin") {
                    refused += 1;
                }
            }
            Ok(_) => println!("C6 {what}: built (not refused)"),
        }
    }
    let built = control.is_ok();
    let ok = refused == 2 && built;
    println!(
        "C6: {refused} of 2 refused naming the motion and the DOF; control built: {built}: {}",
        if ok { "met" } else { "MISSED" }
    );
    assert!(ok, "C6 missed");
}

#[test]
fn x1_same_oscillator_as_body_of_f229() {
    let (dt, steps) = (0.005, 2600usize);
    let mut ok = true;
    for (integ, name) in BOTH {
        let mut s = flap(Z, vec3::ZERO);
        let mut spec = BodySpec::new(1.0, [1.0, 1.0, 2.0]);
        spec.rotation = Rotation::AboutAxis { axis: Z };
        spec.torsion_stiffness = 50.0;
        spec.torsion_damping = 1.0;
        let mut st = BodyState::at(vec3::ZERO);
        st.theta = 0.1;
        let mut body = Body::new(spec, st).unwrap();
        let (mut dq, mut dv, mut mq, mut mv) = (0.0f64, 0.0f64, 0.0f64, 0.0f64);
        for _ in 0..steps {
            s.advance(dt, integ, &[0.0]).unwrap();
            body.advance(dt, integ, (vec3::ZERO, vec3::ZERO)).unwrap();
            dq = dq.max((s.position(0) - body.state.theta).abs());
            dv = dv.max((s.rate(0) - body.state.theta_dot).abs());
            mq = mq.max(body.state.theta.abs());
            mv = mv.max(body.state.theta_dot.abs());
        }
        ok &= row("X1", &format!("{name} angle against Body, relative"), dq / mq, 1e-10);
        ok &= row("X1", &format!("{name} rate against Body, relative"), dv / mv, 1e-10);
    }
    assert!(ok, "X1 missed");
}

#[test]
fn u1_map_point_and_generalized_loads() {
    let mut worst: f64 = 0.0;
    let mut far = |a: Vec3, b: Vec3| worst = worst.max(vec3::norm(vec3::sub(a, b)));
    // (1, 0, 0) about z through the origin at pi/2
    // a free rotation at pi/2 rad/s for one RK4 step of 1 s turns (1, 0, 0) to (0, 1, 0)
    let half_pi = std::f64::consts::FRAC_PI_2;
    let m = motion(
        "m",
        None,
        vec![DofSpec::rotation("r", Z, vec3::ZERO, 1.0).starting(0.0, half_pi)],
    );
    let mut s = DofSystem::new(vec![m], vec![]).unwrap();
    s.advance(1.0, Integrator::Rk4, &[0.0]).unwrap();
    far(s.map_point("m", [1.0, 0.0, 0.0]).unwrap(), [0.0, 1.0, 0.0]);
    // (2, 1, 0) about z through (1, 1, 0) at pi, plus 0.5 along (0, 0, 2)
    let pi = std::f64::consts::PI;
    let m = motion(
        "m",
        None,
        vec![
            DofSpec::rotation("r", Z, [1.0, 1.0, 0.0], 1.0).starting(0.0, pi),
            DofSpec::translation("t", [0.0, 0.0, 2.0], 1.0).starting(0.0, 0.5),
        ],
    );
    let mut s = DofSystem::new(vec![m], vec![]).unwrap();
    s.advance(1.0, Integrator::Rk4, &[0.0, 0.0]).unwrap();
    far(s.map_point("m", [2.0, 1.0, 0.0]).unwrap(), [0.0, 1.0, 0.5]);
    // generalised loads
    let m = motion(
        "m",
        None,
        vec![
            DofSpec::rotation("r", Z, vec3::ZERO, 1.0),
            DofSpec::translation("t", [0.0, 3.0, 4.0], 1.0),
        ],
    );
    let s = DofSystem::new(vec![m], vec![]).unwrap();
    let g = s
        .generalized_loads("m", [0.0, 1.0, 0.0], [0.0, 0.0, 0.25], [1.0, 0.0, 0.0])
        .unwrap();
    worst = worst.max((g[0] - 1.25).abs()).max((g[1] - 0.6).abs());
    let ok = row(
        "U1",
        "map_point and generalized_loads, largest absolute error",
        worst,
        1e-14,
    );
    assert!(ok, "U1 missed");
}

#[test]
fn n1_set_up_errors_are_refused_with_names() {
    let rot = |n: &str| DofSpec::rotation(n, Z, vec3::ZERO, 1.0);
    let tr = |n: &str| DofSpec::translation(n, [1.0, 0.0, 0.0], 1.0);
    let spring = ConnectorKind::TorsionalSpring {
        stiffness: 1.0,
        rest: 0.0,
    };
    let cases: Vec<(&str, &str, Result<DofSystem, String>)> = vec![
        (
            "repeated motion name",
            "'a'",
            DofSystem::new(
                vec![motion("a", None, vec![rot("r")]), motion("a", None, vec![rot("s")])],
                vec![],
            ),
        ),
        (
            "repeated DOF name",
            "'r'",
            DofSystem::new(vec![motion("a", None, vec![rot("r"), tr("r")])], vec![]),
        ),
        (
            "two rotations",
            "'s'",
            DofSystem::new(vec![motion("a", None, vec![rot("r"), rot("s")])], vec![]),
        ),
        (
            "zero axis",
            "'r'",
            DofSystem::new(
                vec![motion(
                    "a",
                    None,
                    vec![DofSpec::rotation("r", vec3::ZERO, vec3::ZERO, 1.0)],
                )],
                vec![],
            ),
        ),
        (
            "negative inertia",
            "'r'",
            DofSystem::new(
                vec![motion("a", None, vec![DofSpec::rotation("r", Z, vec3::ZERO, -1.0)])],
                vec![],
            ),
        ),
        (
            "massless DOF named by a connector",
            "'r'",
            DofSystem::new(
                vec![motion("a", None, vec![DofSpec::rotation("r", Z, vec3::ZERO, 0.0)])],
                vec![con("k", spring, ("a", "r"), None)],
            ),
        ),
        (
            "unknown motion",
            "'k'",
            DofSystem::new(
                vec![motion("a", None, vec![rot("r")])],
                vec![con("k", spring, ("b", "r"), None)],
            ),
        ),
        (
            "unknown DOF",
            "'x'",
            DofSystem::new(
                vec![motion("a", None, vec![rot("r")])],
                vec![con("k", spring, ("a", "x"), None)],
            ),
        ),
        (
            "both ends the same DOF",
            "'k'",
            DofSystem::new(
                vec![motion("a", None, vec![rot("r")])],
                vec![con("k", spring, ("a", "r"), Some(("a", "r")))],
            ),
        ),
        (
            "linear spring on a rotation",
            "'k'",
            DofSystem::new(
                vec![motion("a", None, vec![rot("r")])],
                vec![con(
                    "k",
                    ConnectorKind::LinearSpring {
                        stiffness: 1.0,
                        rest: 0.0,
                    },
                    ("a", "r"),
                    None,
                )],
            ),
        ),
        (
            "torsional spring on a translation",
            "'k'",
            DofSystem::new(
                vec![motion("a", None, vec![tr("t")])],
                vec![con("k", spring, ("a", "t"), None)],
            ),
        ),
        (
            "damper between a rotation and a translation",
            "'k'",
            DofSystem::new(
                vec![motion("a", None, vec![rot("r"), tr("t")])],
                vec![con(
                    "k",
                    ConnectorKind::Damper { damping: 1.0 },
                    ("a", "r"),
                    Some(("a", "t")),
                )],
            ),
        ),
        (
            "negative stiffness",
            "'k'",
            DofSystem::new(
                vec![motion("a", None, vec![rot("r")])],
                vec![con(
                    "k",
                    ConnectorKind::TorsionalSpring {
                        stiffness: -1.0,
                        rest: 0.0,
                    },
                    ("a", "r"),
                    None,
                )],
            ),
        ),
        (
            "loads of the wrong length",
            "2 DOFs",
            DofSystem::new(vec![motion("a", None, vec![rot("r"), tr("t")])], vec![])
                .and_then(|mut s| s.advance(0.1, Integrator::Rk4, &[0.0]).map(|_| s)),
        ),
    ];
    let mut n = 0;
    for (what, name, r) in &cases {
        match r {
            Err(e) if e.contains(name) => {
                n += 1;
                println!("N1 {what}: refused: {e}");
            }
            Err(e) => println!("N1 {what}: refused without naming {name}: {e}"),
            Ok(_) => println!("N1 {what}: NOT refused"),
        }
    }
    let ok = n == cases.len() && n == 14;
    println!(
        "N1: {n} of {} refused with names: {}",
        cases.len(),
        if ok { "met" } else { "MISSED" }
    );
    assert!(ok, "N1 missed");
}
