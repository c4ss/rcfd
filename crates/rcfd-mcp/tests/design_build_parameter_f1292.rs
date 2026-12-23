//! ADR 1371 (F-1292): a build parameter, `recipe:<mesh>.<param>`, as a design parameter. V1 to V9 and N1 to N5 of the
//! registration, through `rcfd-mcp --project`, the project's runner and `rcfd`, and in process. "The twin" is the same
//! study of the generator case over the generator's own keys. N1 to N3 are the negative controls: a candidate whose mesh
//! does not build, fails the mesh checks or is another file's fails by name, makes no run and is never scored. Every row
//! prints its numbers and `met` or `MISSED` before its assertion. Needs `rcfd` and `rcfd-runner` next to `rcfd-mcp`.

mod common;

use common::*;
use rcfd_api::case::Case;
use rcfd_api::design::case_eval::{CaseEvaluator, RunLimits};
use rcfd_api::design::ledger::{self, Fidelity, Ledger};
use rcfd_api::design::meshes::CandidateMeshes;
use rcfd_api::design::store::{CondResult, Store};
use rcfd_api::design::study::{Condition, FnEvaluator, Method, Study, StudyDef};
use rcfd_api::design::study_ledger::{ConditionModel, LedgerSink};
use rcfd_api::design::tools::parse_study;
use rcfd_api::service::{Service, ServiceConfig};
use rcfd_api::study::VariantMeshes;
use rcfd_io::native_mesh::{self, mesh_differences};
use rcfd_mcp::policy::Policy;
use rcfd_mcp::McpServer;
use rcfd_project::Project;
use rcfd_workspace::build::variant::ProjectMeshes;
use rcfd_workspace::Workspace;
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

fn met(ok: bool) -> &'static str {
    if ok {
        "met"
    } else {
        "MISSED"
    }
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

const FILE: &str = "source = \"file\"\nfile = \"../meshes/cavity.rcfdmesh\"\n";
const GENERATOR: &str = "generator = \"cavity_2d\"\nnx = 8\nny = 8\nlx = 1.0\nly = 1.0\n";

fn square(nx: u64, ny: u64) -> Value {
    json!({"nx": nx, "ny": ny, "lx": 1.0, "ly": 1.0})
}

/// The cavity of S1 on `mesh`.
fn cavity_on(mesh: &str) -> String {
    format!(
        r#"title = "f1292"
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
[reports.top]
type = "maximum"
field = "speed"
"#
    )
}

/// A study over `nx` at `path` with `levels` values from `lo` to `hi`, one condition.
fn over_nx(path: &str, lo: f64, hi: f64, levels: usize) -> Value {
    json!({
        "name": "nx", "workers": 2,
        "parameters": [{"name": "nx", "lo": lo, "hi": hi, "path": path}],
        "objectives": [{"metric": "mean", "sense": "min"}],
        "method": {"type": "factorial", "levels": [levels]},
    })
}

/// S1: 4, 10 and 16 cells, two chained conditions.
fn s1(path: &str) -> Value {
    let mut v = over_nx(path, 4.0, 16.0, 3);
    v["conditions"] = json!([
        {"label": "base"},
        {"label": "slow", "set": {"boundaries.lid.velocity_value": [0.5, 0.0, 0.0]}},
    ]);
    v
}

fn build(ws: &Workspace, name: &str, family: &str, params: &Value) -> Value {
    ws.build_mesh(&json!({"name": name, "family": family, "params": params}))
        .unwrap_or_else(|e| panic!("{name}: {}", e.message))
}

fn read_json(p: &Path) -> Value {
    serde_json::from_slice(&std::fs::read(p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))).unwrap()
}

impl Proj {
    fn new(tag: &str) -> Proj {
        binaries();
        let dir = scratch(&format!("f1292-{tag}")).join("proj");
        Project::create(&dir, tag, "test").unwrap();
        std::fs::create_dir_all(dir.join(".rcfd")).unwrap();
        std::fs::create_dir_all(dir.join("cases")).unwrap();
        std::fs::write(
            dir.join(".rcfd/runner-config.json"),
            r#"{"max_runs": 2, "cpu_threads": 4, "mem_budget_mb": 65536}"#,
        )
        .unwrap();
        let runner = Runner(dir.clone());
        let mut m = Mcp::start(&["--project", &dir.to_string_lossy()]);
        m.request("initialize", json!({"protocolVersion": "2025-06-18"}));
        Proj {
            m,
            dir,
            _runner: runner,
        }
    }

