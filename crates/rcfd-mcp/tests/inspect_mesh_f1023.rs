//! ADR 0938 (F-1023): `inspect_mesh`, the read-only region inventory of a project mesh with suggested roles and their
//! evidence. Checks C1 to C11 of the registration (C12 is the unit test `page_cuts_to_the_budget` of
//! `rcfd_workspace::inventory`). The meshes are the evaluation set of F-1022 (ADR 0935), copied into a fresh project's
//! `meshes/`, a two-zone cavity written there by `rcfd_io::openfoam::write_dir`, and the generator case
//! `cases/cavity.toml`. The mesh's own sums are taken here from the mesh as its reader returns it, never through the
//! inventory.

mod common;

use common::*;
use rcfd_api::case::Case;
use rcfd_api::service::{Service, ServiceConfig};
use rcfd_io::region_roles::{parse_truth, score, Assignment, Role, FEATURES, KINDS};
use rcfd_mcp::policy::Policy;
use rcfd_mcp::McpServer;
use rcfd_workspace::project::Project;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

const PROJECT_GOLDEN: &str = include_str!("golden/tools_list_project_f270.json");
const DEFAULT_GOLDEN: &str = include_str!("golden/tools_list_default.json");
const EVAL: [&str; 4] = ["rotor_sector", "rotor_stator_360", "solid_blade", "cad_export"];
const BUDGET: usize = 36_000;

fn data() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../rcfd-io/tests/data/region_roles")
}

/// The project path of an eval mesh.
fn mesh_path(name: &str) -> String {
    if data().join(name).is_dir() {
        format!("meshes/{name}")
    } else {
        format!("meshes/{name}.msh")
    }
}

/// The eval mesh as its reader returns it.
fn read_eval(name: &str) -> rcfd_mesh::Mesh {
    let d = data().join(name);
    if d.is_dir() {
        rcfd_io::openfoam::read_dir(&d).unwrap()
    } else {
        rcfd_io::read_msh_with_notes(data().join(format!("{name}.msh")))
            .unwrap()
            .0
    }
}

/// The cavity case's mesh, built as the project builds it.
fn cavity_mesh(root: &Path) -> rcfd_mesh::Mesh {
    let text = std::fs::read_to_string(root.join("cases/cavity.toml")).unwrap();
    let case = Case::parse_toml_with(&text, &root.join("cases"), Some(root)).unwrap();
    rcfd_api::sim::build_mesh(&case).unwrap()
}

/// The cavity with cell zones `left` and `right` (cell centres below and at or above the middle of x).
fn two_zone_mesh(root: &Path) -> rcfd_mesh::Mesh {
    let mut m = cavity_mesh(root);
    let xs: Vec<f64> = m.points().iter().map(|p| p[0]).collect();
    let mid = 0.5 * (xs.iter().cloned().fold(f64::MAX, f64::min) + xs.iter().cloned().fold(f64::MIN, f64::max));
    let (left, right): (Vec<usize>, Vec<usize>) = (0..m.n_cells()).partition(|&c| m.cell_centres()[c][0] < mid);
    m.add_cell_zone("left", left).unwrap();
    m.add_cell_zone("right", right).unwrap();
    m
}

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for e in std::fs::read_dir(from).unwrap().flatten() {
        std::fs::copy(e.path(), to.join(e.file_name())).unwrap();
    }
}

/// A project with the eval meshes and `meshes/two_zones` under `meshes/` and `cases/cavity.toml`; its root.
fn setup(name: &str) -> PathBuf {
    let dir = project(&format!("f1023{name}"));
    let root = Project::open(&dir).unwrap().root().to_path_buf();
    std::fs::create_dir_all(root.join("meshes")).unwrap();
    for n in EVAL {
        let d = data().join(n);
        if d.is_dir() {
            copy_dir(&d, &root.join("meshes").join(n));
        } else {
            std::fs::copy(data().join(format!("{n}.msh")), root.join(format!("meshes/{n}.msh"))).unwrap();
        }
    }
    let tz = two_zone_mesh(&root);
    rcfd_io::openfoam::write_dir(&tz, root.join("meshes/two_zones")).unwrap();
    root
}

