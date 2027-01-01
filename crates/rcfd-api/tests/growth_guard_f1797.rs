//! F-1797 (ADR 1853): a carried quantity that grows from sweep to sweep. Checks A1 to D2 with the limits registered in ADR 1853
//! before this file existed, and with its amendments (A4b, A5b, B5 for A4, A5, B1 and B2; B7); B4 and B6 are unit tests of `growth_guard.rs`. The cases are made here, so `rules_w19c` E2 does not
//! evaluate them.

use rcfd_api::case::Case;
use rcfd_api::runctl::{self, RunOptions, RunOutcome};
use rcfd_api::sim::Simulation;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// An own folder below the temporary one, removed at the end of the test.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("rcfd-f1797-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A box pressed flat: 5 x 5 x 5 bricks of six tetrahedra each, height `1/press`, inner points moved by up to `shift` of a brick by
/// a generator of its own.
struct Pressed {
    press: f64,
    shift: f64,
    seed: u64,
    degrees: f64,
}

/// Steepest face 82 degrees. With a diffusivity that changes 1 : 100 the eigenvalues of a sweep are -1.37 to 0.88.
const STEEP: Pressed = Pressed {
    press: 6.59,
    shift: 0.2,
    seed: 31,
    degrees: 82.0,
};
/// The same with 1 : 1000 has an eigenvalue of 1.99, which no relaxation cures.
const HARD: Pressed = Pressed {
    press: 5.83,
    shift: 0.2,
    seed: 5,
    degrees: 82.0,
};
/// Even diffusivity: -1.056.
const STEEPEST: Pressed = Pressed {
    press: 9.9,
    shift: 0.2,
    seed: 13,
    degrees: 84.9,
};
/// With 1 : 100: -0.71 to 0.63.
const CALM: Pressed = Pressed {
    press: 4.14,
    shift: 0.12,
    seed: 3,
    degrees: 75.0,
};

impl Pressed {
    fn write(&self, path: &Path) {
        const N: usize = 5;
        let mut state = self.seed * 2_654_435_761 % (1 << 32);
        let mut random = || {
            state = (1_664_525 * state + 1_013_904_223) % (1 << 32);
            2.0 * (state as f64 / (1u64 << 32) as f64) - 1.0
        };
        let m = N + 1;
        let mut points = Vec::new();
        for n in 0..m * m * m {
            let mut p = [n / (m * m), n / m % m, n % m].map(|i| i as f64);
            for x in &mut p {
                if *x > 0.0 && *x < N as f64 {
                    *x += self.shift * random();
                }
            }
            points.push([p[0] / N as f64, p[1] / N as f64, p[2] / N as f64 / self.press]);
        }
        let mut cells: Vec<[usize; 4]> = Vec::new();
        for n in 0..N * N * N {
            let first = [n / (N * N), n / N % N, n % N];
            for order in [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]] {
                let mut at = first;
                let id = |a: [usize; 3]| (a[0] * m + a[1]) * m + a[2];
                let mut q = [id(at); 4];
                for (i, k) in order.into_iter().enumerate() {
                    at[k] += 1;
                    q[i + 1] = id(at);
                }
                let e = [1, 2, 3].map(|i| [0, 1, 2].map(|d| points[q[i]][d] - points[q[0]][d]));
                let det = e[0][0] * (e[1][1] * e[2][2] - e[1][2] * e[2][1])
                    - e[0][1] * (e[1][0] * e[2][2] - e[1][2] * e[2][0])
                    + e[0][2] * (e[1][0] * e[2][1] - e[1][1] * e[2][0]);
                cells.push(if det > 0.0 { q } else { [q[0], q[2], q[1], q[3]] });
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
            "$MeshFormat\n2.2 0 8\n$EndMeshFormat\n$PhysicalNames\n6\n2 1 \"inlet\"\n2 2 \"outlet\"\n2 3 \"side\"\n2 4 \"bottom\"\n\
             2 5 \"top\"\n3 6 \"fluid\"\n$EndPhysicalNames\n$Nodes\n",
        );
        writeln!(o, "{}", points.len()).unwrap();
        for (i, p) in points.iter().enumerate() {
            writeln!(o, "{} {:?} {:?} {:?}", i + 1, p[0], p[1], p[2]).unwrap();
        }
        writeln!(o, "$EndNodes\n$Elements\n{}", outer.len() + cells.len()).unwrap();
        for (i, f) in outer.iter().enumerate() {
            let all = |d: usize, x: f64| f.iter().all(|&v| (points[v][d] - x).abs() < 1e-12);
            let tag = match () {
                () if all(0, 0.0) => 1,
                () if all(0, 1.0) => 2,
                () if all(2, 0.0) => 4,
                () if all(2, 1.0 / self.press) => 5,
                () => 3,
            };
            writeln!(o, "{} 2 2 {tag} {tag} {} {} {}", i + 1, f[0] + 1, f[1] + 1, f[2] + 1).unwrap();
        }
        for (i, q) in cells.iter().enumerate() {
            let n = outer.len() + i + 1;
            writeln!(o, "{n} 4 2 6 6 {} {} {} {}", q[0] + 1, q[1] + 1, q[2] + 1, q[3] + 1).unwrap();
        }
        o.push_str("$EndElements\n");
        std::fs::write(path, o).unwrap();
    }

