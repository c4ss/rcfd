//! ADR 1074 (F-1158): `inspect_mesh` and `list_meshes` on every build family at the base (`cavity_2d`, the six families
//! of F-1091 and the solid families `box` and `fan_blade` of F-1097) and on native files holding a solid mesh only.
//! Checks K0, F1 to F7, D0 and D1 of the registration. ADR 1088 (F-1158) extends K0, F1 and F3 to every build family of
//! main, the four `registry_*` families of F-1098 included (the builds `g1` to `g4`). "The file's own" is what `rcfd_io::native_mesh::read_file`
//! returns, taken here and never through the workspace code. D1 is an ignored record: it compares the replies of the set
//! E with the replies the same test made at the base commit (`F1158_REPLIES`, `F1158_BASE`).

// 6.28 is the length the registry's `cases/channel/case.json` gives, not an approximation of tau.
#![allow(clippy::approx_constant)]

mod common;

use common::*;
use rcfd_io::native_mesh::{self, NativeMesh};
use rcfd_mcp::policy::Policy;
use rcfd_mcp::McpServer;
use rcfd_mesh::Mesh;
use rcfd_project::Project;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

const BUDGET: usize = 36_000;
/// The keys ADR 1003 (amendment 1) adds to `inspect_mesh`.
const NEW_KEYS: [&str; 3] = ["mesh_origin", "recipe", "provided"];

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

fn copy_dir(src: &Path, dst: &Path) {
    std::fs::create_dir_all(dst).unwrap();
    for e in std::fs::read_dir(src).unwrap().flatten() {
        let p = e.path();
        if p.is_dir() {
            copy_dir(&p, &dst.join(e.file_name()));
        } else {
            std::fs::copy(&p, dst.join(e.file_name())).unwrap();
        }
    }
}

/// Every file under `root` with its bytes.
fn snapshot(root: &Path) -> BTreeMap<String, Vec<u8>> {
    fn go(root: &Path, dir: &Path, out: &mut BTreeMap<String, Vec<u8>>) {
        let Ok(rd) = std::fs::read_dir(dir) else { return };
        for e in rd.flatten() {
            let p = e.path();
            if p.is_dir() {
                go(root, &p, out);
            } else {
                let rel = p.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/");
                out.insert(rel, std::fs::read(&p).unwrap_or_default());
            }
        }
    }
    let mut out = BTreeMap::new();
    go(root, root, &mut out);
    out
}

