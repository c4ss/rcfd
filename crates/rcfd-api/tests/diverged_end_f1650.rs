//! F-1650 (ADR 1731): a run whose last step failed ends as `diverged` with exit code 6, whatever its solver is and also where the
//! residuals of velocity and pressure are finite. Checks A to H, with the limits registered in ADR 1731 before this file existed.
//! The cases are made here, so `rules_w19c` E2 does not evaluate them.

use rcfd_api::case::Case;
use rcfd_api::runctl::{self, RunOptions, RunOutcome};
use rcfd_api::service::{Service, ServiceConfig};
use rcfd_api::sim::Simulation;
use serde_json::{json, Value};
use std::cell::Cell;
use std::collections::BTreeMap;
use std::f64::consts::TAU;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

/// An own folder below the temporary one, removed at the end of the test.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("rcfd-f1650-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A closed drum of 5 cm radius and length, of `3 * 12 * 5 * 3` tetrahedra (prisms cut by the lowest point number) whose inner
/// points are moved by up to 2.5 mm by a generator of its own, in the Gmsh format 2.2.
fn drum(path: &Path, seed: u64) {
    const N: usize = 12;
    const RINGS: usize = 3;
    const LAYERS: usize = 3;
    const SIZE: f64 = 0.05;
    let plane = 1 + RINGS * N;
    let mut state = seed * 2_654_435_761 % (1 << 32);
    let mut random = || {
        state = (1_664_525 * state + 1_013_904_223) % (1 << 32);
        2.0 * (state as f64 / (1u64 << 32) as f64) - 1.0
    };
    let mut points: Vec<[f64; 3]> = Vec::new();
    for k in 0..=LAYERS {
        let z = SIZE * k as f64 / LAYERS as f64;
        points.push([0.0, 0.0, z]);
        for ring in 1..=RINGS {
            let r = SIZE * ring as f64 / RINGS as f64;
            points.extend((0..N).map(|i| {
                let a = TAU * i as f64 / N as f64;
                [r * a.cos(), r * a.sin(), z]
            }));
        }
    }
    for p in &mut points {
        if p[0].hypot(p[1]) < 0.99 * SIZE && p[2] > 0.0 && p[2] < SIZE - 1e-9 {
            p.iter_mut().for_each(|x| *x += 2.5e-3 * random());
        }
    }
    let id = |ring: usize, i: usize| if ring == 0 { 0 } else { 1 + (ring - 1) * N + i % N };
    let mut triangles: Vec<[usize; 3]> = (0..N).map(|i| [0, id(1, i), id(1, i + 1)]).collect();
    for r in 1..RINGS {
        for i in 0..N {
            let (a, b, c, d) = (id(r, i), id(r + 1, i), id(r + 1, i + 1), id(r, i + 1));
            triangles.extend([[a, b, c], [a, c, d]]);
        }
    }
    let mut cells: Vec<[usize; 4]> = Vec::new();
    for k in 0..LAYERS {
        for t in &triangles {
            let mut t = *t;
            t.sort_unstable();
            let [a, b, c] = t.map(|v| k * plane + v);
            let up = |v: usize| v + plane;
            for q in [[a, b, c, up(c)], [a, b, up(b), up(c)], [a, up(a), up(b), up(c)]] {
                let e = [1, 2, 3].map(|i| [0, 1, 2].map(|d| points[q[i]][d] - points[q[0]][d]));
                let det = e[0][0] * (e[1][1] * e[2][2] - e[1][2] * e[2][1])
                    - e[0][1] * (e[1][0] * e[2][2] - e[1][2] * e[2][0])
                    + e[0][2] * (e[1][0] * e[2][1] - e[1][1] * e[2][0]);
                cells.push(if det > 0.0 { q } else { [q[0], q[2], q[1], q[3]] });
            }
        }
    }
    let mut faces: BTreeMap<[usize; 3], Vec<[usize; 3]>> = BTreeMap::new();
    for q in &cells {
        for f in [[0, 2, 1], [0, 1, 3], [1, 2, 3], [0, 3, 2]] {
            let face = f.map(|i| q[i]);
            let mut key = face;
            key.sort_unstable();
            faces.entry(key).or_default().push(face);
        }
    }
    let outer: Vec<_> = faces.values().filter(|f| f.len() == 1).map(|f| f[0]).collect();
    let mut o = String::from(
        "$MeshFormat\n2.2 0 8\n$EndMeshFormat\n$PhysicalNames\n4\n2 1 \"side\"\n2 2 \"bottom\"\n2 3 \"top\"\n3 4 \"gas\"\n\
         $EndPhysicalNames\n$Nodes\n",
    );
    writeln!(o, "{}", points.len()).unwrap();
    for (i, p) in points.iter().enumerate() {
        writeln!(o, "{} {:?} {:?} {:?}", i + 1, p[0], p[1], p[2]).unwrap();
    }
    writeln!(o, "$EndNodes\n$Elements\n{}", outer.len() + cells.len()).unwrap();
    for (i, f) in outer.iter().enumerate() {
        let z = f.map(|v| points[v][2]);
        let tag = if z.iter().all(|&z| z < 1e-12) {
            2
        } else if z.iter().all(|&z| z > SIZE - 1e-12) {
            3
        } else {
            1
        };
        writeln!(o, "{} 2 2 {tag} {tag} {} {} {}", i + 1, f[0] + 1, f[1] + 1, f[2] + 1).unwrap();
    }
    for (i, q) in cells.iter().enumerate() {
        let n = outer.len() + i + 1;
        writeln!(o, "{n} 4 2 4 4 {} {} {} {}", q[0] + 1, q[1] + 1, q[2] + 1, q[3] + 1).unwrap();
    }
    o.push_str("$EndElements\n");
    std::fs::write(path, o).unwrap();
}

