//! ADR 1275 (F-1075): `list_features` gives the motion kinds and DOFs, each connector type with its parameters, and each
//! technique with the motions it takes and the regions it needs. E1 paths, enumerations, types, defaults and texts against
//! the schema through an independent walk of its JSON Schema form; E2 every field of the two tables is listed; N1 E1 names
//! each wrong path and enumeration; K1 the listed motions against the load checks of the techniques; K2 the listed
//! parameters against the load check of the tables; K3 the needed regions; V1 status, items and the registry's fields; P1
//! the pages that hold the new keys; P2 pages under the budget.

mod common;

use common::*;
use rcfd_api::case::Case;
use rcfd_mcp::policy::Policy;
use rcfd_mcp::McpServer;
use serde_json::{json, Value};
use std::collections::BTreeSet;

const ROADMAP: &str = include_str!("../../../docs/roadmap.json");
const BUDGET: usize = 36_000;
const KEYS: [&str; 3] = ["motions", "connectors", "techniques"];

fn verdict(ok: bool) -> &'static str {
    if ok {
        "met"
    } else {
        "MISSED"
    }
}

/// Prints `bad` and the verdict of a check whose limit is 0 problems.
fn conclude(id: &str, what: &str, bad: &[String]) {
    for b in bad {
        println!("{id} {b}");
    }
    println!(
        "{id}: {what}, {} problems (limit 0): {}",
        bad.len(),
        verdict(bad.is_empty())
    );
    assert!(bad.is_empty(), "{id}");
}

/// Every page of `list_features` with `args`, following `next_offset`, with its text bytes.
fn pages(s: &McpServer, args: &Value) -> Vec<(Value, usize)> {
    let mut out = Vec::new();
    let mut offset = 0u64;
    for _ in 0..1000 {
        let mut a = args.clone();
        a["offset"] = json!(offset);
        let r = call(s, "list_features", a);
        let v = ok(&r);
        let next = v["next_offset"].as_u64();
        out.push((v, result_bytes(&r)));
        match next {
            Some(n) => offset = n,
            None => return out,
        }
    }
    panic!("too many pages");
}

fn new_server(name: &str) -> McpServer {
    server(&project(name), Policy::default())
}

/// The three new keys of the first page.
fn reply(name: &str) -> Value {
    let v = ok(&call(&new_server(name), "list_features", json!({"limit": 1})));
    json!({"motions": v["motions"], "connectors": v["connectors"], "techniques": v["techniques"]})
}

fn list<'a>(v: &'a Value) -> &'a [Value] {
    v.as_array().map_or(&[], Vec::as_slice)
}

fn text(v: &Value) -> &str {
    v.as_str().unwrap_or("")
}

fn flow_schema() -> Value {
    rcfd_api::schema::case_schema().to_json_schema()
}

/// The JSON Schema node at a dotted path; a segment steps into a named collection's item.
fn jnode<'a>(root: &'a Value, path: &str) -> Option<&'a Value> {
    let mut n = root;
    for seg in path.split('.') {
        n = if n.get("x-rcfd-named-objects") == Some(&json!(true)) {
            n.get("additionalProperties")?
        } else {
            n.get("properties")?.get(seg)?
        };
    }
    Some(n)
}

/// JSON pointers of every path string of the reply: the values of `path`, `case_path` and `motion_path`, and `not_with`.
fn path_pointers(v: &Value, at: &str, out: &mut Vec<String>) {
    match v {
        Value::Object(m) => {
            for (k, x) in m {
                let p = format!("{at}/{k}");
                if ["path", "case_path", "motion_path"].contains(&k.as_str()) {
                    out.push(p);
                } else if k == "not_with" {
                    out.extend((0..list(x).len()).map(|i| format!("{p}/{i}")));
                } else if k != "default" {
                    path_pointers(x, &p, out);
                }
            }
        }
        Value::Array(a) => {
            for (i, x) in a.iter().enumerate() {
                path_pointers(x, &format!("{at}/{i}"), out);
            }
        }
        _ => {}
    }
}

