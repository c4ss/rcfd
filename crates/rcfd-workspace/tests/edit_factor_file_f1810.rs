//! F-1810 (ADR 1866), S1: an edit of another key of a solid case keeps `condensed_factor` and every other line of the file.

#[path = "../../rcfd-api/tests/f1643/cases.rs"]
mod cases;

use rcfd_project::records::hash_bytes;
use rcfd_project::Project;
use rcfd_workspace::{Answer, Workspace};
use serde_json::json;

#[test]
fn an_edit_keeps_the_key() {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1810_edit");
    let _ = std::fs::remove_dir_all(&dir);
    Project::create(&dir, "edit", "test").unwrap();
    std::fs::create_dir_all(dir.join("cases")).unwrap();
    let solver = "condense = \"on\"\ncondensed_factor = \"file\"\n";
    let text = cases::case("J", cases::cells("1"), solver);
    let file = dir.join("cases/joint.toml");
    std::fs::write(&file, &text).unwrap();
    let ws = Workspace::open(&dir).unwrap();
    let edit = json!({"path": "cases/joint.toml", "base_hash": hash_bytes(text.as_bytes()),
                      "set": {"materials.steel.poisson_ratio": 0.25}});
    match ws.call("edit_case", &edit).expect("a command") {
        Ok(Answer::Value(v)) => assert_eq!(v["written"], true, "{v}"),
        Ok(_) => panic!("not a value"),
        Err(e) => panic!("{}", e.message),
    }
    let new = std::fs::read_to_string(&file).unwrap();
    assert!(new.contains(solver));
    assert_eq!(new, text.replace("poisson_ratio = 0.3\n", "poisson_ratio = 0.25\n"));
}
