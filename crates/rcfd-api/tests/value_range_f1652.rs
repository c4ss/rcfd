//! F-1652 (ADR 1733): a variable-density, free-surface or compressible run whose values explode but stay finite says so, and ends as
//! `diverged` with `solver.value_range_guard = "stop"`. Checks A, B, D and E, with the limits registered in ADR 1733 before this
//! file existed. The cases are made here, so `rules_w19c` E2 does not evaluate them.

use rcfd_api::case::Case;
use rcfd_api::runctl::{self, RunOptions, RunOutcome};
use rcfd_api::sim::Simulation;
use rcfd_api::value_range::{Given, Largest, ValueWatch, FACTOR};
use serde_json::Value;
use std::collections::BTreeMap;
use std::f64::consts::TAU;
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// An own folder below the temporary one, removed at the end of the test.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("rcfd-f1652-{name}-{}", std::process::id()));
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

/// Low-Mach gas in the drum `mesh`, steady, with the lines `more` in the solver table.
fn gas(mesh: &Path, more: &str) -> String {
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
mode = "low_mach"
reference_pressure = 1e5
[energy]
enabled = true
relax = 1.0
[initial]
temperature = 300.0
pressure = 1e5
velocity = [10.0, 3.0, 5.0]
[boundaries.side]
velocity = "symmetry"
[boundaries.bottom]
velocity = "symmetry"
[boundaries.top]
velocity = "symmetry"
[solver]
algorithm = "simple"
max_iterations = 60
alpha_u = 0.9
alpha_p = 0.9
momentum_rel_tol = 1e-10
momentum_max_iter = 2000
pressure_rel_tol = 1e-10
pressure_max_iter = 20000
{more}"#
    )
}

struct Run {
    out: RunOutcome,
    finish: Value,
    warnings: Vec<Value>,
    fields: Vec<u64>,
}

fn case(text: &str) -> Case {
    Case::parse_toml(text).unwrap_or_else(|e| panic!("{e:?}"))
}

fn run(text: &str) -> Run {
    let sim = Mutex::new(Simulation::new(&case(text)).unwrap_or_else(|e| panic!("{e:?}")));
    let (mut finish, mut warnings) = (Value::Null, Vec::new());
    let out = runctl::drive(&sim, &RunOptions::default(), &|| false, &mut |e| {
        if e["event"] == "finish" {
            finish = e.clone();
        }
        if e["event"] == "warning" && e["kind"] == "value_range" {
            warnings.push(e.clone());
        }
    });
    let g = sim.lock().unwrap();
    let fields = ["ux", "uy", "p"].map(|n| g.field(n).unwrap());
    Run {
        out,
        finish,
        warnings,
        fields: fields.into_iter().flatten().map(f64::to_bits).collect(),
    }
}

fn guard(value: &str) -> String {
    format!("value_range_guard = \"{value}\"\n")
}

/// A case whose values explode, with each value of the key (check A).
fn ways(name: &str, text: impl Fn(&str) -> String) {
    let [warn, stop, off] = ["warn", "stop", "off"].map(|g| run(&text(g)));
    println!("{name}: {} {}", warn.out.state, warn.out.reason);
    println!(
        "  stop: {} after {}: {}",
        stop.out.state, stop.out.iterations, stop.out.reason
    );
    for r in [&warn, &off] {
        assert_eq!((r.out.state, r.out.exit_code), ("not_converged", 5), "{}", r.out.reason);
    }
    assert!(warn.fields == off.fields, "the watch changed the fields");
    assert_eq!((warn.warnings.len(), off.warnings.len()), (1, 0));
    assert!(warn.out.reason.contains(" is out of range: "), "{}", warn.out.reason);
    assert!(warn.finish["value_range"]["value"].as_f64() > warn.finish["value_range"]["limit"].as_f64());
    assert!(!off.out.reason.contains("out of range"), "{}", off.out.reason);
    assert_eq!(off.finish["value_range"], Value::Null);
    assert_eq!(
        (stop.out.state, stop.out.exit_code),
        ("diverged", 6),
        "{}",
        stop.out.reason
    );
    assert_eq!(stop.finish["divergence"]["kind"], "value_range", "{}", stop.finish);
    assert_eq!(stop.finish["divergence"]["iteration"], warn.warnings[0]["step"]);
    assert_eq!(stop.out.reason, warn.warnings[0]["message"]);
    assert!(stop.warnings.is_empty());
}

#[test]
fn a_values_that_explode_are_said_and_can_end_the_run() {
    let dir = Folder::new("a");
    for seed in 1..=6 {
        let mesh = dir.0.join(format!("drum{seed}.msh"));
        drum(&mesh, seed);
        ways(&format!("drum {seed}"), |g| gas(&mesh, &guard(g)));
    }
    ways("heated cavity", |g| good(4, &guard(g)));
}

/// What a case gives, for a gas, a fast gas and two liquids, each with its references of speed, temperature and density.
fn given() -> [(Given, [f64; 3]); 3] {
    let air = Given {
        speed: 10.0,
        pressure: [1e5, 1e5],
        temperature: [300.0, 400.0],
        density: [0.8, 1.2],
        gas: Some([287.0, 1004.5]),
        density_solved: true,
        size: 1.0,
        gravity: 9.81,
        ..Given::default()
    };
    let sound = (1.4f64 * 287.0 * 400.0).sqrt();
    let jet = Given {
        speed: 2000.0,
        gravity: 0.0,
        ..air.clone()
    };
    let water = Given {
        density: [1.0, 1000.0],
        pressure: [0.0, 0.0],
        gravity: 10.0,
        size: 0.2,
        ..Given::default()
    };
    [
        (air, [sound, 400.0, 1.2]),
        (jet, [2000.0, 2000.0 * 2000.0 / 2009.0, 1.2]),
        (water, [4000f64.sqrt(), 0.0, 0.0]),
    ]
}

