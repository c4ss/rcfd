//! ADR 1366 (F-1100), row K1: every shipped case file and run snapshot keeps its category and its reason. The table
//! `tests/data/flow_category_f1100.tsv` was written by the code of 6cd356cb3: this file compiles there too, and its ignored
//! `write_the_shipped_categories` was run there once (`F1100_TABLE` names the file).

use rcfd_project::records::hash_bytes;
use rcfd_workspace::view::category_of_text;
use std::path::{Path, PathBuf};

const FOLDERS: [&str; 5] = ["bench", "cases", "crates", "example-projects", "example-projects-linux"];

fn repo() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("..")
}

/// The `*.toml` files and `case.snapshot`s below `rel`; of `crates` only what is in a `tests` folder.
fn files(rel: &str, out: &mut Vec<String>) {
    for e in std::fs::read_dir(repo().join(rel)).unwrap() {
        let e = e.unwrap();
        let path = format!("{rel}/{}", e.file_name().to_string_lossy());
        if e.path().is_dir() {
            files(&path, out);
        } else if (path.ends_with(".toml") || path.ends_with("/case.snapshot"))
            && (!path.starts_with("crates/") || path.contains("/tests/"))
        {
            out.push(path);
        }
    }
}

/// The category and the reason of the file `rel`, as `show_view` reads it: a snapshot against its project's `cases`.
fn category(rel: &str) -> Option<[String; 3]> {
    let bytes = std::fs::read(repo().join(rel)).ok()?;
    let (dir, sandbox) = match rel.split_once("/runs/") {
        Some((project, _)) => (repo().join(project).join("cases"), Some(repo().join(project))),
        None => (repo().join(Path::new(rel).parent().unwrap()), None),
    };
    let c = category_of_text(&String::from_utf8_lossy(&bytes), &dir, sandbox.as_deref()).1;
    // the reader's own message names folders of the machine
    let rule = if c.rule.starts_with("the case of the run does not read") {
        "the case of the run does not read".to_string()
    } else {
        c.rule
    };
    Some([hash_bytes(&bytes), c.id.to_string(), rule])
}

/// Not a check: writes the table with the code it is compiled with.
#[test]
#[ignore = "writes the committed table; run once with the code of 6cd356cb3 (ADR 1366)"]
fn write_the_shipped_categories() {
    let mut all = Vec::new();
    FOLDERS.iter().for_each(|f| files(f, &mut all));
    all.sort();
    let rows: String = all
        .iter()
        .map(|f| format!("{f}\t{}\n", category(f).unwrap().join("\t")))
        .collect();
    println!("{} rows", all.len());
    std::fs::write(std::env::var("F1100_TABLE").expect("F1100_TABLE names the file"), rows).unwrap();
}

#[test]
fn k1_every_shipped_case_keeps_its_category() {
    let table = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/data/flow_category_f1100.tsv");
    let table = std::fs::read_to_string(table).expect("the committed table");
    let (mut same, mut later, mut wrong) = (0, 0, Vec::new());
    let mut counts = std::collections::BTreeMap::new();
    for row in table.lines() {
        let was: Vec<&str> = row.split('\t').collect();
        match category(was[0]) {
            Some(now) if now[0] == was[1] => {
                if now[1..] == was[2..] {
                    same += 1;
                    *counts.entry(now[1].clone()).or_insert(0) += 1;
                } else {
                    wrong.push(format!("{row} is now {now:?}"));
                }
            }
            _ => {
                later += 1;
                println!("K1 {}: another file than the table's, left out", was[0]);
            }
        }
    }
    let rows = table.lines().count();
    let good = wrong.is_empty() && 2 * same >= rows;
    println!(
        "K1: {same} of {rows} as before ({counts:?}), {later} left out, changed {wrong:?}: {}",
        if good { "met" } else { "MISSED" }
    );
    assert!(good);
}