    /// A project with the base mesh `cavity`, its case `c.toml` and the generator case `g.toml`.
    fn cavity(tag: &str) -> Proj {
        let p = Proj::new(tag);
        build(&p.ws(), "cavity", "cavity_2d", &square(8, 8));
        p.case("c.toml", &cavity_on(FILE));
        p.case("g.toml", &cavity_on(GENERATOR));
        p
    }

    fn ws(&self) -> Workspace {
        Workspace::open(&self.dir).unwrap()
    }

    fn case(&self, name: &str, text: &str) {
        std::fs::write(self.dir.join("cases").join(name), text).unwrap();
    }

    fn load(&self, name: &str) -> Case {
        Case::load(self.dir.join("cases").join(name)).unwrap_or_else(|d| panic!("{d:?}"))
    }

    fn create(&mut self, dir: &str, case: &str, study: &Value) -> Value {
        let mut a = study.clone();
        a["dir"] = json!(dir);
        a["base"] = json!(format!("cases/{case}"));
        self.m.call("design_create_study", a)
    }

    fn run(&mut self, dir: &str) -> Value {
        ok(&self.m.call("design_run_study", json!({"dir": dir})))
    }

    /// Create and run a study.
    fn study(&mut self, dir: &str, case: &str, study: &Value) -> Value {
        ok(&self.create(dir, case, study));
        self.run(dir)
    }

    fn store(&self, dir: &str) -> PathBuf {
        self.dir.join(dir).join("evaluations.jsonl")
    }

    /// The records of a store: each line without its mesh, and the mesh.
    fn records(&self, dir: &str) -> Vec<(Value, Option<Value>)> {
        let text = std::fs::read_to_string(self.store(dir)).unwrap();
        text.lines()
            .skip(1)
            .map(|l| {
                let mut v: Value = serde_json::from_str(l).unwrap();
                let mesh = v.as_object_mut().unwrap().remove("mesh");
                (v, mesh)
            })
            .collect()
    }

    fn run_json(&self, run: &Value) -> Value {
        read_json(
            &self
                .dir
                .join("runs")
                .join(run["run"].as_str().unwrap())
                .join("run.json"),
        )
    }

    fn solution(&self, run: &Value) -> Vec<u8> {
        let d = self.dir.join("runs").join(run["run"].as_str().unwrap());
        std::fs::read(d.join("output/solution.vtu")).unwrap()
    }

    /// The candidates' mesh files (`<mesh>_v*`, meshes and recipes) with their bytes.
    fn variants(&self) -> BTreeMap<String, Vec<u8>> {
        std::fs::read_dir(self.dir.join("meshes"))
            .unwrap()
            .flatten()
            .filter(|e| e.file_name().to_string_lossy().contains("_v"))
            .map(|e| {
                let bytes = std::fs::read(e.path()).unwrap();
                (e.file_name().to_string_lossy().into_owned(), bytes)
            })
            .collect()
    }

    fn delete_variants(&self) {
        for f in self.variants().keys() {
            std::fs::remove_file(self.dir.join("meshes").join(f)).unwrap();
        }
    }

    /// The `mesh_built` lines of the project's journal.
    fn built_lines(&self) -> usize {
        std::fs::read_to_string(self.dir.join(".rcfd/edits.jsonl"))
            .unwrap_or_default()
            .lines()
            .filter(|l| serde_json::from_str::<Value>(l).is_ok_and(|v| v["kind"] == "mesh_built"))
            .count()
    }

    /// The path of the `mesh.file` value `file`, read from the folder of the cases.
    fn mesh_path(&self, file: &Value) -> PathBuf {
        self.dir.join("cases").join(file.as_str().unwrap())
    }
}

fn runs(v: &Value) -> Vec<Value> {
    v["runs"].as_array().cloned().unwrap_or_default()
}

fn usable(records: &[(Value, Option<Value>)]) -> bool {
    records.iter().all(|(r, _)| {
        let c = r["conditions"].as_array().unwrap();
        !c.is_empty() && c.iter().all(|c| c["ok"] == true)
    })
}

/// How many records of `a` and `b` are equal but for the mesh.
fn equal_records(a: &[(Value, Option<Value>)], b: &[(Value, Option<Value>)]) -> usize {
    a.iter().zip(b).filter(|(x, y)| x.0 == y.0 && y.1.is_none()).count()
}