/// Every page of `args` at `limit`, joined: (the first page, all regions, page text sizes, next_offsets).
fn all_pages(s: &McpServer, mut args: Value, limit: u64) -> (Value, Vec<Value>, Vec<usize>, Vec<Value>) {
    args["limit"] = json!(limit);
    let (mut first, mut regions, mut sizes, mut nexts) = (None, Vec::new(), Vec::new(), Vec::new());
    let mut offset = 0u64;
    loop {
        args["offset"] = json!(offset);
        let r = call(s, "inspect_mesh", args.clone());
        sizes.push(result_bytes(&r));
        let v = ok(&r);
        regions.extend(v["regions"].as_array().unwrap().iter().cloned());
        nexts.push(v["next_offset"].clone());
        let next = v["next_offset"].as_u64();
        if first.is_none() {
            first = Some(v);
        }
        match next {
            Some(n) => offset = n,
            None => break,
        }
        assert!(nexts.len() < 1000, "pages do not end");
    }
    (first.unwrap(), regions, sizes, nexts)
}

/// The full region list (one page of 500).
fn full(s: &McpServer, args: Value) -> (Value, Vec<Value>) {
    let (first, regions, _, _) = all_pages(s, args, 500);
    (first, regions)
}

fn by_name<'a>(regions: &'a [Value], name: &str) -> &'a Value {
    regions
        .iter()
        .find(|r| r["name"] == name)
        .unwrap_or_else(|| panic!("no region {name}"))
}

fn v3(v: &Value) -> [f64; 3] {
    let a = v.as_array().unwrap_or_else(|| panic!("not a vector: {v}"));
    [a[0].as_f64().unwrap(), a[1].as_f64().unwrap(), a[2].as_f64().unwrap()]
}

fn met(ok: bool) -> &'static str {
    if ok {
        "met"
    } else {
        "MISSED"
    }
}

/// The inputs of C1 and C3: (label, arguments, the mesh as its reader or the case build gives it).
fn inputs(root: &Path) -> Vec<(String, Value, rcfd_mesh::Mesh)> {
    let mut v: Vec<(String, Value, rcfd_mesh::Mesh)> = EVAL
        .iter()
        .map(|n| (n.to_string(), json!({"path": mesh_path(n)}), read_eval(n)))
        .collect();
    v.push((
        "cavity case".into(),
        json!({"case": "cases/cavity.toml"}),
        cavity_mesh(root),
    ));
    v
}

fn expected_names(m: &rcfd_mesh::Mesh) -> Vec<(String, String)> {
    let mut v: Vec<(String, String)> = m
        .cell_zones()
        .iter()
        .map(|z| ("cell_zone".into(), z.name.clone()))
        .collect();
    v.extend(m.patches().iter().map(|p| ("patch".into(), p.name.clone())));
    v.extend(m.face_zones().iter().map(|z| ("face_zone".into(), z.name.clone())));
    v
}

fn body_c1(s: &McpServer, root: &Path) -> bool {
    let mut all = true;
    for (label, args, mesh) in inputs(root) {
        let (first, regions, sizes, nexts) = all_pages(s, args, 3);
        let got: Vec<(String, String)> = regions
            .iter()
            .map(|r| {
                (
                    r["entity"].as_str().unwrap().to_string(),
                    r["name"].as_str().unwrap().to_string(),
                )
            })
            .collect();
        let want = expected_names(&mesh);
        let names_ok = got == want;
        let node_sets = regions.iter().filter(|r| r["entity"] == "node_set").count();
        let note_ok = first["node_sets_note"]
            .as_str()
            .is_some_and(|t| t.contains("no node sets"));
        let max_size = sizes.iter().copied().max().unwrap_or(0);
        let last_only = nexts
            .iter()
            .enumerate()
            .all(|(i, n)| n.is_null() == (i + 1 == nexts.len()));
        let total_ok = first["regions_total"] == json!(want.len());
        let ok = names_ok && node_sets == 0 && note_ok && max_size <= BUDGET && last_only && total_ok;
        println!(
            "C1 {label}: {} regions in {} pages (want {}), names equal {names_ok}, node sets {node_sets} (note {note_ok}), largest page {max_size} bytes (limit {BUDGET}), next_offset null on the last only {last_only}: {}",
            regions.len(),
            nexts.len(),
            want.len(),
            met(ok)
        );
        all &= ok;
    }
    all
}

const FIELDS: [&str; 15] = [
    "entity",
    "name",
    "kind",
    "tag",
    "dimension",
    "counts",
    "centroid",
    "bbox",
    "normal",
    "radial",
    "axial",
    "revolution",
    "bounds",
    "suggestions",
    "tag_source",
];

