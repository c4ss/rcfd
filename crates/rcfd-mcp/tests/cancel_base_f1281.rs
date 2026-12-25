//! ADR 1370 (F-1281), rows B1 to B3 and P1: a client that never cancels sees the base's answers. The programs of the base
//! (727bc508a: `rcfd`, `rcfd-mcp`, `rcfd-runner`) lie in the folder F1281_BASE_BIN; the branch's are those cargo built.
//! Both work on the same folder path, one after the other, from the same files.

mod common;
#[path = "common/session.rs"]
mod session;

use common::{binaries, cavity, scratch};
use rcfd_project::records::hash_bytes;
use rcfd_project::Project;
use serde_json::{json, Value};
use session::{differ, tree};
use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

fn verdict(ok: bool) -> &'static str {
    if ok {
        "met"
    } else {
        "MISSED"
    }
}

/// The folders of the two programs: the base's and the branch's.
fn both() -> [PathBuf; 2] {
    let base = PathBuf::from(std::env::var_os("F1281_BASE_BIN").expect("F1281_BASE_BIN"));
    [base, binaries().parent().unwrap().to_path_buf()]
}

fn exe(bin: &Path, name: &str) -> PathBuf {
    bin.join(format!("{name}{}", std::env::consts::EXE_SUFFIX))
}

fn copy(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for e in std::fs::read_dir(from).unwrap().flatten() {
        let t = to.join(e.file_name());
        if e.path().is_dir() {
            copy(&e.path(), &t);
        } else {
            std::fs::copy(e.path(), t).unwrap();
        }
    }
}

const SOLID: &str = include_str!("validate_case_corrected_f1032/s00.toml");

/// The files both programs start from, and the path they work on.
fn seed(name: &str) -> (PathBuf, PathBuf) {
    let top = scratch(name);
    let seed = top.join("seed");
    Project::create(&seed, "f1281", "test").unwrap();
    std::fs::write(seed.join("cases/small.toml"), cavity(12, 30)).unwrap();
    std::fs::write(
        seed.join("cases/bad.toml"),
        cavity(12, 30).replace("nu = 0.01", "nu = -1.0"),
    )
    .unwrap();
    std::fs::write(seed.join("cases/none.toml"), "this is = [not a case\n").unwrap();
    std::fs::write(seed.join("cases/solid.toml"), SOLID).unwrap();
    copy(
        &PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../rcfd-io/tests/data/region_roles"),
        &seed.join("meshes"),
    );
    (seed, top.join("proj"))
}

fn fresh(seed: &Path, work: &Path) {
    let _ = std::fs::remove_dir_all(work);
    copy(seed, work);
}

/// Send `input` at once and close stdin: stdout, the lines of stderr and the exit code.
fn session(mut c: Command, input: &str) -> (Vec<u8>, Vec<u8>, Option<i32>) {
    let mut child = c
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let (mut to, text) = (child.stdin.take().unwrap(), input.to_string());
    let w = std::thread::spawn(move || to.write_all(text.as_bytes()).unwrap());
    let o = child.wait_with_output().unwrap();
    w.join().unwrap();
    (o.stdout, o.stderr, o.status.code())
}

fn rpc(id: impl Into<Value>, method: &str, params: Value) -> String {
    json!({"jsonrpc": "2.0", "id": id.into(), "method": method, "params": params}).to_string()
}

fn tool(id: impl Into<Value>, name: &str, args: Value) -> String {
    rpc(id, "tools/call", json!({"name": name, "arguments": args}))
}

/// Lines both servers are sent besides their own: malformed, blank, notifications, ids of every kind, a duplicated id.
fn odd() -> Vec<String> {
    vec![
        "{not json".into(),
        "".into(),
        "   ".into(),
        "[]".into(),
        "17".into(),
        json!({"jsonrpc": "2.0", "id": 900}).to_string(),
        json!({"jsonrpc": "2.0", "method": "notifications/initialized"}).to_string(),
        json!({"jsonrpc": "2.0", "method": "no/such"}).to_string(),
        rpc(901, "no/such", json!({})),
        rpc(Value::Null, "no/such", json!({})),
        rpc("text", "no/such", json!({})),
        rpc(1.5, "no/such", json!({})),
        rpc(902, "no/such", json!({})),
        rpc(902, "no/such/again", json!({})),
        json!({"id": 903, "method": "no/version"}).to_string(),
    ]
}

