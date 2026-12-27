//! ADR 1625 (F-1521): a window tool starts the Studio when none has the project open. The Studio is a stand-in, built here
//! from [`STAND_IN`]: it notes each start and, as the Studio in screens mode does, runs the project server that registers
//! as a canvas. K7: one start, with its arguments. K8: four callers at once, one start. K9: which program is never
//! started. K10: the one around the engine. K11: one that never registers and one that ends at once. K12: what starts none.

mod common;

use common::Mcp;
use rcfd_mesh::gen::{box_mesh, Grading};
use rcfd_tsstore::{Location, Precision, WriteOptions, Writer};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// Beside itself it reads `mode` (`shows`, `ends` or `never`) and `mcp` (the engine's path), and writes `starts`, a line
/// for each start with its arguments and whether it was given a variable of Electron. It ends when `stop` is there, at
/// the latest after 90 s.
const STAND_IN: &str = r#"
use std::io::Write;
use std::process::{Command, Stdio};
fn main() {
    let at = std::env::current_exe().unwrap().parent().unwrap().to_path_buf();
    let args: Vec<String> = std::env::args().skip(1).collect();
    let told = std::env::var_os("ELECTRON_RUN_AS_NODE").is_some();
    let line = format!("{}|{told}\n", args.join("|"));
    let mut f = std::fs::OpenOptions::new().create(true).append(true).open(at.join("starts")).unwrap();
    f.write_all(line.as_bytes()).unwrap();
    let read = |n: &str| std::fs::read_to_string(at.join(n)).unwrap().trim().to_string();
    let mode = read("mode");
    if mode == "ends" {
        std::process::exit(3);
    }
    // the time a Studio takes until it has the project open
    std::thread::sleep(std::time::Duration::from_millis(700));
    let mut server = (mode == "shows").then(|| {
        Command::new(read("mcp"))
            .args(["--project", &args[1], "--client", "studio", "--read-only", "--canvas", "--screens"])
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .spawn()
            .unwrap()
    });
    for _ in 0..900 {
        if at.join("stop").exists() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    if let Some(s) = &mut server {
        drop(s.stdin.take());
        let _ = s.wait();
    }
}
"#;

struct Studio {
    exe: PathBuf,
}

impl Studio {
    /// The stand-in as `<dir>/rcfd-studio`.
    fn build(dir: &Path, mode: &str) -> Studio {
        std::fs::create_dir_all(dir).unwrap();
        let exe = dir.join(format!("rcfd-studio{}", std::env::consts::EXE_SUFFIX));
        let source = dir.join("stand_in.rs");
        std::fs::write(&source, STAND_IN).unwrap();
        let rustc = std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into());
        let o = Command::new(rustc)
            .args(["--edition", "2021", "-o"])
            .args([&exe, &source])
            .output()
            .expect("rustc starts");
        assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
        std::fs::write(dir.join("mode"), mode).unwrap();
        std::fs::write(dir.join("mcp"), d(&common::binaries())).unwrap();
        Studio { exe }
    }

    fn starts(&self) -> Vec<String> {
        let text = std::fs::read_to_string(self.exe.with_file_name("starts")).unwrap_or_default();
        text.lines().map(str::to_string).collect()
    }
}

impl Drop for Studio {
    fn drop(&mut self) {
        let _ = std::fs::write(self.exe.with_file_name("stop"), "");
    }
}

/// A project with one stored run of a box.
fn proj(tag: &str) -> (PathBuf, String) {
    let dir = common::project(&format!("f1521-{tag}"));
    let p = rcfd_project::Project::open(&dir).unwrap();
    let id = p.create_run("cases/cavity.toml", None, "test", json!({})).unwrap().id;
    let mesh = box_mesh([4, 2, 2], [2.0, 1.0, 1.0], [Grading::Uniform; 3]).unwrap();
    let store = dir.join("runs").join(&id).join("fields");
    let mut w = Writer::create(&store, &mesh, WriteOptions::default()).unwrap();
    let mut s = w.snapshot(1, 0.0).unwrap();
    let v: Vec<f64> = mesh.cell_centres().iter().map(|c| c[0]).collect();
    s.field("p", "Pa", Location::Cell, &v, Precision::F64).unwrap();
    s.commit().unwrap();
    w.finish().unwrap();
    (dir, id)
}

/// A folder beside the project's.
fn next_to(dir: &Path, name: &str) -> PathBuf {
    dir.parent().unwrap().join(name)
}

fn d(p: &Path) -> String {
    p.display().to_string()
}

