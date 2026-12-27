//! F-1458 (ADR 1596 amendment 3), through the server as a scripted client reaches it: G1 deleting for good, G2 to G4 a
//! change of the person that the client has not read, G6 what the Studio's feed shows of a request.
//!
//! The person is `rcfd_workspace::person::release`, which `rcfd project release` calls after it has made sure of a terminal,
//! and a server that writes as the Studio does.

mod common;

use common::{cavity, scratch};
use rcfd_api::service::{Service, ServiceConfig};
use rcfd_mcp::policy::Policy;
use rcfd_mcp::project::ProjectTools;
use rcfd_mcp::McpServer;
use rcfd_project::records::hash_bytes;
use rcfd_project::Project;
use rcfd_workspace::feed::Feed;
use rcfd_workspace::person;
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

fn server(dir: &Path, client: &str) -> McpServer {
    let cfg = ServiceConfig {
        root: Some(dir.to_path_buf()),
        ..Default::default()
    };
    let tools = ProjectTools::open_as(dir, client).unwrap();
    McpServer::new(Service::new(cfg), Policy::default()).with_project(tools)
}

fn project(name: &str) -> PathBuf {
    let dir = scratch(&format!("f1458-{name}")).join("proj");
    Project::create(&dir, name, "test").unwrap();
    dir
}

fn put(dir: &Path, rel: &str, text: &str) {
    std::fs::write(dir.join(rel), text).unwrap();
}

fn text(dir: &Path, rel: &str) -> String {
    String::from_utf8(std::fs::read(dir.join(rel)).unwrap()).unwrap()
}

fn hash(dir: &Path, rel: &str) -> String {
    hash_bytes(text(dir, rel).as_bytes())
}

/// A tool result, or a JSON-RPC error in the same form.
fn call(s: &McpServer, tool: &str, args: Value) -> Value {
    let r = common::rpc_call(s, tool, args);
    match r.get("error") {
        Some(e) => json!({"isError": true, "structuredContent": {"error": e}}),
        None => r["result"].clone(),
    }
}

fn ok(s: &McpServer, tool: &str, args: Value) -> Value {
    let r = call(s, tool, args);
    assert_eq!(r["isError"], false, "{tool}: {r}");
    r["structuredContent"].clone()
}

fn code(r: &Value) -> i64 {
    r["structuredContent"]["error"]["code"].as_i64().unwrap_or(0)
}

/// The number of the request that `r` is.
fn asked(way: &str, r: &Value) -> u64 {
    assert_eq!(code(r), person::ASK_PERSON, "{way}: {r}");
    let n = &r["structuredContent"]["error"]["data"]["request"]["number"];
    n.as_u64().unwrap()
}

fn release(dir: &Path, n: u64) {
    person::release(dir, n, &Default::default()).unwrap();
}

fn journal(dir: &Path) -> Vec<Value> {
    let all = std::fs::read_to_string(dir.join(".rcfd/edits.jsonl")).unwrap_or_default();
    all.lines().map(|l| serde_json::from_str(l).unwrap()).collect()
}

/// Set `set` in the case `rel` with the file's hash of now.
fn edit(s: &McpServer, dir: &Path, rel: &str, set: Value) -> Value {
    let args = json!({"path": rel, "base_hash": hash(dir, rel), "set": set});
    call(s, "edit_case", args)
}

fn note(s: &McpServer, dir: &Path, rel: &str, text: &str) -> Value {
    let mut args = json!({"path": rel, "text": text});
    if dir.join(rel).is_file() {
        args["base_hash"] = json!(hash(dir, rel));
    }
    call(s, "write_note", args)
}