/// The recorded value of the parameter `p` in the recipe of a mesh file.
fn recipe_value(path: &Path, p: &str) -> Value {
    let (recipe, _) = native_mesh::read_recipe(path).unwrap();
    recipe["steps"][0]["params"][p]["value"].clone()
}

#[test]
fn v1_v2_v4_v9_the_cavity_over_nx_is_the_generators() {
    let mut p = Proj::cavity("v1");
    let a = p.study("designs/a", "c.toml", &s1("recipe:cavity.nx"));
    let b = p.study("designs/b", "g.toml", &s1("mesh.nx"));
    let (ra, rb) = (p.records("designs/a"), p.records("designs/b"));
    let equal = equal_records(&ra, &rb);
    let mut same = 0;
    for x in runs(&a) {
        let y = runs(&b)
            .into_iter()
            .find(|y| (&y["variant"], &y["condition"]) == (&x["variant"], &x["condition"]));
        same += usize::from(y.is_some_and(|y| p.solution(&x) == p.solution(&y)));
    }
    let v1 = equal == 3 && ra.len() == 3 && rb.len() == 3 && usable(&ra) && same == 6 && a["runs_total"] == 6;
    println!(
        "V1 records equal {equal} of 3, solutions equal {same} of 6: {}",
        met(v1)
    );

    let mut named = 0;
    for x in runs(&a) {
        let rec = p.run_json(&x);
        let set: Vec<String> = serde_json::from_value(rec["settings"]["set"].clone()).unwrap();
        let file: Vec<Value> = set
            .iter()
            .filter_map(|e| serde_json::from_str(e.strip_prefix("mesh.file=")?).ok())
            .collect();
        let nx: f64 = rec["variant"]
            .as_str()
            .unwrap()
            .strip_prefix("nx=")
            .unwrap()
            .parse()
            .unwrap();
        let right = file.len() == 1 && recipe_value(&p.mesh_path(&file[0]), "nx").as_f64() == Some(nx);
        println!("V2 {} {}: {set:?}", rec["variant"], rec["condition"]);
        named += usize::from(right && !set.iter().any(|e| e.contains("recipe:")));
    }
    println!("V2 {named} of 6: {}", met(named == 6));

    let (store, lines, files) = (
        std::fs::read(p.store("designs/a")).unwrap(),
        p.built_lines(),
        p.variants(),
    );
    let again = p.run("designs/a");
    let idle = again["evaluations_run"] == 0 && again["runs_total"] == 0 && again["runs_adopted"] == 0;
    std::fs::remove_file(p.store("designs/a")).unwrap();
    let c = p.run("designs/a");
    let kept = std::fs::read(p.store("designs/a")).unwrap() == store && p.built_lines() == lines;
    let v4 = idle && c["runs_total"] == 0 && c["runs_adopted"] == 6 && kept;
    println!(
        "V4 idle {idle}, submitted {}, adopted {}, store and journal kept {kept}: {}",
        c["runs_total"],
        c["runs_adopted"],
        met(v4)
    );

    p.delete_variants();
    let d = p.run("designs/a");
    let quiet = d["evaluations_run"] == 0 && p.variants().is_empty() && p.built_lines() == lines;
    std::fs::remove_file(p.store("designs/a")).unwrap();
    let e = p.run("designs/a");
    let back = p.variants() == files && files.len() == 6 && p.built_lines() == lines + 3;
    let v9 = quiet && back && e["runs_total"] == 0 && e["runs_adopted"] == 6;
    let bytes: usize = files.values().map(Vec::len).sum();
    println!(
        "V9 nothing built for a finished study {quiet}, 3 meshes back with their bytes {back}, adopted {}; \
         {bytes} bytes for 3 meshes of 32, 80 and 128 cells: {}",
        e["runs_adopted"],
        met(v9)
    );
    assert!(v1, "V1 {a}\n{b}\n{ra:#?}\n{rb:#?}");
    assert_eq!(named, 6, "V2");
    assert!(v4, "V4 {again}\n{c}");
    assert!(v9, "V9 {d}\n{e}");
}

/// The definition of `study` as the tools read it.
fn def_of(study: &Value) -> (StudyDef, Method) {
    let (def, meta) = parse_study(study, PathBuf::new(), String::new()).unwrap_or_else(|e| panic!("{}", e.message));
    (def, meta.method)
}

/// The in-process evaluator of `case` with the meshes of its project.
fn on_built(case: &Case) -> CaseEvaluator {
    let meshes = CandidateMeshes::new(case, Arc::new(ProjectMeshes::of_case(case).unwrap())).unwrap();
    CaseEvaluator::new(case.clone(), RunLimits::default(), true).with_meshes(Some(meshes))
}

