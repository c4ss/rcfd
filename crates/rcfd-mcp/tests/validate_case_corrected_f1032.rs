//! ADR 1018 (F-1032): ADR 1007's checks of the project tool `validate_case`, re-run with corrected seeds (rule 13).
//! V1 a read tool; V2 the resolved spec and its sources; V3 the existing checks coded and located; V4 a missing region with the valid names and the nearest three; V5 regions no
//! feature names, dimension mismatches and pairs that do not overlap; V6 the seeded broken cases of the evaluation set;
//! V7 the shipped examples against `rcfd validate`; V8 the F-240 mesh context gains the region names only; V9 nothing is
//! written; V10 pages under the budget; U1 the edit distance and the nearest three of known pairs. Every case is called
//! once (the calls are made once and shared by the tests).

mod common;

use common::*;
use rcfd_api::case::Case;
use rcfd_api::solid_case::SolidCase;
use rcfd_mcp::policy::Policy;
use rcfd_mcp::McpServer;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

const BUDGET: usize = 36_000;
const SEEDED: [&str; 15] = [
    "b01", "b02", "b03", "b04", "b05", "b06", "b07", "b08", "b09", "b10", "b11", "b12", "s01", "s02", "s03",
];
const CLEAN: [&str; 2] = ["c01", "s00"];

/// The expected (code, path) of each seeded case (ADR 1007, "The seeded broken cases", with ADR 1018's corrected seeds).
const EXPECTED: [(&str, &str, &str); 18] = [
    ("b01", "VC100", "solver.algoritm"),
    ("b02", "VC101", "initial.velocity"),
    ("b03", "VC110", "mesh.file"),
    ("b04", "VC120", "boundaries.hub"),
    ("b04", "VC200", "boundaries.hubb"),
    ("b05", "VC200", "sources.spin.cell_zone"),
    ("b06", "VC220", "sources.spin.cell_zone"),
    ("b07", "VC220", "boundaries.rotor"),
    ("b08", "SV201", "decomposition.method"),
    ("b09", "SV105", "solver.tolerance_u"),
    ("b10", "VC230", "mesh"),
    ("b10", "VC210", "mesh"),
    ("b11", "VC200", "boundaries.entity_2_9"),
    ("b12", "VC200", "regions.r1.cell_zone"),
    ("s01", "VC200", "materials.steel.element_set"),
    ("s01", "VS110", "materials.steel.element_set"),
    ("s02", "VC200", "constraints.fix.set"),
    ("s03", "VC220", "constraints.fix.set"),
];

fn verdict(ok: bool) -> &'static str {
    if ok {
        "met"
    } else {
        "MISSED"
    }
}

fn here() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn copy_dir(from: &Path, to: &Path, skip: &[&str]) {
    std::fs::create_dir_all(to).unwrap();
    for e in std::fs::read_dir(from).unwrap().flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        if skip.contains(&name.as_str()) {
            continue;
        }
        let p = e.path();
        if p.is_dir() {
            copy_dir(&p, &to.join(&name), &[]);
        } else {
            std::fs::copy(&p, to.join(&name)).unwrap();
        }
    }
}

/// Every file under `dir` with its bytes.
fn snapshot(dir: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut out = BTreeMap::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).unwrap().flatten() {
            let p = e.path();
            if p.is_dir() {
                stack.push(p);
            } else {
                out.insert(p.clone(), std::fs::read(&p).unwrap());
            }
        }
    }
    out
}

/// One case as the tool answered it: every page followed.
#[derive(Debug, Clone)]
struct Answer {
    name: String,
    file: PathBuf,
    first: Value,
    spec: Vec<Value>,
    sizes: Vec<usize>,
}

impl Answer {
    fn diags(&self) -> Vec<Value> {
        self.first["diagnostics"].as_array().cloned().unwrap_or_default()
    }
    fn has(&self, code: &str, path: &str) -> bool {
        self.diags().iter().any(|d| d["code"] == code && d["path"] == path)
    }
}

