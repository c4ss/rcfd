//! F-1336 (ADR 1410): a case whose moving step diverges ends as it did before `step_explicit` made an error of it. Checks K1
//! (state, exit code, steps, reason; the service's own run), K2 (the monitors, without a row for the failed step) and B1
//! (untripped runs). The limits are those registered in ADR 1410 before this code ran. With `RCFD_F1336_DUMP` set to a file the
//! table is written there too, so that it can be compared byte for byte with the one of the program before.

use rcfd_api::case::Case;
use rcfd_api::runctl::{self, RunOptions, RunOutcome};
use rcfd_api::service::{Service, ServiceConfig};
use rcfd_api::sim::Simulation;
use rcfd_fv::fsi::Relaxation;
use rcfd_fv::motion_coupling::RotationCoupling;
use rcfd_fv::pimple::PimpleSettings;
use serde_json::{json, Value};
use std::fmt::Write as _;
use std::sync::Mutex;

/// The solver keys that every case shares; `@EXTRA@` takes the keys of the check.
const SOLVER: &str = "convection = \"central\"
momentum_rel_tol = 1e-13
pressure_rel_tol = 1e-13
pressure_abs_tol = 1e-16
momentum_max_iter = 5000
pressure_max_iter = 5000
dt = 0.005
end_time = 10.0
@EXTRA@
";

fn walls(names: &[&str], kind: &str) -> String {
    names.iter().fold(String::new(), |mut t, n| {
        writeln!(t, "[boundaries.{n}]\nvelocity = \"{kind}\"").unwrap();
        t
    })
}

const ANNULUS: &str = "generator = \"annulus_3d_cylindrical_interface\"\nnx = 48\nnx_right = 40";
const SECTOR: &str =
    "generator = \"annulus_3d_sector_cylindrical_interface\"\nnx = 24\nnx_right = 20\nsector_angle = 60.0";

/// The rotor-stator pair with `sliding` under `[mesh.sliding]` and `tables` at the end.
fn turning(mesh: &str, sliding: &str, tables: &str) -> String {
    format!(
        "[mesh]\n{mesh}\nny = 6\nny_right = 6\nnz = 1\nnz_right = 1\nr_in = 1.0\nr_interface = 1.5\nr_out = 2.0\nlz = 0.1\n
[mesh.sliding]\n{sliding}\n[physics]\nnu = 0.01\n
[initial]\nvelocity_expression_x = \"-0.2 [1/s] * y\"\nvelocity_expression_y = \"0.2 [1/s] * x\"\n
{}{}[solver]\nalgorithm = \"piso\"\nnon_orthogonal_correctors = 6\n{SOLVER}{tables}",
        walls(&["inner", "outer"], "fixed"),
        walls(&["zmin", "zmax"], "symmetry"),
    )
}

fn planar() -> String {
    format!(
        "[mesh]\ngenerator = \"box_2d\"\nnx = 20\nny = 16\nlx = 1.0\nly = 1.0\nperiodic_x = true\n
[mesh.sliding]\nrotor_walls = \"rotating\"\n\n[mesh.sliding.planar]\nslide_velocity = 1.0\nstator_nx = 16\n
[physics]\nnu = 0.1\n\n[initial]\nvelocity_expression_x = \"1 [m/s] * y / 1 [m]\"\n
{}[solver]\nalgorithm = \"piso\"\nnon_orthogonal_correctors = 6\n{SOLVER}",
        walls(&["ymin", "ymax"], "fixed"),
    )
}

const SOLVED: &str = "\n[motions.rotor]\nregion = \"rotor\"\naxis = [0.0, 0.0, 1.0]\nkind = \"solved\"\ninertia = 1.0\n
[motions.rotor.initial]\nangular_velocity = 1.0\n";

const DEFORMING: &str = "\n[dynamic_mesh]\nenabled = true\ndeformation = \"smoothing\"\nmoving_patches = [\"inner\"]\n
[dynamic_mesh.wall_displacement]\nx = \"0.02 [m/s] * t * x / 1 [m]\"\ny = \"0.02 [m/s] * t * y / 1 [m]\"\nz = \"0 [m]\"\n";