    /// A diffusivity of the size `d` that changes from `low * d` to `d` over the height.
    fn jump(&self, d: f64, low: f64) -> String {
        let k = 9.4 * self.press;
        format!("diffusivity_expression = \"{d:?} [m^2/s]*({low:?} + max(0, sin({k:?}*z/1 [m])))\"\n")
    }
}

/// A uniform flow of `speed` along the box; `scalar` are the lines of `[scalars.warm]`, which is 1 at the start and the inlet and 0 at
/// bottom and top.
fn flow(dir: &Path, mesh: &Pressed, speed: f64, solver: &str, scalar: &str, more: &str) -> String {
    let file = dir.join("box.msh");
    mesh.write(&file);
    let file = file.to_string_lossy().replace('\\', "/");
    format!(
        r#"[mesh]
source = "file"
file = "{file}"
[physics]
nu = 0.02
[initial]
velocity = [{speed:?}, 0.0, 0.0]
[boundaries.inlet]
velocity = "fixed"
velocity_value = [{speed:?}, 0.0, 0.0]
[boundaries.outlet]
velocity = "zero_gradient"
pressure = "fixed"
[boundaries.side]
velocity = "symmetry"
[boundaries.bottom]
velocity = "symmetry"
[boundaries.top]
velocity = "symmetry"
[solver]
convection = "linear_upwind"
{solver}
[scalars.warm]
initial = 1.0
{scalar}
[scalars.warm.boundaries.inlet]
type = "fixed"
value = 1.0
[scalars.warm.boundaries.bottom]
type = "fixed"
value = 0.0
[scalars.warm.boundaries.top]
type = "fixed"
value = 0.0
{more}"#
    )
}

fn steady(iterations: usize, guard: &str) -> String {
    format!(
        "algorithm = \"simplec\"\nalpha_u = 0.7\nmax_iterations = {iterations}\ntolerance_u = 1e-13\ntolerance_p = 1e-13\n{guard}"
    )
}

const STOP: &str = "growth_guard = \"stop\"";
const OFF: &str = "growth_guard = \"off\"";

struct Run {
    out: RunOutcome,
    events: Vec<Value>,
    sim: Simulation,
}

impl Run {
    fn finish(&self) -> &Value {
        self.events.iter().find(|e| e["event"] == "finish").unwrap()
    }

    fn lowered(&self) -> Vec<&Value> {
        let all = self.events.iter();
        all.filter(|e| e["kind"] == "relaxation_lowered").collect()
    }

    fn values(&self, name: &str) -> Vec<f64> {
        self.sim.field(name).unwrap()
    }

    fn last_residual(&self, name: &str) -> f64 {
        *self.sim.monitors.get(name).unwrap().y.last().unwrap()
    }
}

fn drive(text: &str, opts: &RunOptions, look: &mut dyn FnMut(&Value)) -> Run {
    let case = Case::parse_toml(text).unwrap_or_else(|e| panic!("{e:?}"));
    let sim = Mutex::new(Simulation::new(&case).unwrap_or_else(|e| panic!("{e:?}")));
    let mut events = Vec::new();
    let out = runctl::drive(&sim, opts, &|| false, &mut |e| {
        look(e);
        events.push(e.clone());
    });
    let sim = sim.into_inner().unwrap();
    println!(
        "{} {} after {}: {}",
        out.state, out.exit_code, out.iterations, out.reason
    );
    Run { out, events, sim }
}