fn units(names: &[(&str, &str)]) -> BTreeMap<String, String> {
    names.iter().map(|(n, u)| (n.to_string(), u.to_string())).collect()
}

fn sink<'l>(ledger: &'l Ledger, params: &[(&str, &str)], metrics: &[(&str, &str)]) -> LedgerSink<'l> {
    LedgerSink {
        ledger,
        evaluator: "rcfd.f1292".into(),
        evaluator_version: "1".into(),
        fidelity: Fidelity::Cfd,
        param_units: units(params),
        metric_units: units(metrics),
    }
}

/// The lines of a ledger without their time stamps.
fn lines(l: &Ledger) -> Vec<Value> {
    std::fs::read_to_string(l.path())
        .unwrap()
        .lines()
        .map(|t| {
            let mut v: Value = serde_json::from_str(t).unwrap();
            v.as_object_mut().unwrap().remove("recorded_at_ms");
            v
        })
        .collect()
}

#[test]
fn v3_v7_in_process_and_in_the_ledger() {
    let p = Proj::cavity("v3");
    let out = p.dir.parent().unwrap().to_path_buf();
    let (def, method) = def_of(&s1("recipe:cavity.nx"));
    let (twin, _) = def_of(&s1("mesh.nx"));
    let ev = on_built(&p.load("c.toml"));
    let (first, second) = (
        Ledger::new(&out.join("first.jsonl")),
        Ledger::new(&out.join("second.jsonl")),
    );
    let cavity_sink = |l| sink(l, &[("nx", "1")], &[("mean", "m/s"), ("top", "m/s")]);
    let file = out.join("store.jsonl");

    let mut a = Study::new(def.clone(), Store::open(&file, "s").unwrap(), &ev).unwrap();
    a.set_ledger_sink(cavity_sink(&first)).unwrap();
    a.run(&method).unwrap();
    let gen = CaseEvaluator::new(p.load("g.toml"), RunLimits::default(), true);
    let mut b = Study::new(twin, Store::memory("t"), &gen).unwrap();
    b.run(&method).unwrap();
    let (x, y) = (a.store.records(), b.store.records());
    let equal = x.iter().zip(y).filter(|(x, y)| x == y).count();
    let v3 = equal == 3 && x.len() == 3 && y.len() == 3 && x.iter().all(|r| r.ok());
    println!("V3 records equal {equal} of 3: {}", met(v3));

    let mut c = Study::new(def.clone(), Store::open(&file, "s").unwrap(), &ev).unwrap();
    let n = c.set_ledger_sink(cavity_sink(&second)).unwrap();
    let same = lines(&first) == lines(&second) && n == 6;
    let mut e = first.read().unwrap().entries.swap_remove(0);
    let hashed = e.geometry_hash.len() == 16 && e.settings["mesh"]["recipe"]["family"] == "cavity_2d";
    let model_sink = cavity_sink(&first);
    let model = ConditionModel::of(&def, &ev, &model_sink, "base");
    let right = ledger::rerun_check(&e, &model, 0.0, 0.0);
    let digit = if e.geometry_hash.starts_with('0') { "1" } else { "0" };
    e.geometry_hash.replace_range(..1, digit);
    let wrong = ledger::rerun_check(&e, &model, 0.0, 0.0);
    let caught = !wrong.pass && wrong.problems.len() == 1 && wrong.problems[0].starts_with("geometry_hash");
    let v7 = same && hashed && right.pass && caught;
    println!(
        "V7 {n} entries, live equal to reconciled {same}, hash and recipe {hashed}, rerun {}, changed hash {:?}: {}",
        right.pass,
        wrong.problems,
        met(v7)
    );
    assert!(v3, "V3 {x:#?}\n{y:#?}");
    assert!(v7, "V7 {right:?} {:#?} {:#?}", lines(&first), lines(&second));
}

const FAN: &str = include_str!("../../../cases/axial_fan_sector/axial_fan_sector.toml");

