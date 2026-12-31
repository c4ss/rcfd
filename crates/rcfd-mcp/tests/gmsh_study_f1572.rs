//! ADR 1758 (F-1572), checks E1 to E3, L1, L2, F1, C1, C2, N1 and the server's part of S2: a study over the numbers of a
//! Gmsh script, through `rcfd-mcp --project` and the project's runner. The shape is a duct of half axes `s` and `1 / s`,
//! so of one area, at a Reynolds number of 10; the loss is the pressure on its axis, 3 before the outlet. With fully
//! developed flow it is `(s^2 + 1 / s^2) / 2` times that of the circle.
//!
//! Gmsh is a stand-in. If `RCFD_GMSH` names one when the tests start, that one runs `duct.geo` instead (G1).
//! Needs `rcfd` and `rcfd-runner` next to `rcfd-mcp`.

mod common;

use common::*;
use rcfd_api::case::Case;
use rcfd_api::study::VariantMeshes;
use rcfd_project::Project;
use rcfd_workspace::build::variant::ProjectMeshes;
use rcfd_workspace::Workspace;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;
use std::time::Duration;

const DUCT: &str = include_str!("../../rcfd-workspace/tests/fixtures/gmsh_script/duct.geo");
const STAND_IN: &str = include_str!("../../rcfd-workspace/tests/fixtures/gmsh_script/stand_in.rs");

/// The folder of every project of this process, which is allowed, with Gmsh or its stand-in named by the setting.
fn shop() -> &'static Path {
    static DIR: OnceLock<PathBuf> = OnceLock::new();
    DIR.get_or_init(|| {
        let dir = scratch("f1572");
        match std::env::var_os("RCFD_GMSH").filter(|p| !p.is_empty()) {
            Some(real) => println!("G1: with {}", real.to_string_lossy()),
            None => {
                println!("G1 skipped: RCFD_GMSH names no Gmsh; a stand-in is used");
                let exe = dir.join(format!("gmsh{}", std::env::consts::EXE_SUFFIX));
                std::fs::write(dir.join("stand_in.rs"), STAND_IN).unwrap();
                let rustc = std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into());
                let o = Command::new(rustc)
                    .args(["--edition", "2021", "-o"])
                    .args([&exe, &dir.join("stand_in.rs")])
                    .output()
                    .expect("rustc starts");
                assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
                std::env::set_var("RCFD_GMSH", exe);
            }
        }
        std::env::set_var("RCFD_GMSH_SCRIPTS", &dir);
        dir
    })
}

/// Stops the project's runner on drop.
struct Runner(PathBuf);

impl Drop for Runner {
    fn drop(&mut self) {
        let exe = binaries().with_file_name(format!("rcfd-runner{}", std::env::consts::EXE_SUFFIX));
        let _ = rcfd_runner::client::Client::new(&self.0, exe).shutdown(Duration::from_secs(10));
    }
}

/// A project with its server; the server ends before the runner is stopped.
struct Proj {
    m: Mcp,
    dir: PathBuf,
    _runner: Runner,
}

const FLOW: &str = r#"title = "f1572"
[mesh]
source = "file"
file = "../meshes/duct.rcfdmesh"
[physics]
nu = 0.2
[boundaries.inlet]
velocity = "fixed"
velocity_value = [0.0, 0.0, 1.0]
[boundaries.outlet]
velocity = "zero_gradient"
pressure = "fixed"
[boundaries.wall]
velocity = "fixed"
[solver]
algorithm = "simplec"
tolerance_u = 1e-6
tolerance_p = 1e-6
max_iterations = 3000
[reports.loss]
type = "probe"
field = "p"
point = [0.0, 0.0, 3.0]
"#;

impl Proj {
    fn new(tag: &str) -> Proj {
        binaries();
        let dir = shop().join(tag);
        Project::create(&dir, tag, "test").unwrap();
        for d in [".rcfd", "cases", "scripts"] {
            std::fs::create_dir_all(dir.join(d)).unwrap();
        }
        let limits = r#"{"max_runs": 2, "cpu_threads": 4, "mem_budget_mb": 65536}"#;
        std::fs::write(dir.join(".rcfd/runner-config.json"), limits).unwrap();
        std::fs::write(dir.join("scripts/duct.geo"), DUCT).unwrap();
        std::fs::write(dir.join("cases/duct.toml"), FLOW).unwrap();
        let runner = Runner(dir.clone());
        let mut m = Mcp::start(&["--project", &dir.to_string_lossy()]);
        m.request("initialize", json!({"protocolVersion": "2025-06-18"}));
        Proj {
            m,
            dir,
            _runner: runner,
        }
    }

