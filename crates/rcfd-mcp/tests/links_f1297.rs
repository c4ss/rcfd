//! ADR 1374 (F-1297): `rcfd-mcp` judges a `..` after a link as the system takes it. S1 to S3 the solid tools under `--root`, P1 the
//! project tools, H1 the edit hook, N1 without a root. The oracle is the system (`links_f1297/mod.rs`).

mod common;
#[path = "../../rcfd-api/tests/links_f1297/mod.rs"]
mod links;

use common::Mcp;
use links::base::{flow, folder_link, report, solid};
use links::Links;
use serde_json::{json, Value};
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

const LIMIT: i64 = 1004;

fn new(tag: &str) -> Links {
    Links::new(Path::new(env!("CARGO_TARGET_TMPDIR")), tag)
}

fn ask(m: &mut Mcp, tool: &str, args: &Value) -> Value {
    let r = m.request("tools/call", json!({"name": tool, "arguments": args}));
    r.get("result").or_else(|| r.get("error")).cloned().unwrap()
}

fn code(r: &Value) -> i64 {
    r["structuredContent"]["error"]["code"].as_i64().unwrap_or(0)
}

/// `text` as `cases/k.toml`, through the tool.
fn case(l: &Links, m: &mut Mcp, tool: &str, text: &str) -> Value {
    l.f.put("a/b/proj/cases/k.toml", text);
    ask(m, tool, &json!({"path": "cases/k.toml"}))
}

fn rooted(l: &Links) -> Mcp {
    Mcp::start_in(&["--root", &l.f.root().to_string_lossy()], &l.f.root())
}

#[test]
fn s1_s3_the_mesh_file_is_judged_where_the_system_opens_it() {
    let (l, plain) = (new("s1"), new("s3"));
    let mut rows = Vec::new();
    let before = l.f.outside();
    let (mut m, mut free) = (rooted(&l), Mcp::start_in(&[], &plain.f.root()));
    for ((id, p), (_, q)) in l.seeds().into_iter().zip(plain.seeds()) {
        let inside = l.inside(&p);
        let head = format!("{id}, the system opens {}", l.says(&p));
        let out = "[output]\nvtu = \"w.vtu\"\nreport = \"\"\n";
        let text = solid(&format!("{p}m.msh"), out);
        for tool in ["solid_check", "solid_run"] {
            let r = case(&l, &mut m, tool, &text);
            let ok = if inside {
                r["isError"] == false
            } else {
                code(&r) == LIMIT
            };
            let no_name = !r.to_string().contains("leaked");
            rows.push((format!("{head}, {tool}: {}", l.f.plain(&r)), ok && no_name));
        }
        if inside {
            let vtu = |l: &Links| std::fs::read(l.cases().join("w.vtu")).unwrap();
            let a = vtu(&l);
            let r = case(&plain, &mut free, "solid_run", &solid(&format!("{q}m.msh"), out));
            let same = r["isError"] == false && a == vtu(&plain);
            rows.push((
                format!("{head}, {} bytes as without a root", a.len()),
                same && !a.is_empty(),
            ));
        }
    }
    rows.push(("nothing outside changed".into(), l.f.outside() == before));
    report("S1 S3", &rows);
}

#[test]
fn s2_the_names_a_solid_case_writes_and_its_parts() {
    let l = new("s2");
    let mut rows = Vec::new();
    let mut m = rooted(&l);
    let before = l.f.outside();
    for (id, p) in l.seeds() {
        let inside = l.inside(&p);
        let head = format!("{id}, the system opens {}", l.says(&p));
        let reduction = format!(
            "[reduction]\ninterface = \"high\"\nmodes = 2\nfile = {}\n",
            json!(format!("{p}w.cms"))
        );
        let part = format!(
            "[superelements.half]\nfile = {}\nset = \"high\"\n",
            json!(format!("{p}w.cms"))
        );
        let bare = solid("m.msh", "");
        let bare = bare.split("[loads.p]").next().unwrap();
        for (key, leaf, tool, text) in [
            (
                "output.vtu",
                "w.vtu",
                "solid_run",
                solid("m.msh", &format!("[output]\nvtu = {}\n", json!(format!("{p}w.vtu")))),
            ),
            (
                "output.report",
                "w.json",
                "solid_run",
                solid(
                    "m.msh",
                    &format!("[output]\nreport = {}\n", json!(format!("{p}w.json"))),
                ),
            ),
            ("reduction.file", "w.cms", "solid_run", format!("{bare}{reduction}")),
            // the part written just before, where there is one
            ("superelements.half.file", "", "solid_check", solid("m.msh", &part)),
        ] {
            let r = case(&l, &mut m, tool, &text);
            let there = leaf.is_empty() || l.cases().join(format!("{p}{leaf}")).is_file();
            let ok = if inside {
                code(&r) != LIMIT && r["isError"] == false && there
            } else {
                code(&r) == LIMIT
            };
            rows.push((format!("{head}, {key}: {}", l.f.plain(&r)), ok));
        }
    }
    rows.push(("nothing outside changed".into(), l.f.outside() == before));
    report("S2", &rows);
}

