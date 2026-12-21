//! F-1071 (ADR 1259): a `rotating_frame` source whose speed comes from a motion (`sources.<n>.motion`), with the term
//! `-dOmega/dt x r`, and its walls at rest in the laboratory (`laboratory_walls`). Checks RA1, RA2, RP, RC, RN and S (fluid
//! at rest in a closed cylinder whose frame spins up), C1 to C4 (a constant prescribed speed gives the bits of
//! `angular_velocity`), D1, D2 and D2c (the free rotor of ADR 0941 D10 in the frame, against the closed form and against the
//! sliding run), M1 to M4 (the refusals), K1 and K2 (the keys are optional). The limits are those registered in ADR 1259
//! before this code ran; each test prints its measured numbers and then asserts. Every case text is assembled from a
//! template, so `rules_w19c` E2 does not evaluate it.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use serde_json::Value;
use std::f64::consts::PI;

fn parse(text: &str) -> Case {
    Case::parse_toml(text).unwrap_or_else(|d| panic!("{d:?}\n{text}"))
}

fn sim_of(text: &str) -> Simulation {
    Simulation::new(&parse(text)).unwrap_or_else(|e| panic!("{e:?}\n{text}"))
}

fn step(sim: &mut Simulation, what: &str, n: usize) {
    sim.step();
    assert!(sim.failure().is_none(), "{what} step {n}: {:?}", sim.failure());
}

fn monitor(sim: &Simulation, name: &str) -> Vec<f64> {
    sim.monitors
        .get(name)
        .unwrap_or_else(|| panic!("no monitor {name}"))
        .y
        .clone()
}

// ---- RA, RP, RC, RN, S: fluid at rest in the laboratory ----

const REST: &str = r#"[mesh]
@MESH@

[physics]
nu = @NU@
rho = 1.0

[initial]
@INITIAL@
@WALLS@
[sources.frame]
type = "rotating_frame"
@FRAME@

[motions.spin]
kind = "prescribed"
axis = [0.0, 0.0, 1.0]
@SPEED@

[solver]
algorithm = "pimple"
convection = "@CONVECTION@"
time_scheme = "@SCHEME@"
n_outer = 3
n_correctors = 2
non_orthogonal_correctors = @NONORTH@
momentum_rel_tol = 1e-12
pressure_rel_tol = 1e-12
dt = 0.02
end_time = 100.0
"#;

const CLOSED_ANNULUS: &str = "generator = \"annulus_3d\"\nnx = 48\nny = 16\nnz = 4\nr_in = 0.5\nr_out = 1.0\nlz = 0.5";
const CLOSED_PIPE: &str = "generator = \"pipe_sweep\"\nnx = 16\nny = 16\nnz = 4\nr_out = 1.0\nlz = 0.5";
/// The angle of `Omega(t) = (1 - cos(pi t)) / 2`.
const RAMP: &str = "angle_expression = \"0.5 * (t / 1 [s] - sin(pi * t / 1 [s]) / pi)\"";
const AT_REST: &str = "velocity = [0.0, 0.0, 0.0]";

fn ramp(t: f64) -> f64 {
    0.5 * (1.0 - (PI * t).cos())
}

fn rest_text(pipe: bool, scheme: &str, speed: &str, initial: &str, laboratory: bool) -> String {
    let walls: &[&str] = if pipe {
        &["wall", "zmin", "zmax"]
    } else {
        &["inner", "outer", "zmin", "zmax"]
    };
    let entries: String = walls
        .iter()
        .map(|w| format!("\n[boundaries.{w}]\nvelocity = \"fixed\"\n"))
        .collect();
    let frame = if laboratory {
        format!("motion = \"spin\"\nlaboratory_walls = {walls:?}")
    } else {
        "motion = \"spin\"".to_string()
    };
    REST.replace("@MESH@", if pipe { CLOSED_PIPE } else { CLOSED_ANNULUS })
        .replace("@NU@", if pipe { "0.1" } else { "0.01" })
        .replace("@CONVECTION@", if pipe { "linear_upwind" } else { "central" })
        .replace("@NONORTH@", if pipe { "2" } else { "0" })
        .replace("@SCHEME@", scheme)
        .replace("@INITIAL@", initial)
        .replace("@WALLS@", &entries)
        .replace("@FRAME@", &frame)
        .replace("@SPEED@", speed)
}

