//! ADR 1376 (F-1302): the argument `design_ledger` of `design_run_study`, `design_evaluate` and `design_record`. V1 to V7, N1 and
//! N2 of the registration. "The library's lines" are what a `LedgerSink` with the same ids writes for the same store. N1
//! and N2 are the negative controls: a call that would leave the ledger wrong or without a unit is refused by name and
//! writes nothing. Every row prints its numbers and `met` or `MISSED` before its assertion. Needs `rcfd` and
//! `rcfd-runner` next to `rcfd-mcp`.

mod common;

use common::*;
use rcfd_api::design::ledger::{Fidelity, Ledger};
use rcfd_api::design::store::{CondResult, Store};
use rcfd_api::design::study::{Condition, FnEvaluator, Study};
use rcfd_api::design::study_ledger::LedgerSink;
use rcfd_api::design::tools::parse_study;
use rcfd_api::service::{Service, ServiceConfig};
use rcfd_mcp::policy::Policy;
use rcfd_mcp::McpServer;
use rcfd_project::Project;
use rcfd_workspace::Workspace;
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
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

const GENERATOR: &str = "generator = \"cavity_2d\"\nnx = 8\nny = 8\nlx = 1.0\nly = 1.0\n";
const FILE: &str = "source = \"file\"\nfile = \"../meshes/cavity.rcfdmesh\"\n";

