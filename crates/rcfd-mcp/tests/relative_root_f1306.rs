//! ADR 1375 (F-1306): `rcfd-mcp` under a relative `--root` answers as under the same folder given as an absolute path. T1 paths outside, T2
//! paths inside, P1 the command lines of the documents, W1 the Windows form with a drive and no slash, N1 without a root. L1 is beside the
//! code, T3 in `rcfd-cli`, C1 in `rcfd-api`.

mod common;
#[path = "../../rcfd-api/tests/relative_root_f1306/mod.rs"]
mod fixture;

use common::Mcp;
use fixture::{flow, report, roots, solid, Folder};
use serde_json::{json, Value};
use std::path::Path;

const LIMIT: i64 = 1004;

fn folder(tag: &str) -> Folder {
    Folder::new(Path::new(env!("CARGO_TARGET_TMPDIR")), tag)
}

/// A call by its tool: the reply, or its JSON-RPC error.
fn ask(m: &mut Mcp, tool: &str, args: &Value) -> Value {
    let r = m.request("tools/call", json!({"name": tool, "arguments": args}));
    r.get("result").or_else(|| r.get("error")).cloned().unwrap()
}

/// The error code; 1004 only where it is the folder limit, which shares its number with the limits of size.
fn code(r: &Value) -> i64 {
    let e = &r["structuredContent"]["error"];
    let c = e["code"].as_i64().unwrap_or(0);
    let folder = e["message"].as_str().is_some_and(|m| m.contains("sandbox"));
    if c == LIMIT && !folder {
        -1
    } else {
        c
    }
}

fn study(dir: &str, base: &str) -> Value {
    json!({"dir": dir, "base": base, "name": "n",
        "parameters": [{"name": "x", "lo": 0.01, "hi": 0.02, "targets": [{"path": "physics.nu"}]}],
        "objectives": [{"metric": "f", "sense": "min"}], "method": {"type": "lhs", "n": 4, "seed": 1}})
}

fn entry(ledger: &str) -> Value {
    json!({"ledger": ledger, "params": [], "metrics": [], "evaluator": "e", "evaluator_version": "1", "verdict": "ok", "fidelity": "cfd"})
}