/// 50 steps: the largest `abs(w + Omega(t_n) e_z x r) / (Omega_max R)` over the cells and the steps (`Omega_max = R = 1`),
/// and the largest error of the monitor `frame_speed_frame`.
fn rest(what: &str, text: &str, omega: fn(f64) -> f64) -> (f64, f64) {
    let mut sim = sim_of(text);
    let centres = sim.geom.mesh.cell_centres().to_vec();
    let mut worst = 0f64;
    for n in 0..50 {
        step(&mut sim, what, n);
        let om = omega(0.02 * (n + 1) as f64);
        for (w, c) in sim.pimple_solver().unwrap().u.values.iter().zip(&centres) {
            let e = ((w[0] - om * c[1]).powi(2) + (w[1] + om * c[0]).powi(2) + w[2] * w[2]).sqrt();
            worst = if e.is_nan() { f64::INFINITY } else { worst.max(e) };
        }
    }
    let speed = monitor(&sim, "frame_speed_frame");
    assert_eq!(speed.len(), 50);
    let s = (0..50).fold(0f64, |m, n| m.max((speed[n] - omega(0.02 * (n + 1) as f64)).abs()));
    println!("{what}: laboratory velocity over Omega_max R {worst:.4e}; frame speed error {s:.3e} rad/s");
    (worst, s)
}

#[test]
fn ra1_s_the_frame_spins_up_around_fluid_at_rest_euler() {
    let (e, s) = rest("RA1", &rest_text(false, "euler", RAMP, AT_REST, true), ramp);
    assert!(e <= 1e-3, "RA1");
    assert!(s <= 1e-6, "S");
}

#[test]
fn ra2_the_frame_spins_up_around_fluid_at_rest_bdf2() {
    let (e, _) = rest("RA2", &rest_text(false, "bdf2", RAMP, AT_REST, true), ramp);
    assert!(e <= 1e-3, "RA2");
}

#[test]
fn rp_the_frame_spins_up_around_fluid_at_rest_in_the_full_cylinder() {
    let (e, _) = rest("RP", &rest_text(true, "euler", RAMP, AT_REST, true), ramp);
    assert!(e <= 2.24e-2, "RP");
}

#[test]
fn rc_a_constant_speed_around_fluid_at_rest() {
    let start = "velocity_expression_x = \"1 [1/s] * y\"\nvelocity_expression_y = \"-1 [1/s] * x\"";
    let text = rest_text(false, "euler", "angular_velocity = 1.0", start, true);
    let (e, _) = rest("RC", &text, |_| 1.0);
    assert!(e <= 1e-3, "RC");
}

#[test]
fn rn_walls_that_turn_with_the_frame_drag_the_fluid() {
    let (e, _) = rest("RN", &rest_text(false, "euler", RAMP, AT_REST, false), ramp);
    assert!(e > 1e-2, "RN");
}

// ---- C: a constant prescribed speed is today's run ----

/// The sector of `exp_rot_pc.rs` PC-3.
const SECTOR: &str = r#"[mesh]
generator = "annulus_3d_sector"
nx = 8
ny = 6
nz = 8
r_in = 0.5
r_out = 1.0
lz = 0.5
sector_angle = 40.0

[physics]
nu = 0.01
rho = 1.0

[initial]
velocity = [0.0, 0.0, 1.0]

[boundaries.zmin]
velocity = "fixed"
velocity_expression_x = "2 [1/s] * y + 0.2 [1/s] * x"
velocity_expression_y = "-2 [1/s] * x + 0.2 [1/s] * y"
velocity_expression_z = "1 [m/s] + 1 [1/s] * y"

[boundaries.zmax]
velocity = "zero_gradient"
pressure = "fixed"

[boundaries.inner]
velocity = "fixed"

[boundaries.outer]
velocity = "moving_wall"
wall_rotation_rate = -2.0
wall_velocity_projection = "tangential"

[sources.frame]
type = "rotating_frame"
@FRAME@

[solver]
algorithm = "pimple"
convection = "linear_upwind"
linear_upwind_limiter = "barth_jespersen"
time_scheme = "bdf2"
n_outer = 3
n_correctors = 2
dt = 0.05
end_time = 100.0
@TABLES@"#;