/// The box with a moving end `moving` and an open end `open`, and the keys `dm` of its dynamic mesh.
fn piston(three: bool, moving: &str, open: &str, dm: &str) -> String {
    let (mesh, sides): (_, &[&str]) = if three {
        (
            "generator = \"box_3d\"\nnx = 20\nny = 2\nnz = 2\nlx = 1.0\nly = 0.2\nlz = 0.2",
            &["ymin", "ymax", "zmin", "zmax"],
        )
    } else {
        (
            "generator = \"box_2d\"\nnx = 20\nny = 2\nlx = 1.0\nly = 0.2",
            &["ymin", "ymax"],
        )
    };
    format!(
        "[mesh]\n{mesh}\n[physics]\nnu = 0.01\nrho = 1.0\ngravity = [5.0, 0.0, 0.0]\n{}
[boundaries.{open}]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\npressure_value = 0.0\n{}
[solver]\nalgorithm = \"piso\"\n{SOLVER}\n[dynamic_mesh]\nenabled = true\nmoving_patches = [\"{moving}\"]\n{dm}\n",
        walls(&[moving], "fixed"),
        walls(sides, "zero_gradient"),
    )
}

fn body(coupling: &str) -> String {
    piston(
        false,
        "xmin",
        "xmax",
        &format!(
            "motion = \"six_dof\"\nfixed_patches = [\"xmax\"]\ndeformation = \"smoothing\"\n[dynamic_mesh.six_dof]\nmass = 0.2\n\
             inertia = [1.0, 1.0, 1.0]\ntranslation_locked = [false, true, true]\ngravity = true\n{coupling}"
        ),
    )
}

/// The piston as a solved motion of `[motions]` on a spring.
fn region(coupling: &str) -> String {
    piston(
        false,
        "xmin",
        "xmax",
        &format!(
            "fixed_patches = [\"xmax\"]\ndeformation = \"smoothing\"\nregion_motion = \"piston\"\n{coupling}\n
[motions.piston]\nkind = \"solved\"\ndofs = [\"translation\"]\naxis = [1.0, 0.0, 0.0]\norigin = [0.01, 0.0, 0.0]\ninertia = 0.2\n
[connectors.push]\ntype = \"constant\"\na = \"piston.translation\"\nvalue = 1.0\n"
        ),
    )
}

/// Every moving kind of a case, and two that do not call the moving steps.
fn cases() -> Vec<(&'static str, String)> {
    let constant = "angular_velocity = 1.0\nrotor_walls = \"rotating\"\n";
    let strong = "scheme = \"strong\"\nadded_mass = 0.2\n";
    let overset = format!(
        "[mesh]\ngenerator = \"box_2d\"\nnx = 80\nny = 40\nlx = 4.0\nly = 2.0\n
[mesh.overset]\nn_theta = 48\nn_r = 14\nr_in = 0.25\nr_out = 0.6\nhole_radius = 0.4\ncentre = [1.5, 1.0, 0.0]\n\
velocity = [0.5, 0.0, 0.0]\nangular_velocity = 1.0\n
[physics]\nnu = 0.01\n\n[initial]\nvelocity = [1.0, 0.0, 0.0]\n
[boundaries.xmin]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\n
[boundaries.ymin]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\n
[boundaries.ymax]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\n
[boundaries.xmax]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\npressure_value = 0.0\n
{}{}[solver]\nalgorithm = \"piso\"\n{SOLVER}",
        walls(&["c_cylinder"], "fixed"),
        walls(&["c_farfield"], "zero_gradient"),
    );
    let layered = piston(
        true,
        "xmax",
        "xmin",
        "deformation = \"layering\"\ndisplacement_expression_x = \"-1 [m/s^2] * t^2\"",
    )
    .replace("[physics]", "[mesh.box_3d]\nsection = \"rectangles\"\n[physics]");
    let fixed = piston(false, "xmin", "xmax", "")
        .replace("[dynamic_mesh]\nenabled = true\nmoving_patches = [\"xmin\"]\n", "")
        .replace(
            "[boundaries.xmin]\nvelocity = \"fixed\"",
            "[boundaries.xmin]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]",
        );
    vec![
        ("annulus", turning(ANNULUS, constant, "")),
        ("sector", turning(SECTOR, constant, "")),
        ("planar", planar()),
        ("deforming", turning(ANNULUS, constant, DEFORMING)),
        ("solved", turning(ANNULUS, "motion = \"rotor\"\n", SOLVED)),
        ("implicit", turning(ANNULUS, "motion = \"rotor\"\n", SOLVED)),
        (
            "prescribed",
            piston(
                false,
                "xmin",
                "xmax",
                "fixed_patches = [\"xmax\"]\ndeformation = \"smoothing\"\ndisplacement_expression_x = \"1 [m/s^2] * t^2\"",
            ),
        ),
        ("layered", layered),
        ("body", body("")),
        (
            "strong body",
            body(&format!("[dynamic_mesh.six_dof.coupling]\n{strong}at_cap = \"continue\"\n")),
        ),
        ("region", region("")),
        ("strong region", region(&format!("[dynamic_mesh.region_coupling]\n{strong}"))),
        ("overset", overset),
        ("fixed mesh", fixed),
    ]
}