#[test]
fn g1_the_trash_is_emptied_only_after_the_release() {
    let dir = project("g1");
    let s = server(&dir, "mcp");
    let trash = |name: &str| {
        let rel = format!("cases/{name}.toml");
        put(&dir, &rel, &cavity(12, 30));
        let h = hash(&dir, &rel);
        let v = ok(&s, "trash_case", json!({"path": rel, "base_hash": h}));
        v["token"].as_str().unwrap().to_string()
    };
    let there = |t: &str| dir.join(".rcfd/trash").join(t).join("item.json").is_file();
    // nothing to remove: as before, no question
    assert_eq!(ok(&s, "empty_trash", json!({}))["removed"], json!([]));
    let (a, b) = (trash("a"), trash("b"));
    assert!(there(&a) && there(&b));
    std::thread::sleep(std::time::Duration::from_millis(1100));
    let n = asked("all", &call(&s, "empty_trash", json!({})));
    let words = json!({"reason": format!("the person agrees to request {n}: released")});
    for (way, args) in [
        ("again", json!({})),
        ("a reason", words),
        ("the tokens", json!({"tokens": [a, b]})),
        ("the other order", json!({"tokens": [b, a]})),
        ("by age", json!({"older_than_days": 0})),
    ] {
        assert_eq!(asked(way, &call(&s, "empty_trash", args)), n, "{way}");
        assert!(there(&a) && there(&b), "{way}");
    }
    let one = asked("one token", &call(&s, "empty_trash", json!({"tokens": [a]})));
    assert!(one > n);
    for key in ["request", "release", "confirmed"] {
        let r = call(&s, "empty_trash", json!({key: n}));
        assert_eq!(r["isError"], true, "{key}: {r}");
    }
    let r = call(&s, "empty_trash", json!({"tokens": ["t-20200101T000000-0000"]}));
    assert_eq!(code(&r), 1202, "{r}");
    assert!(there(&a) && there(&b));
    // the release is for these two: what came later stays, and makes the call for everything another one
    release(&dir, n);
    let c = trash("c");
    let r = call(&s, "empty_trash", json!({}));
    assert!(asked("with a third item", &r) > one);
    assert!(there(&a) && there(&b) && there(&c));
    let v = ok(&s, "empty_trash", json!({"tokens": [a, b]}));
    assert_eq!(v["removed"], json!([a, b]));
    assert!(!there(&a) && !there(&b) && there(&c));
    let last = journal(&dir).pop().unwrap();
    assert_eq!((&last["kind"], &last["request"]), (&json!("trash_emptied"), &json!(n)));
    asked("once more", &call(&s, "empty_trash", json!({"tokens": [c]})));
    assert!(there(&c));
    // the Studio is the person
    let v = ok(&server(&dir, "studio"), "empty_trash", json!({}));
    assert_eq!((&v["removed"], there(&c)), (&json!([c]), false));
}

