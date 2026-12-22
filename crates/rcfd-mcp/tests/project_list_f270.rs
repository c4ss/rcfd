//! ADR 0185 A2: with `--project`, `tools/list` of the `rcfd-mcp` binary is byte-identical to the golden recorded from the
//! binary of main 7c960bb, before the project tools moved onto `rcfd-workspace` (`golden/tools_list_project_f270.json`,
//! never re-recorded). The tool list without `--project` is checked by `default_f1.rs`.
//!
//! ADR 0186 C-L restates it for F-271, which changes the list by design (G6, G7): the golden with exactly the registered
//! changes. `new_case` is added right after `write_note`; `start_run` gains the properties `new_case` and `store` and an
//! empty `required`; every other byte is the golden's.
//!
//! ADR 0187 C-L restates it again for F-272 (M1, M8): the four mesh tools `check_case_mesh`, `preview_mesh`,
//! `import_mesh` and `list_meshes` come right after `new_case`; without them the list is the F-271 one, byte for byte.
//!
//! ADR 0188 C-L restates it for F-273 (J4, J7): `read_feed` comes right after `list_changes`, and eight write tools gain
//! the property `reason`; without `read_feed` and those eight properties the list is the F-272 one, byte for byte.
//!
//! ADR 0195 C5-L restates it for F-275 (P1): with `--project` the 16 session tools of P1 are not listed; put back from the
//! list without `--project` (`golden/tools_list_default.json`, F1's golden) at their places, and with `read_feed`'s added
//! property `from_seq` (P7) removed, the list is the F-273 one.
//!
//! ADR 0196 B restates it for the class of `design_run_study` and `design_evaluate`, `execute` with `--project`: set back to
//! `write_files`, the list is the F-273 one. The goldens are not edited.
//!
//! ADR 0733 restates it for F-837 (P3): `runner_config` (read, no argument) and `set_runner_config` (`write_files`, required
//! `set` and `base_hash`) come right after `list_meshes`; without them the list is the F-275 one, byte for byte.
//!
//! ADR 0734 restates it for F-828 (P3, P4): `hash_project_file` (read, required `path`) comes right after
//! `read_project_file`, and `start_run` gains the properties `continue_from`, `max_steps` and `from_run`; without them the
//! list is the F-837 one, byte for byte.
//!
//! ADR 0736 restates it for F-829 (P1): the six trash tools come last, after `wait_run` (`list_trash` read, `trash_run`,
//! `trash_results`, `trash_case` and `restore_trash` `write_files`, `empty_trash` the new class `delete`, the only tool
//! with `destructiveHint` true); without them the list is the F-828 one above, byte for byte.
//! ADR 0738 restates it for F-809 (P4): `derive_picture` (read, required `run` and `kind`) comes right after
//! `render_field`; without it the list is the F-828 one, byte for byte.
//!
//! ADR 0737 restates it for F-837 (P1 to P3): `case_facts` (read, required `case`) and `refine_case_mesh` (`write_files`,
//! required `case`, `factor` and `base_hash`) come right after `set_runner_config`, and `start_run` gains exactly the
//! properties `run_time` and `dry_run`; taken out like the others, the list is the one below.
//!
//! ADR 0805 restates it for F-976: `show_view` and `read_view` come last, after `empty_trash`; taken out first, the
//! list is the F-848 one below, byte for byte (an additive edit, re-recorded by the lead on 2026-11-26).
//!
//! ADR 0739 restates it for F-848 (phase 1): `list_sites` (read, no argument) comes right after `refine_case_mesh`, and
//! `start_run` gains the property `site`; taken out first, the list is the F-837 one above, byte for byte.
//!
//! ADR 0839 restates it for F-999: the golden holds `show_view`, `read_view` and `export_view` last, after `wait_run`, as
//! the live list gives them; each is compared with the live list's entry byte for byte and taken off both, and the
//! golden's other 52 entries are the list of 7c960bb, byte for byte.
//!
//! ADR 0841 restates it for F-1001: the golden holds the 19 tools added since 7c960bb (`ADDED`) after `export_view`, in
//! live order, as the live list gives them; each is compared with the live entry of its name byte for byte and taken off
//! the golden, and the blocks below take each off the live list as before.
//!
//! ADR 0998 (F-1143): the tools after `export_view` are read from the golden (`ADDED_0989` keeps today's 23 as a frozen
//! record, in order); the live names are the golden's less the 16 hidden ones, in number and as a set; a golden entry
//! after `export_view` outside `ADDED_0989` (a new tool) is compared like the others and then taken off the live list, so
//! the blocks below see the list they were written for.