fn run(text: &str) -> Run {
    drive(text, &RunOptions::default(), &mut |_| {})
}

/// The run has ended because `what` grew, within `most` iterations or steps, and its message has every part of D5.
fn ended(r: &Run, what: &str, field: &str, most: usize, parts: &[&str]) {
    assert_eq!((r.out.state, r.out.exit_code), ("diverged", 6), "{}", r.out.reason);
    assert!(r.out.iterations <= most, "{}", r.out.iterations);
    assert!(r.values(field).iter().all(|v| v.is_finite()));
    let d = &r.finish()["divergence"];
    assert_eq!(
        (&d["kind"], &d["quantity"]),
        (&json!("field_growth"), &json!(what)),
        "{d}"
    );
    assert!(d["value"].as_f64().unwrap().abs() > 100.0, "{d}");
    let fixed = [
        what,
        " in cell ",
        "start and set values",
        "largest source",
        "steep cells",
        "diffusivity jumps",
    ];
    for part in fixed.iter().chain(parts) {
        assert!(r.out.reason.contains(part), "no '{part}' in: {}", r.out.reason);
    }
}

const DIFFUSIVE: &str = "equation = \"diffusive\"\n";

fn grows(dir: &Folder, solver: &str, scalar: &str) -> String {
    let d = STEEP.jump(0.03, 0.01);
    flow(&dir.0, &STEEP, 1.0, solver, &format!("{DIFFUSIVE}{d}{scalar}"), "")
}

#[test]
fn a1_a_scalar_that_grows_ends_the_run() {
    let dir = Folder::new("a1");
    let r = run(&grows(&dir, &steady(400, STOP), ""));
    let steepest = rcfd_mesh::quality::check_mesh(&r.sim.geom.mesh).max_non_orthogonality;
    println!("A1: steepest face {steepest:.1} degrees");
    assert!((steepest - STEEP.degrees).abs() < 1.0);
    ended(
        &r,
        "scalar warm",
        "warm",
        120,
        &["iteration", "0.0000e0 to 1.0000e0", "scalars.warm.relax below 1"],
    );
    assert!(r.lowered().is_empty());
}

#[test]
fn a2_a_scalar_that_grows_in_a_flow_ends_the_run() {
    let dir = Folder::new("a2");
    let text = flow(&dir.0, &STEEP, 1.0, &steady(400, STOP), &STEEP.jump(30.0, 0.01), "");
    ended(&run(&text), "scalar warm", "warm", 200, &["scalars.warm.relax below 1"]);
}

#[test]
fn a3_a_scalar_that_grows_in_time_ends_the_run() {
    let dir = Folder::new("a3");
    let solver = "algorithm = \"pimple\"\ntime_scheme = \"euler\"\ndt = 100.0\nend_time = 1e5\n";
    let scalar = format!("{DIFFUSIVE}{}", STEEP.jump(0.03, 0.01));
    let r = run(&flow(&dir.0, &STEEP, 1e-3, solver, &scalar, ""));
    ended(&r, "scalar warm", "warm", 200, &["step", "solver.dt smaller"]);
}

#[test]
fn a4b_a_laminar_temperature_that_grows_ends_the_run() {
    let dir = Folder::new("a4");
    let heat = r#"[energy]
enabled = true
buoyancy = false
relax = 1.0
"#;
    let text = flow(
        &dir.0,
        &STEEPEST,
        1e-3,
        &steady(900, STOP),
        "diffusivity = 0.03\n",
        heat,
    )
    .replace("nu = 0.02\n", "nu = 0.02\nrho = 1.0\ncp = 1.0\nconductivity = 0.03\n")
    .replace("[initial]\n", "[initial]\ntemperature = 301.0\n")
    .replace(
        "[boundaries.inlet]\n",
        "[boundaries.inlet]\ntemperature = \"fixed\"\ntemperature_value = 301.0\n",
    )
    .replace(
        "[boundaries.bottom]\n",
        "[boundaries.bottom]\ntemperature = \"fixed\"\ntemperature_value = 300.0\n",
    )
    .replace(
        "[boundaries.top]\n",
        "[boundaries.top]\ntemperature = \"fixed\"\ntemperature_value = 300.0\n",
    )
    // the scalar has a calm diffusion, so that the temperature is what grows
    .replace("[scalars.warm]\n", "[scalars.warm]\nrelax = 0.5\n");
    ended(&run(&text), "temperature", "T", 600, &["energy.relax below 1"]);
}

