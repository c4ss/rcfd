//! F-1264 (ADR 1310 addendum 2), row R4: `rcfd-runner start` typed in a subfolder of a project. The runs are kept there, but the files
//! a case may name are those of the whole project, the nearest folder upwards with `rcfd-project.json`.

use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::time::{Duration, Instant};

const RUNNER: &str = env!("CARGO_BIN_EXE_rcfd-runner");
const BODY: &str = "[physics]\nnu = 0.01\n[boundaries.lid]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\n\
    [boundaries.walls]\nvelocity = \"fixed\"\n[solver]\nalgorithm = \"simplec\"\nconvection = \"upwind\"\nmax_iterations = 3\n";

/// The output of `c` through files, not pipes: on Windows a runner the command starts inherits its handles (ADR 0146),
/// so a pipe would stay open until that runner exits.
fn out_by_file(mut c: Command, dir: &Path) -> Output {
    use std::sync::atomic::{AtomicU64, Ordering};
    static N: AtomicU64 = AtomicU64::new(0);
    let n = N.fetch_add(1, Ordering::SeqCst);
    std::fs::create_dir_all(dir).unwrap();
    let (o, e) = (dir.join(format!("out-{n}.txt")), dir.join(format!("err-{n}.txt")));
    let status = c
        .stdin(std::process::Stdio::null())
        .stdout(std::fs::File::create(&o).unwrap())
        .stderr(std::fs::File::create(&e).unwrap())
        .status()
        .unwrap();
    Output {
        status,
        stdout: std::fs::read(&o).unwrap_or_default(),
        stderr: std::fs::read(&e).unwrap_or_default(),
    }
}

/// `rcfd-runner start <case>` in the folder `cases`: the state and the reason at the end.
fn run(cases: &Path, case: &str) -> (String, String) {
    let mut c = Command::new(RUNNER);
    c.args(["start", case, "--quiet"]).current_dir(cases);
    let o = out_by_file(c, &cases.join("../out"));
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    let status = cases
        .join("runs")
        .join(String::from_utf8_lossy(&o.stdout).trim())
        .join("status.json");
    let t0 = Instant::now();
    loop {
        let st: Value = std::fs::read(&status)
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or(Value::Null);
        if ["finished", "failed", "cancelled"].iter().any(|s| st["state"] == *s) {
            return (st["state"].as_str().unwrap().into(), st["reason"].to_string());
        }
        assert!(t0.elapsed() < Duration::from_secs(120), "{case}: {st}");
        std::thread::sleep(Duration::from_millis(50));
    }
}

/// The mesh is given as `mesh` below each folder `meshes`.
fn r4(tag: &str, mesh: &str) {
    let rcfd = Path::new(RUNNER).with_file_name(format!("rcfd{}", std::env::consts::EXE_SUFFIX));
    assert!(rcfd.is_file(), "{} missing (cargo build -p rcfd-cli)", rcfd.display());
    let dir: PathBuf = std::env::temp_dir().join(format!("rcfd_root_f1264_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    for d in [
        "project/cases",
        "project/meshes",
        "plain/cases",
        "plain/meshes",
        "meshes",
    ] {
        std::fs::create_dir_all(dir.join(d)).unwrap();
    }
    std::fs::write(
        dir.join("square.toml"),
        format!("[mesh]\ngenerator = \"cavity_2d\"\nnx = 6\nny = 6\n{BODY}"),
    )
    .unwrap();
    for d in ["project/meshes", "plain/meshes", "meshes"] {
        let mut c = Command::new(&rcfd);
        c.arg("convert")
            .arg(dir.join("square.toml"))
            .arg(dir.join(d).join("foam"));
        assert!(c.output().unwrap().status.success(), "{d}");
    }
    std::fs::write(
        dir.join("project/rcfd-project.json"),
        "{\"name\": \"f1264\", \"created\": \"now\"}",
    )
    .unwrap();
    let on = |file: &str| format!("[mesh]\nsource = \"file\"\nfile = \"{file}\"\n{BODY}");
    for (case, file) in [
        ("project/cases/in.toml", format!("../meshes/{mesh}")),
        ("project/cases/out.toml", format!("../../meshes/{mesh}")),
        ("plain/cases/up.toml", format!("../meshes/{mesh}")),
    ] {
        std::fs::write(dir.join(case), on(&file)).unwrap();
    }
    let mut rows = Vec::new();
    for (folder, case, want) in [
        ("project/cases", "in.toml", "finished"),
        ("project/cases", "out.toml", "failed"),
        ("plain/cases", "up.toml", "failed"),
    ] {
        let (state, reason) = run(&dir.join(folder), case);
        let refused = reason.contains("mesh.file") && reason.contains("outside the sandbox");
        let ok = state == want && refused == (want == "failed");
        println!(
            "R4: {folder}/{case}: {state} {reason}: {}",
            if ok { "met" } else { "MISSED" }
        );
        rows.push(ok);
    }
    for folder in ["project/cases", "plain/cases"] {
        let mut c = Command::new(RUNNER);
        c.args(["shutdown", "--quiet"]).current_dir(dir.join(folder));
        let _ = out_by_file(c, &dir);
    }
    assert!(rows.iter().all(|r| *r), "R4");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
#[ignore = "ADR 1310 amendment 2: faulty set-up, rcfd convert writes <folder>/polyMesh; corrected in r4_corrected"]
fn r4_a_run_started_in_a_subfolder_reads_the_whole_project() {
    r4("first", "foam");
}

#[test]
fn r4_corrected_a_run_started_in_a_subfolder_reads_the_whole_project() {
    r4("corrected", "foam/polyMesh");
}