/// The flow builds of Q: (name, family, params). `r1` to `r8` are F-1091's registered cases R1 to R4 and R6 to R8
/// (`build_mesh_annulus_pipe_f1091.rs`, `reg`), written again here.
fn flow_builds() -> Vec<(&'static str, &'static str, Value)> {
    vec![
        ("c", "cavity_2d", json!({"nx": 8, "ny": 5, "lx": 2.0})),
        (
            "r1",
            "cylinder_ogrid",
            json!({"nx": 24, "ny": 10, "r_in": 0.5, "r_out": 5.0, "grading": 4.0, "depth": 0.2}),
        ),
        (
            "r2",
            "annulus_3d",
            json!({"nx": 16, "ny": 4, "nz": 4, "r_in": 0.5, "r_out": 1.0, "lz": 0.5, "grading": 2.0}),
        ),
        (
            "r3",
            "annulus_3d_interface",
            json!({"nx": 16, "ny": 4, "nz": 2, "ny_right": 6, "nz_right": 3, "r_in": 0.5, "r_out": 1.0, "lz": 0.5, "grading": 2.0}),
        ),
        (
            "r4",
            "annulus_3d_stage",
            json!({"nx": 16, "ny": 4, "nz": 2, "nx_right": 24, "ny_right": 4, "nz_right": 3, "r_in": 0.5, "r_out": 1.0, "lz": 0.5}),
        ),
        (
            "r6",
            "annulus_3d_sector",
            json!({"nx": 6, "ny": 4, "nz": 3, "r_in": 0.5, "r_out": 1.0, "lz": 0.5, "sector_angle": 40.0, "grading": 1.5}),
        ),
        (
            "r7",
            "pipe_sweep",
            json!({"nx": 5, "ny": 3, "nz": 4, "r_out": 0.5, "lz": 1.0, "core_fraction": 0.4, "grading": 1.5, "periodic_z": true}),
        ),
        (
            "r8",
            "pipe_sweep",
            json!({"nx": 5, "ny": 3, "nz": 3, "r_out": 0.5, "lz": 1.0}),
        ),
        // ADR 1088: the registry families of F-1098, with ADR 1020's inputs P1 to P4
        ("g1", "registry_cavity_2d", json!({"n": [32, 64, 128], "level": 1})),
        (
            "g2",
            "registry_channel",
            json!({"n": [40, 60, 1], "l": [6.28, 2.0, 0.1], "y_grading": {"symmetric": 10.0}, "two_d": true}),
        ),
        (
            "g3",
            "registry_box",
            json!({"n": [4, 3, 2], "l": [1.0, 0.5, 0.25], "x_grading": {"expansion": 2.0}}),
        ),
        (
            "g4",
            "registry_backward_step",
            json!({"l_in": 10.0, "l_out": 40.0, "h_in": 8.0, "step": 1.0, "depth": 0.1, "n": [40, 160, 32, 8]}),
        ),
        // ADR 1257: the 2-D block families of F-1090
        ("b1", "box_2d", json!({"nx": 6, "ny": 4, "ly": 0.5, "periodic_y": true})),
        ("b2", "channel_2d", json!({"nx": 12, "ny": 8, "grading": 3.0})),
        (
            "b3",
            "channel_2d_interface",
            json!({"nx": 6, "ny": 4, "nx_right": 8, "ny_right": 6}),
        ),
        ("b4", "wedge_2d", json!({"nx": 30, "ny": 10})),
        ("b5", "nozzle_2d", json!({"nx": 30, "ny": 8})),
        // ADR 1253: the axial fan passage of F-1096
        (
            "a1",
            "axial_fan_sector",
            json!({"n_up": 8, "n_chord": 12, "n_down": 8, "n_side": 10, "n_mid": 1, "n_span": 16, "n_gap": 7, "n_bl": 2, "growth": 1.2, "first_cell_height": 1e-3}),
        ),
        // ADR 1361: the box of F-1094
        (
            "x1",
            "box_3d",
            json!({"nx": 4, "ny": 3, "nz": 2, "section": "rectangles"}),
        ),
        // ADR 1489: the bladed rotor head of F-1082, one passage
        (
            "h1",
            "bladed_rotor_head",
            json!({"passage": true, "twist": [40.0, 20.0]}),
        ),
        // ADR 1623: a closed surface of the project, F-1497; `make_q` writes its file
        ("v1", "surface", json!({"file": "duct.stl", "unit": "m", "size": 0.25})),
    ]
}

/// The surface of `v1`: a box of 2 x 1 x 1 m.
fn duct() -> String {
    // corners by the bits x, y, z; each side counter-clockwise seen from outside
    let sides = [
        [0, 1, 3, 2],
        [4, 6, 7, 5],
        [0, 4, 5, 1],
        [2, 3, 7, 6],
        [0, 2, 6, 4],
        [1, 5, 7, 3],
    ];
    let mut text = String::from("solid walls\n");
    for q in sides {
        for t in [[q[0], q[1], q[2]], [q[0], q[2], q[3]]] {
            text += "facet normal 0 0 0\nouter loop\n";
            for v in t {
                text += &format!("vertex {} {} {}\n", 2 * (v >> 2), (v >> 1) & 1, v & 1);
            }
            text += "endloop\nendfacet\n";
        }
    }
    text + "endsolid walls\n"
}

/// ADR 1088, ADR 1253, ADR 1623: a build of a registry family, of the fan passage or of a surface, whose file's `recipe_counts` is empty.
fn no_counts(family: &str) -> bool {
    family.starts_with("registry_") || matches!(family, "axial_fan_sector" | "surface")
}

/// The solid builds of Q: (name, family, params).
fn solid_builds() -> Vec<(&'static str, &'static str, Value)> {
    vec![
        (
            "sb",
            "box",
            json!({"element": "hex8", "lengths": [2.0, 0.1, 0.1], "divisions": [8, 2, 2]}),
        ),
        ("sf", "fan_blade", json!({})),
        // ADR 1564: the blades of the head of F-1082
        ("sr", "bladed_rotor_blade", json!({"passage": true})),
    ]
}

