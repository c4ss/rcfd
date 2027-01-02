//! F-1661 (ADR 1743): `rcfd solid` with `--checkpoint`, `--continue-from` and `--stop-file`. K4: the program killed by force
//! and continued; K5: a file of another kind; K11: a stop by file; the refusals of D8.

#[path = "../../rcfd-api/tests/f1643/cases.rs"]
mod cases;

use cases::{case, cells};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::time::{Duration, Instant};

const SAME: f64 = 1e-10;

/// A small cavity whose checkpoint `rcfd run` writes.
const FLOW: &str = "[mesh]\ngenerator = \"cavity_2d\"\nnx = 6\nny = 6\n[physics]\nnu = 0.01\n[boundaries.lid]\n\
    velocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\n[boundaries.walls]\nvelocity = \"fixed\"\n[solver]\n\
    algorithm = \"simplec\"\nconvection = \"upwind\"\nmax_iterations = 3\n";

fn folder(name: &str) -> PathBuf {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("f1661").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(
        dir.join("case.toml"),
        case("F", cells("1"), "condense = \"off\"\nsteps = 2"),
    )
    .unwrap();
    dir
}

fn command(dir: &Path, args: &[&str]) -> Command {
    let mut c = Command::new(env!("CARGO_BIN_EXE_rcfd"));
    c.current_dir(dir).args(["solid", "case.toml"]).args(args);
    c
}

fn start(dir: &Path, args: &[&str]) -> Child {
    let mut c = command(dir, args);
    c.stdout(Stdio::null()).stderr(Stdio::null()).spawn().unwrap()
}

fn finish(dir: &Path, args: &[&str]) -> Output {
    command(dir, args).output().unwrap()
}

/// Waits until the file `state` was written anew after `than`; its time, or `None` when the program ended first.
fn written_after(
    state: &Path,
    than: Option<std::time::SystemTime>,
    child: &mut Child,
) -> Option<std::time::SystemTime> {
    let begun = Instant::now();
    loop {
        let now = std::fs::metadata(state).and_then(|m| m.modified()).ok();
        if now.is_some() && now != than {
            return now;
        }
        if child.try_wait().unwrap().is_some() {
            return None;
        }
        assert!(begun.elapsed() < Duration::from_secs(120), "no checkpoint");
        std::thread::sleep(Duration::from_millis(1));
    }
}

/// The numbers of the report that K1 compares.
fn answer(dir: &Path) -> Vec<f64> {
    let r: Value = serde_json::from_slice(&std::fs::read(dir.join("case.json")).unwrap()).unwrap();
    let of = &r["contacts"]["split"];
    let mut out = vec![
        r["displacement"]["max_magnitude"].as_f64().unwrap(),
        of["normal_force"].as_f64().unwrap(),
        of["largest_slip"].as_f64().unwrap(),
        r["preloads"]["bolt"]["force"].as_f64().unwrap(),
    ];
    out.extend(
        of["friction_force"]
            .as_array()
            .unwrap()
            .iter()
            .map(|f| f.as_f64().unwrap()),
    );
    out
}

fn close(a: &[f64], b: &[f64]) {
    // each force against the largest force, the others against themselves
    let size = a[4..].iter().fold(0.0f64, |m, v| m.max(v.abs()));
    for (k, (x, y)) in a.iter().zip(b).enumerate() {
        let off = (x - y).abs() / if k < 4 { x.abs() } else { size };
        println!("value {k}: {off:.3e} (limit <= {SAME:e})");
        assert!(off <= SAME, "value {k}: {x} and {y}");
    }
}

