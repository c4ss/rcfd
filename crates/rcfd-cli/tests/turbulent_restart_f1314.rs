// ADR 1383: the record of this file, the primary ADR of its tests.
//! F-1314 (ADR 1383), row P1: a k-omega SST run that the command line stops and continues ends in the restart file of the
//! uninterrupted run, byte for byte: `--continue-from`, `--restart-from`, `rcfd restart` and a chain of two stages.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const CASE: &str = r#"[mesh]
generator = "annulus_3d_sector_cylindrical_interface"
nx = 24
ny = 6
nx_right = 20
ny_right = 6
sector_angle = 60.0
nz = 3
nz_right = 3
r_in = 1.0
r_interface = 1.5
r_out = 2.0
lz = 0.5
[physics]
nu = 2e-4
[initial]
velocity = [0.0, 0.0, 1.0]
[turbulence]
model = "k_omega_sst"
k_initial = 0.01
omega_initial = 10.0
[boundaries.inner]
velocity = "fixed"
[boundaries.outer]
velocity = "fixed"
[boundaries.zmin]
velocity = "fixed"
velocity_value = [0.0, 0.0, 1.0]
turbulence_length = 0.05
[boundaries.zmax]
velocity = "zero_gradient"
pressure = "fixed"
[sources.frame]
type = "rotating_frame"
rotation_axis = [0.0, 0.0, 1.0]
angular_velocity = 0.5
centrifugal = true
[solver]
"#;
const STEADY: &str = "algorithm = \"simplec\"\nconvection = \"upwind\"\nmax_iterations = 24\n";
const TRANSIENT: &str = "algorithm = \"pimple\"\nn_outer = 2\nconvection = \"upwind\"\ntime_scheme = \"bdf2\"\ndt = 0.02\nend_time = 10.0\n";

fn rcfd(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_rcfd")).args(args).output().unwrap()
}

/// Runs `args` with `--out <dir>/<out>` and returns the restart file it leaves.
fn run(dir: &Path, out: &str, args: &[&str]) -> PathBuf {
    let folder = dir.join(out);
    let o = rcfd(&[args, &["--out", folder.to_str().unwrap()]].concat());
    let err = String::from_utf8_lossy(&o.stderr);
    // 5: the iteration cap of a steady run was reached
    assert!(
        matches!(o.status.code(), Some(0 | 5)),
        "{args:?}: {:?}\n{err}",
        o.status
    );
    folder.join("restart.rcfd")
}

fn same(what: &str, a: &Path, b: &Path) {
    let [x, y] = [a, b].map(|f| std::fs::read(f).unwrap_or_else(|e| panic!("{what}: {}: {e}", f.display())));
    println!("P1 {what}: {} bytes, equal {}", x.len(), x == y);
    assert!(x == y, "P1 {what}: the restart files differ");
}

#[test]
fn p1_a_stopped_and_continued_run_ends_where_the_uninterrupted_one_does() {
    let d = std::env::temp_dir().join(format!("rcfd_f1314_cli_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    for (name, solver) in [("steady", STEADY), ("transient", TRANSIENT)] {
        let file = d.join(format!("{name}.toml"));
        std::fs::write(&file, format!("{CASE}{solver}")).unwrap();
        let case = file.to_str().unwrap();
        let at = |part: &str| format!("{name}_{part}");
        let half = run(&d, &at("half"), &["run", case, "--max-steps", "12"]);
        let half = half.to_str().unwrap();
        let whole = run(&d, &at("whole"), &["run", case, "--max-steps", "24"]);
        for (how, args) in [
            ("continue-from", ["run", case, "--continue-from", half]),
            ("restart-from", ["run", case, "--restart-from", half]),
            ("restart", ["restart", case, "--from", half]),
        ] {
            let end = run(&d, &at(how), &[&args[..], &["--max-steps", "12"]].concat());
            same(&at(how), &whole, &end);
        }
    }
    let chain = d.join("chain.toml");
    let stages = "[chain]\nsequence = [\"first\", \"second\"]\n[chain.stages.first]\nset = [\"solver.max_iterations=12\"]\nallow_unconverged = true\n[chain.stages.second]\nset = [\"solver.max_iterations=24\"]\nallow_unconverged = true\n";
    std::fs::write(&chain, format!("{CASE}{STEADY}{stages}")).unwrap();
    run(&d, "chain", &["run", chain.to_str().unwrap()]);
    same(
        "chain",
        &d.join("steady_whole/restart.rcfd"),
        &d.join("chain/second/restart.rcfd"),
    );
    std::fs::remove_dir_all(&d).unwrap();
}