fn body_c2(s: &McpServer, root: &Path) -> bool {
    let mut all = true;
    let mut fields_ok = true;
    for (label, args, _) in inputs(root) {
        let (_, regions) = full(s, args);
        for r in &regions {
            let missing: Vec<&str> = FIELDS.iter().copied().filter(|k| r.get(*k).is_none()).collect();
            let measure = r.get("volume").is_some() || r.get("area").is_some();
            if !missing.is_empty() || !measure {
                println!(
                    "C2 {label} {}: missing {missing:?}, volume or area {measure}",
                    r["name"]
                );
                fields_ok = false;
            }
        }
    }
    println!("C2 fields on every region: {}", met(fields_ok));
    all &= fields_ok;
    let (_, cad) = full(s, json!({"path": mesh_path("cad_export")}));
    let mut cad_ok = true;
    for r in &cad {
        let name = r["name"].as_str().unwrap();
        let want: i64 = name.rsplit('_').next().unwrap().parse().unwrap();
        cad_ok &= r["tag"] == json!(want) && r["tag_source"] == "elementary";
    }
    println!(
        "C2 cad_export: {} regions, each tag the integer of its name (elementary): {}",
        cad.len(),
        met(cad_ok)
    );
    let (_, blade) = full(s, json!({"path": mesh_path("solid_blade")}));
    let tags: Vec<(String, Value, Value)> = blade
        .iter()
        .map(|r| {
            (
                r["name"].as_str().unwrap().to_string(),
                r["tag"].clone(),
                r["tag_source"].clone(),
            )
        })
        .collect();
    let blade_ok = [("blade", 1), ("root", 2), ("wetted", 3)].iter().all(|(n, t)| {
        tags.iter()
            .any(|(m, tag, src)| m == n && *tag == json!(t) && *src == "physical")
    });
    println!(
        "C2 solid_blade tags {tags:?} (want blade 1, root 2, wetted 3, physical): {}",
        met(blade_ok)
    );
    let mut null_ok = true;
    for args in [
        json!({"path": mesh_path("rotor_sector")}),
        json!({"path": mesh_path("rotor_stator_360")}),
        json!({"path": "meshes/two_zones"}),
        json!({"case": "cases/cavity.toml"}),
    ] {
        let (_, regions) = full(s, args);
        null_ok &= regions.iter().all(|r| r["tag"].is_null() && r["tag_source"].is_null());
    }
    println!("C2 OpenFOAM and generator meshes: every tag null: {}", met(null_ok));
    all && cad_ok && blade_ok && null_ok
}

fn diag(m: &rcfd_mesh::Mesh) -> f64 {
    let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]);
    for p in m.points() {
        for k in 0..3 {
            lo[k] = lo[k].min(p[k]);
            hi[k] = hi[k].max(p[k]);
        }
    }
    (0..3).map(|k| (hi[k] - lo[k]).powi(2)).sum::<f64>().sqrt()
}

/// (faces, distinct nodes, area, area-weighted centroid, bbox) of a face list, from the mesh's accessors.
fn face_sums(m: &rcfd_mesh::Mesh, faces: &[usize]) -> (usize, usize, f64, [f64; 3], [f64; 3], [f64; 3]) {
    let mut nodes = BTreeSet::new();
    let (mut area, mut c) = (0.0, [0.0; 3]);
    for &f in faces {
        let a = m.face_area(f);
        area += a;
        for k in 0..3 {
            c[k] += a * m.face_centres()[f][k];
        }
        nodes.extend(m.face_points(f).iter().copied());
    }
    let (lo, hi) = node_box(m, &nodes);
    (faces.len(), nodes.len(), area, c.map(|x| x / area), lo, hi)
}

fn node_box(m: &rcfd_mesh::Mesh, nodes: &BTreeSet<usize>) -> ([f64; 3], [f64; 3]) {
    let (mut lo, mut hi) = ([f64::MAX; 3], [f64::MIN; 3]);
    for &n in nodes {
        for k in 0..3 {
            lo[k] = lo[k].min(m.points()[n][k]);
            hi[k] = hi[k].max(m.points()[n][k]);
        }
    }
    (lo, hi)
}

fn rel(a: f64, b: f64) -> f64 {
    (a - b).abs() / b.abs().max(f64::MIN_POSITIVE)
}

fn dist(a: [f64; 3], b: [f64; 3]) -> f64 {
    (0..3).map(|k| (a[k] - b[k]).powi(2)).sum::<f64>().sqrt()
}

