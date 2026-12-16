//! ADR 1105 (F-857): the probe of ADR 0137's rule for `w49r_default_meshes_are_bit_identical`. The test's computation is
//! appended verbatim to `git archive` copies of the reference commit and of main, both are built in one target folder on
//! this machine, and the B3 and B2 hashes are printed and compared. On the branch for one dispatched Linux gate only; the
//! next commit deletes it (ADR 1105).

use std::path::{Path, PathBuf};
use std::process::Command;

/// The last commit with the unchanged generator and the test's own text (ADR 1105).
const REFERENCE: &str = "f556d86bd91979562e9057b9ea4346a311dfc977";
/// Main at issue; its code is the brief's commit's.
const MAIN: &str = "c7260ba40857bd60d4c9efaee331f4a3ce207dfe";

const PROBE: &str = r#"
#[test]
fn f857_probe() {
    for (id, c) in [("B3", F3), ("B2", F2)] {
        let m = rcfd_api::sim::build_mesh(&Case::parse_toml(&case_toml(c)).unwrap()).unwrap();
        println!("F857 {id} absent {} {:#018x}", m.n_cells(), m.content_hash());
    }
}
"#;

const PROBE_CAPPED: &str = r#"
#[test]
fn f857_probe_capped() {
    for (id, c) in [("B3", F3), ("B2", F2)] {
        let m = rcfd_api::sim::build_mesh(&Case::parse_toml(&case_toml_g(c, Some("capped"))).unwrap()).unwrap();
        println!("F857 {id} capped {} {:#018x}", m.n_cells(), m.content_hash());
    }
}
"#;

fn sh(cmd: &mut Command) -> String {
    let o = cmd.output().unwrap_or_else(|e| panic!("{cmd:?}: {e}"));
    let out = String::from_utf8_lossy(&o.stdout).into_owned();
    assert!(
        o.status.success(),
        "{cmd:?} failed:\n{out}\n{}",
        String::from_utf8_lossy(&o.stderr)
    );
    out
}

/// The `F857` lines of the appended probe, built and run in an archive of `sha`, each prefixed with the short commit.
/// `anywhere`: read an `F857 ` line wherever it starts in an output line (ADR 1105 amendment 1), not only at its start.
fn run_at(root: &Path, work: &Path, sha: &str, extra: &str, anywhere: bool) -> Vec<String> {
    let dir = work.join(&sha[..9]);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let tar = work.join(format!("{}.tar", &sha[..9]));
    sh(Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["archive", "--format=tar", "-o"])
        .arg(&tar)
        .arg(sha));
    // relative paths: GNU tar would read the drive letter of a Windows path as a remote host
    sh(Command::new("tar")
        .current_dir(work)
        .args(["-xf", &format!("{}.tar", &sha[..9]), "-C", &sha[..9]]));
    let test = dir.join("crates/rcfd-api/tests/fan01_hub_mesh_w49r.rs");
    let text = std::fs::read_to_string(&test).unwrap() + PROBE + extra;
    std::fs::write(&test, text).unwrap();
    let out = sh(Command::new("cargo")
        .current_dir(&dir)
        .env("CARGO_TARGET_DIR", work.join("target"))
        .args([
            "test",
            "--release",
            "--locked",
            "-p",
            "rcfd-api",
            "--test",
            "fan01_hub_mesh_w49r",
            "f857_probe",
        ])
        .args(["--", "--nocapture", "--test-threads=1"]));
    out.lines()
        .filter_map(|l| match anywhere {
            true => l.find("F857 ").map(|i| &l[i + 5..]),
            false => l.strip_prefix("F857 "),
        })
        .map(|l| format!("{} {l}", &sha[..9]))
        .collect()
}

#[test]
#[ignore = "ADR 1105 W1 record: missed, the B3 line follows libtest's `test ... ` on one line; see amendment 1"]
fn f857_w49r_rule_of_adr_0137() {
    probe(false);
}

/// ADR 1105 amendment 1 (W1', L1').
#[test]
fn f857_w49r_rule_of_adr_0137_amended() {
    probe(true);
}

fn probe(anywhere: bool) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let work = std::env::var_os("F857_PROBE_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| std::env::temp_dir().join("f857-probe"));
    std::fs::create_dir_all(&work).unwrap();
    let mut lines = vec![format!("platform {} {}", std::env::consts::OS, std::env::consts::ARCH)];
    lines.push(sh(Command::new("rustc").arg("-V")).trim().to_string());
    if cfg!(target_os = "linux") {
        lines.push(sh(Command::new("uname").arg("-srm")).trim().to_string());
        let os = std::fs::read_to_string("/etc/os-release").unwrap_or_default();
        lines.extend(os.lines().filter(|l| l.starts_with("PRETTY_NAME=")).map(str::to_string));
        lines.extend(
            sh(Command::new("ldd").arg("--version"))
                .lines()
                .take(1)
                .map(str::to_string),
        );
    }
    let n_env = lines.len();
    lines.extend(run_at(&root, &work, REFERENCE, "", anywhere));
    lines.extend(run_at(&root, &work, MAIN, PROBE_CAPPED, anywhere));
    let report = lines.join("\n");
    println!("{report}");
    let gate_out = root.join("gate-out");
    if gate_out.is_dir() {
        std::fs::write(gate_out.join("f857_probe.txt"), &report).unwrap();
    }
    // ADR 0137 conditions 1 and 2: per mesh, one (cells, hash) at the reference and at main, in both forms of main.
    for id in ["B3", "B2"] {
        let vals: Vec<&str> = lines[n_env..]
            .iter()
            .filter(|l| l.split(' ').nth(1) == Some(id))
            .map(|l| l.splitn(4, ' ').nth(3).unwrap())
            .collect();
        assert_eq!(vals.len(), 3, "{id}: expected three lines\n{report}");
        assert!(vals.iter().all(|v| *v == vals[0]), "{id}: values differ\n{report}");
    }
}