/// One recorded session, base against branch: the number of requests, whether stdout is equal, whether the branch's
/// stderr is, and the answers of the branch.
fn recorded(what: &str, program: &str, args: &[&str], lines: &[String], seed: &Path, work: &Path) -> bool {
    let input = lines.join("\n") + "\n";
    let [b, h] = both().map(|bin| {
        fresh(seed, work);
        let mut c = Command::new(exe(&bin, program));
        c.args(args).current_dir(work);
        session(c, &input)
    });
    let n = b.0.split(|&c| c == b'\n').filter(|l| !l.is_empty()).count();
    for (i, (x, y)) in b.0.split(|&c| c == b'\n').zip(h.0.split(|&c| c == b'\n')).enumerate() {
        if x != y {
            let cut = |v: &[u8]| String::from_utf8_lossy(&v[..v.len().min(400)]).into_owned();
            println!("    answer {i} differs:\n      {}\n      {}", cut(x), cut(y));
        }
    }
    let ok = b == h && lines.len() >= 40;
    println!(
        "  {what}: {} lines sent (at least 40), {n} answers, {} bytes; stdout equal {}, stderr equal {}, exit {:?} and {:?}: {}",
        lines.len(),
        b.0.len(),
        b.0 == h.0,
        b.1 == h.1,
        b.2,
        h.2,
        verdict(ok)
    );
    ok
}

