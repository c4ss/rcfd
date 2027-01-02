// ADR 1899: the record of this file, the primary ADR of its tests.
//! F-1843 (ADR 1899), rows B4, B5 and B7: a run with an ideal gas that the command line stops and carries on ends in the files of the
//! uninterrupted run, byte for byte, with 1 and with 2 threads.

#[path = "../../rcfd-api/tests/f1843/mod.rs"]
mod f1843;

use f1843::{closed_box, compressible, Channel, CHANNEL, TOTAL};
use std::path::{Path, PathBuf};
use std::process::Command;

/// Runs `args` with `--out <out>` and returns that folder.
fn run(out: PathBuf, args: &[&str]) -> PathBuf {
    let all = [args, &["--out", out.to_str().unwrap()]].concat();
    let o = Command::new(env!("CARGO_BIN_EXE_rcfd")).args(&all).output().unwrap();
    let err = String::from_utf8_lossy(&o.stderr);
    // 5: the iteration cap of a steady run was reached
    assert!(matches!(o.status.code(), Some(0 | 5)), "{all:?}: {:?}\n{err}", o.status);
    assert!(!err.contains("cannot be restarted"), "{err}");
    out
}

fn same(what: &str, a: &Path, b: &Path) {
    for name in ["restart.rcfd", "solution.vtu"] {
        let [x, y] = [a, b].map(|d| std::fs::read(d.join(name)).unwrap_or_else(|e| panic!("{what} {name}: {e}")));
        println!("{what}, {name}: {} bytes, equal {}", x.len(), x == y);
        assert!(x == y, "{what}: {name} differs");
    }
}

#[test]
fn b4_b5_a_stopped_run_ends_in_the_files_of_the_uninterrupted_one() {
    let d = std::env::temp_dir().join(format!("rcfd_f1843_cli_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    // large enough for the pressure solver and the kernels to share the work
    let cells = [100, 50];
    for (name, text) in [
        ("sst", Channel { cells, ..CHANNEL }.text()),
        (
            "laminar",
            Channel {
                cells,
                turbulence: "",
                ..CHANNEL
            }
            .text(),
        ),
        ("box", closed_box("simplec", 64)),
        (
            "compressible",
            compressible("simplec", true, TOTAL).replace("nx = 24\nny = 12", "nx = 100\nny = 50"),
        ),
    ] {
        let file = d.join(format!("{name}.toml"));
        std::fs::write(&file, &text).unwrap();
        let case = file.to_str().unwrap();
        for threads in ["1", "2"] {
            let at = |part: &str| d.join(format!("{name}_{threads}_{part}"));
            let common = ["--threads", threads, "--checkpoint-every", "5", "--max-steps"];
            let half = run(at("half"), &[&["run", case], &common[..], &["8"]].concat());
            let whole = run(at("whole"), &[&["run", case], &common[..], &["16"]].concat());
            let half = half.join("restart.rcfd");
            for how in ["--continue-from", "--restart-from"] {
                let args = [&["run", case, how, half.to_str().unwrap()], &common[..], &["8"]].concat();
                let end = run(at(&how[2..]), &args);
                same(&format!("{name}, {threads} threads, {how}"), &whole, &end);
            }
        }
    }
    std::fs::remove_dir_all(&d).unwrap();
}