#[test]
fn p1_the_project_tools_name_the_file_the_system_opens() {
    let l = new("p1");
    rcfd_project::Project::create(&l.f.root(), "p", "test").unwrap();
    let mut rows = Vec::new();
    let mut m = Mcp::start_in(&["--project", &l.f.root().to_string_lossy()], &l.f.root());
    for (id, p) in l.seeds() {
        let mesh = format!("{p}m.msh");
        // a link that is left in the path is refused in a project, wherever it leads
        let inside = l.inside(&p) && !(cfg!(windows) && id == "far behind near");
        let head = format!("{id}, the system opens {}", l.says(&p));
        for (kind, text, tools) in [
            (
                "flow",
                flow(&mesh, ""),
                &["validate_case", "inspect_mesh", "check_case_mesh"][..],
            ),
            ("solid", solid(&mesh, ""), &["validate_case", "inspect_mesh"]),
        ] {
            l.f.put("a/b/proj/cases/k.toml", &text);
            for tool in tools {
                let r = ask(&mut m, tool, &json!({"case": "cases/k.toml"}));
                let v = &r["structuredContent"];
                let accepted = r["isError"] == false && v["ok"] != false;
                let mut ok = accepted == inside && !r.to_string().contains("leaked");
                // the file the reply names, from the project folder
                let named = [&v["mesh"]["file"], &v["source"]["file"], &v["file"]]
                    .into_iter()
                    .find_map(Value::as_str);
                if let (true, Some(n)) = (accepted, named) {
                    ok &= l.f.root().join(n).canonicalize().ok() == l.cases().join(&mesh).canonicalize().ok();
                }
                rows.push((
                    format!("{head}, {tool} of a {kind} case, names {named:?}: {}", l.f.plain(&r)),
                    ok,
                ));
            }
        }
    }
    report("P1", &rows);
}

/// The hook's exit code for a `Write` of `file` in the project folder.
fn hook(l: &Links, file: &str) -> i32 {
    let mut child = Command::new(env!("CARGO_BIN_EXE_rcfd-mcp"))
        .arg("--edit-hook")
        .env_remove("CLAUDE_PROJECT_DIR")
        // not the project: a path is read from the input's folder
        .current_dir(&l.f.top)
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let input = json!({"cwd": l.f.root().to_string_lossy(), "hook_event_name": "PreToolUse", "tool_name": "Write",
        "tool_input": {"file_path": file, "content": "x"}});
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.to_string().as_bytes())
        .unwrap();
    child.wait().unwrap().code().unwrap()
}

#[test]
fn h1_the_edit_hook_takes_both_readings() {
    let l = new("h1");
    let root = l.f.root();
    rcfd_project::Project::create(&root, "p", "test").unwrap();
    l.f.put("a/b/proj/cases/sub/keep.txt", "x");
    l.f.put("a/b/proj/notes/sub/keep.txt", "x");
    let link = |at: &str, to: &str| {
        let full = |s: &str| s.split('/').fold(root.clone(), |p, x| p.join(x));
        folder_link(&full(to), &full(at));
        full(at)
    };
    let made = [
        link("notes/lc", "cases/sub"),
        link("notes/ln", "notes/sub"),
        link("cases/ln", "notes/sub"),
    ];
    let mut rows = Vec::new();
    let full = root.to_string_lossy().replace('\\', "/");
    let mut texts: Vec<String> = [
        "cases/x.toml",
        "notes/x.toml",
        "notes/../cases/x.toml",
        "notes/lc/../x.toml",
        "notes/lc/x.toml",
        "notes/ln/../x.toml",
        "cases/ln/../x.toml",
        "notes/ln/../../cases/x.toml",
    ]
    .iter()
    .flat_map(|t| [t.to_string(), format!("{full}/{t}")])
    .collect();
    if cfg!(windows) {
        for t in [
            "cases/x.toml",
            "notes/x.toml",
            "../proj/cases/x.toml",
            "notes/../cases/x.toml",
            "../proj/notes/x.toml",
        ] {
            texts.push(format!("{}{t}", &full[..2]));
        }
    }
    for t in texts {
        // from the project folder, with a drive or without
        let rel = t.strip_prefix(&full).map(|r| r.trim_start_matches('/')).unwrap_or(&t);
        let rel = if cfg!(windows) {
            rel.strip_prefix(&full[..2]).unwrap_or(rel)
        } else {
            rel
        };
        let folder = Path::new(rel).parent().unwrap();
        let cases = root.join("cases").canonicalize().unwrap();
        let system = root.join(folder).canonicalize().unwrap().starts_with(&cases);
        let mut by_name: Vec<&str> = Vec::new();
        for s in rel.split('/') {
            match s {
                // `../proj` is the project folder itself
                ".." if by_name.is_empty() => {}
                ".." => drop(by_name.pop()),
                "proj" => {}
                s => by_name.push(s),
            }
        }
        let guarded = system || by_name[0] == "cases";
        let exit = hook(&l, &t);
        let t = t.replace(&full, "ROOT");
        rows.push((
            format!("{t}: in cases by the system {system}, exit {exit}"),
            exit == if guarded { 2 } else { 0 },
        ));
    }
    for p in made {
        #[cfg(unix)]
        std::fs::remove_file(p).unwrap();
        #[cfg(windows)]
        std::fs::remove_dir(p).unwrap();
    }
    report("H1", &rows);
}

#[test]
fn n1_without_a_root_the_solid_tools_open_what_the_system_opens() {
    let l = new("n1");
    let mut rows = Vec::new();
    let mut m = Mcp::start_in(&[], &l.f.root());
    let mut outside = 0;
    for (id, p) in l.seeds() {
        let r = case(&l, &mut m, "solid_check", &solid(&format!("{p}m.msh"), ""));
        let opened = r["isError"] == false && r["structuredContent"]["ok"] == true;
        let there = l.cases().join(format!("{p}m.msh")).is_file();
        outside += usize::from(there && !l.inside(&p));
        rows.push((
            format!("{id}, the system opens {}: {opened}", l.says(&p)),
            opened == there,
        ));
    }
    // on Unix the five far seeds lead outside; on Windows, by name, none does
    rows.push((
        format!("{outside} seeds lead outside"),
        outside == if cfg!(unix) { 5 } else { 0 },
    ));
    report("N1", &rows);
}
