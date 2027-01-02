//! F-1832 (ADR 1888), row Q8: after refusals `check`, `run` and `validate` say that the later checks have not run.

use serde_json::Value;
use std::path::PathBuf;
use std::process::{Command, Output};

const CASE: &str = "[mesh]\ngenerator = \"cavity_2d\"\nnx = 8\nny = 8\n[physics]\nnu = 0.01\n\
    [boundaries.lid]\nvelocity = \"fixed\"\nvelocity_value = [1.0, 0.0, 0.0]\n[boundaries.walls]\nvelocity = \"fixed\"\n\
    [solver]\nalgorithm = \"piso\"\nconvection = \"upwind\"\ndt = 0.01\nend_time = 0.01\n";

fn written(name: &str, more: &str) -> PathBuf {
    let dir = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("more_may_follow_f1832");
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join(name);
    std::fs::write(&file, format!("{CASE}{more}")).unwrap();
    file
}

fn rcfd(words: &[&str], file: &PathBuf) -> Output {
    let (first, rest) = words.split_first().unwrap();
    let mut c = Command::new(env!("CARGO_BIN_EXE_rcfd"));
    c.arg(first).arg(file).args(rest).output().unwrap()
}

#[test]
fn q8_the_program_says_that_more_may_follow() {
    let good = written("good.toml", "");
    let bad = written(
        "bad.toml",
        "velocity_correction = \"face_flux\"\nresidual_norm = \"speed\"\n",
    );
    let typing = written("typing.toml", "velocity_corection = \"face_flux\"\n");
    let said = |o: &Output| String::from_utf8_lossy(&o.stderr).into_owned();
    let out = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("more_may_follow_f1832/out");
    let out = out.to_str().unwrap();
    for words in [
        vec!["check"],
        vec!["validate"],
        vec!["run", "--check-only"],
        vec!["run", "--quiet", "--out", out],
    ] {
        for file in [&bad, &typing] {
            let o = rcfd(&words, file);
            let text = said(&o);
            assert_eq!(o.status.code(), Some(3), "{words:?}: {text}");
            let last = text.lines().last().unwrap_or_default();
            let note = text.matches(rcfd_api::setup_refusals::MORE).count();
            assert_eq!(note, 1, "{words:?}: {text}");
            if words[0] != "run" {
                assert!(last.ends_with(rcfd_api::setup_refusals::MORE), "{words:?}: {text}");
            }
        }
        let text = said(&rcfd(&words, &bad));
        assert!(text.contains("solver.velocity_correction") && text.contains("solver.residual_norm"));
        let o = rcfd(&words, &good);
        assert_eq!(o.status.code(), Some(0), "{words:?}: {}", said(&o));
        assert!(!said(&o).contains(rcfd_api::setup_refusals::MORE), "{words:?}");
    }
    let field = |file: &PathBuf| {
        let o = rcfd(&["check", "--json"], file);
        serde_json::from_slice::<Value>(&o.stdout).unwrap()["more_may_follow"].clone()
    };
    assert_eq!(
        [field(&good), field(&bad), field(&typing)],
        [Value::Null, true.into(), true.into()]
    );
}
