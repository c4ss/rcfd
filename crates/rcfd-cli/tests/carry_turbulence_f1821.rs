// ADR 1877: the record of this file, the primary ADR of its tests.
//! F-1821 (ADR 1877), K8: `--restart-from` refuses a turbulent file of another mesh as before and names the way that carries it.

use std::process::{Command, Output};

fn text(ny: usize) -> String {
    format!(
        "[mesh]\ngenerator = \"box_2d\"\nnx = 4\nny = {ny}\nlx = 0.4\nly = 1.0\nperiodic_x = true\n[physics]\nnu = 5e-5\n\
         [initial]\nvelocity = [1.0, 0.0, 0.0]\n[turbulence]\nmodel = \"k_omega_sst\"\n[boundaries.ymin]\nvelocity = \"fixed\"\n\
         [boundaries.ymax]\nvelocity = \"fixed\"\n[solver]\nalgorithm = \"simplec\"\nmax_iterations = 10\nbulk_velocity = 1.0\n"
    )
}

fn rcfd(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_rcfd")).args(args).output().unwrap()
}

#[test]
fn k8_the_refusal_names_the_way_that_carries_the_flow() {
    let d = std::env::temp_dir().join(format!("rcfd_f1821_cli_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    let path = |name: &str| d.join(name).to_str().unwrap().to_string();
    let (coarse, fine) = (path("coarse.toml"), path("fine.toml"));
    std::fs::write(&coarse, text(10)).unwrap();
    std::fs::write(&fine, text(20)).unwrap();
    let out = path("out");
    let o = rcfd(&["run", &coarse, "--out", &out]);
    assert!(matches!(o.status.code(), Some(0 | 5)), "{o:?}");
    let file = d.join("out").join("restart.rcfd").to_str().unwrap().to_string();
    let o = rcfd(&["run", &fine, "--out", &path("no"), "--restart-from", &file]);
    let err = String::from_utf8_lossy(&o.stderr).into_owned();
    println!("K8: {err}");
    assert_eq!(o.status.code(), Some(1), "{err}");
    assert!(
        err.contains("the file was written on another mesh, and the state of a turbulence model is not transferred between meshes"),
        "{err}"
    );
    assert!(err.contains("note: --interpolate-case"), "{err}");
    let o = rcfd(&[
        "run",
        &fine,
        "--out",
        &path("yes"),
        "--interpolate-case",
        &coarse,
        "--interpolate-checkpoint",
        &file,
    ]);
    let err = String::from_utf8_lossy(&o.stderr).into_owned();
    println!("K8: {err}");
    assert!(matches!(o.status.code(), Some(0 | 5)), "{err}");
    assert!(err.contains("\"carried\"") && err.contains("omega"), "{err}");
    std::fs::remove_dir_all(&d).unwrap();
}
