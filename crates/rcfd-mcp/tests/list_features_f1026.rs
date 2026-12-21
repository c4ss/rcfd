//! ADR 0989 (F-1026): the project tool `list_features`, the catalogue of the flow and solid features that attach to named
//! regions. L1 a read tool; L2 the features; L3 path, region kinds, mesh needs, variants and validation of each entry; L4
//! paths and enumerations against the schemas through an independent walk of their JSON Schema form; N1 that walk names a
//! wrong catalogue; L5 nothing is written; L6 pages under the budget.

mod common;

use common::*;
use rcfd_api::features::{FeatureRegistry, Off};
use rcfd_mcp::policy::Policy;
use rcfd_mcp::McpServer;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

const ROADMAP: &str = include_str!("../../../docs/roadmap.json");
const BUDGET: usize = 36_000;

fn verdict(ok: bool) -> &'static str {
    if ok {
        "met"
    } else {
        "MISSED"
    }
}

/// Every page of `list_features` with `args`, following `next_offset`: (entries, the text bytes of each page).
fn pages(s: &McpServer, args: Value) -> (Vec<Value>, Vec<usize>) {
    let mut out = Vec::new();
    let mut sizes = Vec::new();
    let mut offset = 0u64;
    loop {
        let mut a = args.clone();
        a["offset"] = json!(offset);
        let r = call(s, "list_features", a);
        sizes.push(result_bytes(&r));
        let v = ok(&r);
        let f = v["features"].as_array().expect("features").clone();
        assert!(!f.is_empty(), "an empty page: {v}");
        out.extend(f);
        match v["next_offset"].as_u64() {
            Some(n) => offset = n,
            None => break,
        }
        assert!(sizes.len() < 1000, "too many pages");
    }
    (out, sizes)
}

/// The JSON Schema form of the schemas of a case kind (independent of the module's walk over `Kind`).
fn json_roots(case: &str) -> Vec<Value> {
    match case {
        "flow" => vec![rcfd_api::schema::case_schema().to_json_schema()],
        "solid" => vec![
            rcfd_api::solid_case::schema().to_json_schema(),
            rcfd_api::solid_case::intermediate_schema().to_json_schema(),
            rcfd_api::solid_case::nonlinear_schema().to_json_schema(),
        ],
        _ => Vec::new(),
    }
}

fn is_named(n: &Value) -> bool {
    n.get("x-rcfd-named-objects") == Some(&json!(true))
}

/// The JSON Schema node at a dotted path; a segment steps into a named collection's item.
fn jnode<'a>(roots: &'a [Value], path: &str) -> Option<&'a Value> {
    let segs: Vec<&str> = path.split('.').collect();
    let root = roots.iter().find(|r| r["properties"].get(segs[0]).is_some())?;
    let mut n = root;
    for seg in segs {
        n = if is_named(n) {
            n.get("additionalProperties")?
        } else {
            n.get("properties")?.get(seg)?
        };
    }
    Some(n)
}

/// The problems of a catalogue against the schemas: every case path, attachment path and variant path resolves, and every
/// variant's values are the schema's `enum` in order.
fn schema_problems(entries: &[Value]) -> Vec<String> {
    let mut out = Vec::new();
    for e in entries {
        let roots = json_roots(e["case"].as_str().unwrap_or(""));
        let name = e["name"].as_str().unwrap_or("?");
        let cp = e["case_path"].as_str().unwrap_or("");
        if jnode(&roots, cp).is_none() {
            out.push(format!("{name}: case path {cp} not in the schema"));
        }
        for a in e["attachments"].as_array().into_iter().flatten() {
            let p = a["path"].as_str().unwrap_or("");
            if jnode(&roots, p).is_none() {
                out.push(format!("{name}: attachment path {p} not in the schema"));
            }
        }
        for v in e["variants"].as_array().into_iter().flatten() {
            let p = v["path"].as_str().unwrap_or("");
            match jnode(&roots, p) {
                None => out.push(format!("{name}: variant path {p} not in the schema")),
                Some(n) if n.get("enum") != Some(&v["values"]) => out.push(format!(
                    "{name}: variant {p} lists {} but the schema's enumeration is {}",
                    v["values"],
                    n.get("enum").unwrap_or(&Value::Null)
                )),
                _ => {}
            }
        }
    }
    out
}

