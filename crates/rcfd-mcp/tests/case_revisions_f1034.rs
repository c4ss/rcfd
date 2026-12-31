//! ADR 1250 (F-1034): immutable case revisions bound to their validation, and `start_run` gated on it. R1 every accepted
//! case write keeps its revision; R3 `validate_case`'s result is stored with the revision; R4 `start_run` refuses a
//! revision with an error-level diagnostic and queues nothing; R5 the 11 clean cases start with the base's bytes (ignored:
//! it needs the base programs); R6 a revision leaves only through the trash; R7 the reply field is opt-in. R1b
//! `define_region` keeps its revision; R4b `store: "none"` is gated too (both misses until Addendum 3). Through the `rcfd-mcp`
//! binary with the real runner; needs `rcfd`, `rcfd-runner` and `rcfd-solid-run` next to it (one cargo build profile).

mod common;

use common::*;
use rcfd_mcp::policy::Policy;
use rcfd_project::records::hash_bytes;
use rcfd_project::Project;
use rcfd_workspace::Workspace;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

const SEEDS: [&str; 17] = [
    "b01", "b02", "b03", "b04", "b05", "b06", "b07", "b08", "b09", "b10", "b11", "b12", "c01", "s00", "s01", "s02",
    "s03",
];
const EXAMPLES: [&str; 10] = [
    "channel/kepsilon_channel.toml",
    "sod/sod.toml",
    "rotating_channel/rotating_channel.toml",
    "channel/sst_channel.toml",
    "channel/kepsilon_inlet.toml",
    "packed_bed/packed_bed.toml",
    "channel/profile_inlet.toml",
    "wedge/wedge.toml",
    "axial_fan_cgrid/axial_fan_cgrid.toml",
    "axial_fan_sector/axial_fan_sector.toml",
];

fn verdict(ok: bool) -> &'static str {
    if ok {
        "met"
    } else {
        "MISSED"
    }
}

fn exe(dir: &Path, name: &str) -> PathBuf {
    dir.join(format!("{name}{}", std::env::consts::EXE_SUFFIX))
}

/// Ends the project's runner on drop.
struct Runner(PathBuf, PathBuf);

impl Runner {
    fn of(dir: &Path) -> Runner {
        Runner(dir.to_path_buf(), exe(binaries().parent().unwrap(), "rcfd-runner"))
    }
}

impl Drop for Runner {
    fn drop(&mut self) {
        let _ = rcfd_runner::client::Client::new(&self.0, &self.1).shutdown(Duration::from_secs(10));
    }
}

fn mcp(dir: &Path) -> Mcp {
    let d = dir.to_string_lossy().to_string();
    Mcp::start(&["--project", &d, "--root", &d])
}

/// An empty project.
fn empty(name: &str) -> PathBuf {
    let dir = scratch(name).join("proj");
    Project::create(&dir, name, "test").unwrap();
    dir
}

fn here() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for e in std::fs::read_dir(from).unwrap().flatten() {
        std::fs::copy(e.path(), to.join(e.file_name())).unwrap();
    }
}

fn seed(n: &str) -> String {
    std::fs::read_to_string(here().join(format!("tests/validate_case_corrected_f1032/{n}.toml"))).unwrap()
}

/// The meshes the seeded cases read (as `validate_case_corrected_f1032.rs` sets them up).
fn seed_meshes(dir: &Path) {
    let roles = here().join("../rcfd-io/tests/data/region_roles");
    let meshes = dir.join("meshes");
    copy_dir(&roles.join("rotor_sector"), &meshes.join("rotor_sector"));
    copy_dir(&roles.join("rotor_stator_360"), &meshes.join("rotor_stator_360"));
    copy_dir(&roles.join("rotor_stator_360"), &meshes.join("rotor_stator_pairs"));
    std::fs::copy(
        here().join("tests/validate_case_corrected_f1032/rotor_stator_pairs.boundary"),
        meshes.join("rotor_stator_pairs/boundary"),
    )
    .unwrap();
    for m in ["solid_blade.msh", "cad_export.msh"] {
        std::fs::copy(roles.join(m), meshes.join(m)).unwrap();
    }
}