/// JSON pointers of every parameter of the reply.
fn parameter_pointers(r: &Value) -> Vec<String> {
    let mut out = Vec::new();
    for (table, by) in [("motions", "kinds"), ("connectors", "types")] {
        let mut lists = vec![format!("/{table}/parameters")];
        lists.extend((0..list(&r[table][by]).len()).map(|i| format!("/{table}/{by}/{i}/parameters")));
        for l in lists {
            let n = r.pointer(&l).map_or(0, |v| list(v).len());
            out.extend((0..n).map(|i| format!("{l}/{i}")));
        }
    }
    out
}

/// E1: the problems of a reply against the schema.
fn schema_problems(r: &Value) -> Vec<String> {
    let schema = flow_schema();
    let mut bad = Vec::new();
    let mut paths = Vec::new();
    path_pointers(r, "", &mut paths);
    for at in paths {
        let p = text(r.pointer(&at).unwrap());
        if p.is_empty() || jnode(&schema, p).is_none() {
            bad.push(format!("{at}: path {p} not in the schema"));
        }
    }
    for at in parameter_pointers(r) {
        let p = r.pointer(&at).unwrap();
        let Some(n) = jnode(&schema, text(&p["path"])) else {
            continue;
        };
        let null = Value::Null;
        if p.get("values") != n.get("enum") {
            bad.push(format!(
                "{at}: {} lists {} but the schema's enumeration is {}",
                p["path"],
                p["values"],
                n.get("enum").unwrap_or(&null)
            ));
        }
        // a list has no default in the JSON Schema form: it is empty
        let default = n.get("default").cloned().unwrap_or(json!([]));
        let doc = n.get("description").cloned().unwrap_or(json!(""));
        if p["type"] != n["type"] || p["default"] != default || p["doc"] != doc {
            bad.push(format!(
                "{at}: type, default or doc of {} differ from the schema's",
                p["path"]
            ));
        }
    }
    for (table, by, key) in [("motions", "kinds", "kind"), ("connectors", "types", "type")] {
        let got: Vec<&Value> = list(&r[table][by]).iter().map(|e| &e[key]).collect();
        let want = &jnode(&schema, &format!("{table}.{{name}}.{key}")).unwrap()["enum"];
        if json!(got) != *want {
            bad.push(format!("/{table}/{by}: {got:?} but the schema's enumeration is {want}"));
        }
    }
    bad
}

#[test]
fn e1_paths_and_enumerations_equal_the_schema() {
    let r = reply("e1-f1075");
    let mut paths = Vec::new();
    path_pointers(&r, "", &mut paths);
    let params = parameter_pointers(&r);
    let enums = params.iter().filter(|p| r.pointer(p).unwrap().get("values").is_some());
    let what = format!(
        "{} paths, {} parameters, {} enumerations, {} kinds, {} types",
        paths.len(),
        params.len(),
        enums.count(),
        list(&r["motions"]["kinds"]).len(),
        list(&r["connectors"]["types"]).len()
    );
    let mut bad = schema_problems(&r);
    if paths.is_empty() || params.is_empty() {
        bad.push("an empty reply".into());
    }
    conclude("E1", &what, &bad);
}

/// The paths of a parameter list.
fn paths_of(v: &Value) -> Vec<String> {
    list(v).iter().map(|p| text(&p["path"]).to_string()).collect()
}

/// The leaf paths of a schema node (an object is its fields).
fn leaves(n: &Value, at: &str, out: &mut Vec<String>) {
    match n.get("properties").and_then(Value::as_object) {
        Some(m) => m.iter().for_each(|(k, x)| leaves(x, &format!("{at}.{k}"), out)),
        None => out.push(at.to_string()),
    }
}