/// The variant paths of a registry feature by ADR 0989 D5, through the independent walk.
fn expected_variant_paths(f: &rcfd_api::features::Feature) -> BTreeSet<String> {
    let roots = json_roots(&f.case);
    let mut out = BTreeSet::new();
    let sw = &f.switch;
    if matches!(sw.off, Off::Value(_)) && jnode(&roots, &sw.path).is_some_and(|n| n.get("enum").is_some()) {
        out.insert(sw.path.clone());
    }
    if let Some((key, _)) = &sw.variant {
        let p = format!("{}.{{name}}.{key}", sw.path);
        if jnode(&roots, &p).is_some_and(|n| n.get("enum").is_some()) {
            out.insert(p);
        }
    }
    for t in &f.settings {
        let Some(n) = jnode(&roots, t) else { continue };
        let (base, item) = if is_named(n) {
            (format!("{t}.{{name}}"), &n["additionalProperties"])
        } else {
            (t.clone(), n)
        };
        for (k, v) in item.get("properties").and_then(Value::as_object).into_iter().flatten() {
            if v.get("enum").is_some() {
                out.insert(format!("{base}.{k}"));
            }
        }
    }
    out
}

fn expected_names(case: Option<&str>) -> Vec<String> {
    let reg = FeatureRegistry::builtin();
    let needs: BTreeSet<&str> = rcfd_api::feature_catalogue::MESH_NEEDS
        .iter()
        .map(|m| m.feature)
        .collect();
    reg.features
        .iter()
        .filter(|f| f.case == "flow" || f.case == "solid")
        .filter(|f| case.is_none_or(|c| f.case == c))
        .filter(|f| !f.attachments.is_empty() || needs.contains(f.name.as_str()))
        .map(|f| f.name.clone())
        .collect()
}

fn names_of(entries: &[Value]) -> Vec<String> {
    entries
        .iter()
        .map(|e| e["name"].as_str().unwrap().to_string())
        .collect()
}

#[test]
#[ignore = "ADR 0989 amendment 2: record of L1 (met in its registered run); define_region_f1027 C9 holds define_region's successor, so list_features moved after import_mesh, checked by L1a"]
fn l1_list_features_is_a_read_tool() {
    let dir = project("l1-list-features");
    let s = server(&dir, Policy::default());
    let list = s.tool_list();
    let tools = list["tools"].as_array().unwrap();
    let at: Vec<usize> = (0..tools.len())
        .filter(|&i| tools[i]["name"] == "list_features")
        .collect();
    let mut rows = Vec::new();
    rows.push(("listed once", at.len() == 1));
    let t = at.first().map(|&i| &tools[i]).cloned().unwrap_or(Value::Null);
    rows.push((
        "right after define_region",
        at.first()
            .is_some_and(|&i| i > 0 && tools[i - 1]["name"] == "define_region"),
    ));
    rows.push(("access read", t["_meta"]["rcfd/access"] == "read"));
    rows.push(("readOnlyHint true", t["annotations"]["readOnlyHint"] == true));
    rows.push(("destructiveHint false", t["annotations"]["destructiveHint"] == false));
    let props: BTreeSet<String> = t["inputSchema"]["properties"]
        .as_object()
        .map(|o| o.keys().cloned().collect())
        .unwrap_or_default();
    rows.push((
        "properties case, offset, limit",
        props == ["case", "offset", "limit"].iter().map(|s| s.to_string()).collect(),
    ));
    rows.push((
        "additionalProperties false",
        t["inputSchema"]["additionalProperties"] == false,
    ));
    let ro = server(&dir, Policy::read_only());
    let r = rpc_call(&ro, "list_features", json!({"limit": 1}));
    rows.push((
        "answered under the read-only policy",
        r.get("error").is_none() && r["result"]["isError"] == false,
    ));
    let n = rows.iter().filter(|r| r.1).count();
    for (what, okk) in &rows {
        println!("L1 {what}: {}", if *okk { "as stated" } else { "NOT AS STATED" });
    }
    let okk = n == rows.len();
    println!("L1: {n} of {} as stated (limit all): {}", rows.len(), verdict(okk));
    assert!(okk);
}