fn simulation(name: &str, text: &str, extra: &str) -> Simulation {
    let text = text.replace("@EXTRA@", extra);
    let c = Case::parse_toml(&text).unwrap_or_else(|e| panic!("{name}: {e:?}\n{text}"));
    let mut s = Simulation::new(&c).unwrap_or_else(|e| panic!("{name}: {e:?}\n{text}"));
    if name == "implicit" {
        s.set_rotation_coupling(Some(RotationCoupling {
            relaxation: Relaxation::Aitken { initial: 0.8, max: 2.0 },
            tolerance: 1e-8,
            torque_scale: 0.0,
            max_iterations: 20,
        }))
        .unwrap();
    }
    s
}

fn drive(s: &Mutex<Simulation>, steps: u64) -> RunOutcome {
    let opts = RunOptions {
        max_steps: Some(steps as _),
        ..RunOptions::default()
    };
    runctl::drive(s, &opts, &|| false, &mut |_| {})
}

/// FNV-1a 64 of the bits of `xs`.
fn hash<'a>(xs: impl IntoIterator<Item = &'a f64>) -> u64 {
    xs.into_iter()
        .flat_map(|x| x.to_bits().to_le_bytes())
        .fold(0xcbf2_9ce4_8422_2325, |h, b| {
            (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3)
        })
}

/// The monitors that a moving join writes for each of its steps: no row for a step that did not happen (ADR 1410 D6).
const JOIN: [&str; 8] = [
    "sliding_angle",
    "sliding_offset",
    "sliding_interface_flux",
    "sliding_gcl",
    "sliding_non_orthogonality",
    "sliding_image",
    "sliding_flux_residual",
    "sliding_k_flux",
];

/// The fields, the mesh and the monitors by hash, one line each.
fn state(s: &Simulation) -> String {
    let mut out = String::new();
    for f in ["ux", "uy", "uz", "p"] {
        writeln!(out, "  field {f} {:016x}", hash(&s.field(f).unwrap())).unwrap();
    }
    writeln!(out, "  flux {:016x}", hash(s.flux())).unwrap();
    writeln!(out, "  points {:016x}", hash(s.geom.mesh.points().iter().flatten())).unwrap();
    for n in s.monitors.names() {
        let m = s.monitors.get(n).unwrap();
        writeln!(
            out,
            "  monitor {n} {} {:016x} {:016x}",
            m.x.len(),
            hash(&m.x),
            hash(&m.y)
        )
        .unwrap();
    }
    for h in s.motion_histories() {
        writeln!(out, "  history {} {} {:016x}", h.name, h.time.len(), hash(&h.angle)).unwrap();
    }
    out
}

fn dump(what: &str, text: &str) {
    println!("{text}");
    if let Ok(dir) = std::env::var("RCFD_F1336_DUMP") {
        std::fs::write(format!("{dir}/{what}.txt"), text).unwrap();
    }
}

/// Whether the case ends by the guard's message, `how` it tripped and at `step`.
fn guarded(name: &str, out: &RunOutcome, how: &str, step: usize) {
    assert_eq!((out.state, out.exit_code), ("diverged", 6), "{name}: {}", out.reason);
    assert!(
        out.reason.starts_with(how) && out.reason.contains(&format!("at step {step}")),
        "{name}: {}",
        out.reason
    );
}

const COURANT: &str = "PIMPLE divergence guard: maximum Courant number is ";

/// Two steps of every case, then `spoil`, then the driver; the table goes to the file `what`.
fn spoiled(what: &str, spoil: fn(&mut PimpleSettings)) -> Vec<(&'static str, RunOutcome, Simulation)> {
    let (mut table, mut runs) = (String::new(), Vec::new());
    for (name, text) in cases() {
        let mut s = simulation(name, &text, "");
        for _ in 0..2 {
            s.step();
            assert_eq!(s.failure(), None, "{name}");
        }
        spoil(&mut s.pimple_solver_mut().unwrap().settings);
        let s = Mutex::new(s);
        let out = drive(&s, 5);
        let s = s.into_inner().unwrap();
        writeln!(
            table,
            "{name}: {} {} steps {} \"{}\"\n{}",
            out.state,
            out.exit_code,
            out.iterations,
            out.reason,
            state(&s)
        )
        .unwrap();
        runs.push((name, out, s));
    }
    dump(what, &table);
    runs
}

/// No row of the join and of the motion's history for the step that did not happen.
fn no_row_of_the_third_step(name: &str, s: &Simulation) {
    for m in JOIN {
        if let Some(m) = s.monitors.get(m) {
            assert_eq!(m.x.len(), 2, "{name}: a row for the step that did not happen");
        }
    }
    for h in s.motion_histories() {
        assert_eq!(h.time.len(), 3, "{name}: the start and two steps");
    }
}

