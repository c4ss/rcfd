//! F-1743 (ADR 1799), check G: `rcfd solid` says before the solve that a body can get a step between two flat faces, and that one
//! face holds several bodies; `--check` says both, as text and with `--json`.

use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// Two blocks beside each other, held at three planes; the sets `under` and `over` halve the end of the first.
const BLOCKS: &str = "[bodies.one]\nelement = \"hex8\"\norigin = [0.0, 0.0, 0.0]\nlengths = [0.1, 0.03, 0.03]\n\
    divisions = [4, 3, 3]\n\n[bodies.two]\nelement = \"hex8\"\norigin = [0.0, 0.05, 0.0]\nlengths = [0.1, 0.03, 0.03]\n\
    divisions = [4, 3, 3]\n\n[materials.steel]\nyoungs_modulus = 2.0e11\npoisson_ratio = 0.3\n\n\
    [constraints.a]\nset = \"one.xmin\"\ncomponents = [\"x\", \"y\", \"z\"]\n\n\
    [constraints.b]\nset = \"two.xmin\"\ncomponents = [\"x\", \"y\", \"z\"]\n\n\
    [node_sets.under]\nbox_min = [0.099, -9.0, -9.0]\nbox_max = [9.0, 0.015, 9.0]\n\n\
    [node_sets.over]\nbox_min = [0.099, 0.015, -9.0]\nbox_max = [9.0, 9.0, 9.0]\nbody = \"one\"\n\n\
    [node_sets.end]\nbox_min = [0.099, -9.0, -9.0]\nbox_max = [9.0, 9.0, 9.0]\n\n";
const STEP: &str = "[flat_faces.low]\nset = \"under\"\ndirection = [1.0, 0.0, 0.0]\nforce = 1.0e4\n\n\
                    [flat_faces.up]\nset = \"over\"\ndirection = [1.0, 0.0, 0.0]\n\n";
const ALL: &str = "[flat_faces.all]\nset = \"end\"\ndirection = [1.0, 0.0, 0.0]\nforce = 1.0e4\n\n";

fn file(tag: &str, faces: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1743").join(tag);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("case.toml");
    std::fs::write(
        &file,
        format!("{BLOCKS}{faces}[output]\nvtu = \"\"\nreport = \"r.json\"\n"),
    )
    .unwrap();
    file
}

fn solid(file: &Path, more: &[&str]) -> Output {
    let mut c = Command::new(env!("CARGO_BIN_EXE_rcfd"));
    let o = c.arg("solid").arg(file).args(more).output().unwrap();
    println!("{more:?}: {}{}", said(&o.stdout), said(&o.stderr));
    assert_eq!(o.status.code(), Some(0));
    o
}

fn said(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

#[test]
fn g_a_step_is_said_before_and_after_the_run() {
    let file = file("step", STEP);
    let hint = "warning: flat_faces.low: it lies on one plane with flat_faces.up and both hold nodes of one:";
    assert!(said(&solid(&file, &["--check"]).stderr).contains(hint));
    let v: Value = serde_json::from_slice(&solid(&file, &["--check", "--json"]).stdout).unwrap();
    let list = v["warnings"].as_array().unwrap();
    assert!(list.len() == 1 && hint.ends_with(list[0].as_str().unwrap().split(" each").next().unwrap()));
    assert!(v.get("notes").is_none(), "{v}");
    let run = said(&solid(&file, &[]).stderr);
    let after = run.find("have moved ").expect("the warning after the run");
    assert!(run.find(hint).expect("the hint") < after);
}

#[test]
fn g_several_bodies_on_one_face_are_a_note() {
    let file = file("note", ALL);
    let note = "flat_faces.all holds nodes of several bodies (one, two)";
    let o = solid(&file, &["--check"]);
    assert!(said(&o.stderr).contains(&format!("note: {note}")) && !said(&o.stderr).contains("warning:"));
    let v: Value = serde_json::from_slice(&solid(&file, &["--check", "--json"]).stdout).unwrap();
    assert!(
        v["notes"][0].as_str().unwrap().starts_with(note) && v.get("warnings").is_none(),
        "{v}"
    );
    assert!(said(&solid(&file, &[]).stderr).contains(&format!("note: {note}")));
}