fn fetch(s: &McpServer, name: &str, rel: &str, file: &Path, limit: Option<u64>) -> Answer {
    let mut spec = Vec::new();
    let mut sizes = Vec::new();
    let mut first = Value::Null;
    let mut offset = 0u64;
    loop {
        let mut a = json!({"case": rel, "offset": offset});
        if let Some(l) = limit {
            a["limit"] = json!(l);
        }
        let r = call(s, "validate_case", a);
        sizes.push(result_bytes(&r));
        let v = ok(&r);
        spec.extend(v["spec"].as_array().cloned().unwrap_or_default());
        if first.is_null() {
            first = v.clone();
        }
        match v["next_offset"].as_u64() {
            Some(n) => offset = n,
            None => break,
        }
        assert!(sizes.len() < 10_000, "too many pages");
    }
    Answer {
        name: name.to_string(),
        file: file.to_path_buf(),
        first,
        spec,
        sizes,
    }
}

/// The calls of the run, made once.
struct Run {
    project: PathBuf,
    answers: Vec<Answer>,
    examples: Vec<(Answer, i32, String)>,
    c01_limit50: Answer,
    written: (usize, usize, usize),
    refused: Value,
}

fn run() -> &'static Run {
    static RUN: OnceLock<Run> = OnceLock::new();
    RUN.get_or_init(|| {
        let dir = scratch("f1032c").join("proj");
        rcfd_workspace::project::Project::create(&dir, "f1032c", "test").unwrap();
        let roles = here().join("../rcfd-io/tests/data/region_roles");
        let meshes = dir.join("meshes");
        std::fs::create_dir_all(&meshes).unwrap();
        for m in ["rotor_sector", "rotor_stator_360"] {
            copy_dir(&roles.join(m), &meshes.join(m), &[]);
        }
        copy_dir(&roles.join("rotor_stator_360"), &meshes.join("rotor_stator_pairs"), &[]);
        std::fs::copy(
            here().join("tests/validate_case_corrected_f1032/rotor_stator_pairs.boundary"),
            meshes.join("rotor_stator_pairs/boundary"),
        )
        .unwrap();
        for m in ["solid_blade.msh", "cad_export.msh"] {
            std::fs::copy(roles.join(m), meshes.join(m)).unwrap();
        }
        for n in CLEAN.iter().chain(SEEDED.iter()) {
            std::fs::copy(
                here().join(format!("tests/validate_case_corrected_f1032/{n}.toml")),
                dir.join(format!("cases/{n}.toml")),
            )
            .unwrap();
        }
        let before = snapshot(&dir);
        let s = server(&dir, Policy::default());
        let mut answers = Vec::new();
        for n in CLEAN.iter().chain(SEEDED.iter()) {
            let rel = format!("cases/{n}.toml");
            answers.push(fetch(&s, n, &rel, &dir.join(&rel), None));
        }
        let c01_limit50 = fetch(&s, "c01", "cases/c01.toml", &dir.join("cases/c01.toml"), Some(50));
        let refused = rpc_call(&s, "validate_case", json!({"case": "../x.toml"}));
        drop(s);
        let after = snapshot(&dir);
        let changed = before
            .iter()
            .filter(|(p, b)| after.get(*p).is_some_and(|a| a != *b))
            .count();
        let removed = before.keys().filter(|p| !after.contains_key(*p)).count();
        let added = after.keys().filter(|p| !before.contains_key(*p)).count();
        // the shipped examples, each project copied without its runs
        let rcfd = binaries().with_file_name(format!("rcfd{}", std::env::consts::EXE_SUFFIX));
        let mut examples = Vec::new();
        let ex_root = here().join("../../example-projects");
        let mut projects: Vec<PathBuf> = std::fs::read_dir(&ex_root)
            .unwrap()
            .flatten()
            .map(|e| e.path())
            .filter(|p| p.join("rcfd-project.json").is_file())
            .collect();
        projects.sort();
        for p in projects {
            let pname = p.file_name().unwrap().to_string_lossy().into_owned();
            let copy = scratch(&format!("f1032c-ex-{pname}")).join("proj");
            copy_dir(&p, &copy, &["runs"]);
            std::fs::create_dir_all(copy.join("runs")).unwrap();
            let s = server(&copy, Policy::default());
            let mut cases: Vec<PathBuf> = std::fs::read_dir(copy.join("cases"))
                .unwrap()
                .flatten()
                .map(|e| e.path())
                .filter(|c| c.extension().is_some_and(|x| x == "toml" || x == "json"))
                .collect();
            cases.sort();
            for c in cases {
                let rel = format!("cases/{}", c.file_name().unwrap().to_string_lossy());
                let a = fetch(&s, &format!("{pname}/{rel}"), &rel, &c, None);
                let o = std::process::Command::new(&rcfd)
                    .arg("validate")
                    .arg(&c)
                    .current_dir(&copy)
                    .output()
                    .expect("rcfd validate runs");
                examples.push((
                    a,
                    o.status.code().unwrap_or(-1),
                    String::from_utf8_lossy(&o.stderr).into_owned(),
                ));
            }
        }
        Run {
            project: dir,
            answers,
            examples,
            c01_limit50,
            written: (changed, added, removed),
            refused,
        }
    })
}