fn file_case(f: &str) -> String {
    format!("[mesh]\nsource = \"file\"\nfile = \"{f}\"\n")
}

/// Q of the registration in the project folder `root` (which holds `cases/cavity.toml`).
fn make_q(root: &Path, s: &McpServer) {
    let m = root.join("meshes");
    std::fs::create_dir_all(&m).unwrap();
    std::fs::copy(data().join("cad_export.msh"), m.join("a.msh")).unwrap();
    std::fs::copy(data().join("solid_blade.msh"), m.join("solid_blade.msh")).unwrap();
    copy_dir(&data().join("rotor_sector"), &m.join("rotor_sector"));
    std::fs::write(root.join("duct.stl"), duct()).unwrap();
    for (name, family, params) in flow_builds().into_iter().chain(solid_builds()) {
        let r = call(
            s,
            "build_mesh",
            json!({"family": family, "params": params, "name": name}),
        );
        assert_eq!(r["isError"], false, "set-up: build_mesh {name}: {r}");
    }
    let sb = native_mesh::read_file(m.join("sb.rcfdmesh")).unwrap();
    let si = NativeMesh {
        solid: sb.solid.clone(),
        ..NativeMesh::default()
    };
    std::fs::write(m.join("si.rcfdmesh"), native_mesh::to_bytes(&si).unwrap()).unwrap();
    let b = std::fs::read(m.join("sb.rcfdmesh")).unwrap();
    std::fs::write(m.join("st.rcfdmesh"), &b[..64]).unwrap();
    std::fs::write(root.join("cases/r6.toml"), file_case("../meshes/r6.rcfdmesh")).unwrap();
}

/// A fresh Q project: (root, server).
fn q(tag: &str) -> (PathBuf, McpServer) {
    let dir = project(&format!("f1158{tag}"));
    let root = Project::open(&dir).unwrap().root().to_path_buf();
    let s = server(&root, Policy::default());
    make_q(&root, &s);
    (root, s)
}

fn inspect_path(s: &McpServer, p: &str) -> Value {
    call(s, "inspect_mesh", json!({ "path": p }))
}

/// The periodic pairs of a mesh's patches, each pair once at its first patch.
fn pairs_of(m: &Mesh) -> Vec<(String, String, bool)> {
    let mut out: Vec<(String, String, bool)> = Vec::new();
    for p in m.patches() {
        if let Some(q) = &p.periodic_with {
            if !out.iter().any(|(a, b, _)| a == q && b == &p.name) {
                out.push((p.name.clone(), q.clone(), p.rotation.is_some()));
            }
        }
    }
    out
}

fn reply_pairs(v: &Value) -> Vec<(String, String, bool)> {
    v.as_array()
        .map(|a| {
            a.iter()
                .map(|x| {
                    (
                        x["patch"].as_str().unwrap_or_default().to_string(),
                        x["partner"].as_str().unwrap_or_default().to_string(),
                        x["rotation"].as_bool().unwrap_or(false),
                    )
                })
                .collect()
        })
        .unwrap_or_default()
}

fn recipe_file(root: &Path, name: &str) -> Value {
    serde_json::from_slice(&std::fs::read(root.join(format!("meshes/{name}.recipe.json"))).unwrap()).unwrap()
}

/// K0: the families built in Q are every build family at the base.
#[test]
fn k0_the_families_built_are_every_build_family() {
    let (_root, s) = q("k0");
    let r = rpc_call(&s, "build_mesh", json!({"family": "nope", "name": "k0"}));
    let msg = r["result"]["structuredContent"]["error"]["data"]["diagnostics"][0]["message"]
        .as_str()
        .unwrap_or_default()
        .to_string();
    let listed: BTreeSet<String> = msg
        .split("valid: ")
        .nth(1)
        .unwrap_or_default()
        .split(';')
        .next()
        .unwrap_or_default()
        .split(", ")
        .map(|x| x.trim().to_string())
        .filter(|x| !x.is_empty())
        .collect();
    let built: BTreeSet<String> = flow_builds()
        .into_iter()
        .chain(solid_builds())
        .map(|(_, f, _)| f.to_string())
        .collect();
    let all = listed == built && built.len() == 23;
    println!(
        "K0: listed {listed:?}, built {built:?} ({} names): {}",
        built.len(),
        met(all)
    );
    assert!(all, "K0 missed");
}