fn seed_cases(dir: &Path) {
    seed_meshes(dir);
    for n in SEEDS {
        std::fs::write(dir.join(format!("cases/{n}.toml")), seed(n)).unwrap();
    }
}

/// The files of `sub` under `dir` with their bytes.
fn files(dir: &Path, sub: &str) -> BTreeMap<String, Vec<u8>> {
    let mut out = BTreeMap::new();
    let mut stack = vec![dir.join(sub)];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
            let p = e.path();
            if p.is_dir() {
                stack.push(p);
            } else {
                let rel = p.strip_prefix(dir).unwrap().to_string_lossy().replace('\\', "/");
                out.insert(rel, std::fs::read(&p).unwrap());
            }
        }
    }
    out
}

fn revisions(dir: &Path) -> BTreeMap<String, Vec<u8>> {
    files(dir, ".rcfd/revisions")
}

fn revision(dir: &Path, hash: &str) -> PathBuf {
    dir.join(".rcfd/revisions").join(hash.trim_start_matches("fnv64:"))
}

fn journal(dir: &Path) -> Vec<Value> {
    std::fs::read_to_string(dir.join(".rcfd/edits.jsonl"))
        .unwrap_or_default()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

fn run_folders(dir: &Path) -> usize {
    std::fs::read_dir(dir.join("runs")).map_or(0, |rd| rd.count())
}

/// The last accepted write of `rel`: its journal hash names a revision with the file's bytes.
fn kept(dir: &Path, rel: &str) -> bool {
    let line = journal(dir)
        .into_iter()
        .rfind(|l| l["path"] == rel && l["kind"] != "run_submitted")
        .unwrap_or(Value::Null);
    let hash = line["new_hash"]
        .as_str()
        .or(line["hash"].as_str())
        .unwrap_or_default()
        .to_string();
    let bytes = std::fs::read(dir.join(rel)).unwrap();
    let ok = hash == hash_bytes(&bytes) && std::fs::read(revision(dir, &hash)).is_ok_and(|b| b == bytes);
    println!("  {rel} {hash}: {ok}");
    ok
}

fn cancel(m: &mut Mcp, reply: &Value) {
    // a run that has ended already refuses the request; either way it is over
    let _ = m.call("cancel_run", json!({"run": reply["run"]}));
}

/// A recipe step on `cad_export.msh`.
fn step(name: &str) -> Value {
    json!({"kind": "cell_zone", "name": name, "select": {"by": "radius_band", "r_min": 0, "r_max": 0.2}})
}

#[test]
fn r1_every_accepted_write_keeps_its_revision() {
    let dir = empty("f1034-r1");
    let _runner = Runner::of(&dir);
    seed_meshes(&dir);
    let mut m = mcp(&dir);
    let (mut n, mut good) = (0, 0);
    let mut tally = |ok: bool| {
        n += 1;
        good += ok as usize;
    };
    for (name, key, v, ext) in [
        ("ex", "example", json!("sod/sod.toml"), "toml"),
        ("tp", "template", json!("lid_driven_cavity"), "toml"),
        ("tx", "toml", json!(cavity(12, 30)), "toml"),
        (
            "st",
            "settings",
            json!({"mesh": {"generator": "cavity_2d", "nx": 8, "ny": 8}}),
            "json",
        ),
        ("cp", "copy", json!("cases/tx.toml"), "toml"),
    ] {
        let mut a = json!({"name": name});
        a[key] = v;
        ok(&m.call("new_case", a));
        tally(kept(&dir, &format!("cases/{name}.{ext}")));
    }
    let base = |dir: &Path| hash_bytes(&std::fs::read(dir.join("cases/tx.toml")).unwrap());
    for nu in [0.02, 0.03, 0.04] {
        let a = json!({"path": "cases/tx.toml", "base_hash": base(&dir), "set": {"physics.nu": nu}});
        ok(&m.call("edit_case", a));
        tally(kept(&dir, "cases/tx.toml"));
    }
    let r = ok(&m.call("start_run", json!({"new_case": {"name": "sr", "toml": cavity(12, 40)}})));
    cancel(&mut m, &r);
    tally(kept(&dir, "cases/sr.toml"));
    let before = revisions(&dir);
    let stale = m.call(
        "edit_case",
        json!({"path": "cases/tx.toml", "base_hash": "fnv64:0", "set": {"physics.nu": 0.05}}),
    );
    let bad = m.call(
        "define_region",
        json!({"recipe": "meshes/a.recipe.json", "source": "meshes/absent.msh", "step": step("rotor")}),
    );
    ok(&m.call(
        "edit_case",
        json!({"path": "cases/tx.toml", "base_hash": base(&dir), "set": {"physics.nu": 0.06}, "dry_run": true}),
    ));
    let refused = err_code(&stale) == 1200 && bad["isError"] == true;
    let added = revisions(&dir).len() - before.len();
    let met = (n, good) == (9, 9) && refused && added == 0;
    println!(
        "R1: {good} of {n} kept and equal; the refusals refused: {refused}; added by the 3 refused or dry calls: {added}: {}",
        verdict(met)
    );
    assert!(met);
}

#[test]
fn r1b_define_region_keeps_its_revision() {
    let dir = empty("f1034-r1b");
    seed_meshes(&dir);
    let mut m = mcp(&dir);
    let rel = "meshes/a.recipe.json";
    let r = ok(&m.call(
        "define_region",
        json!({"recipe": rel, "source": "meshes/cad_export.msh", "step": step("rotor")}),
    ));
    let mut good = kept(&dir, rel) as usize;
    ok(&m.call(
        "define_region",
        json!({"recipe": rel, "base_hash": r["new_hash"], "step": step("rotor2")}),
    ));
    good += kept(&dir, rel) as usize;
    println!("R1b: {good} of 2 kept and equal: {}", verdict(good == 2));
    assert_eq!(good, 2);
}

#[test]
fn r3_validate_case_result_is_stored_with_its_revision() {
    let dir = empty("f1034-r3");
    seed_meshes(&dir);
    let s = server(&dir, Policy::default());
    let mut good = 0;
    for n in ["c01", "b05"] {
        ok(&call(&s, "new_case", json!({"name": n, "toml": seed(n)})));
        let hash = hash_bytes(seed(n).as_bytes());
        let ro = server(&dir, Policy::read_only());
        let rel = format!("cases/{n}.toml");
        let mut at = revision(&dir, &hash).into_os_string();
        at.push(".validation.json");
        ok(&call(&ro, "validate_case", json!({"case": rel})));
        let none_ro = !Path::new(&at).exists();
        let v = ok(&call(&s, "validate_case", json!({"case": rel})));
        let rec: Value = serde_json::from_slice(&std::fs::read(&at).unwrap_or_default()).unwrap_or(Value::Null);
        let same = rec["revision"] == json!(hash)
            && ["case", "kind", "ok", "counts", "diagnostics"]
                .iter()
                .all(|k| rec[*k] == v[*k]);
        println!(
            "  {n}: stored and equal: {same}; a read-only server stored nothing: {none_ro}; counts {}",
            rec["counts"]
        );
        good += (same && none_ro) as usize;
    }
    let before = revisions(&dir);
    std::fs::write(dir.join("cases/b06.toml"), seed("b06")).unwrap();
    ok(&call(&s, "validate_case", json!({"case": "cases/b06.toml"})));
    let added = revisions(&dir).len() - before.len();
    let met = good == 2 && added == 0;
    println!(
        "R3: {good} of 2; files added for a case that is no revision: {added}: {}",
        verdict(met)
    );
    assert!(met);
}

fn errors_of(v: &Value) -> Vec<(String, String)> {
    v["diagnostics"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|d| d["severity"] == "error")
        .map(|d| (d["code"].to_string(), d["path"].to_string()))
        .collect()
}

#[test]
fn r4_start_run_refuses_a_revision_with_an_error() {
    let dir = empty("f1034-r4");
    let _runner = Runner::of(&dir);
    seed_cases(&dir);
    std::fs::write(dir.join("cases/none.toml"), "this is = [not a case\n").unwrap();
    let mut m = mcp(&dir);
    let (mut n, mut good) = (0, 0);
    for c in SEEDS.iter().copied().chain(["none"]) {
        let rel = format!("cases/{c}.toml");
        let v = ok(&m.call("validate_case", json!({"case": rel})));
        if v["ok"] == true {
            continue;
        }
        n += 1;
        let mut both = true;
        for args in [json!({"case": rel}), json!({"case": rel, "validation": true})] {
            let r = m.call("start_run", args);
            let e = &r["structuredContent"]["error"];
            let same = errors_of(&e["data"]) == errors_of(&v)
                && e["data"]["errors"] == v["counts"]["error"]
                && e["data"]["diagnostics"].as_array().map(Vec::len)
                    == e["data"]["errors"].as_u64().map(|k| k as usize)
                && e["data"]["revision"] == json!(hash_bytes(&std::fs::read(dir.join(&rel)).unwrap()));
            both &= r["isError"] == true && e["code"] == 1003 && same;
        }
        println!("  {c}: {:?}: {}", errors_of(&v), verdict(both));
        good += both as usize;
    }
    let queued = run_folders(&dir) + journal(&dir).iter().filter(|l| l["kind"] == "run_submitted").count();
    let runner =
        rcfd_runner::client::Client::new(&dir, exe(binaries().parent().unwrap(), "rcfd-runner")).runner_running();
    // the negative control: warnings and infos only
    let mut started = 0;
    for c in ["b08", "b09"] {
        let r = m.call("start_run", json!({"case": format!("cases/{c}.toml")}));
        started += (r["isError"] == false) as usize;
        cancel(&mut m, &r["structuredContent"]);
    }
    let met = n == 14 && good == n && queued == 0 && !runner && started == 2;
    println!(
        "R4: {good} of {n} (13 seeded cases and the text that is no document) refused twice with their diagnostics; queued {queued}; a runner: {runner}; b08 and b09 started: {started} of 2: {}",
        verdict(met)
    );
    assert!(met);
}

#[test]
fn r4b_a_text_that_is_no_document_is_refused_with_store_none() {
    let dir = empty("f1034-r4b");
    let _runner = Runner::of(&dir);
    std::fs::write(dir.join("cases/none.toml"), "this is = [not a case\n").unwrap();
    let mut m = mcp(&dir);
    let r = m.call(
        "start_run",
        json!({"case": "cases/none.toml", "store": "none", "validation": true}),
    );
    let queued = run_folders(&dir);
    let met = r["isError"] == true && r["structuredContent"]["error"]["code"] == 1003 && queued == 0;
    println!("R4b: {}; queued {queued}: {}", r["structuredContent"], verdict(met));
    assert!(met);
}

#[test]
#[ignore = "ADR 1250 Addendum 1, a record: missed by its set-up (the trashed case's own item stays in the trash); see r6a"]
fn r6_a_revision_leaves_only_through_the_trash() {
    trash_only("f1034-r6", false);
}

#[test]
fn r6a_a_revision_leaves_only_through_the_trash() {
    trash_only("f1034-r6a", true);
}

/// R6; `own_token` (R6a): only the revision's own item must be gone from the trash, and the case's stays.
/// `trash_revision` is a method of the workspace, not a tool.
fn trash_only(name: &str, own_token: bool) {
    let dir = empty(name);
    let s = server(&dir, Policy::default());
    let made = ok(&call(&s, "new_case", json!({"name": "a", "toml": cavity(12, 30)})));
    let hash = made["hash"].as_str().unwrap().to_string();
    ok(&call(&s, "validate_case", json!({"case": "cases/a.toml"})));
    let before = revisions(&dir);
    ok(&call(
        &s,
        "trash_case",
        json!({"path": "cases/a.toml", "base_hash": hash}),
    ));
    let left = before.len() == 2 && revisions(&dir) == before;
    let ws = Workspace::open(&dir).unwrap();
    let t = ws.trash_revision(&hash, Some("R6".into())).unwrap();
    let gone = revisions(&dir).is_empty();
    let listed = ok(&call(&s, "list_trash", json!({})))["items"]
        .as_array()
        .unwrap()
        .iter()
        .any(|i| i["token"] == t["token"] && i["kind"] == "revision");
    let absent = ws.trash_revision(&hash, None).is_err_and(|e| e.code == 1202);
    ok(&call(&s, "restore_trash", json!({"token": t["token"]})));
    let back = revisions(&dir) == before;
    let t = ws.trash_revision(&hash, None).unwrap();
    // F-1458 (ADR 1596): a client's final deletion waits for the person
    let asked = call(&s, "empty_trash", json!({"tokens": [t["token"]]}));
    assert_eq!(err_code(&asked), 1210, "{asked}");
    let n = asked["structuredContent"]["error"]["data"]["request"]["number"].as_u64();
    rcfd_workspace::person::release(&dir, n.unwrap(), &Default::default()).unwrap();
    ok(&call(&s, "empty_trash", json!({"tokens": [t["token"]]})));
    let trash = files(&dir, ".rcfd/trash");
    let own = trash.keys().any(|k| k.contains(t["token"].as_str().unwrap()));
    let emptied = revisions(&dir).is_empty()
        && if own_token {
            !own && !trash.is_empty()
        } else {
            trash.is_empty()
        };
    let src = std::fs::read_to_string(here().join("../rcfd-workspace/src/revisions.rs")).unwrap();
    let code = src.split("#[cfg(test)]").next().unwrap();
    let calls: usize = ["remove_file", "remove_dir", "remove_dir_all", "rename"]
        .iter()
        .map(|w| code.matches(w).count())
        .sum();
    let met = left && gone && listed && absent && back && emptied && calls == 0;
    println!(
        "R6: left by trash_case {left}; moved with its record {gone}; listed {listed}; a second time 1202 {absent}; restored equal {back}; emptied {emptied}; {calls} removing calls in revisions.rs: {}",
        verdict(met)
    );
    assert!(met);
}

fn keys(v: &Value) -> Vec<String> {
    v.as_object().map(|o| o.keys().cloned().collect()).unwrap_or_default()
}

#[test]
fn r7_the_reply_field_is_opt_in() {
    let dir = project("f1034-r7");
    let _runner = Runner::of(&dir);
    std::fs::copy(
        here().join("../rcfd-api/tests/solid_cases/cantilever_hex8.toml"),
        dir.join("cases/solid.toml"),
    )
    .unwrap();
    let mut m = mcp(&dir);
    let mut good = 0;
    let mut run = Value::Null;
    for rel in ["cases/cavity.toml", "cases/solid.toml"] {
        let mut replies = Vec::new();
        for v in [Value::Null, json!(false), json!(true)] {
            let mut a = json!({"case": rel});
            if !v.is_null() {
                a["validation"] = v;
            }
            let r = ok(&m.call("start_run", a));
            cancel(&mut m, &r);
            replies.push(r);
        }
        run = replies[0]["run"].clone();
        let mut want = keys(&replies[0]);
        let none = !want.contains(&"validation".to_string()) && keys(&replies[1]) == want;
        want.push("validation".into());
        want.sort();
        let hash = hash_bytes(&std::fs::read(dir.join(rel)).unwrap());
        let one = keys(&replies[2]) == want
            && replies[2]["validation"] == json!({"revision": hash, "errors": 0, "warnings": 0});
        println!("  {rel}: {} then {}", replies[0], replies[2]["validation"]);
        good += (none && one) as usize;
    }
    let n = run_folders(&dir);
    let r = m.call("start_run", json!({"from_run": run, "validation": true}));
    let refused = err_code(&r) == -32602 && run_folders(&dir) == n;
    let met = good == 2 && refused;
    println!(
        "R7: {good} of 2 cases opt-in; from_run with validation refused, nothing queued: {refused}: {}",
        verdict(met)
    );
    assert!(met);
}

/// An `rcfd-mcp` of the folder `bin`.
struct Other(Child, BufReader<std::process::ChildStdout>);

impl Other {
    fn start(bin: &Path, dir: &Path) -> Other {
        let mut c = Command::new(exe(bin, "rcfd-mcp"))
            .args(["--project", &dir.to_string_lossy(), "--root", &dir.to_string_lossy()])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()
            .unwrap();
        let out = BufReader::new(c.stdout.take().unwrap());
        Other(c, out)
    }
    fn call(&mut self, tool: &str, args: Value) -> Value {
        let q = json!({"jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": {"name": tool, "arguments": args}});
        writeln!(self.0.stdin.as_mut().unwrap(), "{q}").unwrap();
        let mut line = String::new();
        self.1.read_line(&mut line).unwrap();
        serde_json::from_str::<Value>(&line).unwrap()["result"].clone()
    }
    fn wait(&mut self, run: &Value) -> String {
        let t0 = Instant::now();
        loop {
            let w = ok(&self.call("wait_run", json!({"run": run, "timeout_s": 60})));
            if w["terminal"] == true || t0.elapsed() > Duration::from_secs(300) {
                return w["state"].as_str().unwrap_or_default().to_string();
            }
        }
    }
}

impl Drop for Other {
    fn drop(&mut self) {
        drop(self.0.stdin.take());
        let _ = self.0.wait();
    }
}

fn run_json(dir: &Path, run: &Value) -> (Value, Vec<u8>) {
    let d = dir.join("runs").join(run.as_str().unwrap());
    let mut v: Value = serde_json::from_slice(&std::fs::read(d.join("run.json")).unwrap()).unwrap();
    for k in ["id", "created", "case_source", "case_dir"] {
        v.as_object_mut().unwrap().remove(k);
    }
    (v, std::fs::read(d.join("case.snapshot")).unwrap())
}

fn without(v: &Value, keys: &[&str]) -> Value {
    let mut v = v.clone();
    for k in keys {
        v.as_object_mut().unwrap().remove(*k);
    }
    v
}

#[test]
#[ignore = "ADR 1250 Addendum 1, a record: missed by its set-up (b03's message names the project folder); see r5a"]
fn r5_clean_cases_start_with_the_same_bytes_as_the_base() {
    against_the_base("f1034-r5", false);
}

#[test]
#[ignore = "ADR 1250 R5, a record: needs the programs of the base (Addendum 3: 5c9d1859b) in the folder F1034_BASE_BIN"]
fn r5a_clean_cases_start_with_the_same_bytes_as_the_base() {
    against_the_base("f1034-r5a", true);
}

/// R5; `one_project` (R5a): both programs' `validate_case` is asked about the head's project.
fn against_the_base(name: &str, one_project: bool) {
    let base_bin = PathBuf::from(std::env::var_os("F1034_BASE_BIN").expect("F1034_BASE_BIN"));
    let head_bin = binaries().parent().unwrap().to_path_buf();
    let (bd, hd) = (empty(&format!("{name}-base")), empty(&format!("{name}-head")));
    let _r = (
        Runner(bd.clone(), exe(&base_bin, "rcfd-runner")),
        Runner(hd.clone(), exe(&head_bin, "rcfd-runner")),
    );
    seed_cases(&bd);
    seed_cases(&hd);
    let (mut b, mut h) = (Other::start(&base_bin, &bd), Other::start(&head_bin, &hd));
    let mut cases: Vec<(String, Value)> = EXAMPLES
        .iter()
        .enumerate()
        .map(|(i, e)| (format!("x{i}"), json!({"name": format!("x{i}"), "example": e})))
        .collect();
    cases.push(("lid".into(), json!({"name": "lid", "template": "lid_driven_cavity"})));
    let (mut good, mut sod) = (0, false);
    for (name, new) in &cases {
        let rel = format!("cases/{name}.toml");
        assert_eq!(
            ok(&b.call("new_case", new.clone())),
            ok(&h.call("new_case", new.clone()))
        );
        let rb = ok(&b.call("start_run", json!({"case": rel})));
        let rh = ok(&h.call("start_run", json!({"case": rel})));
        let is_sod = new["example"] == "sod/sod.toml";
        if is_sod {
            let ends = (b.wait(&rb["run"]), h.wait(&rh["run"]));
            let out = |d: &Path, r: &Value| {
                let run = format!("runs/{}", r["run"].as_str().unwrap());
                let mut f = BTreeMap::new();
                for (k, v) in files(d, &run) {
                    let k = k[run.len() + 1..].to_string();
                    if k == "residuals.jsonl" || k.starts_with("fields/") {
                        f.insert(k, v);
                    }
                }
                f
            };
            let (fb, fh) = (out(&bd, &rb), out(&hd, &rh));
            let differ: Vec<&String> = fb.keys().filter(|k| fb.get(*k) != fh.get(*k)).collect();
            sod = ends == ("finished".into(), "finished".into()) && fb.len() > 1 && fb == fh;
            println!("  sod {ends:?}: {} files, differing {differ:?}", fb.len());
        }
        let rv = ok(&h.call("start_run", json!({"case": rel, "validation": true})));
        let _ = b.call("cancel_run", json!({"run": rb["run"]}));
        for r in [&rh, &rv] {
            let _ = h.call("cancel_run", json!({"run": r["run"]}));
        }
        let v = ok(&h.call("validate_case", json!({"case": rel})));
        let hash = hash_bytes(&std::fs::read(hd.join(&rel)).unwrap());
        let reply = without(&rb, &["run"]) == without(&rh, &["run"])
            && without(&rb, &["run"]) == without(&rv, &["run", "validation"])
            && rv["validation"] == json!({"revision": hash, "errors": 0, "warnings": v["counts"]["warning"]});
        let bytes = run_json(&bd, &rb["run"]) == run_json(&hd, &rh["run"])
            && run_json(&bd, &rb["run"]) == run_json(&hd, &rv["run"]);
        println!(
            "  {name} {new}: reply {reply}, run.json and case.snapshot {bytes}; {}",
            rv["validation"]
        );
        good += (reply && bytes) as usize;
    }
    let data = files(&bd, "cases") == files(&hd, "cases");
    let mut bv = Other::start(&base_bin, if one_project { &hd } else { &bd });
    let (mut n, mut same) = (0, 0);
    for c in cases.iter().map(|c| c.0.as_str()).chain(SEEDS) {
        let a = json!({"case": format!("cases/{c}.toml")});
        n += 1;
        same += (bv.call("validate_case", a.clone()) == h.call("validate_case", a)) as usize;
    }
    let met = good == 11 && sod && data && (n, same) == (28, 28);
    println!(
        "R5: {good} of 11 cases equal; sod's results equal: {sod}; files of cases/ equal: {data}; validate_case replies equal {same} of {n}: {}",
        verdict(met)
    );
    assert!(met);
}