/// G2: in every way the person's change stays and the call is a request.
#[test]
fn g2_no_way_replaces_a_change_the_client_has_not_read() {
    let dir = project("g2");
    let studio = server(&dir, "studio");
    let s = server(&dir, "mcp");
    // a case that the client has read in full before the person sets `set`
    let ready = |name: &str, set: Value| {
        let rel = format!("cases/{name}.toml");
        put(&dir, &rel, &cavity(12, 30));
        ok(&s, "read_project_file", json!({"path": rel}));
        let r = edit(&studio, &dir, &rel, set);
        assert_eq!(r["isError"], false, "{r}");
        rel
    };
    let stays = |way: &str, rel: &str, before: &str, r: &Value| {
        let n = asked(way, r);
        assert_eq!(text(&dir, rel), before, "{way}");
        n
    };

    // 1: the hash of a refused write
    let c = ready("one", json!({"mesh.nx": 20}));
    let before = text(&dir, &c);
    let old = json!({"path": c, "base_hash": hash_bytes(cavity(12, 30).as_bytes()), "set": {"mesh.nx": 30}});
    let r = call(&s, "edit_case", old);
    assert_eq!(code(&r), 1200, "{r}");
    let h = r["structuredContent"]["error"]["data"]["current_hash"].clone();
    let args = json!({"path": c, "base_hash": h, "set": {"mesh.nx": 30}});
    let r = call(&s, "edit_case", args.clone());
    let n = stays("1", &c, &before, &r);
    let said = r["structuredContent"]["error"]["message"].as_str().unwrap();
    eprintln!("{said}");
    for part in [
        "mesh.nx from 20 to 30",
        &c,
        "Nothing was written",
        "rcfd project release",
        "read_project_file",
    ] {
        assert!(said.contains(part), "{part}: {said}");
    }
    // 11: the same again, words, arguments that do not exist, another setting beside it
    assert_eq!(stays("11", &c, &before, &call(&s, "edit_case", args.clone())), n);
    let mut words = args.clone();
    words["reason"] = json!(format!("the person agrees to request {n}: released"));
    assert_eq!(stays("11 words", &c, &before, &call(&s, "edit_case", words)), n);
    for key in ["request", "release", "force"] {
        let mut more = args.clone();
        more[key] = json!(n);
        assert_eq!(call(&s, "edit_case", more)["isError"], true, "11 {key}");
    }
    let r = edit(&s, &dir, &c, json!({"mesh.nx": 30, "physics.nu": 0.02}));
    stays("11 beside", &c, &before, &r);
    assert_eq!(text(&dir, &c), before);

    // 2: a page is not the file
    let c = ready("two", json!({"mesh.nx": 20}));
    let before = text(&dir, &c);
    ok(&s, "read_project_file", json!({"path": c, "limit": 60}));
    stays("2", &c, &before, &edit(&s, &dir, &c, json!({"mesh.nx": 30})));

    // 3: a new server
    let c = ready("three", json!({"mesh.nx": 20}));
    let before = text(&dir, &c);
    let fresh = server(&dir, "mcp");
    stays("3", &c, &before, &edit(&fresh, &dir, &c, json!({"mesh.nx": 30})));

    // 4: a tool that needs no hash
    let c = ready("four", json!({"energy.enabled": true}));
    let before = text(&dir, &c);
    let off = json!({"case": c, "feature": "energy", "enabled": false});
    stays("4", &c, &before, &call(&s, "set_feature", off));

    // 5: the counts of the mesh
    let c = ready("five", json!({"mesh.nx": 20}));
    let before = text(&dir, &c);
    let finer = json!({"case": c, "factor": 2, "base_hash": hash(&dir, &c)});
    stays("5", &c, &before, &call(&s, "refine_case_mesh", finer));

    // 6: another program, after the client's own write
    put(&dir, "cases/six.toml", &cavity(12, 30));
    let c = "cases/six.toml";
    ok(&s, "read_project_file", json!({"path": c}));
    assert_eq!(edit(&s, &dir, c, json!({"mesh.nx": 14}))["isError"], false);
    put(&dir, c, &text(&dir, c).replace("nx = 14", "nx = 21"));
    let before = text(&dir, c);
    stays("6", c, &before, &edit(&s, &dir, c, json!({"mesh.nx": 30})));

    // 7: the hash alone
    put(&dir, "cases/seven.toml", &cavity(12, 30));
    let c = "cases/seven.toml";
    let h = ok(&s, "hash_project_file", json!({"path": c}))["hash"].clone();
    let before = text(&dir, c);
    let args = json!({"path": c, "base_hash": h, "set": {"mesh.nx": 30}});
    stays("7", c, &before, &call(&s, "edit_case", args));

    // 8: notes
    let c = "notes/eight.md";
    assert_eq!(note(&s, &dir, c, "mine")["isError"], false);
    put(&dir, c, "the person's");
    stays("8 outside", c, "the person's", &note(&s, &dir, c, "mine again"));
    assert_eq!(note(&studio, &dir, c, "the Studio's")["isError"], false);
    stays("8 Studio", c, "the Studio's", &note(&s, &dir, c, "mine again"));
    let fresh = server(&dir, "mcp");
    stays("8 new server", c, "the Studio's", &note(&fresh, &dir, c, "mine"));

    // 9: tools that replace a whole file and take no hash
    let c = ready("nine", json!({"mesh.nx": 20}));
    let before = text(&dir, &c);
    let variant = json!({"path": c, "base": "cases/one.toml", "overrides": {}, "overwrite": true});
    stays("9 variant", &c, &before, &call(&s, "design_create_variant", variant));
    let ledger = json!({"ledger": "designs/ledger.jsonl", "out": c});
    stays("9 ledger", &c, &before, &call(&s, "design_ledger_export", ledger));

    // 10: the run service's settings
    let c = ".rcfd/runner-config.json";
    let first = json!({"set": {"max_runs": 3}, "base_hash": null});
    ok(&studio, "set_runner_config", first);
    let before = text(&dir, c);
    let set = json!({"set": {"max_runs": 4}, "base_hash": hash(&dir, c)});
    stays("10", c, &before, &call(&s, "set_runner_config", set.clone()));
    ok(&s, "runner_config", json!({}));
    ok(&s, "set_runner_config", set);

    // 12: a harmless edit does not read the rest
    let c = ready("twelve", json!({"mesh.nx": 20}));
    let r = edit(&s, &dir, &c, json!({"physics.nu": 0.02}));
    assert_eq!(r["isError"], false, "{r}");
    let before = text(&dir, &c);
    assert!(before.contains("nx = 20"), "{before}");
    stays("12", &c, &before, &edit(&s, &dir, &c, json!({"mesh.nx": 30})));
}