/// F1: the flow families report their recipe file's recipe and the file's own counts and structures.
#[test]
fn f1_flow_families_report_the_file_own() {
    let (root, s) = q("f1");
    let mut bad = 0;
    for (name, family, params) in flow_builds() {
        let rel = format!("meshes/{name}.rcfdmesh");
        let r = ok(&inspect_path(&s, &rel));
        let nm = native_mesh::read_file(root.join(&rel)).unwrap();
        let file_recipe = recipe_file(&root, name);
        let m = nm.mesh.clone().unwrap();
        let i = r["recipe"] == file_recipe && nm.recipe.as_ref() == Some(&r["recipe"]);
        let ii = r["mesh_origin"] == "built";
        let pv = &r["provided"];
        let rc = pv["recipe_counts"].as_object().cloned().unwrap_or_default();
        let want_pairs = pairs_of(&m);
        let iii = nm.provided.recipe_counts.is_empty() == no_counts(family)
            && rc.len() == nm.provided.recipe_counts.len()
            && nm
                .provided
                .recipe_counts
                .iter()
                .all(|(k, v)| rc.get(k).and_then(Value::as_u64) == Some(*v))
            && pv["lattice"].is_null() == (family != "cavity_2d")
            && pv["layer_stack"].is_null() == (family != "box_3d")
            && pv["interface_blocks"].is_null()
            && nm.provided.lattice.is_none() == (family != "cavity_2d")
            && nm.provided.layer_stack.is_none() == (family != "box_3d")
            && nm.provided.interface_blocks.is_none()
            && reply_pairs(&pv["periodic_pairs"]) == want_pairs
            && pv["periodic_pairs"].as_array().map(Vec::len) == Some(want_pairs.len())
            && (!matches!(name, "r6" | "r7") || !want_pairs.is_empty());
        let n = |k: &str| r[k].as_u64();
        let iv = n("cells") == Some(m.n_cells() as u64)
            && n("faces") == Some(m.n_faces() as u64)
            && n("internal_faces") == Some(m.n_internal_faces() as u64)
            && n("boundary_faces") == Some(m.n_boundary_faces() as u64)
            && n("points") == Some(m.n_points() as u64);
        let v = r["source"] == json!({"path": rel, "format": "rcfdmesh"});
        let given = params.as_object().cloned().unwrap_or_default();
        let step = &r["recipe"]["steps"][0];
        let tags = step["params"].as_object().cloned().unwrap_or_default();
        let vi = step["family"] == family
            && !tags.is_empty()
            && tags.iter().all(|(p, t)| t["default"] == json!(!given.contains_key(p)))
            && given.keys().all(|p| tags.contains_key(p));
        let items = [i, ii, iii, iv, v, vi];
        let miss = items.iter().filter(|x| !**x).count();
        bad += miss;
        println!(
            "F1 {name} ({family}): recipe equal {i}, origin {} ({ii}), recipe_counts {:?} = file {:?}, pairs {:?} = file {want_pairs:?} ({iii}), cells {} faces {} internal {} boundary {} points {} = file {} {} {} {} {} ({iv}), source ({v}), family and tags ({vi}): {miss} differing",
            r["mesh_origin"],
            rc,
            nm.provided.recipe_counts,
            reply_pairs(&pv["periodic_pairs"]),
            r["cells"],
            r["faces"],
            r["internal_faces"],
            r["boundary_faces"],
            r["points"],
            m.n_cells(),
            m.n_faces(),
            m.n_internal_faces(),
            m.n_boundary_faces(),
            m.n_points()
        );
    }
    println!(
        "F1: {} builds, {bad} differing items: {}",
        flow_builds().len(),
        met(bad == 0 && flow_builds().len() == 21)
    );
    assert_eq!(flow_builds().len(), 21, "F1: the registered builds");
    assert_eq!(bad, 0, "F1 missed");
}

