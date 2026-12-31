//! ADR 1773 D2 and D8 (F-1689): what a tool hears of a Studio whose engine is still reading the project (R4) or ended
//! while it read it (R5), and that the first reading of the feed loses no change (R3).

mod common;

use common::{ok, Mcp};
use rcfd_mesh::gen::{box_mesh, Grading};
use rcfd_tsstore::{Location, Precision, WriteOptions, Writer};
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};

const CANVAS: [&str; 5] = ["--client", "studio", "--read-only", "--canvas", "--screens"];

/// A project with one stored run of a box.
fn proj(tag: &str) -> (PathBuf, String) {
    let dir = common::project(&format!("f1689-{tag}"));
    let p = rcfd_project::Project::open(&dir).unwrap();
    let id = p.create_run("cases/cavity.toml", None, "test", json!({})).unwrap().id;
    let mesh = box_mesh([4, 2, 2], [2.0, 1.0, 1.0], [Grading::Uniform; 3]).unwrap();
    let mut w = Writer::create(
        &dir.join("runs").join(&id).join("fields"),
        &mesh,
        WriteOptions::default(),
    )
    .unwrap();
    let mut s = w.snapshot(1, 0.0).unwrap();
    let v: Vec<f64> = mesh.cell_centres().iter().map(|c| c[0]).collect();
    s.field("p", "Pa", Location::Cell, &v, Precision::F64).unwrap();
    s.commit().unwrap();
    w.finish().unwrap();
    (dir, id)
}

fn open(window: &str, run: &str) -> Value {
    json!({"window": window, "scene": {"version": 1, "run": run, "objects": {"box": {"show": "surface", "field": "p"}}}})
}

fn canvas(dir: &str) -> Mcp {
    let args: Vec<&str> = ["--project", dir].into_iter().chain(CANVAS).collect();
    Mcp::start(&args)
}

/// A canvas that has asked `read_feed` once and is then killed.
fn killed_while_it_reads(dir: &Path) {
    let mut child: Child = Command::new(common::binaries())
        .arg("--project")
        .arg(dir)
        .args(CANVAS)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let call =
        json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": "read_feed", "arguments": {}}});
    writeln!(child.stdin.as_mut().unwrap(), "{call}").unwrap();
    let mut line = String::new();
    BufReader::new(child.stdout.take().unwrap())
        .read_line(&mut line)
        .unwrap();
    assert!(line.contains("cursor"), "{line}");
    child.kill().unwrap();
    child.wait().unwrap();
}

#[test]
fn r3_a_change_after_the_first_reading_is_told_once() {
    let (dir, _) = proj("r3");
    let mut c = Mcp::start(&["--project", &dir.display().to_string()]);
    let cursor = ok(&c.call("read_feed", json!({})))["cursor"].clone();
    ok(&c.call("write_note", json!({"path": "notes/a.md", "text": "one"})));
    let told = |c: &mut Mcp, since: &Value| ok(&c.call("read_feed", json!({"since": since})));
    let first = told(&mut c, &cursor);
    assert_eq!(first["entries"].as_array().unwrap().len(), 1, "{first}");
    let second = told(&mut c, &first["cursor"]);
    assert_eq!(second["entries"], json!([]), "{second}");
}

#[test]
fn r4_a_studio_that_is_still_reading_is_said() {
    let (dir, run) = proj("r4");
    let root = dir.display().to_string();
    let mut studio = canvas(&root);
    let cursor = ok(&studio.call("read_feed", json!({})))["cursor"].clone();
    let mut c = Mcp::start(&["--project", &root]);
    let a = ok(&c.call("open_window", open("w", &run)));
    assert_eq!((&a["did"], &a["studios"]), (&json!("opened"), &json!(1)), "{a}");
    let note = a["studio_note"].as_str().unwrap_or_default();
    assert!(note.contains("up but still reading the project"), "{a}");
    assert!(dir.join(".rcfd/windows/w.json").exists());
    assert_eq!(ok(&c.call("list_windows", json!({})))["studio_note"], note);
    // the Studio asks with a number once the project is open
    ok(&studio.call("read_feed", json!({"since": cursor})));
    let a = ok(&c.call("open_window", open("v", &run)));
    assert!(a.get("studio_note").is_none(), "{a}");
}

#[test]
fn r5_a_studio_that_could_not_read_the_project_is_said() {
    let (dir, run) = proj("r5");
    let root = dir.display().to_string();
    let mut c = Mcp::start(&["--project", &root]);
    let refused = |c: &mut Mcp| {
        let r = c.call("open_window", open("w", &run));
        assert_eq!(common::err_code(&r), 1002, "{r}");
        let m = r["structuredContent"]["error"]["message"].as_str().unwrap().to_string();
        assert!(m.contains("no Studio has this project open"), "{m}");
        m
    };
    assert!(!refused(&mut c).contains("could not read"));
    killed_while_it_reads(&dir);
    for _ in 0..2 {
        let m = refused(&mut c);
        assert!(
            m.contains("could not read the project: its engine ended while it was still reading"),
            "{m}"
        );
    }
    // the next Studio begins anew
    let mut studio = canvas(&root);
    studio.request("tools/list", json!({}));
    drop(studio);
    assert!(!refused(&mut c).contains("could not read"));
}

/// Four that look without a pause while a Studio registers, 40 times: each of them counts (ADR 1773, addendum 1).
#[test]
fn r12_a_studio_that_registers_while_others_look_counts() {
    use std::sync::atomic::{AtomicBool, Ordering};
    let (dir, _) = proj("r12");
    let root = rcfd_project::Project::open(&dir).unwrap().root().to_path_buf();
    let over = AtomicBool::new(false);
    let lost = std::thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(|| {
                while !over.load(Ordering::Relaxed) {
                    rcfd_workspace::view::live_canvases(&root);
                }
            });
        }
        let lost = (0..40).filter(|_| {
            let mut studio = canvas(&root.display().to_string());
            studio.request("tools/list", json!({}));
            rcfd_workspace::view::live_canvases(&root) != 1
        });
        let lost = lost.count();
        over.store(true, Ordering::Relaxed);
        lost
    });
    assert_eq!(lost, 0, "of 40 Studios");
}

/// An error that the engine answers is given as the reason. Rights that forbid the listing of a folder: Unix only.
#[cfg(unix)]
#[test]
fn r5_the_engines_error_is_the_reason() {
    use std::os::unix::fs::PermissionsExt;
    let (dir, run) = proj("r5e");
    let root = dir.display().to_string();
    let notes = dir.join("notes");
    let rights = |mode| std::fs::set_permissions(&notes, std::fs::Permissions::from_mode(mode)).unwrap();
    rights(0o000);
    let blind = std::fs::read_dir(&notes).is_err();
    let mut studio = canvas(&root);
    let r = studio.call("read_feed", json!({}));
    rights(0o755);
    if !blind {
        eprintln!("skipped: this user may list every folder");
        return;
    }
    assert_eq!(r["isError"], true, "{r}");
    drop(studio);
    let mut c = Mcp::start(&["--project", &root]);
    let r = c.call("open_window", open("w", &run));
    let m = r["structuredContent"]["error"]["message"].as_str().unwrap().to_string();
    assert!(m.contains("could not read the project: ") && m.contains("notes"), "{m}");
}
