//! ADR 1407 (F-1334): `design_run_study`, `design_evaluate` and `design_run_operating_map` show the rule diagnostics of
//! `rcfd check` for the cases they run, in the server process (E1 to E7) and on the project's runner (P1 to P7); a list that is
//! not the whole one is named in `rules_incomplete`.
//! Needs `rcfd` and `rcfd-runner` next to `rcfd-mcp` (one cargo build profile).

mod common;

use common::*;
use rcfd_api::service::{Service, ServiceConfig};
use rcfd_mcp::policy::Policy;
use rcfd_mcp::McpServer;
use rcfd_project::Project;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

const STEADY: &str = "algorithm = \"simplec\"\nmax_iterations = 3";
const LOOSE: &str = "algorithm = \"simplec\"\nmax_iterations = 3\ntolerance_u = 0.1";
/// Converges, so that a second study can adopt its runs.
const QUICK: &str = "algorithm = \"simplec\"\nmax_iterations = 2000\ntolerance_u = 0.05";
const MEAN: &str = "[reports.mean]\ntype = \"volume_average\"\nfield = \"ux\"\nconductivity = 1.0\n";
const NU: &str = "physics.nu";
const TOL: &str = "solver.tolerance_u";

/// A channel with the lines `solver` of its solver table and `tail` at the end.
fn channel(solver: &str, tail: &str) -> String {
    format!(
        "[mesh]\ngenerator = \"box_2d\"\nnx = 20\nny = 10\nlx = 2.0\nly = 1.0\n[physics]\nnu = 0.01\n\
         [initial]\nvelocity = [1.0, 0.0, 0.0]\n\
         [boundaries.xmin]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\n\
         [boundaries.xmax]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\n\
         [boundaries.ymin]\nvelocity = \"fixed\"\n[boundaries.ymax]\nvelocity = \"fixed\"\n[solver]\n{solver}\n{tail}"
    )
}

/// The cylinder of the wind-tunnel project on a finer mesh, two steps long: SV301, a computed rule.
fn cylinder() -> String {
    let f = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../example-projects/wind-tunnel/cases/cylinder-re100.toml");
    let mut t = std::fs::read_to_string(f).unwrap().replace("\r\n", "\n");
    for (from, to) in [
        ("nx = 64\nny = 48", "nx = 64\nny = 256"),
        ("dt = 0.0625 ", "dt = 0.015625 "),
        ("end_time = 80.0", "end_time = 0.03125"),
    ] {
        assert_eq!(t.matches(from).count(), 1, "{from}");
        t = t.replace(from, to);
    }
    t
}