fn body_c3(s: &McpServer, root: &Path) -> bool {
    let mut all = true;
    for (label, args, m) in inputs(root) {
        let (first, regions) = full(s, args);
        let l = diag(&m);
        let (mut count_bad, mut worst, mut worst_c, mut box_bad) = (0usize, 0.0f64, 0.0f64, 0usize);
        for r in &regions {
            let name = r["name"].as_str().unwrap();
            let (counts, measure, c, lo, hi) = match r["entity"].as_str().unwrap() {
                "patch" => {
                    let p = m.patch(name).unwrap();
                    let faces: Vec<usize> = p.faces().collect();
                    let (nf, nn, a, c, lo, hi) = face_sums(&m, &faces);
                    (
                        json!({"faces": nf, "nodes": nn}),
                        (r["area"].as_f64().unwrap(), a),
                        c,
                        lo,
                        hi,
                    )
                }
                "face_zone" => {
                    let z = m.face_zones().iter().find(|z| z.name == name).unwrap();
                    let (nf, nn, a, c, lo, hi) = face_sums(&m, &z.ids);
                    (
                        json!({"faces": nf, "nodes": nn}),
                        (r["area"].as_f64().unwrap(), a),
                        c,
                        lo,
                        hi,
                    )
                }
                _ => {
                    let z = m.cell_zone(name).unwrap();
                    let (mut v, mut c, mut faces, mut nodes) = (0.0, [0.0; 3], BTreeSet::new(), BTreeSet::new());
                    for &cell in &z.ids {
                        let vol = m.cell_volumes()[cell];
                        v += vol;
                        for k in 0..3 {
                            c[k] += vol * m.cell_centres()[cell][k];
                        }
                        for &f in m.cell_faces(cell) {
                            faces.insert(f);
                            nodes.extend(m.face_points(f).iter().copied());
                        }
                    }
                    let (lo, hi) = node_box(&m, &nodes);
                    (
                        json!({"cells": z.ids.len(), "faces": faces.len(), "nodes": nodes.len()}),
                        (r["volume"].as_f64().unwrap(), v),
                        c.map(|x| x / v),
                        lo,
                        hi,
                    )
                }
            };
            if r["counts"] != counts {
                println!("C3 {label} {name}: counts {} against {counts}", r["counts"]);
                count_bad += 1;
            }
            worst = worst.max(rel(measure.0, measure.1));
            worst_c = worst_c.max(dist(v3(&r["centroid"]), c) / l);
            if v3(&r["bbox"]["min"]) != lo || v3(&r["bbox"]["max"]) != hi {
                box_bad += 1;
            }
        }
        let patch_faces: u64 = regions
            .iter()
            .filter(|r| r["entity"] == "patch")
            .map(|r| r["counts"]["faces"].as_u64().unwrap())
            .sum();
        let bf_ok = first["boundary_faces"] == json!(patch_faces) && patch_faces as usize == m.n_boundary_faces();
        let ok = count_bad == 0 && worst <= 1e-12 && worst_c <= 1e-12 && box_bad == 0 && bf_ok;
        println!(
            "C3 {label}: {} regions, counts differing {count_bad}, worst area or volume relative difference {worst:e} (limit 1e-12), worst centroid distance / L {worst_c:e} (limit 1e-12), boxes differing {box_bad}, patch faces {patch_faces} = boundary faces {}: {}",
            regions.len(),
            m.n_boundary_faces(),
            met(ok)
        );
        all &= ok;
    }
    all
}

fn body_c4(s: &McpServer, _root: &Path) -> bool {
    let (_, rs) = full(s, json!({"path": mesh_path("rotor_stator_360")}));
    let n_in = v3(&by_name(&rs, "inlet")["normal"]);
    let n_out = v3(&by_name(&rs, "outlet")["normal"]);
    let near = |a: [f64; 3], b: [f64; 3]| dist(a, b) <= 1e-12;
    let normals_ok = (near(n_in, [0.0, 0.0, -1.0]) && near(n_out, [0.0, 0.0, 1.0]))
        || (near(n_in, [0.0, 0.0, 1.0]) && near(n_out, [0.0, 0.0, -1.0]));
    println!(
        "C4 rotor_stator_360 normals: inlet {n_in:?}, outlet {n_out:?} (limit 1e-12 from -z and +z): {}",
        met(normals_ok)
    );
    let mut radial_ok = true;
    for (name, r) in [
        ("hub", 0.05),
        ("casing", 0.15),
        ("rotor_interface", 0.10),
        ("stator_interface", 0.10),
    ] {
        let g = &by_name(&rs, name)["radial"];
        let (lo, hi) = (g["min"].as_f64().unwrap(), g["max"].as_f64().unwrap());
        let ok = rel(lo, r) <= 1e-12 && rel(hi, r) <= 1e-12;
        println!("C4 {name} radial [{lo:e}, {hi:e}] (want {r} to 1e-12): {}", met(ok));
        radial_ok &= ok;
    }
    let (_, sec) = full(s, json!({"path": mesh_path("rotor_sector")}));
    let blade_null = by_name(&sec, "blade")["normal"].is_null();
    println!(
        "C4 rotor_sector blade normal null (negative control): {}",
        met(blade_null)
    );
    normals_ok && radial_ok && blade_null
}