fn error(r: &Value) -> Value {
    assert_eq!(r["isError"], true, "{r}");
    r["structuredContent"]["error"].clone()
}

fn open(window: &str, run: &str) -> Value {
    json!({"window": window, "scene": {"version": 1, "run": run, "objects": {"box": {"show": "surface", "field": "p"}}}})
}

fn windows(dir: &Path) -> usize {
    std::fs::read_dir(dir.join(".rcfd/windows")).map_or(0, |l| l.flatten().count())
}

fn note(dir: &Path) -> bool {
    dir.join(".rcfd/studio-start.json").exists()
}

fn with_studio(dir: &Path, exe: &Path) -> Mcp {
    Mcp::start(&["--project", &d(dir), "--studio", &d(exe)])
}

#[test]
fn k7_open_window_starts_the_studio_it_was_given() {
    let (dir, run) = proj("k7");
    let studio = Studio::build(&next_to(&dir, "studio"), "shows");
    let mut c = with_studio(&dir, &studio.exe);
    let a = common::ok(&c.call("open_window", open("w", &run)));
    assert_eq!((&a["studios"], &a["did"]), (&json!(1), &json!("opened")), "{a}");
    assert_eq!((windows(&dir), note(&dir)), (1, false));
    // the project's folder as the engine has it
    let root = rcfd_project::Project::open(&dir).unwrap().root().display().to_string();
    assert_eq!(studio.starts(), [format!("--screens|{root}|false")]);
    common::ok(&c.call("open_window", open("v", &run)));
    assert_eq!(studio.starts().len(), 1, "an open Studio is not started again");
}

#[test]
fn k8_four_callers_at_once_start_one_studio() {
    let (dir, run) = proj("k8");
    let studio = Studio::build(&next_to(&dir, "studio"), "shows");
    let mut callers: Vec<Mcp> = (0..4).map(|_| with_studio(&dir, &studio.exe)).collect();
    for c in &mut callers {
        c.request("tools/list", json!({}));
    }
    std::thread::scope(|s| {
        for (i, c) in callers.iter_mut().enumerate() {
            let args = open(&format!("w{i}"), &run);
            s.spawn(move || common::ok(&c.call("open_window", args)));
        }
    });
    assert_eq!(studio.starts().len(), 1, "{:?}", studio.starts());
    assert_eq!((windows(&dir), note(&dir)), (4, false));
}

#[test]
fn k9_only_the_program_of_the_known_place_is_started() {
    let (dir, run) = proj("k9");
    let inside = Studio::build(&dir, "shows");
    let on_path = Studio::build(&next_to(&dir, "on-path"), "shows");
    // no program is known: one in the project, which is the working folder too, and one first on PATH are not looked at
    let mut paths = vec![next_to(&dir, "on-path")];
    paths.extend(std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default()));
    let mut child = Command::new(common::binaries())
        .args(["--project", &d(&dir)])
        .current_dir(&dir)
        .env("PATH", std::env::join_paths(paths).unwrap())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let call = json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call",
        "params": {"name": "open_window", "arguments": open("w", &run)}});
    {
        use std::io::Write;
        writeln!(child.stdin.take().unwrap(), "{call}").unwrap();
    }
    let out = child.wait_with_output().unwrap();
    let r: Value = serde_json::from_slice(&out.stdout).unwrap();
    let e = error(&r["result"]);
    assert_eq!(e["code"], 1002, "{e}");
    let m = e["message"].as_str().unwrap();
    assert!(
        m.contains("no Studio has this project open") && m.contains("--studio"),
        "{m}"
    );
    // named by the option: in the project, relative, not there, none
    let absent = next_to(&dir, "absent").join("rcfd-studio.exe");
    for (given, says) in [
        (d(&inside.exe), "lies in the project folder"),
        ("rcfd-studio".to_string(), "is not an absolute path"),
        (d(&absent), "there is no program"),
        (String::new(), "is not an absolute path"),
    ] {
        let o = Command::new(common::binaries())
            .args(["--project", &d(&dir), "--studio", &given])
            .stdin(Stdio::null())
            .output()
            .unwrap();
        let text = String::from_utf8_lossy(&o.stderr).into_owned();
        assert_eq!(o.status.code(), Some(2), "{given}: {text}");
        assert!(text.contains(says), "{given}: {text}");
    }
    assert!(inside.starts().is_empty() && on_path.starts().is_empty());
    assert_eq!((windows(&dir), note(&dir)), (0, false));
}