/// Compressible gas in the drum `mesh`, started at `speed` times (1, 0.3, 0.5).
fn gas(mesh: &Path, speed: f64, solver: &str) -> String {
    // the inner iterations belong to a run in time
    let inner = if solver.contains("pimple") {
        "inner_iterations = 30\ninner_tolerance = 1e-9\n"
    } else {
        ""
    };
    let file = mesh.to_string_lossy().replace('\\', "/");
    format!(
        r#"[mesh]
source = "file"
file = "{file}"
[fluid]
density = "ideal_gas"
gas_constant = 287.0
gamma = 1.4
viscosity = 1.8e-5
mode = "compressible"
reference_pressure = 1e5
{inner}[energy]
enabled = true
relax = 1.0
[initial]
temperature = 300.0
pressure = 1e5
velocity = [{speed:?}, {:?}, {:?}]
[boundaries.side]
velocity = "symmetry"
[boundaries.bottom]
velocity = "symmetry"
[boundaries.top]
velocity = "symmetry"
[solver]
alpha_u = 0.9
momentum_rel_tol = 1e-10
momentum_max_iter = 2000
pressure_rel_tol = 1e-10
pressure_max_iter = 20000
{solver}"#,
        0.3 * speed,
        0.5 * speed
    )
}

const IN_TIME: &str = "algorithm = \"piso\"\ndt = 0.05\nend_time = 0.3\n";
const STEADY: &str = "algorithm = \"simplec\"\nmax_iterations = 30\ntolerance_u = 1e-1\ntolerance_p = 1e-1\n";

/// The lid-driven cavity with the lines `scalar` for a passive scalar `s`.
fn cavity(solver: &str, scalar: &str) -> String {
    format!(
        r#"[mesh]
generator = "cavity_2d"
nx = 12
ny = 12
[physics]
nu = 0.01
[scalars.s]
{scalar}
[boundaries.lid]
velocity = "fixed"
velocity_value = [1.0, 0.0, 0.0]
[boundaries.walls]
velocity = "fixed"
[solver]
convection = "upwind"
{solver}"#
    )
}

/// A value that overflows in most cells.
const ALGEBRAIC: &str = "equation = \"algebraic\"\nexpression = \"exp(1e4*(x/1 [m]+0.5))\"";
/// A source that overflows; the field stays finite and its residual is not a number.
const SOURCE: &str = "source_expression = \"exp(1e4*(x/1 [m]+0.5))\"\ndiffusivity = 0.01";
/// A scalar that is well.
const WELL: &str = "source = 1.0\ndiffusivity = 0.01\n[scalars.s.boundaries.lid]\ntype = \"fixed\"\nvalue = 0.0";

