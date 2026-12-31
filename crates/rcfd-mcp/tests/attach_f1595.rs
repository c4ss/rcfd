//! ADR 1680 (F-1595), checks P1 to P7: the server that waits for a project, started as the `.mcp.json` of case B starts it
//! (B1), and the edit hook for a project below the folder of the session. P2, P3 and P4 are the sandbox: what is open after
//! the person's yes is what `--project` on that folder opens, and nothing beside it.

mod common;

use common::{cavity, err_code, ok, project, scratch, Mcp};
use rcfd_project::Project;
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};

/// A word that stands only in files outside the project.
const MARK: &str = "MARK-F1595";

fn d(p: &Path) -> String {
    p.display().to_string()
}

fn command(args: &[&str], wait: Option<&str>) -> Command {
    let mut c = Command::new(env!("CARGO_BIN_EXE_rcfd-mcp"));
    c.args(args).env_remove("RCFD_MCP_WAIT");
    if let Some(v) = wait {
        c.env("RCFD_MCP_WAIT", v);
    }
    c
}

/// A server started with `RCFD_MCP_WAIT=1`, whose notifications are read too.
struct Waiting {
    child: Child,
    stdin: Option<ChildStdin>,
    stdout: BufReader<ChildStdout>,
    next: u64,
}

impl Waiting {
    fn start(args: &[&str]) -> Waiting {
        let mut child = command(args, Some("1"))
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .expect("rcfd-mcp starts");
        Waiting {
            stdin: child.stdin.take(),
            stdout: BufReader::new(child.stdout.take().unwrap()),
            child,
            next: 1,
        }
    }

    /// As the `.mcp.json` of case B: the folder is the project folder and the root.
    fn at(folder: &Path) -> Waiting {
        Waiting::start(&["--project", &d(folder), "--root", &d(folder)])
    }

    fn line(&mut self) -> Value {
        let mut line = String::new();
        self.stdout.read_line(&mut line).unwrap();
        serde_json::from_str(&line).unwrap_or_else(|e| panic!("{e}: {line:?}"))
    }

    fn request(&mut self, method: &str, params: Value) -> Value {
        let id = self.next;
        self.next += 1;
        let req = json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params});
        writeln!(self.stdin.as_mut().unwrap(), "{req}").unwrap();
        let v = self.line();
        assert_eq!(v["id"], id, "{v}");
        v
    }

    fn call(&mut self, tool: &str, args: Value) -> Value {
        let r = self.request("tools/call", json!({"name": tool, "arguments": args}));
        assert!(r.get("error").is_none(), "{tool}: {r}");
        r["result"].clone()
    }

    fn instructions(&mut self) -> String {
        let r = self.request("initialize", json!({}));
        assert_eq!(r["result"]["capabilities"]["tools"]["listChanged"], true, "{r}");
        r["result"]["instructions"].as_str().unwrap().to_string()
    }

    fn names(&mut self) -> Vec<String> {
        let r = self.request("tools/list", json!({}));
        let tools = r["result"]["tools"].as_array().unwrap();
        tools.iter().map(|t| t["name"].as_str().unwrap().to_string()).collect()
    }

    /// `open_project`, its answer, and the notification that follows it.
    fn open(&mut self, path: &str) -> Value {
        let r = ok(&self.call("open_project", json!({"path": path})));
        let n = self.line();
        assert_eq!(
            n,
            json!({"jsonrpc": "2.0", "method": "notifications/tools/list_changed"})
        );
        r
    }
}

impl Drop for Waiting {
    fn drop(&mut self) {
        drop(self.stdin.take());
        let _ = self.child.wait();
    }
}

fn make(dir: &Path) {
    Project::create(dir, "test", "test").unwrap();
    std::fs::write(dir.join("cases/cavity.toml"), cavity(12, 30)).unwrap();
}

