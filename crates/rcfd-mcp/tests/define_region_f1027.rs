//! ADR 0946 (F-1027): mesh recipes under `meshes/` with region selectors (`rcfd_io::recipe`), a case whose `mesh.file`
//! names a recipe, the run record's `mesh_hash` of a recipe, and the project tool `define_region`. Checks C1 to C9 of the
//! registration. The meshes are the evaluation set of F-1022 (ADR 0935): the named mesh `rotor_stator_360` (an OpenFOAM
//! folder) and its unnamed export `cad_export.msh`, copied into fresh projects' `meshes/`.
//!
//! Sets of cells and faces are compared by key: a face's key is the sorted list of its points' coordinates as `f64` bits
//! (`-0.0` taken as `0.0`), a cell's the sorted list of the coordinates of the points of its faces. The independent sets
//! of C1 are computed here from the source mesh's centres with the formulas of ADR 0946 D2 written again.

mod common;

use common::*;
use rcfd_api::case::Case;
use rcfd_mcp::policy::Policy;
use rcfd_mcp::McpServer;
use rcfd_mesh::Mesh;
use rcfd_workspace::project::Project;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

type Key = Vec<[u64; 3]>;

fn met(ok: bool) -> &'static str {
    if ok {
        "met"
    } else {
        "MISSED"
    }
}

fn data() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../rcfd-io/tests/data/region_roles")
}

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for e in std::fs::read_dir(from).unwrap().flatten() {
        std::fs::copy(e.path(), to.join(e.file_name())).unwrap();
    }
}

/// A project with `meshes/cad_export.msh` and `meshes/rotor_stator_360/`; its canonical root.
fn setup(name: &str) -> PathBuf {
    let dir = project(&format!("f1027{name}"));
    let root = Project::open(&dir).unwrap().root().to_path_buf();
    std::fs::create_dir_all(root.join("meshes")).unwrap();
    copy_dir(&data().join("rotor_stator_360"), &root.join("meshes/rotor_stator_360"));
    std::fs::copy(data().join("cad_export.msh"), root.join("meshes/cad_export.msh")).unwrap();
    root
}

fn bits(x: f64) -> u64 {
    if x == 0.0 {
        0
    } else {
        x.to_bits()
    }
}

fn point_key(m: &Mesh, p: usize) -> [u64; 3] {
    let x = m.points()[p];
    [bits(x[0]), bits(x[1]), bits(x[2])]
}

fn face_key(m: &Mesh, f: usize) -> Key {
    let mut k: Key = m.face_points(f).iter().map(|&p| point_key(m, p)).collect();
    k.sort_unstable();
    k
}

fn cell_key(m: &Mesh, c: usize) -> Key {
    let pts: BTreeSet<usize> = m
        .cell_faces(c)
        .iter()
        .flat_map(|&f| m.face_points(f).iter().copied())
        .collect();
    let mut k: Key = pts.into_iter().map(|p| point_key(m, p)).collect();
    k.sort_unstable();
    k
}

fn cells(m: &Mesh, ids: &[usize]) -> Vec<Key> {
    let mut v: Vec<Key> = ids.iter().map(|&c| cell_key(m, c)).collect();
    v.sort();
    v
}

fn faces(m: &Mesh, ids: &[usize]) -> Vec<Key> {
    let mut v: Vec<Key> = ids.iter().map(|&f| face_key(m, f)).collect();
    v.sort();
    v
}

fn zone_ids(m: &Mesh, name: &str) -> Vec<usize> {
    m.cell_zone(name)
        .unwrap_or_else(|| panic!("no cell zone {name}"))
        .ids
        .clone()
}

fn patch_ids(m: &Mesh, name: &str) -> Vec<usize> {
    m.patch(name)
        .unwrap_or_else(|| panic!("no patch {name}"))
        .faces()
        .collect()
}

/// Write `meshes/<file>` as a recipe over `meshes/<source>` with `steps`, the source's hash by `filehash`.
fn write_recipe(root: &Path, file: &str, source: &str, steps: Value) -> PathBuf {
    let hash = rcfd_workspace::project::filehash::hash_path(&root.join("meshes").join(source))
        .unwrap()
        .hash;
    let v = json!({"form": 1, "source": {"path": source, "hash": hash}, "steps": steps});
    let p = root.join("meshes").join(file);
    std::fs::write(&p, serde_json::to_string_pretty(&v).unwrap() + "\n").unwrap();
    p
}