    /// The base mesh with the numbers `numbers` of the script.
    fn base(&mut self, numbers: Value) {
        let mut params = json!({"file": "scripts/duct.geo", "unit": "m"});
        for (k, v) in numbers.as_object().unwrap() {
            params[k] = v.clone();
        }
        let a = json!({"name": "duct", "family": "surface", "params": params});
        ok(&self.m.call("build_mesh", a));
    }

    fn create(&mut self, dir: &str, study: &Value) -> Value {
        let mut a = study.clone();
        a["dir"] = json!(dir);
        a["base"] = json!("cases/duct.toml");
        ok(&self.m.call("design_create_study", a))
    }

    fn run(&mut self, dir: &str, most: usize) -> Value {
        ok(&self
            .m
            .call("design_run_study", json!({"dir": dir, "max_evaluations": most})))
    }

    fn store(&self, dir: &str) -> PathBuf {
        self.dir.join(dir).join("evaluations.jsonl")
    }

    fn records(&self, dir: &str) -> Vec<Value> {
        let text = std::fs::read_to_string(self.store(dir)).unwrap();
        text.lines().skip(1).map(|l| serde_json::from_str(l).unwrap()).collect()
    }

    fn n_runs(&self) -> usize {
        std::fs::read_dir(self.dir.join("runs")).map_or(0, |d| {
            d.flatten().filter(|e| e.path().join("run.json").is_file()).count()
        })
    }
}

/// A study over `s` in [0.7, 1.6] from 1.4.
fn over_s(name: &str, constraints: Value, method: Value) -> Value {
    json!({
        "name": name,
        "parameters": [{"name": "s", "lo": 0.7, "hi": 1.6, "init": 1.4, "path": "recipe:duct.s"}],
        "objectives": [{"metric": "loss", "sense": "min"}],
        "constraints": constraints,
        "method": method,
    })
}

fn nelder_mead() -> Value {
    json!({"type": "nelder_mead", "budget": 24, "restarts": 0, "seed": 1})
}

fn height() -> Value {
    json!([{"metric": "shape:size_y", "cmp": "<=", "limit": 1.6}])
}

fn metric(record: &Value, name: &str) -> f64 {
    let m = &record["conditions"][0]["metrics"][name];
    m.as_f64().unwrap_or_else(|| panic!("{name}: {record}"))
}

/// The best record: its `s` and its loss.
fn best(p: &Proj, dir: &str, answer: &Value) -> (f64, f64, Value) {
    let r = p.records(dir)[answer["best"]["index"].as_u64().unwrap() as usize].clone();
    (r["params"]["s"].as_f64().unwrap(), metric(&r, "loss"), r)
}

/// The loss at `s`, on a mesh of its own.
fn loss_at(p: &mut Proj, dir: &str, s: f64) -> f64 {
    let at = json!({"type": "factorial", "levels": [2]});
    let mut v = over_s("one", json!([]), at);
    v["parameters"][0]["lo"] = json!(s);
    p.create(dir, &v);
    p.run(dir, 1);
    metric(&p.records(dir)[0], "loss")
}

#[test]
fn e1_the_search_finds_the_circle() {
    let mut p = Proj::new("e1");
    p.base(json!({"s": 1.4}));
    p.create("designs/a", &over_s("a", json!([]), nelder_mead()));
    let a = p.run("designs/a", 100);
    assert_eq!(a["state"], "complete", "{a}");
    let circle = loss_at(&mut p, "designs/one", 1.0);
    let (s, loss, _) = best(&p, "designs/a", &a);
    let off = loss / circle - 1.0;
    println!("E1 loss {loss} at s = {s}, circle {circle}: off by {off:e} (limit 1e-2)");
    assert!(off.abs() <= 1e-2, "E1");
}