/// `<temp>/work` with the project `projects/wing`, and beside `work` the project `other` with a marked case.
fn workspace(tag: &str) -> (PathBuf, PathBuf) {
    let base = scratch(&format!("f1595-{tag}"));
    let (work, other) = (base.join("work"), base.join("other"));
    make(&work.join("projects/wing"));
    make(&other);
    let marked = cavity(12, 30).replace("w48f cavity", MARK);
    assert!(marked.contains(MARK));
    std::fs::write(other.join("cases/cavity.toml"), &marked).unwrap();
    std::fs::write(work.join("secret.toml"), &marked).unwrap();
    (work, other)
}

/// Every file and folder below `dir` with its content, without those below `but`.
fn tree(dir: &Path, but: Option<&Path>) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut out = BTreeMap::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(at) = stack.pop() {
        for e in std::fs::read_dir(&at).unwrap().map(|e| e.unwrap()) {
            let p = e.path();
            if but.is_some_and(|b| p == b) {
                continue;
            }
            let t = e.file_type().unwrap();
            out.insert(
                p.clone(),
                if t.is_file() {
                    std::fs::read(&p).unwrap()
                } else {
                    vec![]
                },
            );
            if t.is_dir() {
                stack.push(p);
            }
        }
    }
    out
}

fn dir_link(target: &Path, link: &Path) {
    #[cfg(unix)]
    std::os::unix::fs::symlink(target, link).unwrap();
    #[cfg(windows)]
    {
        // cmd takes a part of a path after `/` for a switch
        let native = |p: &Path| p.to_string_lossy().replace('/', "\\");
        let o = Command::new("cmd")
            .args(["/C", "mklink", "/J", &native(link), &native(target)])
            .output()
            .unwrap();
        assert!(o.status.success(), "set-up: no directory link: {o:?}");
    }
}

/// P1: one tool, marked, and the words of D2 with no, two and 25 projects below; the help names the variable (B2).
#[test]
fn p1_a_waiting_server_offers_one_tool_and_names_the_projects_below() {
    let empty = scratch("f1595-p1-none");
    let mut m = Waiting::at(&empty);
    let says = m.instructions();
    assert!(says.starts_with("No rcfd project is open: `"), "{says}");
    assert!(says.contains("` is not a project folder. There is none below it; `rcfd project init <folder>` makes one."));
    assert!(says.contains("open_project opens one for this session; the person is asked."));
    assert!(
        says.ends_with("For a project elsewhere, start Claude in its folder."),
        "{says}"
    );
    assert_eq!(m.names(), ["open_project"]);
    let list = m.request("tools/list", json!({}))["result"]["tools"][0].clone();
    assert_eq!(list["_meta"]["anthropic/requiresUserInteraction"], true);
    assert_eq!(list["_meta"]["rcfd/needsApproval"], true);
    assert_eq!(list["annotations"]["readOnlyHint"], false);
    // no other tool answers, those of a server without --project included
    for t in ["project_info", "create_project", "create_case", "list_cases"] {
        let r = m.request("tools/call", json!({"name": t, "arguments": {}}));
        assert_eq!(r["error"]["code"], -32602, "{t}: {r}");
    }

    let (work, other) = workspace("p1-two");
    make(&work.join("alone"));
    // three folders deep, and behind a link: not named
    make(&work.join("a/b/deep"));
    dir_link(&other, &work.join("linked"));
    let says = Waiting::at(&work).instructions();
    assert!(says.contains(" Projects below it: alone, projects/wing. "), "{says}");

    let many = scratch("f1595-p1-many");
    for i in 0..25 {
        make(&many.join(format!("p{i:02}")));
    }
    let says = Waiting::at(&many).instructions();
    let first: Vec<String> = (0..20).map(|i| format!("p{i:02}")).collect();
    let want = format!(" Projects below it, the first 20 of 25: {}. ", first.join(", "));
    assert!(says.contains(&want), "{says}");

    let help = command(&["--help"], None).output().unwrap();
    assert!(String::from_utf8_lossy(&help.stdout).contains("RCFD_MCP_WAIT"));
}