fn mrf_measure(m: &rcfd_mesh::Mesh, zone: &str, origin: [f64; 3]) -> f64 {
    let z = m.cell_zone(zone).unwrap();
    let mut mask = vec![false; m.n_cells()];
    for &c in &z.ids {
        mask[c] = true;
    }
    let geom = rcfd_fv::geometry::FvGeometry::new(std::sync::Arc::new(m.clone())).unwrap();
    let mrf = rcfd_fv::sources::MrfZone {
        origin,
        axis: [0.0, 0.0, 1.0],
        omega: 3.0,
        cyclic_seams: false,
    };
    mrf.worst_non_axisymmetry(&geom, &mask).0
}

fn body_c5(s: &McpServer, root: &Path) -> bool {
    body_c5_with(s, root, |m| m)
}

/// Amendment 1: the mesh as read with every `Cyclic` patch turned `Generic` and its pair cleared, the reference geometry
/// of the corrected C5 (with `cyclic_seams` false the MRF measure does not use the pair).
fn decyclic(m: rcfd_mesh::Mesh) -> rcfd_mesh::Mesh {
    let mut t = m.topology().clone();
    for p in &mut t.patches {
        if p.kind == rcfd_mesh::PatchKind::Cyclic {
            p.kind = rcfd_mesh::PatchKind::Generic;
            p.periodic_with = None;
            p.rotation = None;
        }
    }
    rcfd_mesh::Mesh::from_topology(t).unwrap()
}

fn body_c5_corrected(s: &McpServer, root: &Path) -> bool {
    body_c5_with(s, root, decyclic)
}

fn body_c5_with(s: &McpServer, _root: &Path, prep: fn(rcfd_mesh::Mesh) -> rcfd_mesh::Mesh) -> bool {
    let mut all = true;
    for (mesh, origin) in [
        ("rotor_sector", [0.0, 0.0, 0.0]),
        ("rotor_stator_360", [0.0, 0.0, 0.0]),
        ("rotor_stator_360", [0.01, 0.0, 0.0]),
    ] {
        let m = prep(read_eval(mesh));
        let (_, regions) = full(s, json!({"path": mesh_path(mesh), "origin": origin}));
        for z in m.cell_zones() {
            let got = by_name(&regions, &z.name)["revolution"].as_f64().unwrap();
            let want = mrf_measure(&m, &z.name, origin);
            let ok = (got - want).abs() <= 1e-12;
            println!("C5 {mesh} origin {origin:?} zone {}: inventory {got:e}, MRF check {want:e}, difference {:e} (limit 1e-12): {}", z.name, (got - want).abs(), met(ok));
            all &= ok;
        }
    }
    let (_, rs) = full(s, json!({"path": mesh_path("rotor_stator_360")}));
    let mut zero_ok = true;
    for name in [
        "hub",
        "casing",
        "rotor_interface",
        "stator_interface",
        "inlet",
        "outlet",
        "rotor",
        "stator",
    ] {
        let v = by_name(&rs, name)["revolution"].as_f64().unwrap();
        println!("C6 rotor_stator_360 {name} revolution {v:e} (limit 1e-12)");
        zero_ok &= v <= 1e-12;
    }
    println!("C6 surfaces of revolution about +z: {}", met(zero_ok));
    let (_, rx) = full(
        s,
        json!({"path": mesh_path("rotor_stator_360"), "axis": [1.0, 0.0, 0.0]}),
    );
    let hub_x = by_name(&rx, "hub")["revolution"].as_f64().unwrap();
    let (_, sec) = full(s, json!({"path": mesh_path("rotor_sector")}));
    let blade = by_name(&sec, "blade")["revolution"].as_f64().unwrap();
    let neg_ok = hub_x > 1e-3 && blade > 1e-3;
    println!(
        "C6 negative controls: hub about +x {hub_x:e}, rotor_sector blade {blade:e} (each > 1e-3): {}",
        met(neg_ok)
    );
    all && zero_ok && neg_ok
}

fn bound_zones(r: &Value) -> Vec<String> {
    r["bounds"]
        .as_array()
        .unwrap()
        .iter()
        .map(|b| b["zone"].as_str().unwrap().to_string())
        .collect()
}