/// The engine as it is installed: `<studio>/resources/bin/rcfd-mcp`, in a macOS bundle `Contents/Resources/bin/rcfd-mcp`.
#[test]
fn k10_the_studio_around_the_engine_is_started() {
    let (dir, run) = proj("k10");
    let app = next_to(&dir, "Contents");
    let studio = Studio::build(
        &if cfg!(target_os = "macos") {
            app.join("MacOS")
        } else {
            app.clone()
        },
        "shows",
    );
    let bin = app.join("resources").join("bin");
    std::fs::create_dir_all(&bin).unwrap();
    let mcp = bin.join(common::binaries().file_name().unwrap());
    std::fs::copy(common::binaries(), &mcp).unwrap();
    let mut child = Command::new(&mcp)
        .args(["--project", &d(&dir)])
        .env("ELECTRON_RUN_AS_NODE", "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let call = json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call",
        "params": {"name": "open_window", "arguments": open("w", &run)}});
    {
        use std::io::Write;
        writeln!(child.stdin.take().unwrap(), "{call}").unwrap();
    }
    let out = child.wait_with_output().unwrap();
    let r: Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(common::ok(&r["result"])["studios"], 1, "{r}");
    assert_eq!((studio.starts().len(), windows(&dir)), (1, 1));
    // a variable that makes an Electron program run other code is not passed on
    assert!(studio.starts()[0].ends_with("|false"), "{:?}", studio.starts());
}

#[test]
fn k11_a_studio_that_shows_nothing_is_said() {
    for (mode, says, least, most) in [("ends", "ended before", 0, 15), ("never", "within 30 s", 30, 45)] {
        let (dir, run) = proj(&format!("k11-{mode}"));
        let studio = Studio::build(&next_to(&dir, "studio"), mode);
        let mut c = with_studio(&dir, &studio.exe);
        let begun = Instant::now();
        let e = error(&c.call("open_window", open("w", &run)));
        let took = begun.elapsed();
        assert_eq!(e["code"], 1002, "{e}");
        assert!(e["message"].as_str().unwrap().contains(says), "{e}");
        assert!(
            (Duration::from_secs(least)..Duration::from_secs(most)).contains(&took),
            "{mode}: {took:?}"
        );
        assert_eq!((studio.starts().len(), windows(&dir), note(&dir)), (1, 0, false));
    }
}

#[test]
fn k12_what_starts_no_studio_and_what_does() {
    let (dir, run) = proj("k12");
    let studio = Studio::build(&next_to(&dir, "studio"), "shows");
    let mut c = with_studio(&dir, &studio.exe);
    // a wrong scene
    let mut wrong = open("w", &run);
    wrong["scene"]["objects"]["box"]["field"] = json!("nonsense");
    assert_eq!(error(&c.call("open_window", wrong))["code"], 1003);
    assert!(studio.starts().is_empty());

    // a window made while a Studio was open, which is gone now
    let mut other = Mcp::start(&["--project", &d(&dir), "--client", "studio", "--read-only", "--canvas"]);
    other.request("tools/list", json!({}));
    common::ok(&c.call("open_window", open("w", &run)));
    common::ok(&c.call("close_window", json!({"window": "w"})));
    drop(other);
    let probe = |n: &str| json!({"window": "w", "probe": n, "at": [0.5, 0.5, 0.5], "field": "p"});
    let a = common::ok(&c.call("place_probe", probe("a")));
    assert_eq!((&a["shown"], &a["studios"]), (&json!(false), &json!(0)), "{a}");
    assert!(
        studio.starts().is_empty(),
        "a probe in a closed window is not to be seen"
    );

    let mut other = Mcp::start(&["--project", &d(&dir), "--client", "studio", "--read-only", "--canvas"]);
    other.request("tools/list", json!({}));
    common::ok(&c.call("open_window", json!({"window": "w"})));
    drop(other);
    let a = common::ok(&c.call("place_probe", probe("b")));
    assert_eq!((&a["shown"], &a["studios"]), (&json!(true), &json!(1)), "{a}");
    assert_eq!(studio.starts().len(), 1);

    // D7: that Studio has windows only
    let view = json!({"view": {"version": 1, "panels": [{"kind": "case", "case": "cases/cavity.toml"}]}});
    let e = error(&c.call("show_view", view));
    assert_eq!(e["code"], 1002, "{e}");
    assert!(e["message"].as_str().unwrap().contains("open_window"), "{e}");
    assert!(!dir.join(".rcfd/views/current.json").exists());

    // D6: and there is no second one
    let o = Command::new(common::binaries())
        .args(["--project", &d(&dir), "--canvas", "--screens"])
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert_eq!(o.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&o.stderr).contains("shows the windows of this project already"));
}