#[test]
fn a5b_where_no_relaxation_helps_the_run_ends() {
    let dir = Folder::new("a5");
    let scalar = format!("{DIFFUSIVE}{}", HARD.jump(0.03, 0.001));
    let r = run(&flow(&dir.0, &HARD, 1.0, &steady(900, ""), &scalar, ""));
    assert!(!r.lowered().is_empty());
    ended(&r, "scalar warm", "warm", 300, &["a lower relaxation does not cure it"]);
}

#[test]
fn b5_the_relaxation_goes_down_by_itself_and_the_result_is_the_same() {
    let dir = Folder::new("b1");
    let own = run(&grows(&dir, &steady(8000, ""), ""));
    let lowered = own.lowered();
    for w in &lowered {
        println!("B5: {}", w["message"]);
    }
    assert!(lowered[0]["message"]
        .as_str()
        .unwrap()
        .contains("scalars.warm.relax is lowered from 1 to 0.5"));
    let left = own.last_residual("res_warm");
    println!("B5: residual {left:.2e}");
    assert!(left < 1e-10, "{left:e}");
    let given = run(&grows(&dir, &steady(8000, ""), "relax = 0.5\n"));
    assert!(given.lowered().is_empty());
    let (a, b) = (own.values("warm"), given.values("warm"));
    let range = b.iter().fold(0.0_f64, |m, v| m.max(*v)) - b.iter().fold(0.0_f64, |m, v| m.min(*v));
    let off = a.iter().zip(&b).map(|(a, b)| (a - b).abs()).fold(0.0, f64::max) / range;
    println!("B5: largest difference {off:.2e} of the range");
    assert!(off <= 1e-7, "{off:e}");
}

#[test]
fn b3_a_run_that_does_not_grow_keeps_every_bit() {
    let dir = Folder::new("b3");
    let jump = CALM.jump(0.03, 0.01);
    let in_time = "algorithm = \"pimple\"\ntime_scheme = \"euler\"\ndt = 0.05\nend_time = 2.0\n";
    let cases: [(&str, String, String); 4] = [
        ("diffusion", steady(60, ""), format!("{DIFFUSIVE}{jump}")),
        ("flow", steady(60, ""), jump.clone()),
        ("source", steady(60, ""), format!("source = 50.0\n{jump}")),
        ("in time", in_time.to_string(), format!("source = 5.0\n{jump}")),
    ];
    for (what, solver, scalar) in cases {
        let [a, b] = ["", OFF].map(|guard| {
            let r = run(&flow(&dir.0, &CALM, 1.0, &format!("{solver}{guard}"), &scalar, ""));
            assert!(r.lowered().is_empty(), "{what}");
            let bits = |v: &[f64]| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
            (bits(&r.values("warm")), r.sim.monitors.to_csv(), r.out.state)
        });
        assert!(a == b, "{what}");
        assert!(a.0.iter().any(|v| *v != 1.0_f64.to_bits()), "{what}");
    }
}

