//! F-1278 (ADR 1330): `dynamic_mesh.six_dof.angular_velocity` is the start rate of a body about an axis or on a hinge, and is
//! refused where the body cannot turn so.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_core::vec3::{self, Vec3};
use rcfd_fv::sixdof::BodyState;

const KEY: &str = "dynamic_mesh.six_dof.angular_velocity";
const KINDS: [&str; 4] = ["free", "about_axis", "hinge", "locked"];
const TIGHT: &str = "scheme = \"strong\"\ntolerance = 1e-9\nforce_scale = 1.0\nmoment_scale = 1.0\n";

/// The ring of ADR 1313, its inner cylinder moved rigidly by `drive`, the last lines of `[dynamic_mesh]` and its tables.
fn ring(drive: &str) -> String {
    format!(
        r#"[mesh]
generator = "cylinder_ogrid"
nx = 24
ny = 6
r_in = 1.0
r_out = 2.0
depth = 0.1
[physics]
nu = 1.0
rho = 1.0
[boundaries.cylinder]
velocity = "fixed"
[boundaries.farfield]
velocity = "fixed"
[solver]
algorithm = "pimple"
n_outer = 3
n_correctors = 2
convection = "central"
dt = 0.005
end_time = 100.0
momentum_rel_tol = 1e-12
pressure_rel_tol = 1e-12
[dynamic_mesh]
enabled = true
moving_patches = ["cylinder"]
rest_patches = ["farfield"]
deformation = "rigid"
{drive}"#
    )
}

/// A body in the ring that turns about z through its centre: the hinge has its pivot there and its centre of mass 0.5 beside it.
fn body(kind: &str, heavy: f64, lines: &str) -> String {
    let at = match kind {
        "hinge" => "position = [0.5, 0.0, 0.0]\npivot = [0.0, 0.0, 0.0]\naxis = [0.0, 0.0, 1.0]\n",
        "about_axis" => "axis = [0.0, 0.0, 1.0]\n",
        _ => "",
    };
    ring(&format!(
        "motion = \"six_dof\"\n[dynamic_mesh.six_dof]\nmass = {heavy:?}\ninertia = [{heavy:?}, {heavy:?}, {heavy:?}]\ntranslation_locked = [true, true, true]\nrotation = \"{kind}\"\n{at}{lines}\n"
    ))
}

const UNIT: &str = "angular_velocity = [0.0, 0.0, 1.0]";

fn start(text: &str) -> Simulation {
    let case = Case::parse_toml(text).unwrap_or_else(|d| panic!("{d:#?}\n{text}"));
    Simulation::new(&case).unwrap_or_else(|d| panic!("{d:#?}\n{text}"))
}

fn step(s: &mut Simulation) {
    s.step();
    assert!(s.failure().is_none(), "{:?}", s.failure());
}

fn state(s: &Simulation) -> BodyState {
    s.dynamic_body().unwrap().state
}

/// Velocity and points, then the pressure.
fn flow(s: &Simulation) -> [Vec<f64>; 3] {
    let flat = |v: &[Vec3]| v.iter().flatten().copied().collect();
    [
        flat(&s.velocity().values),
        flat(s.pimple_solver().unwrap().geom.mesh.points()),
        s.pressure().values.clone(),
    ]
}

/// The largest difference over the largest value.
fn off(a: &[f64], b: &[f64]) -> f64 {
    let size = b.iter().fold(0.0f64, |m, v| m.max(v.abs()));
    a.iter().zip(b).fold(0.0f64, |m, (p, q)| m.max((p - q).abs())) / size
}

fn met(what: &str, value: f64, limit: f64) {
    println!("{what}: {value:.3e} (at most {limit:e})");
    assert!(value <= limit, "{what}: {value:e} above {limit:e}");
}

#[test]
fn c1_a_torsion_spring() {
    // omega = 2: the inertia about the axis is 1e9, and 1.25e9 on the hinge
    for (kind, k) in [("about_axis", 4e9), ("hinge", 5e9)] {
        let mut s = start(&body(kind, 1e9, &format!("{UNIT}\ntorsion_stiffness = {k:?}")));
        let (mut angle, mut centre) = (0.0f64, 0.0f64);
        for n in 1..=100 {
            step(&mut s);
            let (b, t) = (state(&s), 0.005 * f64::from(n));
            let theta = 0.5 * (2.0 * t).sin();
            angle = angle.max((b.theta / theta - 1.0).abs());
            if kind == "hinge" {
                let x = [0.5 * theta.cos(), 0.5 * theta.sin(), 0.0];
                let v = vec3::scale([-x[1], x[0], 0.0], (2.0 * t).cos());
                centre = centre.max(vec3::norm(vec3::sub(b.x, x)) / 0.5);
                centre = centre.max(vec3::norm(vec3::sub(b.v, v)) / 0.5);
            }
        }
        met(&format!("C1 {kind}: angle"), angle, 1e-6);
        met(&format!("C1 {kind}: centre of mass"), centre, 1e-6);
    }
}