fn r_named() -> Value {
    json!([
        {"kind": "cell_zone", "name": "low", "select": {"by": "box", "min": [-1, -1, -1], "max": [1, 1, 0.025]}},
        {"kind": "cell_zone", "name": "both", "select": {"by": "union", "zones": ["rotor", "stator"]}},
        {"kind": "cell_zone", "name": "rotor_low", "select": {"by": "cylinder", "radius": 0.1, "axial": [0, 0.025]}},
        {"kind": "cell_zone", "name": "inner", "select": {"by": "radius_band", "r_min": 0, "r_max": 0.1}},
        {"kind": "patch_split", "name": "rotor_inlet", "patch": "inlet", "select": {"by": "adjacent_zone", "zone": "rotor"}},
        {"kind": "patch_split", "name": "rotor_outlet", "patch": "outlet", "select": {"by": "radius_band", "r_min": 0, "r_max": 0.1}},
        {"kind": "patch_split", "name": "casing_x", "patch": "casing", "select": {"by": "plane_side", "point": [0.05, 0, 0], "normal": [1, 0, 0]}}
    ])
}

fn r_export_steps() -> [Value; 3] {
    [
        json!({"kind": "cell_zone", "name": "rotor", "select": {"by": "cylinder", "radius": 0.1}}),
        json!({"kind": "patch_split", "name": "rotor_interface", "patch": "entity_2_2", "select": {"by": "adjacent_zone", "zone": "rotor"}}),
        json!({"kind": "patch_split", "name": "stator_interface", "patch": "entity_2_3", "select": {"by": "radius_band", "r_min": 0.09, "r_max": 0.11}}),
    ]
}

fn radius_z(x: [f64; 3]) -> f64 {
    (x[0] * x[0] + x[1] * x[1]).sqrt()
}

fn read_export(root: &Path) -> Mesh {
    rcfd_io::read_msh_file(root.join("meshes/cad_export.msh")).unwrap()
}

fn read_named(root: &Path) -> Mesh {
    rcfd_io::openfoam::read_dir(root.join("meshes/rotor_stator_360")).unwrap()
}

