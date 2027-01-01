//! F-1509, ADR 1673 amendment 4: the meshes that a run changes to are part of what is compared. W6: only the second mesh file
//! changes, and the run is no longer taken for the same evaluation, nor has the case the same fingerprint. W7: a case without
//! the table keeps its record and its fingerprint. The negative control N6 is the mutation patch beside this file.

use rcfd_api::case::Case;
use rcfd_api::study::fingerprint;
use rcfd_project::records::{hash_bytes, NUMERIC_DEFAULTS};
use rcfd_project::RunRecord;
use rcfd_runner::mesh::{same_meshes, LATER_MESHES};
use rcfd_runner::records::{LaunchSettings, RunSettings};
use rcfd_runner::store::{FsStore, RunTags};
use rcfd_workspace::design::{RunIndex, RunKey};
use rcfd_workspace::runs::RunService;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

const TABLE: &str = r#"[solver]
algorithm = "pimple"
dt = 0.1
end_time = 1.0
[dynamic_mesh]
enabled = true
deformation = "smoothing"
moving_patches = ["xmax"]
[dynamic_mesh.meshes.second]
file = "../meshes/b.msh"
time = 0.4
"#;
const FILE: &str = "[mesh]\nsource = \"file\"\nfile = \"../meshes/a.msh\"\n";
const VERSION: &str = "rcfd 1.0";

struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Folder {
        let dir = std::env::temp_dir().join(format!("rcfd_f1509_{name}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let f = Folder(dir);
        f.write("meshes/a.msh", "first");
        f.write("meshes/b.msh", "second");
        f
    }

    fn write(&self, file: &str, text: &str) {
        let path = self.0.join(file);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    /// Queues a run of `cases/<name>` as a study does; its record as written.
    fn run(&self, name: &str, set: &[String]) -> Value {
        let settings = RunSettings {
            set: set.to_vec(),
            ..Default::default()
        };
        let store = FsStore::new(&self.0);
        let case = self.0.join("cases").join(name);
        let id = store
            .create_run_tagged(&case, &settings, Some(VERSION.into()), &tags())
            .unwrap();
        let text = std::fs::read(self.0.join("runs").join(id).join("run.json")).unwrap();
        serde_json::from_slice(&text).unwrap()
    }

    fn fingerprint(&self, text: &str) -> String {
        fingerprint(&Case::parse_toml_with(text, &self.0.join("cases"), Some(&self.0)).unwrap())
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn tags() -> RunTags {
    RunTags {
        study: Some("designs/s".into()),
        variant: Some("nu=1".into()),
        condition: Some("base".into()),
    }
}

/// Whether a study would take over the recorded run `rec` of `cases/<name>` now.
fn taken_over(f: &Folder, rec: &Value, name: &str, set: &[String]) -> bool {
    let path = f.0.join("cases").join(name);
    let text = std::fs::read(&path).unwrap();
    let key = RunKey {
        tags: tags(),
        case: rec["case"].as_str().unwrap().into(),
        case_snapshot_hash: hash_bytes(&text),
        set: set.to_vec(),
        launch: LaunchSettings::default(),
        solver_version: VERSION.into(),
    };
    let index = RunIndex::read(&RunService::new(&f.0, "none")).with_defaults(NUMERIC_DEFAULTS);
    // control: by its key alone the run is the same evaluation
    assert!(index.adopt(&key).is_some());
    let same = |r: &RunRecord| same_meshes(r, &text, &path, path.parent().unwrap(), set);
    index.adopt_if(&key, same).is_some()
}

#[test]
fn w6_another_second_mesh_is_another_run() {
    for first in ["", FILE] {
        let f = Folder::new(if first.is_empty() { "w6_generator" } else { "w6_file" });
        let text = format!("{first}{TABLE}");
        f.write("cases/a.toml", &text);
        let rec = f.run("a.toml", &[]);
        let hash = hash_bytes(b"second");
        assert_eq!(
            rec["settings"][LATER_MESHES],
            json!({"second": {"path": "meshes/b.msh", "hash": hash}})
        );
        let before = f.fingerprint(&text);
        let see = |what: &str| {
            let seen = (taken_over(&f, &rec, "a.toml", &[]), f.fingerprint(&text) == before);
            println!("W6 {what}: taken over, same fingerprint: {seen:?}");
            seen
        };
        assert_eq!(see("unchanged"), (true, true));
        f.write("meshes/b.msh", "another");
        assert_eq!(see("another second mesh"), (false, false));
        std::fs::remove_file(f.0.join("meshes/b.msh")).unwrap();
        assert_eq!(see("no second mesh"), (false, false));
        f.write("meshes/b.msh", "second");
        assert_eq!(see("the old one again"), (true, true));
        f.write("meshes/a.msh", "another");
        // the first mesh counts where the case reads it
        let reads = first.is_empty();
        assert_eq!(see("another first mesh"), (reads, reads));
    }
}

#[test]
fn w6_an_entry_of_the_run_that_names_the_mesh_counts() {
    let f = Folder::new("w6_set");
    f.write("cases/a.toml", TABLE);
    f.write("meshes/c.msh", "third");
    let set = ["dynamic_mesh.meshes.second.file=\"../meshes/c.msh\"".to_string()];
    let rec = f.run("a.toml", &set);
    assert_eq!(rec["settings"][LATER_MESHES]["second"]["path"], "meshes/c.msh");
    f.write("meshes/b.msh", "another");
    assert!(taken_over(&f, &rec, "a.toml", &set), "b.msh is not read");
    f.write("meshes/c.msh", "another");
    assert!(!taken_over(&f, &rec, "a.toml", &set), "c.msh is read");
}

#[test]
fn w7_a_case_without_the_table_keeps_record_and_fingerprint() {
    let f = Folder::new("w7");
    let off = TABLE.replace("enabled = true", "enabled = false");
    for (name, text, mesh) in [
        ("generator.toml", "[mesh]\nnx = 4\n", None),
        ("file.toml", FILE, Some(hash_bytes(b"first"))),
        ("off.toml", off.as_str(), None),
    ] {
        f.write(&format!("cases/{name}"), text);
        let rec = f.run(name, &[]);
        println!("W7 {name}: {rec}");
        let mut keys: Vec<&String> = rec["settings"].as_object().unwrap().keys().collect();
        keys.sort();
        assert_eq!(keys, ["mem_mb", "numeric_defaults", "priority", "set", "threads"]);
        assert_eq!(rec["mesh_hash"].as_str(), mesh.as_deref());
        assert!(taken_over(&f, &rec, name, &[]));
        assert_eq!(f.fingerprint(text), of_the_settings(&f.0, text));
    }
}

/// The fingerprint as it was before amendment 4: settings and the counter of numerical defaults.
fn of_the_settings(dir: &Path, text: &str) -> String {
    let case = Case::parse_toml_with(text, &dir.join("cases"), Some(dir)).unwrap();
    let mut j = case.tree.to_json();
    let o = j.as_object_mut().unwrap();
    o.remove("study");
    o.insert("numeric_defaults".into(), json!(NUMERIC_DEFAULTS));
    hash_bytes(j.to_string().as_bytes()).replace("fnv64:", "")
}
