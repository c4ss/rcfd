//! F-565 (ADR 1278): the random response by `rcfd solid`. A5: the numbers written by the command against the library call
//! made in this binary, bit for bit; R4: the refusals of the acceptance with exit code 3, the key and the line.

#[allow(dead_code)]
#[path = "../../rcfd-api/tests/random_f565/mod.rs"]
mod random_f565;

use random_f565::*;
use std::path::PathBuf;
use std::process::{Command, Output};

fn rcfd(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_rcfd")).args(args).output().unwrap()
}

/// A new folder with the case `text`: the folder and the path of the case.
fn place(name: &str, text: &str) -> (PathBuf, String) {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("f565-cli").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let case = dir.join("case.toml");
    std::fs::write(&case, text).unwrap();
    (dir, case.to_string_lossy().into_owned())
}

#[test]
fn a5_the_command_writes_the_numbers_of_the_library() {
    let rho = RHO.iter().map(|r| r.to_vec()).collect();
    let cases = [
        ("force", force_text(), Input::One),
        ("base", base_text(), Input::Base),
        ("patterns", patterns_text(Some(&rho_text())), Input::Several(Some(rho))),
    ];
    let mut missed = 0;
    for (name, text, input) in cases {
        let (dir, case) = place(name, &text);
        let out = dir.join("out");
        let o = rcfd(&["solid", &case, "--out", &out.to_string_lossy()]);
        assert_eq!(
            o.status.code(),
            Some(0),
            "A5 {name}: {}",
            String::from_utf8_lossy(&o.stderr)
        );
        let (n, of) = differing(&of_files(&out), &of_library(&library(input)));
        println!("A5 {name}: exit 0, {n} of {of} numbers differ (limit 0)");
        missed += n;
    }
    assert_eq!(missed, 0, "A5: numbers that differ from the library's");
}

#[test]
fn r4_refusals_by_the_command() {
    let mut met = 0;
    for (i, (text, path, start, words)) in acceptance_refusals().iter().enumerate() {
        let (dir, case) = place(&format!("r4-{i}"), text);
        let out = dir.join("out");
        let line = line_with(text, start).unwrap();
        for args in [
            vec!["solid", &case, "--check"],
            vec!["solid", &case, "--out", out.to_str().unwrap()],
        ] {
            let o = rcfd(&args);
            let err = String::from_utf8_lossy(&o.stderr).into_owned();
            println!("R4 {path} {:?}: exit {:?}, {}", args[2], o.status.code(), err.trim());
            let ok = o.status.code() == Some(3)
                && err.contains(&format!("line {line}: {path}:"))
                && words.iter().all(|w| err.contains(w))
                && !out.exists();
            met += usize::from(ok);
        }
    }
    assert_eq!(met, 6, "R4: refusals as registered");
}