/// Two steps, then a Courant limit that the third exceeds. The overset library has settings of its own and goes on.
#[test]
fn k1_k2_a_trip_at_the_third_step_ends_the_case_with_the_guards_message() {
    for (name, out, s) in spoiled("trip", |st| st.divergence_courant_limit = 1e-30) {
        if name == "overset" {
            assert_eq!(out.exit_code, 0, "{name}: {}", out.reason);
            continue;
        }
        guarded(name, &out, COURANT, 3);
        no_row_of_the_third_step(name, &s);
    }
}

/// Two steps, then a flow that is not finite: the coupled steps say so themselves, as before.
#[test]
fn k1_k2_a_third_step_that_is_not_finite() {
    for (name, out, s) in spoiled("not_finite", |st| st.nu = f64::NAN) {
        match name {
            "overset" => {}
            "implicit" | "strong body" | "strong region" => {
                assert_eq!((out.state, out.exit_code), ("diverged", 6), "{name}: {}", out.reason);
                assert!(
                    out.reason.contains("step 3") && out.reason.contains("finite"),
                    "{name}: {}",
                    out.reason
                );
                no_row_of_the_third_step(name, &s);
            }
            _ => {
                guarded(name, &out, "PIMPLE divergence guard: ", 3);
                assert!(out.reason.contains("(not finite)"), "{name}: {}", out.reason);
                no_row_of_the_third_step(name, &s);
            }
        }
    }
}

/// The exception named in ADR 1410: a step that reaches the coupling's cap with `at_cap = "stop"` and whose kept iterate has
/// diverged. The state and the exit code were these before; the cap's message stood over the guard's.
#[test]
fn k1_the_guards_message_comes_before_that_of_the_cap() {
    let text = body(
        "[dynamic_mesh.six_dof.coupling]\nscheme = \"strong\"\nadded_mass = 0.2\nat_cap = \"stop\"\nmax_iterations = 2\n",
    );
    let s = Mutex::new(simulation("stop", &text, "divergence_courant_limit = 1e-30"));
    let out = drive(&s, 5);
    dump(
        "stop",
        &format!(
            "{} {} steps {} \"{}\"\n",
            out.state, out.exit_code, out.iterations, out.reason
        ),
    );
    guarded("stop", &out, COURANT, 1);
}

/// The refusal before a step does any work: the fields are finite and the coupled steps meet their test at once.
#[test]
fn k1_the_lag_refusal_ends_the_case_as_before() {
    let mut table = String::new();
    for (name, text) in cases() {
        let extra = "n_correctors = 1\npressure_lag_check = \"raise\"";
        let text = text
            .replace("nu = 0.01", "nu = 5.0")
            .replace("nu = 0.1\n", "nu = 5.0\n");
        let s = Mutex::new(simulation(name, &text, extra));
        let out = drive(&s, 5);
        writeln!(
            table,
            "{name}: {} {} steps {} \"{}\"",
            out.state, out.exit_code, out.iterations, out.reason
        )
        .unwrap();
        if name != "overset" {
            guarded(name, &out, "PIMPLE pressure-lag check", 1);
        }
    }
    dump("lag", &table);
}

/// The background run of the service: its last event, its state and what the status says.
#[test]
fn k1_the_service_says_what_it_said() {
    let mut table = String::new();
    for (name, text) in cases() {
        let svc = Service::new(ServiceConfig::default());
        let text = text.replace("@EXTRA@", "divergence_courant_limit = 1e-30");
        let id = svc.call("session.create", &json!({"toml": text})).unwrap()["session"].clone();
        svc.call("run.start", &json!({"session": id})).unwrap();
        let mut done = svc
            .call("run.wait", &json!({"session": id, "timeout_ms": 60000}))
            .unwrap();
        for key in ["session", "elapsed_s", "wall_s", "uptime_s"] {
            done.as_object_mut().unwrap().remove(key);
        }
        writeln!(table, "{name}: {done}").unwrap();
        let _: Value = done;
        svc.shutdown();
    }
    dump("service", &table);
}

#[test]
fn b1_runs_that_do_not_diverge() {
    let mut table = String::new();
    for (name, text) in cases() {
        let s = Mutex::new(simulation(name, &text, ""));
        let out = drive(&s, 4);
        let s = s.into_inner().unwrap();
        writeln!(
            table,
            "{name}: {} {} steps {}\n{}",
            out.state,
            out.exit_code,
            out.iterations,
            state(&s)
        )
        .unwrap();
        assert_eq!(s.failure(), None, "{name}");
    }
    dump("whole", &table);
}