/// The sets of a solid native file as the registration's D1 lists them: node, element, surface sets in name order.
fn file_sets(nm: &NativeMesh) -> Vec<Value> {
    let s = nm.solid.as_ref().unwrap();
    let mut out = Vec::new();
    for n in s.node_set_names() {
        out.push(json!({"entity": "solid_set", "name": n, "kind": "node", "size": s.node_set(n).unwrap().len()}));
    }
    for n in s.element_set_names() {
        out.push(json!({"entity": "solid_set", "name": n, "kind": "element", "size": s.element_set(n).unwrap().len()}));
    }
    for n in s.surface_set_names() {
        out.push(json!({"entity": "solid_set", "name": n, "kind": "surface", "size": s.surface_set(n).unwrap().len()}));
    }
    out
}

/// Every region of `inspect_mesh {path}` over its pages (limit 500, following `next_offset`); None on an error.
fn all_regions(s: &McpServer, p: &str) -> Option<Vec<Value>> {
    let mut out = Vec::new();
    let mut at = 0u64;
    for _ in 0..100 {
        let r = call(s, "inspect_mesh", json!({"path": p, "offset": at, "limit": 500}));
        if r["isError"] != false {
            return None;
        }
        let v = &r["structuredContent"];
        out.extend(v["regions"].as_array().cloned().unwrap_or_default());
        match v["next_offset"].as_u64() {
            Some(n) => at = n,
            None => return Some(out),
        }
    }
    None
}

/// F2: the solid-only native files are reported with their recipe, provided structures, origin, counts and sets.
#[test]
fn f2_solid_only_files_are_reported_as_the_file_holds() {
    let (root, s) = q("f2");
    let mut bad = 0;
    for (name, origin) in [("sb", "built"), ("sf", "built"), ("si", "imported")] {
        let rel = format!("meshes/{name}.rcfdmesh");
        let raw = inspect_path(&s, &rel);
        let i = raw["isError"] == false;
        let r = raw["structuredContent"].clone();
        let nm = native_mesh::read_file(root.join(&rel)).unwrap();
        let ii = if name == "si" {
            r.get("recipe") == Some(&Value::Null) && nm.recipe.is_none()
        } else {
            r["recipe"] == recipe_file(&root, name) && nm.recipe.as_ref() == Some(&r["recipe"])
        };
        let iii = r["mesh_origin"] == origin;
        let iv = r["provided"]
            == json!({"recipe_counts": {}, "lattice": null, "layer_stack": null, "interface_blocks": null, "periodic_pairs": []})
            && nm.provided.recipe_counts.is_empty()
            && nm.provided.lattice.is_none()
            && nm.provided.layer_stack.is_none()
            && nm.provided.interface_blocks.is_none()
            && nm.mesh.is_none();
        let sm = nm.solid.as_ref().unwrap();
        let blocks: Vec<Value> = sm
            .blocks()
            .iter()
            .map(|b| json!({"kind": b.kind().name(), "elements": b.len()}))
            .collect();
        let want_solid = json!({"nodes": sm.nodes().len(), "elements": sm.n_elements(), "blocks": blocks});
        let v = r["solid"] == want_solid;
        let want_sets = file_sets(&nm);
        let got_sets = all_regions(&s, &rel).unwrap_or_default();
        let kinds: BTreeSet<String> = want_sets
            .iter()
            .map(|x| x["kind"].as_str().unwrap_or_default().to_string())
            .collect();
        let vi =
            got_sets == want_sets && r["regions_total"] == json!(want_sets.len()) && (name != "sb" || kinds.len() == 3);
        let vii = r["source"] == json!({"path": rel, "format": "rcfdmesh"});
        let viii = ["cells", "faces", "points"].iter().all(|k| r.get(*k).is_none());
        let items = [i, ii, iii, iv, v, vi, vii, viii];
        let miss = items.iter().filter(|x| !**x).count();
        bad += miss;
        println!(
            "F2 {name}: result {i}, recipe ({ii}), origin {} ({iii}), provided {} ({iv}), solid {} = file {want_solid} ({v}), sets {} of {} kinds {kinds:?}, regions_total {} ({vi}), source ({vii}), no fv keys ({viii}): {miss} differing{}",
            r["mesh_origin"],
            r["provided"],
            r["solid"],
            got_sets.len(),
            want_sets.len(),
            r["regions_total"],
            if i { String::new() } else { format!("; reply {raw}") }
        );
    }
    println!("F2: 3 files, {bad} differing items: {}", met(bad == 0));
    assert_eq!(bad, 0, "F2 missed");
}

