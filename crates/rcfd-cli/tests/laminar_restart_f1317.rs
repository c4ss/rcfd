// ADR 1395: the record of this file, the primary ADR of its tests.
//! F-1317 (ADR 1395), row P1: a laminar run in a rotating frame and one with `solver.bulk_velocity` that the command line stops
//! and continues end in the restart file of the uninterrupted run, byte for byte: `--continue-from`, `--restart-from`,
//! `rcfd restart` and a chain of two stages. Row O2: a file of the program before is continued with one warning in words.

#[path = "../../rcfd-api/tests/f1317/mod.rs"]
mod f1317;

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn rcfd(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_rcfd")).args(args).output().unwrap()
}

/// Runs `args` with `--out <dir>/<out>` and returns the restart file it leaves and its error stream.
fn run(dir: &Path, out: &str, args: &[&str]) -> (PathBuf, String) {
    let folder = dir.join(out);
    let o = rcfd(&[args, &["--out", folder.to_str().unwrap()]].concat());
    let err = String::from_utf8_lossy(&o.stderr).into_owned();
    // 5: the iteration cap of a steady run was reached
    assert!(
        matches!(o.status.code(), Some(0 | 5)),
        "{args:?}: {:?}\n{err}",
        o.status
    );
    (folder.join("restart.rcfd"), err)
}

fn same(what: &str, a: &Path, b: &Path) {
    let [x, y] = [a, b].map(|f| std::fs::read(f).unwrap_or_else(|e| panic!("{what}: {}: {e}", f.display())));
    println!("P1 {what}: {} bytes, equal {}", x.len(), x == y);
    assert!(x == y, "P1 {what}: the restart files differ");
}

fn scratch(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("rcfd_f1317_cli_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

#[test]
fn p1_a_stopped_and_continued_run_ends_where_the_uninterrupted_one_does() {
    let d = scratch("p1");
    for (name, text) in [
        ("frame", f1317::rotating(&f1317::simplec(), "")),
        ("bulk", f1317::bulk(&f1317::simplec())),
    ] {
        let file = d.join(format!("{name}.toml"));
        std::fs::write(&file, &text).unwrap();
        let case = file.to_str().unwrap();
        let at = |part: &str| format!("{name}_{part}");
        let (half, _) = run(&d, &at("half"), &["run", case, "--max-steps", "12"]);
        let half = half.to_str().unwrap();
        let (whole, _) = run(&d, &at("whole"), &["run", case, "--max-steps", "24"]);
        for (how, args) in [
            ("continue-from", ["run", case, "--continue-from", half]),
            ("restart-from", ["run", case, "--restart-from", half]),
            ("restart", ["restart", case, "--from", half]),
        ] {
            let (end, err) = run(&d, &at(how), &[&args[..], &["--max-steps", "12"]].concat());
            assert!(!err.contains("does not hold"), "{err}");
            same(&at(how), &whole, &end);
        }
        let chain = d.join(format!("{name}_chain.toml"));
        let stages = "\n[chain]\nsequence = [\"first\", \"second\"]\n[chain.stages.first]\nset = [\"solver.max_iterations=12\"]\nallow_unconverged = true\n[chain.stages.second]\nset = [\"solver.max_iterations=24\"]\nallow_unconverged = true\n";
        std::fs::write(&chain, format!("{text}{stages}")).unwrap();
        run(&d, &at("chain"), &["run", chain.to_str().unwrap()]);
        same(&at("chain"), &whole, &d.join(at("chain")).join("second/restart.rcfd"));
    }
    std::fs::remove_dir_all(&d).unwrap();
}

#[test]
fn o2_the_words_for_an_old_file() {
    let d = scratch("o2");
    let file = d.join("small.toml");
    std::fs::write(&file, f1317::small_rotating()).unwrap();
    let old = Path::new(env!("CARGO_MANIFEST_DIR")).join("../rcfd-api/tests/f1317/old_rotating.rcfd");
    let args = ["run", file.to_str().unwrap(), "--continue-from", old.to_str().unwrap()];
    let (_, err) = run(&d, "out", &[&args[..], &["--max-steps", "12"]].concat());
    let said: Vec<&str> = err.lines().filter(|l| l.contains("does not hold")).collect();
    println!("O2: {said:?}");
    assert_eq!(said.len(), 1, "{err}");
    assert!(
        said[0].contains("wall pressure terms") && said[0].contains("starts from"),
        "{err}"
    );
    std::fs::remove_dir_all(&d).unwrap();
}
