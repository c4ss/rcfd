//! ADR 1375 (F-1306), T3: `rcfd serve` under a relative `--root`, by `--stdio` and by TCP, answers as under the same folder given as an
//! absolute path: the methods with a path that `rcfd-mcp` has no tool for, and `session.create`.

#[path = "../../rcfd-api/tests/relative_root_f1306/mod.rs"]
mod fixture;

use fixture::{flow, report, roots, Folder};
use serde_json::{json, Value};
use std::io::{BufRead, BufReader, Write};
use std::net::TcpStream;
use std::path::Path;
use std::process::{Child, Command, Stdio};

const LIMIT: i64 = 1004;

struct Serve {
    child: Child,
    reader: Box<dyn BufRead>,
    writer: Box<dyn Write>,
}

impl Drop for Serve {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn command(root: &str, cwd: &Path, more: &[&str]) -> Command {
    let mut c = Command::new(env!("CARGO_BIN_EXE_rcfd"));
    c.args(["serve", "--root", root, "--ui"])
        .args(more)
        .current_dir(cwd)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    c
}

impl Serve {
    fn start(root: &str, cwd: &Path, tcp: bool) -> Serve {
        let way: &[&str] = if tcp { &["--addr", "127.0.0.1:0"] } else { &["--stdio"] };
        let mut child = command(root, cwd, &[way, &["--journal-dir", "journals"]].concat())
            .spawn()
            .unwrap();
        let mut out = BufReader::new(child.stdout.take().unwrap());
        if !tcp {
            let writer = Box::new(child.stdin.take().unwrap());
            return Serve {
                child,
                reader: Box::new(out),
                writer,
            };
        }
        let mut line = String::new();
        out.read_line(&mut line).unwrap();
        let s = TcpStream::connect(line.trim().rsplit(' ').next().unwrap()).unwrap();
        Serve {
            child,
            reader: Box::new(BufReader::new(s.try_clone().unwrap())),
            writer: Box::new(s),
        }
    }

    /// The result, or the error with its code.
    fn ask(&mut self, method: &str, params: &Value) -> (i64, Value) {
        let line = json!({"jsonrpc": "2.0", "id": 1, "method": method, "params": params}).to_string() + "\n";
        self.writer.write_all(line.as_bytes()).unwrap();
        self.writer.flush().unwrap();
        loop {
            let mut line = String::new();
            assert!(
                self.reader.read_line(&mut line).unwrap() > 0,
                "{method}: the service ended"
            );
            let v: Value = serde_json::from_str(&line).unwrap();
            if v["id"] == 1 {
                return (v["error"]["code"].as_i64().unwrap_or(0), v);
            }
        }
    }
}

/// The calls on the session `s`, each naming a file or folder below the prefix `p`.
fn calls(s: &str, p: &str) -> Vec<(&'static str, Value)> {
    let at = |leaf: &str| format!("{p}{leaf}");
    vec![
        ("session.create", json!({"path": at("o.toml")})),
        ("session.create", json!({"toml": flow(&at("m.msh"), "")})),
        ("run.check", json!({"path": at("o.toml")})),
        ("workflow.save", json!({"session": s, "path": at("w.json")})),
        ("workflow.load", json!({"session": s, "path": at("w.json")})),
        ("journal.save", json!({"session": s, "path": at("j.json")})),
        (
            "case.save",
            json!({"session": s, "path": at("saved.toml"), "base_hash": null}),
        ),
        ("mesh.preview", json!({"session": s, "dir": at("preview")})),
        (
            "report.export",
            json!({"session": s, "format": "csv", "path": at("r.csv")}),
        ),
        ("render.png", json!({"session": s, "field": "p", "path": at("p.png")})),
        ("render.glb", json!({"session": s, "path": at("p.glb")})),
        ("field.export_vtk", json!({"session": s, "dir": at("vtk")})),
    ]
}

#[test]
fn t3_serve_under_a_relative_root_answers_as_under_an_absolute_one() {
    let mut rows = Vec::new();
    for (k, tcp) in (0..5).flat_map(|k| [(k, false), (k, true)]) {
        let way = if tcp { "tcp" } else { "stdio" };
        let mut got: Vec<Vec<(String, i64, Value)>> = Vec::new();
        let mut files: Vec<Vec<Option<Vec<u8>>>> = Vec::new();
        for form in ["r", "a"] {
            let f = Folder::new(Path::new(env!("CARGO_TARGET_TMPDIR")), &format!("t3{k}{way}{form}"));
            let Some((name, cwd, given)) = roots(&f).into_iter().nth(k) else {
                break;
            };
            let full = f.root().to_string_lossy().into_owned();
            let root = if form == "r" { given } else { full };
            let before = f.outside();
            let mut m = Serve::start(&root, &cwd, tcp);
            let mut one = Vec::new();
            let (_, v) = m.ask("service.info", &json!({}));
            one.push((
                format!("{name} {way}, service.info"),
                0,
                f.plain(&v["result"]["sandbox_root"]),
            ));
            let (_, v) = m.ask("session.create", &json!({"path": "cases/flow.toml"}));
            let s = v["result"]["session"]
                .as_str()
                .unwrap_or_else(|| panic!("{v}"))
                .to_string();
            for (method, args) in [
                ("run.initialize", json!({"session": s})),
                ("workflow.create", json!({"session": s})),
            ] {
                let (c, v) = m.ask(method, &args);
                assert_eq!(c, 0, "{method}: {v}");
            }
            for (id, p) in f.seeds(false) {
                for (method, args) in calls(&s, &p) {
                    let (c, v) = m.ask(method, &args);
                    // the limits of size share the number
                    let folder = v["error"]["message"].as_str().is_some_and(|m| m.contains("sandbox"));
                    let c = if folder { c - LIMIT } else { -1 };
                    one.push((format!("{name} {way}, {id}, {method}"), c, f.plain(&v)));
                }
            }
            for (method, args) in calls(&s, "in/") {
                let (c, v) = m.ask(method, &args);
                one.push((format!("{name} {way}, inside, {method}"), c, f.plain(&v)));
            }
            drop(m);
            one.push((
                format!("{name} {way}, nothing outside changed"),
                i64::from(f.outside() != before),
                json!(null),
            ));
            // the start itself: a journal folder outside the root
            for (id, p) in f.seeds(false) {
                let o = command(&root, &cwd, &["--stdio", "--journal-dir", &format!("{p}journals")])
                    .stdin(Stdio::null())
                    .status()
                    .unwrap();
                one.push((
                    format!("{name} {way}, {id}, --journal-dir: {:?}", o.code()),
                    i64::from(o.success()),
                    json!(null),
                ));
            }
            got.push(one);
            files.push(
                ["in/r.csv", "in/p.png", "in/p.glb", "in/vtk/solution.vtu"]
                    .iter()
                    .map(|n| std::fs::read(f.root().join(n)).ok())
                    .collect(),
            );
        }
        if got.len() < 2 {
            break;
        }
        rows.push((
            format!("{k} {way}: the files written inside are equal"),
            files[0] == files[1] && files[0].iter().all(Option::is_some),
        ));
        let b = got.pop().unwrap();
        let a = got.pop().unwrap();
        assert_eq!(a.len(), b.len());
        for ((what, ca, ra), (_, cb, rb)) in a.into_iter().zip(b) {
            let ok = ra == rb && ca == 0 && cb == 0;
            let t = if ok {
                String::new()
            } else {
                format!(": {ra} against {rb}")
            };
            rows.push((format!("{what}{t}"), ok));
        }
    }
    report("T3", &rows);
}