use serde_json::{json, Value};
use std::io::Write;
use std::process::{Command, Stdio};

const GOLDEN: &str = include_str!("golden/tools_list_project_f270.json");

/// The list without `--project` (ADR 0135 F1, never re-recorded).
const DEFAULT: &str = include_str!("golden/tools_list_default.json");

/// ADR 0195 P1: the session tools not listed with `--project`.
const HIDDEN: [&str; 16] = [
    "create_case",
    "set_setting",
    "get_setting",
    "load_mesh",
    "check_mesh",
    "run",
    "status",
    "get_residuals",
    "get_field_stats",
    "export_vtk",
    "list_workflow_tasks",
    "create_workflow",
    "edit_workflow",
    "run_workflow_task",
    "run_headless",
    "render_image",
];

/// ADR 0187 M1: the mesh tools, in order, with their access class and required arguments.
const MESH_TOOLS: [(&str, &str, &[&str]); 4] = [
    ("check_case_mesh", "read", &["case"]),
    ("preview_mesh", "read", &["case"]),
    ("import_mesh", "write_files", &["path"]),
    ("list_meshes", "read", &[]),
];

/// ADR 0188 J4: the tools that take a `reason`.
const REASON_TOOLS: [&str; 8] = [
    "edit_case",
    "write_note",
    "new_case",
    "import_mesh",
    "start_run",
    "pause_run",
    "resume_run",
    "cancel_run",
];

/// ADR 0841 (F-1001): the tools added since 7c960bb that the golden holds after `export_view`, in live order; ADR 0938
/// (F-1023) adds inspect_mesh, an additive edit on the maintainer's word of 2026-11-30; ADR 0946 (F-1027) adds
/// define_region after it, additive, waiting for the maintainer's word at its merge; ADR 0988 (F-1088) adds build_mesh
/// after import_mesh, additive, on the maintainer's word of 2026-12-04; ADR 0989
/// (F-1026) adds list_features after build_mesh, additive, on the maintainer's word of 2026-12-04.
///
/// ADR 0998 (F-1143): a frozen record of the 23 at aa4afb998, never edited for a new tool; the golden's entries after
/// `export_view` are the list.
const ADDED_0989: [&str; 23] = [
    "derive_picture",
    "read_feed",
    "hash_project_file",
    "new_case",
    "check_case_mesh",
    "preview_mesh",
    "import_mesh",
    "build_mesh",
    "list_features",
    "list_meshes",
    "inspect_mesh",
    "define_region",
    "runner_config",
    "set_runner_config",
    "case_facts",
    "refine_case_mesh",
    "list_sites",
    "list_trash",
    "trash_run",
    "trash_results",
    "trash_case",
    "restore_trash",
    "empty_trash",
];