/// The two forms of a case at the speed 2: today's key, or a motion with the line `speed`.
fn constant(sector: bool, speed: Option<&str>) -> String {
    let motion = |s: &str| format!("\n[motions.spin]\nkind = \"prescribed\"\naxis = [0.0, 0.0, 1.0]\n{s}\n");
    let key = if speed.is_some() {
        "motion = \"spin\""
    } else {
        "angular_velocity = 2.0"
    };
    if sector {
        return SECTOR
            .replace("@FRAME@", key)
            .replace("@TABLES@", &speed.map(motion).unwrap_or_default());
    }
    let start = "velocity_expression_x = \"0.5 [1/s] * y\"\nvelocity_expression_y = \"0.3 [1/s] * x\"";
    let text = rest_text(false, "euler", speed.unwrap_or("angular_velocity = 2.0"), start, false);
    text.replace("motion = \"spin\"", key)
}

/// `u`, `p` and the face flux after 10 steps.
fn fields(text: &str) -> Vec<f64> {
    let mut sim = sim_of(text);
    for n in 0..10 {
        step(&mut sim, "C", n);
    }
    let s = sim.pimple_solver().unwrap();
    s.u.values
        .iter()
        .flatten()
        .chain(&s.p.values)
        .chain(&s.phi)
        .copied()
        .collect()
}

fn differing(a: &[f64], b: &[f64]) -> usize {
    assert_eq!(a.len(), b.len());
    a.iter().zip(b).filter(|(x, y)| x.to_bits() != y.to_bits()).count()
}

#[test]
fn c_a_constant_prescribed_speed_gives_the_bits_of_angular_velocity() {
    for (what, sector) in [("C1 sector, bdf2", true), ("C2 closed annulus, euler", false)] {
        let (a, b) = (
            fields(&constant(sector, None)),
            fields(&constant(sector, Some("angular_velocity = 2.0"))),
        );
        let d = differing(&a, &b);
        println!("{what}: {d} of {} values differ", a.len());
        assert!(a.iter().any(|x| *x != 0.0), "{what}: nothing moved");
        assert_eq!(d, 0, "{what}");
    }
    let base = fields(&constant(true, None));
    let ulp = f64::from_bits(2f64.to_bits() + 1);
    let d = differing(
        &base,
        &fields(&constant(true, Some(&format!("angular_velocity = {ulp:?}")))),
    );
    println!("C3 one ulp of speed: {d} values differ (must be > 0)");
    assert!(d > 0, "C3");
}

#[test]
fn c4_an_angle_expression_of_a_constant_speed_gives_the_same_run() {
    let a = fields(&constant(true, None));
    let b = fields(&constant(true, Some("angle_expression = \"2 * t / 1 [s]\"")));
    let n = 3 * 8 * 6 * 8;
    let top = |x: &mut dyn Iterator<Item = f64>| x.fold(0f64, |m, v| m.max(v.abs()));
    let d = top(&mut (0..n).map(|i| a[i] - b[i])) / top(&mut a[..n].iter().copied());
    println!("C4: largest velocity difference {d:.3e} (limit 1e-8)");
    assert!(d <= 1e-8, "C4");
}

// ---- D: the free rotor of ADR 0941 D10 ----

const DT: f64 = 0.005;
/// `c = 4 pi mu L R1^2 R2^2 / (R2^2 - R1^2)`.
const C: f64 = 4.0 * PI * 0.1 * 4.0 / 3.0;
const STEPS: usize = 1200;

const D10: &str = r#"[mesh]
@MESH@

[physics]
nu = 1.0

[initial]
velocity_expression_x = "-(@A@ [1/s] + 1.3333333333333333 [m^2/s] / (x^2 + y^2)) * y"
velocity_expression_y = "(@A@ [1/s] + 1.3333333333333333 [m^2/s] / (x^2 + y^2)) * x"

[boundaries.inner]
velocity = "fixed"

[boundaries.outer]
velocity = "fixed"

[boundaries.zmin]
velocity = "symmetry"

[boundaries.zmax]
velocity = "symmetry"

[motions.rotor]
@REGION@
kind = "solved"
axis = [0.0, 0.0, 1.0]
inertia = @INERTIA@

[motions.rotor.initial]
angular_velocity = 1.0

[solver]
@SOLVER@
convection = "central"
component_diagonal = "corrected"
momentum_rel_tol = 1e-13
pressure_rel_tol = 1e-13
pressure_abs_tol = 1e-16
momentum_max_iter = 5000
pressure_max_iter = 5000
dt = 0.005
end_time = 100.0
"#;