struct Run {
    out: RunOutcome,
    finish: Value,
    /// The last residuals of velocity and pressure.
    res: [f64; 2],
    /// The last value of the monitor of the residual of the temperature, if there is one.
    res_t: Option<f64>,
}

fn drive(text: &str, opts: &RunOptions, stop: &dyn Fn() -> bool) -> Run {
    let case = Case::parse_toml(text).unwrap_or_else(|e| panic!("{e:?}"));
    let sim = Mutex::new(Simulation::new(&case).unwrap_or_else(|e| panic!("{e:?}")));
    let mut finish = Value::Null;
    let out = runctl::drive(&sim, opts, stop, &mut |e| {
        if e["event"] == "finish" {
            finish = e.clone();
        }
    });
    let g = sim.lock().unwrap();
    let last = |name: &str| g.monitors.get(name).and_then(|s| s.y.last().copied());
    Run {
        out,
        finish,
        res: ["res_u", "res_p"].map(|n| last(n).unwrap()),
        res_t: last("res_T"),
    }
}

fn run(text: &str) -> Run {
    drive(text, &RunOptions::default(), &|| false)
}

/// The run is diverged in every member that says how it ended (checks A to F).
fn diverged(r: &Run) {
    let f = &r.finish;
    assert_eq!((r.out.state, r.out.exit_code), ("diverged", 6), "{}", r.out.reason);
    assert_eq!(
        (&f["state"], &f["exit_code"], &f["ok"]),
        (&json!("diverged"), &json!(6), &json!(false)),
        "{f}"
    );
    assert_eq!(f["divergence"]["kind"], "non_finite", "{f}");
}

/// Runs twelve drums and gives how many ended by a failure of the solver and how many of these had finite residuals.
fn drums(name: &str, speed: f64, solver: &str) -> (usize, usize) {
    let dir = Folder::new(name);
    let (mut failed, mut silent) = (0, 0);
    for seed in 1..=12 {
        let mesh = dir.0.join(format!("drum{seed}.msh"));
        drum(&mesh, seed);
        let r = run(&gas(&mesh, speed, solver));
        let finite = r.res.iter().all(|x| x.is_finite());
        println!(
            "drum {seed}: {} {}, residuals {:?} {:?}: {}",
            r.out.state, r.out.exit_code, r.res, r.res_t, r.out.reason
        );
        let broken = r.out.reason.contains("diverged") || r.res_t.is_some_and(|x| !x.is_finite());
        if broken || !finite {
            diverged(&r);
            assert!(
                r.out.reason.contains("variable-density solver diverged"),
                "{}",
                r.out.reason
            );
            failed += 1;
            silent += usize::from(finite);
        }
    }
    (failed, silent)
}

#[test]
fn a_a_gas_in_time_that_diverged_ends_as_diverged() {
    let solver =
        "alpha_p = 1.0\nalgorithm = \"pimple\"\ntime_scheme = \"euler\"\ndt = 1.5625e-4\nend_time = 3.125e-3\n";
    let (failed, silent) = drums("a", 600.0, solver);
    println!("A: {failed} of 12 failed, {silent} with finite residuals");
    assert!(silent >= 1, "no drum shows the fault: {failed}, {silent}");
}

#[test]
fn b_a_steady_gas_that_diverged_ends_as_diverged() {
    let solver = "alpha_p = 0.9\nalgorithm = \"simple\"\nmax_iterations = 60\n";
    let (failed, silent) = drums("b", 10.0, solver);
    println!("B: {failed} of 12 failed, {silent} with finite residuals");
    assert!(silent >= 1, "no drum shows the fault: {failed}, {silent}");
}

#[test]
fn c_a_scalar_that_is_not_finite_ends_the_run_as_diverged() {
    for solver in [IN_TIME, STEADY] {
        for scalar in [ALGEBRAIC, SOURCE] {
            let r = run(&cavity(solver, scalar));
            println!("C: {:?} {}", r.res, r.out.reason);
            diverged(&r);
            assert!(r.out.reason.contains("scalar s is not finite"), "{}", r.out.reason);
            assert!(r.res.iter().all(|x| x.is_finite()), "{:?}", r.res);
        }
    }
}