#[test]
fn e2_every_field_of_the_tables_is_listed() {
    let r = reply("e2-f1075");
    let schema = flow_schema();
    let (mut bad, mut n) = (Vec::new(), 0);
    for (table, by) in [("motions", "kinds"), ("connectors", "types")] {
        let item = format!("{table}.{{name}}");
        let mut want = Vec::new();
        leaves(jnode(&schema, &item).unwrap(), &item, &mut want);
        n += want.len();
        let common = paths_of(&r[table]["parameters"]);
        let mut listed: BTreeSet<String> = common.iter().cloned().collect();
        for e in list(&r[table][by]) {
            let mut all = common.clone();
            all.extend(paths_of(&e["parameters"]));
            let set: BTreeSet<String> = all.iter().cloned().collect();
            if set.len() != all.len() {
                bad.push(format!("{table}: a parameter twice in {all:?}"));
            }
            listed.extend(set);
        }
        bad.extend(
            want.iter()
                .filter(|w| !listed.contains(*w))
                .map(|w| format!("{w} not listed")),
        );
    }
    conclude("E2", &format!("{n} fields of the two tables"), &bad);
}

#[test]
fn n1_a_wrong_path_or_enumeration_is_named() {
    let r = reply("n1-f1075");
    let mut bad: Vec<String> = schema_problems(&r).iter().map(|p| format!("unchanged: {p}")).collect();
    let (mut n_paths, mut n_enums) = (0, 0);
    let mut paths = Vec::new();
    path_pointers(&r, "", &mut paths);
    for at in paths {
        let mut c = r.clone();
        let v = c.pointer_mut(&at).unwrap();
        // the last letter of the last segment that is a key of the schema
        let p = text(v).to_string();
        let wrong = match p.strip_suffix(".{name}") {
            Some(table) => format!("{table}x.{{name}}"),
            None => format!("{}~", &p[..p.len() - 1]),
        };
        *v = json!(wrong);
        n_paths += 1;
        if !schema_problems(&c)
            .iter()
            .any(|q| q.contains(&at) && q.contains(&wrong))
        {
            bad.push(format!("{at}: {wrong} not named"));
        }
    }
    let mut change = |at: String, f: &dyn Fn(&mut Vec<Value>)| {
        let mut c = r.clone();
        f(c.pointer_mut(&at).unwrap().as_array_mut().unwrap());
        n_enums += 1;
        let owner = at.strip_suffix("/values").unwrap_or(&at);
        if !schema_problems(&c).iter().any(|q| q.starts_with(&format!("{owner}: "))) {
            bad.push(format!("{at}: the change is not named"));
        }
    };
    for p in parameter_pointers(&r) {
        if r.pointer(&p).unwrap().get("values").is_some() {
            change(format!("{p}/values"), &|v| {
                v.pop();
            });
            change(format!("{p}/values"), &|v| v.push(json!("swirl")));
        }
    }
    for at in ["/motions/kinds", "/connectors/types"] {
        change(at.into(), &|v| {
            v.pop();
        });
    }
    if n_paths == 0 || n_enums <= 2 {
        bad.push("nothing to change".into());
    }
    conclude(
        "N1",
        &format!("{n_paths} wrong paths and {n_enums} wrong enumerations"),
        &bad,
    );
}

// ---- the load checks ----

/// The refusals of a case text as (path, message).
fn refusals(text: &str) -> Vec<(String, String)> {
    match Case::parse_toml(text) {
        Ok(_) => Vec::new(),
        Err(d) => d.into_iter().map(|d| (d.path, d.message)).collect(),
    }
}

const SLIDING: &str = r#"[mesh]
generator = "annulus_3d_cylindrical_interface"
nx = 24
ny = 2
nz = 1
nx_right = 20
ny_right = 2
nz_right = 1
r_in = 1.0
r_interface = 1.5
r_out = 2.0
lz = 0.1
[mesh.sliding]
motion = "m"
[physics]
nu = 1.0
[boundaries.inner]
velocity = "fixed"
[boundaries.outer]
velocity = "fixed"
[boundaries.zmin]
velocity = "symmetry"
[boundaries.zmax]
velocity = "symmetry"
[solver]
algorithm = "piso"
dt = 0.005
end_time = 1.0
"#;