fn d10(mesh: &str, a: &str, region: &str, inertia: f64, solver: &str) -> String {
    D10.replace("@MESH@", mesh)
        .replace("@A@", a)
        .replace("@REGION@", region)
        .replace("@INERTIA@", &format!("{inertia:?}"))
        .replace("@SOLVER@", solver)
}

fn frame_case(sector: bool, inertia: f64) -> String {
    let mesh = if sector {
        "generator = \"annulus_3d_sector\"\nnx = 24\nsector_angle = 60.0"
    } else {
        "generator = \"annulus_3d\"\nnx = 144"
    };
    let mesh = format!("{mesh}\nny = 32\nnz = 1\nr_in = 1.0\nr_out = 2.0\nlz = 0.1");
    let text = d10(
        &mesh,
        "-1.3333333333333333",
        "",
        inertia,
        "algorithm = \"pimple\"\nn_outer = 2",
    );
    format!("{text}\n[sources.frame]\ntype = \"rotating_frame\"\nmotion = \"rotor\"\nlaboratory_walls = [\"outer\"]\n")
}

fn sliding_case(sector: bool) -> String {
    let mesh = if sector {
        "generator = \"annulus_3d_sector_cylindrical_interface\"\nnx = 24\nnx_right = 20\nsector_angle = 60.0"
    } else {
        "generator = \"annulus_3d_cylindrical_interface\"\nnx = 144\nnx_right = 120"
    };
    let mesh = format!("{mesh}\nny = 16\nnz = 1\nny_right = 8\nnz_right = 1\nr_in = 1.0\nr_interface = 1.5\nr_out = 2.0\nlz = 0.1\n\n[mesh.sliding]\nmotion = \"rotor\"\nrotor_walls = \"rotating\"");
    let solver = "algorithm = \"piso\"\nnon_orthogonal_correctors = 6";
    d10(&mesh, "-0.3333333333333333", "region = \"rotor\"", 20.0, solver)
}

/// The rotor's speed after every step.
fn speeds(what: &str, text: &str, sliding: bool) -> Vec<f64> {
    let mut sim = sim_of(text);
    for n in 0..STEPS {
        step(&mut sim, what, n);
    }
    if !sliding {
        return monitor(&sim, "frame_speed_frame");
    }
    // the torque is held over a step, so the speed is linear in it: angle_{n+1} - angle_n = dt (Omega_n + Omega_{n+1}) / 2
    let (mut angle, mut om) = (0.0, 1.0);
    let next = |a: &f64| {
        om = 2.0 * (a - angle) / DT - om;
        angle = *a;
        om
    };
    monitor(&sim, "sliding_angle").iter().map(next).collect()
}

fn ratio(a: &[f64], b: &[f64]) -> f64 {
    assert_eq!((a.len(), b.len()), (STEPS, STEPS));
    a.iter().zip(b).fold(0f64, |m, (x, y)| {
        let d = (x / y - 1.0).abs();
        if d.is_nan() {
            f64::INFINITY
        } else {
            m.max(d)
        }
    })
}

fn decay(sector: bool) {
    let who = if sector { "sector" } else { "annulus" };
    let exact: Vec<f64> = (1..=STEPS).map(|n| (-C * DT * n as f64 / 20.0).exp()).collect();
    let frame = speeds("D frame", &frame_case(sector, 20.0), false);
    let sliding = speeds("D sliding", &sliding_case(sector), true);
    let (d1, d2) = (ratio(&frame, &exact), ratio(&frame, &sliding));
    println!(
        "D1 {who}: Omega(6) = {:.9}, closed form {:.9}, sliding {:.9}; against the closed form {d1:.4e} (limit 2.15e-2; the sliding run {:.4e}); D2 {who}: against the sliding run {d2:.4e} (limit 1e-3)",
        frame[STEPS - 1],
        exact[STEPS - 1],
        sliding[STEPS - 1],
        ratio(&sliding, &exact)
    );
    if sector {
        let heavier = ratio(&speeds("D2c", &frame_case(true, 20.2), false), &sliding);
        println!("D2c: inertia 20.2 against the sliding run {heavier:.4e} (must be > 1e-3)");
        assert!(heavier > 1e-3, "D2c");
    }
    assert!(d1 <= 2.15e-2, "D1 {who}");
    assert!(d2 <= 1e-3, "D2 {who}");
}