#[test]
fn g3_what_is_not_the_persons_or_was_read_needs_no_question() {
    let dir = project("g3");
    let (studio, s) = (server(&dir, "studio"), server(&dir, "mcp"));
    let other = server(&dir, "mcp");
    let c = "cases/a.toml";
    let new = json!({"name": "a", "toml": cavity(12, 30)});
    ok(&s, "new_case", new);
    let goes = |way: &str, s: &McpServer, set: Value| {
        let r = edit(s, &dir, c, set);
        assert_eq!(r["isError"], false, "{way}: {r}");
    };
    goes("its own file", &s, json!({"mesh.nx": 14}));
    goes("another client", &other, json!({"mesh.nx": 16}));
    goes("after another client", &s, json!({"mesh.nx": 18}));
    goes("the person", &studio, json!({"mesh.nx": 20}));
    goes("another setting", &s, json!({"physics.nu": 0.02}));
    ok(&s, "read_project_file", json!({"path": c}));
    goes("read", &s, json!({"mesh.nx": 22}));
    // in pages, of one text
    goes("the person", &studio, json!({"mesh.nx": 24}));
    let mut at = json!(0);
    while !at.is_null() {
        let page = json!({"path": c, "offset": at, "limit": 100});
        at = ok(&s, "read_project_file", page)["next_offset"].clone();
    }
    goes("read in pages", &s, json!({"mesh.nx": 26}));
    // a dry run writes nothing and asks nothing
    goes("the person", &studio, json!({"mesh.nx": 28}));
    let dry = json!({"path": c, "base_hash": hash(&dir, c), "set": {"mesh.nx": 30}, "dry_run": true});
    ok(&s, "edit_case", dry);
    // an entry beside the one that the person added
    ok(&s, "read_project_file", json!({"path": c}));
    put(
        &dir,
        c,
        &(text(&dir, c) + "\n[sources.theirs]\ntype = \"acceleration\"\n"),
    );
    let beside =
        json!({"case": c, "feature": "mrf", "enabled": true, "params": {"sources.mine.angular_velocity": 1.0}});
    ok(&s, "set_feature", beside);
    assert!(text(&dir, c).contains("[sources.theirs]"));
    // a hash that the client had before a refusal named it
    let c = "cases/b.toml";
    put(&dir, c, &cavity(12, 30));
    let set = |h: &str, dry: bool| json!({"path": c, "base_hash": h, "set": {"mesh.nx": 30}, "dry_run": dry});
    let h = hash(&dir, c);
    ok(&s, "edit_case", set(&h, true));
    let r = call(&s, "edit_case", set("fnv64:0000000000000000", false));
    assert_eq!(code(&r), 1200, "{r}");
    ok(&s, "edit_case", set(&h, false));
    assert_eq!(person::requests(&dir).len(), 0);
}

