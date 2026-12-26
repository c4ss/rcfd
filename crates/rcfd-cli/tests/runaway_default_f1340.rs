//! F-1340 (ADR 1534, amendment 3), row E3 for the program: `rcfd run` ends with exit code 6 when the turbulence quantities run away,
//! `--set turbulence.stop_on_runaway=false` lets it go on, and a study and a map with such a point end with 6 and 5.

use std::path::PathBuf;
use std::process::Command;

#[test]
fn e3_the_program_ends_with_exit_code_6_unless_it_is_switched_off() {
    let d = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("f1340_default");
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    let text = include_str!("../../rcfd-api/tests/turbulence_runaway_said_f1340/annulus.in")
        .replace("@SCHEME@", "linear_upwind")
        .replace("stop_on_runaway = false\n", "");
    assert!(!text.contains("stop_on_runaway"));
    let study =
        "[study.parameters.scheme]\npath = \"turbulence.convection\"\nstrings = [\"linear_upwind\", \"tvd_van_leer\"]\n";
    let write = |name: &str, text: String| {
        std::fs::write(d.join(name), text).unwrap();
        d.join(name).to_str().unwrap().to_string()
    };
    let (one, two) = (write("one.toml", text.clone()), write("two.toml", text + study));
    let axis = "turbulence.convection=linear_upwind,tvd_van_leer";
    for (args, code) in [
        (vec!["run", &one], 6),
        (vec!["run", &one, "--set", "turbulence.stop_on_runaway=false"], 0),
        (vec!["study", &two, "--no-fields"], 6),
        (vec!["map", &one, "--axis", axis], 5),
    ] {
        let out = d.join(format!("out-{}-{code}", args[0]));
        let o = Command::new(env!("CARGO_BIN_EXE_rcfd"))
            .args(&args)
            .args(["--out", out.to_str().unwrap()])
            .output()
            .unwrap();
        let said = format!(
            "{}{}",
            String::from_utf8_lossy(&o.stdout),
            String::from_utf8_lossy(&o.stderr)
        );
        println!("E3 {args:?}: {:?}", o.status.code());
        assert_eq!(o.status.code(), Some(code), "{args:?}: {said}");
        assert!(said.contains("omega has run away: "), "{args:?}: {said}");
    }
}