#[test]
fn d_a_free_rotor_decays_in_the_frame_as_on_the_sliding_annulus() {
    decay(false);
}

#[test]
fn d_a_free_rotor_decays_in_the_frame_as_on_the_sliding_sector() {
    decay(true);
}

// ---- M: the refusals ----

/// The line of the first line of `text` that starts with `key`, 1-based.
fn line_of(text: &str, key: &str) -> usize {
    text.lines()
        .position(|l| l.starts_with(key))
        .unwrap_or_else(|| panic!("no {key}"))
        + 1
}

fn refused(what: &str, text: &str, path: &str, line: usize, holds: &str) {
    let errs = Case::parse_toml(text)
        .err()
        .unwrap_or_else(|| panic!("{what}: accepted\n{text}"));
    let d = errs
        .iter()
        .find(|d| d.path == path)
        .unwrap_or_else(|| panic!("{what}: no diagnostic at {path}: {errs:?}"));
    println!("{what}: {}:{:?}: {}", d.path, d.line, d.message);
    assert_eq!(d.line, Some(line), "{what}");
    assert!(d.message.contains(holds), "{what}: '{holds}' not in '{}'", d.message);
}

fn swap(text: &str, a: &str, b: &str) -> String {
    assert!(text.contains(a), "no '{a}'");
    text.replacen(a, b, 1)
}

/// RA's text: the base of M1 to M3.
fn base() -> String {
    rest_text(false, "euler", RAMP, AT_REST, true)
}

/// RA's text with an `mrf` zone at a constant speed under `alg`, without the motion.
fn mrf(alg: &str, more: &str) -> String {
    let t = swap(&base(), "\"rotating_frame\"", "\"mrf\"");
    let t = swap(
        &t,
        "laboratory_walls = [\"inner\", \"outer\", \"zmin\", \"zmax\"]\n",
        "",
    );
    let t = swap(&t, "motion = \"spin\"", &format!("angular_velocity = 1.0{more}"));
    swap(&t, "algorithm = \"pimple\"", &format!("algorithm = \"{alg}\""))
}

#[test]
fn m1_an_mrf_zone_refuses_a_motion_with_mo006() {
    for (alg, more) in [("simple", ""), ("pimple", "\ntransient_coupled = true")] {
        let ok = mrf(alg, more);
        sim_of(&ok);
        let bad = swap(&ok, "angular_velocity = 1.0", "motion = \"spin\"");
        let line = line_of(&bad, "motion = ");
        refused(&format!("M1 {alg}"), &bad, "sources.frame.motion", line, "MO006");
    }
}