fn body_c6(s: &McpServer, root: &Path) -> bool {
    let (first, rs) = full(s, json!({"path": mesh_path("rotor_stator_360")}));
    let ri = bound_zones(by_name(&rs, "rotor_interface"));
    let si = bound_zones(by_name(&rs, "stator_interface"));
    let inlet = bound_zones(by_name(&rs, "inlet"));
    let inter = first["interfaces"].as_array().unwrap().len();
    let a_ok = ri == ["rotor"] && si == ["stator"] && inlet == ["rotor", "stator"] && inter == 0;
    println!("C7 rotor_stator_360: rotor_interface bounds {ri:?}, stator_interface {si:?}, inlet {inlet:?}, interfaces {inter}: {}", met(a_ok));
    let m = two_zone_mesh(root);
    let z = |c: usize| m.cell_zone("left").unwrap().ids.binary_search(&c).is_ok();
    let (mut n, mut area) = (0, 0.0);
    for f in 0..m.n_internal_faces() {
        if z(m.owner()[f]) != z(m.neighbour()[f]) {
            n += 1;
            area += m.face_area(f);
        }
    }
    let (first, _) = full(s, json!({"path": "meshes/two_zones"}));
    let list = first["interfaces"].as_array().unwrap();
    let b_ok = list.len() == 1
        && list[0]["zones"] == json!(["left", "right"])
        && list[0]["faces"] == json!(12)
        && n == 12
        && rel(list[0]["area"].as_f64().unwrap(), area) <= 1e-12;
    println!(
        "C7 two_zones: interfaces {} (test's count {n}, area {area:e}): {}",
        Value::Array(list.clone()),
        met(b_ok)
    );
    a_ok && b_ok
}

fn body_c7(s: &McpServer, _root: &Path) -> bool {
    let (mut ev_ok, mut sum_ok) = (true, true);
    let (mut tc, mut tw, mut tm, mut tn) = (0, 0, 0, 0);
    for name in EVAL {
        let truth = parse_truth(&std::fs::read_to_string(data().join(format!("{name}.truth.json"))).unwrap()).unwrap();
        let (_, regions) = full(s, json!({"path": mesh_path(name)}));
        let mut a = Assignment::new();
        for r in &regions {
            for sg in r["suggestions"].as_array().unwrap() {
                let good = sg["evidence"].as_object().is_some_and(|o| !o.is_empty())
                    && sg["applied"] == false
                    && KINDS.contains(&sg["kind"].as_str().unwrap_or(""))
                    && FEATURES.contains(&sg["feature"].as_str().unwrap_or(""));
                if !good {
                    println!("C8 {name} {}: suggestion {sg}", r["name"]);
                }
                ev_ok &= good;
            }
            if let Some(sg) = r["suggestions"].as_array().unwrap().first() {
                a.insert(
                    r["name"].as_str().unwrap().to_string(),
                    Role {
                        kind: sg["kind"].as_str().unwrap().into(),
                        feature: sg["feature"].as_str().unwrap().into(),
                        partner: sg["partner"].as_str().map(String::from),
                    },
                );
            }
        }
        let sc = score(&truth, &a);
        print!("C8 {name}:\n{}", sc.report());
        sum_ok &= sc.correct + sc.wrong + sc.missing == truth.regions.len();
        tc += sc.correct;
        tw += sc.wrong;
        tm += sc.missing;
        tn += truth.regions.len();
    }
    println!(
        "C8 over the four: correct {tc} wrong {tw} missing {tm} of {tn}, share {} (recorded, no limit); evidence on every suggestion: {}; counts sum: {}",
        tc as f64 / tn as f64,
        met(ev_ok),
        met(sum_ok)
    );
    ev_ok && sum_ok
}

fn server_ro(root: &Path) -> McpServer {
    let cfg = ServiceConfig {
        root: Some(root.to_path_buf()),
        ..Default::default()
    };
    McpServer::new(Service::new(cfg), Policy::read_only())
        .with_project(rcfd_mcp::project::ProjectTools::open(root).unwrap())
}

#[test]
fn c1_every_region_listed_through_pages() {
    let root = setup("c1");
    assert!(body_c1(&server(&root, Policy::default()), &root));
}

#[test]
fn c2_fields_and_tags() {
    let root = setup("c2");
    assert!(body_c2(&server(&root, Policy::default()), &root));
}

#[test]
fn c3_counts_areas_volumes_equal_the_mesh_sums() {
    let root = setup("c3");
    assert!(body_c3(&server(&root, Policy::default()), &root));
}

#[test]
fn c4_planar_normals_and_radial_extent() {
    let root = setup("c4");
    assert!(body_c4(&server(&root, Policy::default()), &root));
}

/// Amendment 1: the registered test, kept as the record of R1 (rule 2).
#[test]
#[ignore = "known miss of R1, ADR 0938 amendment 1"]
fn c5_revolution_measure_is_the_mrf_check_measure_known_miss() {
    let root = setup("c5");
    assert!(body_c5(&server(&root, Policy::default()), &root));
}