#[test]
fn e2_e3_l1_l2_the_search_ends_on_the_limit() {
    let mut p = Proj::new("e2");
    p.base(json!({"s": 1.4}));
    p.create("designs/a", &over_s("a", height(), nelder_mead()));
    let a = p.run("designs/a", 100);
    assert_eq!(a["state"], "complete", "{a}");
    let (runs, records) = (p.n_runs(), p.records("designs/a"));
    let mut stopped = 0;
    for r in &records {
        let (c, s) = (&r["conditions"][0], r["params"]["s"].as_f64().unwrap());
        let off = (metric(r, "shape:size_y") * s / 2.0 - 1.0).abs();
        assert!(off <= 1e-9, "L1: the height at {s} is off by {off:e}");
        if 2.0 / s > 1.6 * (1.0 + 1e-12) {
            stopped += 1;
            let m = c["message"].as_str().unwrap_or_default();
            println!("L1 s = {s}: {} {m}", c["status"]);
            assert_eq!(c["status"], "shape_limit", "L1");
            assert!(m.contains("shape:size_y") && m.contains("1.6"), "L1: {m}");
        }
    }
    println!(
        "L2 {runs} runs for {} candidates, {stopped} of them stopped",
        records.len()
    );
    assert!(stopped > 0, "the search goes over the limit");
    assert_eq!(runs, records.len() - stopped, "L2");
    let (s, loss, r) = best(&p, "designs/a", &a);
    let h = metric(&r, "shape:size_y");
    println!("E2 height {h} at s = {s} (limits 1.584 to 1.6)");
    assert!((1.584..=1.6).contains(&h), "E2");
    let circle = loss_at(&mut p, "designs/one", 1.0);
    let (ratio, want) = (loss / circle, 1.101);
    println!(
        "E3 {ratio} times the circle, against {want}: off by {:e} (limit 2e-2)",
        ratio / want - 1.0
    );
    assert!((ratio / want - 1.0).abs() <= 2e-2, "E3");
}

#[test]
fn f1_a_shape_that_gmsh_refuses_is_a_failed_candidate() {
    let mut p = Proj::new("f1");
    p.base(json!({"s": 1.0, "top": 1.3}));
    let three = json!({"type": "factorial", "levels": [3]});
    p.create("designs/a", &over_s("a", json!([]), three));
    let a = p.run("designs/a", 100);
    let r = p.records("designs/a");
    let m = r[2]["conditions"][0]["message"].as_str().unwrap_or_default();
    println!("F1 {m}");
    assert!(m.contains("no shape for s = 1.6"), "F1: {}", r[2]);
    let good = |i: usize| r[i]["conditions"][0]["ok"] == true;
    assert_eq!((r.len(), good(0), good(1), good(2)), (3, true, true, false), "F1");
    assert!(
        a["state"] == "complete" && a["failed"] == 1 && p.n_runs() == 2,
        "F1: {a}"
    );
}

/// The records without the names of runs and the times.
fn plain(mut v: Value) -> Value {
    fn go(v: &mut Value) {
        match v {
            Value::Object(m) => {
                m.retain(|k, _| !matches!(k.as_str(), "run" | "runs" | "time" | "seconds" | "wall_s" | "at"));
                m.values_mut().for_each(go);
            }
            Value::Array(a) => a.iter_mut().for_each(go),
            _ => {}
        }
    }
    go(&mut v);
    v
}

#[test]
fn c1_c2_a_study_goes_on_and_a_changed_script_is_another_study() {
    let mut both = Vec::new();
    for (tag, first) in [("c1-whole", 100), ("c1-parts", 5)] {
        let mut p = Proj::new(tag);
        p.base(json!({"s": 1.4}));
        p.create("designs/a", &over_s("a", height(), nelder_mead()));
        let a = p.run("designs/a", first);
        if first == 5 {
            assert_eq!(
                (&a["state"], p.records("designs/a").len()),
                (&json!("interrupted"), 5),
                "C1: {a}"
            );
            assert_eq!(p.run("designs/a", 100)["state"], "complete", "C1");
        }
        both.push((p.records("designs/a"), p));
    }
    let [(whole, _), (parts, p)] = &mut both[..] else {
        unreachable!()
    };
    println!("C1 {} records against {}", parts.len(), whole.len());
    assert_eq!(plain(json!(parts)), plain(json!(whole)), "C1");

    let before = std::fs::read(p.store("designs/a")).unwrap();
    std::fs::write(p.dir.join("scripts/duct.geo"), format!("{DUCT} ")).unwrap();
    for (tool, more) in [
        ("design_run_study", json!({})),
        ("design_evaluate", json!({"params": {"s": 1.1}})),
    ] {
        let mut a = more;
        a["dir"] = json!("designs/a");
        let r = p.m.call(tool, a).to_string();
        println!("C2 {tool}: {r}");
        assert!(r.contains("is not the script") && r.contains("new study"), "C2");
    }
    for f in ["meshes/duct.rcfdmesh", "meshes/duct.recipe.json"] {
        std::fs::remove_file(p.dir.join(f)).unwrap();
    }
    p.base(json!({"s": 1.4}));
    let r = p.m.call("design_run_study", json!({"dir": "designs/a"}));
    println!("C2 with the base mesh of the new script: {r}");
    assert_eq!(r["isError"], true, "C2");
    assert_eq!(before, std::fs::read(p.store("designs/a")).unwrap(), "C2: the store");
}