fn answer(name: &str) -> &'static Answer {
    run().answers.iter().find(|a| a.name == name).expect(name)
}

/// Every answer of the run: the seeded and clean cases and the examples.
fn all_answers() -> Vec<&'static Answer> {
    let r = run();
    r.answers.iter().chain(r.examples.iter().map(|(a, _, _)| a)).collect()
}

fn same(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Number(x), Value::Number(y)) => x.as_f64() == y.as_f64(),
        (Value::Array(x), Value::Array(y)) => x.len() == y.len() && x.iter().zip(y).all(|(p, q)| same(p, q)),
        _ => a == b,
    }
}

/// The test's own walk: leaves (non-objects and empty objects) with dotted paths.
fn flatten(v: &Value, prefix: &str, out: &mut BTreeMap<String, Value>) {
    match v {
        Value::Object(o) if !o.is_empty() => {
            for (k, x) in o {
                let p = if prefix.is_empty() {
                    k.clone()
                } else {
                    format!("{prefix}.{k}")
                };
                flatten(x, &p, out);
            }
        }
        other => {
            out.insert(prefix.to_string(), other.clone());
        }
    }
}

/// The schema default of a path.
type DefaultOf = Box<dyn Fn(&str) -> Option<Value>>;

/// The resolved tree of a case file and the schema default of a path, loaded by the test.
fn resolved(a: &Answer) -> Option<(BTreeMap<String, Value>, DefaultOf)> {
    let mut leaves = BTreeMap::new();
    if a.first["kind"] == "solid" {
        let c = SolidCase::load(&a.file).ok()?;
        flatten(&c.tree.to_json(), "", &mut leaves);
        Some((
            leaves,
            Box::new(move |p| c.tree.schema_at(p).ok().map(|s| s.default_value())),
        ))
    } else {
        let c = load_flow(&a.file)?;
        flatten(&c.tree().to_json(), "", &mut leaves);
        Some((
            leaves,
            Box::new(move |p| c.tree().schema_at(p).ok().map(|s| s.default_value())),
        ))
    }
}

/// A flow case loaded by the test: `Case::load`, or where its semantic gate refuses the case, the schema read of
/// `read_flow` (ADR 1018 R1; the test crate has no TOML parser).
fn load_flow(file: &Path) -> Option<Case> {
    Case::load(file).ok().or_else(|| {
        let text = std::fs::read_to_string(file).ok()?;
        let json = file.extension().is_some_and(|x| x == "json");
        rcfd_api::validate_case::read_flow(&text, json, file.parent()?, None).ok()
    })
}

fn flow_mesh(a: &Answer) -> Option<(Case, rcfd_mesh::mesh::Mesh)> {
    if a.first["kind"] != "flow" {
        return None;
    }
    let c = load_flow(&a.file)?;
    let m = rcfd_api::sim::build_mesh(&c).ok()?;
    Some((c, m))
}