/// The family cases: a static warning, a static information, the rotated mesh, a computed warning.
fn families() -> [(&'static str, String); 4] {
    let turned = "[mesh.transform]\nrotate_z_deg = 5.0\n[reports.spot]\ntype = \"probe\"\nfield = \"ux\"\npoint = [1.0, 0.5, 0.0]\n";
    [
        ("SV105", channel(LOOSE, "")),
        ("SV203", channel(STEADY, MEAN)),
        ("MT101", channel(STEADY, turned)),
        ("SV301", cylinder()),
    ]
}

/// The tools of one server over the folder `dir`, in process or, with `--project`, on the runner.
struct Tools {
    dir: PathBuf,
    process: Option<McpServer>,
    project: Option<Mcp>,
}

impl Tools {
    fn process(name: &str) -> Tools {
        let dir = scratch(&format!("f1334-{name}"));
        let cfg = ServiceConfig {
            root: Some(dir.clone()),
            ..Default::default()
        };
        Tools {
            process: Some(McpServer::new(Service::new(cfg), Policy::default())),
            project: None,
            dir,
        }
    }

    fn project(name: &str) -> Tools {
        binaries();
        let dir = scratch(&format!("f1334-{name}")).join("proj");
        Project::create(&dir, name, "test").unwrap();
        std::fs::create_dir_all(dir.join(".rcfd")).unwrap();
        std::fs::write(
            dir.join(".rcfd/runner-config.json"),
            r#"{"max_runs": 2, "cpu_threads": 4, "mem_budget_mb": 65536}"#,
        )
        .unwrap();
        let mut m = Mcp::start(&["--project", &dir.to_string_lossy()]);
        m.request("initialize", json!({"protocolVersion": "2025-06-18"}));
        Tools {
            process: None,
            project: Some(m),
            dir,
        }
    }

    fn call(&mut self, tool: &str, args: Value) -> Value {
        match (&self.process, &mut self.project) {
            (Some(s), _) => ok(&call(s, tool, args)),
            (_, Some(m)) => ok(&m.call(tool, args)),
            _ => unreachable!(),
        }
    }

    fn write(&self, name: &str, text: &str) -> String {
        std::fs::write(self.dir.join(name), text).unwrap();
        name.to_string()
    }

    /// A study in `dir` of the levels `n` of `path` between `lo` and `hi`; its reply.
    fn study(&mut self, dir: &str, base: &str, (path, lo, hi, n): (&str, f64, f64, usize), extra: Value) -> Value {
        let mut a = json!({
            "dir": dir, "base": base, "name": "s",
            "parameters": [{"name": "p", "lo": lo, "hi": hi, "path": path}],
            "objectives": [{"metric": "mean", "sense": "min"}],
            "method": {"type": "factorial", "levels": [n]}, "workers": 2
        });
        for (k, v) in extra.as_object().unwrap() {
            a[k] = v.clone();
        }
        self.call("design_create_study", a);
        self.call("design_run_study", json!({"dir": dir}))
    }

    /// The value of the parameter in evaluation `i`.
    fn param(&mut self, dir: &str, i: usize) -> Value {
        self.call("design_get_metrics", json!({"dir": dir, "index": i}))["params"]["p"].clone()
    }

    /// The ids `rcfd check` shows for `case` with the settings `set`, in order.
    fn checked(&self, case: &str, set: &[(&str, &Value)]) -> Vec<String> {
        let mut c = Command::new(binaries().with_file_name(format!("rcfd{}", std::env::consts::EXE_SUFFIX)));
        c.args(["check", case, "--json"]).current_dir(&self.dir);
        for (p, v) in set {
            c.args(["--set", &format!("{p}={v}")]);
        }
        let o = c.output().unwrap();
        let v: Value = serde_json::from_slice(&o.stdout).unwrap_or_else(|e| panic!("{e}: {o:?}"));
        assert!(v["rules"].is_array(), "{v}");
        ids(&v["rules"], &|_| true)
    }

    fn end(self) {
        let dir = self.dir.clone();
        drop(self);
        let _ = std::fs::remove_dir_all(&dir);
    }
}

/// Stops the project's server and runner, also when a check fails.
impl Drop for Tools {
    fn drop(&mut self) {
        if self.project.take().is_some() {
            let exe = binaries().with_file_name(format!("rcfd-runner{}", std::env::consts::EXE_SUFFIX));
            let _ = rcfd_runner::client::Client::new(&self.dir, exe).shutdown(Duration::from_secs(10));
        }
    }
}

fn ids(rules: &Value, on: &dyn Fn(&Value) -> bool) -> Vec<String> {
    let list = rules.as_array().into_iter().flatten().filter(|r| on(r));
    list.map(|r| r["id"].as_str().unwrap().to_string()).collect()
}

/// The ids of the reply `v` that apply to `who`; an entry without `points` applies to all. Every (id, path) stands once.
fn applying(v: &Value, who: &Value) -> Vec<String> {
    let rules = &v["rules"];
    for (i, r) in rules.as_array().into_iter().flatten().enumerate() {
        let twice = |x: &Value| x["id"] == r["id"] && x["path"] == r["path"];
        assert!(
            !rules.as_array().unwrap()[..i].iter().any(twice),
            "listed twice: {rules}"
        );
    }
    ids(rules, &|r| {
        r.get("points").is_none_or(|p| p.as_array().unwrap().contains(who))
    })
}

fn at(index: usize, condition: &str) -> Value {
    json!({"index": index, "condition": condition})
}

/// Every whole list: no field that says otherwise.
fn whole(v: &Value) {
    assert!(v.get("rules_incomplete").is_none(), "{v}");
}

fn entry<'a>(v: &'a Value, id: &str) -> &'a Value {
    let list = v["rules"].as_array().unwrap_or_else(|| panic!("no rules: {v}"));
    list.iter()
        .find(|r| r["id"] == id)
        .unwrap_or_else(|| panic!("no {id}: {v}"))
}

const VISC: (&str, f64, f64, usize) = (NU, 0.01, 0.012, 3);

