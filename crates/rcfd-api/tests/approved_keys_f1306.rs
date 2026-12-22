//! ADR 1306: the keys that came with the edits the maintainer approved on 2026-12-22. A (F-1070): `mass`,
//! `initial.position` and `initial.velocity` of a solved translation. C (F-1067): the implicit coupling of a solved rotation
//! from `[motions.<n>.coupling]`. D (F-565): `response` in the report of `[random_vibration]`. The limits were registered
//! before this file existed; the piston is that of `region_motion_f1070.rs`, the pairs those of
//! `solved_rotation_implicit_f1067.rs`.

use rcfd_api::case::Case;
use rcfd_api::sim::Simulation;
use rcfd_api::solid_case::{run_solid_case_any, CaseRun, Part2Outcome};
use rcfd_fv::fsi::Relaxation;
use rcfd_fv::motion_coupling::RotationCoupling;
use serde_json::Value;
use std::f64::consts::{PI, TAU};
use std::path::Path;

fn simulation(text: &str) -> Simulation {
    let c = Case::parse_toml(text).unwrap_or_else(|d| panic!("{d:#?}\n{text}"));
    Simulation::new(&c).unwrap_or_else(|d| panic!("{d:#?}\n{text}"))
}

/// Velocity, pressure, face flux and mesh points.
fn state(s: &Simulation) -> Vec<f64> {
    let f = s.pimple_solver().unwrap();
    let mut v: Vec<f64> = f.u.values.iter().flatten().copied().collect();
    v.extend(&f.p.values);
    v.extend(&f.phi);
    v.extend(f.geom.mesh.points().iter().flatten());
    v
}

fn differing(a: &[f64], b: &[f64]) -> usize {
    assert_eq!(a.len(), b.len());
    a.iter().zip(b).filter(|(x, y)| x.to_bits() != y.to_bits()).count()
}

fn with(text: &str, old: &str, new: &str) -> String {
    assert!(text.contains(old), "the text has no {old:?}");
    text.replacen(old, new, 1)
}

/// The text is refused at `path`, on the first line that starts with `marker`.
fn refused(what: &str, text: &str, path: &str, marker: &str) {
    let d = Case::parse_toml(text).err();
    let d = d.unwrap_or_else(|| panic!("{what}: not refused\n{text}"));
    let shown: Vec<String> = d.iter().map(ToString::to_string).collect();
    let hit = d.iter().find(|x| x.path == path);
    let hit = hit.unwrap_or_else(|| panic!("{what}: no diagnostic at {path}: {shown:#?}"));
    let line = text
        .lines()
        .position(|l| l.trim_start().starts_with(marker))
        .map(|l| l + 1);
    println!("{what}: {hit}");
    assert_eq!(hit.line, line, "{what}: the line of {path}: {shown:#?}");
}

// ---- A: a translation ----

const X: f64 = 0.01;
const PISTON: &str = r#"
[mesh]
generator = "box_3d"
nx = 20
ny = 2
nz = 2
lx = 0.99
ly = 0.2
lz = 0.2
[physics]
nu = 0.01
rho = 1.0
[boundaries.xmin]
velocity = "fixed"
[boundaries.xmax]
velocity = "zero_gradient"
pressure = "fixed"
pressure_value = 0.0
[boundaries.ymin]
velocity = "zero_gradient"
[boundaries.ymax]
velocity = "zero_gradient"
[boundaries.zmin]
velocity = "zero_gradient"
[boundaries.zmax]
velocity = "zero_gradient"
[solver]
algorithm = "piso"
convection = "central"
dt = 0.01
end_time = 100.0
momentum_rel_tol = 1e-13
momentum_max_iter = 5000
pressure_rel_tol = 1e-13
pressure_abs_tol = 1e-16
pressure_max_iter = 5000
[dynamic_mesh]
enabled = true
moving_patches = ["xmin"]
fixed_patches = ["xmax"]
deformation = "smoothing"
"#;

fn stiffness(mass: f64) -> f64 {
    TAU * TAU * (mass + 0.04)
}

fn motion_text(mass: f64, own: &str, coupling: &str) -> String {
    format!(
        "{PISTON}region_motion = \"piston\"\n{coupling}[motions.piston]\nkind = \"solved\"\ndofs = [\"translation\"]\naxis = [1.0, 0.0, 0.0]\n{own}[connectors.spring]\ntype = \"spring\"\na = \"piston.translation\"\nstiffness = {:?}\n",
        stiffness(mass)
    )
}