/// The state whose value number `i` is `x` and whose others are small.
fn state(i: usize, x: f64) -> Largest {
    let pick = |k| if k == i { x } else { 1e-3 };
    Largest {
        speed: (pick(0), 7),
        temperature: Some((pick(1), 7)),
        density: Some((pick(2), 7)),
        mass_error: Some(pick(3)),
    }
}

#[test]
fn b_the_watch_speaks_above_its_limit_only() {
    for (g, expected) in given() {
        let found = g.references();
        println!("{found:?} expected {expected:?}");
        assert!(
            found.iter().zip(expected).all(|(a, b)| (a - b).abs() <= 1e-12 * b),
            "{found:?}"
        );
        for (i, name) in ["speed", "temperature", "density", "mass error"]
            .into_iter()
            .enumerate()
        {
            let reference = if i == 3 { found[0] } else { found[i] };
            let mut w = ValueWatch::default();
            w.given = Some(g.clone());
            let place = |_| [1.0, 2.0, 3.0];
            if reference == 0.0 {
                assert!(!w.observe(&state(i, 1e300), 1, place), "{name} without a reference");
                continue;
            }
            assert!(!w.observe(&state(i, 0.999 * FACTOR * reference), 1, place) && w.now().is_none());
            assert!(w.observe(&state(i, 1.001 * FACTOR * reference), 2, place), "{name}");
            let out = w.now().unwrap().clone();
            assert_eq!((out.quantity, out.step), (name, 2));
            assert_eq!(out.cell.map(|c| c.0), (i < 3).then_some(7));
            // said once, and still outside until the value is back
            assert!(!w.observe(&state(i, 1.001 * FACTOR * reference), 3, place) && w.now().is_some());
            assert!(!w.observe(&state(i, reference), 4, place) && w.now().is_none());
        }
    }
}

/// Two boxes of gas (compressible solver), a falling column of water, a heated cavity in time and steady, and number 4: the steady
/// one with the default relaxation factors, whose speed grows until it is out of range at iteration 15.
fn good(which: usize, more: &str) -> String {
    match which {
        0 => format!(
            r#"[mesh]
generator = "box_2d"
nx = 40
ny = 4
lx = 1.0
ly = 0.1
[compressible]
cfl = 0.4
[compressible.initial]
mode = "riemann"
split_position = 0.5
[compressible.initial.left]
density = 1.0
pressure = 1.0
[compressible.initial.right]
density = 0.125
pressure = 0.1
[solver]
algorithm = "compressible"
end_time = 0.1
{more}"#
        ),
        1 => format!(
            r#"[mesh]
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
[boundaries.xmin]
velocity = "fixed"
[boundaries.xmax]
velocity = "fixed"
[boundaries.ymin]
velocity = "fixed"
[boundaries.ymax]
velocity = "fixed"
[solver]
algorithm = "piso"
dt = 1e-3
end_time = 1e-2
{more}"#
        ),
        _ => {
            let solver = if which == 2 {
                "algorithm = \"pimple\"\ntime_scheme = \"euler\"\ndt = 0.05\nend_time = 0.5\n"
            } else if which == 3 {
                "algorithm = \"simple\"\nmax_iterations = 40\nalpha_u = 0.7\nalpha_p = 0.3\n"
            } else {
                "algorithm = \"simple\"\nmax_iterations = 40\n"
            };
            format!(
                r#"[mesh]
generator = "cavity_2d"
nx = 10
ny = 10
[fluid]
density = "ideal_gas"
viscosity = 1e-2
mode = "low_mach"
reference_pressure = 1e5
[energy]
enabled = true
[initial]
temperature = 300.0
[boundaries.lid]
velocity = "fixed"
velocity_value = [1.0, 0.0, 0.0]
temperature = "fixed"
temperature_value = 400.0
[boundaries.walls]
velocity = "fixed"
temperature = "fixed"
temperature_value = 300.0
[solver]
{solver}{more}"#
            )
        }
    }
}

#[test]
fn d_the_watch_changes_no_bit_of_a_good_run() {
    for which in 0..4 {
        let [bare, warn, stop, off] =
            [String::new(), guard("warn"), guard("stop"), guard("off")].map(|g| run(&good(which, &g)));
        println!("case {which}: {} {}", bare.out.state, bare.out.reason);
        for r in [&warn, &stop, &off] {
            assert!(r.fields == bare.fields, "case {which}: the fields differ");
            assert_eq!(r.out.reason, bare.out.reason);
            assert_eq!((r.warnings.len(), &r.finish["value_range"]), (0, &Value::Null));
        }
        assert_ne!(bare.out.state, "diverged", "{}", bare.out.reason);
    }
}

/// That the hash of a case without the key is that of before is held by the recorded hashes of the older tests.
#[test]
fn e_the_hash_and_the_text_know_stop_only() {
    for which in 0..4 {
        let [bare, warn, stop] = [String::new(), guard("warn"), guard("stop")].map(|g| case(&good(which, &g)));
        assert_eq!(warn.tree.content_hash(), bare.tree.content_hash());
        assert_eq!(warn.to_toml(), bare.to_toml());
        assert!(!bare.to_toml().contains("value_range_guard"));
        assert_ne!(stop.tree.content_hash(), bare.tree.content_hash());
        assert!(stop.to_toml().contains("value_range_guard"));
    }
}