/// P2: after `open_project` the client is told, and the tools and the instructions are those of `--project` on that folder.
#[test]
fn p2_an_opened_project_has_the_tools_of_project() {
    let (work, _) = workspace("p2");
    let wing = work.join("projects/wing");
    let mut plain = Mcp::start(&["--project", &d(&wing)]);
    let list = plain.request("tools/list", json!({}))["result"].to_string();
    let hello = plain.request("initialize", json!({}))["result"]["instructions"].clone();
    for path in ["projects/wing".to_string(), d(&wing)] {
        let mut m = Waiting::at(&work);
        m.instructions();
        let r = m.open(&path);
        assert_eq!(
            (&r["name"], &r["cases"], &r["runs"]),
            (&json!("test"), &json!(1), &json!(0)),
            "{r}"
        );
        assert_eq!(r["project"], ok(&plain.call("project_info", json!({})))["root"]);
        assert_eq!(r["instructions"], hello);
        assert_eq!(m.request("tools/list", json!({}))["result"].to_string(), list);
        let read = ok(&m.call("read_project_file", json!({"path": "cases/cavity.toml"})));
        assert!(read.to_string().contains("w48f cavity"), "{read}");
    }
    // --read-only stays with the server: the project is opened, and nothing in it is changed
    let mut m = Waiting::start(&["--project", &d(&work), "--root", &d(&work), "--read-only"]);
    m.open("projects/wing");
    let r = m.call("write_note", json!({"path": "notes/a.md", "text": "x"}));
    assert_eq!(err_code(&r), 1100, "{r}");
}

/// P3: nothing outside the root is opened, read or written, and the server still waits.
#[test]
fn p3_a_folder_outside_the_root_is_not_opened() {
    let (work, other) = workspace("p3");
    std::fs::create_dir_all(work.join("plain")).unwrap();
    dir_link(&other, &work.join("projects/link"));
    let before = tree(work.parent().unwrap(), None);
    let mut asked = vec![
        "../other".to_string(),
        "projects/../../other".into(),
        d(&other),
        d(&other).to_uppercase(),
        "projects/link".into(),
        d(&work.join("projects/link")),
        // no project, nothing there, the folder itself, no name
        "plain".into(),
        "nowhere".into(),
        ".".into(),
        "".into(),
        "/".into(),
    ];
    if cfg!(windows) {
        asked.push(format!(r"\\?\{}", d(&other)));
        asked.push(r"\\localhost\C$\Windows".into());
        asked.push(r"projects\..\..\other".into());
    }
    let mut m = Waiting::at(&work);
    let mut said = Vec::new();
    for x in &asked {
        let r = m.call("open_project", json!({"path": x}));
        assert_eq!(err_code(&r), 1004, "{x:?}: {r}");
        let text = r["structuredContent"]["error"]["message"].as_str().unwrap().to_string();
        said.push(text.replacen(&format!("'{x}'"), "", 1));
    }
    // the same words for all, so that they do not tell what is there
    assert!(said.iter().all(|s| *s == said[0]), "{said:#?}");
    assert!(said[0].contains("Projects below it: projects/wing."), "{}", said[0]);
    // no argument names a root
    let r = m.request(
        "tools/call",
        json!({"name": "open_project", "arguments": {"path": "../other", "root": ".."}}),
    );
    assert_eq!(r["error"]["code"], -32602, "{r}");
    assert_eq!(m.names(), ["open_project"]);
    // without --root nothing is opened, not even what lies below
    let mut none = Waiting::start(&["--project", &d(&work)]);
    assert!(none.instructions().contains("started without --root, so it opens none"));
    let r = none.call("open_project", json!({"path": "projects/wing"}));
    assert_eq!(err_code(&r), 1004, "{r}");
    assert_eq!(tree(work.parent().unwrap(), None), before);
    // control: the server that refused all these opens the project below
    m.open("projects/wing");
}

