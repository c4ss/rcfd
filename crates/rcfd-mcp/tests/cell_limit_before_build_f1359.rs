//! ADR 1439 (F-1359): the cell limit of a design call before a mesh is built, through `rcfd-mcp --project`: R1 and R2 (the
//! runs on the project's runner) and B1 (a candidate whose mesh is built from a recipe) of the registration. Every mesh has
//! at most 110 cells. Needs `rcfd` and `rcfd-runner` next to `rcfd-mcp`.

mod common;

use common::*;
use rcfd_project::Project;
use rcfd_workspace::Workspace;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::time::Duration;

const OVER: &str = "mesh has 110 cells, limit is 100";

/// Stops the project's runner on drop.
struct Runner(PathBuf);

impl Drop for Runner {
    fn drop(&mut self) {
        let exe = binaries().with_file_name(format!("rcfd-runner{}", std::env::consts::EXE_SUFFIX));
        let _ = rcfd_runner::client::Client::new(&self.0, exe).shutdown(Duration::from_secs(10));
    }
}

/// A project with its server, which may write beside the project too; the server ends before the runner is stopped.
struct Proj {
    m: Mcp,
    dir: PathBuf,
    _runner: Runner,
}

fn case(mesh: &str) -> String {
    format!(
        r#"title = "f1359"
[mesh]
{mesh}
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

impl Proj {
    /// The base mesh and both cases have 8 x 10 cells: `g.toml` from the generator, `c.toml` from a mesh with a recipe.
    fn new(tag: &str, limits: &[&str]) -> Proj {
        binaries();
        let root = scratch(&format!("f1359-{tag}"));
        let dir = root.join("proj");
        Project::create(&dir, tag, "test").unwrap();
        std::fs::create_dir_all(dir.join("cases")).unwrap();
        let ws = Workspace::open(&dir).unwrap();
        ws.build_mesh(&json!({"name": "cavity", "family": "cavity_2d",
            "params": {"nx": 8, "ny": 10, "lx": 1.0, "ly": 1.0}}))
            .unwrap_or_else(|e| panic!("{}", e.message));
        let write = |name: &str, mesh: &str| std::fs::write(dir.join("cases").join(name), case(mesh)).unwrap();
        write("g.toml", "generator = \"cavity_2d\"\nnx = 8\nny = 10");
        write("c.toml", "source = \"file\"\nfile = \"../meshes/cavity.rcfdmesh\"");
        let (r, d) = (root.to_string_lossy().into_owned(), dir.to_string_lossy().into_owned());
        let mut args = vec!["--root", &r, "--project", &d];
        args.extend(limits);
        let runner = Runner(dir.clone());
        let mut m = Mcp::start(&args);
        m.request("initialize", json!({"protocolVersion": "2025-06-18"}));
        Proj {
            m,
            dir,
            _runner: runner,
        }
    }

    /// `rel` from the project; `../x` is beside it.
    fn path(&self, rel: &str) -> String {
        let at = match rel.strip_prefix("../") {
            Some(beside) => self.dir.with_file_name(beside),
            None => self.dir.join(rel),
        };
        at.to_string_lossy().into_owned()
    }

    /// The study over `path` from `lo` to 11 of `base` in `folder`: its reply and its records in the order of `nx`.
    fn study(&mut self, folder: &str, base: &str, path: &str, lo: u64) -> (Value, Vec<Value>) {
        let dir = self.path(folder);
        ok(&self.m.call(
            "design_create_study",
            json!({"dir": dir, "base": self.path(base), "name": "nx",
                "parameters": [{"name": "nx", "lo": lo, "hi": 11, "path": path}],
                "objectives": [{"metric": "mean", "sense": "min"}],
                "method": {"type": "factorial", "levels": [12 - lo]}}),
        ));
        let reply = ok(&self.m.call("design_run_study", json!({"dir": dir})));
        let text = std::fs::read_to_string(Path::new(&dir).join("evaluations.jsonl")).unwrap();
        let mut records: Vec<Value> = text.lines().skip(1).map(|l| serde_json::from_str(l).unwrap()).collect();
        records.sort_by(|a, b| a["x"][0].as_f64().partial_cmp(&b["x"][0].as_f64()).unwrap());
        (reply, records)
    }

    /// The runs of the project.
    fn runs(&self) -> usize {
        std::fs::read_dir(self.dir.join("runs")).map_or(0, |d| d.flatten().filter(|e| e.path().is_dir()).count())
    }

    /// The names of the candidates' mesh files.
    fn variants(&self) -> Vec<String> {
        let names = std::fs::read_dir(self.dir.join("meshes")).unwrap().flatten();
        let mut v: Vec<String> = names
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|n| n.contains("_v") && n.ends_with(".rcfdmesh"))
            .collect();
        v.sort();
        v
    }
}

fn first(record: &Value) -> (bool, String) {
    let c = &record["conditions"][0];
    (c["ok"] == true, c["message"].as_str().unwrap_or_default().to_string())
}

fn points(map: &Value) -> Vec<(String, String)> {
    let text = |v: &Value| v.as_str().unwrap_or_default().to_string();
    let all = map["points"].as_array().unwrap();
    all.iter().map(|p| (text(&p["status"]), text(&p["message"]))).collect()
}

#[test]
fn r1_r2_a_limit_for_the_runner_and_none_by_default() {
    let map = |p: &mut Proj| {
        let a = json!({"base": p.path("cases/g.toml"), "out_dir": p.path("designs/map"),
            "points": [{"mesh.nx": 10}, {"mesh.nx": 11}]});
        ok(&p.m.call("design_run_operating_map", a))
    };
    let mut free = Proj::new("r1", &["--max-cells", "100"]);
    let (a, ra) = free.study("designs/a", "cases/g.toml", "mesh.nx", 9);
    let ma = map(&mut free);
    println!(
        "R1 {} runs, {:?}",
        free.runs(),
        ra.iter().map(first).collect::<Vec<_>>()
    );
    assert_eq!(
        (&a["evaluator"], a["runs_total"].as_u64()),
        (&json!("runner"), Some(3)),
        "R1 {a}"
    );
    assert!(ra.len() == 3 && ra.iter().all(|r| first(r).0), "R1 {ra:#?}");
    assert!(points(&ma).iter().all(|p| p.0 == "converged"), "R1 {ma}");
    assert_eq!(free.runs(), 5, "R1");

    let mut held = Proj::new("r2", &["--max-cells", "100", "--runner-max-cells", "100"]);
    let (b, rb) = held.study("designs/a", "cases/g.toml", "mesh.nx", 9);
    let mb = map(&mut held);
    println!(
        "R2 {} runs, {:?}",
        held.runs(),
        rb.iter().map(first).collect::<Vec<_>>()
    );
    assert_eq!(
        (&b["evaluator"], b["runs_total"].as_u64()),
        (&json!("runner"), Some(2)),
        "R2 {b}"
    );
    assert_eq!(first(&rb[2]), (false, OVER.to_string()), "R2");
    assert_eq!(
        rb[..2],
        ra[..2],
        "R2: the candidates up to the limit have the results of R1"
    );
    assert_eq!(points(&mb)[1], ("failed".to_string(), OVER.to_string()), "R2 {mb}");
    assert_eq!(mb["points"][0]["metrics"], ma["points"][0]["metrics"], "R2");
    assert_eq!(held.runs(), 3, "R2: no run for a case over the limit");
}

/// B1 with the study in `folder`, evaluated by `evaluator`.
fn candidate(tag: &str, limits: &[&str], folder: &str, evaluator: &str) {
    let mut p = Proj::new(tag, limits);
    let (a, r) = p.study(folder, "cases/c.toml", "recipe:cavity.nx", 10);
    println!(
        "B1 {tag}: {:?} {:?}, files {:?}",
        first(&r[0]),
        first(&r[1]),
        p.variants()
    );
    assert_eq!(a["evaluator"], evaluator, "{a}");
    assert!(first(&r[0]).0, "{r:#?}");
    assert_eq!(first(&r[1]), (false, OVER.to_string()));
    let mesh = &r[1]["mesh"];
    assert_eq!(
        (mesh["cells"].as_u64(), mesh["content_hash"].is_null()),
        (Some(110), true),
        "{mesh}"
    );
    assert_eq!(mesh["recipe"]["params"]["nx"]["value"].as_f64(), Some(11.0), "{mesh}");
    assert_eq!(p.variants().len(), 1, "only the mesh of 100 cells is written");
    let (dir, out) = (p.path(folder), p.path(&format!("{folder}-map")));
    let m = ok(&p.m.call(
        "design_run_operating_map",
        json!({"dir": dir, "params": {"nx": 11.0}, "out_dir": out,
            "points": [{"physics.nu": 0.1}, {"physics.nu": 0.2}]}),
    ));
    let want = ("failed".to_string(), OVER.to_string());
    assert_eq!(points(&m), [want.clone(), want], "{m}");
    assert_eq!((&m["evaluator"], p.variants().len()), (&json!(evaluator), 1));
}

#[test]
fn b1_a_candidates_mesh_over_the_limit_is_not_built_on_the_runner() {
    candidate("b1r", &["--runner-max-cells", "100"], "designs/a", "runner");
}

#[test]
fn b1_a_candidates_mesh_over_the_limit_is_not_built_in_the_server() {
    candidate("b1p", &["--max-cells", "100"], "../designs/a", "process");
}