/// S2's cases: on the built mesh `passage`, and the generator's; and the shipped mesh controls.
fn fan_cases() -> (String, String, Value) {
    let (at, end) = (FAN.find("[mesh]").unwrap(), FAN.find("[physics]").unwrap());
    let mut params = Map::new();
    for l in FAN[at..end].split_once("[mesh.fan]").unwrap().1.lines() {
        if let Some((k, v)) = l.split('#').next().unwrap().split_once('=') {
            params.insert(k.trim().into(), serde_json::from_str(v.trim()).unwrap());
        }
    }
    let twin = FAN.replace("= 1e-10", "= 1e-5")
        + r#"
[reports.p_in]
type = "area_average"
patch = "inlet"
field = "p"
[reports.torque]
type = "moment"
patch = "blade"
direction = [0.0, 0.0, 1.0]
"#;
    assert_eq!(twin.matches("= 1e-5").count(), 2, "the case's two tolerances");
    let end = twin.find("[physics]").unwrap();
    let built = format!(
        "{}[mesh]\nsource = \"file\"\nfile = \"../meshes/passage.rcfdmesh\"\n\n{}",
        &twin[..at],
        &twin[end..]
    );
    (built, twin, Value::Object(params))
}

/// S2 over the paths `at` + the parameter's name.
fn s2(at: &str) -> Value {
    json!({
        "name": "fan", "workers": 2,
        "parameters": [
            {"name": "hub_stagger", "lo": 32.0, "hi": 38.0, "path": format!("{at}hub_stagger")},
            {"name": "tip_chord", "lo": 0.065, "hi": 0.075, "path": format!("{at}tip_chord")},
        ],
        "objectives": [{"metric": "p_in", "sense": "min"}, {"metric": "torque", "sense": "max"}],
        "method": {"type": "nsga2", "budget": 12, "pop": 4, "seed": 1},
    })
}

#[test]
fn v5_v6_a_fan_passage_over_blade_angle_and_chord() {
    let mut p = Proj::new("v5");
    let (built, twin, params) = fan_cases();
    build(&p.ws(), "passage", "axial_fan_sector", &params);
    p.case("c.toml", &built);
    p.case("g.toml", &twin);
    let def = s2("recipe:passage.");
    let a = p.study("designs/a", "c.toml", &def);
    let b = p.study("designs/b", "g.toml", &s2("mesh.fan."));
    let (ra, rb) = (p.records("designs/a"), p.records("designs/b"));
    let n = ra.len();
    let equal = equal_records(&ra, &rb);
    let (mut meshes, mut files) = (0, BTreeSet::new());
    for (r, mesh) in &ra {
        let mesh = mesh.as_ref().unwrap();
        let mut g = Case::parse_toml(&twin).unwrap();
        for k in ["hub_stagger", "tip_chord"] {
            rcfd_api::study::apply_value(&mut g, &format!("mesh.fan.{k}"), &r["params"][k]).unwrap();
        }
        let want = rcfd_api::sim::build_mesh(&g).unwrap();
        let got = native_mesh::read_file(p.mesh_path(&mesh["file"]))
            .unwrap()
            .mesh
            .unwrap();
        let d = mesh_differences(&got, &want);
        println!(
            "V5 {}: {} differences, {} cells, {} bytes, {}",
            r["params"],
            d.len(),
            mesh["cells"],
            mesh["bytes"],
            r["conditions"][0]["metrics"]
        );
        meshes += usize::from(d.is_empty());
        files.insert(mesh["file"].to_string());
    }
    let same_best =
        a["best"]["index"] == b["best"]["index"] && a["best"]["index"].is_u64() && a["pareto"] == b["pareto"];
    let own = files.len() == n && p.variants().len() == 2 * n;
    let v5 = a["state"] == "complete"
        && b["state"] == "complete"
        && n >= 5
        && rb.len() == n
        && equal == n
        && usable(&ra)
        && meshes == n
        && own
        && same_best;
    let bytes: usize = p.variants().values().map(Vec::len).sum();
    println!(
        "V5 records equal {equal} of {n}, meshes equal {meshes}, a mesh of its own {own}, same best and front {same_best}, \
         {bytes} bytes of candidate meshes: {}",
        met(v5)
    );

    let none = FnEvaluator(|_: &[f64], c: &Condition| CondResult::failure(&c.label, "failed", "not used"));
    let header = std::fs::read_to_string(p.store("designs/a")).unwrap();
    let header: Value = serde_json::from_str(header.lines().next().unwrap()).unwrap();
    let store = Store::open_read(&p.store("designs/a"), header["signature"].as_str().unwrap()).unwrap();
    let out = p.dir.parent().unwrap().to_path_buf();
    let l = Ledger::new(&out.join("ledger.jsonl"));
    let metrics: Vec<(String, String)> = ra[0].0["conditions"][0]["metrics"]
        .as_object()
        .unwrap()
        .keys()
        .map(|k| (k.clone(), "SI".into()))
        .collect();
    let metrics: Vec<(&str, &str)> = metrics.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
    let entries = Study::new(def_of(&def).0, store, &none)
        .unwrap()
        .set_ledger_sink(sink(&l, &[("hub_stagger", "deg"), ("tip_chord", "m")], &metrics))
        .unwrap();
    // from here on only the ledger's lines and an empty project
    let empty = out.join("empty");
    Project::create(&empty, "empty", "test").unwrap();
    let ws = Workspace::open(&empty).unwrap();
    let mut again = 0;
    for (i, e) in lines(&l).iter().enumerate() {
        let recipe = &e["settings"]["mesh"]["recipe"];
        let given: Map<String, Value> = recipe["params"]
            .as_object()
            .unwrap()
            .iter()
            .filter(|(_, v)| v["default"] == false)
            .map(|(k, v)| (k.clone(), v["value"].clone()))
            .collect();
        let name = format!("again{i}");
        let r = build(&ws, &name, recipe["family"].as_str().unwrap(), &Value::Object(given));
        let old = p.mesh_path(&e["settings"]["mesh"]["file"]);
        let old_recipe = old.with_extension("recipe.json");
        let read = |f: &Path| std::fs::read(f).unwrap();
        let bytes = read(&old) == read(&empty.join(format!("meshes/{name}.rcfdmesh")))
            && read(&old_recipe) == read(&empty.join(format!("meshes/{name}.recipe.json")));
        println!(
            "V6 {} rebuilt {}, bytes equal {bytes}",
            e["geometry_hash"], r["content_hash"]
        );
        again += usize::from(bytes && r["content_hash"].is_string() && r["content_hash"] == e["geometry_hash"]);
    }
    let v6 = entries == n && again == n;
    println!("V6 {again} of {n} lines build their mesh again: {}", met(v6));
    assert!(v5, "V5 {a}\n{b}\n{ra:#?}\n{rb:#?}");
    assert!(v6, "V6");
}