/// The test's own Levenshtein distance.
fn lev(a: &str, b: &str) -> usize {
    let (a, b): (Vec<u8>, Vec<u8>) = (a.bytes().collect(), b.bytes().collect());
    let mut d = vec![vec![0usize; b.len() + 1]; a.len() + 1];
    for (i, row) in d.iter_mut().enumerate() {
        row[0] = i;
    }
    for j in 0..=b.len() {
        d[0][j] = j;
    }
    for i in 1..=a.len() {
        for j in 1..=b.len() {
            let c = if a[i - 1] == b[j - 1] { 0 } else { 1 };
            d[i][j] = (d[i - 1][j] + 1).min(d[i][j - 1] + 1).min(d[i - 1][j - 1] + c);
        }
    }
    d[a.len()][b.len()]
}

/// V1: listed once right after case_facts and right before refine_case_mesh, a read tool, answered read-only.
#[test]
fn v1_validate_case_is_a_read_tool() {
    let dir = project("f1032cv1");
    let s = server(&dir, Policy::default());
    let list = s.tool_list();
    let tools = list["tools"].as_array().unwrap();
    let at: Vec<usize> = (0..tools.len())
        .filter(|&i| tools[i]["name"] == "validate_case")
        .collect();
    let i = at.first().copied().unwrap_or(0);
    let t = &tools[i];
    let place = at.len() == 1
        && i > 0
        && i + 1 < tools.len()
        && tools[i - 1]["name"] == "case_facts"
        && tools[i + 1]["name"] == "refine_case_mesh";
    let props: BTreeSet<&str> = t["inputSchema"]["properties"]
        .as_object()
        .map(|o| o.keys().map(String::as_str).collect())
        .unwrap_or_default();
    let class = t["_meta"]["rcfd/access"] == "read"
        && t["annotations"]["readOnlyHint"] == true
        && t["annotations"]["destructiveHint"] == false
        && props == BTreeSet::from(["case", "offset", "limit"])
        && t["inputSchema"]["required"] == json!(["case"])
        && t["inputSchema"]["additionalProperties"] == false;
    std::fs::copy(
        here().join("tests/validate_case_corrected_f1032/c01.toml"),
        dir.join("cases/c01.toml"),
    )
    .unwrap();
    let ro = server(&dir, Policy::read_only());
    let r = rpc_call(&ro, "validate_case", json!({"case": "cases/c01.toml"}));
    let answered = r.get("error").is_none() && r["result"]["isError"] == false;
    println!(
        "V1: listed {} time(s) at {i}, after {} and before {}: {}; access {}, readOnlyHint {}, destructiveHint {}, properties {props:?}, required {}, additionalProperties {}: {}; read-only server answers: {}",
        at.len(),
        tools[i.saturating_sub(1)]["name"],
        tools[(i + 1).min(tools.len() - 1)]["name"],
        verdict(place),
        t["_meta"]["rcfd/access"],
        t["annotations"]["readOnlyHint"],
        t["annotations"]["destructiveHint"],
        t["inputSchema"]["required"],
        t["inputSchema"]["additionalProperties"],
        verdict(class),
        verdict(answered)
    );
    println!("validate_case entry (for the lead's additive golden edit): {t}");
    assert!(place && class && answered);
}