#[test]
fn c5_revolution_measure_is_the_mrf_check_measure_corrected() {
    let root = setup("c5c");
    assert!(body_c5_corrected(&server(&root, Policy::default()), &root));
}

#[test]
fn c6_adjacency() {
    let root = setup("c6");
    assert!(body_c6(&server(&root, Policy::default()), &root));
}

#[test]
fn c7_suggestions_have_evidence_and_are_scored() {
    let root = setup("c7");
    assert!(body_c7(&server(&root, Policy::default()), &root));
}

/// Every path under `dir` with its bytes (folders with none).
fn snapshot(dir: &Path) -> BTreeMap<String, Option<Vec<u8>>> {
    let mut out = BTreeMap::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
            let p = e.path();
            let rel = p.strip_prefix(dir).unwrap().to_string_lossy().into_owned();
            if p.is_dir() {
                out.insert(rel, None);
                stack.push(p);
            } else {
                out.insert(rel, Some(std::fs::read(&p).unwrap()));
            }
        }
    }
    out
}

/// Amendment 1: the registered test, kept as the record of R1 (rule 2).
#[test]
#[ignore = "known miss of R1, ADR 0938 amendment 1"]
fn c8_nothing_written_known_miss() {
    c8_body("c8", body_c5);
}

#[test]
fn c8_nothing_written_corrected() {
    c8_body("c8c", body_c5_corrected);
}

fn c8_body(name: &str, c5: fn(&McpServer, &Path) -> bool) {
    let root = setup(name);
    let s = server(&root, Policy::default());
    let ro = server_ro(&root);
    let before = snapshot(&root);
    let journal = std::fs::read(root.join(".rcfd/edits.jsonl")).ok();
    let mut ran = Vec::new();
    for (name, f) in [
        ("C1", body_c1 as fn(&McpServer, &Path) -> bool),
        ("C2", body_c2),
        ("C3", body_c3),
        ("C4", body_c4),
        ("C5", c5),
        ("C7", body_c6),
        ("C8", body_c7),
    ] {
        ran.push((name, f(&s, &root)));
    }
    ran.push(("C1 read-only server", body_c1(&ro, &root)));
    let after = snapshot(&root);
    let changed: Vec<&String> = before
        .keys()
        .chain(after.keys())
        .filter(|k| before.get(*k) != after.get(*k))
        .collect();
    let journal_same = std::fs::read(root.join(".rcfd/edits.jsonl")).ok() == journal;
    let ok = changed.is_empty() && journal_same;
    println!(
        "C9: calls of {:?}; {} paths before, {} after, changed {changed:?}, journal unchanged {journal_same}: {}",
        ran,
        before.len(),
        after.len(),
        met(ok)
    );
    assert!(ok);
}

fn code(s: &McpServer, args: Value) -> i64 {
    let r = rpc_call(s, "inspect_mesh", args);
    if let Some(c) = r["error"]["code"].as_i64() {
        return c;
    }
    err_code(&r["result"])
}

#[test]
fn c9_refusals() {
    let root = setup("c9");
    let s = server(&root, Policy::default());
    let cases = [
        (json!({}), -32602),
        (
            json!({"case": "cases/cavity.toml", "path": mesh_path("cad_export")}),
            -32602,
        ),
        (json!({"path": "cases/cavity.toml"}), 1004),
        (json!({"path": "meshes/none.msh"}), 1202),
        (
            json!({"path": mesh_path("cad_export"), "axis": [0.0, 0.0, 0.0]}),
            -32602,
        ),
        (json!({"path": mesh_path("cad_export"), "axis": [0.0, 1.0]}), -32602),
        (json!({"path": mesh_path("cad_export"), "limit": 0}), -32602),
    ];
    let mut all = true;
    for (args, want) in cases {
        let got = code(&s, args.clone());
        println!("C10 {args}: {got} (want {want}): {}", met(got == want));
        all &= got == want;
    }
    assert!(all);
}

