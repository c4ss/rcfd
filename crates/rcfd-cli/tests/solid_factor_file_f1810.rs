//! F-1810 (ADR 1866), F1 and F2 with the program: no file of a factor stays after a run that is ended from outside, and a write
//! that fails ends the run with an error and without a result.

use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const EXE: &str = env!("CARGO_BIN_EXE_rcfd");

/// Two blocks of `n` cells a side on each other, pressed together.
fn case(name: &str, n: usize) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1810").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let mut s = String::from(
        "[output]\nreport = \"r.json\"\n\n[materials.m]\nyoungs_modulus = 2.0e11\npoisson_ratio = 0.3\n\n",
    );
    for (body, z, cells) in [("low", 0.0, n), ("up", 0.1, n - 1)] {
        s += &format!(
            "[bodies.{body}]\nelement = \"tet10\"\norigin = [0.0, 0.0, {z:?}]\nlengths = [0.1, 0.1, 0.1]\n\
             divisions = [{cells}, {cells}, {cells}]\n\n"
        );
    }
    for (k, (set, c)) in [
        ("low.zmin", "z"),
        ("low.xmin", "x"),
        ("low.ymin", "y"),
        ("up.xmin", "x"),
        ("up.ymin", "y"),
    ]
    .into_iter()
    .enumerate()
    {
        s += &format!("[constraints.c{k}]\nset = \"{set}\"\ncomponents = [\"{c}\"]\n\n");
    }
    s += "[loads.push]\nkind = \"traction\"\nset = \"up.zmax\"\ntraction = [0.0, 0.0, -1.0e7]\n\n\
          [contacts.c]\nsurfaces = [\"up.zmin\", \"low.zmax\"]\ninterference = 1.0e-7\n\n\
          [contact_solver]\ncondense = \"on\"\ncondensed_factor = \"file\"\n";
    std::fs::write(dir.join("case.toml"), s).unwrap();
    dir.join("case.toml")
}

fn names(file: &Path) -> Vec<String> {
    let all = std::fs::read_dir(file.parent().unwrap()).unwrap();
    all.map(|f| f.unwrap().file_name().to_string_lossy().into_owned())
        .collect()
}

#[test]
fn f1_no_file_stays_after_a_run_that_is_ended_from_outside() {
    let file = case("killed", 9);
    let mut run = Command::new(EXE)
        .arg("solid")
        .arg(&file)
        .arg("--out")
        .arg(file.parent().unwrap())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let lines = BufReader::new(run.stderr.take().unwrap()).lines().map(Result::unwrap);
    let mut said = Vec::new();
    for line in lines {
        let made = line.contains("their factor is in a file");
        said.push(line);
        if made {
            println!("F1 while it runs: {:?}", names(&file));
            run.kill().unwrap();
            break;
        }
    }
    println!("F1 {said:#?}");
    assert!(said.last().unwrap().contains("their factor is in a file"));
    assert!(!run.wait().unwrap().success());
    assert_eq!(names(&file), ["case.toml"], "F1");
}

/// The system lets the program write 100 blocks and no more, as on a full disk.
#[cfg(unix)]
#[test]
fn f2_a_write_that_fails_is_an_error() {
    let file = case("full", 5);
    let o = Command::new("sh")
        .args([
            "-c",
            "trap '' XFSZ; ulimit -f 100; exec \"$0\" solid \"$1\" --out \"$2\"",
            EXE,
        ])
        .arg(&file)
        .arg(file.parent().unwrap())
        .output()
        .unwrap();
    let said = String::from_utf8_lossy(&o.stderr);
    println!("F2 {said}");
    assert!(!o.status.success());
    for word in ["could not be written", "it needs", "GB free", "full"] {
        assert!(said.contains(word), "F2: {word}");
    }
    assert_eq!(names(&file), ["case.toml"], "F2");
}