/// V2: every spec entry tagged, the paths the resolved tree's leaves, defaults the schema's; c01 and s00 by hand.
#[test]
fn v2_the_spec_tags_every_value() {
    let mut bad: Vec<String> = Vec::new();
    let mut counted = 0;
    let mut checked = 0;
    for a in all_answers() {
        if a.name == "b01" {
            continue;
        }
        checked += 1;
        let Some((leaves, default_of)) = resolved(a) else {
            bad.push(format!("{}: the test could not load the case", a.name));
            continue;
        };
        let mut seen = BTreeSet::new();
        for e in &a.spec {
            counted += 1;
            let p = e["path"].as_str().unwrap_or_default().to_string();
            let src = e["source"].as_str().unwrap_or_default();
            if !["file", "default", "derived"].contains(&src) {
                bad.push(format!("{}: {p} source {src:?}", a.name));
            }
            if !seen.insert(p.clone()) {
                bad.push(format!("{}: {p} twice", a.name));
            }
            match leaves.get(&p) {
                Some(v) if same(v, &e["value"]) => {}
                _ => bad.push(format!(
                    "{}: {p} not a leaf of the resolved tree or another value",
                    a.name
                )),
            }
            if src == "default" && !default_of(&p).is_some_and(|d| same(&d, &e["value"])) {
                bad.push(format!("{}: {p} tagged default but not the schema's default", a.name));
            }
        }
        let missing: Vec<&String> = leaves.keys().filter(|k| !seen.contains(*k)).collect();
        if !missing.is_empty() {
            bad.push(format!("{}: leaves missing from the spec: {missing:?}", a.name));
        }
    }
    let by_hand: [(&str, &[&str], &[&str]); 2] = [
        (
            "c01",
            &[
                "mesh.source",
                "mesh.file",
                "physics.nu",
                "boundaries.hub.velocity",
                "boundaries.rotor_interface.velocity",
                "boundaries.stator_interface.velocity",
                "boundaries.casing.velocity",
                "boundaries.inlet.velocity",
                "boundaries.inlet.velocity_value",
                "boundaries.outlet.velocity",
                "boundaries.outlet.pressure",
            ],
            &[],
        ),
        (
            "s00",
            &[
                "mesh.source",
                "mesh.file",
                "materials.steel.youngs_modulus",
                "materials.steel.poisson_ratio",
                "materials.steel.density",
                "materials.steel.element_set",
                "constraints.root.set",
                "constraints.root.components",
                "loads.p.kind",
                "loads.p.set",
                "loads.p.traction",
                "output.vtu",
                "output.report",
            ],
            &["materials.steel.youngs_modulus"],
        ),
    ];
    for (n, written, derived) in by_hand {
        let a = answer(n);
        let got: BTreeSet<&str> = a
            .spec
            .iter()
            .filter(|e| e["source"] != "default")
            .map(|e| e["path"].as_str().unwrap())
            .collect();
        let got_derived: BTreeSet<&str> = a
            .spec
            .iter()
            .filter(|e| e["source"] == "derived")
            .map(|e| e["path"].as_str().unwrap())
            .collect();
        let want: BTreeSet<&str> = written.iter().copied().collect();
        let want_derived: BTreeSet<&str> = derived.iter().copied().collect();
        println!("V2 {n}: file or derived {got:?}; derived {got_derived:?}");
        if got != want {
            bad.push(format!("{n}: file or derived {got:?}, written {want:?}"));
        }
        if got_derived != want_derived {
            bad.push(format!("{n}: derived {got_derived:?}, expected {want_derived:?}"));
        }
    }
    println!(
        "V2: {checked} cases, {counted} spec entries; entries not as stated: {} {:?}: {}",
        bad.len(),
        bad.iter().take(20).collect::<Vec<_>>(),
        verdict(bad.is_empty())
    );
    assert!(bad.is_empty());
}

