//! F-1458 (ADR 1596), part 1, the person's commands: C1 `rcfd project release`, `refuse` and a new budget refuse without a
//! terminal and write nothing; C2 the words of `requests` and of the help; the budget shown; an estimate as JSON.

use rcfd_project::Project;
use rcfd_workspace::journal::{Actor, Origin};
use rcfd_workspace::person::{self, Budget};
use rcfd_workspace::Workspace;
use serde_json::{json, Value};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

const CASE: &str = r#"[mesh]
generator = "cavity_2d"
nx = 12
ny = 12
[physics]
nu = 0.01
[boundaries.lid]
velocity = "fixed"
velocity_value = [1.0, 0.0, 0.0]
[boundaries.walls]
velocity = "fixed"
[solver]
algorithm = "simplec"
max_iterations = 30
tolerance_u = 1e-14
tolerance_p = 1e-14
"#;

/// Exit code, stdout and stderr of `rcfd <args>` with `input` from a pipe.
fn rcfd(args: &[&str], input: &str) -> (i32, String, String) {
    let mut c = Command::new(env!("CARGO_BIN_EXE_rcfd"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // a command that ends without reading closes the pipe
    let _ = c.stdin.take().unwrap().write_all(input.as_bytes());
    let o = c.wait_with_output().unwrap();
    let text = |b: &[u8]| String::from_utf8_lossy(b).into_owned();
    (o.status.code().unwrap(), text(&o.stdout), text(&o.stderr))
}

fn project(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("rcfd-cli-f1458-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    Project::create(&dir, name, "test").unwrap();
    std::fs::write(dir.join("cases/a.toml"), CASE).unwrap();
    dir
}

fn state(dir: &Path) -> Vec<String> {
    let read = |f: &str| std::fs::read_to_string(dir.join(f)).unwrap_or_default();
    let mut v = vec![read(person::BUDGET), read(".rcfd/edits.jsonl")];
    v.extend(person::requests(dir).iter().map(|r| r.to_json().to_string()));
    v
}

#[test]
fn c1_the_answers_need_a_terminal() {
    let dir = project("c1");
    let d = dir.display().to_string();
    let me = Origin::new("budget", Some(Actor::this_process("cli")), None);
    let b = Budget {
        run_s: Some(1e-6),
        day_s: None,
    };
    person::set_budget(&dir, Some(b), &me).unwrap();
    // a client's question that needs no engine beside this test: a tool that computes in the server
    let ws = Workspace::open(&dir).unwrap().with_actor(Actor::this_process("mcp"));
    let e = ws
        .admit_tool("solid_run", &json!({"path": "cases/a.toml"}))
        .unwrap_err();
    assert_eq!(e.code, person::ASK_PERSON, "{}", e.message);
    let before = state(&dir);
    for (args, input) in [
        (vec!["project", "release", &d, "1"], "1\n"),
        (vec!["project", "refuse", &d, "1"], "1\n"),
        (vec!["project", "budget", &d, "--run", "10h"], "yes\n"),
        (vec!["project", "budget", &d, "--off"], "yes\n"),
    ] {
        let (code, _, err) = rcfd(&args, input);
        assert_eq!(code, 1, "{args:?}: {err}");
        assert!(err.contains("only in a terminal"), "{args:?}: {err}");
        assert_eq!(state(&dir), before, "{args:?}");
    }
    let (code, out, _) = rcfd(&["project", "requests", &d], "");
    assert!(
        code == 0 && out.starts_with("1  ") && out.contains("mcp: solid_run with"),
        "{out}"
    );
    for bad in [
        vec!["project", "release", &d],
        vec!["project", "release", &d, "1", "--yes"],
        vec!["project", "release", &d, "one"],
        vec!["project", "budget", &d, "--run", "soon"],
        vec!["project", "budget", &d, "--off", "--run", "1h"],
    ] {
        assert_eq!(rcfd(&bad, "").0, 2, "{bad:?}");
    }
    assert_eq!(rcfd(&["project", "release", &d, "7"], "7\n").0, 1);
    assert_eq!(state(&dir), before);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn c2_the_words() {
    let dir = project("c2");
    let d = dir.display().to_string();
    let (code, out, _) = rcfd(&["project", "requests", &d], "");
    assert_eq!((code, out.lines().count()), (0, 1), "{out}");
    assert!(
        out.contains("nothing is open") && out.contains("rcfd project budget"),
        "{out}"
    );
    let (code, out, _) = rcfd(&["project", "budget", &d], "");
    assert!(code == 0 && out.contains("no budget"), "{out}");
    let (code, out, _) = rcfd(&["project", "release", "--help"], "");
    let flat = out.split_whitespace().collect::<Vec<_>>().join(" ");
    assert_eq!(code, 0);
    for s in [
        "It holds for the tools of the project, not for a shell.",
        "A client with a shell or file tools can edit .rcfd or imitate a terminal.",
    ] {
        assert!(flat.contains(s), "{s}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn an_estimate_from_a_trial_as_json() {
    let dir = project("estimate");
    let d = dir.display().to_string();
    let (code, out, err) = rcfd(&["project", "estimate", &d, "cases/a.toml"], "");
    assert_eq!(code, 0, "{err}");
    let v: Value = serde_json::from_str(&out).unwrap();
    assert_eq!((&v["cells"], &v["steps_at_most"]), (&json!(144), &json!(30)), "{v}");
    assert_eq!(v["from"]["kind"], "trial", "{v}");
    let (s, r) = (v["seconds"].as_f64().unwrap(), &v["seconds_range"]);
    assert_eq!((r[0].as_f64(), r[1].as_f64()), (Some(s / 2.0), Some(s * 2.0)));
    assert!(!dir.join(".rcfd/trial").exists());
    let _ = std::fs::remove_dir_all(&dir);
}
