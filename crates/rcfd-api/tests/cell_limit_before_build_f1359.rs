//! ADR 1439 (F-1359): the server process judges the cell limit by the estimate before a mesh is built. S1, S3, S4 and S5
//! of the registration.
//!
//! No test here builds a large mesh. The canary is a case just above a small limit that `Simulation::new` refuses by name
//! before it makes a mesh: the limit's message on it shows that `Simulation::new` was not entered. S3 asks for 5000 x 5000
//! cells only after the canary has passed through every route in the same process.

use rcfd_api::case::Case;
use rcfd_api::mesh_preview::{cell_estimate, run_cells};
use rcfd_api::service::{Service, ServiceConfig};
use rcfd_api::sim::{build_mesh, Simulation};
use rcfd_mesh::{Patch, PatchKind};
use serde_json::{json, Value};
use std::fmt::Write;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// S3's bound, bytes: half of what the cell centres of 5000 x 5000 cells take alone.
const PEAK_MAX: u64 = 300_000_000;
const CHILD: &str = "RCFD_F1359_S3_CHILD";

fn folder(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("rcfd_f1359_{}_{tag}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// The lid-driven cavity of `nx` x `ny` cells; `extra` goes into `[mesh]`.
fn cavity(nx: u64, ny: u64, extra: &str) -> String {
    format!(
        r#"title = "f1359"
[mesh]
generator = "cavity_2d"
nx = {nx}
ny = {ny}
{extra}
[physics]
nu = 0.1
[boundaries.lid]
velocity = "fixed"
velocity_value = [1.0, 0.0, 0.0]
[boundaries.walls]
velocity = "fixed"
[solver]
algorithm = "simplec"
tolerance_u = 1e-6
max_iterations = 2000
[reports.mean]
type = "volume_average"
field = "speed"
"#
    )
}

fn service(root: &Path, max_cells: Option<usize>) -> Arc<Service> {
    let mut cfg = ServiceConfig {
        root: Some(root.to_path_buf()),
        ..Default::default()
    };
    if let Some(n) = max_cells {
        cfg.max_cells = n;
    }
    Service::new(cfg)
}

fn call(svc: &Arc<Service>, method: &str, p: Value) -> Value {
    svc.call(method, &p)
        .unwrap_or_else(|e| panic!("{method}: {}", e.message))
}

/// The messages a case of `nx` x `ny` cells gets through the six routes. The base case itself is small.
fn routes(svc: &Arc<Service>, dir: &Path, nx: u64, ny: u64, extra: &str) -> Vec<(&'static str, String)> {
    std::fs::write(dir.join("base.toml"), cavity(4, 4, extra)).unwrap();
    let mesh = json!({"mesh.nx": nx, "mesh.ny": ny});
    let objectives = json!([{"metric": "mean", "sense": "min"}]);
    let method = json!({"type": "factorial", "levels": [1]});
    let first = |v: &Value| v["conditions"][0]["message"].as_str().unwrap_or_default().to_string();
    let stored = |study: &str| {
        let text = std::fs::read_to_string(dir.join(study).join("evaluations.jsonl")).unwrap();
        first(&serde_json::from_str(text.lines().last().unwrap()).unwrap())
    };
    let mut out = Vec::new();

    call(
        svc,
        "design.create_study",
        json!({"dir": "cond", "base": "base.toml", "name": "cond", "objectives": objectives, "method": method,
            "parameters": [{"name": "nu", "lo": 0.1, "hi": 0.2, "path": "physics.nu"}],
            "conditions": [{"label": "big", "set": mesh}]}),
    );
    call(svc, "design.run_study", json!({"dir": "cond"}));
    out.push(("study, condition", stored("cond")));

    let n = nx as f64; // one level is the middle of the range
    call(
        svc,
        "design.create_study",
        json!({"dir": "param", "base": "base.toml", "name": "param", "objectives": objectives, "method": method,
            "parameters": [{"name": "n", "lo": n - 5.0, "hi": n + 5.0, "targets": [
                {"path": "mesh.nx"}, {"path": "mesh.ny", "scale": 1.0, "offset": ny as f64 - n}]}]}),
    );
    call(svc, "design.evaluate", json!({"dir": "param", "params": {"n": n}}));
    out.push(("evaluate, parameter", stored("param")));
    std::fs::remove_file(dir.join("param/evaluations.jsonl")).unwrap();
    call(svc, "design.run_study", json!({"dir": "param"}));
    let text = std::fs::read_to_string(dir.join("param/evaluations.jsonl")).unwrap();
    let all: Vec<Value> = text.lines().skip(1).map(|l| serde_json::from_str(l).unwrap()).collect();
    out.push(("study, parameter", first(&all[0])));

    let point = |v: &Value| v["points"][0]["message"].as_str().unwrap_or_default().to_string();
    let m = call(
        svc,
        "design.run_map",
        json!({"base": "base.toml", "out_dir": "m1", "points": [mesh]}),
    );
    out.push(("map, point", point(&m)));
    let m = call(
        svc,
        "design.run_map",
        json!({"base": "base.toml", "out_dir": "m2", "overrides": mesh, "points": [{"physics.nu": 0.2}]}),
    );
    out.push(("map, overrides", point(&m)));

    let s = call(svc, "session.create", json!({"toml": cavity(nx, ny, extra)}));
    let e = svc
        .call("run.initialize", &json!({"session": s["session"]}))
        .expect_err("over the limit");
    out.push(("run.initialize", format!("{} {}", e.code, e.message)));
    out
}

/// How many routes gave the limit's message.
fn refused(got: &[(&'static str, String)], cells: u64, limit: u64) -> usize {
    let want = format!("mesh has {cells} cells, limit is {limit}");
    got.iter()
        .filter(|(route, m)| {
            let want = if *route == "run.initialize" {
                format!("1004 {want}")
            } else {
                want.clone()
            };
            println!("  {route}: {m}");
            *m == want
        })
        .count()
}

fn canary(dir: &Path) -> usize {
    std::fs::create_dir_all(dir).unwrap();
    let got = routes(&service(dir, Some(100)), dir, 11, 10, "wall_layers = 3");
    refused(&got, 110, 100)
}

#[test]
fn s1_every_route_refuses_the_canary_by_the_estimate() {
    let dir = folder("s1");
    let n = canary(&dir);
    println!("S1 {n} of 6");
    assert_eq!(n, 6, "S1");
    // the canary is what the registration says it is: without the limit it is refused for its option, by name
    let own = Simulation::new(&Case::parse_toml(&cavity(11, 10, "wall_layers = 3")).unwrap()).err();
    let own = own.expect("the canary has a fault of its own");
    assert!(own[0].message.contains("boundary-layer inflation"), "{own:?}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Peak working set (Windows) or high-water resident set (Linux) of this process, bytes.
fn peak_memory() -> Option<u64> {
    if cfg!(windows) {
        let out = std::process::Command::new("powershell")
            .args([
                "-NoProfile",
                "-Command",
                &format!("(Get-Process -Id {}).PeakWorkingSet64", std::process::id()),
            ])
            .output()
            .ok()?;
        String::from_utf8_lossy(&out.stdout).trim().parse().ok()
    } else {
        let s = std::fs::read_to_string("/proc/self/status").ok()?;
        let l = s.lines().find(|l| l.starts_with("VmHWM:"))?;
        l.split_whitespace().nth(1)?.parse::<u64>().ok().map(|k| k * 1024)
    }
}

/// The body of S3, run by it in a process of its own.
#[test]
fn s3_child_body() {
    if std::env::var(CHILD).is_err() {
        return;
    }
    let dir = folder("s3");
    // no large case is asked for unless every route has just refused the canary without a build
    assert_eq!(canary(&dir.join("canary")), 6, "the canary");
    let got = routes(&service(&dir, None), &dir, 5000, 5000, "");
    let n = refused(&got, 25_000_000, 2_000_000);
    let _ = std::fs::remove_dir_all(&dir);
    println!("S3 REFUSED {n} PEAK {}", peak_memory().expect("the peak is measured"));
}

#[test]
fn s3_a_case_of_25_million_cells_takes_no_memory() {
    let out = std::process::Command::new(std::env::current_exe().unwrap())
        .args(["--exact", "s3_child_body", "--nocapture", "--test-threads", "1"])
        .env(CHILD, "1")
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    let line = text.split("S3 REFUSED ").nth(1).unwrap_or_else(|| panic!("{text}"));
    let words: Vec<&str> = line.split_whitespace().collect();
    let (n, peak): (usize, u64) = (words[0].parse().unwrap(), words[2].parse().unwrap());
    println!("S3 refused {n} of 6, peak {peak} bytes, bound {PEAK_MAX}");
    assert_eq!(n, 6, "{text}");
    assert!(peak < PEAK_MAX, "S3 peak {peak}");
}

fn gen_case(g: &str, extra: &[(&str, Value)]) -> Case {
    let mut case = Case::new();
    case.set("mesh.generator", json!(g)).unwrap();
    case.set("mesh.nx", json!(8)).unwrap();
    case.set("mesh.ny", json!(4)).unwrap();
    for (k, v) in extra {
        case.set(k, v.clone()).unwrap_or_else(|e| panic!("{g} {k}: {e}"));
    }
    let mesh = build_mesh(&case).unwrap_or_else(|d| panic!("{g}: {d:?}"));
    let open = |p: &&Patch| p.kind != PatchKind::Empty && p.periodic_with.is_none();
    for p in mesh.patches().iter().filter(open) {
        case.set(&format!("boundaries.{}.velocity", p.name), json!("fixed"))
            .unwrap();
    }
    case
}

fn shipped(rel: &str, extra: &[(&str, Value)]) -> Case {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../cases").join(rel);
    let mut case = Case::load(path).unwrap();
    for (k, v) in extra {
        case.set(k, v.clone()).unwrap();
    }
    case
}

fn parse(text: &str) -> Case {
    Case::parse_toml(text).unwrap_or_else(|d| panic!("{d:?}\n{text}"))
}

const OVERSET: &str = r#"[mesh]
generator = "box_2d"
nx = 40
ny = 20
lx = 4.0
ly = 2.0
[mesh.overset]
n_theta = 32
n_r = 8
r_in = 0.25
r_out = 0.7
hole_radius = 0.4
centre = [1.5, 1.0, 0.0]
[physics]
nu = 0.01
[boundaries.xmin]
velocity = "fixed"
velocity_value = [1.0, 0.0, 0.0]
[boundaries.ymin]
velocity = "fixed"
velocity_value = [1.0, 0.0, 0.0]
[boundaries.ymax]
velocity = "fixed"
velocity_value = [1.0, 0.0, 0.0]
[boundaries.xmax]
velocity = "zero_gradient"
pressure = "fixed"
[boundaries.c_cylinder]
velocity = "fixed"
[boundaries.c_farfield]
velocity = "zero_gradient"
[solver]
algorithm = "piso"
convection = "central"
dt = 0.005
end_time = 1.0
"#;

const PLANAR: &str = r#"[mesh]
generator = "box_2d"
nx = 20
ny = 16
periodic_x = true
[mesh.sliding]
rotor_walls = "rest"
[mesh.sliding.planar]
slide_velocity = 1.0
stator_nx = 16
[physics]
nu = 0.1
[boundaries.ymin]
velocity = "fixed"
[boundaries.ymax]
velocity = "fixed"
[solver]
algorithm = "piso"
dt = 0.005
end_time = 1.0
"#;

const ANNULUS: &str = r#"[mesh]
generator = "annulus_3d_cylindrical_interface"
nx = 144
ny = 8
nz = 1
nx_right = 120
ny_right = 8
nz_right = 1
r_in = 1.0
r_interface = 1.5
r_out = 2.0
lz = 0.1
[mesh.sliding]
angular_velocity = 1.0
[physics]
nu = 0.01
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
dt = 0.005
end_time = 1.0
"#;

/// A row of `n` unit hexahedra as a Gmsh 2.2 file, the first of them in the zone `block`, the others in `fluid`.
fn hex_row(path: &Path, n: usize) {
    let id = |i: usize, c: usize| 1 + 4 * i + c;
    let mut t = String::from(
        "$MeshFormat\n2.2 0 8\n$EndMeshFormat\n$PhysicalNames\n2\n3 1 \"block\"\n3 2 \"fluid\"\n$EndPhysicalNames\n",
    );
    write!(t, "$Nodes\n{}\n", 4 * (n + 1)).unwrap();
    for i in 0..=n {
        for (c, (y, z)) in [(0, 0), (1, 0), (1, 1), (0, 1)].into_iter().enumerate() {
            writeln!(t, "{} {i} {y} {z}", id(i, c)).unwrap();
        }
    }
    write!(t, "$EndNodes\n$Elements\n{n}\n").unwrap();
    for i in 0..n {
        let zone = if i == 0 { 1 } else { 2 };
        write!(t, "{} 5 2 {zone} {zone}", i + 1).unwrap();
        for (k, c) in (0..8).map(|k| (i + k / 4, k % 4)) {
            write!(t, " {}", id(k, c)).unwrap();
        }
        t.push('\n');
    }
    t.push_str("$EndElements\n");
    std::fs::write(path, t).unwrap();
}

/// A flow on the hexahedra of `file`, with the zone `block` excluded or not.
fn on_file(file: &Path, exclude: bool) -> String {
    let (table, wall) = if exclude {
        (
            "[mesh.exclude]\nzones = [\"block\"]\n",
            "[boundaries.block]\nvelocity = \"fixed\"\n",
        )
    } else {
        ("", "")
    };
    format!(
        "[mesh]\nsource = \"file\"\nfile = \"{}\"\n{table}[physics]\nnu = 0.1\n[boundaries.defaultFaces]\nvelocity = \"fixed\"\n{wall}",
        file.to_string_lossy().replace('\\', "/")
    )
}

#[test]
fn s4_the_estimate_is_the_count_of_the_run() {
    let dir = folder("s4");
    let msh = dir.join("row.msh");
    hex_row(&msh, 7);
    let ring = [("mesh.r_in", json!(1)), ("mesh.r_out", json!(2)), ("mesh.nz", json!(2))];
    let with = |more: &[(&'static str, Value)]| [&ring[..], more].concat();
    let pair = [
        ("mesh.r_in", json!(1)),
        ("mesh.r_out", json!(3)),
        ("mesh.r_interface", json!(2)),
        ("mesh.nz", json!(2)),
        ("mesh.ny_right", json!(3)),
    ];
    let sector = [&pair[..], &[("mesh.sector_angle", json!(30))]].concat();
    let small = [("mesh.fan.n_span", json!(5))];
    let right = [
        ("mesh.nx_right", json!(6)),
        ("mesh.ny_right", json!(3)),
        ("mesh.nz_right", json!(3)),
    ];
    let cases = vec![
        ("cavity_2d", gen_case("cavity_2d", &[])),
        ("box_2d", gen_case("box_2d", &[])),
        ("channel_2d", gen_case("channel_2d", &[])),
        (
            "channel_2d_interface",
            gen_case(
                "channel_2d_interface",
                &[("mesh.nx_right", json!(5)), ("mesh.ny_right", json!(3))],
            ),
        ),
        ("wedge_2d", gen_case("wedge_2d", &[])),
        ("nozzle_2d", gen_case("nozzle_2d", &[])),
        ("annulus_3d", gen_case("annulus_3d", &ring)),
        (
            "annulus_3d_sector",
            gen_case("annulus_3d_sector", &with(&[("mesh.sector_angle", json!(30))])),
        ),
        (
            "annulus_3d_interface",
            gen_case("annulus_3d_interface", &with(&right[1..])),
        ),
        ("annulus_3d_stage", gen_case("annulus_3d_stage", &with(&right))),
        (
            "annulus_3d_cylindrical_interface",
            gen_case("annulus_3d_cylindrical_interface", &pair),
        ),
        (
            "annulus_3d_sector_cylindrical_interface",
            gen_case("annulus_3d_sector_cylindrical_interface", &sector),
        ),
        (
            "cylinder_ogrid",
            gen_case("cylinder_ogrid", &[("mesh.r_in", json!(1)), ("mesh.r_out", json!(4))]),
        ),
        (
            "pipe_sweep",
            gen_case("pipe_sweep", &[("mesh.r_out", json!(1)), ("mesh.nz", json!(2))]),
        ),
        ("box_3d", gen_case("box_3d", &[("mesh.nz", json!(2))])),
        ("fan, h grid", shipped("axial_fan_sector/axial_fan_sector.toml", &small)),
        ("fan, c grid", shipped("axial_fan_cgrid/axial_fan_cgrid.toml", &small)),
        (
            "mesh.adapt",
            parse(&cavity(8, 8, "").replace("[physics]", "[mesh.adapt]\n[physics]")),
        ),
        ("mesh.overset", parse(OVERSET)),
        ("planar sliding pair", parse(PLANAR)),
        ("annulus sliding pair", parse(ANNULUS)),
        ("mesh file", parse(&on_file(&msh, false))),
    ];
    let mut bad = Vec::new();
    for (name, case) in &cases {
        let run = match Simulation::new(case) {
            Ok(s) => s.geom.n_cells() as u64,
            Err(d) => {
                bad.push(format!("{name}: does not run: {}", d[0].message));
                continue;
            }
        };
        let e = run_cells(case);
        println!("S4 {name}: estimate {e:?}, run {run}");
        assert!(run <= 10_000, "{name} is larger than the registration allows");
        if e != Some(run) {
            bad.push(format!("{name}: {e:?} for {run}"));
        }
    }
    let excluded = parse(&on_file(&msh, true));
    assert_eq!((cell_estimate(&excluded), run_cells(&excluded)), (Some(7), None));
    println!("S4 {} of {} equal", cases.len() - bad.len(), cases.len());
    assert!(bad.is_empty(), "S4 {bad:#?}");
    let _ = std::fs::remove_dir_all(&dir);
}

/// Seven cells in the file, six in the run.
#[test]
fn s5_without_an_estimate_the_run_is_counted_after_the_build() {
    let dir = folder("s5");
    let msh = dir.join("row.msh");
    hex_row(&msh, 7);
    let start = |limit: usize| {
        let svc = service(&dir, Some(limit));
        let s = call(&svc, "session.create", json!({"toml": on_file(&msh, true)}));
        svc.call("run.initialize", &json!({"session": s["session"]}))
            .map(|_| ())
            .map_err(|e| format!("{} {}", e.code, e.message))
    };
    let (below, above) = (start(6), start(5));
    println!("S5 limit 6: {below:?}; limit 5: {above:?}");
    assert_eq!(below, Ok(()));
    assert_eq!(above, Err("1004 mesh has 6 cells, limit is 5".into()));
    let _ = std::fs::remove_dir_all(&dir);
}