/// C1: every selector of R-named takes the set the formula gives.
#[test]
fn c1_every_selector_takes_its_set() {
    let root = setup("c1");
    let p = write_recipe(&root, "named.recipe.json", "rotor_stator_360", r_named());
    let b = rcfd_io::recipe::build_file(&p).unwrap();
    let src = read_named(&root);
    let exp = read_export(&root);
    let cc = src.cell_centres();
    let fc = src.face_centres();
    let rotor: BTreeSet<usize> = zone_ids(&src, "rotor").into_iter().collect();
    let sel_cells = |f: &dyn Fn(usize) -> bool| -> Vec<usize> { (0..src.n_cells()).filter(|&c| f(c)).collect() };
    let sel_faces = |patch: &str, f: &dyn Fn(usize) -> bool| -> Vec<usize> {
        patch_ids(&src, patch).into_iter().filter(|&x| f(x)).collect()
    };
    let want_cells: Vec<(&str, Vec<usize>, usize)> = vec![
        (
            "low",
            sel_cells(&|c| (0..3).all(|i| cc[c][i] >= -1.0) && cc[c][0] <= 1.0 && cc[c][1] <= 1.0 && cc[c][2] <= 0.025),
            56,
        ),
        (
            "both",
            {
                let mut v = zone_ids(&src, "rotor");
                v.extend(zone_ids(&src, "stator"));
                v
            },
            112,
        ),
        (
            "rotor_low",
            sel_cells(&|c| radius_z(cc[c]) <= 0.1 && cc[c][2] >= 0.0 && cc[c][2] <= 0.025),
            24,
        ),
        ("inner", sel_cells(&|c| radius_z(cc[c]) <= 0.1), 48),
    ];
    let mut all = true;
    for (name, want, n) in &want_cells {
        let got = cells(&b, &zone_ids(&b, name));
        let ok = got == cells(&src, want) && got.len() == *n;
        println!(
            "C1 cell zone {name}: {} cells, the formula's {} (registered {n}): {}",
            got.len(),
            want.len(),
            met(ok)
        );
        all &= ok;
    }
    let want_faces: Vec<(&str, &str, Vec<usize>, Option<usize>)> = vec![
        (
            "rotor_inlet",
            "inlet",
            sel_faces("inlet", &|f| rotor.contains(&src.owner()[f])),
            Some(24),
        ),
        (
            "rotor_outlet",
            "outlet",
            sel_faces("outlet", &|f| radius_z(fc[f]) <= 0.1),
            Some(24),
        ),
        (
            "casing_x",
            "casing",
            sel_faces("casing", &|f| fc[f][0] - 0.05 > 0.0),
            None,
        ),
    ];
    for (name, patch, want, n) in &want_faces {
        let got = faces(&b, &patch_ids(&b, name));
        let ok_set = got == faces(&src, want) && (*n).is_none_or(|n| got.len() == n);
        let rest: Vec<usize> = patch_ids(&src, patch)
            .into_iter()
            .filter(|f| !want.contains(f))
            .collect();
        let ok_rest = faces(&b, &patch_ids(&b, patch)) == faces(&src, &rest);
        println!(
            "C1 patch split {name} of {patch}: {} faces, the formula's {} (registered {n:?}): {}; {patch} keeps the other {}: {}",
            got.len(),
            want.len(),
            met(ok_set),
            rest.len(),
            met(ok_rest)
        );
        all &= ok_set && ok_rest;
    }
    for (name, entity) in [("rotor_inlet", "entity_2_5"), ("rotor_outlet", "entity_2_7")] {
        let ok = faces(&b, &patch_ids(&b, name)) == faces(&exp, &patch_ids(&exp, entity));
        println!("C1 {name} equals the export's {entity}: {}", met(ok));
        all &= ok;
    }
    for patch in ["hub", "rotor_interface", "stator_interface"] {
        let ok = faces(&b, &patch_ids(&b, patch)) == faces(&src, &patch_ids(&src, patch));
        println!("C1 patch {patch} unchanged: {}", met(ok));
        all &= ok;
    }
    println!("C1: {}", met(all));
    assert!(all);
}

fn case_in(text: &str, dir: &Path) -> Case {
    Case::parse_toml_in(text, dir).unwrap_or_else(|e| panic!("{e:?}\n{text}"))
}

/// C2: a case whose mesh.file names a recipe builds it; mesh.scale applies after.
#[test]
fn c2_a_case_builds_its_recipe() {
    let root = setup("c2");
    let steps: Vec<Value> = r_export_steps().to_vec();
    let p = write_recipe(&root, "export.recipe.json", "cad_export.msh", json!(steps));
    let direct = rcfd_io::recipe::build_file(&p).unwrap();
    let cases = root.join("cases");
    let text = "[mesh]\nsource = \"file\"\nfile = \"../meshes/export.recipe.json\"\n";
    let built = rcfd_api::sim::build_mesh(&case_in(text, &cases)).unwrap();
    let hash_ok = built.content_hash() == direct.content_hash();
    let regions_ok = built.cell_zone("rotor").is_some()
        && built.patch("rotor_interface").is_some()
        && built.patch("stator_interface").is_some();
    let scaled = rcfd_api::sim::build_mesh(&case_in(&format!("{text}scale = 2.0\n"), &cases)).unwrap();
    let scale_ok = scaled.n_points() == built.n_points()
        && scaled
            .points()
            .iter()
            .zip(built.points())
            .all(|(a, b)| (0..3).all(|i| a[i].to_bits() == (2.0 * b[i]).to_bits()));
    println!(
        "C2: content_hash {:016x} by the case, {:016x} by build_file: {}; rotor, rotor_interface, stator_interface present: {}; mesh.scale = 2 doubles every point bit for bit: {}",
        built.content_hash(),
        direct.content_hash(),
        met(hash_ok),
        met(regions_ok),
        met(scale_ok)
    );
    assert!(hash_ok && regions_ok && scale_ok);
}