/// K4: killed again and again at growing distances, each time continued from what the kill left.
#[test]
fn k4_killed_by_force_and_continued() {
    let dir = folder("killed");
    let state = dir.join("state");
    assert!(finish(&dir, &[]).status.success());
    let whole = answer(&dir);
    std::fs::remove_file(dir.join("case.json")).unwrap();
    let every = ["--checkpoint", "state", "--checkpoint-every", "1"];
    let on = [&every[..], &["--continue-from", "state"][..]].concat();
    let (mut kills, mut saves) = (0, 3);
    let mut args = &every[..];
    loop {
        let mut child = start(&dir, args);
        let mut seen = std::fs::metadata(&state).and_then(|m| m.modified()).ok();
        let mut ended = false;
        for _ in 0..saves {
            match written_after(&state, seen, &mut child) {
                Some(t) => seen = Some(t),
                None => {
                    ended = true;
                    break;
                }
            }
        }
        if ended {
            assert!(child.wait().unwrap().success(), "a continued run failed");
            break;
        }
        child.kill().unwrap();
        child.wait().unwrap();
        kills += 1;
        saves += 4;
        args = &on;
    }
    println!("K4: {kills} kills");
    assert!(kills >= 3, "{kills} kills");
    close(&whole, &answer(&dir));
}

/// K11: a stop by file saves the state and leaves no result.
#[test]
fn k11_a_stop_by_file_saves_the_state() {
    let dir = folder("stopped");
    let state = dir.join("state");
    assert!(finish(&dir, &[]).status.success());
    let whole = answer(&dir);
    for f in ["case.json", "case.vtu"] {
        std::fs::remove_file(dir.join(f)).unwrap();
    }
    let args = [
        "--checkpoint",
        "state",
        "--checkpoint-every",
        "5",
        "--stop-file",
        "stop",
    ];
    let mut child = start(&dir, &args);
    written_after(&state, None, &mut child).expect("a checkpoint before the end");
    std::fs::write(dir.join("stop"), "").unwrap();
    assert_eq!(child.wait().unwrap().code(), Some(7));
    assert!(!dir.join("case.json").exists() && !dir.join("case.vtu").exists());
    let o = finish(&dir, &["--continue-from", "state"]);
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    close(&whole, &answer(&dir));
}

/// K5 and D8.
#[test]
fn k5_what_is_no_checkpoint_of_a_solid_run_is_refused() {
    let dir = folder("refused");
    std::fs::write(dir.join("flow.toml"), FLOW).unwrap();
    let mut c = Command::new(env!("CARGO_BIN_EXE_rcfd"));
    let run = c
        .current_dir(&dir)
        .args(["run", "flow.toml", "--quiet", "--checkpoint", "other"]);
    run.output().unwrap();
    assert!(dir.join("other").is_file(), "`rcfd run` left no checkpoint");
    std::fs::write(dir.join("linear.toml"), case("G", [[1; 3], [2; 3]], "")).unwrap();
    let rows: [(&[&str], i32, &str); 5] = [
        (&["--continue-from", "other"], 1, "no checkpoint of a solid run"),
        (&["--continue-from", "nothing"], 1, "--continue-from"),
        (
            &["--checkpoint-every", "3"],
            2,
            "--checkpoint-every goes with --checkpoint",
        ),
        (&["--checkpoint", "state", "--checkpoint-every", "0"], 2, "at least 1"),
        (&["--checkpoint"], 2, "--checkpoint needs a file"),
    ];
    for (args, code, said) in rows {
        let o = finish(&dir, args);
        let text = String::from_utf8_lossy(&o.stderr).into_owned();
        println!("{args:?}: {:?} {text}", o.status.code());
        assert!(o.status.code() == Some(code) && text.contains(said), "{args:?}: {text}");
    }
    let mut c = Command::new(env!("CARGO_BIN_EXE_rcfd"));
    let o = c
        .current_dir(&dir)
        .args(["solid", "linear.toml", "--checkpoint", "state"])
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&o.stderr).into_owned();
    assert!(
        o.status.code() == Some(2) && text.contains("static case with [contacts]"),
        "{text}"
    );
    assert!(!dir.join("state").exists());
}