/// E1: a study of three values and one more candidate, for each family case.
fn each_family(t: &mut Tools) {
    for (id, text) in families() {
        let case = t.write(&format!("{id}.toml"), &text);
        let v = t.study(id, &case, VISC, json!({}));
        println!("E1 {id}: {}", v["rules"]);
        assert_eq!(v["evaluations_run"], 3, "{v}");
        whole(&v);
        for i in 0..3 {
            let p = t.param(id, i);
            let want = t.checked(&case, &[(NU, &p)]);
            assert!(want.iter().any(|x| x == id), "{want:?}");
            assert_eq!(applying(&v, &at(i, "base")), want, "E1 {id} {i}: {v}");
        }
        let v = t.call("design_evaluate", json!({"dir": id, "params": {"p": 0.0115}}));
        whole(&v);
        assert_eq!(v["evaluations_run"], 1);
        assert_eq!(
            ids(&v["rules"], &|r| r.get("points").is_none()),
            t.checked(&case, &[(NU, &json!(0.0115))]),
            "E1 {id}: {v}"
        );
    }
}

/// E2 and E3: a rule at some points only, and a rule in one condition only.
fn differing(t: &mut Tools) {
    let case = t.write("differ.toml", &channel(STEADY, MEAN));
    let v = t.study("differ", &case, (TOL, 1e-7, 0.05, 3), json!({}));
    println!("E2 {}", v["rules"]);
    whole(&v);
    let mut on = Vec::new();
    for i in 0..3 {
        let p = t.param("differ", i);
        let want = t.checked(&case, &[(TOL, &p)]);
        assert_eq!(applying(&v, &at(i, "base")), want, "E2 {i}: {v}");
        if want.iter().any(|x| x == "SV105") {
            on.push(at(i, "base"));
        }
    }
    assert!(!on.is_empty() && on.len() < 3, "E2 {on:?}");
    assert_eq!(entry(&v, "SV105")["points"], json!(on));
    assert!(entry(&v, "SV203").get("points").is_none());

    let conds = json!({"conditions": [{"label": "tight"}, {"label": "loose", "set": {TOL: 0.05}}]});
    let v = t.study("conds", &case, (NU, 0.01, 0.012, 2), conds);
    println!("E3 {}", v["rules"]);
    whole(&v);
    for i in 0..2 {
        let p = t.param("conds", i);
        let loose = json!(0.05);
        assert_eq!(applying(&v, &at(i, "tight")), t.checked(&case, &[(NU, &p)]), "E3 {v}");
        let want = t.checked(&case, &[(NU, &p), (TOL, &loose)]);
        assert_eq!(applying(&v, &at(i, "loose")), want, "E3 {v}");
    }
    assert_eq!(entry(&v, "SV105")["points"], json!([at(0, "loose"), at(1, "loose")]));
    assert!(entry(&v, "SV203").get("points").is_none());
}

/// E4: a mesh file that the rule SV011 refuses, in one condition.
fn refused(t: &mut Tools) -> Value {
    use rcfd_mesh::gen::{channel as flat, warp, Grading};
    let mut names = Vec::new();
    for (name, deg) in [("straight", 0f64), ("sheared", 86f64)] {
        let m = flat([16, 20, 1], [2.0, 1.0, 1.0], [Grading::Uniform; 3], true).unwrap();
        let s = deg.to_radians().tan();
        let m = warp(&m, |p| [p[0] + s * p[1], p[1], p[2]]).unwrap();
        rcfd_io::openfoam::write_dir(&m, t.dir.join(name)).unwrap();
        names.push(t.dir.join(name).display().to_string().replace('\\', "/"));
    }
    let text = format!(
        "[mesh]\nsource = \"file\"\nfile = \"{}\"\n[physics]\nnu = 0.01\n\
         [boundaries.inlet]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\n\
         [boundaries.outlet]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\n\
         [boundaries.walls]\nvelocity = \"fixed\"\n[solver]\n{STEADY}\n",
        names[0]
    );
    let case = t.write("refused.toml", &text);
    let sheared = json!(names[1]);
    let conds = json!({"conditions": [{"label": "straight"}, {"label": "sheared", "set": {"mesh.file": sheared}}]});
    let v = t.study("refused", &case, (NU, 0.01, 0.012, 2), conds);
    println!("E4 {}", v["rules"]);
    whole(&v);
    let r = entry(&v, "SV011");
    assert_eq!(r["severity"], "error");
    assert_eq!(r["points"], json!([at(0, "sheared"), at(1, "sheared")]));
    let want = t.checked(&case, &[(NU, &json!(0.01)), ("mesh.file", &sheared)]);
    assert_eq!(applying(&v, &at(0, "sheared")), want, "E4 {v}");
    let rec = t.call("design_get_metrics", json!({"dir": "refused", "index": 0}));
    assert_eq!(rec["conditions"][1]["status"], "failed", "E4 {rec}");
    rec["conditions"][1].clone()
}

