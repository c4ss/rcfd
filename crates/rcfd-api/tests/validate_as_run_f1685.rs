//! F-1685 (ADR 1769 D1): `validate_as_run` checks a case with the entries of a run as if the file wrote them. B1 the report
//! is that of the file with the key written, for each way a file can hold the table; B2 an entry that does not apply is
//! left out, and the others count; B3 lines are those of the file.

use rcfd_api::validate_case::{validate, validate_as_run, Input};
use serde_json::{json, Value};
use std::path::PathBuf;

const REST: &str = "[boundaries.lid]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\n\
                    [boundaries.walls]\nvelocity = \"fixed\"\n[solver]\nmax_iterations = 5\n";

/// A folder with the mesh file `m.msh`, whose sidecar states no unit; it goes with the value.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Folder {
        let dir = std::env::temp_dir().join(format!("rcfd-f1685-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("m.msh.import.json"), "{\"length_unit\": \"unknown\"}").unwrap();
        Folder(dir)
    }

    fn report(&self, text: &str, is_json: bool, set: Option<&[&str]>) -> Vec<Value> {
        let input = Input {
            text,
            is_json,
            solid: false,
            base_dir: &self.0,
            root: &self.0,
            confine: &|_, _| Ok(()),
        };
        let report = match set {
            None => validate(&input),
            Some(s) => validate_as_run(&input, &s.iter().map(|e| e.to_string()).collect::<Vec<_>>()),
        };
        report.diagnostics
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn without_lines(mut report: Vec<Value>) -> Vec<Value> {
    for d in &mut report {
        d.as_object_mut().unwrap().remove("line");
    }
    report
}

fn has(report: &[Value], code: &str) -> bool {
    report.iter().any(|d| d["code"] == code)
}

#[test]
fn b1_an_entry_counts_as_written() {
    let dir = Folder::new("b1");
    let file = "source = \"file\"\nfile = \"m.msh\"\n";
    let json_case = |mesh: Value| {
        json!({"mesh": mesh, "boundaries": {"walls": {"velocity": "fixed"}}, "solver": {"max_iterations": 5}})
            .to_string()
    };
    for (what, text, written, is_json) in [
        (
            "the table",
            format!("[mesh]\n{file}{REST}"),
            format!("[mesh]\n{file}scale = 1.0\n{REST}"),
            false,
        ),
        (
            "a table in one line",
            format!("mesh = {{source = \"file\", file = \"m.msh\"}}\n{REST}"),
            format!("mesh = {{source = \"file\", file = \"m.msh\", scale = 1.0}}\n{REST}"),
            false,
        ),
        (
            "JSON",
            json_case(json!({"source": "file", "file": "m.msh"})),
            json_case(json!({"source": "file", "file": "m.msh", "scale": 1.0})),
            true,
        ),
    ] {
        let before = dir.report(&text, is_json, None);
        let as_run = dir.report(&text, is_json, Some(&["mesh.scale=1.0"]));
        println!("B1 {what}: {} findings, {} as run", before.len(), as_run.len());
        assert!(has(&before, "RP101") && !has(&as_run, "RP101"), "{what}: {as_run:?}");
        assert_eq!(
            without_lines(as_run),
            without_lines(dir.report(&written, is_json, None)),
            "{what}"
        );
    }
    // no table in the file: the whole mesh comes from the entries
    let from_entries = dir.report(REST, false, Some(&["mesh.source=file", "mesh.file=m.msh"]));
    let written = dir.report(&format!("[mesh]\n{file}{REST}"), false, None);
    assert!(has(&from_entries, "RP101"));
    assert_eq!(without_lines(from_entries), without_lines(written));
}

#[test]
fn b2_an_entry_that_does_not_apply_is_left_out() {
    let dir = Folder::new("b2");
    let text = format!("[mesh]\nsource = \"file\"\nfile = \"m.msh\"\n{REST}");
    let alone = dir.report(&text, false, None);
    assert!(has(&alone, "RP101"));
    for set in [&["solver.no_such=1"][..], &["mesh.scale=\"x y\""], &[]] {
        assert_eq!(dir.report(&text, false, Some(set)), alone, "{set:?}");
    }
    let both = dir.report(&text, false, Some(&["mesh.scale=1.0", "solver.no_such=1"]));
    assert_eq!(both, dir.report(&text, false, Some(&["mesh.scale=1.0"])));
    assert!(!has(&both, "RP101"));
}

#[test]
fn b3_a_line_is_that_of_the_file() {
    let dir = Folder::new("b3");
    // the entry goes into the text above the table of the mesh
    let text = format!("[physics]\nnu = 0.01\n[mesh]\nsource = \"file\"\nfile = \"m.msh\"\n{REST}");
    let report = dir.report(&text, false, Some(&["physics.rho=2.0"]));
    let found = report.iter().find(|d| d["code"] == "RP101").unwrap();
    assert_eq!(found["line"], 5, "{found}");
}