#[test]
fn a2_tools_list_with_project_is_the_golden_with_the_f271_changes() {
    let dir = std::env::temp_dir().join(format!("rcfd-mcp-f270-a2-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    rcfd_project::Project::create(&dir, "f270 a2", "test").unwrap();
    let mut child = Command::new(env!("CARGO_BIN_EXE_rcfd-mcp"))
        .arg("--project")
        .arg(&dir)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("rcfd-mcp starts");
    let mut stdin = child.stdin.take().unwrap();
    writeln!(
        stdin,
        r#"{{"jsonrpc":"2.0","id":1,"method":"tools/list","params":{{}}}}"#
    )
    .unwrap();
    drop(stdin);
    let o = child.wait_with_output().unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    assert!(o.status.success(), "rcfd-mcp exit {:?}", o.status);
    let out = String::from_utf8(o.stdout).unwrap();
    let line = out.lines().next().expect("one response line");
    let got = line
        .strip_prefix(r#"{"id":1,"jsonrpc":"2.0","result":"#)
        .and_then(|b| b.strip_suffix('}'))
        .unwrap_or_else(|| panic!("unexpected response {}", &line[..line.len().min(80)]));
    let mut live_value: Value = serde_json::from_str(got).unwrap();
    let mut gold: Value = serde_json::from_str(GOLDEN).unwrap();
    // the golden's own text is the serialisation of its value, so equal values are equal bytes; the same holds for the
    // live text
    assert_eq!(serde_json::to_string(&gold).unwrap(), GOLDEN);
    assert_eq!(serde_json::to_string(&live_value).unwrap(), got);
    // ADR 0998 (F-1143): every tool of the golden but the 16 hidden ones listed, once, and no other
    {
        let live_names: Vec<&str> = live_value["tools"]
            .as_array()
            .unwrap()
            .iter()
            .map(|t| t["name"].as_str().unwrap())
            .collect();
        let want: std::collections::BTreeSet<&str> = gold["tools"]
            .as_array()
            .unwrap()
            .iter()
            .map(|t| t["name"].as_str().unwrap())
            .filter(|n| !HIDDEN.contains(n))
            .collect();
        let set: std::collections::BTreeSet<&str> = live_names.iter().copied().collect();
        assert_eq!(
            live_names.len(),
            want.len(),
            "the golden's tools less the 16 hidden ones"
        );
        assert_eq!(set, want, "the live names and the golden's less the 16 hidden ones");
    }
    // ADR 0841 (F-1001): the entries after export_view, each compared with the live entry of its name, then taken off
    // the golden; the blocks below take each off the live list
    {
        let golds = gold["tools"].as_array_mut().unwrap();
        assert_eq!(golds[56]["name"], "export_view");
        let names: Vec<&str> = golds[57..].iter().map(|t| t["name"].as_str().unwrap()).collect();
        // ADR 0998 (F-1143): read from the golden; today's 23 in it, in their order
        let old: Vec<&str> = names.iter().copied().filter(|n| ADDED_0989.contains(n)).collect();
        assert_eq!(old, ADDED_0989);
        // the golden's added tools that the blocks below do not take off
        let new_tools: Vec<String> = names
            .iter()
            .filter(|n| !ADDED_0989.contains(n))
            .map(|n| n.to_string())
            .collect();
        let tools = live_value["tools"].as_array().unwrap();
        let mut last = None;
        for g in &golds[57..] {
            let at = tools
                .iter()
                .position(|t| t["name"] == g["name"])
                .unwrap_or_else(|| panic!("{} is not listed", g["name"]));
            assert!(last.is_none_or(|p| at > p), "{} out of the live order", g["name"]);
            last = Some(at);
            assert_eq!(
                tools[at].to_string(),
                g.to_string(),
                "{} differs from the golden",
                g["name"]
            );
        }
        golds.truncate(57);
        // ADR 0998 (F-1143): a new tool, compared above, taken off the live list
        let tools = live_value["tools"].as_array_mut().unwrap();
        tools.retain(|t| !new_tools.iter().any(|n| t["name"] == n.as_str()));
    }
    // ADR 0823 (F-980): export_view last, taken out; additive, re-recorded with the lead's approval of 2026-11-27
    {
        let tools = live_value["tools"].as_array_mut().unwrap();
        assert_eq!(tools.last().unwrap()["name"], "export_view");
        // ADR 0839 (F-999): compared with the golden's last entry, then taken off both
        let g = gold["tools"].as_array_mut().unwrap().pop().unwrap();
        assert_eq!(g["name"], "export_view");
        let l = tools.pop().unwrap();
        assert_eq!(l.to_string(), g.to_string(), "export_view differs from the golden");
    }
    // ADR 0805 (F-976): show_view (write_files, required `view`) and read_view (read) last, taken out; additive,
    // re-recorded by the lead on 2026-11-26; the rest is the F-848 list below
    {
        let tools = live_value["tools"].as_array_mut().unwrap();
        let n = tools.len();
        assert_eq!(tools[n - 2]["name"], "show_view");
        assert_eq!(tools[n - 1]["name"], "read_view");
        assert_eq!(tools[n - 2]["_meta"]["rcfd/access"], "write_files");
        assert_eq!(tools[n - 1]["_meta"]["rcfd/access"], "read");
        assert_eq!(tools[n - 3]["name"], "empty_trash");
        // ADR 0839 (F-999): compared with the golden's last two entries, then taken off both
        let golds = gold["tools"].as_array_mut().unwrap();
        let m = golds.len();
        for k in 0..2 {
            let (l, g) = (&tools[n - 2 + k], &golds[m - 2 + k]);
            assert_eq!(g["name"], l["name"]);
            assert_eq!(l.to_string(), g.to_string(), "{} differs from the golden", l["name"]);
        }
        golds.truncate(m - 2);
        tools.truncate(n - 2);
    }
    // ADR 0739 (F-848): list_sites right after refine_case_mesh and start_run's property site, taken out; the rest is
    // the list the blocks below take apart
    {
        let tools = live_value["tools"].as_array_mut().unwrap();
        let at = tools
            .iter()
            .position(|t| t["name"] == "list_sites")
            .expect("list_sites listed");
        assert_eq!(tools[at - 1]["name"], "refine_case_mesh");
        assert_eq!(tools[at + 1]["name"], "start_run");
        let l = &tools[at];
        assert_eq!(l["_meta"]["rcfd/access"], "read");
        assert_eq!(l["inputSchema"]["required"], json!([]));
        assert_eq!(l["inputSchema"]["properties"], json!({}));
        assert_eq!(l["inputSchema"]["additionalProperties"], false);
        tools.remove(at);
        let sr = tools.iter_mut().find(|t| t["name"] == "start_run").unwrap();
        let props = sr["inputSchema"]["properties"].as_object_mut().unwrap();
        assert_eq!(props.remove("site").expect("start_run has site")["type"], "string");
    }
    // ADR 1250 (F-1034): start_run's property validation, taken out
    {
        let tools = live_value["tools"].as_array_mut().unwrap();
        let sr = tools.iter_mut().find(|t| t["name"] == "start_run").unwrap();
        let props = sr["inputSchema"]["properties"].as_object_mut().unwrap();
        assert_eq!(
            props.remove("validation").expect("start_run has validation")["type"],
            "boolean"
        );
    }
    // ADR 0736 P1: the six trash tools last, taken out; the rest is the F-828 list
    {
        let tools = live_value["tools"].as_array_mut().unwrap();
        let n = tools.len();
        let names: Vec<&str> = tools[n - 6..].iter().map(|t| t["name"].as_str().unwrap()).collect();
        assert_eq!(
            names,
            [
                "list_trash",
                "trash_run",
                "trash_results",
                "trash_case",
                "restore_trash",
                "empty_trash"
            ]
        );
        assert_eq!(tools[n - 7]["name"], "wait_run");
        let access: Vec<&str> = tools[n - 6..]
            .iter()
            .map(|t| t["_meta"]["rcfd/access"].as_str().unwrap())
            .collect();
        assert_eq!(
            access,
            [
                "read",
                "write_files",
                "write_files",
                "write_files",
                "write_files",
                "delete"
            ]
        );
        let required: Vec<Value> = tools[n - 6..]
            .iter()
            .map(|t| t["inputSchema"]["required"].clone())
            .collect();
        assert_eq!(
            required,
            [
                json!([]),
                json!(["run"]),
                json!(["run", "parts"]),
                json!(["path", "base_hash"]),
                json!(["token"]),
                json!([])
            ]
        );
        for t in &tools[n - 6..] {
            assert_eq!(t["inputSchema"]["additionalProperties"], false, "{}", t["name"]);
            assert_eq!(
                t["annotations"]["destructiveHint"],
                t["name"] == "empty_trash",
                "{}",
                t["name"]
            );
            assert_eq!(
                t["_meta"]["rcfd/needsApproval"],
                t["name"] != "list_trash",
                "{}",
                t["name"]
            );
        }
        for t in &tools[..n - 6] {
            assert_eq!(t["annotations"]["destructiveHint"], false, "{}", t["name"]);
        }
        tools.truncate(n - 6);
    }
    // ADR 0737: the two tools right after set_runner_config and start_run's two properties, taken out
    {
        let tools = live_value["tools"].as_array_mut().unwrap();
        let at = tools
            .iter()
            .position(|t| t["name"] == "case_facts")
            .expect("case_facts listed");
        assert_eq!(tools[at - 1]["name"], "set_runner_config");
        assert_eq!(tools[at + 1]["name"], "refine_case_mesh");
        let (r, w) = (&tools[at], &tools[at + 1]);
        assert_eq!(r["_meta"]["rcfd/access"], "read");
        assert_eq!(r["inputSchema"]["required"], json!(["case"]));
        assert_eq!(w["_meta"]["rcfd/access"], "write_files");
        assert_eq!(w["inputSchema"]["required"], json!(["case", "factor", "base_hash"]));
        for t in [r, w] {
            assert_eq!(t["inputSchema"]["additionalProperties"], false, "{}", t["name"]);
        }
        tools.drain(at..at + 2);
        let sr = tools.iter_mut().find(|t| t["name"] == "start_run").unwrap();
        let props = sr["inputSchema"]["properties"].as_object_mut().unwrap();
        let rt = props.remove("run_time").expect("start_run has run_time");
        assert_eq!(rt["additionalProperties"], false);
        assert_eq!(
            props.remove("dry_run").expect("start_run has dry_run")["type"],
            "boolean"
        );
    }
    // ADR 0738 P4: derive_picture right after render_field, taken out; the rest is the F-828 list
    {
        let tools = live_value["tools"].as_array_mut().unwrap();
        let at = tools
            .iter()
            .position(|t| t["name"] == "derive_picture")
            .expect("derive_picture listed");
        assert_eq!(tools[at - 1]["name"], "render_field");
        let d = &tools[at];
        assert_eq!(d["_meta"]["rcfd/access"], "read");
        assert_eq!(d["inputSchema"]["required"], json!(["run", "kind"]));
        assert_eq!(
            d["inputSchema"]["properties"]["kind"]["enum"],
            json!(["iso", "streamlines", "slice", "cut_surface"])
        );
        assert_eq!(d["inputSchema"]["additionalProperties"], false);
        tools.remove(at);
    }
    // ADR 0734 P3, P4: hash_project_file right after read_project_file and start_run's three properties, taken out;
    // the rest is the F-837 list
    {
        let tools = live_value["tools"].as_array_mut().unwrap();
        let at = tools
            .iter()
            .position(|t| t["name"] == "hash_project_file")
            .expect("hash_project_file listed");
        assert_eq!(tools[at - 1]["name"], "read_project_file");
        let h = &tools[at];
        assert_eq!(h["_meta"]["rcfd/access"], "read");
        assert_eq!(h["inputSchema"]["required"], json!(["path"]));
        assert_eq!(h["inputSchema"]["properties"]["path"]["type"], "string");
        assert_eq!(h["inputSchema"]["additionalProperties"], false);
        tools.remove(at);
        let sr = tools.iter_mut().find(|t| t["name"] == "start_run").unwrap();
        let props = sr["inputSchema"]["properties"].as_object_mut().unwrap();
        for (k, ty) in [
            ("continue_from", "string"),
            ("max_steps", "integer"),
            ("from_run", "string"),
        ] {
            let p = props.remove(k).unwrap_or_else(|| panic!("start_run has no {k}"));
            assert_eq!(p["type"], ty, "{k}");
        }
        assert_eq!(sr["inputSchema"]["required"], json!([]));
    }
    // ADR 0989 (F-1026): list_features right after build_mesh (ADR 0995), read class, taken out (its entry was compared
    // with the golden's above)
    {
        let tools = live_value["tools"].as_array_mut().unwrap();
        let at = tools
            .iter()
            .position(|t| t["name"] == "list_features")
            .expect("list_features listed");
        assert_eq!(tools[at - 1]["name"], "build_mesh");
        assert_eq!(tools[at]["_meta"]["rcfd/access"], "read");
        tools.remove(at);
    }
    // ADR 0988 (F-1088): build_mesh right after import_mesh, write_files class, taken out (its entry was compared with
    // the golden's above)
    {
        let tools = live_value["tools"].as_array_mut().unwrap();
        let at = tools
            .iter()
            .position(|t| t["name"] == "build_mesh")
            .expect("build_mesh listed");
        assert_eq!(tools[at - 1]["name"], "import_mesh");
        assert_eq!(tools[at]["_meta"]["rcfd/access"], "write_files");
        tools.remove(at);
    }
    // ADR 0946 (F-1027): define_region right after inspect_mesh, write_files class, taken out (its entry was compared
    // with the golden's above)
    {
        let tools = live_value["tools"].as_array_mut().unwrap();
        let at = tools
            .iter()
            .position(|t| t["name"] == "define_region")
            .expect("define_region listed");
        assert_eq!(tools[at - 1]["name"], "inspect_mesh");
        assert_eq!(tools[at]["_meta"]["rcfd/access"], "write_files");
        tools.remove(at);
    }
    // ADR 0938 (F-1023): inspect_mesh right after list_meshes, read class, taken out (its entry was compared with the golden's
    // above)
    {
        let tools = live_value["tools"].as_array_mut().unwrap();
        let at = tools
            .iter()
            .position(|t| t["name"] == "inspect_mesh")
            .expect("inspect_mesh listed");
        assert_eq!(tools[at - 1]["name"], "list_meshes");
        assert_eq!(tools[at]["_meta"]["rcfd/access"], "read");
        tools.remove(at);
    }
    // ADR 0733 P3: the two budgets tools right after list_meshes, taken out; the rest is the F-275 list
    {
        let tools = live_value["tools"].as_array_mut().unwrap();
        let at = tools
            .iter()
            .position(|t| t["name"] == "runner_config")
            .expect("runner_config listed");
        assert_eq!(tools[at - 1]["name"], "list_meshes");
        assert_eq!(tools[at + 1]["name"], "set_runner_config");
        let (r, w) = (&tools[at], &tools[at + 1]);
        assert_eq!(r["_meta"]["rcfd/access"], "read");
        assert_eq!(r["inputSchema"]["required"], json!([]));
        assert_eq!(r["inputSchema"]["properties"], json!({}));
        assert_eq!(w["_meta"]["rcfd/access"], "write_files");
        assert_eq!(w["inputSchema"]["required"], json!(["set", "base_hash"]));
        for t in [r, w] {
            assert_eq!(t["inputSchema"]["additionalProperties"], false, "{}", t["name"]);
        }
        tools.drain(at..at + 2);
    }
    let (live_f275, gold) = (
        live_value["tools"].as_array().unwrap(),
        gold["tools"].as_array().unwrap(),
    );
    eprintln!(
        "A2/C-L: {} tools, {} bytes, golden {} tools, {} bytes",
        live_f275.len(),
        got.len(),
        gold.len(),
        GOLDEN.len()
    );
    assert_eq!(gold.len(), 54, "the golden: 33 session tools and 17 project tools");
    // ADR 0195 C5-L: 17 session tools and 23 project tools; the 16 hidden ones put back from the list without --project
    // at their places give the F-273 list
    assert_eq!(live_f275.len(), 44, "17 session tools and 23 project tools");
    let default: Value = serde_json::from_str(DEFAULT).unwrap();
    let session = default["tools"].as_array().unwrap();
    assert_eq!(session.len(), 37);
    for t in live_f275 {
        assert!(
            !HIDDEN.contains(&t["name"].as_str().unwrap()),
            "{} is listed",
            t["name"]
        );
    }
    let mut kept = live_f275.iter();
    let mut live_f273: Vec<Value> = Vec::new();
    for s in session {
        if HIDDEN.contains(&s["name"].as_str().unwrap()) {
            live_f273.push(s.clone());
        } else {
            let k = kept.next().unwrap();
            assert_eq!(k["name"], s["name"], "the kept session tools in their order");
            live_f273.push(k.clone());
        }
    }
    live_f273.extend(kept.cloned());
    // ADR 0195 P7: read_feed's one added property, from_seq
    let rf = live_f273.iter_mut().find(|t| t["name"] == "read_feed").unwrap();
    let fs = rf["inputSchema"]["properties"]
        .as_object_mut()
        .unwrap()
        .remove("from_seq")
        .expect("read_feed has from_seq");
    assert_eq!(
        (fs["type"].clone(), fs["minimum"].clone()),
        (json!("integer"), json!(1))
    );
    // ADR 0196 B (registered edit E2): under --project these two have the class execute; the F-273 list had write_files.
    // ADR 0200 S9 (registered edit E2 there): design_run_operating_map too
    for n in ["design_run_study", "design_evaluate", "design_run_operating_map"] {
        let t = live_f273.iter_mut().find(|t| t["name"] == n).unwrap();
        assert_eq!(t["_meta"]["rcfd/access"], "execute", "{n}");
        t["_meta"]["rcfd/access"] = json!("write_files");
    }
    let live_f273 = &live_f273;
    assert_eq!(live_f273.len(), 60, "33 session tools and 23 project tools");
    // ADR 0188 C-L: read_feed right after list_changes, a read tool with no required argument
    let fp = live_f273
        .iter()
        .position(|t| t["name"] == "read_feed")
        .expect("read_feed listed");
    assert_eq!(live_f273[fp - 1]["name"], "list_changes");
    assert_eq!(live_f273[fp]["_meta"]["rcfd/access"], "read");
    assert_eq!(live_f273[fp]["inputSchema"]["required"], json!([]));
    assert_eq!(live_f273[fp]["inputSchema"]["additionalProperties"], false);
    // the eight tools of J4 gain exactly the property reason, the same in each; the F-272 list is the rest
    let mut reason: Option<Value> = None;
    let mut f272: Vec<Value> = Vec::new();
    for t in live_f273.iter().filter(|t| t["name"] != "read_feed") {
        let mut t = t.clone();
        let n = t["name"].as_str().unwrap().to_string();
        // (a session tool, design_ledger_append, has a reason property of its own: the byte comparison below covers it)
        if REASON_TOOLS.contains(&n.as_str()) {
            let r = t["inputSchema"]["properties"]
                .as_object_mut()
                .unwrap()
                .remove("reason")
                .unwrap_or_else(|| panic!("{n} has no reason"));
            assert_eq!(r["type"], "string", "{n}");
            assert_eq!(r["maxLength"], 500, "{n}");
            assert!(reason.as_ref().is_none_or(|x| *x == r), "{n}: another reason property");
            reason = Some(r);
        }
        f272.push(t);
    }
    let live = &f272;
    assert_eq!(live.len(), 59, "the F-272 list: 33 session tools and 22 project tools");
    let name = |t: &Value| t["name"].as_str().unwrap().to_string();
    // new_case: right after write_note, writes files
    let at = live
        .iter()
        .position(|t| t["name"] == "new_case")
        .expect("new_case listed");
    assert_eq!(live[at - 1]["name"], "write_note");
    assert_eq!(live[at]["_meta"]["rcfd/access"], "write_files");
    assert_eq!(live[at]["inputSchema"]["required"], json!(["name"]));
    // ADR 0187: the four mesh tools right after new_case
    for (k, (n, access, required)) in MESH_TOOLS.iter().enumerate() {
        let t = &live[at + 1 + k];
        assert_eq!(t["name"], *n);
        assert_eq!(t["_meta"]["rcfd/access"], *access, "{n}");
        assert_eq!(t["inputSchema"]["additionalProperties"], false, "{n}");
        assert_eq!(t["inputSchema"]["required"], json!(required), "{n}");
    }
    let mesh = |t: &Value| MESH_TOOLS.iter().any(|m| t["name"] == m.0);
    // every other tool in the golden's order, byte-identical but start_run
    let rest: Vec<&Value> = live.iter().filter(|t| t["name"] != "new_case" && !mesh(t)).collect();
    assert_eq!(
        rest.iter().map(|t| name(t)).collect::<Vec<_>>(),
        gold.iter().map(name).collect::<Vec<_>>()
    );
    for (l, g) in rest.iter().zip(gold) {
        if g["name"] != "start_run" {
            assert_eq!(l.to_string(), g.to_string(), "{} differs from the golden", name(g));
        }
    }
    // start_run: name, description, annotations, _meta and every golden property unchanged; required empty; exactly
    // new_case and store added
    let (l, g) = (
        rest.iter().find(|t| t["name"] == "start_run").unwrap(),
        gold.iter().find(|t| t["name"] == "start_run").unwrap(),
    );
    for k in ["name", "description", "annotations", "_meta"] {
        assert_eq!(l[k].to_string(), g[k].to_string(), "start_run {k}");
    }
    let (lp, gp) = (
        l["inputSchema"]["properties"].as_object().unwrap(),
        g["inputSchema"]["properties"].as_object().unwrap(),
    );
    for (k, v) in gp {
        assert_eq!(lp[k].to_string(), v.to_string(), "start_run property {k}");
    }
    let mut added: Vec<&str> = lp.keys().filter(|k| !gp.contains_key(*k)).map(String::as_str).collect();
    added.sort();
    assert_eq!(added, ["new_case", "store"]);
    assert_eq!(g["inputSchema"]["required"], json!(["case"]));
    assert_eq!(l["inputSchema"]["required"], json!([]));
    for k in ["type", "additionalProperties"] {
        assert_eq!(l["inputSchema"][k], g["inputSchema"][k], "start_run inputSchema {k}");
    }
    assert_eq!(
        l["inputSchema"].as_object().unwrap().len(),
        g["inputSchema"].as_object().unwrap().len()
    );
    // the whole text: the golden with these changes applied is the live text, byte for byte
    let mut want: Vec<Value> = gold.clone();
    let sr = want.iter().position(|t| t["name"] == "start_run").unwrap();
    for k in ["new_case", "store"] {
        want[sr]["inputSchema"]["properties"][k] = lp[k].clone();
    }
    want[sr]["inputSchema"]["required"] = json!([]);
    let wn = want.iter().position(|t| t["name"] == "write_note").unwrap();
    want.insert(wn + 1, live[at].clone());
    for k in 0..MESH_TOOLS.len() {
        want.insert(wn + 2 + k, live[at + 1 + k].clone());
    }
    assert!(
        serde_json::to_string(&json!({"tools": want})).unwrap()
            == serde_json::to_string(&json!({"tools": live})).unwrap(),
        "tools/list with --project, without the F-273 changes, differs from the golden with the registered changes"
    );
}