#[test]
fn m2_the_other_refusals_name_the_key_and_the_line() {
    let ok = base();
    let solved = frame_case(false, 20.0);
    parse(&ok);
    parse(&solved);
    let motion = "sources.frame.motion";
    let walls = "sources.frame.laboratory_walls";
    let list = "laboratory_walls = [\"inner\", \"outer\", \"zmin\", \"zmax\"]";
    // what, the text, the path, the start of its line, a part of the message
    let cases: Vec<(&str, String, &str, &str, &str)> = vec![
        (
            "steady",
            swap(&ok, "\"pimple\"", "\"simple\""),
            motion,
            "motion = ",
            "MO006",
        ),
        (
            "another type",
            swap(&ok, "type = \"rotating_frame\"", "type = \"acceleration\""),
            motion,
            "motion = ",
            "acceleration",
        ),
        (
            "no such motion",
            swap(&ok, "motion = \"spin\"", "motion = \"spn\""),
            motion,
            "motion = ",
            "spin",
        ),
        (
            "a fixed motion",
            swap(&swap(&ok, "\"prescribed\"", "\"fixed\""), RAMP, ""),
            motion,
            "motion = ",
            "MO003",
        ),
        (
            "a solved motion on two frames",
            format!("{solved}\n[sources.second]\ntype = \"rotating_frame\"\nmotion = \"rotor\"\n"),
            motion,
            "motion = ",
            "only solved motion",
        ),
        (
            "a restart",
            format!("{ok}\n[restart]\nfrom = \"a.rcfd\"\n"),
            motion,
            "motion = ",
            "restart.from",
        ),
        (
            "angular_velocity",
            swap(&ok, "motion = \"spin\"", "motion = \"spin\"\nangular_velocity = 1.0"),
            "sources.frame.angular_velocity",
            "angular_velocity = ",
            "motions.spin",
        ),
        (
            "rotation_axis",
            swap(
                &ok,
                "motion = \"spin\"",
                "motion = \"spin\"\nrotation_axis = [0.0, 1.0, 0.0]",
            ),
            "sources.frame.rotation_axis",
            "rotation_axis = ",
            "motions.spin",
        ),
        (
            "rotation_origin",
            swap(
                &ok,
                "motion = \"spin\"",
                "motion = \"spin\"\nrotation_origin = [0.0, 1.0, 0.0]",
            ),
            "sources.frame.rotation_origin",
            "rotation_origin = ",
            "motions.spin",
        ),
        (
            "another region",
            swap(
                &ok,
                "kind = \"prescribed\"",
                "kind = \"prescribed\"\nregion = \"rotor\"",
            ),
            "motions.spin.region",
            "region = ",
            "cell_zone",
        ),
        (
            "laboratory walls without a motion",
            swap(&ok, "motion = \"spin\"\n", ""),
            walls,
            "laboratory_walls",
            "motion",
        ),
        (
            "a laboratory wall without an entry",
            swap(&ok, list, "laboratory_walls = [\"hub\"]"),
            walls,
            "laboratory_walls",
            "'hub'",
        ),
        (
            "a laboratory wall that is no plain wall",
            swap(
                &ok,
                "[boundaries.outer]\nvelocity = \"fixed\"",
                "[boundaries.outer]\nvelocity = \"symmetry\"",
            ),
            walls,
            "laboratory_walls",
            "'outer'",
        ),
        (
            "a solved motion without the centrifugal term",
            format!("{solved}centrifugal = false\n"),
            "sources.frame.centrifugal",
            "centrifugal = ",
            "static pressure",
        ),
        (
            "a solved motion with a turbulence model",
            format!("{solved}\n[turbulence]\nmodel = \"smagorinsky\"\n"),
            "turbulence.model",
            "model = ",
            "laminar",
        ),
        (
            "a solved motion with a rheology law",
            format!("{solved}\n[rheology]\nmodel = \"power_law\"\n"),
            "rheology.model",
            "model = ",
            "laminar",
        ),
    ];
    for (what, text, path, key, holds) in &cases {
        refused(&format!("M2 {what}"), text, path, line_of(text, key), holds);
    }
}

#[test]
fn m2_a_motion_that_the_sliding_join_turns_and_a_viscosity_law_are_refused() {
    let sliding = swap(&sliding_case(false), "\"piso\"", "\"pimple\"");
    parse(&sliding);
    let both = format!("{sliding}\n[sources.frame]\ntype = \"rotating_frame\"\nmotion = \"rotor\"\n");
    let line = both.trim_end().lines().count();
    refused(
        "M2 the sliding join's motion",
        &both,
        "sources.frame.motion",
        line,
        "only solved motion",
    );
    let law = format!(
        "{}\n[properties.viscosity]\nlaw = \"sutherland\"\n",
        frame_case(false, 20.0)
    );
    let (path, line) = ("properties.viscosity.law", line_of(&law, "law = "));
    refused("M2 a viscosity law", &law, path, line, "laminar");
}

fn build_refusal(what: &str, text: &str, path: &str) {
    let errs = Simulation::new(&parse(text))
        .err()
        .unwrap_or_else(|| panic!("{what}: built"));
    println!("{what}: {}: {}", errs[0].path, errs[0].message);
    assert_eq!(errs[0].path, path, "{what}");
}

#[test]
fn m3_the_build_refuses_and_m4_accepts_the_texts_without_the_fault() {
    sim_of(&base());
    sim_of(&frame_case(false, 20.0));
    // a box turned about its corner: its walls are no surfaces of revolution
    let boxed = swap(
        &base(),
        CLOSED_ANNULUS,
        "generator = \"box_2d\"\nnx = 8\nny = 8\nlx = 1.0\nly = 1.0",
    );
    let boxed = ["inner", "outer", "zmin", "zmax"]
        .iter()
        .zip(["xmin", "xmax", "ymin", "ymax"])
        .fold(boxed, |t, (a, b)| {
            t.replace(&format!("\"{a}\""), &format!("\"{b}\""))
                .replace(&format!("[boundaries.{a}]"), &format!("[boundaries.{b}]"))
        });
    let turning = swap(
        &boxed,
        "laboratory_walls = [\"xmin\", \"xmax\", \"ymin\", \"ymax\"]\n",
        "",
    );
    sim_of(&turning);
    build_refusal("M3 no surface of revolution", &boxed, "sources.frame.laboratory_walls");
    let solved = frame_case(false, 20.0);
    let bare = swap(
        &solved,
        "laboratory_walls = [\"outer\"]",
        "laboratory_walls = [\"inner\", \"outer\"]",
    );
    build_refusal("M3 no wall loads the motion", &bare, "sources.frame.motion");
}