/// Healthy runs whose range still widens over hundreds of sweeps: a plume and a source under a low relaxation, and in time a source
/// that gets stronger with the square of time.
#[test]
fn b7_a_run_that_still_develops_is_left_alone() {
    let dir = Folder::new("b7");
    let in_time = "algorithm = \"pimple\"\ntime_scheme = \"euler\"\ndt = 0.01\nend_time = 3.0\n";
    let stronger = "diffusivity = 1e-5\nsource_expression = \"1e6 * (t / 1 [s]) * (t / 1 [s]) / 1 [s]\"\n";
    let cases = [
        ("plume", steady(400, ""), "diffusivity = 1e-3\nrelax = 0.05\n", 1.0),
        (
            "source",
            steady(400, ""),
            "diffusivity = 1e-3\nrelax = 0.05\nsource = 50.0\n",
            1.0,
        ),
        ("stronger source", in_time.to_string(), stronger, 1e-3),
    ];
    let set = |side: &str| format!("[scalars.warm.boundaries.{side}]\ntype = \"fixed\"\nvalue = 0.0\n");
    for (what, solver, scalar, speed) in cases {
        let [a, b] = ["", OFF].map(|guard| {
            let text = flow(&dir.0, &CALM, speed, &format!("{solver}{guard}"), scalar, "")
                .replace("initial = 1.0", "initial = 0.0")
                .replace(&set("bottom"), "")
                .replace(&set("top"), "");
            let mut ranges = Vec::new();
            let r = drive(&text, &RunOptions::default(), &mut |e| {
                if e["event"] == "iteration" {
                    let of = |i: usize| e["range_warm"][i].as_f64().unwrap();
                    ranges.push(of(1) - of(0));
                }
            });
            assert!(r.lowered().is_empty(), "{what}");
            assert_ne!(r.out.state, "diverged", "{what}: {}", r.out.reason);
            let bits = |v: &[f64]| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
            (bits(&r.values("warm")), ranges)
        });
        let (half, last) = (a.1[a.1.len() / 2], a.1[a.1.len() - 1]);
        println!("B7 {what}: range {:.3e}, {half:.3e}, {last:.3e}", a.1[0]);
        assert!(a == b, "{what}");
    }
}

#[test]
fn c1_switched_off_the_run_goes_on_as_before() {
    let dir = Folder::new("c1");
    let r = run(&grows(&dir, &steady(150, OFF), ""));
    assert_eq!(
        (r.out.state, r.out.exit_code, r.out.iterations),
        ("not_converged", 5, 150)
    );
    let most = r.values("warm").iter().fold(0.0_f64, |m, v| m.max(v.abs()));
    println!(
        "C1: largest value {most:.2e}, residual {:.2e}",
        r.last_residual("res_warm")
    );
    assert!(most > 1e4);
    let keep = Case::parse_toml(&grows(&dir, &steady(5, ""), "")).unwrap();
    let text = Case::parse_toml(&grows(&dir, &steady(5, "growth_guard = \"relax\""), "")).unwrap();
    assert_eq!(keep.tree.content_hash(), text.tree.content_hash());
}

#[test]
fn d1_d2_log_status_and_monitors_while_the_run_goes() {
    let dir = Folder::new("d");
    let out = dir.0.join("out");
    let text = flow(&dir.0, &CALM, 1.0, &steady(60, ""), &CALM.jump(0.03, 0.01), "");
    let opts = RunOptions {
        out_dir: Some(out.clone()),
        status_every: 7,
        ..RunOptions::default()
    };
    let mut seen = 0;
    let r = drive(&text, &opts, &mut |e| {
        let Ok(csv) = std::fs::read_to_string(out.join("monitors.csv")) else {
            return;
        };
        seen += 1;
        assert!(csv.ends_with('\n') && csv.starts_with("iteration,"), "{e}");
        let columns = csv.lines().next().unwrap().split(',').count();
        assert!(csv.lines().all(|l| l.split(',').count() == columns), "{e}");
        assert!(csv.lines().next().unwrap().contains("res_warm"));
    });
    println!("D2: the file was there at {seen} events");
    assert!(seen > 3);
    assert!(!out.join("monitors.csv.part").exists());
    runctl::write_results(&r.sim, &out).unwrap();
    assert_eq!(
        std::fs::read_to_string(out.join("monitors.csv")).unwrap(),
        r.sim.monitors.to_csv()
    );

    let last = r.events.iter().rev().find(|e| e["event"] == "iteration").unwrap();
    let v = r.values("warm");
    let low = v.iter().copied().fold(f64::INFINITY, f64::min);
    let high = v.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    for (what, from) in [("event", last), ("status", &r.sim.status_json())] {
        assert_eq!(from["range_warm"], json!([low, high]), "{what}");
        assert_eq!(from["res_warm"], json!(r.last_residual("res_warm")), "{what}");
    }
    let line = runctl::carried_text(last);
    println!("D1:{line}");
    assert!(
        line.starts_with("  res_warm ") && line.contains(&format!("({low:.4} to {high:.4})")),
        "{line}"
    );
}