/// F3: `list_meshes` gives the origin of every build family's file and nothing new on the other rows.
#[test]
fn f3_list_meshes_gives_the_origin_of_every_family() {
    let (_root, s) = q("f3");
    let l = ok(&call(&s, "list_meshes", json!({"limit": 100})));
    let rows = l["meshes"].as_array().cloned().unwrap_or_default();
    let mut want: BTreeMap<String, Value> = flow_builds()
        .into_iter()
        .chain(solid_builds())
        .map(|(n, _, _)| (format!("meshes/{n}.rcfdmesh"), json!("built")))
        .collect();
    want.insert("meshes/si.rcfdmesh".into(), json!("imported"));
    want.insert("meshes/st.rcfdmesh".into(), Value::Null);
    let five: BTreeSet<&str> = ["path", "kind", "bytes", "files", "used_by"].into_iter().collect();
    let (mut origins_ok, mut others_bad) = (0, Vec::new());
    for r in &rows {
        let p = r["path"].as_str().unwrap_or_default();
        let keys: BTreeSet<&str> = r.as_object().unwrap().keys().map(|k| k.as_str()).collect();
        match want.get(p) {
            Some(o) => {
                let mut k6 = five.clone();
                k6.insert("origin");
                if keys == k6 && &r["origin"] == o {
                    origins_ok += 1;
                } else {
                    println!("F3 row {p}: {r}");
                }
            }
            None if keys != five => others_bad.push(p.to_string()),
            None => {}
        }
    }
    let r6 = rows.iter().find(|r| r["path"] == "meshes/r6.rcfdmesh");
    let used = r6.is_some_and(|r| r["used_by"] == json!(["cases/r6.toml"]));
    let all = origins_ok == 26 && want.len() == 26 && others_bad.is_empty() && used;
    println!(
        "F3: {} rows (total {}), {origins_ok} of 26 origins as stated, other rows with another key {:?}, r6 used_by {}: {}",
        rows.len(),
        l["total"],
        others_bad,
        r6.map(|r| r["used_by"].clone()).unwrap_or(Value::Null),
        met(all)
    );
    assert!(all, "F3 missed");
}

/// F4: the case form on a built mesh of a new family reports what the path form reports.
#[test]
fn f4_a_case_on_a_new_family_reports_the_same() {
    let (_root, s) = q("f4");
    let c = ok(&call(&s, "inspect_mesh", json!({"case": "cases/r6.toml"})));
    let p = ok(&inspect_path(&s, "meshes/r6.rcfdmesh"));
    let same: Vec<bool> = NEW_KEYS.iter().map(|k| !c[*k].is_null() && c[*k] == p[*k]).collect();
    let all = same.iter().all(|x| *x);
    println!(
        "F4: origin {} / {}, recipe equal {}, provided equal {}: {}",
        c["mesh_origin"],
        p["mesh_origin"],
        same[1],
        same[2],
        met(all)
    );
    assert!(all, "F4 missed");
}

/// The calls of F1 to F4 with their `structuredContent` texts.
fn f_calls(s: &McpServer) -> Vec<(String, usize)> {
    let mut out = Vec::new();
    let mut take = |label: String, v: Value| out.push((label, serde_json::to_string(&ok(&v)).unwrap().len()));
    for (name, _, _) in flow_builds().into_iter().chain(solid_builds()) {
        let p = format!("meshes/{name}.rcfdmesh");
        take(p.clone(), inspect_path(s, &p));
    }
    take("meshes/si.rcfdmesh".into(), inspect_path(s, "meshes/si.rcfdmesh"));
    take(
        "cases/r6.toml".into(),
        call(s, "inspect_mesh", json!({"case": "cases/r6.toml"})),
    );
    take("list_meshes".into(), call(s, "list_meshes", json!({})));
    out
}