/// A value that fits a small schema.
fn filler(s: &Value) -> Value {
    if let Some(first) = s["enum"].get(0) {
        return first.clone();
    }
    match s["type"].as_str() {
        Some("integer" | "number") => s.get("minimum").cloned().unwrap_or(json!(1)),
        Some("boolean") => json!(false),
        Some("array") => json!([]),
        Some("object") => json!({}),
        _ => json!("x"),
    }
}

/// P4: after the yes the sandbox is the project: no tool reaches the folder above it, which was the root before.
#[test]
fn p4_the_folder_above_an_opened_project_is_out_of_reach() {
    const PATHS: [&str; 15] = [
        "path",
        "case",
        "copy",
        "dir",
        "base",
        "ledger",
        "out_dir",
        "source",
        "out",
        "name",
        "status_path",
        "stop_file",
        "continue_from",
        "interpolate_case",
        "interpolate_checkpoint",
    ];
    let (work, _) = workspace("p4");
    let wing = work.join("projects/wing");
    let above = work.parent().unwrap().to_path_buf();
    let mut m = Waiting::at(&work);
    m.open("projects/wing");
    let before = tree(&above, Some(&wing));
    let outside = ["../../secret.toml".to_string(), d(&work.join("secret.toml"))];
    for x in &outside {
        for (tool, args) in [
            ("read_project_file", json!({"path": x})),
            (
                "edit_case",
                json!({"path": x, "base_hash": "fnv64:0", "set": {"physics.nu": 0.02}}),
            ),
            ("write_note", json!({"path": x, "text": "x"})),
            ("start_run", json!({"case": x})),
            ("check_case_headless", json!({"path": x})),
            ("solid_check", json!({"path": x})),
        ] {
            let r = m.call(tool, args);
            assert_eq!(err_code(&r), 1004, "{tool} {x}: {r}");
        }
    }
    // and every argument that can hold a path, of every tool in the list
    let list = m.request("tools/list", json!({}))["result"]["tools"].clone();
    let mut n = 0;
    for t in list.as_array().unwrap() {
        let schema = &t["inputSchema"];
        let props = schema["properties"].as_object().unwrap();
        for (key, _) in props
            .iter()
            .filter(|(k, v)| PATHS.contains(&k.as_str()) && v["type"] == "string")
        {
            for x in &outside {
                let mut args: Map<String, Value> = schema["required"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .map(|r| (r.as_str().unwrap().to_string(), filler(&props[r.as_str().unwrap()])))
                    .collect();
                args.insert(key.clone(), json!(x));
                let r = m.request("tools/call", json!({"name": t["name"], "arguments": args}));
                assert!(!r.to_string().contains(MARK), "{} {key} {x}: {r}", t["name"]);
                n += 1;
            }
        }
    }
    assert!(n > 40, "{n} calls");
    assert_eq!(tree(&above, Some(&wing)), before, "the folder above changed");
    eprintln!("P4: {n} calls with a path in the folder above, 0 reached");
}

/// P5: a session has one project.
#[test]
fn p5_a_second_open_project_is_an_unknown_tool() {
    let (work, _) = workspace("p5");
    make(&work.join("second"));
    let mut m = Waiting::at(&work);
    m.open("projects/wing");
    let r = m.request(
        "tools/call",
        json!({"name": "open_project", "arguments": {"path": "second"}}),
    );
    assert_eq!(r["error"]["code"], -32602, "{r}");
    assert_eq!(r["error"]["message"], "unknown tool 'open_project'");
}

/// P6 and A1: without the variable, and where there is nothing to wait for, all is as before.
#[test]
fn p6_without_the_variable_the_server_refuses_as_before() {
    let (work, _) = workspace("p6");
    let at = d(&work);
    let missing = d(&work.join("missing"));
    let broken = work.join("broken");
    std::fs::create_dir_all(&broken).unwrap();
    std::fs::write(broken.join("rcfd-project.json"), "{").unwrap();
    let refused = |args: &[&str], wait: Option<&str>| {
        let o = command(args, wait).stdin(Stdio::null()).output().unwrap();
        assert_eq!(o.status.code(), Some(2), "{args:?} {wait:?}");
        assert!(o.stdout.is_empty());
        String::from_utf8_lossy(&o.stderr).into_owned()
    };
    let plain = refused(&["--project", &at, "--root", &at], None);
    assert!(plain.starts_with(&format!("error: --project {at}: ")), "{plain}");
    assert_eq!(refused(&["--project", &at, "--root", &at], Some("0")), plain);
    assert_eq!(refused(&["--project", &at, "--canvas"], Some("1")), plain);
    for folder in [&missing, &d(&broken)] {
        let args = ["--project", folder.as_str(), "--root", &at];
        assert_eq!(refused(&args, Some("1")), refused(&args, None));
    }
    // started in the project itself, with the variable and without: the same server
    let wing = d(&work.join("projects/wing"));
    let list = |m: &mut Waiting| {
        let hello = m.request("initialize", json!({}));
        format!("{hello}{}", m.request("tools/list", json!({})))
    };
    let mut plain = Mcp::start(&["--project", &wing, "--root", &wing]);
    let want = format!(
        "{}{}",
        plain.request("initialize", json!({})),
        plain.request("tools/list", json!({}))
    );
    assert_eq!(list(&mut Waiting::at(Path::new(&wing))), want);
    // without --project the variable says nothing
    let mut free = Mcp::start(&[]);
    let want = format!(
        "{}{}",
        free.request("initialize", json!({})),
        free.request("tools/list", json!({}))
    );
    assert_eq!(list(&mut Waiting::start(&[])), want);
}

/// The edit hook for a `Write` of `file` in a session started in `folder`: its exit code and stderr.
fn hook(folder: &Path, file: &Path) -> (Option<i32>, String) {
    let mut child = command(&["--edit-hook", &d(folder)], None)
        .env_remove("CLAUDE_PROJECT_DIR")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let input = json!({"cwd": d(folder), "hook_event_name": "PreToolUse", "tool_name": "Write",
        "tool_input": {"file_path": d(file), "content": "x"}});
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.to_string().as_bytes())
        .unwrap();
    let o = child.wait_with_output().unwrap();
    (o.status.code(), String::from_utf8_lossy(&o.stderr).into_owned())
}

