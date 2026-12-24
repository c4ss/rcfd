//! F-1358 (ADR 1437) K2: `rcfd run` on a case file whose coupled step overflows ends with exit code 6 and says so in its `finish` event.

use serde_json::Value;
use std::process::Command;

const SOLVER: &str = "convection = \"central\"\ncomponent_diagonal = \"corrected\"\nmomentum_rel_tol = 1e-13\npressure_rel_tol = 1e-13\npressure_abs_tol = 1e-16\nmomentum_max_iter = 5000\npressure_max_iter = 5000\ndt = 0.005\nend_time = 0.05\n";

/// A solved rotor whose steps are sub-iterated at most `cap` times; `u` is the speed of the start.
fn implicit(cap: usize, u: &str, more: &str) -> String {
    format!(
        "[mesh]\ngenerator = \"annulus_3d_cylindrical_interface\"\nnx = 48\nnx_right = 40\nny = 6\nny_right = 6\nnz = 1\nnz_right = 1\nr_in = 1.0\nr_interface = 1.5\nr_out = 2.0\nlz = 0.1\n
[mesh.sliding]\nmotion = \"rotor\"\n
[physics]\nnu = 0.01\n
[initial]\nvelocity_expression_x = \"-{u} [1/s] * y\"\nvelocity_expression_y = \"{u} [1/s] * x\"\n
[boundaries.inner]\nvelocity = \"fixed\"\n[boundaries.outer]\nvelocity = \"fixed\"\n[boundaries.zmin]\nvelocity = \"symmetry\"\n[boundaries.zmax]\nvelocity = \"symmetry\"\n
[solver]\nalgorithm = \"piso\"\nnon_orthogonal_correctors = 6\n{SOLVER}{more}
[motions.rotor]\nregion = \"rotor\"\naxis = [0.0, 0.0, 1.0]\nkind = \"solved\"\ninertia = 1.0\ncoupling = {{ scheme = \"implicit\", max_iterations = {cap} }}\n
[motions.rotor.initial]\nangular_velocity = 1.0\n"
    )
}

/// The piston on the box, its fluid load strongly coupled; `drive` is its dynamic mesh.
fn piston(drive: &str, u: &str, more: &str) -> String {
    format!(
        "[mesh]\ngenerator = \"box_2d\"\nnx = 20\nny = 2\nlx = 1.0\nly = 0.2\n
[physics]\nnu = 0.01\nrho = 1.0\ngravity = [5.0, 0.0, 0.0]\n
[initial]\nvelocity = [{u}, 0.0, 0.0]\n
[boundaries.xmin]\nvelocity = \"fixed\"\n[boundaries.xmax]\nvelocity = \"zero_gradient\"\npressure = \"fixed\"\npressure_value = 0.0\n[boundaries.ymin]\nvelocity = \"zero_gradient\"\n[boundaries.ymax]\nvelocity = \"zero_gradient\"\n
[solver]\nalgorithm = \"piso\"\n{SOLVER}{more}
[dynamic_mesh]\nenabled = true\nmoving_patches = [\"xmin\"]\nfixed_patches = [\"xmax\"]\ndeformation = \"smoothing\"\n{drive}"
    )
}

fn body(u: &str, coupling: &str, more: &str) -> String {
    let drive = format!(
        "motion = \"six_dof\"\n[dynamic_mesh.six_dof]\nmass = 0.2\ninertia = [1.0, 1.0, 1.0]\ntranslation_locked = [false, true, true]\ngravity = true\n[dynamic_mesh.six_dof.coupling]\nscheme = \"strong\"\nadded_mass = 0.2\n{coupling}"
    );
    piston(&drive, u, more)
}

#[test]
fn k2_the_binary_ends_with_6() {
    let dir = std::env::temp_dir().join(format!("rcfd_f1358_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let off = "divergence_courant_limit = 1e300\n";
    for (name, text) in [
        ("implicit", implicit(20, "1e200", off)),
        ("body", body("1e200", "", off)),
    ] {
        let file = dir.join(format!("{name}.toml"));
        std::fs::write(&file, text).unwrap();
        let o = Command::new(env!("CARGO_BIN_EXE_rcfd"))
            .args(["run", file.to_str().unwrap(), "--status-json", "--out"])
            .arg(dir.join(name))
            .output()
            .unwrap();
        let events = String::from_utf8_lossy(&o.stdout);
        let last = events.lines().rev().find(|l| l.contains("finish"));
        println!(
            "K2 {name}: exit {:?}: {last:?}\n{}",
            o.status.code(),
            String::from_utf8_lossy(&o.stderr)
        );
        let last: Value = serde_json::from_str(last.unwrap()).unwrap();
        assert_eq!(o.status.code(), Some(6), "{name}");
        assert!(last["state"] == "diverged" && last["exit_code"] == 6, "{name}: {last}");
        assert!(last["divergence"]["kind"] == "non_finite", "{name}: {last}");
        assert!(
            last["reason"].as_str().unwrap().contains("iteration 1"),
            "{name}: {last}"
        );
    }
    let _ = std::fs::remove_dir_all(&dir);
}
