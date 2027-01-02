//! F-1662 (ADR 1744): `rcfd solid` with `[growth]`: the same files with 1 and 4 threads (B1), and a stop by `--stop-file` that
//! ends after a round with its files (S1 of D9).

#[path = "../../rcfd-api/tests/holed_plate/mod.rs"]
mod holed_plate;

use holed_plate::{case, folder, WIDE};
use serde_json::Value;
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Command, Stdio};

const S: f64 = 1.0e6;

fn rcfd(dir: &Path, out: &str, threads: &str) -> Command {
    let mut c = Command::new(env!("CARGO_BIN_EXE_rcfd"));
    c.current_dir(dir).env("RAYON_NUM_THREADS", threads);
    c.args(["solid", "case.toml", "--json", "--out", out]);
    c
}

#[test]
fn b1_s1_threads_and_a_stop_by_file() {
    let dir = folder("program", WIDE);
    let text = |rounds: usize, more: &str| {
        let more = format!("[growth]\nsurface = \"hole\"\nrounds = {rounds}\neven_within = 1e-6\n{more}");
        case([2.0 * S, S], &more)
    };
    std::fs::write(dir.join("case.toml"), text(4, "")).unwrap();
    for threads in ["1", "4"] {
        let o = rcfd(&dir, threads, threads).output().unwrap();
        assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
        let v: Value = serde_json::from_slice(&o.stdout).unwrap();
        assert_eq!((&v["ok"], &v["analysis"]), (&true.into(), &"growth".into()));
        assert_eq!(v["report"]["growth"]["ended"], "rounds");
    }
    let read = |out: &str, name: &str| std::fs::read(dir.join(out).join(name)).unwrap();
    for name in ["growth.state", "growth.rcfdmesh", "r.vtu"] {
        assert!(read("1", name) == read("4", name), "B1 {name}");
    }

    // stopped after its second round, then on to the fourth
    std::fs::write(dir.join("case.toml"), text(1000, "")).unwrap();
    let mut run = rcfd(&dir, "stopped", "4")
        .args(["--stop-file", "stop"])
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut seen = false;
    for line in BufReader::new(run.stderr.take().unwrap()).lines().map_while(Result::ok) {
        if line.starts_with("growth: round 2 of 1000") {
            std::fs::write(dir.join("stop"), "").unwrap();
            seen = true;
        }
    }
    let o = run.wait_with_output().unwrap();
    assert!(seen, "no second round");
    assert_eq!(o.status.code(), Some(7));
    let v: Value = serde_json::from_slice(&o.stdout).unwrap();
    assert_eq!(
        (&v["ok"], &v["exit_code"], &v["stopped"]),
        (&false.into(), &7.into(), &true.into())
    );
    let g = &v["report"]["growth"];
    let rounds = g["rounds"].as_u64().unwrap();
    println!("S1 stopped after round {rounds}");
    assert!(g["ended"] == "stopped" && (2..1000).contains(&rounds));
    let file: Value = serde_json::from_slice(&read("stopped", "r.json")).unwrap();
    assert_eq!(&file["growth"], g);
    for name in ["growth.state", "growth.rcfdmesh", "r.vtu"] {
        assert!(!read("stopped", name).is_empty());
    }
}