/// V3: the existing checks' codes at their paths, every diagnostic well formed, the rules as check_case gives them.
#[test]
fn v3_existing_checks_are_coded_and_located() {
    let want = [
        ("b01", "VC100", "solver.algoritm"),
        ("b02", "VC101", "initial.velocity"),
        ("b03", "VC110", "mesh.file"),
        ("b04", "VC120", "boundaries.hub"),
        ("b08", "SV201", "decomposition.method"),
        ("b09", "SV105", "solver.tolerance_u"),
        ("s01", "VS110", "materials.steel.element_set"),
    ];
    let mut found = 0;
    for (n, code, path) in want {
        let a = answer(n);
        let hit = a.has(code, path);
        println!("V3 {n}: {code} at {path}: {}", verdict(hit));
        if !hit {
            println!("   diagnostics of {n}: {}", Value::Array(a.diags()));
        }
        found += usize::from(hit);
    }
    let mut malformed = Vec::new();
    let mut rule_diffs = Vec::new();
    let mut with_mesh = 0;
    for a in all_answers() {
        for d in a.diags() {
            let good = d["code"].as_str().is_some_and(|s| !s.is_empty())
                && ["error", "warning", "info"].contains(&d["severity"].as_str().unwrap_or_default())
                && d["path"].is_string()
                && (d["region"].is_string() || d["region"].is_null())
                && d["message"].as_str().is_some_and(|s| !s.is_empty())
                && d["suggestion"].as_str().is_some_and(|s| !s.is_empty());
            if !good {
                malformed.push(format!("{}: {d}", a.name));
            }
        }
        if let Some((case, mesh)) = flow_mesh(a) {
            with_mesh += 1;
            let q = rcfd_mesh::quality::check_mesh(&mesh);
            let expected: Vec<Value> = rcfd_api::rules::check_case(&case, Some(&rcfd_api::rules::mesh_context(&q)))
                .iter()
                .map(|r| json!([r.id, r.severity.name(), r.path, r.message]))
                .collect();
            let got: Vec<Value> = a
                .diags()
                .iter()
                .filter(|d| {
                    d["code"]
                        .as_str()
                        .is_some_and(|c| c.starts_with("SV") || c.starts_with("MT"))
                })
                .map(|d| json!([d["code"], d["severity"], d["path"], d["message"]]))
                .collect();
            if got != expected {
                rule_diffs.push(format!("{}: tool {got:?} check_case {expected:?}", a.name));
            }
        }
    }
    println!(
        "V3: {found} of {} codes at their paths: {}; malformed diagnostics {} {malformed:?}: {}; rule diagnostics of {with_mesh} cases with a mesh differing from check_case: {} {rule_diffs:?}: {}",
        want.len(),
        verdict(found == want.len()),
        malformed.len(),
        verdict(malformed.is_empty()),
        rule_diffs.len(),
        verdict(rule_diffs.is_empty())
    );
    assert!(found == want.len() && malformed.is_empty() && rule_diffs.is_empty());
}

/// V4: the VC200's valid names and nearest three against the test's own reading and edit distance.
#[test]
fn v4_a_missing_region_lists_valid_and_nearest_names() {
    let cases = [
        ("b04", "boundaries.hubb", "patch"),
        ("b05", "sources.spin.cell_zone", "cell_zone"),
        ("b11", "boundaries.entity_2_9", "patch"),
        ("b12", "regions.r1.cell_zone", "cell_zone"),
        ("s02", "constraints.fix.set", "node_set"),
    ];
    let mut met_n = 0;
    for (n, path, kind) in cases {
        let a = answer(n);
        let d = a
            .diags()
            .into_iter()
            .find(|d| d["code"] == "VC200" && d["path"] == path);
        let valid: Option<Vec<String>> = if kind == "node_set" {
            SolidCase::load(&answer("s00").file)
                .ok()
                .and_then(|c| c.build().ok())
                .map(|s| {
                    let mut v: Vec<String> = s.model.mesh().node_set_names().map(String::from).collect();
                    v.sort();
                    v
                })
        } else {
            flow_mesh(a).map(|(_, m)| match kind {
                "patch" => m.patches().iter().map(|p| p.name.clone()).collect(),
                _ => m.cell_zones().iter().map(|z| z.name.clone()).collect(),
            })
        };
        let ok_case = match (&d, &valid) {
            (Some(d), Some(valid)) => {
                let name = d["region"].as_str().unwrap_or_default();
                let mut by: Vec<(usize, &String)> = valid.iter().map(|v| (lev(name, v), v)).collect();
                by.sort();
                let near: Vec<&String> = by.iter().take(3).map(|(_, v)| *v).collect();
                let got_valid: Vec<String> = serde_json::from_value(d["valid"].clone()).unwrap_or_default();
                let mut gv = got_valid.clone();
                let mut wv = valid.clone();
                if kind == "node_set" {
                    gv.sort();
                    wv.sort();
                }
                let near_ok = d["nearest"] == json!(near);
                let extra = n != "b11" || d["nearest"] == json!(["entity_2_1", "entity_2_2", "entity_2_3"]);
                println!(
                    "V4 {n}: '{name}' valid {got_valid:?} (test {valid:?}) nearest {} (test {near:?})",
                    d["nearest"]
                );
                gv == wv && near_ok && extra && d["valid_total"] == json!(valid.len())
            }
            _ => {
                println!("V4 {n}: VC200 at {path}: {:?}; test names {valid:?}", d.is_some());
                false
            }
        };
        println!("V4 {n}: {}", verdict(ok_case));
        met_n += usize::from(ok_case);
    }
    println!("V4: {met_n} of {}: {}", cases.len(), verdict(met_n == cases.len()));
    assert_eq!(met_n, cases.len());
}