/// F5: every reply of F1 to F4 stays under the budget.
#[test]
fn f5_replies_stay_under_the_budget() {
    let (_root, s) = q("f5");
    let sizes = f_calls(&s);
    let worst = sizes.iter().map(|(_, n)| *n).max().unwrap_or(0);
    let all = sizes.iter().all(|(_, n)| *n <= BUDGET);
    println!("F5: {sizes:?}; largest {worst} bytes, limit {BUDGET}: {}", met(all));
    assert!(all, "F5 missed");
}

/// F6: a truncated solid native file is refused with its place.
#[test]
fn f6_a_truncated_solid_file_is_refused_with_its_place() {
    let (_root, s) = q("f6");
    let r = inspect_path(&s, "meshes/st.rcfdmesh");
    let e = &r["structuredContent"]["error"];
    let msg = e["message"].as_str().unwrap_or_default();
    let all = r["isError"] == true && e["code"] == 1003 && msg.contains("meshes/st.rcfdmesh");
    println!(
        "F6: isError {}, code {}, message {msg:?}: {}",
        r["isError"],
        e["code"],
        met(all)
    );
    assert!(all, "F6 missed");
}

/// F7: the inspect and list calls write nothing.
#[test]
fn f7_inspect_and_list_write_nothing() {
    let (root, s) = q("f7");
    let before = snapshot(&root);
    let _ = f_calls(&s);
    let _ = inspect_path(&s, "meshes/st.rcfdmesh");
    let after = snapshot(&root);
    let changed: Vec<&String> = before
        .keys()
        .chain(after.keys())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .filter(|k| before.get(*k) != after.get(*k))
        .collect();
    println!(
        "F7: {} files, changed {changed:?}: {}",
        after.len(),
        met(changed.is_empty())
    );
    assert!(changed.is_empty(), "F7 missed");
}

/// The set E, less the three calls that name solid-only files: (label, tool, args).
fn e_other_calls() -> Vec<(String, &'static str, Value)> {
    let mut v = vec![
        ("list_meshes {}".to_string(), "list_meshes", json!({})),
        ("list_meshes {limit: 1}".to_string(), "list_meshes", json!({"limit": 1})),
    ];
    let mut paths: Vec<String> = flow_builds()
        .into_iter()
        .map(|(n, _, _)| format!("meshes/{n}.rcfdmesh"))
        .collect();
    for p in [
        "meshes/a.msh",
        "meshes/solid_blade.msh",
        "meshes/rotor_sector",
        "meshes/st.rcfdmesh",
        "meshes/sb.recipe.json",
    ] {
        paths.push(p.to_string());
    }
    for p in paths {
        v.push((format!("inspect_mesh path {p}"), "inspect_mesh", json!({ "path": p })));
    }
    for c in ["cases/cavity.toml", "cases/r6.toml"] {
        v.push((format!("inspect_mesh case {c}"), "inspect_mesh", json!({ "case": c })));
    }
    v
}

/// The three calls of the set E that name solid-only files.
fn e_solid_calls() -> Vec<(String, &'static str, Value)> {
    ["sb", "sf", "si"]
        .iter()
        .map(|n| {
            let p = format!("meshes/{n}.rcfdmesh");
            (
                format!("inspect_mesh path {p} (solid only)"),
                "inspect_mesh",
                json!({ "path": p }),
            )
        })
        .collect()
}

fn has_solid(sc: &Value) -> bool {
    sc.get("solid").is_some()
        || sc["regions"]
            .as_array()
            .is_some_and(|a| a.iter().any(|x| x["entity"] == "solid_set"))
}

