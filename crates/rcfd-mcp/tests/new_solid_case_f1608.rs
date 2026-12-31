//! ADR 1695 (F-1608): `new_case` and `start_run` with `new_case` make a solid case, through `rcfd-mcp` with the real
//! runner. Needs `rcfd`, `rcfd-runner` and `rcfd-solid-run` next to `rcfd-mcp`.

mod common;

use common::{binaries, cavity, scratch, Mcp};
use rcfd_project::records::hash_bytes;
use rcfd_project::Project;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::process::Command;
use std::time::{Duration, Instant};

/// A clamped steel bar pulled down at its tip.
const BAR: &str = "[mesh]\nelement = \"hex8\"\nlengths = [2.0, 0.5, 0.5]\ndivisions = [4, 1, 1]\n\n\
    [materials.steel]\nyoungs_modulus = 2.0e9\npoisson_ratio = 0.3\ndensity = 7850.0\n\n\
    [constraints.clamp]\nset = \"xmin\"\ncomponents = [\"x\", \"y\", \"z\"]\n\n\
    [loads.tip]\nkind = \"traction\"\nset = \"xmax\"\ntraction = [0.0, 0.0, -1.0e5]\n";

/// A project with a server on it; its runner is ended on drop.
struct Place {
    dir: PathBuf,
    c: Mcp,
}

impl Place {
    fn new(name: &str) -> Place {
        let dir = scratch(name).join("proj");
        Project::create(&dir, name, "test").unwrap();
        std::fs::create_dir_all(dir.join("cases")).unwrap();
        let d = dir.to_string_lossy().to_string();
        let c = Mcp::start(&["--project", &d, "--root", &d]);
        Place { dir, c }
    }

    fn ok(&mut self, tool: &str, args: Value) -> Value {
        let r = self.c.call(tool, args);
        assert_eq!(r["isError"], false, "{tool}: {r}");
        r["structuredContent"].clone()
    }

    /// The error of a call that must be refused and must leave every file of the project as it was.
    fn refused(&mut self, tool: &str, args: Value) -> Value {
        let before = self.files();
        let r = self.c.call(tool, args);
        assert_eq!(r["isError"], true, "{tool}: {r}");
        let after = self.files();
        let names = |m: &BTreeMap<String, Vec<u8>>| m.keys().cloned().collect::<Vec<_>>();
        assert!(before == after, "{:?} became {:?}", names(&before), names(&after));
        r["structuredContent"]["error"].clone()
    }

    fn files(&self) -> BTreeMap<String, Vec<u8>> {
        let (mut all, mut stack) = (BTreeMap::new(), vec![self.dir.clone()]);
        while let Some(d) = stack.pop() {
            for e in std::fs::read_dir(d).unwrap().flatten() {
                let p = e.path();
                if p.is_dir() {
                    stack.push(p);
                } else {
                    let rel = p.strip_prefix(&self.dir).unwrap().to_string_lossy().replace('\\', "/");
                    all.insert(rel, std::fs::read(&p).unwrap());
                }
            }
        }
        all
    }

    fn read(&self, rel: &str) -> String {
        std::fs::read_to_string(self.dir.join(rel)).unwrap()
    }

    /// The `case_created` lines of the journal.
    fn created(&self) -> Vec<Value> {
        self.read(".rcfd/edits.jsonl")
            .lines()
            .map(|l| serde_json::from_str::<Value>(l).unwrap())
            .filter(|l| l["kind"] == "case_created")
            .collect()
    }

    /// The error-level diagnostics that `validate_case` gives for a file.
    fn errors(&mut self, case: &str) -> Vec<Value> {
        let v = self.ok("validate_case", json!({"case": case}));
        let all = v["diagnostics"].as_array().unwrap().clone();
        all.into_iter().filter(|d| d["severity"] == "error").collect()
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        let exe = binaries().with_file_name(format!("rcfd-runner{}", std::env::consts::EXE_SUFFIX));
        let _ = rcfd_runner::client::Client::new(&self.dir, &exe).shutdown(Duration::from_secs(10));
    }
}

fn keys(v: &Value) -> Vec<&String> {
    let mut k: Vec<&String> = v.as_object().unwrap().keys().collect();
    k.sort();
    k
}

#[test]
fn a_b_c_g_toml_and_copy_make_a_solid_case_and_a_flow_case_is_as_before() {
    let mut p = Place::new("f1608");
    // G: a flow case, the whole answer
    let flow = cavity(8, 4);
    let r = p.ok("new_case", json!({"name": "box", "toml": flow}));
    let want = json!({"path": "cases/box.toml", "hash": hash_bytes(flow.as_bytes()), "bytes": flow.len(),
        "from": "toml", "data_files": []});
    assert_eq!(r.to_string(), want.to_string());
    assert_eq!(p.read("cases/box.toml"), flow);
    // A
    let r = p.ok("new_case", json!({"name": "bar", "toml": BAR}));
    let want = json!({"path": "cases/bar.toml", "hash": hash_bytes(BAR.as_bytes()), "bytes": BAR.len(),
        "from": "toml", "data_files": [], "kind": "solid"});
    assert_eq!(r, want);
    assert_eq!(p.read("cases/bar.toml"), BAR);
    let v = p.ok("validate_case", json!({"case": "cases/bar.toml"}));
    assert!(v["kind"] == "solid" && v["ok"] == true, "{v}");
    // B
    for name in ["bar", "BAR"] {
        let e = p.refused("new_case", json!({"name": name, "toml": BAR.replace("2.0e9", "3.0e9")}));
        assert_eq!(e["code"], 1004, "{e}");
    }
    // C
    let r = p.ok("new_case", json!({"name": "bar2", "copy": "cases/bar.toml"}));
    let want = json!({"path": "cases/bar2.toml", "hash": hash_bytes(BAR.as_bytes()), "bytes": BAR.len(),
        "from": "copy cases/bar.toml", "data_files": [], "kind": "solid"});
    assert_eq!(r, want);
    assert_eq!(p.read("cases/bar2.toml"), BAR);
    // the journal lines
    let lines = p.created();
    assert_eq!(lines.len(), 3, "{lines:?}");
    for (l, path) in lines
        .iter()
        .zip(["cases/box.toml", "cases/bar.toml", "cases/bar2.toml"])
    {
        assert_eq!(keys(l), keys(&lines[0]));
        assert_eq!(l["path"], path);
    }
    assert_eq!(lines[1]["hash"], hash_bytes(BAR.as_bytes()));
}