/// The cavity of S1 on `mesh`.
fn cavity_on(mesh: &str) -> String {
    format!(
        r#"title = "f1302"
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

/// S1: three viscosities, two chained conditions.
fn s1() -> Value {
    json!({
        "name": "nu",
        "parameters": [{"name": "nu", "lo": 0.05, "hi": 0.2, "path": "physics.nu"}],
        "conditions": [
            {"label": "base"},
            {"label": "slow", "set": {"boundaries.lid.velocity_value": [0.5, 0.0, 0.0]}},
        ],
        "objectives": [{"metric": "mean", "sense": "min"}],
        "method": {"type": "factorial", "levels": [3]},
    })
}

/// S2: three built meshes, of which the first does not build.
fn s2() -> Value {
    json!({
        "name": "nx",
        "parameters": [{"name": "nx", "lo": 0, "hi": 8, "path": "recipe:cavity.nx"}],
        "objectives": [{"metric": "mean", "sense": "min"}],
        "method": {"type": "factorial", "levels": [3]},
    })
}

/// The argument for a cavity study over `param` with the unit `unit`.
fn arg(file: &str, param: &str, unit: &str) -> Value {
    json!({"file": file, "param_units": {param: unit}, "metric_units": {"mean": "m/s", "top": "m/s"}})
}

/// One server of the tools: `rcfd-mcp --project`, or one in process without a project.
enum Server {
    Project(Mcp),
    Plain(Box<McpServer>),
}

struct Proj {
    server: Server,
    dir: PathBuf,
    _runner: Option<Runner>,
}

impl Proj {
    fn folder(tag: &str) -> PathBuf {
        let dir = scratch(&format!("f1302-{tag}")).join("proj");
        Project::create(&dir, tag, "test").unwrap();
        for d in ["cases", "meshes", ".rcfd"] {
            std::fs::create_dir_all(dir.join(d)).unwrap();
        }
        std::fs::write(dir.join("cases/g.toml"), cavity_on(GENERATOR)).unwrap();
        dir
    }

    /// With `rcfd-mcp --project`.
    fn project(tag: &str) -> Proj {
        binaries();
        let dir = Proj::folder(tag);
        std::fs::write(
            dir.join(".rcfd/runner-config.json"),
            r#"{"max_runs": 2, "cpu_threads": 4, "mem_budget_mb": 65536}"#,
        )
        .unwrap();
        let runner = Some(Runner(dir.clone()));
        let mut m = Mcp::start(&["--project", &dir.to_string_lossy()]);
        m.request("initialize", json!({"protocolVersion": "2025-06-18"}));
        Proj {
            server: Server::Project(m),
            dir,
            _runner: runner,
        }
    }

    /// Without a project.
    fn plain(tag: &str) -> Proj {
        let dir = Proj::folder(tag);
        let s = McpServer::new(
            Service::new(ServiceConfig {
                root: Some(dir.clone()),
                ..Default::default()
            }),
            Policy::default(),
        );
        Proj {
            server: Server::Plain(Box::new(s)),
            dir,
            _runner: None,
        }
    }

    /// The reply of a tool, or the text of its refusal.
    fn ask(&mut self, tool: &str, args: Value) -> Result<Value, String> {
        let r = match &mut self.server {
            Server::Project(m) => m.request("tools/call", json!({"name": tool, "arguments": args})),
            Server::Plain(s) => rpc_call(s, tool, args),
        };
        if let Some(e) = r.get("error") {
            return Err(e.to_string());
        }
        let r = &r["result"];
        if r["isError"] == true {
            return Err(r["structuredContent"].to_string());
        }
        Ok(r["structuredContent"].clone())
    }

    fn call(&mut self, tool: &str, args: Value) -> Value {
        self.ask(tool, args).unwrap_or_else(|e| panic!("{tool}: {e}"))
    }

    /// Create `study` in `dir`; its signature.
    fn create(&mut self, dir: &str, case: &str, study: &Value) -> String {
        let mut a = study.clone();
        a["dir"] = json!(dir);
        a["base"] = json!(format!("cases/{case}"));
        let r = self.call("design_create_study", a);
        r["signature"].as_str().unwrap().to_string()
    }

    fn build(&self, name: &str, family: &str, params: &Value) {
        Workspace::open(&self.dir)
            .unwrap()
            .build_mesh(&json!({"name": name, "family": family, "params": params}))
            .unwrap_or_else(|e| panic!("{name}: {}", e.message));
    }

    fn at(&self, path: &str) -> PathBuf {
        self.dir.join(path)
    }

    /// The entries of the ledger `file` without their time stamps; a line that is no JSON is left out.
    fn lines(&self, file: &str) -> Vec<Value> {
        lines(&self.at(file))
    }

    /// The library's lines for the study in `dir`, the evaluator being `who` (id, version, tier).
    fn library(&self, dir: &str, study: &Value, sig: &str, who: (&str, &str, Fidelity), units: &Value) -> Vec<Value> {
        let map = |k: &str| -> BTreeMap<String, String> { serde_json::from_value(units[k].clone()).unwrap() };
        let out = self.dir.parent().unwrap().join(format!("library-{}.jsonl", who.0));
        let _ = std::fs::remove_file(&out);
        let ledger = Ledger::new(&out);
        let (def, _) = parse_study(study, PathBuf::new(), String::new()).unwrap_or_else(|e| panic!("{}", e.message));
        let none = FnEvaluator(|_: &[f64], c: &Condition| CondResult::failure(&c.label, "failed", "not used"));
        let store = Store::open_read(&self.at(dir).join("evaluations.jsonl"), sig).unwrap();
        Study::new(def, store, &none)
            .unwrap()
            .set_ledger_sink(LedgerSink {
                ledger: &ledger,
                evaluator: who.0.into(),
                evaluator_version: who.1.into(),
                fidelity: who.2,
                param_units: map("param_units"),
                metric_units: map("metric_units"),
            })
            .unwrap();
        lines(&out)
    }

    /// [`Proj::library`] for the records that rcfd evaluated.
    fn library_own(&self, dir: &str, study: &Value, sig: &str, units: &Value) -> Vec<Value> {
        self.library(dir, study, sig, ("rcfd.case", sig, Fidelity::Cfd), units)
    }
}

fn lines(file: &Path) -> Vec<Value> {
    std::fs::read_to_string(file)
        .unwrap()
        .lines()
        .filter_map(|t| {
            let mut v: Value = serde_json::from_str(t).ok()?;
            v.as_object_mut().unwrap().remove("recorded_at_ms").unwrap();
            Some(v)
        })
        .collect()
}

/// How many lines of `a` and `b` are the same text.
fn equal(a: &[Value], b: &[Value]) -> usize {
    a.iter().zip(b).filter(|(x, y)| x.to_string() == y.to_string()).count()
}

/// The (store key, condition) pairs of a ledger, each once.
fn once(l: &[Value]) -> bool {
    let mut p: Vec<String> = l
        .iter()
        .map(|e| format!("{} {}", e["provenance"]["store_key"], e["provenance"]["condition"]))
        .collect();
    let n = p.len();
    p.sort();
    p.dedup();
    p.len() == n
}

/// S1 with the argument from the start: how many lines are the library's, of how many, and how many the reply counts.
fn whole_study(p: &mut Proj) -> (usize, usize, Value) {
    let sig = p.create("designs/a", "g.toml", &s1());
    let a = arg("fan/ledger.jsonl", "nu", "m2/s");
    let r = p.call("design_run_study", json!({"dir": "designs/a", "design_ledger": a}));
    let l = p.lines("fan/ledger.jsonl");
    let want = p.library_own("designs/a", &s1(), &sig, &a);
    assert_eq!(want.len(), 6, "{r}");
    (
        equal(&l, &want),
        l.len(),
        r["design_ledger"]["entries_appended"].clone(),
    )
}

#[test]
fn v1_a_study_on_the_runner_is_logged_as_the_library_does() {
    let mut p = Proj::project("v1");
    let (same, n, said) = whole_study(&mut p);
    let ok = same == 6 && n == 6 && said == 6;
    println!(
        "V1 {same} of 6 lines equal, {n} lines, the reply says {said}: {}",
        met(ok)
    );
    assert!(ok, "V1");
}

#[test]
fn v2_v7_a_study_without_a_project_and_without_the_argument() {
    let mut p = Proj::plain("v2");
    let (same, n, said) = whole_study(&mut p);
    let v2 = same == 6 && n == 6 && said == 6;
    println!(
        "V2 {same} of 6 lines equal, {n} lines, the reply says {said}: {}",
        met(v2)
    );

    p.create("designs/b", "g.toml", &s1());
    let without = p.call("design_run_study", json!({"dir": "designs/b"}));
    p.create("designs/c", "g.toml", &s1());
    let mut with = p.call(
        "design_run_study",
        json!({"dir": "designs/c", "design_ledger": arg("c.jsonl", "nu", "m2/s")}),
    );
    let had = with.as_object_mut().unwrap().remove("design_ledger").is_some();
    let store = |d: &str| std::fs::read(p.at(d).join("evaluations.jsonl")).unwrap();
    let stores = store("designs/a") == store("designs/b") && store("designs/b") == store("designs/c");
    let plain = without.get("design_ledger").is_none() && without["evaluations_run"] == 3;
    let replies = with == without;
    let v7 = had && stores && plain && replies;
    println!(
        "V7 stores equal {stores}, replies equal {replies}, no key without the argument {plain}: {}",
        met(v7)
    );
    assert!(v2, "V2");
    assert!(v7, "V7 {with}\n{without}");
}

#[test]
fn v3_every_pair_has_one_entry() {
    let mut p = Proj::plain("v3");
    let sig = p.create("designs/a", "g.toml", &s1());
    let a = arg("a.jsonl", "nu", "m2/s");
    let run = |p: &mut Proj, max: Option<u64>, ledger: Option<&Value>, dir: &str| {
        let mut v = json!({"dir": dir});
        if let Some(m) = max {
            v["max_evaluations"] = json!(m);
        }
        if let Some(l) = ledger {
            v["design_ledger"] = l.clone();
        }
        p.call("design_run_study", v)
    };
    run(&mut p, None, None, "designs/a");
    let late = run(&mut p, None, Some(&a), "designs/a");
    let want = p.library_own("designs/a", &s1(), &sig, &a);
    let i = equal(&p.lines("a.jsonl"), &want) == 6 && late["evaluations_run"] == 0;
    let i = i && late["design_ledger"]["entries_appended"] == 6;

    let bytes = std::fs::read(p.at("a.jsonl")).unwrap();
    let again = run(&mut p, None, Some(&a), "designs/a");
    let ii = again["design_ledger"]["entries_appended"] == 0 && std::fs::read(p.at("a.jsonl")).unwrap() == bytes;

    p.create("designs/b", "g.toml", &s1());
    let b = arg("b.jsonl", "nu", "m2/s");
    let one = run(&mut p, Some(1), Some(&b), "designs/b");
    let rest = run(&mut p, None, Some(&b), "designs/b");
    let counts = (
        one["design_ledger"]["entries_appended"].clone(),
        rest["design_ledger"]["entries_appended"].clone(),
    );
    let iii = equal(&p.lines("b.jsonl"), &want) == 6 && counts == (json!(2), json!(4)) && one["state"] == "interrupted";

    let text = String::from_utf8(bytes).unwrap();
    let last = text.trim_end().rfind('\n').unwrap() + 1;
    std::fs::write(p.at("a.jsonl"), &text[..last + (text.len() - last) / 2]).unwrap();
    let mended = run(&mut p, None, Some(&a), "designs/a");
    let c = Ledger::new(&p.at("a.jsonl")).read().unwrap();
    let l = p.lines("a.jsonl");
    let iv = mended["design_ledger"]["entries_appended"] == 1 && c.entries.len() == 6 && c.skipped.len() == 1;
    let iv = iv && once(&l) && equal(&l, &want) == 6;
    let ok = i && ii && iii && iv && once(&want);
    println!(
        "V3 late {i}, again {ii}, in two calls {iii}, a torn line {iv}: {}",
        met(ok)
    );
    assert!(ok, "V3 {late}\n{again}\n{one}\n{rest}\n{mended}");
}

/// The argument with what computed the recorded metrics.
fn with_recorded(mut a: Value) -> Value {
    a["recorded"] = json!({"evaluator": "bench.lookup", "evaluator_version": "3", "fidelity": "analytic"});
    a
}

/// Metrics for a candidate computed elsewhere.
fn given() -> Value {
    json!([
        {"label": "base", "metrics": {"mean": 0.17, "top": 0.61}},
        {"label": "slow", "metrics": {"mean": 0.08, "top": 0.31}},
    ])
}

#[test]
fn v4_evaluated_and_recorded_candidates_keep_their_evaluators() {
    let mut p = Proj::plain("v4");
    let sig = p.create("designs/a", "g.toml", &s1());
    let a = arg("a.jsonl", "nu", "m2/s");
    let evaluate = |nu: f64| json!({"dir": "designs/a", "params": {"nu": nu}});
    p.call("design_evaluate", evaluate(0.05));
    let mut r = json!({"dir": "designs/a", "params": {"nu": 0.1}, "conditions": given()});
    r["design_ledger"] = with_recorded(a.clone());
    let r = p.call("design_record", r);
    let mut next = evaluate(0.2);
    next["design_ledger"] = a.clone();
    let e = p.call("design_evaluate", next);
    let mut first = evaluate(0.05);
    first["design_ledger"] = a.clone();
    let f = p.call("design_evaluate", first);
    let said = [&r, &e, &f].map(|v| v["design_ledger"]["entries_appended"].clone());
    let l = p.lines("a.jsonl");
    let kind = |l: Vec<Value>, recorded: bool| -> Vec<Value> {
        let is = |e: &Value| (e["provenance"]["source"] == "recorded") == recorded;
        l.into_iter().filter(is).collect()
    };
    let own = kind(p.library_own("designs/a", &s1(), &sig, &a), false);
    let theirs = ("bench.lookup", "3", Fidelity::Analytic);
    let theirs = kind(p.library("designs/a", &s1(), &sig, theirs, &a), true);
    let same = equal(&kind(l.clone(), false), &own) == 4 && equal(&kind(l.clone(), true), &theirs) == 2;
    let ok = same && l.len() == 6 && once(&l) && own.len() == 4 && theirs.len() == 2;
    let ok = ok && said == [json!(4), json!(2), json!(0)] && f["cached"] == true;
    println!(
        "V4 {} entries, equal by kind {same}, appended {said:?}: {}",
        l.len(),
        met(ok)
    );
    assert!(ok, "V4 {l:#?}");
}

#[test]
fn v5_a_study_over_a_build_parameter_is_logged_with_its_meshes() {
    let mut p = Proj::project("v5");
    p.build("cavity", "cavity_2d", &json!({"nx": 8, "ny": 8, "lx": 1.0, "ly": 1.0}));
    std::fs::write(p.at("cases/c.toml"), cavity_on(FILE)).unwrap();
    let sig = p.create("designs/a", "c.toml", &s2());
    let a = arg("a.jsonl", "nx", "1");
    p.call("design_run_study", json!({"dir": "designs/a", "design_ledger": a}));
    let l = p.lines("a.jsonl");
    let same = equal(&l, &p.library_own("designs/a", &s2(), &sig, &a));
    let bad = &l[0];
    let file = bad["settings"]["mesh"]["file"].as_str().unwrap_or("no mesh logged");
    // ADR 1376 amendment 1: the reason gives the path from the project, the entry the one from the case
    let file = file.rsplit('/').next().unwrap();
    let failed = bad["verdict"] == "diverged"
        && bad["geometry_hash"] == ""
        && bad["reason"].as_str().unwrap().contains(file)
        && bad["settings"]["mesh"]["recipe"]["params"]["nx"]["value"] == 0;
    let hashed = l[1..]
        .iter()
        .all(|e| e["geometry_hash"].as_str().unwrap().len() == 16 && e["verdict"] == "ok");
    let ok = same == 3 && l.len() == 3 && failed && hashed;
    println!(
        "V5 {same} of 3 lines equal, the failed one by name {failed}, the others hashed {hashed}: {}",
        met(ok)
    );
    assert!(ok, "V5 {l:#?}");
}

const FAN: &str = include_str!("../../../cases/axial_fan_sector/axial_fan_sector.toml");

/// S3's case on the built mesh `passage`, and the shipped mesh controls.
fn fan_case() -> (String, Value) {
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
    (built, Value::Object(params))
}

#[test]
fn v6_a_fan_passage_is_built_again_from_its_ledger_line() {
    let mut p = Proj::project("v6");
    let (case, params) = fan_case();
    p.build("passage", "axial_fan_sector", &params);
    std::fs::write(p.at("cases/c.toml"), case).unwrap();
    let study = json!({
        "name": "fan",
        "parameters": [
            {"name": "hub_stagger", "lo": 32.0, "hi": 38.0, "path": "recipe:passage.hub_stagger"},
            {"name": "tip_chord", "lo": 0.065, "hi": 0.075, "path": "recipe:passage.tip_chord"},
        ],
        "objectives": [{"metric": "p_in", "sense": "min"}, {"metric": "torque", "sense": "max"}],
        "method": {"type": "nsga2", "budget": 12, "pop": 4, "seed": 1},
    });
    p.create("designs/a", "c.toml", &study);
    let units = json!({
        "file": "a.jsonl", "param_units": {"hub_stagger": "deg", "tip_chord": "m"},
        "metric_units": {"p_in": "Pa", "torque": "N m", "m_in": "kg/s", "m_out": "kg/s"},
    });
    let r = p.call(
        "design_evaluate",
        json!({"dir": "designs/a", "params": {"hub_stagger": 36, "tip_chord": 0.07}, "design_ledger": units}),
    );
    let l = p.lines("a.jsonl");
    assert_eq!(l.len(), 1, "{r}");
    // from here on only the ledger's line and an empty project
    let (hash, mesh) = (&l[0]["geometry_hash"], &l[0]["settings"]["mesh"]);
    let empty = p.dir.parent().unwrap().join("empty");
    Project::create(&empty, "empty", "test").unwrap();
    let given: Map<String, Value> = mesh["recipe"]["params"]
        .as_object()
        .unwrap_or_else(|| panic!("V6 no recipe in the ledger: {}", l[0]))
        .iter()
        .filter(|(_, v)| v["default"] == false)
        .map(|(k, v)| (k.clone(), v["value"].clone()))
        .collect();
    let again = Workspace::open(&empty)
        .unwrap()
        .build_mesh(&json!({"name": "again", "family": mesh["recipe"]["family"], "params": given}))
        .unwrap_or_else(|e| panic!("{}", e.message));
    let old = p.at("cases").join(mesh["file"].as_str().unwrap());
    let read = |f: PathBuf| std::fs::read(&f).unwrap_or_else(|e| panic!("{}: {e}", f.display()));
    let bytes = read(old.clone()) == read(empty.join("meshes/again.rcfdmesh"))
        && read(old.with_extension("recipe.json")) == read(empty.join("meshes/again.recipe.json"));
    let ok = r["ok"] == true && hash.as_str().unwrap().len() == 16 && again["content_hash"] == *hash && bytes;
    println!(
        "V6 logged {hash}, built again {}, bytes equal {bytes}: {}",
        again["content_hash"],
        met(ok)
    );
    assert!(ok, "V6 {l:#?}");
}

#[test]
fn n1_what_does_not_fit_is_refused_before_anything_is_done() {
    let mut p = Proj::project("n1");
    p.build("cavity", "cavity_2d", &json!({"nx": 8, "ny": 8, "lx": 1.0, "ly": 1.0}));
    std::fs::write(p.at("cases/c.toml"), cavity_on(FILE)).unwrap();
    p.create("designs/a", "c.toml", &s2());
    let good = arg("a.jsonl", "nx", "1");
    let with = |f: &dyn Fn(&mut Value)| {
        let mut a = good.clone();
        f(&mut a);
        a
    };
    let drop_unit = |of: &'static str, name: &'static str| {
        with(&move |a| {
            a[of].as_object_mut().unwrap().remove(name).unwrap();
        })
    };
    let recorded = |key: &'static str, v: &'static str| {
        let mut a = with_recorded(good.clone());
        a["recorded"][key] = json!(v);
        a
    };
    let run = |a: Value| ("design_run_study", json!({"dir": "designs/a", "design_ledger": a}));
    let record = |a: Value, m: Value| {
        let v = json!({"dir": "designs/a", "params": {"nx": 4}, "metrics": m, "design_ledger": a});
        ("design_record", v)
    };
    let m = json!({"mean": 0.1, "top": 0.6});
    let extra = json!({"mean": 0.1, "swirl": 0.2});
    let sets = [
        (
            "no unit of the parameter",
            run(drop_unit("param_units", "nx")),
            "parameter 'nx'",
        ),
        (
            "no unit of the objective",
            run(drop_unit("metric_units", "mean")),
            "objective 'mean'",
        ),
        (
            "no unit of a report",
            run(drop_unit("metric_units", "top")),
            "recorded metric 'top'",
        ),
        (
            "an empty unit",
            run(with(&|a| a["metric_units"]["top"] = json!(""))),
            "metric_units.top",
        ),
        (
            "no file",
            run(with(&|a| drop(a.as_object_mut().unwrap().remove("file")))),
            "'file'",
        ),
        ("an unknown key", run(with(&|a| a["path"] = json!("x"))), "'path'"),
        ("outside", run(with(&|a| a["file"] = json!("../a.jsonl"))), "sandbox"),
        (
            "the study's store",
            run(with(&|a| a["file"] = json!("designs/a/evaluations.jsonl"))),
            "a file of the study itself",
        ),
        (
            "another file",
            run(with(&|a| a["file"] = json!("cases/c.toml"))),
            "has no ledger entry",
        ),
        (
            "who recorded",
            record(good.clone(), m.clone()),
            "design_ledger.recorded",
        ),
        (
            "measured",
            record(recorded("fidelity", "measured"), m.clone()),
            "fidelity",
        ),
        ("rcfd.case", record(recorded("evaluator", "rcfd.case"), m), "rcfd.case"),
        (
            "no unit of a given metric",
            record(with_recorded(good.clone()), extra),
            "recorded metric 'swirl'",
        ),
    ];
    let files = |d: &str| std::fs::read_dir(p.at(d)).map_or(0, |r| r.count());
    let case = std::fs::read(p.at("cases/c.toml")).unwrap();
    let before = (files("meshes"), files("runs"));
    let mut refused = 0;
    for (what, (tool, args), needle) in sets {
        let r = p.ask(tool, args);
        let files = |d: &str| std::fs::read_dir(p.at(d)).map_or(0, |r| r.count());
        let clean = !p.at("designs/a/evaluations.jsonl").exists()
            && !p.at("a.jsonl").exists()
            && !p.at("../a.jsonl").exists()
            && std::fs::read(p.at("cases/c.toml")).unwrap() == case
            && (files("meshes"), files("runs")) == before;
        let right = clean && r.as_ref().is_err_and(|e| e.contains(needle));
        println!("N1 {what}: {right} {r:?}");
        refused += usize::from(right);
    }
    println!("N1 {refused} of 13: {}", met(refused == 13));
    assert_eq!(refused, 13, "N1");
}

#[test]
fn n2_a_ledger_of_another_study_is_refused() {
    let mut p = Proj::plain("n2");
    p.create("designs/a", "g.toml", &s1());
    let a = arg("a.jsonl", "nu", "m2/s");
    p.call("design_run_study", json!({"dir": "designs/a", "design_ledger": a}));
    let ledger = std::fs::read(p.at("a.jsonl")).unwrap();
    let store = std::fs::read(p.at("designs/a/evaluations.jsonl")).unwrap();

    let other = cavity_on(GENERATOR).replace("nx = 8", "nx = 6");
    std::fs::write(p.at("cases/o.toml"), other).unwrap();
    p.create("designs/o", "o.toml", &s1());
    let r = p.ask("design_run_study", json!({"dir": "designs/o", "design_ledger": a}));
    let i = r.as_ref().is_err_and(|e| e.contains("another definition or base case"))
        && !p.at("designs/o/evaluations.jsonl").exists()
        && std::fs::read(p.at("a.jsonl")).unwrap() == ledger;
    println!("N2 another base case: {i} {r:?}");

    let mut all: Vec<Value> = String::from_utf8(ledger)
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect();
    all[3]["metrics"][0]["value"] = json!(0.5);
    let text: String = all.iter().map(|l| format!("{l}\n")).collect();
    std::fs::write(p.at("t.jsonl"), &text).unwrap();
    let r = p.ask(
        "design_run_study",
        json!({"dir": "designs/a", "design_ledger": arg("t.jsonl", "nu", "m2/s")}),
    );
    let ii = r
        .as_ref()
        .is_err_and(|e| e.contains("entry 3") && e.contains("are not those of the study's store"))
        && std::fs::read_to_string(p.at("t.jsonl")).unwrap() == text
        && std::fs::read(p.at("designs/a/evaluations.jsonl")).unwrap() == store;
    println!("N2 a changed value: {ii} {r:?}");

    p.create("designs/r", "g.toml", &s1());
    p.call(
        "design_record",
        json!({"dir": "designs/r", "params": {"nu": 0.1}, "conditions": given()}),
    );
    let store = std::fs::read(p.at("designs/r/evaluations.jsonl")).unwrap();
    let r = p.ask(
        "design_run_study",
        json!({"dir": "designs/r", "design_ledger": arg("r.jsonl", "nu", "m2/s")}),
    );
    let iii = r
        .as_ref()
        .is_err_and(|e| e.contains("record 0 was given to design_record"))
        && !p.at("r.jsonl").exists()
        && std::fs::read(p.at("designs/r/evaluations.jsonl")).unwrap() == store;
    println!("N2 an unlogged recorded candidate: {iii} {r:?}");
    let n = [i, ii, iii].iter().filter(|x| **x).count();
    println!("N2 {n} of 3: {}", met(n == 3));
    assert_eq!(n, 3, "N2");
}