fn six_text(mass: f64, v: f64, coupling: &str) -> String {
    format!(
        "{PISTON}motion = \"six_dof\"\n[dynamic_mesh.six_dof]\nmass = {mass:?}\ninertia = [1.0, 1.0, 1.0]\nposition = [{X:?}, 0.0, 0.0]\nvelocity = [{v:?}, 0.0, 0.0]\ntranslation_locked = [false, true, true]\nstiffness = [{:?}, 0.0, 0.0]\n{coupling}",
        stiffness(mass)
    )
}

/// The position and the rate of the moving body along x.
fn body(s: &Simulation) -> [f64; 2] {
    match s.dynamic_motion() {
        Some(m) => [m.position, m.rate],
        None => {
            let b = &s.dynamic_body().unwrap().state;
            [b.x[0], b.v[0]]
        }
    }
}

/// The values whose bits differ over `steps` steps, of how many.
fn side_by_side(a: &str, b: &str, steps: usize) -> (usize, usize) {
    let (mut a, mut b) = (simulation(a), simulation(b));
    let (mut bad, mut n) = (0, 0);
    for k in 1..=steps {
        a.step();
        b.step();
        assert!(
            a.failure().is_none() && b.failure().is_none(),
            "step {k}: {:?}, {:?}",
            a.failure(),
            b.failure()
        );
        let (mut x, mut y) = (state(&a), state(&b));
        x.extend(body(&a));
        y.extend(body(&b));
        bad += differing(&x, &y);
        n += x.len();
    }
    (bad, n)
}

#[test]
fn a1_mass_and_position_are_the_older_keys() {
    let old = motion_text(0.2, "origin = [0.01, 0.0, 0.0]\ninertia = 0.2\n", "");
    let rows = [
        ("mass", motion_text(0.2, "origin = [0.01, 0.0, 0.0]\nmass = 0.2\n", "")),
        (
            "position",
            motion_text(0.2, "inertia = 0.2\ninitial = { position = 0.01 }\n", ""),
        ),
    ];
    for (what, text) in &rows {
        let (bad, n) = side_by_side(&old, text, 100);
        println!("A1 {what}: {bad} of {n} values differ (limit 0)");
        assert_eq!(bad, 0, "A1 {what}");
    }
}

/// The strong settings of ADR 0250 for the light piston.
fn strong(table: &str) -> String {
    format!(
        "[dynamic_mesh.{table}coupling]\nscheme = \"strong\"\nrelaxation = \"aitken\"\nadded_mass = 0.04\ntolerance = 1e-8\nforce_scale = {:?}\nmax_iterations = 20\n",
        stiffness(0.01) * X
    )
}

#[test]
fn a2_an_initial_velocity_equals_the_six_dof_run() {
    let own = |m: f64, v: f64| format!("origin = [0.01, 0.0, 0.0]\nmass = {m:?}\ninitial = {{ velocity = {v:?} }}\n");
    let v = 0.05;
    let (bad, n) = side_by_side(&six_text(0.2, v, ""), &motion_text(0.2, &own(0.2, v), ""), 200);
    println!("A2 loose, 200 steps: {bad} of {n} values differ (limit 0)");
    assert_eq!(bad, 0, "A2 loose");
    let (bad, n) = side_by_side(
        &six_text(0.01, v, &strong("six_dof.")),
        &motion_text(0.01, &own(0.01, v), &strong("region_")),
        50,
    );
    println!("A2 strong, 50 steps: {bad} of {n} values differ (limit 0)");
    assert_eq!(bad, 0, "A2 strong");
    let (bad, n) = side_by_side(
        &six_text(0.2, v, ""),
        &motion_text(0.2, &own(0.2, v * (1.0 + 1e-6)), ""),
        10,
    );
    println!("A2c, 10 steps: {bad} of {n} values differ (limit > 0)");
    assert!(bad > 0, "A2c");
}