#[test]
fn v8_maps_and_variants_have_the_candidates_mesh() {
    let mut p = Proj::cavity("v8");
    ok(&p.create("designs/a", "c.toml", &s1("recipe:cavity.nx")));
    ok(&p.create("designs/b", "g.toml", &s1("mesh.nx")));
    let mut map = |d: &str| {
        ok(&p.m.call(
            "design_run_operating_map",
            json!({
                "out_dir": format!("maps/{d}"), "dir": format!("designs/{d}"), "params": {"nx": 10},
                "axes": [{"path": "physics.nu", "values": [0.1, 0.2]}],
            }),
        ))
    };
    let (a, b) = (map("a"), map("b"));
    let rows = a["points"].as_array().unwrap();
    let good = rows.len() == 2 && rows.iter().all(|r| r["status"] == "converged") && a["points"] == b["points"];
    let mut variant = |path: &str| {
        p.m.call(
            "design_create_variant",
            json!({"dir": "designs/a", "params": {"nx": 10}, "path": path}),
        )
    };
    ok(&variant("cases/v.toml"));
    let refused = variant("other/v.toml");
    let file = p.load("v.toml").get("mesh.file").unwrap();
    let named = recipe_value(&p.mesh_path(&file), "nx") == 10;
    let refused = refused["isError"] == true && !p.dir.join("other").exists();
    let v8 = good && named && refused;
    println!(
        "V8 map rows equal {good}, variant names {file} {named}, other folder refused {refused}: {}",
        met(v8)
    );
    assert!(v8, "V8 {a}\n{b}");
}

/// Whether record `i` of the study `v` ran failed by name: no run of its candidate, not scored, `needles` in the message.
fn failed_by_name(p: &mut Proj, dir: &str, v: &Value, i: usize, needles: &[&str]) -> bool {
    let r = ok(&p.m.call("design_get_metrics", json!({"dir": dir, "index": i})));
    let message = r["message"].as_str().unwrap_or_default().to_string();
    let file = r["mesh"]["file"].as_str().unwrap_or("no mesh recorded");
    let name = file.rsplit('/').next().unwrap();
    let name = name.strip_suffix(".rcfdmesh").unwrap_or(name);
    let (param, x) = r["params"].as_object().unwrap().iter().next().unwrap();
    let variant = format!("{param}={x}");
    let ran = runs(v).iter().any(|q| q["variant"] == variant.as_str());
    let front = v["pareto"].as_array().unwrap().iter().any(|k| *k == json!(i));
    println!("  record {i} ({variant}): ran {ran}, f {}, message {message}", r["f"]);
    r["ok"] == false
        && r["f"].is_null()
        && r["feasible"] == false
        && v["best"]["index"] != json!(i)
        && !front
        && !ran
        && message.contains(name)
        && needles.iter().all(|n| message.contains(n))
}