fn run_json(root: &Path, case: &Path) -> Value {
    use rcfd_workspace::runner::records::RunSettings;
    use rcfd_workspace::runner::store::{FsStore, RunTags};
    let id = FsStore::new(root)
        .create_run_tagged(case, &RunSettings::default(), None, &RunTags::default())
        .unwrap();
    serde_json::from_slice(&std::fs::read(root.join("runs").join(id).join("run.json")).unwrap()).unwrap()
}

/// C3: the run record's mesh_hash of a recipe covers recipe and source.
#[test]
fn c3_run_record_mesh_hash_covers_recipe_and_source() {
    use rcfd_workspace::project::filehash::hash_path;
    let root = setup("c3");
    let p = write_recipe(
        &root,
        "export.recipe.json",
        "cad_export.msh",
        json!(r_export_steps().to_vec()),
    );
    let src = root.join("meshes/cad_export.msh");
    let case = root.join("cases/r.toml");
    std::fs::write(
        &case,
        "[mesh]\nsource = \"file\"\nfile = \"../meshes/export.recipe.json\"\n",
    )
    .unwrap();
    let want = |r: &Path, s: &Path| {
        rcfd_workspace::project::records::hash_bytes(
            format!(
                "recipe\0{}\nsource\0{}\n",
                hash_path(r).unwrap().hash,
                hash_path(s).unwrap().hash
            )
            .as_bytes(),
        )
    };
    let r1 = run_json(&root, &case);
    let a = r1["mesh"] == "meshes/export.recipe.json" && r1["mesh_hash"] == json!(want(&p, &src));
    let mut t = std::fs::read(&p).unwrap();
    t.push(b' ');
    std::fs::write(&p, &t).unwrap();
    let r2 = run_json(&root, &case);
    let b = r2["mesh_hash"] != r1["mesh_hash"] && r2["mesh_hash"] == json!(want(&p, &src));
    let mut s = std::fs::read(&src).unwrap();
    s.extend_from_slice(b"$Comments\nc3\n$EndComments\n");
    std::fs::write(&src, &s).unwrap();
    let r3 = run_json(&root, &case);
    let c = r3["mesh_hash"] != r2["mesh_hash"] && r3["mesh_hash"] == json!(want(&p, &src));
    let direct = root.join("cases/d.toml");
    std::fs::write(
        &direct,
        "[mesh]\nsource = \"file\"\nfile = \"../meshes/cad_export.msh\"\n",
    )
    .unwrap();
    let r4 = run_json(&root, &direct);
    let d = r4["mesh"] == "meshes/cad_export.msh" && r4["mesh_hash"] == json!(hash_path(&src).unwrap().hash);
    println!(
        "C3: (1) mesh {} mesh_hash {} equals the recipe-and-source hash: {}; (2) a space added to the recipe: {} {}; (3) a comment added to the source: {} {}; (4) a case naming the .msh: {} {}: {}",
        r1["mesh"],
        r1["mesh_hash"],
        met(a),
        r2["mesh_hash"],
        met(b),
        r3["mesh_hash"],
        met(c),
        r4["mesh"],
        r4["mesh_hash"],
        met(d)
    );
    assert!(a && b && c && d);
}