/// V5: VC230 for the non-overlapping pair only, VC210 for c01's zones, no region fault in c01, VC220 in b06, b07, s03.
#[test]
fn v5_unassigned_regions_dimension_mismatches_and_pairs() {
    let b10 = answer("b10");
    let pairs: Vec<Value> = b10.diags().into_iter().filter(|d| d["code"] == "VC230").collect();
    let hub = pairs
        .iter()
        .any(|d| d["region"] == "hub" || d["region"] == "rotor_interface");
    let io = pairs.iter().any(|d| d["region"] == "inlet" || d["region"] == "outlet");
    println!("V5 b10: VC230 {pairs:?}");
    let c01 = answer("c01");
    let zones: BTreeSet<String> = c01
        .diags()
        .iter()
        .filter(|d| d["code"] == "VC210")
        .filter_map(|d| d["region"].as_str().map(String::from))
        .collect();
    let faults: Vec<Value> = c01
        .diags()
        .into_iter()
        .filter(|d| ["VC200", "VC220", "VC230"].contains(&d["code"].as_str().unwrap_or_default()))
        .collect();
    let mism = [
        ("b06", "sources.spin.cell_zone"),
        ("b07", "boundaries.rotor"),
        ("s03", "constraints.fix.set"),
    ];
    let mism_ok = mism.iter().filter(|(n, p)| answer(n).has("VC220", p)).count();
    let ok_all = hub && !io && zones.contains("rotor") && zones.contains("stator") && faults.is_empty() && mism_ok == 3;
    println!(
        "V5: b10 VC230 for hub/rotor_interface {hub}, for inlet/outlet {io}; c01 VC210 regions {zones:?}, c01 VC200/VC220/VC230 {faults:?}; VC220 in {mism_ok} of 3: {}",
        verdict(ok_all)
    );
    assert!(ok_all);
}

/// V6: every expected (code, path) of the seeded cases.
#[test]
fn v6_seeded_broken_cases_raise_their_codes_at_their_paths() {
    let mut hit = 0;
    for (n, code, path) in EXPECTED {
        let h = answer(n).has(code, path);
        println!("V6 {n}: {code} at {path}: {}", verdict(h));
        hit += usize::from(h);
    }
    let cases: BTreeSet<&str> = EXPECTED.iter().map(|e| e.0).collect();
    println!(
        "V6: {hit} of {} pairs over {} seeded cases: {}",
        EXPECTED.len(),
        cases.len(),
        verdict(hit == EXPECTED.len() && cases.len() >= 10)
    );
    assert!(hit == EXPECTED.len() && cases.len() >= 10);
}

/// V7: the shipped examples' error-level diagnostics are all raised by `rcfd validate`.
#[test]
fn v7_shipped_examples_raise_no_error_rcfd_validate_does_not() {
    let r = run();
    let mut extra = Vec::new();
    for (a, code, stderr) in &r.examples {
        let errors: Vec<Value> = a.diags().into_iter().filter(|d| d["severity"] == "error").collect();
        let counts = &a.first["counts"];
        println!(
            "V7 {}: rcfd validate exit {code}; tool counts {counts}; errors {}",
            a.name,
            errors.len()
        );
        for e in errors {
            let m = e["message"].as_str().unwrap_or_default();
            if *code == 0 || !stderr.contains(m) {
                extra.push(format!("{}: {} {}", a.name, e["code"], m));
            }
        }
    }
    println!(
        "V7: {} examples; errors not raised by rcfd validate: {} {extra:?}: {}",
        r.examples.len(),
        extra.len(),
        verdict(extra.is_empty())
    );
    assert!(r.examples.len() == 13 && extra.is_empty());
}