#[test]
fn n1_a_candidate_whose_mesh_does_not_build_fails_by_name() {
    let mut p = Proj::cavity("n1");
    let a = p.study("designs/a", "c.toml", &over_nx("recipe:cavity.nx", 0.0, 8.0, 3));
    p.study("designs/b", "g.toml", &over_nx("mesh.nx", 0.0, 8.0, 3));
    let named = failed_by_name(&mut p, "designs/a", &a, 0, &["recipe:cavity.nx = 0)", "/params/nx"]);
    let (ra, rb) = (p.records("designs/a"), p.records("designs/b"));
    let mesh = ra[0].1.clone().unwrap();
    let absent = !p.mesh_path(&mesh["file"]).exists() && mesh.get("content_hash").is_none();
    let others = equal_records(&ra[1..], &rb[1..]) == 2 && ra.len() == 3 && usable(&ra[1..]);
    let n1 = named && absent && others && a["runs_total"] == 2 && a["failed"] == 1;
    println!(
        "N1 by name {named}, no file {absent}, the others equal {others}: {}",
        met(n1)
    );
    assert!(n1, "N1 {a}\n{ra:#?}\n{rb:#?}");
}

const NOZZLE: &str = r#"
[mesh]
source = "file"
file = "../meshes/nozzle.rcfdmesh"
[physics]
nu = 0.1
[boundaries.xmin]
velocity = "fixed"
velocity_value = [1.0, 0.0, 0.0]
[boundaries.xmax]
velocity = "zero_gradient"
pressure = "fixed"
[boundaries.ymin]
velocity = "fixed"
[boundaries.ymax]
velocity = "fixed"
[solver]
algorithm = "simplec"
convection = "upwind"
max_iterations = 4000
tolerance_u = 1e-6
tolerance_p = 1e-6
[reports.mean]
type = "volume_average"
field = "speed"
"#;

#[test]
fn n2_a_candidate_whose_mesh_fails_the_mesh_checks_fails_by_name() {
    let mut p = Proj::new("n2");
    let params = json!({"nx": 16, "ny": 8, "lx": 1.0, "ly": 0.5, "throat_height": 0.3});
    build(&p.ws(), "nozzle", "nozzle_2d", &params);
    p.case("c.toml", NOZZLE);
    let mut s = over_nx("recipe:nozzle.lx", 0.01, 1.0, 2);
    s["parameters"][0]["name"] = json!("lx");
    let a = p.study("designs/a", "c.toml", &s);
    let needles = ["recipe:nozzle.lx = 0.01)", "fails the mesh checks", "non-orthogonality"];
    let named = failed_by_name(&mut p, "designs/a", &a, 0, &needles);
    let ra = p.records("designs/a");
    let mesh = ra[0].1.clone().unwrap();
    let there = p.mesh_path(&mesh["file"]).is_file() && mesh["content_hash"].is_string();
    let n2 = named && there && ra.len() == 2 && usable(&ra[1..]) && a["runs_total"] == 1;
    println!("N2 by name {named}, its file kept {there}: {}", met(n2));
    assert!(n2, "N2 {a}\n{ra:#?}");
}

#[test]
fn n3_another_mesh_at_the_candidates_name_is_not_used() {
    let mut p = Proj::cavity("n3");
    let case = p.load("c.toml");
    let step = rcfd_api::built::step(&case).unwrap();
    let file = ProjectMeshes::of_case(&case)
        .unwrap()
        .place(&case, &step, &[("nx".into(), json!(4))])
        .unwrap();
    build(&p.ws(), "other", "cavity_2d", &square(16, 8));
    let at = p.mesh_path(&json!(file));
    for ext in ["rcfdmesh", "recipe.json"] {
        std::fs::copy(p.dir.join("meshes/other").with_extension(ext), at.with_extension(ext)).unwrap();
    }
    let planted = p.variants();
    let a = p.study("designs/a", "c.toml", &over_nx("recipe:cavity.nx", 4.0, 8.0, 2));
    let named = failed_by_name(
        &mut p,
        "designs/a",
        &a,
        0,
        &["recipe:cavity.nx = 4)", "another variant's"],
    );
    let ra = p.records("designs/a");
    let after = p.variants();
    let kept = planted.len() == 2 && planted.iter().all(|(k, v)| after.get(k) == Some(v));
    let n3 = named && kept && ra.len() == 2 && usable(&ra[1..]) && a["runs_total"] == 1;
    println!("N3 by name {named}, the planted files kept {kept}: {}", met(n3));
    assert!(n3, "N3 {a}\n{ra:#?}");
}