/// L1a (ADR 0989 amendment 2): L1 with list_features right after import_mesh.
#[test]
#[ignore = "ADR 0995: record of L1a (met in ADR 0989's corrected run); build_mesh now stands between import_mesh and list_features, checked by L1b"]
fn l1a_list_features_is_a_read_tool_after_import_mesh() {
    let dir = project("l1a-list-features");
    let s = server(&dir, Policy::default());
    let list = s.tool_list();
    let tools = list["tools"].as_array().unwrap();
    let at: Vec<usize> = (0..tools.len())
        .filter(|&i| tools[i]["name"] == "list_features")
        .collect();
    let mut rows = Vec::new();
    rows.push(("listed once", at.len() == 1));
    let t = at.first().map(|&i| &tools[i]).cloned().unwrap_or(Value::Null);
    rows.push((
        "right after import_mesh, and list_meshes right after it",
        at.first().is_some_and(|&i| {
            i > 0
                && tools[i - 1]["name"] == "import_mesh"
                && tools.get(i + 1).is_some_and(|n| n["name"] == "list_meshes")
        }),
    ));
    rows.push(("access read", t["_meta"]["rcfd/access"] == "read"));
    rows.push(("readOnlyHint true", t["annotations"]["readOnlyHint"] == true));
    rows.push(("destructiveHint false", t["annotations"]["destructiveHint"] == false));
    let props: BTreeSet<String> = t["inputSchema"]["properties"]
        .as_object()
        .map(|o| o.keys().cloned().collect())
        .unwrap_or_default();
    rows.push((
        "properties case, offset, limit",
        props == ["case", "offset", "limit"].iter().map(|s| s.to_string()).collect(),
    ));
    rows.push((
        "additionalProperties false",
        t["inputSchema"]["additionalProperties"] == false,
    ));
    let ro = server(&dir, Policy::read_only());
    let r = rpc_call(&ro, "list_features", json!({"limit": 1}));
    rows.push((
        "answered under the read-only policy",
        r.get("error").is_none() && r["result"]["isError"] == false,
    ));
    let n = rows.iter().filter(|r| r.1).count();
    for (what, okk) in &rows {
        println!("L1a {what}: {}", if *okk { "as stated" } else { "NOT AS STATED" });
    }
    let okk = n == rows.len();
    println!("L1a: {n} of {} as stated (limit all): {}", rows.len(), verdict(okk));
    assert!(okk);
}

