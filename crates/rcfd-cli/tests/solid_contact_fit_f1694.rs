//! F-1694 (ADR 1779): `rcfd solid --check` says how the surfaces of contacts and ties lie to each other. F8: two boxes shifted
//! by one cell and by a fifth of one, in the check, in its JSON and in the run; F9: equal outlines, and a case without a joint;
//! F11: a memory limit below the need is refused before the look at the joints.

use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

const CONTACT: &str = "[contacts.j]\nsurfaces = [\"low.ymax\", \"up.ymin\"]\ninterference = 1.0e-6\n\n";
const TIE: &str = "[ties.j]\nsurfaces = [\"low.ymax\", \"up.ymin\"]\nmethod = \"node_to_surface\"\ntolerance = 0.2\n\n";

fn body(name: &str, x: f64, y: f64) -> String {
    format!(
        "[bodies.{name}]\nelement = \"hex8\"\norigin = [{x:?}, {y:?}, 0.0]\nlengths = [0.4, 0.05, 0.1]\n\
         divisions = [4, 1, 2]\n\n[materials.{name}]\nelement_set = \"{name}.all\"\nyoungs_modulus = 2.0e11\n\
         poisson_ratio = 0.3\n\n"
    )
}

/// Everything on the surface set `set` held.
fn held(set: &str, y: f64) -> String {
    format!(
        "[node_sets.{set}]\nbox_min = [-9.0, {:?}, -9.0]\nbox_max = [9.0, {:?}, 9.0]\n\n[constraints.{set}]\n\
         set = \"{set}\"\ncomponents = [\"x\", \"y\", \"z\"]\n\n",
        y - 1e-5,
        y + 1e-5
    )
}

/// Two boxes one on the other, the upper one shifted by `shift` along x; cells of 0.1 by 0.05 along the joint.
fn boxes(shift: f64) -> String {
    body("low", 0.0, 0.0) + &body("up", shift, 0.05) + &held("bottom", 0.0) + &held("top", 0.1)
}

fn file(tag: &str, text: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1694").join(tag);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("case.toml");
    std::fs::write(&file, format!("{text}[output]\nreport = \"r.json\"\n")).unwrap();
    file
}

fn answer(file: &Path, more: &[&str]) -> Output {
    let mut c = Command::new(env!("CARGO_BIN_EXE_rcfd"));
    let out = c
        .arg("solid")
        .arg(file)
        .args(more)
        .stdin(Stdio::null())
        .output()
        .unwrap();
    let text = |b: &[u8]| String::from_utf8_lossy(b).into_owned();
    println!(
        "{more:?} {:?}\n{}\n{}",
        out.status.code(),
        text(&out.stdout),
        text(&out.stderr)
    );
    out
}

fn solid(file: &Path, more: &[&str]) -> Output {
    let out = answer(file, more);
    assert_eq!(out.status.code(), Some(0));
    out
}

fn json(file: &Path, more: &[&str]) -> Value {
    serde_json::from_slice(&solid(file, more).stdout).unwrap()
}

/// The warnings of an answer that speak of outlines.
fn outlines(v: &Value) -> Vec<String> {
    let list = v["warnings"].as_array().into_iter().flatten();
    list.filter_map(Value::as_str)
        .filter(|w| w.contains("outlines"))
        .map(String::from)
        .collect()
}

fn near(name: &str, v: &Value, want: f64) {
    let off = (v.as_f64().unwrap() - want).abs() / want;
    println!("{name}: {v} against {want:e}, off {off:e}");
    assert!(off <= 1e-9, "{name}");
}