/// D0: no reply that names no solid-only file gains the key `solid` or a region of entity `solid_set`.
#[test]
fn d0_no_other_reply_gains_a_solid_key() {
    let (_root, s) = q("d0");
    let mut calls = e_other_calls();
    for (name, _, _) in flow_builds() {
        let p = format!("meshes/{name}.rcfdmesh");
        calls.push((format!("F1 {p}"), "inspect_mesh", json!({ "path": p })));
    }
    calls.push(("F3 list_meshes".into(), "list_meshes", json!({})));
    calls.push((
        "F4 cases/r6.toml".into(),
        "inspect_mesh",
        json!({"case": "cases/r6.toml"}),
    ));
    let mut bad = Vec::new();
    for (label, tool, args) in &calls {
        let r = rpc_call(&s, tool, args.clone());
        if has_solid(&r["result"]["structuredContent"]) {
            bad.push(label.clone());
        }
    }
    println!(
        "D0: {} replies; with a solid key or region: {bad:?}: {}",
        calls.len(),
        met(bad.is_empty())
    );
    assert!(bad.is_empty(), "D0 missed");
}

/// D1 (record): the replies of the set E against those of the base commit, made by this test in the same fixed folder.
#[test]
#[ignore = "a record against the base commit's replies: run with F1158_REPLIES (and F1158_BASE to compare)"]
fn d1_other_replies_keep_their_bytes_against_the_base() {
    let out = std::env::var("F1158_REPLIES").expect("F1158_REPLIES names the file the replies are written to");
    let top = std::env::temp_dir().join("rcfd-f1158-d1");
    let _ = std::fs::remove_dir_all(&top);
    let dir = top.join("proj");
    Project::create(&dir, "f1158d1", "test").unwrap();
    std::fs::write(dir.join("cases/cavity.toml"), cavity(12, 30)).unwrap();
    let root = Project::open(&dir).unwrap().root().to_path_buf();
    let s = server(&root, Policy::default());
    make_q(&root, &s);
    // (label, whole response text, solid only)
    let mut replies: Vec<(String, String, bool)> = Vec::new();
    for (label, tool, args) in e_other_calls() {
        replies.push((label, serde_json::to_string(&rpc_call(&s, tool, args)).unwrap(), false));
    }
    for (label, tool, args) in e_solid_calls() {
        replies.push((label, serde_json::to_string(&rpc_call(&s, tool, args)).unwrap(), true));
    }
    let _ = std::fs::remove_dir_all(&top);
    let record: Value = replies
        .iter()
        .map(|(l, t, so)| json!({"label": l, "text": t, "solid_only": so}))
        .collect();
    std::fs::write(&out, serde_json::to_string_pretty(&record).unwrap()).unwrap();
    let Ok(base_file) = std::env::var("F1158_BASE") else {
        println!("D1: {} replies recorded in {out}; nothing compared", replies.len());
        return;
    };
    let base: Vec<Value> = serde_json::from_slice(&std::fs::read(&base_file).unwrap()).unwrap();
    let n = replies.len();
    let mut bad = Vec::new();
    for (i, (label, text, solid_only)) in replies.iter().enumerate() {
        let Some(b) = base.get(i).filter(|b| b["label"] == json!(label)) else {
            bad.push(format!("{label}: not in the base record"));
            continue;
        };
        let bt = b["text"].as_str().unwrap_or_default();
        let ok_row = if *solid_only {
            let bv: Value = serde_json::from_str(bt).unwrap_or(Value::Null);
            let hv: Value = serde_json::from_str(text).unwrap_or(Value::Null);
            let be = &bv["result"]["structuredContent"]["error"];
            let base_refused = bv["result"]["isError"] == true
                && be["code"] == 1003
                && be["message"]
                    .as_str()
                    .is_some_and(|m| m.contains("holds a solid mesh only"));
            let head_result = hv["result"]["isError"] == false;
            println!(
                "D1 {label}: base refused with 1003 and the solid-only message {base_refused}, head a result {head_result}"
            );
            base_refused && head_result
        } else {
            let equal = bt == text;
            println!(
                "D1 {label}: {} bytes here, {} at the base, bytes compared: {}",
                text.len(),
                bt.len(),
                met(equal)
            );
            equal
        };
        if !ok_row {
            bad.push(label.clone());
        }
    }
    let all = bad.is_empty() && base.len() == n;
    println!(
        "D1: {n} replies, {} in the base record, differing {bad:?}: {}",
        base.len(),
        met(all)
    );
    assert!(all, "D1 missed");
}