const DYNAMIC: &str = r#"[mesh]
generator = "box_3d"
nx = 4
ny = 2
nz = 2
[physics]
nu = 0.01
[boundaries.xmin]
velocity = "fixed"
[boundaries.xmax]
velocity = "zero_gradient"
pressure = "fixed"
[boundaries.ymin]
velocity = "zero_gradient"
[boundaries.ymax]
velocity = "zero_gradient"
[boundaries.zmin]
velocity = "zero_gradient"
[boundaries.zmax]
velocity = "zero_gradient"
[solver]
algorithm = "piso"
dt = 0.01
end_time = 1.0
[dynamic_mesh]
enabled = true
moving_patches = ["xmin"]
fixed_patches = ["xmax"]
deformation = "smoothing"
region_motion = "m"
"#;

const FRAME: &str = r#"[mesh]
generator = "annulus_3d"
nx = 24
ny = 4
nz = 1
r_in = 1.0
r_out = 2.0
lz = 0.1
[physics]
nu = 1.0
[boundaries.inner]
velocity = "fixed"
[boundaries.outer]
velocity = "fixed"
[boundaries.zmin]
velocity = "symmetry"
[boundaries.zmax]
velocity = "symmetry"
[solver]
algorithm = "pimple"
dt = 0.005
end_time = 1.0
[sources.frame]
type = "rotating_frame"
motion = "m"
"#;

/// The case text of a technique and the region its motion names.
fn base(technique: &str) -> (&'static str, &'static str) {
    match technique {
        "sliding" => (SLIDING, "rotor"),
        "dynamic_mesh" => (DYNAMIC, ""),
        "rotating_frame" => (FRAME, ""),
        t => panic!("no case for the technique {t}"),
    }
}

/// The motion `m`.
fn motion(kind: &str, dof: &str, region: &str) -> String {
    let own = match kind {
        "prescribed" => "angular_velocity = 0.5\n",
        "solved" => "inertia = 2.0\n",
        _ => "",
    };
    format!("[motions.m]\nkind = \"{kind}\"\ndofs = [\"{dof}\"]\nregion = \"{region}\"\naxis = [0.0, 0.0, 1.0]\n{own}")
}

#[test]
fn k1_the_listed_motions_are_those_the_techniques_accept() {
    let r = reply("k1-f1075");
    let (mut bad, mut n) = (Vec::new(), 0);
    let names: Vec<&str> = list(&r["techniques"]).iter().map(|t| text(&t["name"])).collect();
    if names != ["sliding", "dynamic_mesh", "rotating_frame"] {
        bad.push(format!("the techniques are {names:?}"));
    }
    let dofs: Vec<&str> = list(&r["motions"]["dofs"]).iter().map(|d| text(&d["dof"])).collect();
    for t in list(&r["techniques"]) {
        let (case, region) = base(text(&t["name"]));
        for kind in list(&r["motions"]["kinds"]).iter().map(|k| text(&k["kind"])) {
            for dof in &dofs {
                n += 1;
                let listed = list(&t["motions"])
                    .iter()
                    .any(|m| m["kind"] == kind && list(&m["dofs"]).iter().any(|d| d == dof));
                let of_dof = list(&r["motions"]["dofs"])
                    .iter()
                    .any(|d| d["dof"] == *dof && list(&d["kinds"]).iter().any(|k| k == kind));
                let e = refusals(&format!("{case}{}", motion(kind, dof, region)));
                let key = text(&t["motion_path"]).replace("{name}", "frame");
                let own = [key.as_str(), "motions.m.kind", "motions.m.dofs"];
                let located = e.iter().all(|(p, _)| own.contains(&p.as_str()));
                println!("K1 {} {kind} {dof}: listed {listed}, refusals {e:?}", t["name"]);
                if listed != e.is_empty() || !located || (listed && !of_dof) {
                    bad.push(format!("{} {kind} {dof}: listed {listed}, {e:?}", t["name"]));
                }
            }
        }
    }
    // a DOF the reply does not list
    let e = refusals(&format!("{DYNAMIC}{}", motion("solved", "sway", "")));
    if n != 18 || !e.iter().any(|(p, _)| p == "motions.m.dofs") {
        bad.push(format!("{n} cases of 18, or the DOF sway is not refused: {e:?}"));
    }
    conclude("K1", &format!("{n} cases of technique, kind and DOF"), &bad);
}