#[test]
fn c2_newmark_at_a_constant_rate() {
    for kind in ["about_axis", "hinge"] {
        let mut s = start(&body(kind, 1e9, &format!("{UNIT}\nintegrator = \"newmark\"")));
        let mut worst = 0.0f64;
        for n in 1..=100 {
            step(&mut s);
            worst = worst.max((state(&s).theta / (0.005 * f64::from(n)) - 1.0).abs());
        }
        met(&format!("C2 {kind}: angle"), worst, 1e-6);
    }
}

/// The rate about z and the angle, of a free body from its quaternion.
fn turn(b: &BodyState) -> [f64; 2] {
    [b.w[2], 2.0 * b.q[3].atan2(b.q[0])]
}

#[test]
fn c3_about_axis_against_free() {
    let [mut a, mut b] = ["about_axis", "free"].map(|kind| start(&body(kind, 1.0, UNIT)));
    let mut worst = 0.0f64;
    for _ in 0..20 {
        step(&mut a);
        step(&mut b);
        for (p, q) in turn(&state(&a)).iter().zip(turn(&state(&b))) {
            worst = worst.max((p / q - 1.0).abs());
        }
    }
    println!("C3: the rate fell to {:.4}", state(&a).w[2]);
    met("C3: rate and angle", worst, 1e-8);
}

#[test]
fn c4_length_of_the_axis_and_the_orientation() {
    let run = |text: &str| {
        let mut s = start(text);
        (0..20).for_each(|_| step(&mut s));
        (flow(&s), state(&s).theta, state(&s).w)
    };
    let one = body("about_axis", 1.0, UNIT);
    let (a, b) = (
        run(&one),
        run(&one.replace("axis = [0.0, 0.0, 1.0]", "axis = [0.0, 0.0, 2.0]")),
    );
    met("C4 length: angle", (b.1 / a.1 - 1.0).abs(), 1e-12);
    met("C4 length: velocity", off(&b.0[0], &a.0[0]), 1e-12);
    // turned by 90 degrees about y the body's x is the world's -z
    let turned = "angular_velocity = [1.0, 0.0, 0.0]\norientation_axis = [0.0, 1.0, 0.0]\norientation_angle = 1.5707963267948966";
    let about = body("about_axis", 1.0, turned).replace("axis = [0.0, 0.0, 1.0]\n", "axis = [0.0, 0.0, -1.0]\n");
    let (a, b) = (run(&about), run(&body("free", 1.0, turned)));
    assert!(a.1 > 0.05, "{}", a.1);
    met("C4 orientation: rate", off(&a.2, &b.2), 1e-8);
    for (what, (a, b)) in ["velocity", "points", "pressure"].iter().zip(a.0.iter().zip(&b.0)) {
        met(&format!("C4 orientation: {what}"), off(a, b), 1e-8);
    }
}

/// The text of the one refusal of the case, which is at `key`.
fn refused(text: &str, key: &str) -> String {
    let found = Case::parse_toml(text).expect_err(text);
    assert!(found.len() == 1 && found[0].path == key, "{found:#?}");
    println!("{}", found[0].message);
    found[0].message.clone()
}

#[test]
fn r1_what_the_body_cannot_do() {
    let tilted = "\norientation_axis = [0.0, 1.0, 0.0]\norientation_angle = 1.0";
    for kind in ["about_axis", "hinge"] {
        for (w, more) in [
            ("[0.0, 0.5, 1.0]", ""),
            ("[1.0, 0.0, 0.0]", ""),
            ("[0.0, 0.0, 1.0]", tilted),
        ] {
            let of = |w: &str| body(kind, 1.0, &format!("angular_velocity = {w}{more}"));
            let e = refused(&of(w), KEY);
            assert!(e.contains(&format!("\"{kind}\"")), "{e}");
            start(&of(e.split("write ").nth(1).unwrap()));
        }
    }
    let e = refused(&body("locked", 1.0, UNIT), KEY);
    assert!(KINDS.iter().all(|k| e.contains(&format!("\"{k}\""))), "{e}");
}