#[test]
fn n4_what_does_not_fit_is_refused_and_writes_nothing() {
    let mut p = Proj::cavity("n4");
    let good = over_nx("recipe:cavity.nx", 4.0, 8.0, 2);
    let with = |k: &str, v: Value| {
        let mut s = good.clone();
        s[k] = v;
        s
    };
    let second =
        json!([{"name": "nx", "lo": 4, "hi": 8, "targets": [{"path": "recipe:cavity.nx"}, {"path": "mesh.file"}]}]);
    let on = |path: &str, v: Value| json!([{"label": "base", "set": {(path): v}}]);
    let sets = [
        (
            "another mesh",
            "c.toml",
            over_nx("recipe:duct.nx", 4.0, 8.0, 2),
            "not 'duct'",
        ),
        (
            "unknown parameter",
            "c.toml",
            over_nx("recipe:cavity.nq", 4.0, 8.0, 2),
            "unknown parameter 'nq'",
        ),
        ("generator case", "g.toml", good.clone(), "no build recipe"),
        (
            "mesh.file target",
            "c.toml",
            with("parameters", second),
            "both choose the mesh file",
        ),
        (
            "mesh.file condition",
            "c.toml",
            with("conditions", on("mesh.file", json!("../meshes/cavity.rcfdmesh"))),
            "both choose the mesh file",
        ),
        (
            "recipe: condition",
            "c.toml",
            with("conditions", on("recipe:cavity.ny", json!(4))),
            "not a condition",
        ),
    ];
    let mut refused = 0;
    for (what, case, study, needle) in &sets {
        let r = p.create("designs/no", case, study);
        let right = r["isError"] == true && r.to_string().contains(needle) && !p.dir.join("designs/no").exists();
        println!("N4 {what}: {right} {}", r["structuredContent"]["error"]["message"]);
        refused += usize::from(right);
    }
    ok(&p.create("designs/a", "c.toml", &good));
    let s = McpServer::new(
        Service::new(ServiceConfig {
            root: Some(p.dir.clone()),
            ..Default::default()
        }),
        Policy::default(),
    );
    let r = call(&s, "design_run_study", json!({"dir": "designs/a"}));
    let right = r["isError"] == true
        && r.to_string().contains("--project")
        && !p.store("designs/a").exists()
        && p.variants().is_empty();
    println!(
        "N4 without a project: {right} {}",
        r["structuredContent"]["error"]["message"]
    );
    refused += usize::from(right);
    println!("N4 {refused} of 7: {}", met(refused == 7));
    assert_eq!(refused, 7, "N4");
}

#[test]
fn n5_a_broken_count_fails_and_another_base_mesh_is_another_study() {
    let mut p = Proj::cavity("n5");
    ok(&p.create("designs/a", "c.toml", &over_nx("recipe:cavity.nx", 4.0, 8.0, 2)));
    let r = ok(&p
        .m
        .call("design_evaluate", json!({"dir": "designs/a", "params": {"nx": 4.5}})));
    let message = r["message"].as_str().unwrap_or_default();
    let broken = r["ok"] == false
        && r["runs_total"] == 0
        && message.contains("recipe:cavity.nx = 4.5)")
        && message.contains("cavity_v")
        && p.variants().is_empty();
    println!("N5 4.5 cells: {message}");
    let store = std::fs::read(p.store("designs/a")).unwrap();
    for ext in ["rcfdmesh", "recipe.json"] {
        std::fs::remove_file(p.dir.join("meshes/cavity").with_extension(ext)).unwrap();
    }
    build(&p.ws(), "cavity", "cavity_2d", &square(8, 6));
    let r = p.m.call("design_run_study", json!({"dir": "designs/a"}));
    let other = r["isError"] == true
        && r.to_string().contains("another study definition")
        && std::fs::read(p.store("designs/a")).unwrap() == store
        && p.variants().is_empty();
    println!(
        "N5 fails by name {broken}, another base mesh refused {other}: {}",
        met(broken && other)
    );
    assert!(broken && other, "N5 {r}");
}