/// Amendment 1: the registered test, kept as the record of R1 (rule 2).
#[test]
#[ignore = "known miss of R1, ADR 0938 amendment 1"]
fn c10_tool_list_gains_only_inspect_mesh_known_miss() {
    let root = setup("c10");
    let s = server(&root, Policy::default());
    let live = s.tool_list();
    let tools = live["tools"].as_array().unwrap();
    let gold: Value = serde_json::from_str(PROJECT_GOLDEN).unwrap();
    let gold = gold["tools"].as_array().unwrap();
    let at = tools
        .iter()
        .position(|t| t["name"] == "inspect_mesh")
        .expect("inspect_mesh listed");
    let t = &tools[at];
    let class_ok = t["_meta"]["rcfd/access"] == "read"
        && t["annotations"]["readOnlyHint"] == true
        && at > 0
        && tools[at - 1]["name"] == "list_meshes";
    let rest: Vec<&Value> = tools.iter().filter(|t| t["name"] != "inspect_mesh").collect();
    let names: BTreeSet<&str> = rest.iter().map(|t| t["name"].as_str().unwrap()).collect();
    let gnames: BTreeSet<&str> = gold.iter().map(|t| t["name"].as_str().unwrap()).collect();
    let mut differing = Vec::new();
    for g in gold {
        match rest.iter().find(|t| t["name"] == g["name"]) {
            Some(l) if serde_json::to_string(l).unwrap() == serde_json::to_string(g).unwrap() => {}
            _ => differing.push(g["name"].clone()),
        }
    }
    let project_ok = names == gnames && rest.len() == gold.len() && differing.is_empty();
    println!(
        "C11 project list: {} tools, inspect_mesh at {at} after {} (read, readOnlyHint {}): {}; the others {} against the golden's {}, differing {differing:?}: {}",
        tools.len(),
        tools[at - 1]["name"],
        t["annotations"]["readOnlyHint"],
        met(class_ok),
        rest.len(),
        gold.len(),
        met(project_ok)
    );
    let plain = McpServer::new(Service::new(ServiceConfig::default()), Policy::default());
    let default_ok = serde_json::to_string(&plain.tool_list()).unwrap() == DEFAULT_GOLDEN.trim_end();
    println!(
        "C11 list without a project equals tools_list_default.json byte for byte: {}",
        met(default_ok)
    );
    println!("inspect_mesh entry (for the lead's additive golden edit): {t}");
    assert!(class_ok && project_ok && default_ok);
}

/// The corrected test of amendment 1, kept as the record of R1c (rule 2): nine entries of the golden's first 52 (the
/// list of 7c960bb) differ from the live entries by the changes `project_list_f270.rs` takes off one by one.
#[test]
#[ignore = "known miss of R1c, ADR 0938 addendum 1"]
fn c10_tool_list_gains_only_inspect_mesh_corrected_known_miss() {
    let root = setup("c10c");
    let s = server(&root, Policy::default());
    let live = s.tool_list();
    let tools = live["tools"].as_array().unwrap();
    let gold: Value = serde_json::from_str(PROJECT_GOLDEN).unwrap();
    let gold: Vec<&Value> = gold["tools"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|t| !rcfd_mcp::SESSION_ONLY.contains(&t["name"].as_str().unwrap()))
        .collect();
    let at = tools
        .iter()
        .position(|t| t["name"] == "inspect_mesh")
        .expect("inspect_mesh listed");
    let t = &tools[at];
    let class_ok = t["_meta"]["rcfd/access"] == "read"
        && t["annotations"]["readOnlyHint"] == true
        && at > 0
        && tools[at - 1]["name"] == "list_meshes";
    let rest: Vec<&Value> = tools.iter().filter(|t| t["name"] != "inspect_mesh").collect();
    let names: BTreeSet<&str> = rest.iter().map(|t| t["name"].as_str().unwrap()).collect();
    let gnames: BTreeSet<&str> = gold.iter().map(|t| t["name"].as_str().unwrap()).collect();
    let mut differing = Vec::new();
    for g in &gold {
        match rest.iter().find(|t| t["name"] == g["name"]) {
            Some(l) if serde_json::to_string(l).unwrap() == serde_json::to_string(g).unwrap() => {}
            _ => differing.push(g["name"].clone()),
        }
    }
    let project_ok = names == gnames && rest.len() == gold.len() && differing.is_empty();
    println!(
        "C11c project list: {} tools, inspect_mesh at {at} after {} (read, readOnlyHint {}): {}; the others {} against the golden's {} less SESSION_ONLY, differing {differing:?}: {}",
        tools.len(),
        tools[at - 1]["name"],
        t["annotations"]["readOnlyHint"],
        met(class_ok),
        rest.len(),
        gold.len(),
        met(project_ok)
    );
    let plain = McpServer::new(Service::new(ServiceConfig::default()), Policy::default());
    let mut list = plain.tool_list();
    let n_before = list["tools"].as_array().unwrap().len();
    list["tools"]
        .as_array_mut()
        .unwrap()
        .retain(|t| t["name"] != "create_project");
    let default_ok = serde_json::to_string(&list).unwrap() == DEFAULT_GOLDEN.trim_end();
    println!(
        "C11c list without a project ({n_before} tools) less create_project equals tools_list_default.json byte for byte: {}",
        met(default_ok)
    );
    assert!(class_ok && project_ok && default_ok);
}