/// E5: the operating map.
fn maps(t: &mut Tools) {
    for (id, text) in families() {
        let case = t.write(&format!("{id}.toml"), &text);
        let nu = [0.01, 0.011, 0.012];
        let args = json!({"base": case, "out_dir": format!("map-{id}"), "axes": [{"path": NU, "values": nu}]});
        let v = t.call("design_run_operating_map", args.clone());
        println!("E5 {id}: {}", v["rules"]);
        whole(&v);
        for (i, x) in nu.iter().enumerate() {
            let want = t.checked(&case, &[(NU, &json!(x))]);
            assert!(want.iter().any(|x| x == id));
            assert_eq!(applying(&v, &json!(i)), want, "E5 {id} {i}: {v}");
        }
        // E6: the stored table brings none
        let v = t.call("design_run_operating_map", args);
        assert_eq!((&v["cached"], v.get("rules")), (&json!(true), None));
    }
    let case = t.write("differ.toml", &channel(STEADY, MEAN));
    let args = json!({"base": case, "out_dir": "map-differ", "axes": [{"path": TOL, "values": [1e-7, 0.05, 0.05]}]});
    let v = t.call("design_run_operating_map", args);
    whole(&v);
    assert_eq!(entry(&v, "SV105")["points"], json!([1, 2]), "E5 {v}");
    assert!(entry(&v, "SV203").get("points").is_none());
}

/// E6: a clean case and a stored evaluation have no field `rules`.
fn none(t: &mut Tools) {
    let clean = t.write("clean.toml", &channel(STEADY, ""));
    let loose = t.write("loose.toml", &channel(LOOSE, ""));
    let v = t.study("clean", &clean, VISC, json!({}));
    assert!(v.get("rules").is_none() && v["evaluations_run"] == 3, "E6 {v}");
    whole(&v);
    let v = t.study("loose", &loose, VISC, json!({}));
    assert_eq!(applying(&v, &at(0, "base")), ["SV105"]);
    let v = t.call("design_run_study", json!({"dir": "loose"}));
    assert!(v.get("rules").is_none() && v["evaluations_run"] == 0, "E6 {v}");
    let p = t.param("loose", 1);
    let v = t.call("design_evaluate", json!({"dir": "loose", "params": {"p": p}}));
    assert!(v.get("rules").is_none() && v["cached"] == true, "E6 {v}");
}

#[test]
fn e1_e5_in_process_as_rcfd_check() {
    let mut t = Tools::process("e1");
    each_family(&mut t);
    maps(&mut t);
    t.end();
}

#[test]
fn e2_e3_e4_e6_e7_in_process() {
    let mut t = Tools::process("e2");
    differing(&mut t);
    let r = refused(&mut t);
    assert!(r["message"].as_str().unwrap().starts_with("mesh error: "), "E4 {r}");
    none(&mut t);
    // E7: the service itself, with one and with three workers
    let svc = Service::new(ServiceConfig {
        root: Some(t.dir.clone()),
        ..Default::default()
    });
    let mut seen = Vec::new();
    for n in [1, 3] {
        let dir = format!("workers{n}");
        let a = json!({
            "dir": dir, "base": "differ.toml", "name": "s", "workers": n,
            "parameters": [{"name": "p", "lo": 1e-7, "hi": 0.05, "path": TOL}],
            "objectives": [{"metric": "mean", "sense": "min"}], "method": {"type": "factorial", "levels": [3]}
        });
        svc.call("design.create_study", &a).unwrap();
        let v = svc.call("design.run_study", &json!({"dir": dir})).unwrap();
        assert_eq!(v["rules"].as_array().unwrap().len(), 2, "E7 {v}");
        seen.push(v["rules"].to_string());
    }
    assert_eq!(seen[0], seen[1], "E7");
    t.end();
}

#[test]
fn p1_p2_project_as_rcfd_check() {
    let mut t = Tools::project("p1");
    each_family(&mut t);
    differing(&mut t);
    maps(&mut t);
    none(&mut t);
    let r = refused(&mut t);
    println!("P2 {r}");
    t.end();
}