/// L1b (ADR 0995): L1a with list_features right after build_mesh.
#[test]
fn l1b_list_features_is_a_read_tool_after_build_mesh() {
    let dir = project("l1b-list-features");
    let s = server(&dir, Policy::default());
    let list = s.tool_list();
    let tools = list["tools"].as_array().unwrap();
    let at: Vec<usize> = (0..tools.len())
        .filter(|&i| tools[i]["name"] == "list_features")
        .collect();
    let mut rows = Vec::new();
    rows.push(("listed once", at.len() == 1));
    let t = at.first().map(|&i| &tools[i]).cloned().unwrap_or(Value::Null);
    rows.push((
        "right after build_mesh, and list_meshes right after it",
        at.first().is_some_and(|&i| {
            i > 0
                && tools[i - 1]["name"] == "build_mesh"
                && tools.get(i + 1).is_some_and(|n| n["name"] == "list_meshes")
        }),
    ));
    rows.push(("access read", t["_meta"]["rcfd/access"] == "read"));
    rows.push(("readOnlyHint true", t["annotations"]["readOnlyHint"] == true));
    rows.push(("destructiveHint false", t["annotations"]["destructiveHint"] == false));
    let props: BTreeSet<String> = t["inputSchema"]["properties"]
        .as_object()
        .map(|o| o.keys().cloned().collect())
        .unwrap_or_default();
    rows.push((
        "properties case, offset, limit",
        props == ["case", "offset", "limit"].iter().map(|s| s.to_string()).collect(),
    ));
    rows.push((
        "additionalProperties false",
        t["inputSchema"]["additionalProperties"] == false,
    ));
    let ro = server(&dir, Policy::read_only());
    let r = rpc_call(&ro, "list_features", json!({"limit": 1}));
    rows.push((
        "answered under the read-only policy",
        r.get("error").is_none() && r["result"]["isError"] == false,
    ));
    let n = rows.iter().filter(|r| r.1).count();
    for (what, okk) in &rows {
        println!("L1b {what}: {}", if *okk { "as stated" } else { "NOT AS STATED" });
    }
    let okk = n == rows.len();
    println!("L1b: {n} of {} as stated (limit all): {}", rows.len(), verdict(okk));
    assert!(okk);
}