#[test]
fn a3_the_refusals_of_the_translation_keys() {
    let slide = |own: &str| motion_text(0.2, own, "");
    let turn = |own: &str| {
        let t = with(&slide(own), "dofs = [\"translation\"]\n", "");
        with(&t, "piston.translation", "piston.rotation")
    };
    let p = |k: &str| format!("motions.piston.{k}");
    let prescribed = format!(
        "{PISTON}region_motion = \"piston\"\n[motions.piston]\nkind = \"prescribed\"\naxis = [0.0, 0.0, 1.0]\nangular_velocity = 0.1\nmass = 0.2\n"
    );
    let initial = |k: &str| format!("mass = 0.2\n[motions.piston.initial]\n{k} = 0.1\n");
    let spin = |k: &str| format!("inertia = 0.2\n[motions.piston.initial]\n{k} = 0.1\n");
    let rows = [
        (
            "mass and inertia",
            slide("inertia = 0.2\nmass = 0.2\n"),
            p("mass"),
            "mass =",
        ),
        ("mass of a rotation", turn("mass = 0.2\n"), p("mass"), "mass ="),
        ("mass of a prescribed motion", prescribed, p("mass"), "mass ="),
        ("a negative mass", slide("mass = -0.2\n"), p("mass"), "mass ="),
        (
            "position of a rotation",
            turn(&spin("position")),
            p("initial.position"),
            "position =",
        ),
        (
            "velocity of a rotation",
            turn(&spin("velocity")),
            p("initial.velocity"),
            "velocity = 0.1",
        ),
        (
            "angle of a translation",
            slide(&initial("angle")),
            p("initial"),
            "[motions.piston.initial]",
        ),
        (
            "angular velocity of a translation",
            slide(&initial("angular_velocity")),
            p("initial"),
            "[motions.piston.initial]",
        ),
    ];
    assert_eq!(rows.len(), 8);
    for (what, text, path, marker) in &rows {
        refused(&format!("A3 {what}"), text, path, marker);
    }
}

// ---- C: the implicit coupling of a rotation ----

/// ADR 0941 D10's `c = 4 pi mu L R1^2 R2^2 / (R2^2 - R1^2)`, the torque floor of ADR 1274.
const C: f64 = 4.0 * PI * 0.1 * 4.0 / 3.0;

/// The light free rotor of ADR 1274 (`I = 0.01`, below the explicit bound 0.0338) with `coupling`.
fn rotor(sector: bool, coupling: &str) -> String {
    let generator = if sector {
        "generator = \"annulus_3d_sector_cylindrical_interface\"\nnx = 24\nnx_right = 20\nsector_angle = 60.0"
    } else {
        "generator = \"annulus_3d_cylindrical_interface\"\nnx = 144\nnx_right = 120"
    };
    let (a, b) = (-1.0 / 3.0, 4.0 / 3.0);
    format!(
        r#"[mesh]
{generator}
ny = 16
nz = 1
ny_right = 8
nz_right = 1
r_in = 1.0
r_interface = 1.5
r_out = 2.0
lz = 0.1
[mesh.sliding]
motion = "rotor"
rotor_walls = "rotating"
[physics]
nu = 1.0
[initial]
velocity_expression_x = "-({a:?} [1/s] + {b:?} [m^2/s] / (x^2 + y^2)) * y"
velocity_expression_y = "({a:?} [1/s] + {b:?} [m^2/s] / (x^2 + y^2)) * x"
[boundaries.inner]
velocity = "fixed"
[boundaries.outer]
velocity = "fixed"
[boundaries.zmin]
velocity = "symmetry"
[boundaries.zmax]
velocity = "symmetry"
[solver]
algorithm = "piso"
convection = "central"
component_diagonal = "corrected"
non_orthogonal_correctors = 6
momentum_rel_tol = 1e-13
pressure_rel_tol = 1e-13
pressure_abs_tol = 1e-16
momentum_max_iter = 5000
pressure_max_iter = 5000
dt = 0.005
end_time = 100.0
[motions.rotor]
kind = "solved"
region = "rotor"
axis = [0.0, 0.0, 1.0]
inertia = 0.01
[motions.rotor.initial]
angular_velocity = 1.0
{coupling}"#
    )
}

fn keys(lines: &str) -> String {
    format!("[motions.rotor.coupling]\nscheme = \"implicit\"\ntorque_scale = {C:?}\n{lines}")
}

/// Steps the run and gives the flow of every step and the columns of the history.
fn followed(sim: &mut Simulation, steps: usize) -> Vec<f64> {
    let mut v = Vec::new();
    for n in 1..=steps {
        sim.step();
        assert!(sim.failure().is_none(), "step {n}: {:?}", sim.failure());
        v.extend(state(sim));
    }
    let h = &sim.motion_histories()[0];
    for c in [
        &h.time,
        &h.angle,
        &h.speed,
        &h.acceleration,
        &h.fluid_torque,
        &h.coupling_residual,
    ] {
        v.extend(c);
    }
    v.extend(h.coupling_iterations.iter().map(|&i| f64::from(i)));
    v
}

