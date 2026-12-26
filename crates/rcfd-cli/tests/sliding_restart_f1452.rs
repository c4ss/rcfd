// ADR 1591: the record of this file, the primary ADR of its tests.
//! F-1452 (ADR 1591), row R4: a sliding SST run that the command line stops after 13 steps and continues ends in the files and the
//! report values of the run that was not stopped; a rotor driven by a motion gets no file and the reason.

#[path = "../../rcfd-api/tests/f1452/mod.rs"]
mod f1452;

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn rcfd(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_rcfd")).args(args).output().unwrap()
}

fn tmp() -> PathBuf {
    let d = std::env::temp_dir().join(format!("rcfd_f1452_cli_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

/// The columns and the last row of `monitors.csv`.
fn last_row(dir: &Path) -> (String, String) {
    let t = std::fs::read_to_string(dir.join("monitors.csv")).unwrap();
    (t.lines().next().unwrap().into(), t.lines().last().unwrap().into())
}

/// The result files that hold fields.
fn solution(dir: &Path) -> Vec<(String, Vec<u8>)> {
    let mut out: Vec<_> = (std::fs::read_dir(dir).unwrap())
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == "vtu" || x == "vtk"))
        .map(|p| {
            (
                p.file_name().unwrap().to_string_lossy().into(),
                std::fs::read(&p).unwrap(),
            )
        })
        .collect();
    out.sort();
    out
}

#[test]
fn r4_the_command_line_goes_on_with_a_sliding_run() {
    let d = tmp();
    let write = |name: &str, t: &str| {
        let f = d.join(name);
        std::fs::write(&f, t).unwrap();
        f.to_str().unwrap().to_string()
    };
    let case = write("case.toml", &(f1452::bdf2(&f1452::text(true)) + f1452::SST));
    let run = |out: &str, more: &[&str]| {
        let dir = d.join(out);
        let mut args = vec!["run", case.as_str(), "--quiet", "--out", dir.to_str().unwrap()];
        args.extend(more);
        let o = rcfd(&args);
        assert!(
            dir.join("restart.rcfd").exists(),
            "{}",
            String::from_utf8_lossy(&o.stderr)
        );
        dir
    };
    let whole = run("whole", &["--max-steps", "20"]);
    let half = run("half", &["--max-steps", "13"]).join("restart.rcfd");
    let rest = run("rest", &["--max-steps", "7", "--continue-from", half.to_str().unwrap()]);
    let (a, b) = (solution(&whole), solution(&rest));
    let same = |f: &str| std::fs::read(whole.join(f)).unwrap() == std::fs::read(rest.join(f)).unwrap();
    println!(
        "R4: {} solution files, equal {}; restart file equal {}; last row equal {}",
        a.len(),
        a == b,
        same("restart.rcfd"),
        last_row(&whole) == last_row(&rest)
    );
    assert!(!a.is_empty());
    assert!(a == b && same("restart.rcfd"));
    assert_eq!(last_row(&whole), last_row(&rest));
    // a case that cannot be continued: exit code 1 and the reason
    let motion = "motion = \"rotor\"\n\n[motions.rotor]\nregion = \"rotor\"\naxis = [0.0, 0.0, 1.0]\nkind = \"prescribed\"\nangular_velocity = 1.0\n";
    let turning = write(
        "motion.toml",
        &f1452::change(
            &(f1452::bdf2(&f1452::text(true)) + f1452::SST),
            "angular_velocity = 1.0\n",
            motion,
        ),
    );
    let o = rcfd(&["run", &turning, "--quiet", "--continue-from", half.to_str().unwrap()]);
    let said = String::from_utf8_lossy(&o.stderr).to_string();
    println!("R4 refused: {said}");
    assert_eq!(o.status.code(), Some(1));
    assert!(said.contains("motion that turns the rotor"), "{said}");
    std::fs::remove_dir_all(&d).unwrap();
}