#[test]
fn f8_shifted_by_a_cell() {
    let case = file("contact", &(boxes(0.1) + CONTACT));
    let v = json(&case, &["--check", "--json"]);
    let first = &v["contacts"]["j"]["first_over_second"];
    // the three nodes at x = 0, all on the outline; 5 by 3 nodes of which 3 are inside
    for (key, want) in [
        ("points", 15),
        ("edge_points", 12),
        ("beyond", 3),
        ("edge_points_beyond", 3),
    ] {
        assert_eq!(first[key], want, "{key}");
    }
    near("F8 length", &first["largest_overhang"]["length"], 0.1);
    near("F8 edges", &first["largest_overhang"]["edges_of_the_face"], 0.1 / 0.075);
    // a whole cell is the shape of the bodies: a line, no warning
    assert_eq!(first["a_little_beside"], serde_json::json!({"points": 0}));
    assert_eq!(outlines(&v), Vec::<String>::new());
    let text = solid(&case, &["--check"]);
    assert!(String::from_utf8_lossy(&text.stdout).contains("where the edge of the second carries: single pressures"));
}

#[test]
fn f8_shifted_by_a_fifth_of_a_cell() {
    let case = file("little", &(boxes(0.02) + CONTACT));
    let v = json(&case, &["--check", "--json"]);
    let beside = &v["contacts"]["j"]["first_over_second"]["a_little_beside"];
    assert_eq!(beside["points"], 3);
    near("F8 length", &beside["largest_overhang"]["length"], 0.02);
    let said = outlines(&v);
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(said[0].starts_with("contacts.j: outlines do not match: 3 of the 15 points of surface 'low.ymax'"));
    assert!(said[0].contains("not reliable"));
    let text = solid(&case, &["--check"]);
    assert!(!String::from_utf8_lossy(&text.stdout).contains("where the edge of the second carries"));
    assert!(String::from_utf8_lossy(&text.stderr).contains(&said[0]));
    assert!(String::from_utf8_lossy(&text.stdout).contains("contacts.j: gap of the meshes"));
    solid(&case, &[]);
    let report: Value = serde_json::from_slice(&std::fs::read(case.with_file_name("r.json")).unwrap()).unwrap();
    assert_eq!(outlines(&report), said, "the report");
}

#[test]
fn f8_a_tie() {
    let v = json(&file("tie", &(boxes(0.02) + TIE)), &["--check", "--json"]);
    assert_eq!(v["ties"]["j"]["first_over_second"]["beyond"], 3);
    let said = outlines(&v);
    assert_eq!(said.len(), 1, "{said:?}");
    assert!(said[0].contains("tied to its edge"));
}

#[test]
fn f9_equal_outlines_and_no_joint() {
    let v = json(&file("equal", &(boxes(0.0) + CONTACT)), &["--check", "--json"]);
    let j = &v["contacts"]["j"];
    assert_eq!(j["first_over_second"]["beyond"], 0);
    assert!(j["mesh_gap"]["largest"]["value"].as_f64().unwrap().abs() < 1e-15);
    assert_eq!(outlines(&v), Vec::<String>::new());
    let alone = body("low", 0.0, 0.0) + &held("bottom", 0.0);
    let v = json(&file("alone", &alone), &["--check", "--json"]);
    assert!(v.get("contacts").is_none() && v.get("ties").is_none(), "{v}");
}

/// Amendment 1: far below the need the check and the run say that it does not start, each time. The estimate comes before the
/// look at the joints, and where reading and counting already come near the limit the answer is the same.
#[test]
fn f11_the_refusal_comes_first() {
    let file = file("limit", &(boxes(0.1) + CONTACT));
    let need = json(&file, &["--check", "--json"])["estimate"]["memory_bytes"].clone();
    assert!(need.as_u64().unwrap() > 60_000_000, "{need}");
    for limit in ["8MB", "20MB", "30MB"] {
        for args in [vec!["--max-memory", limit], vec!["--check", "--max-memory", limit]] {
            for turn in 0..10 {
                let o = answer(&file, &args);
                let said = String::from_utf8_lossy(&o.stderr);
                assert_eq!(o.status.code(), Some(9), "{args:?}, {turn}: {said}");
                assert!(
                    said.contains("does not start") && !said.contains("ended itself"),
                    "{args:?}, {turn}: {said}"
                );
            }
        }
    }
}