#[test]
#[ignore = "ADR 1055: record of L2 (met in ADR 0997's run); list_features now returns every registry feature (F-1114), checked by R1 of list_features_f1114.rs"]
fn l2_the_catalogue_holds_the_region_features() {
    let dir = project("l2-list-features");
    let s = server(&dir, Policy::default());
    let (all, _) = pages(&s, json!({}));
    let got = names_of(&all);
    let want = expected_names(None);
    let equal = got == want;
    println!(
        "L2 {} entries, expected {} from the registry and MESH_NEEDS: equal and in order {equal}",
        got.len(),
        want.len()
    );
    let named = [
        "boundary_conditions",
        "rotating_frame",
        "mrf",
        "actuator_disk",
        "regions",
        "sliding",
        "periodic_x",
        "periodic_y",
        "periodic_z",
    ];
    let have = named.iter().filter(|n| got.iter().any(|g| g == *n)).count();
    println!("L2 named flow features present: {have} of {}", named.len());
    let mut kinds = 0;
    for k in ["node_set", "element_set", "surface_set"] {
        let any = all.iter().any(|e| {
            e["case"] == "solid"
                && e["attachments"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .any(|a| a["region_kinds"].as_array().into_iter().flatten().any(|x| x == k))
        });
        println!("L2 a solid feature attached to {k}: {any}");
        kinds += usize::from(any);
    }
    let mut filters = 0;
    for c in ["flow", "solid"] {
        let (part, _) = pages(&s, json!({"case": c}));
        let okk = part.iter().all(|e| e["case"] == c) && names_of(&part) == expected_names(Some(c));
        println!(
            "L2 case {c}: {} entries, all of that case and as expected: {okk}",
            part.len()
        );
        filters += usize::from(okk);
    }
    let okk = equal && have == named.len() && kinds == 3 && filters == 2;
    println!(
        "L2: sets equal {equal}, {have} of 9 named, {kinds} of 3 region kinds, {filters} of 2 filters (limit equal, 9, 3, 2): {}",
        verdict(okk)
    );
    assert!(okk);
}

#[test]
#[ignore = "ADR 1055: record of L3 (met in ADR 0997's run); list_features now returns every registry feature (F-1114), checked by R2 of list_features_f1114.rs"]
fn l3_each_entry_has_path_kinds_needs_variants_and_status() {
    let dir = project("l3-list-features");
    let s = server(&dir, Policy::default());
    let (all, _) = pages(&s, json!({}));
    let reg = FeatureRegistry::builtin();
    let roadmap: Value = serde_json::from_str(ROADMAP).unwrap();
    let ids: BTreeSet<&str> = roadmap
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|i| i["id"].as_str())
        .collect();
    let mut bad: Vec<String> = Vec::new();
    for e in &all {
        let name = e["name"].as_str().unwrap();
        let Some(f) = reg.feature(name) else {
            bad.push(format!("{name}: not a registry feature"));
            continue;
        };
        let sw = &f.switch;
        let cp = if sw.off == Off::Empty {
            format!("{}.{{name}}", sw.path)
        } else {
            sw.path.clone()
        };
        if e["case_path"] != json!(cp) {
            bad.push(format!("{name}: case_path {} not {cp}", e["case_path"]));
        }
        let off = match &sw.off {
            Off::Absent => json!("absent"),
            Off::Empty => json!("empty"),
            Off::Value(v) => v.clone(),
        };
        let want_sw = json!({
            "path": sw.path, "off": off, "on": sw.on.clone().unwrap_or(Value::Null),
            "variant": sw.variant.as_ref().map_or(Value::Null, |(k, v)| json!({"key": k, "value": v}))
        });
        if e["switch"] != want_sw {
            bad.push(format!("{name}: switch {} not {want_sw}", e["switch"]));
        }
        let want_att: Vec<Value> = f
            .attachments
            .iter()
            .map(|a| json!({"path": a.path, "region_kinds": a.kinds}))
            .collect();
        if e["attachments"] != json!(want_att) {
            bad.push(format!("{name}: attachments differ from the registry's"));
        }
        if e["validation"] != json!({"status": f.status, "items": f.items}) {
            bad.push(format!(
                "{name}: validation {} differs from the registry's",
                e["validation"]
            ));
        }
        let items = e["validation"]["items"].as_array().cloned().unwrap_or_default();
        if items.is_empty() || items.iter().any(|i| !i.as_str().is_some_and(|i| ids.contains(i))) {
            bad.push(format!("{name}: validation items {items:?} empty or not roadmap ids"));
        }
        let needs = e["mesh_needs"].as_array().cloned().unwrap_or_default();
        if e["attachments"].as_array().is_none_or(|a| a.is_empty()) && needs.is_empty() {
            bad.push(format!("{name}: neither a region kind nor a mesh need"));
        }
        let need_text = |s: &str| needs.iter().any(|n| n["need"].as_str().is_some_and(|t| t.contains(s)));
        match name {
            "mrf" => {
                let cond = f
                    .requires
                    .iter()
                    .find(|c| c.id.as_deref() == Some("mr_revolution"))
                    .expect("mr_revolution");
                let okk = needs.iter().any(|n| {
                    json!(format!("$mesh.{}", n["property"].as_str().unwrap_or(""))) == cond.when["path"]
                        && n["limit"].as_f64() == cond.when["value"].as_f64()
                        && n["limit"].as_f64() == Some(1e-6)
                }) && need_text("surface of revolution");
                if !okk {
                    bad.push(format!(
                        "mrf: mesh needs {needs:?} do not state the surface of revolution of mr_revolution"
                    ));
                }
            }
            "sliding" if !need_text("interface pair") => bad.push("sliding: no interface pair".into()),
            "periodic_x" if !need_text("xmin and xmax") => bad.push("periodic_x: no pair".into()),
            "periodic_y" if !need_text("ymin and ymax") => bad.push("periodic_y: no pair".into()),
            "periodic_z" if !need_text("zmin and zmax") => bad.push("periodic_z: no pair".into()),
            "boundary_conditions" => {
                use rcfd_mesh::PatchKind as K;
                let all_kinds: BTreeSet<String> = [
                    K::Generic,
                    K::Wall,
                    K::Inlet,
                    K::Outlet,
                    K::Symmetry,
                    K::Empty,
                    K::Cyclic,
                ]
                .iter()
                .map(|k| serde_json::to_value(k).unwrap().as_str().unwrap().to_lowercase())
                .collect();
                let set = |k: &str| -> BTreeSet<String> {
                    e["patch_kinds"][k]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(|x| x.as_str().map(String::from))
                        .collect()
                };
                let (need, none) = (set("needs_entry"), set("no_entry"));
                let okk = need.len() == 5
                    && none == ["cyclic", "empty"].iter().map(|s| s.to_string()).collect()
                    && need.is_disjoint(&none)
                    && need.union(&none).cloned().collect::<BTreeSet<_>>() == all_kinds;
                if !okk {
                    bad.push(format!(
                        "boundary_conditions: patch kinds {need:?} and {none:?} against {all_kinds:?}"
                    ));
                }
            }
            _ => {}
        }
    }
    for b in &bad {
        println!("L3 {b}");
    }
    let okk = bad.is_empty() && !all.is_empty();
    println!(
        "L3: {} entries, {} not as stated (limit 0): {}",
        all.len(),
        bad.len(),
        verdict(okk)
    );
    assert!(okk);
}