/// Every tool argument that takes a path, each naming a file or folder below the prefix `p`.
fn arguments(p: &str) -> Vec<(&'static str, Value)> {
    let axes = json!([{"path": "physics.nu", "values": [0.01, 0.02]}]);
    let at = |leaf: &str| format!("{p}{leaf}");
    let fan = json!({"name": "n", "evaluator": "rcfd.fan_rom", "evaluator_settings": {}, "params": []});
    let with = |mut v: Value, k: &str, x: Value| {
        v[k] = x;
        v
    };
    vec![
        ("list_cases", json!({"dir": at("sub")})),
        ("create_case", json!({"path": at("o.toml")})),
        ("create_case", json!({"toml": flow(&at("m.msh"), "")})),
        ("set_setting", json!({"path": "mesh.file", "value": at("m.msh")})),
        ("set_setting", json!({"path": "output.directory", "value": at("new")})),
        ("load_mesh", json!({"path": at("m.msh")})),
        ("export_vtk", json!({"dir": at("new")})),
        ("create_workflow", json!({"path": at("w.json")})),
        ("check_case_headless", json!({"path": at("o.toml")})),
        ("run_headless", json!({"max_steps": 1, "continue_from": at("c.rcfd")})),
        ("run_headless", json!({"max_steps": 1, "stop_file": at("stop")})),
        ("run_headless", json!({"max_steps": 1, "checkpoint": at("c.rcfd")})),
        ("run_headless", json!({"max_steps": 1, "status_path": at("st.jsonl")})),
        ("run_headless", json!({"max_steps": 1, "out_dir": at("new")})),
        (
            "run_headless",
            json!({"max_steps": 1, "interpolate_checkpoint": at("c.rcfd"), "interpolate_case": "cases/flow.toml"}),
        ),
        (
            "run_headless",
            json!({"max_steps": 1, "interpolate_checkpoint": "c.rcfd", "interpolate_case": at("o.toml")}),
        ),
        ("read_status_stream", json!({"path": at("st.jsonl")})),
        ("design_create_study", study(&at("study"), "cases/flow.toml")),
        ("design_create_study", study("study", &at("o.toml"))),
        (
            "design_create_variant",
            json!({"path": at("v.toml"), "base": "cases/flow.toml"}),
        ),
        ("design_create_variant", json!({"path": "v.toml", "base": at("o.toml")})),
        ("design_create_variant", json!({"path": "v.toml", "dir": at("study")})),
        (
            "design_run_operating_map",
            json!({"out_dir": at("map"), "base": "cases/flow.toml", "axes": axes}),
        ),
        (
            "design_run_operating_map",
            json!({"out_dir": "map", "base": at("o.toml"), "axes": axes}),
        ),
        (
            "design_run_operating_map",
            json!({"out_dir": "map", "dir": at("study"), "axes": axes}),
        ),
        ("design_run_study", json!({"dir": at("study")})),
        ("design_evaluate", json!({"dir": at("study"), "params": {}})),
        ("design_record", json!({"dir": at("study"), "params": {}})),
        ("design_get_metrics", json!({"dir": at("study")})),
        ("design_get_metrics", json!({"map_dir": at("map")})),
        ("design_compare_variants", json!({"dir": at("study")})),
        ("design_propose", json!({"dir": at("study")})),
        ("design_list_study", json!({"dir": at("study")})),
        ("design_ledger_append", entry(&at("l.jsonl"))),
        ("design_ledger_query", json!({"ledger": at("l.jsonl")})),
        ("design_ledger_export", json!({"ledger": at("l.jsonl"), "out": "l.csv"})),
        (
            "design_ledger_export",
            json!({"ledger": "led.jsonl", "out": at("l.csv")}),
        ),
        (
            "design_ledger_rerun_check",
            json!({"ledger": at("l.jsonl"), "index": 0, "metrics": []}),
        ),
        (
            "design_uq",
            with(
                with(fan.clone(), "ledger", json!(at("l.jsonl"))),
                "stop",
                json!({"max_samples": 8}),
            ),
        ),
        (
            "design_sobol",
            with(with(fan, "ledger", json!(at("l.jsonl"))), "n", json!(2)),
        ),
        ("solid_check", json!({"path": at("s.toml")})),
        ("solid_run", json!({"path": at("s.toml")})),
        ("solid_run", json!({"path": "in/s.toml", "out_dir": at("new")})),
        ("create_project", json!({"path": at("p")})),
    ]
}

/// The file keys of a case in `cases`, each naming a file below the prefix `p`: the tool that reads the case, and its text.
fn keys(p: &str) -> Vec<(&'static str, &'static str, String)> {
    let at = |leaf: &str| format!("{p}{leaf}");
    let out = |key: &str, leaf: &str| solid("m.msh", &format!("[output]\n{key} = {}\n", json!(at(leaf))));
    let part = format!(
        "[superelements.half]\nfile = {}\nset = \"high\"\n",
        json!(at("part.cms"))
    );
    let reduction = |file: String| format!("[reduction]\ninterface = \"high\"\nmodes = 2\nfile = {}\n", json!(file));
    // a part has no load
    let red = solid("m.msh", &reduction(at("r.cms")));
    let red = red.split("[loads.p]").next().unwrap().to_string() + &reduction(at("r.cms"));
    vec![
        ("mesh.file", "create_case", flow(&at("m.msh"), "")),
        ("mesh.file", "check_case_headless", flow(&at("m.msh"), "")),
        (
            "output.directory",
            "create_case",
            flow("m.msh", &format!("[output]\ndirectory = {}\n", json!(at("new")))),
        ),
        ("mesh.file", "solid_check", solid(&at("m.msh"), "")),
        ("mesh.file", "solid_run", solid(&at("m.msh"), "")),
        ("superelements.half.file", "solid_check", solid("m.msh", &part)),
        ("output.vtu", "solid_run", out("vtu", "w.vtu")),
        ("output.report", "solid_run", out("report", "w.json")),
        ("reduction.file", "solid_run", red),
    ]
}