#[test]
fn d_a_limit_at_the_same_step_does_not_hide_it() {
    let text = cavity(IN_TIME, ALGEBRAIC);
    let steps = run(&text).out.iterations;
    let dir = Folder::new("d");
    let restart = dir.0.join("restart.bin");
    let opts = RunOptions {
        max_steps: Some(steps),
        checkpoint: Some(restart.clone()),
        checkpoint_every: 1,
        ..RunOptions::default()
    };
    diverged(&drive(&text, &opts, &|| false));
    let asked = Cell::new(0);
    let stop = || {
        asked.set(asked.get() + 1);
        asked.get() > steps
    };
    let opts = RunOptions {
        max_steps: None,
        ..opts
    };
    diverged(&drive(&text, &opts, &stop));
    if steps == 1 {
        assert!(!restart.exists(), "a restart file of the broken state");
    }
}

#[test]
fn e_every_other_solver_gives_its_own_message() {
    let water = r#"[mesh]
generator = "box_2d"
nx = 10
ny = 20
lx = 0.5
ly = 1.0
[physics]
gravity = [0.0, -9.81, 0.0]
[multiphase]
enabled = true
density_1 = 1000.0
density_2 = 1.0
viscosity_1 = 1.0e-3
viscosity_2 = 1.8e-5
[multiphase.initial]
shape = "box"
box_min = [-1.0, -1.0, -1.0]
box_max = [0.2, 0.6, 1.0]
[solver]
algorithm = "piso"
convection = "central"
n_correctors = 1
dt = 1e4
end_time = 1e6
[boundaries.xmin]
velocity = "fixed"
[boundaries.xmax]
velocity = "fixed"
[boundaries.ymin]
velocity = "fixed"
[boundaries.ymax]
velocity = "fixed"
"#;
    // two streams that part at a Mach number of some thousand
    let jet = r#"[mesh]
generator = "box_2d"
nx = 40
ny = 4
lx = 1.0
ly = 0.1
[compressible]
reconstruction = "tvd_van_leer"
cfl = 1.0
[compressible.initial]
mode = "riemann"
split_position = 0.5
[compressible.initial.left]
density = 1.0
pressure = 1e-6
velocity = [-20.0, 0.0, 0.0]
[compressible.initial.right]
density = 1.0
pressure = 1e-6
velocity = [20.0, 0.0, 0.0]
[solver]
algorithm = "compressible"
end_time = 0.5
"#;
    for text in [water, jet] {
        let r = run(text);
        println!("E: {}", r.out.reason);
        diverged(&r);
        assert_ne!(r.out.reason, "residuals are not finite");
    }
}

fn call(svc: &Arc<Service>, method: &str, p: Value) -> Value {
    svc.call(method, &p).unwrap_or_else(|e| panic!("{method}: {e:?}"))
}

#[test]
fn g_the_service_says_the_same() {
    let text = cavity(IN_TIME, ALGEBRAIC);
    let reason = run(&text).out.reason;
    let svc = Service::new(ServiceConfig::default());
    for how in ["run.start", "run.step", "run.headless"] {
        let s = call(&svc, "session.create", json!({ "toml": text }))["session"].clone();
        let r = match how {
            "run.start" => {
                call(&svc, how, json!({ "session": s }));
                call(&svc, "run.wait", json!({"session": s, "timeout_ms": 120_000}))
            }
            "run.step" => call(&svc, how, json!({"session": s, "count": 9})),
            _ => call(&svc, how, json!({ "session": s }))["status"].clone(),
        };
        assert_eq!(
            (&r["state"], &r["diverged"], &r["error"]),
            (&json!("failed"), &json!(true), &json!(reason)),
            "{how}: {r}"
        );
    }
}

#[test]
fn h_a_run_that_ends_well_keeps_its_end() {
    let one = RunOptions {
        max_steps: Some(1),
        ..RunOptions::default()
    };
    for (solver, opts, state) in [
        (IN_TIME, RunOptions::default(), "finished"),
        (STEADY, RunOptions::default(), "converged"),
        (IN_TIME, one, "step_limit"),
    ] {
        let r = drive(&cavity(solver, WELL), &opts, &|| false);
        assert_eq!((r.out.state, r.out.exit_code), (state, 0), "{}", r.out.reason);
        assert_eq!(r.finish["divergence"], Value::Null, "{}", r.finish);
    }
}
