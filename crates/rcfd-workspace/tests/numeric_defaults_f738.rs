//! F-738, ADR 1386 R2: a study adopts only runs made under the present numerical defaults; the counter of `run.json` settings.

use rcfd_project::records::{numeric_defaults_of, stamp_numeric_defaults, NUMERIC_DEFAULTS};
use rcfd_runner::records::LaunchSettings;
use rcfd_runner::store::RunTags;
use rcfd_workspace::design::{RunIndex, RunKey};
use rcfd_workspace::runs::RunService;
use serde_json::json;

#[test]
fn r2_a_run_under_other_defaults_is_not_adopted() {
    let dir = std::env::temp_dir().join(format!("rcfd_f738_runs_{}", std::process::id()));
    // the same evaluation, made under the defaults 0 (nothing recorded) and 1
    let ids = ["r-20261106T120000-0001", "r-20261223T120000-0001"];
    for (n, id) in ids.iter().enumerate() {
        let run = dir.join("runs").join(id);
        std::fs::create_dir_all(&run).unwrap();
        let mut settings = json!({"priority": 0, "threads": 1, "mem_mb": null, "set": []});
        stamp_numeric_defaults(&mut settings, n as u64);
        assert_eq!(settings.get("numeric_defaults").is_some(), n > 0, "R2: 0 is written");
        assert_eq!(numeric_defaults_of(&settings), n as u64);
        let rec = json!({
            "id": id, "case": "cases/a.toml", "case_snapshot_hash": "fnv64:00000000000000aa",
            "solver_version": "rcfd 1.0", "created": "2026-11-06T12:00:00.000000000Z", "settings": settings,
            "case_source": "C:/p/cases/a.toml", "case_dir": "C:/p/cases",
            "study": "designs/s", "variant": "nu=1", "condition": "base"
        });
        std::fs::write(run.join("run.json"), rec.to_string()).unwrap();
        let st = json!({"state": "finished", "step": 60, "time": 0.0, "updated": "2026-11-06T12:00:00.000000000Z"});
        std::fs::write(run.join("status.json"), st.to_string()).unwrap();
    }
    let key = RunKey {
        tags: RunTags {
            study: Some("designs/s".into()),
            variant: Some("nu=1".into()),
            condition: Some("base".into()),
        },
        case: "cases/a.toml".into(),
        case_snapshot_hash: "fnv64:00000000000000aa".into(),
        set: Vec::new(),
        launch: LaunchSettings::default(),
        solver_version: "rcfd 1.0".into(),
    };
    let adopted = |n: u64| {
        let index = RunIndex::read(&RunService::new(&dir, "none")).with_defaults(n);
        index.adopt(&key).map(|r| r.id.clone())
    };
    let got = [adopted(0), adopted(1), adopted(2)];
    println!("R2: adopted under 0, 1, 2: {got:?}; the present defaults are {NUMERIC_DEFAULTS}");
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(got, [Some(ids[0].to_string()), Some(ids[1].to_string()), None], "R2");
}