/// The two servers of one form of the root, from the same place in a folder of its own each.
fn pair(k: usize, tag: &str) -> Option<(String, [(Folder, Mcp); 2])> {
    let (rel, abs) = (folder(&format!("{tag}{k}r")), folder(&format!("{tag}{k}a")));
    let (name, cwd, given) = roots(&rel).into_iter().nth(k)?;
    let (_, abs_cwd, _) = roots(&abs).into_iter().nth(k)?;
    let full = abs.root().to_string_lossy().into_owned();
    let a = Mcp::start_in(&["--root", &given], &cwd);
    let b = Mcp::start_in(&["--root", &full], &abs_cwd);
    Some((name.to_string(), [(rel, a), (abs, b)]))
}

/// T1: relative and absolute root refuse the same, with the same words, and make nothing outside.
#[test]
fn t1_a_relative_root_refuses_what_an_absolute_one_does() {
    let mut rows = Vec::new();
    for k in 0.. {
        let Some((name, mut two)) = pair(k, "t1") else { break };
        let before: Vec<_> = two.iter().map(|(f, _)| f.outside()).collect();
        for (f, m) in &mut two {
            f.put("a/b/proj/led.jsonl", "");
            assert_eq!(code(&ask(m, "create_case", &json!({"path": "cases/flow.toml"}))), 0);
            assert_eq!(ask(m, "design_ledger_append", &entry("led.jsonl"))["isError"], false);
        }
        let n = two[0].0.seeds(false).len();
        for s in 0..n {
            let mut got: [Vec<(String, Value, i64)>; 2] = Default::default();
            for (i, (f, m)) in two.iter_mut().enumerate() {
                let (id, p) = f.seeds(false).swap_remove(s);
                for (tool, args) in arguments(&p) {
                    let r = ask(m, tool, &args);
                    got[i].push((
                        format!("{name}, {id}, {tool} {}", f.plain(&args)),
                        f.plain(&r),
                        code(&r),
                    ));
                }
                let (id, p) = f.seeds(true).swap_remove(s);
                for (key, tool, text) in keys(&p) {
                    f.put("a/b/proj/cases/k.toml", &text);
                    let r = ask(m, tool, &json!({"path": "cases/k.toml"}));
                    got[i].push((format!("{name}, {id}, {tool} on {key}"), f.plain(&r), code(&r)));
                }
            }
            let [a, b] = got;
            assert_eq!(a.len(), b.len());
            for ((what, ra, ca), (_, rb, cb)) in a.into_iter().zip(b) {
                let ok = ra == rb && ca == LIMIT && cb == LIMIT;
                let t = if ok {
                    String::new()
                } else {
                    format!(": {ra} against {rb}")
                };
                rows.push((format!("{what}{t}"), ok));
            }
        }
        for ((f, _), b) in two.iter().zip(before) {
            rows.push((format!("{name}: nothing outside changed"), f.outside() == b));
        }
    }
    report("T1", &rows);
}