/// Every file under `dir` with its bytes (folders are not listed).
fn files(dir: &Path) -> BTreeMap<String, Vec<u8>> {
    let mut out = BTreeMap::new();
    let mut stack = vec![dir.to_path_buf()];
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

fn journal_lines(root: &Path) -> Vec<Value> {
    std::fs::read_to_string(root.join(".rcfd/edits.jsonl"))
        .unwrap_or_default()
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

fn define(s: &McpServer, args: Value) -> Value {
    call(s, "define_region", args)
}

/// The three calls of C4 on a fresh project; the replies.
fn three_calls(s: &McpServer, root: &Path, report: bool) -> (Vec<Value>, bool) {
    let rel = "meshes/cad.recipe.json";
    let mut replies = Vec::new();
    let mut all = true;
    let mut base: Option<String> = None;
    for (k, step) in r_export_steps().iter().enumerate() {
        let before = files(root);
        let jl = journal_lines(root).len();
        let mut args = json!({"recipe": rel, "step": step, "reason": "C4"});
        match &base {
            None => args["source"] = json!("meshes/cad_export.msh"),
            Some(h) => args["base_hash"] = json!(h),
        }
        let r = define(s, args);
        let v = if r["isError"] == false {
            r["structuredContent"].clone()
        } else {
            println!("C4 call {k} refused: {r}");
            all = false;
            break;
        };
        let after = files(root);
        let text = String::from_utf8(after[rel].clone()).unwrap();
        let rec: Value = serde_json::from_str(&text).unwrap();
        let steps_ok = rec["steps"].as_array().map(|a| a.len()) == Some(k + 1) && rec["steps"][k] == *step;
        let lines = journal_lines(root);
        let last = lines.last().cloned().unwrap_or(Value::Null);
        let journal_ok = lines.len() == jl + 1
            && last["who"] == "define_region"
            && last["path"] == rel
            && last["new_hash"] == v["new_hash"];
        let others: Vec<&String> = before
            .keys()
            .chain(after.keys())
            .filter(|f| f.as_str() != rel && f.as_str() != ".rcfd/edits.jsonl")
            .filter(|f| before.get(*f) != after.get(*f))
            .collect();
        let built = rcfd_io::recipe::build_file(&root.join(rel)).unwrap();
        let fr = {
            let a = step["select"]["axis"]
                .as_array()
                .map(|a| [a[0].as_f64().unwrap(), a[1].as_f64().unwrap(), a[2].as_f64().unwrap()]);
            let o = step["select"]["origin"]
                .as_array()
                .map(|a| [a[0].as_f64().unwrap(), a[1].as_f64().unwrap(), a[2].as_f64().unwrap()]);
            rcfd_workspace::inventory::Frame::new(a.unwrap_or([0.0, 0.0, 1.0]), o.unwrap_or([0.0; 3])).unwrap()
        };
        let (_, regions) =
            rcfd_workspace::inventory::inventory(&built, &fr, &rcfd_workspace::inventory::Tags::default());
        let entity = if step["kind"] == "cell_zone" {
            "cell_zone"
        } else {
            "patch"
        };
        let want = regions
            .into_iter()
            .find(|r| r["entity"] == entity && r["name"] == step["name"])
            .unwrap_or(Value::Null);
        let region_ok = v["region"] == want && !want.is_null();
        let created_ok = v["created"] == (k == 0) && v["steps"] == k + 1;
        if report {
            println!(
                "C4 call {k} ({} {}): created {}, steps {}; the file holds {} steps, the last the step given: {}; journal {} to {} lines, the last {} {} {}: {}; other files changed {others:?}: {}; region entry equals the inventory's: {}",
                step["kind"],
                step["name"],
                v["created"],
                v["steps"],
                rec["steps"].as_array().map_or(0, |a| a.len()),
                met(steps_ok && created_ok),
                jl,
                lines.len(),
                last["who"],
                last["path"],
                last["new_hash"],
                met(journal_ok),
                met(others.is_empty()),
                met(region_ok)
            );
        }
        all &= steps_ok && created_ok && journal_ok && others.is_empty() && region_ok;
        base = v["new_hash"].as_str().map(String::from);
        replies.push(v);
    }
    (replies, all)
}

/// C4: define_region appends one step through the write rule with one journal line and returns the region's entry.
#[test]
fn c4_define_region_appends_one_step_and_one_journal_line() {
    let root = setup("c4");
    let s = server(&root, Policy::default());
    let (replies, calls_ok) = three_calls(&s, &root, true);
    let made = rcfd_io::recipe::build_file(&root.join("meshes/cad.recipe.json")).unwrap();
    let p = write_recipe(
        &root,
        "export.recipe.json",
        "cad_export.msh",
        json!(r_export_steps().to_vec()),
    );
    let same = made.content_hash() == rcfd_io::recipe::build_file(&p).unwrap().content_hash();
    std::fs::remove_file(&p).unwrap();
    let before = files(&root);
    let stale = rpc_call(
        &s,
        "define_region",
        json!({"recipe": "meshes/cad.recipe.json", "base_hash": replies.first().map(|v| v["new_hash"].clone()).unwrap_or(Value::Null),
            "step": {"kind": "cell_zone", "name": "extra", "select": {"by": "radius_band", "r_min": 0, "r_max": 0.2}}}),
    );
    let stale_code = stale["result"]["structuredContent"]["error"]["code"].as_i64();
    let stale_ok = stale_code == Some(1200) && files(&root) == before;
    println!(
        "C4: the three calls: {}; the recipe made by the tool builds the content_hash of C2's recipe: {}; a stale base_hash refused with {stale_code:?} and nothing written: {}",
        met(calls_ok),
        met(same),
        met(stale_ok)
    );
    assert!(calls_ok && same && stale_ok);
}

/// A refused call: (code, the first diagnostic's path, message).
fn refusal(s: &McpServer, args: Value) -> (Option<i64>, Value, String) {
    let r = rpc_call(s, "define_region", args);
    let e = &r["result"]["structuredContent"]["error"];
    (
        e["code"].as_i64().or(r["error"]["code"].as_i64()),
        e["data"]["diagnostics"][0]["path"].clone(),
        e["message"].as_str().unwrap_or_default().to_string(),
    )
}

/// C5: a selector that takes nothing and a name in use are refused with a located diagnostic, nothing written.
#[test]
fn c5_refusals_are_located_and_write_nothing() {
    let root = setup("c5");
    let s = server(&root, Policy::default());
    let (replies, ok3) = three_calls(&s, &root, false);
    assert!(ok3, "the set-up calls of C4");
    let base = replies[2]["new_hash"].clone();
    let rel = "meshes/cad.recipe.json";
    let all_box = json!({"by": "box", "min": [-1, -1, -1], "max": [1, 1, 1]});
    let cases: Vec<(&str, Value, &str, &str)> = vec![
        (
            "(a) cylinder radius 0.01",
            json!({"kind": "cell_zone", "name": "tiny", "select": {"by": "cylinder", "radius": 0.01}}),
            "/steps/3/select",
            "no cell",
        ),
        (
            "(b) casing by radius band 0 to 0.1",
            json!({"kind": "patch_split", "name": "none", "patch": "entity_2_4", "select": {"by": "radius_band", "r_min": 0, "r_max": 0.1}}),
            "/steps/3/select",
            "no face",
        ),
        (
            "(c) a source zone's name",
            json!({"kind": "cell_zone", "name": "entity_3_1", "select": all_box}),
            "/steps/3/name",
            "already used by a cell zone",
        ),
        (
            "(d) a source patch's name",
            json!({"kind": "patch_split", "name": "entity_2_1", "patch": "entity_2_4", "select": {"by": "plane_side", "point": [0, 0, 0], "normal": [1, 0, 0]}}),
            "/steps/3/name",
            "already used by a patch",
        ),
        (
            "(e) an earlier step's name",
            json!({"kind": "cell_zone", "name": "rotor", "select": all_box}),
            "/steps/3/name",
            "already used by a cell zone",
        ),
    ];
    let mut all = true;
    for (what, step, at, cause) in &cases {
        let before = files(&root);
        let (code, path, msg) = refusal(&s, json!({"recipe": rel, "base_hash": base, "step": step}));
        let ok = code == Some(1003) && path == json!(at) && msg.contains(cause) && files(&root) == before;
        println!(
            "C5 {what}: code {code:?}, at {path}, message {msg:?}; nothing written: {}",
            met(ok)
        );
        all &= ok;
    }
    // (f) a recipe written by hand whose step 1 takes nothing, named by a case
    write_recipe(
        &root,
        "hand.recipe.json",
        "cad_export.msh",
        json!([r_export_steps()[0].clone(), {"kind": "cell_zone", "name": "far", "select": {"by": "radius_band", "r_min": 5, "r_max": 6}}]),
    );
    let text = "[mesh]\nsource = \"file\"\nfile = \"../meshes/hand.recipe.json\"\n";
    let r = rcfd_api::sim::build_mesh(&case_in(text, &root.join("cases")));
    let d = r.as_ref().err().and_then(|d| d.first().cloned());
    let ok_f = d.as_ref().is_some_and(|d| {
        d.path == "mesh.file" && d.message.contains("hand.recipe.json") && d.message.contains("/steps/1/select")
    });
    println!(
        "C5 (f) a case naming a recipe whose step 1 takes nothing: {:?}: {}",
        d.map(|d| format!("{}: {}", d.path, d.message)),
        met(ok_f)
    );
    all &= ok_f;
    println!("C5: {}", met(all));
    assert!(all);
}

/// C6: on the unnamed export, the selectors recreate the named mesh's rotor zone and interface patches.
#[test]
fn c6_selectors_recreate_the_named_rotor_zone_and_interfaces() {
    let root = setup("c6");
    let p = write_recipe(
        &root,
        "export.recipe.json",
        "cad_export.msh",
        json!(r_export_steps().to_vec()),
    );
    let b = rcfd_io::recipe::build_file(&p).unwrap();
    let named = read_named(&root);
    let exp = read_export(&root);
    let rotor = cells(&b, &zone_ids(&b, "rotor"));
    let z = rotor == cells(&named, &zone_ids(&named, "rotor"));
    let e31 = rotor == cells(&exp, &zone_ids(&exp, "entity_3_1"));
    let mut all = z && e31;
    println!(
        "C6 rotor: {} cells against the named mesh's {}: {}; equal to the export's entity_3_1: {}",
        rotor.len(),
        zone_ids(&named, "rotor").len(),
        met(z),
        met(e31)
    );
    for patch in ["rotor_interface", "stator_interface"] {
        let got = faces(&b, &patch_ids(&b, patch));
        let want = faces(&named, &patch_ids(&named, patch));
        let differ =
            got.iter().filter(|k| !want.contains(k)).count() + want.iter().filter(|k| !got.contains(k)).count();
        let ok = got == want;
        println!(
            "C6 {patch}: {} faces against the named mesh's {}, {differ} keys differ: {}",
            got.len(),
            want.len(),
            met(ok)
        );
        all &= ok;
    }
    println!("C6: {}", met(all));
    assert!(all);
}

/// C7: other step kinds and unknown keys are refused, nothing written.
#[test]
fn c7_other_step_kinds_are_refused() {
    let root = setup("c7");
    let s = server(&root, Policy::default());
    let (replies, ok3) = three_calls(&s, &root, false);
    assert!(ok3, "the set-up calls of C4");
    let base = replies[2]["new_hash"].clone();
    let mut all = true;
    for (step, at) in [
        (
            json!({"kind": "extrude", "name": "x", "select": {"by": "box", "min": [0, 0, 0], "max": [1, 1, 1]}}),
            "/steps/3/kind",
        ),
        (json!({"kind": "surface_to_volume", "name": "x"}), "/steps/3/kind"),
        (json!({"kind": "build", "name": "x"}), "/steps/3/kind"),
        (
            json!({"kind": "cell_zone", "name": "x", "selector": {"by": "box", "min": [0, 0, 0], "max": [1, 1, 1]}}),
            "/steps/3/selector",
        ),
    ] {
        let before = files(&root);
        let (code, path, msg) = refusal(
            &s,
            json!({"recipe": "meshes/cad.recipe.json", "base_hash": base, "step": step}),
        );
        let ok = code == Some(1003) && path == json!(at) && files(&root) == before;
        println!(
            "C7 {}: code {code:?}, at {path}, message {msg:?}: {}",
            step["kind"],
            met(ok)
        );
        all &= ok;
    }
    println!("C7: {}", met(all));
    assert!(all);
}

/// C8: the source's path and hash rules.
#[test]
fn c8_source_path_and_hash_rules() {
    use rcfd_workspace::project::filehash::hash_path;
    let root = setup("c8");
    let s = server(&root, Policy::default());
    let mut all = true;
    for src in ["meshes/cad_export.msh", "meshes/rotor_stator_360"] {
        let a = rcfd_io::recipe::source_hash(&root.join(src)).unwrap();
        let b = hash_path(&root.join(src)).unwrap().hash;
        println!("C8 source_hash of {src}: {a}, filehash {b}: {}", met(a == b));
        all &= a == b;
    }
    let good = rcfd_workspace::project::filehash::hash_path(&root.join("meshes/cad_export.msh"))
        .unwrap()
        .hash;
    let step = r_export_steps()[0].clone();
    let abs = root.join("meshes/cad_export.msh").display().to_string();
    for (what, source, hash, at) in [
        (
            "another hash",
            "cad_export.msh",
            "fnv64:0000000000000000",
            "/source/hash",
        ),
        (
            "a path with ..",
            "../meshes/cad_export.msh",
            good.as_str(),
            "/source/path",
        ),
        ("an absolute path", abs.as_str(), good.as_str(), "/source/path"),
        ("a recipe as source", "other.recipe.json", good.as_str(), "/source/path"),
    ] {
        let p = root.join("meshes/c8.recipe.json");
        std::fs::write(
            &p,
            json!({"form": 1, "source": {"path": source, "hash": hash}, "steps": [step]}).to_string(),
        )
        .unwrap();
        let e = rcfd_io::recipe::build_file(&p).err();
        let ok = e.as_ref().is_some_and(|e| e.at == at);
        println!("C8 {what}: {:?}: {}", e.map(|e| e.to_string()), met(ok));
        all &= ok;
        std::fs::remove_file(&p).unwrap();
    }
    let before = files(&root);
    let (c1, _, m1) = refusal(
        &s,
        json!({"recipe": "meshes/c8.recipe.json", "source": "cases/cavity.toml", "step": step}),
    );
    let (c2, _, m2) = refusal(
        &s,
        json!({"recipe": "meshes/c8.json", "source": "meshes/cad_export.msh", "step": step}),
    );
    let ok = c1.is_some() && c2.is_some() && files(&root) == before;
    println!(
        "C8 define_region with a source outside meshes/: {c1:?} {m1:?}; a recipe not named meshes/<name>.recipe.json: {c2:?} {m2:?}; nothing written: {}",
        met(ok)
    );
    all &= ok;
    println!("C8: {}", met(all));
    assert!(all);
}

/// C9: the project tool list gains define_region, right after inspect_mesh.
#[test]
fn c9_the_tool_list_gains_define_region() {
    let root = setup("c9");
    let s = server(&root, Policy::default());
    let list = s.tool_list();
    let tools = list["tools"].as_array().unwrap();
    let at: Vec<usize> = tools
        .iter()
        .enumerate()
        .filter(|(_, t)| t["name"] == "define_region")
        .map(|(i, _)| i)
        .collect();
    let ok_once = at.len() == 1;
    let i = at.first().copied().unwrap_or(0);
    let t = &tools[i];
    let ok_place = i > 0 && tools[i - 1]["name"] == "inspect_mesh" && tools[i + 1]["name"] == "runner_config";
    let ok_class = t["_meta"]["rcfd/access"] == "write_files"
        && t["annotations"]["readOnlyHint"] == false
        && t["annotations"]["destructiveHint"] == false
        && t["inputSchema"]["required"] == json!(["recipe", "step"])
        && t["inputSchema"]["additionalProperties"] == false;
    let rest: Vec<&str> = tools
        .iter()
        .filter(|t| t["name"] != "define_region")
        .map(|t| t["name"].as_str().unwrap())
        .collect();
    let k = rest.iter().position(|n| *n == "inspect_mesh").unwrap_or(0);
    let ok_rest = rest.len() + 1 == tools.len() && rest[k - 1] == "list_meshes" && rest[k + 1] == "runner_config";
    println!(
        "C9: {} tools; define_region listed {} time(s) at {i}, after {} and before {}: {}; class {}, readOnlyHint {}, destructiveHint {}, required {}, additionalProperties {}: {}; the others keep inspect_mesh between list_meshes and runner_config: {}",
        tools.len(),
        at.len(),
        tools[i.saturating_sub(1)]["name"],
        tools[(i + 1).min(tools.len() - 1)]["name"],
        met(ok_once && ok_place),
        t["_meta"]["rcfd/access"],
        t["annotations"]["readOnlyHint"],
        t["annotations"]["destructiveHint"],
        t["inputSchema"]["required"],
        t["inputSchema"]["additionalProperties"],
        met(ok_class),
        met(ok_rest)
    );
    println!("define_region entry (for the lead's additive golden edit): {t}");
    assert!(ok_once && ok_place && ok_class && ok_rest);
}