/// P7: a base case outside the project is evaluated in the server process.
#[test]
fn p7_a_base_case_outside_the_project() {
    let mut t = Tools::project("p7");
    let root = t.dir.parent().unwrap().to_path_buf();
    let (root_arg, proj) = (root.to_string_lossy().to_string(), t.dir.to_string_lossy().to_string());
    t.project = None;
    let mut m = Mcp::start(&["--project", &proj, "--root", &root_arg]);
    m.request("initialize", json!({"protocolVersion": "2025-06-18"}));
    t.project = Some(m);
    t.dir = root;
    let case = t.write("outside.toml", &channel(LOOSE, MEAN));
    let v = t.study("proj/designs/o", &case, VISC, json!({}));
    println!("P7 {v}");
    assert_eq!(v["evaluator"], "process", "{v}");
    whole(&v);
    for i in 0..3 {
        let p = t.param("proj/designs/o", i);
        assert_eq!(applying(&v, &at(i, "base")), t.checked(&case, &[(NU, &p)]), "P7 {v}");
    }
    t.project = None;
    let _ = std::fs::remove_dir_all(&t.dir);
}

/// The study of P3 to P6: two conditions, SV105 and SV203 in both; its reply.
fn quick(t: &mut Tools, dir: &str) -> Value {
    let case = t.write("quick.toml", &channel(QUICK, MEAN));
    let conds = json!({"conditions": [{"label": "a"}, {"label": "b", "set": {NU: 0.02}}]});
    t.study(dir, &case, (NU, 0.01, 0.012, 2), conds)
}

/// The run folders of the project.
fn runs(t: &Tools) -> Vec<PathBuf> {
    let rd = std::fs::read_dir(t.dir.join("runs")).unwrap();
    rd.map(|e| e.unwrap().path())
        .filter(|p| p.join("run.json").is_file())
        .collect()
}

#[test]
fn p3_p6_adopted_runs_and_missing_lists() {
    let mut t = Tools::project("p3");
    let v = quick(&mut t, "q");
    println!("P3 {v}");
    let all = [at(0, "a"), at(0, "b"), at(1, "a"), at(1, "b")];
    let whole_list = |v: &Value| {
        whole(v);
        for p in &all {
            assert_eq!(applying(v, p), ["SV105", "SV203"], "P3 {v}");
        }
    };
    whole_list(&v);
    assert_eq!(t.checked("quick.toml", &[]), ["SV105", "SV203"]);
    let continued = v["runs"].as_array().unwrap().iter();
    assert_eq!(continued.filter(|r| r.get("continue_from").is_some()).count(), 2, "{v}");
    // the study's store is gone, so its runs are adopted
    let again = |t: &mut Tools| {
        std::fs::remove_file(t.dir.join("q/evaluations.jsonl")).unwrap();
        let v = t.call("design_run_study", json!({"dir": "q"}));
        assert_eq!((&v["runs_adopted"], &v["runs_total"]), (&json!(4), &json!(0)), "{v}");
        v
    };
    whole_list(&again(&mut t));

    // P4, P5: every run without the list, in three ways
    let short = |v: &Value, source: &str, reason: &str| {
        let list = v["rules_incomplete"].as_array().unwrap_or_else(|| panic!("{v}"));
        let named: Vec<Value> = list
            .iter()
            .map(|e| json!({"index": e["index"], "condition": e["condition"]}))
            .collect();
        assert_eq!(named, all, "{v}");
        for e in list {
            let why = e["reason"].as_str().unwrap();
            assert!(e["source"] == source && why.contains(reason), "{e}");
        }
    };
    type Change<'a> = &'a dyn Fn(&Path);
    let ways: [(&str, Change); 3] = [
        ("check.json has no field rules", &|f| {
            let mut v: Value = serde_json::from_slice(&std::fs::read(f).unwrap()).unwrap();
            v.as_object_mut().unwrap().remove("rules").unwrap();
            std::fs::write(f, v.to_string()).unwrap();
        }),
        ("check.json holds no whole check event", &|f| {
            let b = std::fs::read(f).unwrap();
            std::fs::write(f, &b[..b.len() / 2]).unwrap();
        }),
        ("check.json cannot be read", &|f| std::fs::remove_file(f).unwrap()),
    ];
    for (reason, change) in ways {
        for r in runs(&t) {
            change(&r.join("check.json"));
        }
        let v = again(&mut t);
        println!("P4 {} {}", v["rules"], v["rules_incomplete"]);
        short(&v, "run_start", reason);
        for p in &all {
            assert_eq!(applying(&v, p), ["SV105"], "P4 {v}");
        }
    }
    // P6
    for r in runs(&t) {
        std::fs::remove_file(r.join("solver-status.jsonl")).unwrap();
    }
    let v = again(&mut t);
    assert!(v.get("rules").is_none(), "P6 {v}");
    short(&v, "none", "check.json cannot be read");
    t.end();
}