/// T2: the same paths inside the root are accepted, with the same replies and the same bytes.
#[test]
fn t2_a_relative_root_accepts_what_an_absolute_one_does() {
    let mut rows = Vec::new();
    for k in 0.. {
        let Some((name, mut two)) = pair(k, "t2") else { break };
        let mut got: Vec<Vec<(String, Value, bool)>> = Vec::new();
        for (f, m) in &mut two {
            f.put(
                "a/b/proj/cases/run.toml",
                &solid(
                    "../meshes/m.msh",
                    "[output]\nvtu = \"../s.vtu\"\nreport = \"../s.json\"\n",
                ),
            );
            let inside = f.root().join("in/o.toml").to_string_lossy().into_owned();
            let calls = vec![
                ("list_cases", json!({"dir": "cases"})),
                ("create_case", json!({"path": inside})),
                ("create_case", json!({"toml": flow("in/m.msh", "")})),
                ("load_mesh", json!({"path": "meshes/m.msh"})),
                ("create_case", json!({"path": "cases/flow.toml"})),
                ("set_setting", json!({"path": "output.directory", "value": "res"})),
                ("check_case_headless", json!({"path": "cases/flow.toml"})),
                (
                    "run_headless",
                    json!({"max_steps": 3, "out_dir": "o", "status_path": "st.jsonl", "checkpoint": "c.rcfd"}),
                ),
                ("read_status_stream", json!({"path": "st.jsonl"})),
                ("export_vtk", json!({"dir": "x"})),
                ("solid_check", json!({"path": "cases/run.toml"})),
                ("solid_run", json!({"path": "cases/run.toml", "out_dir": "sol/deep"})),
                ("design_create_study", study("study", "cases/flow.toml")),
                ("design_propose", json!({"dir": "study"})),
                (
                    "design_create_variant",
                    json!({"path": "v.toml", "base": "cases/flow.toml"}),
                ),
                ("design_ledger_query", json!({"ledger": "none.jsonl"})),
                ("create_project", json!({"path": "p"})),
            ];
            let mut one = Vec::new();
            for (tool, args) in calls {
                let r = ask(m, tool, &args);
                let ok = r["isError"] == false || tool == "design_ledger_query";
                one.push((format!("{name}, {tool}"), f.plain(&r), ok));
            }
            got.push(one);
        }
        let b = got.pop().unwrap();
        for ((what, ra, oa), (_, rb, ob)) in got.pop().unwrap().into_iter().zip(b) {
            let ok = ra == rb && oa && ob;
            let t = if ok {
                String::new()
            } else {
                format!(": {ra} against {rb}")
            };
            rows.push((format!("{what}{t}"), ok));
        }
        for file in ["o/solution.vtu", "x/solution.vtu", "sol/s.vtu"] {
            let [a, b] = [0, 1].map(|i: usize| std::fs::read(two[i].0.root().join(file)));
            let ok = matches!((&a, &b), (Ok(a), Ok(b)) if a == b && !a.is_empty());
            rows.push((format!("{name}, {file}: {:?} bytes", a.map(|a| a.len())), ok));
        }
    }
    report("T2", &rows);
}

/// P1: the command lines of the README and of the plugin; its variable replaced by a path, by a relative one, and not at all.
#[test]
fn p1_the_documented_command_lines_hold_the_folder() {
    let mut rows = Vec::new();
    let variable = "${CLAUDE_PROJECT_DIR}";
    for (k, args) in [
        vec!["--project", "."],
        vec!["--project", ".", "--root", "."],
        vec!["--project", "FULL", "--root", "FULL"],
        vec!["--root", variable],
        vec!["--project", variable, "--root", variable],
    ]
    .into_iter()
    .enumerate()
    {
        let f = folder(&format!("p1{k}"));
        rcfd_project::Project::create(&f.root(), "p", "test").unwrap();
        let full = f.root().to_string_lossy().into_owned();
        let args: Vec<&str> = args
            .iter()
            .map(|a| if *a == "FULL" { full.as_str() } else { a })
            .collect();
        if k == 4 {
            let o = std::process::Command::new(env!("CARGO_BIN_EXE_rcfd-mcp"))
                .args(&args)
                .current_dir(f.root())
                .stdin(std::process::Stdio::null())
                .output()
                .unwrap();
            let text = String::from_utf8_lossy(&o.stderr).into_owned();
            rows.push((
                format!("{args:?}: exit {:?}, {text:?}", o.status.code()),
                o.status.code() == Some(2),
            ));
            continue;
        }
        let before = f.outside();
        let mut m = Mcp::start_in(&args, &f.root());
        for (id, p) in f.seeds(true) {
            // with --project there is no `create_case`
            for (key, tool, text) in keys(&p).into_iter().filter(|k| k.1 != "create_case") {
                f.put("a/b/proj/cases/k.toml", &text);
                let r = ask(&mut m, tool, &json!({"path": "cases/k.toml"}));
                // a root that is not there holds no case file, so nothing is opened under it at all
                rows.push((
                    format!("{args:?}, {id}, {tool} on {key}: {}", code(&r)),
                    r["isError"] == true && (k == 3 || code(&r) == LIMIT),
                ));
            }
        }
        f.put("a/b/proj/cases/k.toml", &solid("../meshes/m.msh", ""));
        let r = ask(&mut m, "solid_check", &json!({"path": "cases/k.toml"}));
        rows.push((
            format!("{args:?}, a mesh inside: {}", f.plain(&r)),
            (r["isError"] == false) == (k != 3),
        ));
        rows.push((format!("{args:?}: nothing outside changed"), f.outside() == before));
    }
    report("P1", &rows);
}