/// V8: the new context is the old one with `regions` added, and the rules give the same diagnostics on both.
#[test]
fn v8_the_mesh_context_gains_region_names_only() {
    let mut diffs = Vec::new();
    let mut n = 0;
    for a in all_answers() {
        let Some((case, mesh)) = flow_mesh(a) else { continue };
        n += 1;
        let q = rcfd_mesh::quality::check_mesh(&mesh);
        let old = rcfd_api::rules::mesh_context(&q);
        let new = rcfd_api::rules::mesh_context_regions(&q, &mesh);
        let mut stripped = new.clone();
        let regions = stripped.as_object_mut().and_then(|o| o.remove("regions"));
        let names = json!({
            "patches": mesh.patches().iter().map(|p| p.name.clone()).collect::<Vec<_>>(),
            "cell_zones": mesh.cell_zones().iter().map(|z| z.name.clone()).collect::<Vec<_>>(),
            "face_zones": mesh.face_zones().iter().map(|z| z.name.clone()).collect::<Vec<_>>(),
        });
        if old.get("regions").is_some() || stripped != old || regions != Some(names) {
            diffs.push(format!("{}: context", a.name));
        }
        let settings = case.tree().to_json();
        let set = rcfd_api::rules::RuleSet::builtin();
        let (d_old, d_new) = (
            rcfd_api::rules::to_json(&set.evaluate(&settings, Some(&old))),
            rcfd_api::rules::to_json(&set.evaluate(&settings, Some(&new))),
        );
        if d_old != d_new {
            diffs.push(format!("{}: rules {d_old} against {d_new}", a.name));
        }
    }
    println!(
        "V8: {n} cases with a mesh; differences {} {diffs:?}: {}",
        diffs.len(),
        verdict(diffs.is_empty())
    );
    assert!(n > 0 && diffs.is_empty());
}

/// V9: the project's files are unchanged by every call, the refused one included.
#[test]
fn v9_nothing_is_written() {
    let r = run();
    let refused = r.refused.get("error").is_some() || r.refused["result"]["isError"] == true;
    let (changed, added, removed) = r.written;
    println!(
        "V9: in {}: {} calls; files changed {changed}, added {added}, removed {removed}; the refused call refused: {refused}: {}",
        r.project.display(),
        r.answers.iter().map(|a| a.sizes.len()).sum::<usize>() + r.c01_limit50.sizes.len() + 1,
        verdict(changed == 0 && added == 0 && removed == 0 && refused)
    );
    assert!(changed == 0 && added == 0 && removed == 0 && refused);
}

/// V10: every page under the budget; c01's pages of limit 50 give the default pages' spec.
#[test]
fn v10_pages_stay_under_the_budget() {
    let r = run();
    let largest = all_answers()
        .iter()
        .flat_map(|a| a.sizes.iter().copied())
        .chain(r.c01_limit50.sizes.iter().copied())
        .max()
        .unwrap_or(0);
    let c01 = answer("c01");
    let equal = c01.spec == r.c01_limit50.spec;
    println!(
        "V10: largest page {largest} bytes (limit {BUDGET}); c01 {} entries in {} default pages and {} pages of 50, equal: {equal}: {}",
        c01.spec.len(),
        c01.sizes.len(),
        r.c01_limit50.sizes.len(),
        verdict(largest < BUDGET && equal)
    );
    assert!(largest < BUDGET && equal);
}

/// U1: the edit distance of known pairs and the nearest three of `hubb` (ADR 1018, the arithmetic beforehand).
#[test]
fn u1_edit_distance_of_known_pairs() {
    use rcfd_api::validate_case::{edit_distance, nearest};
    let d = [
        edit_distance("kitten", "sitting"),
        edit_distance("", "abc"),
        edit_distance("hub", "hub"),
    ];
    let names: Vec<String> = ["hub", "rotor_interface", "inlet", "outlet", "casing"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    let near = nearest("hubb", &names);
    let ok_all = d == [3, 3, 0] && near == ["hub", "inlet", "outlet"];
    println!(
        "U1: distances {d:?} (3, 3, 0); nearest of hubb {near:?} (hub, inlet, outlet): {}",
        verdict(ok_all)
    );
    assert!(ok_all);
}