#[test]
#[ignore = "ADR 1370 B1 and B3, a record: needs the programs of the base in the folder F1281_BASE_BIN"]
fn b1_a_recorded_session_has_the_bytes_of_the_base() {
    let (seed, work) = seed("f1281-b1");
    let root = work.to_string_lossy().to_string();
    let small = hash_bytes(&std::fs::read(seed.join("cases/small.toml")).unwrap());
    let first = [
        rpc(1, "initialize", json!({"protocolVersion": "2025-03-26"})),
        rpc(2, "ping", json!({})),
        rpc(3, "tools/list", json!({})),
    ];
    let mut plain = first.to_vec();
    plain.extend(odd());
    let case = |f: &str| work.join("cases").join(f).to_string_lossy().to_string();
    for (i, (name, args)) in [
        ("status", json!({})),
        ("create_case", json!({"toml": cavity(12, 30)})),
        ("get_setting", json!({"path": "physics.nu"})),
        ("set_setting", json!({"path": "physics.nu", "value": 0.02})),
        ("set_setting", json!({"path": "physics.no", "value": 0.02})),
        ("get_setting", json!({"path": "physics"})),
        ("check_mesh", json!({})),
        ("check_case_headless", json!({})),
        ("check_case_headless", json!({"path": case("small.toml")})),
        ("check_case_headless", json!({"path": case("bad.toml")})),
        ("check_case_headless", json!({"path": "../outside.toml"})),
        ("create_case", json!({"template": "no such"})),
        ("create_case", json!({"template": "lid_driven_cavity"})),
        ("check_mesh", json!({"session": "no such"})),
        ("check_mesh", json!({"wrong": 1})),
        ("load_mesh", json!({"path": case("absent.msh")})),
        ("list_workflow_tasks", json!({})),
        ("get_residuals", json!({})),
        ("no_such_tool", json!({})),
        ("edit_case", json!({})),
        ("list_cases", json!({"dir": work.join("cases")})),
        ("get_setting", json!({"path": "mesh"})),
    ]
    .into_iter()
    .enumerate()
    {
        plain.push(tool(100 + i, name, args));
    }
    let mut project = first.to_vec();
    project.extend(odd());
    for (i, (name, args)) in [
        ("project_info", json!({})),
        ("list_runs", json!({})),
        ("list_meshes", json!({})),
        ("list_features", json!({"case": "flow", "limit": 5})),
        ("read_project_file", json!({"path": "cases/small.toml"})),
        ("hash_project_file", json!({"path": "cases/small.toml"})),
        ("read_project_file", json!({"path": "cases/absent.toml"})),
        ("check_case_mesh", json!({"case": "cases/small.toml"})),
        ("check_case_mesh", json!({"case": "cases/none.toml"})),
        ("validate_case", json!({"case": "cases/small.toml"})),
        ("validate_case", json!({"case": "cases/bad.toml"})),
        ("validate_case", json!({"case": "cases/solid.toml"})),
        ("validate_case", json!({"case": "cases/none.toml"})),
        ("case_facts", json!({"case": "cases/small.toml"})),
        (
            "edit_case",
            json!({"path": "cases/small.toml", "base_hash": small, "set": {"physics.nu": 0.02}}),
        ),
        (
            "edit_case",
            json!({"path": "cases/small.toml", "base_hash": small, "set": {"physics.nu": 0.03}}),
        ),
        (
            "edit_case",
            json!({"path": "cases/bad.toml", "base_hash": "fnv64:0", "set": {}, "dry_run": true}),
        ),
        ("new_case", json!({"name": "a", "template": "lid_driven_cavity"})),
        ("new_case", json!({"name": "a", "template": "lid_driven_cavity"})),
        (
            "new_case",
            json!({"name": "p", "example": "channel/profile_inlet.toml"}),
        ),
        ("write_note", json!({"path": "notes/a.md", "text": "a"})),
        (
            "build_mesh",
            json!({"family": "cavity_2d", "name": "sq", "params": {"nx": 8, "ny": 8}}),
        ),
        ("build_mesh", json!({"name": "sq", "verify": true})),
        ("build_mesh", json!({"family": "cavity_2d", "name": "sq"})),
        ("inspect_mesh", json!({"path": "meshes/sq.rcfdmesh"})),
        ("start_run", json!({"case": "cases/bad.toml"})),
        ("start_run", json!({"case": "cases/absent.toml"})),
        ("start_run", json!({"case": "cases/small.toml", "dry_run": true})),
        (
            "start_run",
            json!({"new_case": {"name": "a", "template": "lid_driven_cavity"}}),
        ),
        ("start_run", json!({})),
        ("wait_run", json!({"run": "r-20260101-000000-0000"})),
        ("cancel_run", json!({"run": "r-20260101-000000-0000"})),
        ("read_residuals", json!({"run": "nonsense"})),
        ("runner_config", json!({})),
        ("list_trash", json!({})),
        ("no_such_tool", json!({})),
        ("check_mesh", json!({})),
        ("check_case_headless", json!({"path": case("small.toml")})),
    ]
    .into_iter()
    .enumerate()
    {
        project.push(tool(100 + i, name, args));
    }
    let mut serve = vec![
        rpc(1, "service.info", json!({})),
        rpc(2, "session.list", json!({})),
        rpc(3, "settings.schema", json!({})),
    ];
    serve.extend(odd());
    for (i, (method, p)) in [
        ("session.create", json!({"toml": cavity(12, 30)})),
        ("session.list", json!({})),
        ("settings.get", json!({"session": "s1", "path": "physics.nu"})),
        (
            "settings.set",
            json!({"session": "s1", "path": "physics.nu", "value": 0.02}),
        ),
        (
            "settings.set",
            json!({"session": "s1", "path": "physics.nu", "value": "x"}),
        ),
        ("settings.validate", json!({"session": "s1"})),
        ("mesh.check", json!({"session": "s1"})),
        ("mesh.check", json!({"session": "none"})),
        ("run.check", json!({"session": "s1"})),
        ("run.check", json!({"path": case("small.toml")})),
        ("run.check", json!({"path": case("bad.toml")})),
        ("run.check", json!({"path": "../outside.toml"})),
        ("run.initialize", json!({"session": "s1"})),
        ("run.step", json!({"session": "s1", "steps": 2})),
        ("monitors.get", json!({"session": "s1"})),
        ("field.stats", json!({"session": "s1", "field": "p"})),
        ("field.stats", json!({"session": "s1", "field": "none"})),
        ("reports.get", json!({"session": "s1"})),
        ("workflow.list", json!({"session": "s1"})),
        ("cosim.list", json!({})),
        ("mesh.preview", json!({})),
        ("session.close", json!({"session": "s1"})),
        ("monitors.get", json!({"session": "s1"})),
        ("service.info", json!({})),
    ]
    .into_iter()
    .enumerate()
    {
        serve.push(rpc(100 + i, method, p));
    }
    serve.push(json!({"jsonrpc": "2.0", "method": "monitors.get", "params": {"session": "s1"}}).to_string());
    let ok = [
        recorded("rcfd-mcp", "rcfd-mcp", &["--root", &root], &plain, &seed, &work),
        recorded(
            "rcfd-mcp --project",
            "rcfd-mcp",
            &["--project", &root, "--root", &root],
            &project,
            &seed,
            &work,
        ),
        recorded(
            "rcfd serve",
            "rcfd",
            &["serve", "--stdio", "--root", &root],
            &serve,
            &seed,
            &work,
        ),
    ];
    println!(
        "B1, B3: {} of 3 sessions equal: {}",
        ok.iter().filter(|x| **x).count(),
        verdict(ok == [true; 3])
    );
    assert!(ok == [true; 3]);
}

/// The form of a run id the first B2 looked for, and the true one (amendment 5).
const DASHED: &str = "r-00000000-000000-xxxx";
const RUN_ID: &str = "r-00000000T000000-xxxx";