#[test]
fn v_the_velocity_that_agrees_with_the_rate() {
    let run = |more: &str| {
        let mut s = start(&body(
            "hinge",
            1.0,
            &format!("angular_velocity = [0.0, 0.0, 2.0]\n{more}"),
        ));
        assert_eq!(state(&s).v, [0.0, 1.0, 0.0]);
        (0..10).for_each(|_| step(&mut s));
        flow(&s).concat().iter().map(|x| x.to_bits()).collect::<Vec<_>>()
    };
    assert!(run("") == run("velocity = [0.0, 1.0, 0.0]"));
    let other = "angular_velocity = [0.0, 0.0, 2.0]\nvelocity = [0.0, -1.0, 0.0]";
    let e = refused(&body("hinge", 1.0, other), "dynamic_mesh.six_dof.velocity");
    assert!(e.contains("write [0.0, 1.0, 0.0]"), "{e}");
}

#[test]
fn s1_the_same_start_by_a_named_motion() {
    for (kind, inertia) in [("about_axis", 1.0), ("hinge", 1.25)] {
        for coupling in ["", TIGHT] {
            let table = |name: &str| {
                if coupling.is_empty() {
                    String::new()
                } else {
                    format!("[{name}]\n{coupling}")
                }
            };
            let six = body(kind, 1.0, UNIT) + &table("dynamic_mesh.six_dof.coupling");
            let motion = ring(&format!(
                "region_motion = \"flap\"\n{}[motions.flap]\nkind = \"solved\"\naxis = [0.0, 0.0, 1.0]\ninertia = {inertia:?}\n[motions.flap.initial]\nangular_velocity = 1.0\n",
                table("dynamic_mesh.region_coupling")
            ));
            // the strong coupling takes no walls at rest (amendment to addendum 2)
            let mesh = |text: String| {
                if coupling.is_empty() {
                    return text;
                }
                let rigid = "rest_patches = [\"farfield\"]\ndeformation = \"rigid\"";
                assert!(text.contains(rigid));
                text.replace(rigid, "fixed_patches = [\"farfield\"]\ndeformation = \"smoothing\"")
            };
            let (mut a, mut b) = (start(&mesh(six)), start(&mesh(motion)));
            let mut worst = 0.0f64;
            for _ in 0..20 {
                step(&mut a);
                step(&mut b);
                for (x, y) in flow(&a).iter().zip(&flow(&b)) {
                    worst = worst.max(off(x, y));
                }
                worst = worst.max((state(&a).theta_dot / b.dynamic_motion().unwrap().rate - 1.0).abs());
            }
            assert!((state(&a).theta_dot - 1.0).abs() > 0.01, "the flow does not act");
            met(
                &format!("S1 {kind}, {}", if coupling.is_empty() { "loose" } else { "strong" }),
                worst,
                1e-8,
            );
        }
    }
}

#[test]
fn rs_no_restart_with_a_moving_mesh() {
    let e = refused(
        &(body("hinge", 1.0, UNIT) + "[restart]\nfrom = \"x.rcfdchk\"\n"),
        "dynamic_mesh.enabled",
    );
    assert!(e.contains("restart"), "{e}");
}

#[test]
fn z_no_rate_keeps_the_bits() {
    for kind in KINDS {
        let run = |line: &str| {
            let mut s = start(
                &body(kind, 1.0, line)
                    .replace("[true, true, true]", "[true, false, true]")
                    .replace(
                        "[dynamic_mesh.six_dof]\n",
                        "[dynamic_mesh.six_dof]\nstiffness = [1.0, 1.0, 1.0]\nrest_position = [0.0, 1.0, 0.0]\n",
                    ),
            );
            (0..10).for_each(|_| step(&mut s));
            let b = state(&s);
            assert!(b.v[1] != 0.0, "{kind} does not move");
            let own = [&b.x[..], &b.v, &b.q, &b.w, &[b.theta, b.theta_dot]].concat();
            let all = [flow(&s).concat(), own].concat();
            all.iter().map(|x| x.to_bits()).collect::<Vec<_>>()
        };
        let without = run("");
        for line in ["angular_velocity = []", "angular_velocity = [0.0, 0.0, 0.0]"] {
            assert!(run(line) == without, "Z {kind}, {line}");
        }
    }
}