#[test]
fn l4_paths_and_enumerations_equal_the_schemas() {
    let dir = project("l4-list-features");
    let s = server(&dir, Policy::default());
    let (all, _) = pages(&s, json!({}));
    let problems = schema_problems(&all);
    for p in &problems {
        println!("L4 {p}");
    }
    let reg = FeatureRegistry::builtin();
    let mut differ = Vec::new();
    let mut n_variants = 0;
    for e in &all {
        let name = e["name"].as_str().unwrap();
        let got: BTreeSet<String> = e["variants"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|v| v["path"].as_str().unwrap().to_string())
            .collect();
        n_variants += got.len();
        let want = reg.feature(name).map(expected_variant_paths).unwrap_or_default();
        if got != want {
            differ.push(format!("{name}: variants {got:?}, expected {want:?}"));
        }
    }
    for d in &differ {
        println!("L4 {d}");
    }
    let okk = problems.is_empty() && differ.is_empty();
    println!(
        "L4: {} entries, {n_variants} variants, {} schema problems, {} entries whose variant set differs (limit 0 and 0): {}",
        all.len(),
        problems.len(),
        differ.len(),
        verdict(okk)
    );
    assert!(okk);
}

#[test]
fn n1_the_schema_check_fails_on_a_wrong_catalogue() {
    let dir = project("n1-list-features");
    let s = server(&dir, Policy::default());
    let (all, _) = pages(&s, json!({}));
    let base = schema_problems(&all);
    println!("N1 baseline: {} problems", base.len());
    let find = |v: &[Value], name: &str| v.iter().position(|e| e["name"] == name).expect(name);
    let type_at = |e: &Value| {
        e["variants"]
            .as_array()
            .unwrap()
            .iter()
            .position(|v| v["path"] == "sources.{name}.type")
            .expect("sources.{name}.type")
    };
    let mut rows: Vec<(&str, bool, String)> = Vec::new();
    // (a) the last value of sources.{name}.type removed
    let mut a = all.clone();
    let i = find(&a, "mrf");
    let j = type_at(&a[i]);
    a[i]["variants"][j]["values"].as_array_mut().unwrap().pop();
    let p = schema_problems(&a);
    rows.push((
        "a value removed",
        p.len() == 1 && p[0].contains("sources.{name}.type"),
        p.join("; "),
    ));
    // (b) a value swirl added
    let mut b = all.clone();
    b[i]["variants"][j]["values"]
        .as_array_mut()
        .unwrap()
        .push(json!("swirl"));
    let p = schema_problems(&b);
    rows.push((
        "a value added",
        p.len() == 1 && p[0].contains("sources.{name}.type"),
        p.join("; "),
    ));
    // (c) mrf's attachment path made sources.{name}.cell_zones
    let mut c = all.clone();
    c[i]["attachments"][0]["path"] = json!("sources.{name}.cell_zones");
    let p = schema_problems(&c);
    rows.push((
        "attachment path",
        p.len() == 1 && p[0].contains("sources.{name}.cell_zones"),
        p.join("; "),
    ));
    // (d) sliding's case_path made mesh.slidingx
    let mut d = all.clone();
    let k = find(&d, "sliding");
    d[k]["case_path"] = json!("mesh.slidingx");
    let p = schema_problems(&d);
    rows.push((
        "case path",
        p.len() == 1 && p[0].contains("mesh.slidingx"),
        p.join("; "),
    ));
    let n = rows.iter().filter(|r| r.1).count();
    for (what, okk, msg) in &rows {
        println!("N1 {what}: {} ({msg})", if *okk { "named" } else { "NOT NAMED" });
    }
    let okk = base.is_empty() && n == 4;
    println!("N1: {n} of 4 named (limit 4 of 4): {}", verdict(okk));
    assert!(okk);
}