/// `text` with run ids of the form `id` and times replaced by one word each.
fn masked(text: &str, id: &str) -> String {
    let b = text.as_bytes();
    let like = |i: usize, form: &str| {
        form.len() <= b.len() - i
            && form.bytes().zip(&b[i..]).all(|(f, &c)| match f {
                b'0' => c.is_ascii_digit(),
                b'x' => c.is_ascii_hexdigit(),
                f => f == c,
            })
    };
    let (mut out, mut i) = (Vec::new(), 0);
    while i < b.len() {
        if like(i, id) {
            out.extend(b"RUN");
            i += id.len();
        } else if like(i, "0000-00-00T00:00:00") {
            out.extend(b"TIME");
            i += 19;
            while i < b.len() && (b[i].is_ascii_digit() || matches!(b[i], b'.' | b'Z')) {
                i += 1;
            }
        } else {
            out.push(b[i]);
            i += 1;
        }
    }
    String::from_utf8(out).unwrap()
}

/// `v` without the keys that name a process.
fn anonymous(v: &mut Value) {
    match v {
        Value::Object(o) => {
            o.remove("pid");
            o.values_mut().for_each(anonymous);
        }
        Value::Array(a) => a.iter_mut().for_each(anonymous),
        _ => {}
    }
}

/// What the starts left: the masked paths, with the bytes of every file but the runner's and the runs' results.
fn left(dir: &Path, id: &str) -> BTreeMap<String, Vec<String>> {
    let mut out: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (p, bytes) in tree(dir) {
        let runner = p.starts_with(".rcfd/runner") || p.starts_with(".rcfd/locks") || p.starts_with(".rcfd/journal");
        let result = p.starts_with("runs/") && !p.ends_with("/run.json") && !p.ends_with("/case.snapshot");
        if runner {
            continue;
        }
        let text = match bytes {
            None => "folder".to_string(),
            Some(_) if result => "a result".to_string(),
            Some(b) => {
                let t = String::from_utf8_lossy(&b).into_owned();
                let lines = t.lines().map(|l| match serde_json::from_str::<Value>(l) {
                    Ok(mut v) => {
                        anonymous(&mut v);
                        v.to_string()
                    }
                    Err(_) => l.to_string(),
                });
                masked(&lines.collect::<Vec<_>>().join("\n"), id)
            }
        };
        out.entry(masked(&p, id)).or_default().push(text);
    }
    // the order of the run folders within one second is their random suffix
    out.values_mut().for_each(|v| v.sort());
    out
}

#[test]
#[ignore = "ADR 1370 B2 as first registered, a defective set-up (amendment 5): no mask for run ids, a case without boundaries"]
fn b2_an_uncancelled_start_run_leaves_the_files_of_the_base() {
    let made = json!({"mesh": {"generator": "cavity_2d", "nx": 8, "ny": 8}, "solver": {"max_iterations": 5}});
    assert!(starts_equal("B2", "f1281-b2", DASHED, made));
}

#[test]
#[ignore = "ADR 1370 B2, amendment 5, a record: needs the programs of the base in the folder F1281_BASE_BIN"]
fn b2_corrected_an_uncancelled_start_run_leaves_the_files_of_the_base() {
    let made = json!({"mesh": {"generator": "cavity_2d", "nx": 8, "ny": 8}, "solver": {"max_iterations": 5},
        "boundaries": {"lid": {"velocity": "fixed", "velocity_value": [1.0, 0.0, 0.0]}, "walls": {"velocity": "fixed"}}});
    assert!(starts_equal("B2 corrected", "f1281-b2c", RUN_ID, made));
}

