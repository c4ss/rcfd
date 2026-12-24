//! ADR 1385 (F-1223), K6: the warning SV305 through the real `rcfd`: `rcfd run` (the error output and a `warning` event after
//! `start`), `rcfd run --check-only` and `rcfd check`, with the text of `validate_case`; none with `corrected`.

use rcfd_api::validate_case::{validate, Input};
use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn rcfd(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_rcfd")).args(args).output().unwrap()
}

fn text(diagonal: &str) -> String {
    format!(
        r#"[mesh]
generator = "annulus_3d"
nx = 24
ny = 6
nz = 1
r_in = 1.0
r_out = 2.0
lz = 0.1

[physics]
nu = 0.01

[initial]
velocity_expression_x = "-y * 1 [1/s]"
velocity_expression_y = "x * 1 [1/s]"

[boundaries.inner]
velocity = "fixed"

[boundaries.outer]
velocity = "fixed"

[boundaries.zmin]
velocity = "symmetry"

[boundaries.zmax]
velocity = "symmetry"

[solver]
component_diagonal = "{diagonal}"
algorithm = "piso"
dt = 0.01
end_time = 0.03
"#
    )
}

fn events(text: &[u8]) -> Vec<Value> {
    String::from_utf8_lossy(text)
        .lines()
        .filter_map(|l| serde_json::from_str(l).ok())
        .collect()
}

fn validated(text: &str) -> Option<String> {
    let r = validate(&Input {
        text,
        is_json: false,
        solid: false,
        base_dir: Path::new("."),
        root: Path::new("."),
        confine: &|_, _| Ok(()),
    });
    let d = r.diagnostics.into_iter().find(|d| d["code"] == "SV305")?;
    Some(d["message"].as_str().unwrap().to_string())
}

#[test]
fn k6_rcfd_run_and_check_show_the_warning() {
    let dir: PathBuf = std::env::temp_dir().join(format!("rcfd_f1223_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    for diagonal in ["averaged", "corrected"] {
        let text = text(diagonal);
        let want = validated(&text);
        assert_eq!(want.is_some(), diagonal == "averaged");
        let file = dir.join(format!("{diagonal}.toml"));
        std::fs::write(&file, &text).unwrap();
        let file = file.display().to_string();
        let (out, status) = (dir.join(diagonal), dir.join(format!("{diagonal}.jsonl")));
        let o = rcfd(&[
            "run",
            &file,
            "--out",
            out.to_str().unwrap(),
            "--status-file",
            status.to_str().unwrap(),
        ]);
        let err = String::from_utf8_lossy(&o.stderr).to_string();
        assert!(o.status.success(), "{err}");
        let ev = events(&std::fs::read(&status).unwrap());
        let at = |f: &dyn Fn(&Value) -> bool| ev.iter().position(f);
        let start = at(&|e| e["event"] == "start").unwrap();
        let warned: Vec<&Value> = ev.iter().filter(|e| e["rule"] == "SV305").collect();
        let check = rcfd(&["run", &file, "--check-only", "--json"]);
        let check2 = rcfd(&["check", &file]);
        let all = |o: &Output| {
            format!(
                "{}{}",
                String::from_utf8_lossy(&o.stdout),
                String::from_utf8_lossy(&o.stderr)
            )
        };
        match &want {
            Some(m) => {
                assert!(err.contains(m.as_str()), "{err}");
                assert_eq!(warned.len(), 1);
                assert_eq!(warned[0]["message"], m.as_str());
                assert_eq!(warned[0]["event"], "warning");
                assert!(at(&|e| e["rule"] == "SV305").unwrap() > start);
            }
            None => {
                assert!(!err.contains("SV305"), "{err}");
                assert!(warned.is_empty());
            }
        }
        for o in [&check, &check2] {
            assert!(o.status.success(), "{}", all(o));
            assert_eq!(all(o).contains("SV305"), want.is_some(), "{}", all(o));
        }
        println!("K6 {diagonal}: {} warning events, exit 0", warned.len());
    }
    let _ = std::fs::remove_dir_all(&dir);
}
