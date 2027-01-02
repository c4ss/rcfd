//! ADR 1795 (F-1739), E5: `end_kind` of the solver's last event is in `status.json`; without it the file has no such key.

use super::*;

/// `status.json` of a run that the solver ended with `finish` and the exit code in it.
fn ended(tag: &str, finish: Value) -> (Value, RunStatus) {
    let dir = project(tag);
    let fs = FsStore::new(&dir);
    let id = fs
        .create_run(&dir.join("cases/cavity.toml"), &RunSettings::default(), None)
        .unwrap();
    let code = finish["exit_code"].as_i64().map(|c| c as i32);
    let r = runner(fs.clone());
    let a = Active {
        id: id.clone(),
        child: None,
        pid: 1,
        threads: 1,
        mem_mb: 1,
        offset: 0,
        step: 19,
        time: 0.95,
        max_seq: 0,
        finish: Some(finish),
        paused: false,
        cancel_at: None,
        killed_for_cancel: false,
        next_probe: Instant::now(),
        misses: 0,
        append_failed: false,
    };
    r.finalize(&a, code);
    let text = std::fs::read_to_string(fs.run_dir(&id).join("status.json")).unwrap();
    let read = fs.read_status(&id).unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    println!("{text}");
    (serde_json::from_str(&text).unwrap(), read)
}

#[test]
fn e5_the_status_has_the_kind_of_the_end() {
    let finish =
        json!({"event": "finish", "state": "failed", "exit_code": 1, "reason": "r", "end_kind": "mesh_squeezed"});
    let (file, read) = ended("f1739-flat", finish);
    assert_eq!(file["end_kind"], "mesh_squeezed");
    assert_eq!(
        (read.state, read.end_kind.as_deref()),
        (RunState::Failed, Some("mesh_squeezed"))
    );

    let finish = json!({"event": "finish", "state": "failed", "exit_code": 1, "reason": "r"});
    let (file, read) = ended("f1739-other", finish);
    assert!(file.get("end_kind").is_none(), "{file}");
    assert_eq!((read.state, read.end_kind), (RunState::Failed, None));
}