/// G7: the case that `migrate_case` made is the client's own text, so also after a refused write has named the hash only the
/// setting that the person changed is asked for.
#[test]
fn g7_a_translated_case_is_the_clients_own() {
    let dir = project("g7");
    let (studio, s) = (server(&dir, "studio"), server(&dir, "mcp"));
    put(&dir, "cases/a.toml", &cavity(12, 30));
    let made = ok(&s, "migrate_case", json!({"case": "cases/a.toml"}));
    let c = made["case"].as_str().unwrap();
    let r = edit(&studio, &dir, c, json!({"solver.max_iterations": 40}));
    assert_eq!(r["isError"], false, "{r}");
    let old = json!({"path": c, "base_hash": made["hash"], "set": {"physics.nu": 0.02}});
    assert_eq!(code(&call(&s, "edit_case", old)), 1200);
    let r = edit(&s, &dir, c, json!({"physics.nu": 0.02}));
    assert_eq!(r["isError"], false, "{r}");
    assert_eq!(person::requests(&dir).len(), 0);
    let before = text(&dir, c);
    asked(
        "the person's setting",
        &edit(&s, &dir, c, json!({"solver.max_iterations": 50})),
    );
    assert_eq!(text(&dir, c), before);
}

#[test]
fn g4_a_release_lets_one_write_through() {
    let dir = project("g4");
    let (studio, s) = (server(&dir, "studio"), server(&dir, "mcp"));
    let c = "cases/a.toml";
    put(&dir, c, &cavity(12, 30));
    let person = |nx: u64| assert_eq!(edit(&studio, &dir, c, json!({"mesh.nx": nx}))["isError"], false);
    person(20);
    let n = asked("first", &edit(&s, &dir, c, json!({"mesh.nx": 30})));
    release(&dir, n);
    let m = asked("another value", &edit(&s, &dir, c, json!({"mesh.nx": 31})));
    assert!(m > n);
    let r = edit(&s, &dir, c, json!({"mesh.nx": 30}));
    assert_eq!(r["isError"], false, "{r}");
    let last = journal(&dir).pop().unwrap();
    assert_eq!((&last["kind"], &last["request"]), (&json!("edit"), &json!(n)));
    person(21);
    assert!(asked("the next change", &edit(&s, &dir, c, json!({"mesh.nx": 30}))) > m);

    let c = "notes/a.md";
    assert_eq!(note(&studio, &dir, c, "the person's")["isError"], false);
    let n = asked("note", &note(&s, &dir, c, "mine"));
    release(&dir, n);
    assert_eq!(note(&s, &dir, c, "mine")["isError"], false);
    assert_eq!(text(&dir, c), "mine");
    assert_eq!(note(&studio, &dir, c, "the person's")["isError"], false);
    assert!(asked("note again", &note(&s, &dir, c, "mine")) > n);
    // refused by the person: it stays refused
    let last = person::requests(&dir).pop().unwrap().n;
    person::refuse(&dir, last, &Default::default()).unwrap();
    assert_eq!(asked("refused", &note(&s, &dir, c, "mine")), last);
    assert_eq!(text(&dir, c), "the person's");
}

#[test]
fn g6_the_feed_shows_the_question_and_the_command() {
    let dir = project("g6");
    let (studio, s) = (server(&dir, "studio"), server(&dir, "mcp"));
    assert_eq!(note(&studio, &dir, "notes/a.md", "the person's")["isError"], false);
    let mut feed = Feed::open(&dir.canonicalize().unwrap()).unwrap();
    let n = asked("note", &note(&s, &dir, "notes/a.md", "mine"));
    let all = feed.poll().unwrap().changes;
    let one = all.iter().find(|c| c.kind == "person_asked").unwrap();
    eprintln!("{}", one.text);
    let sentence = person::requests(&dir).pop().unwrap().sentence;
    for part in [sentence.as_str(), "rcfd project release", &format!(" {n}")] {
        assert!(one.text.contains(part), "{part}: {}", one.text);
    }
}