/// W1: a path with a drive and no slash starts from the working folder; under an absolute root it is judged where it leads.
#[cfg(windows)]
#[test]
fn w1_a_path_with_a_drive_and_no_slash_is_judged_where_it_leads() {
    let mut rows = Vec::new();
    let f = folder("w1");
    let before = f.outside();
    let drive = f.top.to_string_lossy()[..2].to_string();
    let full = f.root().to_string_lossy().into_owned();
    // the working folder and how many levels it lies below the root
    for (cwd, below) in [(f.root(), 0), (f.root().join("cases"), 1)] {
        let mut m = Mcp::start_in(&["--root", &full], &cwd);
        for n in 1..=3 {
            let p = format!("{drive}{}out/", "../".repeat(n + below));
            assert!(cwd.join(&p[2..]).join("m.msh").is_file(), "{p}");
            for (key, tool, text) in keys(&p) {
                f.put("a/b/proj/cases/k.toml", &text);
                let r = ask(&mut m, tool, &json!({"path": "cases/k.toml"}));
                rows.push((
                    format!("{below} below, up {n}, {tool} on {key}: {}", f.plain(&r)),
                    code(&r) == LIMIT,
                ));
            }
        }
        let back = format!("{drive}{}meshes/m.msh", "../".repeat(below));
        f.put("a/b/proj/cases/k.toml", &solid(&back, ""));
        let r = ask(&mut m, "solid_check", &json!({"path": "cases/k.toml"}));
        rows.push((
            format!("{below} below, back inside: {}", f.plain(&r)),
            r["isError"] == false,
        ));
    }
    rows.push(("nothing outside changed".into(), f.outside() == before));
    report("W1", &rows);
}

/// N1: without a root every outside file opens by its path as written, so T1's refusals are the root's.
#[test]
fn n1_without_a_root_the_outside_files_open() {
    let mut rows = Vec::new();
    let f = folder("n1");
    for (id, p) in f.seeds(false) {
        // a server of its own: the number of sessions is limited
        let mut m = Mcp::start_in(&[], &f.root());
        for (what, tool, args) in [
            ("a case file", "create_case", json!({"path": format!("{p}o.toml")})),
            (
                "a case text",
                "create_case",
                json!({"toml": flow(&format!("{p}m.msh"), "")}),
            ),
            // the mesh of that case, whose folder is the working folder
            ("a mesh", "load_mesh", json!({"path": format!("{p}m.msh")})),
            ("a solid case", "solid_check", json!({"path": format!("{p}s.toml")})),
        ] {
            let r = ask(&mut m, tool, &args);
            rows.push((format!("{id}, {what}: {}", r["isError"]), r["isError"] == false));
        }
    }
    let mut m = Mcp::start_in(&[], &f.root());
    for (id, p) in f.seeds(true) {
        f.put("a/b/proj/cases/k.toml", &solid(&format!("{p}m.msh"), ""));
        let r = ask(&mut m, "solid_check", &json!({"path": "cases/k.toml"}));
        rows.push((
            format!("{id}, mesh.file of a solid case: {}", r["isError"]),
            r["isError"] == false,
        ));
    }
    report("N1", &rows);
}
