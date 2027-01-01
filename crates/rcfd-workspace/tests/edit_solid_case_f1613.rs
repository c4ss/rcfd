//! ADR 1696 (F-1613): `edit_case` sets dotted settings in a solid case file, checked as `validate_case` checks it before
//! anything is written.

use rcfd_project::records::hash_bytes;
use rcfd_project::Project;
use rcfd_workspace::templates::LID_DRIVEN_CAVITY;
use rcfd_workspace::{Answer, RpcError, Workspace};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::path::PathBuf;

const CASE: &str = "cases/bar.toml";

/// A clamped bar pulled down at its tip.
const BAR: &str = r#"# the bar of ADR 1696
title = "bar"

[mesh] # one body
element = "hex8"
lengths = [2.0, 0.5, 0.5]
divisions = [4, 1, 1]

[materials.steel]
youngs_modulus = "200 GPa" # from the data sheet
poisson_ratio = 0.3
density = 7850.0

# held at the wall
[constraints.clamp]
set = "xmin"
components = ["x", "y", "z"]

[loads.tip]
kind = "traction"
set = "xmax"
traction = [0.0, 0.0, -1.0e5] # down
"#;

struct Bench {
    dir: PathBuf,
    ws: Workspace,
}

impl Bench {
    fn new(name: &str) -> Bench {
        let dir = std::env::temp_dir().join(format!("rcfd-ws-f1613-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        Project::create(&dir, name, "test").unwrap();
        std::fs::create_dir_all(dir.join("cases")).unwrap();
        std::fs::write(dir.join(CASE), BAR).unwrap();
        let ws = Workspace::open(&dir).unwrap();
        Bench { dir, ws }
    }

    fn read(&self, rel: &str) -> String {
        std::fs::read_to_string(self.dir.join(rel)).unwrap()
    }

    fn call(&self, args: &Value) -> Result<Value, RpcError> {
        match self.ws.call("edit_case", args).expect("a workspace command") {
            Ok(Answer::Value(v)) => Ok(v),
            Ok(other) => panic!("not a value: {other:?}"),
            Err(e) => Err(e),
        }
    }

    /// `edit_case` of `case` as it is now.
    fn edit(&self, case: &str, set: Value) -> Result<Value, RpcError> {
        self.call(&json!({"path": case, "base_hash": hash_bytes(self.read(case).as_bytes()), "set": set}))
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

    /// The error of an edit that must be refused and must leave every file as it was.
    fn refused(&self, set: Value) -> RpcError {
        let before = self.files();
        let e = self.edit(CASE, set).expect_err("refused");
        assert!(self.files() == before, "a file changed: {}", e.message);
        println!("{}: {}", e.code, e.message);
        e
    }

    /// The journal's lines about `case`.
    fn journal(&self, case: &str) -> Vec<Value> {
        let text = std::fs::read_to_string(self.dir.join(".rcfd/edits.jsonl")).unwrap_or_default();
        let lines = text.lines().map(|l| serde_json::from_str::<Value>(l).unwrap());
        lines.filter(|l| l["path"] == case).collect()
    }
}

impl Drop for Bench {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn errors(b: &Bench, text: &str) -> Vec<Value> {
    let r = rcfd_workspace::revisions::check(&b.dir, &b.dir.join(CASE), text.as_bytes(), text, false);
    let all = r.diagnostics.into_iter();
    all.filter(|d| d["severity"] == "error").collect()
}

fn found(e: &RpcError) -> Vec<Value> {
    e.data.as_ref().unwrap()["diagnostics"].as_array().unwrap().clone()
}

#[test]
fn a_b_f_settings_are_set_in_the_files_own_lines_with_one_journal_line_and_one_revision() {
    let b = Bench::new("set");
    // F: a flow case, the whole reply
    std::fs::write(b.dir.join("cases/box.toml"), LID_DRIVEN_CAVITY).unwrap();
    let r = b.edit("cases/box.toml", json!({"physics.nu": 0.0375})).unwrap();
    let new = b.read("cases/box.toml");
    let want = json!({"path": "cases/box.toml", "written": true, "valid": true, "form": "minimal",
        "old_hash": hash_bytes(LID_DRIVEN_CAVITY.as_bytes()), "new_hash": hash_bytes(new.as_bytes()),
        "values": {"physics.nu": 0.0375}});
    assert_eq!(r.to_string(), want.to_string());
    assert!(new.contains("nu = 0.0375"), "{new}");
    // A
    let before = b.files();
    let set = json!({"materials.steel.youngs_modulus": "210 GPa", "loads.tip.traction": [0.0, 0.0, -2.5e5],
        "output.report": "bar.json"});
    let r = b.edit(CASE, set).unwrap();
    let want = BAR.replace("200 GPa", "210 GPa").replace("-1.0e5", "-250000.0") + "\n[output]\nreport = \"bar.json\"\n";
    assert_eq!(b.read(CASE), want);
    assert_eq!(r["kind"], "solid");
    assert!(
        r["written"] == true && r["valid"] == true && r["form"] == "minimal",
        "{r}"
    );
    assert_eq!(r["old_hash"], hash_bytes(BAR.as_bytes()));
    assert_eq!(r["new_hash"], hash_bytes(want.as_bytes()));
    assert_eq!(r["values"]["materials.steel.youngs_modulus"].as_f64(), Some(2.1e11));
    assert_eq!(r["values"]["loads.tip.traction"], json!([0.0, 0.0, -2.5e5]));
    assert_eq!(r["values"]["output.report"], "bar.json");
    assert!(errors(&b, &want).is_empty());
    // B
    let (flow, solid) = (b.journal("cases/box.toml"), b.journal(CASE));
    assert_eq!((flow.len(), solid.len()), (1, 1));
    let keys = |v: &Value| {
        v.as_object()
            .unwrap()
            .keys()
            .cloned()
            .collect::<std::collections::BTreeSet<_>>()
    };
    assert_eq!(keys(&solid[0]), keys(&flow[0]));
    assert_eq!(solid[0]["kind"], flow[0]["kind"]);
    let changes = solid[0]["changes"].as_array().unwrap();
    assert_eq!(changes.len(), 3);
    let e = changes
        .iter()
        .find(|c| c["path"] == "materials.steel.youngs_modulus")
        .unwrap();
    assert_eq!((e["old"].as_f64(), e["new"].as_f64()), (Some(2.0e11), Some(2.1e11)));
    let kept: Vec<Vec<u8>> = b
        .files()
        .into_iter()
        .filter(|(k, _)| k.starts_with(".rcfd/revisions/") && !k.ends_with(".json") && !before.contains_key(k))
        .map(|(_, v)| v)
        .collect();
    assert_eq!(kept, [want.into_bytes()]);
}

#[test]
fn c_a_dry_run_and_a_stale_hash_write_nothing() {
    let b = Bench::new("dry");
    let before = b.files();
    let (old, set) = (hash_bytes(BAR.as_bytes()), json!({"materials.steel.density": 7800.0}));
    let dry = b
        .call(&json!({"path": CASE, "base_hash": old, "set": set, "dry_run": true}))
        .unwrap();
    assert_eq!(dry["written"], false);
    let e = b
        .call(&json!({"path": CASE, "base_hash": hash_bytes(b"another"), "set": set}))
        .unwrap_err();
    assert_eq!(e.code, 1200);
    assert!(b.files() == before);
    let real = b.edit(CASE, set).unwrap();
    assert_eq!(real["new_hash"], dry["new_hash"]);
    assert_eq!(real["values"], dry["values"]);
}

#[test]
fn d_an_edit_that_makes_an_error_is_refused_with_key_and_line() {
    let b = Bench::new("bad");
    let seeds = [
        (
            json!({"materials.steel.youngs_modulus": "thick"}),
            "materials.steel.youngs_modulus",
            10,
        ),
        (json!({"constraints.clamp.set": "nowhere"}), "constraints.clamp.set", 16),
    ];
    for (set, key, line) in seeds {
        let e = b.refused(set);
        assert_eq!(e.code, 1003);
        let all = found(&e);
        assert!(all.iter().any(|d| d["path"] == key && d["line"] == line), "{all:?}");
        assert!(e.message.contains(&format!("at {key}, line {line}: ")), "{}", e.message);
    }
    // a case that reads its mesh from a file, which then is to lie outside the project
    let own = "element = \"hex8\"\nlengths = [2.0, 0.5, 0.5]\ndivisions = [4, 1, 1]\n";
    assert!(BAR.contains(own));
    let file = BAR.replace(own, "source = \"file\"\nfile = \"bar.msh\"\n");
    std::fs::write(b.dir.join(CASE), file).unwrap();
    let e = b.refused(json!({"mesh.file": "../../outside.msh"}));
    assert_eq!(e.code, 1003);
    assert!(e.message.contains("at mesh.file, line 6: "), "{}", e.message);
    assert!(e.message.contains("leaves the project folder"), "{}", e.message);
    let all = found(&e);
    assert!(
        all.iter().any(|d| d["path"] == "mesh.file" && d["line"] == 6),
        "{all:?}"
    );
}

#[test]
fn e_an_unknown_setting_is_refused_with_the_nearest_names() {
    let b = Bench::new("near");
    for (key, want) in [
        ("materials.steel.youngs_modulu", "youngs_modulus"),
        ("nonlinea.steps", "nonlinear"),
    ] {
        let e = b.refused(json!({key: 3}));
        assert_eq!(e.code, 1003);
        assert!(found(&e).iter().any(|d| d["nearest"][0] == want), "{:?}", e.data);
        assert!(e.message.contains(&format!("nearest: {want}")), "{}", e.message);
    }
    let e = b.refused(json!({"constraints.clmp.set": "nowhere"}));
    assert_eq!(e.code, 1003);
    let hint = "'constraints.clmp' is a new entry; the file has clamp";
    assert!(e.message.contains(hint), "{}", e.message);
}

#[test]
fn h_i_a_new_entry_is_told() {
    let b = Bench::new("entry");
    // H: a misspelt material is refused, and the message says why it is not steel
    let e = b.refused(json!({"materials.stel.youngs_modulus": "210 GPa"}));
    assert_eq!(e.code, 1003);
    assert!(
        found(&e).iter().any(|d| d["path"] == "materials.stel.poisson_ratio"),
        "{:?}",
        e.data
    );
    let hint = "'materials.stel' is a new entry; the file has steel";
    assert!(e.message.contains(hint), "{}", e.message);
    // I: a wanted load is written and told, also by a dry run
    let set = json!({"loads.push.kind": "pressure", "loads.push.set": "xmax", "loads.push.pressure": 1.0e4});
    let want = json!(["'loads.push' is a new entry; the file has tip"]);
    let dry = b
        .call(&json!({"path": CASE, "base_hash": hash_bytes(BAR.as_bytes()), "set": set, "dry_run": true}))
        .unwrap();
    assert_eq!((&dry["written"], &dry["new_entries"]), (&json!(false), &want));
    assert_eq!(b.read(CASE), BAR);
    let r = b.edit(CASE, set).unwrap();
    assert_eq!((&r["written"], &r["new_entries"]), (&json!(true), &want));
    // an entry that is there is not new
    let r = b.edit(CASE, json!({"loads.push.pressure": 2.0e4})).unwrap();
    assert!(r.get("new_entries").is_none(), "{r}");
}

#[test]
fn g_an_edit_can_repair_a_file_with_an_error() {
    let b = Bench::new("repair");
    std::fs::write(b.dir.join(CASE), BAR.replace("\"xmin\"", "\"nowhere\"")).unwrap();
    let r = b.edit(CASE, json!({"constraints.clamp.set": "xmin"})).unwrap();
    assert_eq!(r["written"], true);
    assert_eq!(b.read(CASE), BAR);
}