#[test]
fn c1_c2_the_keys_equal_the_library_setting() {
    let rows = [
        (
            "aitken",
            "relaxation = \"aitken\"\n",
            Relaxation::Aitken { initial: 0.5, max: 2.0 },
        ),
        (
            "least_squares",
            "relaxation = \"least_squares\"\nfirst_factor = 0.4\n",
            Relaxation::LeastSquares {
                initial: 0.4,
                filter: 1e-2,
            },
        ),
        (
            "fixed",
            "relaxation = \"fixed\"\nfirst_factor = 0.2\ntolerance = 1e-7\nmax_iterations = 30\n",
            Relaxation::Fixed(0.2),
        ),
    ];
    for sector in [false, true] {
        let explicit = followed(&mut simulation(&rotor(sector, "")), 2);
        for (what, lines, relaxation) in &rows {
            let fixed = *what == "fixed";
            let mut by_keys = simulation(&rotor(sector, &keys(lines)));
            let mut by_library = simulation(&rotor(sector, ""));
            by_library
                .set_rotation_coupling(Some(RotationCoupling {
                    relaxation: *relaxation,
                    tolerance: if fixed { 1e-7 } else { 1e-8 },
                    torque_scale: C,
                    max_iterations: if fixed { 30 } else { 20 },
                }))
                .unwrap();
            let (a, b) = (followed(&mut by_keys, 10), followed(&mut by_library, 10));
            let bad = differing(&a, &b);
            let iterations = by_keys.motion_histories()[0].coupling_iterations.clone();
            println!(
                "C1 sector {sector} {what}: {bad} of {} values differ (limit 0); iterations {iterations:?}",
                a.len()
            );
            assert_eq!(bad, 0, "C1 {what}");
            let short = followed(&mut simulation(&rotor(sector, &keys(lines))), 2);
            let moved = differing(&explicit, &short);
            println!("C2 sector {sector} {what}: {moved} values differ from the explicit run (limit > 0)");
            assert!(moved > 0 && iterations[1..].iter().all(|&i| i > 1), "C2 {what}");
        }
    }
}

#[test]
fn c3_one_iteration_is_explicit_and_the_cap_stops_the_run() {
    let a = followed(&mut simulation(&rotor(false, "")), 5);
    let b = followed(&mut simulation(&rotor(false, &keys("max_iterations = 1\n"))), 5);
    let bad = differing(&a, &b);
    println!("C3 one iteration: {bad} of {} values differ (limit 0)", a.len());
    assert_eq!(bad, 0, "C3");
    let lines = "relaxation = \"fixed\"\nfirst_factor = 1.0\nmax_iterations = 5\n";
    let mut sim = simulation(&rotor(false, &keys(lines)));
    sim.step();
    let e = sim.failure().expect("C3: the run goes on");
    println!("C3 the cap: {e}");
    assert!(
        e.contains("[mesh.sliding] step 1") && e.contains("did not converge"),
        "C3: {e}"
    );
}

const FRAME: &str = r#"[mesh]
generator = "annulus_3d"
nx = 24
ny = 4
nz = 1
r_in = 1.0
r_out = 2.0
lz = 0.1
[physics]
nu = 1.0
[boundaries.inner]
velocity = "fixed"
[boundaries.outer]
velocity = "fixed"
[boundaries.zmin]
velocity = "symmetry"
[boundaries.zmax]
velocity = "symmetry"
[solver]
algorithm = "pimple"
dt = 0.005
end_time = 1.0
[sources.frame]
type = "rotating_frame"
motion = "m"
[motions.m]
kind = "solved"
axis = [0.0, 0.0, 1.0]
inertia = 2.0
"#;