#[test]
fn s2_no_tool_sets_the_folders() {
    let p = Proj::new("s2");
    let tools = server(&p.dir, rcfd_mcp::policy::Policy::default())
        .handle(&json!({"jsonrpc": "2.0", "id": 1, "method": "tools/list"}))
        .unwrap()
        .to_string();
    assert!(tools.len() > 1000 && !tools.contains("GMSH"), "S2");
    let mut child = Command::new(binaries())
        .args(["--project", &p.dir.to_string_lossy()])
        .env_remove("RCFD_GMSH_SCRIPTS")
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let args = json!({"name": "duct", "family": "surface", "params": {"file": "scripts/duct.geo", "unit": "m"}});
    let first = json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {"protocolVersion": "2025-06-18"}});
    let call = json!({
        "jsonrpc": "2.0", "id": 2, "method": "tools/call", "params": {"name": "build_mesh", "arguments": args},
    });
    use std::io::Write as _;
    writeln!(child.stdin.take().unwrap(), "{first}\n{call}").unwrap();
    let said = String::from_utf8(child.wait_with_output().unwrap().stdout).unwrap();
    println!("S2 {}", said.lines().last().unwrap_or_default());
    assert!(said.contains("no Gmsh script is allowed to run"), "S2: {said}");
    assert!(!p.dir.join("meshes/duct.rcfdmesh").exists(), "S2");
}

/// N1, amendment 2: what the base (a37d384dc) wrote for a study over a build parameter of a generator family and for one
/// over a setting.
#[test]
fn n1_signatures_and_mesh_names_are_those_of_the_base() {
    let dir = shop().join("n1");
    Project::create(&dir, "n1", "test").unwrap();
    std::fs::create_dir_all(dir.join("cases")).unwrap();
    let ws = Workspace::open(&dir).unwrap();
    let square = json!({"nx": 8, "ny": 8, "lx": 1.0, "ly": 1.0});
    ws.build_mesh(&json!({"name": "cavity", "family": "cavity_2d", "params": square}))
        .unwrap();
    let case = "[mesh]\nsource = \"file\"\nfile = \"../meshes/cavity.rcfdmesh\"\n[physics]\nnu = 0.1\n";
    std::fs::write(dir.join("cases/c.toml"), case).unwrap();
    let s = server(&dir, rcfd_mcp::policy::Policy::default());
    let mut got = Vec::new();
    for (name, path, lo, hi) in [("nx", "recipe:cavity.nx", 4.0, 16.0), ("nu", "physics.nu", 0.1, 0.2)] {
        let r = ok(&call(
            &s,
            "design_create_study",
            json!({
                "dir": format!("designs/{name}"), "base": "cases/c.toml", "name": name,
                "parameters": [{"name": name, "lo": lo, "hi": hi, "path": path}],
                "objectives": [{"metric": "mean", "sense": "min"}],
                "method": {"type": "factorial", "levels": [3]},
            }),
        ));
        got.push(r["signature"].as_str().unwrap().to_string());
    }
    let base = Case::load(dir.join("cases/c.toml")).unwrap();
    let step = rcfd_api::built::step(&base).unwrap();
    let meshes = ProjectMeshes::of_case(&base).unwrap();
    got.push(meshes.place(&base, &step, &[("nx".into(), json!(4))]).unwrap());
    println!("N1 {got:?}");
    assert_eq!(
        got,
        [
            "c0fd0e2c3affce82",
            "270cef63751084f4",
            "../meshes/cavity_v62ff2e2cdd5367f0.rcfdmesh"
        ],
        "N1"
    );
}