fn snapshot(root: &Path) -> BTreeMap<String, Vec<u8>> {
    fn go(dir: &Path, root: &Path, out: &mut BTreeMap<String, Vec<u8>>) {
        for e in std::fs::read_dir(dir).unwrap() {
            let p = e.unwrap().path();
            if p.is_dir() {
                go(&p, root, out);
            } else {
                let rel = p.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/");
                out.insert(rel, std::fs::read(&p).unwrap());
            }
        }
    }
    let mut out = BTreeMap::new();
    go(root, root, &mut out);
    out
}

#[test]
fn l5_nothing_is_written() {
    let dir = project("l5-list-features");
    let s = server(&dir, Policy::default());
    let before = snapshot(&dir);
    let mut rows: Vec<(&str, bool)> = Vec::new();
    for (what, args) in [
        ("no argument", json!({})),
        ("case flow", json!({"case": "flow"})),
        ("case solid", json!({"case": "solid"})),
        ("offset 5 limit 3", json!({"offset": 5, "limit": 3})),
    ] {
        let r = rpc_call(&s, "list_features", args);
        rows.push((what, r.get("error").is_none() && r["result"]["isError"] == false));
    }
    let r = rpc_call(&s, "list_features", json!({"case": "fluid"}));
    let code = r["error"]["code"]
        .as_i64()
        .or_else(|| r["result"]["structuredContent"]["error"]["code"].as_i64());
    println!("L5 case fluid: {r}");
    rows.push(("case fluid refused with -32602", code == Some(-32602)));
    let after = snapshot(&dir);
    let changed: Vec<&String> = before
        .keys()
        .chain(after.keys())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .filter(|k| before.get(*k) != after.get(*k))
        .collect();
    let n = rows.iter().filter(|r| r.1).count();
    for (what, okk) in &rows {
        println!("L5 {what}: {}", if *okk { "as stated" } else { "NOT AS STATED" });
    }
    println!(
        "L5 files before {}, after {}, changed or added or removed {changed:?}",
        before.len(),
        after.len()
    );
    let okk = n == 5 && changed.is_empty();
    println!(
        "L5: {n} of 5 calls as stated, {} files changed (limit 5 of 5, 0): {}",
        changed.len(),
        verdict(okk)
    );
    assert!(okk);
}

#[test]
fn l6_pages_stay_under_the_budget() {
    let dir = project("l6-list-features");
    let s = server(&dir, Policy::default());
    let (all, sizes) = pages(&s, json!({}));
    let (one, sizes1) = pages(&s, json!({"limit": 1}));
    let largest = sizes.iter().chain(&sizes1).copied().max().unwrap_or(0);
    let same = serde_json::to_string(&all).unwrap() == serde_json::to_string(&one).unwrap();
    println!(
        "L6 default limit: {} pages {sizes:?} bytes; limit 1: {} pages, largest {} bytes; entries equal byte for byte {same}",
        sizes.len(),
        sizes1.len(),
        sizes1.iter().max().unwrap_or(&0)
    );
    let okk = largest < BUDGET && same;
    println!(
        "L6: largest page {largest} bytes (limit under {BUDGET}), equal {same}: {}",
        verdict(okk)
    );
    assert!(okk);
}