/// The ten starts of B2 by both programs: whether replies, states and files are equal and five starts are refused.
fn starts_equal(row: &str, folder: &str, id: &str, made: Value) -> bool {
    let (seed, work) = seed(folder);
    let d = work.to_string_lossy().to_string();
    let starts = [
        json!({"case": "cases/small.toml", "validation": true}),
        json!({"case": "cases/small.toml", "set": ["physics.nu=0.02"], "store": "none"}),
        json!({"new_case": {"name": "made", "settings": made}, "validation": true}),
        json!({"new_case": {"name": "inlet", "example": "channel/profile_inlet.toml"}, "set": ["solver.max_iterations=5"]}),
        json!({"case": "cases/solid.toml", "validation": true}),
        // refused: by the check, by the plan, because the case exists, because it is no case
        json!({"case": "cases/bad.toml"}),
        json!({"case": "cases/small.toml", "set": ["solver.no_such=1"]}),
        json!({"new_case": {"name": "made", "settings": {"mesh": {"nx": 8}}}}),
        json!({"case": "cases/none.toml"}),
        json!({"new_case": {"name": "wrong", "toml": cavity(12, 30).replace("[boundaries.lid]", "[boundaries.roof]")}}),
    ];
    let [b, h] = both().map(|bin| {
        fresh(&seed, &work);
        let mut child = Command::new(exe(&bin, "rcfd-mcp"))
            .args(["--project", &d, "--root", &d])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let mut to = child.stdin.take().unwrap();
        let mut from = BufReader::new(child.stdout.take().unwrap());
        let mut call = |name: &str, args: &Value| -> Value {
            writeln!(to, "{}", tool(1, name, args.clone())).unwrap();
            let mut l = String::new();
            from.read_line(&mut l).unwrap();
            serde_json::from_str(&l).unwrap()
        };
        let mut replies = Vec::new();
        for a in &starts {
            let r = call("start_run", a);
            let run = r["result"]["structuredContent"]["run"].clone();
            let mut state = json!("queued");
            while run.is_string() && (state == "queued" || state == "running") {
                let w = call("wait_run", &json!({"run": run, "from": state, "timeout_s": 60}));
                state = w["result"]["structuredContent"]["state"].clone();
            }
            // the state of a run just queued is the runner's to change at any time
            let text = masked(&r.to_string(), id).replace("running", "queued");
            replies.push((text, state));
        }
        drop(to);
        child.wait().unwrap();
        let _ = rcfd_runner::client::Client::new(&work, exe(&bin, "rcfd-runner")).shutdown(Duration::from_secs(10));
        (replies, left(&work, id))
    });
    let replies = b.0.iter().zip(&h.0).filter(|(x, y)| x == y).count();
    for (x, y) in b.0.iter().zip(&h.0).filter(|(x, y)| x != y) {
        println!("    a reply differs:\n      {x:?}\n      {y:?}");
    }
    let paths: std::collections::BTreeSet<&String> = b.1.keys().chain(h.1.keys()).collect();
    let other: Vec<_> = paths.iter().filter(|p| b.1.get(**p) != h.1.get(**p)).collect();
    let refused = h.0.iter().filter(|(r, _)| r.contains("\"isError\":true")).count();
    let met = replies == starts.len() && other.is_empty() && refused == 5;
    println!(
        "{row}: {replies} of {} replies equal, {refused} of them refusals (5); of {} paths left, differing {other:?} (limit none): {}",
        starts.len(),
        paths.len(),
        verdict(met)
    );
    met
}

#[test]
#[ignore = "ADR 1370 P1, a timing for information: needs the programs of the base in the folder F1281_BASE_BIN and a quiet machine"]
fn p1_the_points_cost_little() {
    let (seed, work) = seed("f1281-p1");
    std::fs::write(seed.join("cases/big.toml"), cavity(1225, 30)).unwrap();
    fresh(&seed, &work);
    let bins = both();
    let one = |bin: &Path| {
        let mut c = Command::new(exe(bin, "rcfd-mcp"));
        c.args(["--root", work.to_str().unwrap()]);
        let t0 = Instant::now();
        let o = session(
            c,
            &(tool(1, "check_case_headless", json!({"path": work.join("cases/big.toml")})) + "\n"),
        );
        let t = t0.elapsed().as_secs_f64();
        assert!(o.0.windows(15).any(|w| w == b"\"isError\":false"));
        t
    };
    // amendment 3: pairs, the order within a pair changing from pair to pair
    let mut ratios: Vec<f64> = (0..5)
        .map(|i| {
            let mut t = [0.0; 2];
            for k in [i % 2, 1 - i % 2] {
                t[k] = one(&bins[k]);
            }
            println!(
                "  pair {i}: base {:.3} s, branch {:.3} s, ratio {:.3}",
                t[0],
                t[1],
                t[1] / t[0]
            );
            t[1] / t[0]
        })
        .collect();
    ratios.sort_by(f64::total_cmp);
    println!(
        "P1: the median ratio of 5 pairs {:.3} (information; chosen value 1.05, does not decide)",
        ratios[2]
    );
}

#[test]
fn the_mask_hides_ids_and_times_only() {
    assert_eq!(masked("runs/r-20260101-000000-0a1f/x", DASHED), "runs/RUN/x");
    assert_eq!(masked("\"2026-01-01T00:00:00.123Z\" 5", RUN_ID), "\"TIME\" 5");
    assert_eq!(masked("r-2026 0.02", RUN_ID), "r-2026 0.02");
    assert_eq!(masked("runs/r-20260101T000000-0a1f/x", RUN_ID), "runs/RUN/x");
    assert!(differ(&BTreeMap::new(), &BTreeMap::new()).is_empty());
}