#[test]
fn c4_the_refusals_of_the_coupling_keys() {
    let c = |k: &str| format!("motions.rotor.coupling.{k}");
    let bad = |line: &str| rotor(false, &keys(line));
    let implicit = |n: &str| format!("[motions.{n}.coupling]\nscheme = \"implicit\"\n");
    // the clean texts load, so that each refusal is of its own fault
    for text in [bad(""), FRAME.to_string(), motion_text(0.2, "mass = 0.2\n", "")] {
        Case::parse_toml(&text).unwrap_or_else(|d| panic!("{d:#?}"));
    }
    let scale = keys("").replace(&format!("torque_scale = {C:?}"), "torque_scale = -1.0");
    let rows = [
        ("tolerance 0", bad("tolerance = 0.0\n"), c("tolerance"), "tolerance ="),
        (
            "first factor 0",
            bad("first_factor = 0.0\n"),
            c("first_factor"),
            "first_factor =",
        ),
        (
            "first factor 2",
            bad("first_factor = 2.0\n"),
            c("first_factor"),
            "first_factor =",
        ),
        (
            "a negative floor",
            rotor(false, &scale),
            c("torque_scale"),
            "torque_scale =",
        ),
        (
            "no iteration",
            bad("max_iterations = 0\n"),
            c("max_iterations"),
            "max_iterations =",
        ),
        (
            "a tolerance with explicit",
            rotor(
                false,
                "[motions.rotor.coupling]\nscheme = \"explicit\"\ntolerance = 1e-6\n",
            ),
            c("tolerance"),
            "tolerance =",
        ),
        (
            "a dynamic mesh",
            motion_text(0.2, &format!("mass = 0.2\n{}", implicit("piston")), ""),
            "motions.piston.coupling.scheme".into(),
            "scheme =",
        ),
        (
            "a rotating frame",
            format!("{FRAME}{}", implicit("m")),
            "motions.m.coupling.scheme".into(),
            "scheme =",
        ),
        (
            "a motion nothing names",
            rotor(
                false,
                &format!(
                    "[motions.wheel]\nkind = \"solved\"\naxis = [1.0, 0.0, 0.0]\ninertia = 2.0\n{}",
                    implicit("wheel")
                ),
            ),
            "motions.wheel.coupling.scheme".into(),
            "scheme =",
        ),
    ];
    assert_eq!(rows.len(), 9);
    for (what, text, path, marker) in &rows {
        refused(&format!("C4 {what}"), text, path, marker);
    }
}

#[test]
fn c5_the_new_keys_are_absent_until_written() {
    let text = rotor(false, "[motions.rotor.coupling]\nscheme = \"explicit\"\n");
    let data = Case::parse_toml(&text).unwrap().tree.to_json();
    let m = &data["motions"]["rotor"];
    println!("C5: {m}");
    let names = |v: &Value| v.as_object().unwrap().keys().cloned().collect::<Vec<String>>();
    assert!(m.get("mass").is_none(), "C5");
    assert_eq!(names(&m["coupling"]), ["scheme"], "C5");
    let mut initial = names(&m["initial"]);
    initial.sort();
    assert_eq!(initial, ["angle", "angular_velocity"], "C5");
}

// ---- D: the report of a random response ----

/// FNV-1a, as in `solid_case_nl_transient_f1142.rs`.
fn fnv(bytes: impl IntoIterator<Item = u8>) -> u64 {
    bytes.into_iter().fold(0xcbf2_9ce4_8422_2325, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

#[test]
fn d1_d3_the_response_is_added_and_nothing_else_changes() {
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/solid_cases_si/random_bar_force.toml");
    let dir = std::env::temp_dir().join(format!("rcfd-f1306-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let run = run_solid_case_any(&file, Some(&dir)).unwrap_or_else(|e| panic!("{e:?}"));
    let written: Value = serde_json::from_str(&std::fs::read_to_string(dir.join("report.json")).unwrap()).unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    let CaseRun::Part2(run) = run else {
        panic!("not a run of ADR 0872")
    };
    let Part2Outcome::Random { response, .. } = &run.outcome else {
        panic!("not a random response")
    };
    assert_eq!(written, run.report, "D: the written report");
    let rows = written["response"].as_array().expect("D: no response").clone();
    let mut bad = usize::from(rows.is_empty() || rows.len() != response.moments.len());
    for (r, m) in rows.iter().zip(&response.moments) {
        let rate = m.zero_crossing_rate().ok();
        for (key, want) in [("m0", Some(m.m0)), ("rms", Some(m.rms())), ("zero_crossing_rate", rate)] {
            bad += usize::from(r[key].as_f64().map(f64::to_bits) != want.map(f64::to_bits));
        }
        assert!(r["node"].is_u64() && r["component"].is_u64(), "D3: {r}");
    }
    println!(
        "D3: {} rows, {bad} numbers differ (limit 0), the first {}",
        rows.len(),
        rows[0]
    );
    assert_eq!(bad, 0, "D3");
    let mut rest = run.report.clone();
    let m = rest.as_object_mut().unwrap();
    m.remove("outputs");
    m.remove("response");
    let digest = fnv(serde_json::to_string(&rest).unwrap().into_bytes());
    println!("D1: {digest:#018x} without response (limit 0x880c51064d8a2a52)");
    assert_eq!(digest, 0x880c_5106_4d8a_2a52, "D1");
}
