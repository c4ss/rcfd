//! F-1765 (ADR 1821), row N9: `rcfd shape --size` names a ledge with place, width and region in the table and in the JSON, and
//! the rest of both is that of a call without it.

use serde_json::{json, Value};
use std::fmt::Write as _;
use std::path::PathBuf;
use std::process::Command;

/// A step of 2 x 1 x 1 whose upper half is set back by 0.05, as an OBJ file.
fn step() -> String {
    let p = [[0.0, 0.0], [2.0, 0.0], [2.0, 0.5], [1.95, 0.5], [1.95, 1.0], [0.0, 1.0]];
    let n = p.len();
    let mut out = String::new();
    for z in [0, 1] {
        for [x, y] in p {
            writeln!(out, "v {x} {y} {z}").unwrap();
        }
    }
    writeln!(out, "o ends").unwrap();
    for i in 2..n {
        writeln!(out, "f 1 {} {i}\nf {} {} {}", i + 1, n + 1, n + i, n + i + 1).unwrap();
    }
    writeln!(out, "o sides").unwrap();
    for i in 1..=n {
        let j = i % n + 1;
        writeln!(out, "f {i} {j} {}\nf {i} {} {}", n + j, n + j, n + i).unwrap();
    }
    out
}

fn run(more: &[&str]) -> String {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("shape_narrow_f1765");
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join(format!("step_{}.obj", more.len()));
    std::fs::write(&file, step()).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_rcfd"))
        .current_dir(&dir)
        .arg("shape")
        .arg(&file)
        .args(["--unit", "mm"])
        .args(more)
        .output()
        .unwrap();
    let err = String::from_utf8_lossy(&out.stderr).into_owned();
    assert!(out.status.success(), "{err}");
    String::from_utf8(out.stdout).unwrap()
}

#[test]
fn n9_the_command_names_the_ledge() {
    let (plain, table) = (run(&[]), run(&["--size", "0.25"]));
    println!("{table}");
    let more = table.strip_prefix(&plain).expect("N9: the table of before stays");
    assert!(more.starts_with("1 narrow places for cells of 0.25 mm"), "N9: {more}");
    assert!(
        more.contains("warning: a ledge of 5.0000e-2 mm wide") && more.contains("in 'sides'"),
        "N9: {more}"
    );

    let read = |more: &[&str]| serde_json::from_str::<Value>(&run(more)).unwrap();
    let (mut plain, mut with) = (read(&["--json"]), read(&["--json", "--size", "0.25"]));
    let narrow = with.as_object_mut().unwrap().remove("narrow").unwrap();
    for v in [&mut plain, &mut with] {
        v["file"] = Value::Null;
    }
    assert_eq!(plain, with, "N9: the JSON of before stays");
    assert_eq!((&narrow["total"], &narrow["size"]), (&json!(1), &json!(0.25)), "N9");
    let p = &narrow["places"][0];
    assert_eq!((&p["kind"], &p["groups"]), (&json!("ledge"), &json!(["sides"])), "N9");
    assert!((p["width"].as_f64().unwrap() - 0.05).abs() < 1e-9, "N9: {p}");
    assert!(p["at"][0].as_f64().unwrap() >= 1.95, "N9: {p}");
}