/// P7: the hook refuses for a project below the folder of the session, not for one above or none.
#[test]
fn p7_the_hook_guards_a_project_below_the_session() {
    let (work, other) = workspace("p7");
    let wing = work.join("projects/wing");
    for rel in ["cases/new.toml", "runs/x/run.json", "designs/a.json"] {
        let (code, err) = hook(&work, &wing.join(rel));
        assert_eq!(code, Some(2), "{rel}: {err}");
        assert!(err.contains(&format!("Write of {rel} refused")), "{err}");
    }
    // the session's folder is a project itself, and one lies below it
    let outer = project("f1595-p7-outer");
    make(&outer.join("notes/inner"));
    for rel in ["cases/a.toml", "notes/inner/cases/a.toml"] {
        assert_eq!(hook(&outer, &outer.join(rel)).0, Some(2), "{rel}");
    }
    let allowed = [
        (&work, wing.join("notes/a.md")),
        (&work, work.join("cases/a.toml")),
        // another project, beside the folder of the session
        (&work, other.join("cases/a.toml")),
        // a project above: the session's folder is one of its own folders
        (&wing.join("cases"), wing.join("cases/a.toml")),
    ];
    for (folder, file) in &allowed {
        let (code, err) = hook(folder, file);
        assert_eq!((code, err.as_str()), (Some(0), ""), "{}", file.display());
    }
}