#[test]
#[ignore = "ADR 1259 amendment 1: the case text is defective"]
fn m3_first_form_defective_record() {
    sim_of(&base());
    sim_of(&frame_case(false, 20.0));
    // a box turned about its corner: its walls are no surfaces of revolution
    let boxed = swap(
        &base(),
        CLOSED_ANNULUS,
        "generator = \"box_2d\"\nnx = 8\nny = 8\nlx = 1.0\nly = 1.0",
    );
    let boxed = ["inner", "outer", "zmin", "zmax"]
        .iter()
        .zip(["xmin", "xmax", "ymin", "ymax"])
        .fold(boxed, |t, (a, b)| t.replace(a, b));
    let turning = swap(
        &boxed,
        "laboratory_walls = [\"xmin\", \"xmax\", \"ymin\", \"ymax\"]\n",
        "",
    );
    sim_of(&turning);
    build_refusal("M3 no surface of revolution", &boxed, "sources.frame.laboratory_walls");
    let solved = frame_case(false, 20.0);
    let bare = swap(
        &solved,
        "laboratory_walls = [\"outer\"]",
        "laboratory_walls = [\"inner\", \"outer\"]",
    );
    build_refusal("M3 no wall loads the motion", &bare, "sources.frame.motion");
}

// ---- K: the keys are optional ----

#[test]
fn k1_a_case_without_the_keys_writes_none_and_keeps_its_hash() {
    let plain = parse(&constant(true, None));
    let written: Value = toml::from_str(&plain.to_toml()).expect("the written case");
    let frame = &written["sources"]["frame"];
    assert_eq!(frame["angular_velocity"], 2.0, "K1");
    for (table, key) in [(frame, "motion"), (frame, "laboratory_walls"), (&written, "motions")] {
        assert!(table.get(key).is_none(), "K1: {key} is written");
    }
    let empty = parse(&constant(true, None).replace("angular_velocity = 2.0", "angular_velocity = 2.0\nmotion = \"\""));
    assert_eq!(
        plain.tree.content_hash(),
        empty.tree.content_hash(),
        "K1: the default written changes the hash"
    );
    let turned = parse(&constant(true, Some("angular_velocity = 2.0")));
    assert_ne!(
        plain.tree.content_hash(),
        turned.tree.content_hash(),
        "K1: a motion keeps the hash"
    );
}

#[test]
#[ignore = "ADR 1259 amendment 1: the assertion is defective"]
fn k1_first_form_defective_record() {
    let plain = parse(&constant(true, None));
    let toml = plain.to_toml();
    assert!(
        !toml.contains("motion") && !toml.contains("laboratory_walls"),
        "K1\n{toml}"
    );
    let empty = parse(&constant(true, None).replace("angular_velocity = 2.0", "angular_velocity = 2.0\nmotion = \"\""));
    assert_eq!(
        plain.tree.content_hash(),
        empty.tree.content_hash(),
        "K1: the default written changes the hash"
    );
    let turned = parse(&constant(true, Some("angular_velocity = 2.0")));
    assert_ne!(
        plain.tree.content_hash(),
        turned.tree.content_hash(),
        "K1: a motion keeps the hash"
    );
}

#[test]
fn k2_the_inventory_holds_the_two_keys() {
    let path =
        std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../apps/studio-web/capabilities/inventory.json");
    let v: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    let rows = v["capabilities"].as_array().expect("the rows");
    for (id, ty) in [
        ("case:sources.*.laboratory_walls", "array"),
        ("case:sources.*.motion", "string"),
    ] {
        let row = rows
            .iter()
            .find(|r| r["id"] == id)
            .unwrap_or_else(|| panic!("K2: no row {id}"));
        assert_eq!(row["type"], ty, "K2 {id}");
    }
}