/// A TOML value of the schema node `n` that is not its default; an optional table with its first key.
fn other_value(n: &Value) -> String {
    if let Some(e) = n.get("enum") {
        let v = list(e).iter().find(|v| **v != n["default"]).unwrap_or(&n["default"]);
        return v.to_string();
    }
    match text(&n["type"]) {
        "object" => {
            let (k, x) = n["properties"].as_object().unwrap().iter().next().unwrap();
            format!("{{ {k} = {} }}", other_value(x))
        }
        "number" => "0.5".into(),
        "string" => "\"x\"".into(),
        "array" => match text(&n["items"]["type"]) {
            "number" => "[0.5, 1.5]".into(),
            "string" => "[\"x\"]".into(),
            _ => "[[0.0, 1.0], [1.0, 2.0]]".into(),
        },
        t => panic!("no value for {t}"),
    }
}

#[test]
fn k2_the_listed_parameters_are_those_the_load_check_takes() {
    let r = reply("k2-f1075");
    let schema = flow_schema();
    let (mut bad, mut n, mut foreign) = (Vec::new(), 0, 0);
    for (table, by, key) in [("motions", "kinds", "kind"), ("connectors", "types", "type")] {
        let item = format!("{table}.{{name}}");
        // the first segment after the entry
        let first = |p: &String| p[item.len() + 1..].split('.').next().unwrap().to_string();
        let keys = |v: &Value| -> BTreeSet<String> { paths_of(v).iter().map(first).collect() };
        let common = keys(&r[table]["parameters"]);
        let fields = jnode(&schema, &item).unwrap()["properties"].as_object().unwrap();
        for e in list(&r[table][by]) {
            let (what, own) = (text(&e[key]), keys(&e["parameters"]));
            for (k, node) in fields.iter().filter(|(k, _)| k.as_str() != key) {
                n += 1;
                let t = format!("[{table}.e]\n{key} = \"{what}\"\n{k} = {}\n", other_value(node));
                let at = format!("{table}.e.{k}");
                let named = refusals(&t)
                    .iter()
                    .any(|(p, m)| *p == at && m.contains(&format!("not for {key} = \"{what}\"")));
                foreign += usize::from(named);
                let listed = common.contains(k) || own.contains(k);
                if named == listed {
                    bad.push(format!("{table} {what} {k}: listed {listed}, foreign {named}"));
                }
            }
        }
    }
    if foreign == 0 || foreign == n {
        bad.push(format!("{foreign} of {n} foreign: the check sees nothing"));
    }
    conclude("K2", &format!("{n} keys on kinds and types, {foreign} foreign"), &bad);
}

fn with(text: &str, old: &str, new: &str) -> String {
    assert!(text.contains(old), "the text has no {old:?}");
    text.replacen(old, new, 1)
}

#[test]
fn k3_a_case_without_a_needed_region_is_refused() {
    let m = |region: &str| motion("solved", "rotation", region);
    let planar = "[mesh]\ngenerator = \"cavity_2d\"\nnx = 8\nny = 8\n[mesh.sliding]\n";
    let at = SLIDING.find("motion = \"m\"").unwrap();
    let rigid = with(
        &with(DYNAMIC, "moving_patches = [\"xmin\"]\nfixed_patches = [\"xmax\"]\n", ""),
        "\"smoothing\"",
        "\"rigid\"",
    );
    let frame = with(
        FRAME,
        "motion = \"m\"",
        "motion = \"m\"\nzone = \"cell_zone\"\ncell_zone = \"spin\"",
    );
    let rows = [
        (
            "a sliding motion with no region",
            format!("{SLIDING}{}", m("")),
            "motions.m.region",
        ),
        (
            "sliding without an interface pair",
            format!("{planar}{}{}", &SLIDING[at..], m("rotor")),
            "mesh",
        ),
        (
            "a region on a dynamic mesh's motion",
            format!("{DYNAMIC}{}", m("fluid")),
            "motions.m.region",
        ),
        (
            "no moving patch",
            format!("{rigid}{}", m("")),
            "dynamic_mesh.moving_patches",
        ),
        (
            "a region that is not the frame's zone",
            format!("{frame}{}", m("other")),
            "motions.m.region",
        ),
    ];
    let mut bad = Vec::new();
    for (what, text, path) in &rows {
        let e = refusals(text);
        println!("K3 {what}: {e:?}");
        if !e
            .iter()
            .any(|(p, _)| p == path || (*path == "mesh" && p.starts_with("mesh.")))
        {
            bad.push(format!("{what}: not refused at {path}"));
        }
    }
    conclude("K3", &format!("{} cases without a needed region", rows.len()), &bad);
}