#[test]
fn d_f_a_solid_case_with_an_error_is_refused_at_its_key_and_nothing_is_written() {
    let mut p = Place::new("f1608-bad");
    let outside = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../rcfd-io/tests/data/tet_v4.1_ascii.msh");
    std::fs::copy(outside, p.dir.join("../tet_v4.1_ascii.msh")).unwrap();
    let from_file = BAR.replace(
        "element = \"hex8\"\nlengths = [2.0, 0.5, 0.5]\ndivisions = [4, 1, 1]",
        "source = \"file\"\nfile = \"../../tet_v4.1_ascii.msh\"",
    );
    let seeds = [
        ("key", BAR.replace("density", "colour = 1\ndensity"), "materials.steel"),
        ("set", BAR.replace("\"xmin\"", "\"nowhere\""), "constraints.clamp.set"),
        ("mesh", from_file, "mesh.file"),
    ];
    for (name, text, at) in seeds {
        let case = format!("cases/{name}.toml");
        let e = p.refused("new_case", json!({"name": name, "toml": text}));
        let run = p.refused("start_run", json!({"new_case": {"name": name, "toml": text}}));
        // the file as the caller would write it, and a copy of it
        std::fs::write(p.dir.join(&case), &text).unwrap();
        let want = p.errors(&case);
        let copy = p.refused("new_case", json!({"name": "copied", "copy": case}));
        println!("D {name}: {e}");
        for e in [&e, &run, &copy] {
            assert_eq!(e["code"], 1003, "{name}: {e}");
            let got = e["data"]["diagnostics"].as_array().unwrap();
            assert_eq!(got, &want, "{name}");
            let path = |d: &Value| d["path"].as_str().unwrap().to_string();
            let hit = got.iter().map(path).find(|q| q.starts_with(at));
            let hit = hit.unwrap_or_else(|| panic!("{name}: no diagnostic at {at}: {e}"));
            assert!(e["message"].as_str().unwrap().contains(&hit), "{e}");
        }
        std::fs::remove_file(p.dir.join(&case)).unwrap();
    }
    // F: an option that a solid run does not take
    let new = json!({"name": "bar", "toml": BAR});
    let e = p.refused("start_run", json!({"new_case": new, "set": ["numerics.cfl=1"]}));
    assert_eq!(e["code"], -32602, "{e}");
    assert!(e["message"].as_str().unwrap().contains("takes no set"), "{e}");
}

#[test]
fn e_start_run_makes_the_solid_case_and_runs_it_as_a_project_run() {
    let mut p = Place::new("f1608-run");
    let r = p.ok(
        "start_run",
        json!({"new_case": {"name": "bar", "toml": BAR}, "reason": "ADR 1695"}),
    );
    assert_eq!(r["case"], "cases/bar.toml");
    let want = json!({"path": "cases/bar.toml", "hash": hash_bytes(BAR.as_bytes()), "bytes": BAR.len(),
        "from": "toml", "data_files": [], "kind": "solid"});
    assert_eq!(r["created"], want);
    assert_eq!(p.read("cases/bar.toml"), BAR);
    assert_eq!(p.created().len(), 1);
    let id = r["run"].as_str().unwrap().to_string();
    let t0 = Instant::now();
    let mut state = Value::Null;
    while state.is_null() && t0.elapsed() < Duration::from_secs(180) {
        let w = p.ok("wait_run", json!({"run": id, "timeout_s": 10}));
        if w["terminal"] == true {
            state = w["state"].clone();
        }
    }
    assert_eq!(state, "finished");
    let list = p.ok("list_runs", json!({}));
    let rows = list["runs"].as_array().unwrap();
    assert!(rows.len() == 1 && rows[0].to_string().contains(&id), "{list}");
    assert!(rows[0].to_string().contains("cases/bar.toml"), "{list}");
    // the report, but for its paths, is that of `rcfd solid`
    let own = p.dir.join("own");
    let rcfd = binaries().with_file_name(format!("rcfd{}", std::env::consts::EXE_SUFFIX));
    let o = Command::new(rcfd)
        .arg("solid")
        .arg(p.dir.join("cases/bar.toml"))
        .arg("--out")
        .arg(&own)
        .output()
        .unwrap();
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    let report = |dir: PathBuf| {
        let mut found: Vec<Value> = std::fs::read_dir(dir)
            .unwrap()
            .flatten()
            .filter(|e| e.path().extension().is_some_and(|x| x == "json"))
            .map(|e| serde_json::from_slice(&std::fs::read(e.path()).unwrap()).unwrap())
            .filter(|v: &Value| v["outputs"]["report"].is_string())
            .collect();
        assert_eq!(found.len(), 1);
        let mut v = found.remove(0);
        v.as_object_mut().unwrap().remove("outputs");
        v
    };
    assert_eq!(report(p.dir.join("runs").join(&id).join("output")), report(own));
}