// ---- status, pages ----

#[test]
fn v1_every_entry_has_a_status_and_items() {
    let s = new_server("v1-f1075");
    let all = pages(&s, &json!({}));
    let r = &all[0].0;
    let roadmap: Value = serde_json::from_str(ROADMAP).unwrap();
    let ids: BTreeSet<&str> = list(&roadmap).iter().filter_map(|i| i["id"].as_str()).collect();
    let mut rows: Vec<(String, &Value)> = Vec::new();
    for (l, key) in [
        (&r["motions"]["kinds"], "kind"),
        (&r["motions"]["dofs"], "dof"),
        (&r["connectors"]["types"], "type"),
    ] {
        rows.extend(list(l).iter().map(|e| (text(&e[key]).to_string(), &e["validation"])));
    }
    let mut bad = Vec::new();
    for t in list(&r["techniques"]) {
        let name = text(&t["name"]);
        rows.push((name.to_string(), &t["validation"]));
        rows.push((format!("{name} by a motion"), &t["motion_validation"]));
        let entry = all
            .iter()
            .flat_map(|(p, _)| list(&p["features"]))
            .find(|e| e["name"] == name);
        let entry = entry.unwrap_or(&Value::Null);
        for k in ["case_path", "attachments", "mesh_needs", "validation"] {
            if t[k].is_null() || t[k] != entry[k] {
                bad.push(format!("{name}: {k} differs from its entry in features"));
            }
        }
        if list(&t["regions"]).is_empty() {
            bad.push(format!("{name}: no region"));
        }
    }
    for (name, v) in &rows {
        println!("V1 {name}: {v}");
        let items = list(&v["items"]);
        let known = !items.is_empty() && items.iter().all(|i| ids.contains(text(i)));
        if !known || !rcfd_api::features::STATUSES.contains(&text(&v["status"])) {
            bad.push(format!("{name}: {v}"));
        }
    }
    if rows.len() < 15 {
        bad.push(format!("{} rows only", rows.len()));
    }
    conclude("V1", &format!("{} rows", rows.len()), &bad);
}

#[test]
fn p1_p2_the_first_page_holds_the_keys_and_pages_stay_under_the_budget() {
    let s = new_server("p1-f1075");
    let (mut bad, mut n, mut largest) = (Vec::new(), 0, 0);
    for (case, holds) in [(None, true), (Some("flow"), true), (Some("solid"), false)] {
        for limit in [None, Some(1)] {
            let mut args = json!({});
            if let Some(c) = case {
                args["case"] = json!(c);
            }
            if let Some(l) = limit {
                args["limit"] = json!(l);
            }
            let all = pages(&s, &args);
            let sizes: Vec<usize> = all.iter().map(|(_, b)| *b).collect();
            let max = sizes.iter().copied().max().unwrap_or(0);
            println!(
                "P2 {args}: {} pages, first {}, largest {max} bytes",
                all.len(),
                sizes[0]
            );
            largest = largest.max(max);
            n += all.len();
            for (i, (page, bytes)) in all.iter().enumerate() {
                let have = KEYS.iter().filter(|k| page.get(**k).is_some()).count();
                if have != if holds && i == 0 { KEYS.len() } else { 0 } {
                    bad.push(format!("P1 {args} page {i}: {have} of the three keys"));
                }
                if *bytes >= BUDGET {
                    bad.push(format!("P2 {args} page {i}: {bytes} bytes (limit under {BUDGET})"));
                }
            }
        }
    }
    conclude("P1 P2", &format!("{n} pages, the largest {largest} bytes"), &bad);
}
