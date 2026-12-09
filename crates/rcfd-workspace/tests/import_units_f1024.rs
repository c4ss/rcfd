//! ADR 0990 (F-1024): `import_mesh` takes an optional `length_unit` and writes the sidecar `meshes/<name>.import.json`
//! with the unit, the source hash, the region inventory of `inspect_mesh` and the import warnings. C1 the unit, C2 the
//! sidecar, C3 each warning on a sample that raises it, C4 the named samples raise none, C5 the census against the
//! reader, C6 the old result fields, C7 `mesh.scale` and a mesh without a sidecar, C8 the write rule, the journal line
//! and `list_meshes`; amendment 1 of ADR 0990 corrects C2 and C7 (`amend1_*`), whose first form stays as ignored
//! records. Each test prints its rows with `met` or `MISSED` before its one assertion.

use rcfd_api::case::Case;
use rcfd_mesh::Mesh;
use rcfd_workspace::import_report::census;
use rcfd_workspace::project::records::hash_bytes;
use rcfd_workspace::project::Project;
use rcfd_workspace::{filehash, Answer, RpcError, Workspace};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// The keys of `import_mesh`'s result at d2bcbae8 (ADR 0990 D6).
const OLD_KEYS: [&str; 16] = [
    "source",
    "path",
    "copied",
    "format",
    "files",
    "cells",
    "faces",
    "internal_faces",
    "points",
    "patches_total",
    "patches",
    "zones_total",
    "zones",
    "bounds",
    "notes",
    "mesh_file",
];
/// The keys ADR 0990 D6 adds.
const NEW_KEYS: [&str; 5] = [
    "length_unit",
    "sidecar",
    "sidecar_written",
    "warnings_total",
    "warnings",
];

fn met(ok: bool) -> &'static str {
    if ok {
        "met"
    } else {
        "MISSED"
    }
}

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn sample(name: &str) -> PathBuf {
    repo().join("crates/rcfd-io/tests/data").join(name)
}

/// The twelve Gmsh samples of `rcfd-io`.
fn gmsh_samples() -> Vec<String> {
    let mut out = Vec::new();
    for kind in ["tet", "hex", "prism"] {
        for ver in ["2.2", "4.1"] {
            for fmt in ["ascii", "bin"] {
                out.push(format!("{kind}_v{ver}_{fmt}.msh"));
            }
        }
    }
    out
}

fn project(name: &str) -> (PathBuf, Workspace) {
    let dir = std::env::temp_dir().join(format!("rcfd-ws-f1024-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    Project::create(&dir, name, "test").unwrap();
    let ws = Workspace::open(&dir).unwrap();
    let root = ws.root().to_path_buf();
    (root, ws)
}

fn write(root: &Path, rel: &str, bytes: impl AsRef<[u8]>) {
    let p = root.join(rel);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(p, bytes).unwrap();
}

/// Copy the folder `from` to `root/rel`.
fn copy_dir(from: &Path, root: &Path, rel: &str) {
    for e in std::fs::read_dir(from).unwrap().flatten() {
        if e.file_type().unwrap().is_file() {
            write(
                root,
                &format!("{rel}/{}", e.file_name().to_string_lossy()),
                std::fs::read(e.path()).unwrap(),
            );
        }
    }
}

/// `inspect_mesh`, which the MCP server answers through `Workspace::inspect_mesh` (ADR 0990 amendment 1).
fn inspect(ws: &Workspace, args: Value) -> Result<Value, RpcError> {
    ws.inspect_mesh(&args)
}

fn call(ws: &Workspace, name: &str, args: Value) -> Result<Value, RpcError> {
    match ws.call(name, &args).expect("a workspace command")? {
        Answer::Value(v) => Ok(v),
        other => panic!("{name}: not a value: {other:?}"),
    }
}

/// Every file under `dir` with its bytes.
fn files(dir: &Path) -> BTreeMap<String, Vec<u8>> {
    let mut out = BTreeMap::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
            let p = e.path();
            if e.file_type().is_ok_and(|t| t.is_dir()) {
                stack.push(p);
            } else {
                let rel = p.strip_prefix(dir).unwrap().to_string_lossy().replace('\\', "/");
                out.insert(rel, std::fs::read(&p).unwrap_or_default());
            }
        }
    }
    out
}

fn journal(root: &Path) -> Vec<Value> {
    std::fs::read_to_string(root.join(".rcfd/edits.jsonl"))
        .unwrap_or_default()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

/// S-v4 of ADR 0990: MSH 4.1 ASCII, the unit cube as one hexahedron and its six quads, no physical group.
fn s_v4() -> String {
    let mut s = String::from("$MeshFormat\n4.1 0 8\n$EndMeshFormat\n$Entities\n0 0 6 1\n");
    for (t, b) in [
        (1, "0 0 0 1 1 0"),
        (2, "0 0 1 1 1 1"),
        (3, "0 0 0 1 0 1"),
        (4, "0 1 0 1 1 1"),
        (5, "0 0 0 0 1 1"),
        (6, "1 0 0 1 1 1"),
    ] {
        s += &format!("{t} {b} 0 0\n");
    }
    s += "1 0 0 0 1 1 1 0 6 1 2 3 4 5 6\n$EndEntities\n$Nodes\n1 8 1 8\n3 1 0 8\n";
    for i in 1..=8 {
        s += &format!("{i}\n");
    }
    s += "0 0 0\n1 0 0\n1 1 0\n0 1 0\n0 0 1\n1 0 1\n1 1 1\n0 1 1\n$EndNodes\n$Elements\n7 7 1 7\n";
    for (k, q) in QUADS.iter().enumerate() {
        s += &format!("2 {} 3 1\n{} {q}\n", k + 1, k + 1);
    }
    s += "3 1 5 1\n7 1 2 3 4 5 6 7 8\n$EndElements\n";
    s
}

/// The six faces of the unit hexahedron 1..8, as quads.
const QUADS: [&str; 6] = ["1 4 3 2", "5 6 7 8", "1 2 6 5", "4 3 7 8", "1 5 8 4", "2 3 7 6"];

/// S-dims of ADR 0990: MSH 2.2 ASCII, the same cube; `fluid` in dimensions 3 and 2, one untagged quad of elementary 9,
/// two lines and three untagged points.
fn s_dims() -> String {
    let mut s = String::from(
        "$MeshFormat\n2.2 0 8\n$EndMeshFormat\n$PhysicalNames\n4\n3 1 \"fluid\"\n2 2 \"fluid\"\n2 3 \"walls\"\n1 4 \"edges\"\n$EndPhysicalNames\n$Nodes\n8\n",
    );
    for (i, p) in ["0 0 0", "1 0 0", "1 1 0", "0 1 0", "0 0 1", "1 0 1", "1 1 1", "0 1 1"]
        .iter()
        .enumerate()
    {
        s += &format!("{} {p}\n", i + 1);
    }
    s += "$EndNodes\n$Elements\n12\n1 5 2 1 1 1 2 3 4 5 6 7 8\n";
    let tags = ["2 1", "3 2", "3 3", "3 4", "3 5", "0 9"];
    for (k, q) in QUADS.iter().enumerate() {
        s += &format!("{} 3 2 {} {q}\n", k + 2, tags[k]);
    }
    s += "8 1 2 4 5 1 2\n9 1 2 4 5 2 3\n10 15 2 0 7 1\n11 15 2 0 7 2\n12 15 2 0 7 3\n$EndElements\n";
    s
}

/// The reader's counts, patches and zones of `mesh`, as `import_mesh` reports them.
fn reader_view(mesh: &Mesh) -> Value {
    let patches: Vec<Value> = mesh
        .patches()
        .iter()
        .map(|p| json!({"name": p.name, "faces": p.size, "kind": format!("{:?}", p.kind)}))
        .collect();
    let zones: Vec<Value> = mesh
        .cell_zones()
        .iter()
        .map(|z| json!({"name": z.name, "kind": "cell", "size": z.ids.len()}))
        .chain(
            mesh.face_zones()
                .iter()
                .map(|z| json!({"name": z.name, "kind": "face", "size": z.ids.len()})),
        )
        .collect();
    json!({"cells": mesh.n_cells(), "faces": mesh.n_faces(), "internal_faces": mesh.n_internal_faces(),
        "points": mesh.n_points(), "patches": patches, "zones": zones})
}

fn import_view(r: &Value) -> Value {
    json!({"cells": r["cells"], "faces": r["faces"], "internal_faces": r["internal_faces"], "points": r["points"],
        "patches": r["patches"], "zones": r["zones"]})
}

fn sidecar(root: &Path, r: &Value) -> Value {
    let rel = r["sidecar"].as_str().unwrap_or("none");
    std::fs::read_to_string(root.join(rel))
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or(Value::Null)
}

/// A warning as one line: its code and its fields.
fn sig(w: &Value) -> String {
    match w["code"].as_str().unwrap_or_default() {
        "no_physical_groups" => format!("no_physical_groups {}", w["elements"]),
        "msh2_untagged_elements" => format!("msh2_untagged_elements {} of {}", w["elements"], w["of"]),
        "dropped_elements" => format!("dropped_elements {} {}", w["elements"], w["by_type"]),
        "name_in_two_dimensions" => format!("name_in_two_dimensions {} {}", w["name"], w["dimensions"]),
        "fallback_name" => format!(
            "fallback_name {} {} {} {}",
            w["region"], w["name"], w["dimension"], w["tag"]
        ),
        _ => w.to_string(),
    }
}

fn sorted(mut v: Vec<String>) -> Vec<String> {
    v.sort();
    v
}

/// C1: the five units recorded, the default `unknown`, and other values refused with nothing written.
#[test]
fn c1_length_unit_values_and_default() {
    let (root, ws) = project("c1");
    write(
        &root,
        "incoming/h.msh",
        std::fs::read(sample("hex_v4.1_ascii.msh")).unwrap(),
    );
    let mut rec = 0;
    for u in ["m", "cm", "mm", "in", "unknown"] {
        let r = call(
            &ws,
            "import_mesh",
            json!({"path": "incoming/h.msh", "name": format!("h-{u}.msh"), "length_unit": u}),
        )
        .unwrap();
        let s = sidecar(&root, &r);
        let ok = r["length_unit"] == u && s["length_unit"] == u;
        rec += usize::from(ok);
        println!(
            "C1 {u}: result {}, sidecar {}: {}",
            r["length_unit"],
            s["length_unit"],
            met(ok)
        );
    }
    let r = call(
        &ws,
        "import_mesh",
        json!({"path": "incoming/h.msh", "name": "h-none.msh"}),
    )
    .unwrap();
    let s = sidecar(&root, &r);
    let def = r["length_unit"] == "unknown" && s["length_unit"] == "unknown";
    println!(
        "C1 no length_unit: result {}, sidecar {}: {}",
        r["length_unit"],
        s["length_unit"],
        met(def)
    );
    let before = files(&root);
    let mut refused = 0;
    for bad in [json!("km"), json!("M"), json!(""), json!(1)] {
        let e = call(
            &ws,
            "import_mesh",
            json!({"path": "incoming/h.msh", "name": "h-bad.msh", "length_unit": bad}),
        );
        let same = files(&root) == before;
        let ok = matches!(&e, Err(e) if e.code == -32602) && same;
        refused += usize::from(ok);
        println!(
            "C1 refused {bad}: {:?}, files unchanged {same}: {}",
            e.as_ref().err().map(|e| (e.code, e.message.clone())),
            met(ok)
        );
    }
    let ok = rec == 5 && def && refused == 4;
    println!(
        "C1: {rec} of 5 recorded, default {def}, {refused} of 4 refused: {}",
        met(ok)
    );
    let _ = std::fs::remove_dir_all(&root);
    assert!(ok, "C1 missed");
}

/// C2: five sidecars hold the unit, the source hash, the result's files, notes and warnings, and the inventory of
/// `inspect_mesh`.
#[test]
#[ignore = "ADR 0990 amendment 1: record of the registered run, a defective set-up (inspect_mesh is not a Workspace::call command)"]
fn c2_sidecar_holds_unit_hash_inventory_and_warnings() {
    let (root, ws) = project("c2");
    write(
        &root,
        "incoming/cad_export.msh",
        std::fs::read(sample("region_roles/cad_export.msh")).unwrap(),
    );
    copy_dir(
        &sample("region_roles/rotor_stator_360"),
        &root,
        "incoming/rotor_stator_360",
    );
    for f in [
        "hex_v2.2_bin.msh",
        "exodus_cantilever_hex8.exo",
        "calculix_cantilever_hex8.inp",
    ] {
        write(&root, &format!("incoming/{f}"), std::fs::read(sample(f)).unwrap());
    }
    let calls = [
        ("incoming/cad_export.msh", Some("mm")),
        ("incoming/rotor_stator_360", None),
        ("incoming/hex_v2.2_bin.msh", Some("m")),
        ("incoming/exodus_cantilever_hex8.exo", Some("cm")),
        ("incoming/calculix_cantilever_hex8.inp", Some("cm")),
    ];
    let mut good = 0;
    for (path, unit) in calls {
        let mut args = json!({"path": path});
        if let Some(u) = unit {
            args["length_unit"] = json!(u);
        }
        let r = call(&ws, "import_mesh", args).unwrap();
        let want_rel = format!("{}.import.json", r["path"].as_str().unwrap());
        let s = sidecar(&root, &r);
        let head = r["sidecar"] == want_rel.as_str()
            && s["form"] == 1
            && s["mesh"] == r["path"]
            && s["source"] == r["source"]
            && s["format"] == r["format"]
            && s["length_unit"] == unit.unwrap_or("unknown");
        let hash = filehash::hash_path(&root.join(path)).unwrap().hash;
        let hash_ok = s["source_hash"] == hash.as_str();
        let want_files: Vec<Value> = r["files"]
            .as_array()
            .unwrap()
            .iter()
            .map(|f| {
                let mut f = f.clone();
                f.as_object_mut().unwrap().remove("written");
                f
            })
            .collect();
        let files_ok = s["files"] == json!(want_files);
        let lists_ok = s["notes"] == r["notes"] && s["warnings"] == r["warnings"];
        // inspect_mesh of the mesh's path, every page
        let mut joined = Vec::new();
        let mut first: Option<Value> = None;
        let mut offset = 0;
        loop {
            let p = call(&ws, "inspect_mesh", json!({"path": r["path"], "offset": offset})).unwrap();
            joined.extend(p["regions"].as_array().unwrap().iter().cloned());
            let next = p["next_offset"].as_u64();
            if first.is_none() {
                first = Some(p);
            }
            match next {
                Some(n) => offset = n,
                None => break,
            }
        }
        let mut whole = first.unwrap();
        for k in ["source", "offset", "regions", "next_offset"] {
            whole.as_object_mut().unwrap().remove(k);
        }
        let mut inv = s["inventory"].clone();
        let inv_regions = inv
            .as_object_mut()
            .and_then(|o| o.remove("regions"))
            .unwrap_or(Value::Null);
        let inv_ok = inv == whole && inv_regions == json!(joined) && inv["regions_total"] == joined.len();
        let ok = head && hash_ok && files_ok && lists_ok && inv_ok;
        good += usize::from(ok);
        println!(
            "C2 {path}: sidecar {}, head {head}, source_hash {} ({hash_ok}), files {files_ok}, notes and warnings {lists_ok}, inventory {} regions equal {inv_ok}: {}",
            r["sidecar"],
            s["source_hash"],
            joined.len(),
            met(ok)
        );
    }
    let ok = good == 5;
    println!("C2: {good} of 5 sidecars as stated: {}", met(ok));
    let _ = std::fs::remove_dir_all(&root);
    assert!(ok, "C2 missed");
}

/// C3: each warning on a sample that raises it, and nothing else.
#[test]
fn c3_each_warning_on_a_sample_that_raises_it() {
    let (root, ws) = project("c3");
    write(
        &root,
        "incoming/cad_export.msh",
        std::fs::read(sample("region_roles/cad_export.msh")).unwrap(),
    );
    write(&root, "incoming/s_v4.msh", s_v4());
    write(&root, "incoming/s_dims.msh", s_dims());
    let fb = |region: &str, d: i64, t: i64| format!("fallback_name \"{region}\" \"entity_{d}_{t}\" {d} {t}");
    let mut cad = vec![
        "no_physical_groups 336".to_string(),
        "msh2_untagged_elements 336 of 336".to_string(),
    ];
    cad.extend((1..=8).map(|t| fb("patch", 2, t)));
    cad.extend((1..=2).map(|t| fb("cell_zone", 3, t)));
    let mut v4 = vec!["no_physical_groups 7".to_string()];
    v4.extend((1..=6).map(|t| fb("patch", 2, t)));
    let dims = vec![
        "msh2_untagged_elements 4 of 12".to_string(),
        r#"dropped_elements 5 [{"elements":2,"type":1},{"elements":3,"type":15}]"#.to_string(),
        "name_in_two_dimensions \"fluid\" [2,3]".to_string(),
        fb("patch", 2, 9),
    ];
    let mut good = 0;
    for (file, want) in [("cad_export.msh", cad), ("s_v4.msh", v4), ("s_dims.msh", dims)] {
        let r = call(&ws, "import_mesh", json!({"path": format!("incoming/{file}")})).unwrap();
        let got: Vec<String> = r["warnings"].as_array().unwrap().iter().map(sig).collect();
        let ok = sorted(got.clone()) == sorted(want.clone()) && r["warnings_total"] == want.len();
        good += usize::from(ok);
        println!("C3 {file}: {} warnings", got.len());
        for g in &got {
            println!("C3 {file}:   {g}");
        }
        if !ok {
            println!("C3 {file}: expected {want:#?}");
        }
        println!("C3 {file}: {}", met(ok));
    }
    let ok = good == 3;
    println!("C3: {good} of 3 samples exactly as listed: {}", met(ok));
    let _ = std::fs::remove_dir_all(&root);
    assert!(ok, "C3 missed");
}

/// C4: the twelve named Gmsh samples and the named OpenFOAM folder raise no warning.
#[test]
fn c4_named_samples_raise_no_warning() {
    let (root, ws) = project("c4");
    let mut good = 0;
    let mut paths = Vec::new();
    for f in gmsh_samples() {
        write(&root, &format!("incoming/{f}"), std::fs::read(sample(&f)).unwrap());
        paths.push(format!("incoming/{f}"));
    }
    copy_dir(
        &sample("region_roles/rotor_stator_360"),
        &root,
        "incoming/rotor_stator_360",
    );
    paths.push("incoming/rotor_stator_360".into());
    for p in &paths {
        let r = call(&ws, "import_mesh", json!({"path": p})).unwrap();
        let ok = r["warnings"] == json!([]) && r["warnings_total"] == 0;
        good += usize::from(ok);
        println!("C4 {p}: warnings {}: {}", r["warnings"], met(ok));
    }
    let ok = good == 13;
    println!("C4: {good} of 13 with no warning: {}", met(ok));
    let _ = std::fs::remove_dir_all(&root);
    assert!(ok, "C4 missed");
}

/// The element count of a Gmsh file's `$Elements` header.
fn header_count(bytes: &[u8]) -> usize {
    let at = bytes.windows(9).position(|w| w == b"$Elements").unwrap() + 9;
    let head = String::from_utf8_lossy(&bytes[..64.min(bytes.len())]).into_owned();
    let mut it = head.split_ascii_whitespace().skip(1);
    let version: f64 = it.next().unwrap().parse().unwrap();
    let binary = it.next().unwrap() == "1";
    let mut p = at;
    // one line end after the marker, as the reader skips it
    if bytes[p] == b'\r' {
        p += 1;
    }
    if bytes[p] == b'\n' {
        p += 1;
    }
    if version >= 4.0 && binary {
        // numEntityBlocks, then numElements, as 8-byte sizes
        return u64::from_le_bytes(bytes[p + 8..p + 16].try_into().unwrap()) as usize;
    }
    let text = String::from_utf8_lossy(&bytes[p..(p + 200).min(bytes.len())]).into_owned();
    let mut t = text.split_ascii_whitespace();
    if version >= 4.0 {
        t.next();
    }
    t.next().unwrap().parse().unwrap()
}

/// C5: the census against the reader and the binary samples against their ASCII twins.
#[test]
fn c5_census_agrees_with_the_reader() {
    let dir = std::env::temp_dir().join(format!("rcfd-ws-f1024-c5-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("s_v4.msh"), s_v4()).unwrap();
    std::fs::write(dir.join("s_dims.msh"), s_dims()).unwrap();
    let mut inputs: Vec<PathBuf> = gmsh_samples().iter().map(|f| sample(f)).collect();
    inputs.push(sample("region_roles/cad_export.msh"));
    inputs.push(dir.join("s_v4.msh"));
    inputs.push(dir.join("s_dims.msh"));
    let mut good = 0;
    for p in &inputs {
        let bytes = std::fs::read(p).unwrap();
        let c = census(&bytes);
        let mesh = rcfd_io::read_msh_file(p).unwrap();
        let head = header_count(&bytes);
        let ok = c
            .as_ref()
            .is_ok_and(|c| c.cells() == mesh.n_cells() && c.total() == head);
        good += usize::from(ok);
        println!(
            "C5 {}: census cells {:?} reader {}, total {:?} header {head}: {}",
            p.file_name().unwrap().to_string_lossy(),
            c.as_ref().map(|c| c.cells()),
            mesh.n_cells(),
            c.as_ref().map(|c| c.total()),
            met(ok)
        );
    }
    let mut twins = 0;
    for f in gmsh_samples().iter().filter(|f| f.ends_with("_bin.msh")) {
        let a = f.replace("_bin", "_ascii");
        let cb = census(&std::fs::read(sample(f)).unwrap());
        let ca = census(&std::fs::read(sample(&a)).unwrap());
        let ok = cb.is_ok() && cb == ca;
        twins += usize::from(ok);
        println!("C5 twin {f} = {a}: {}", met(ok));
    }
    let ok = good == 15 && twins == 6;
    println!("C5: {good} of 15 equal, {twins} of 6 twins equal: {}", met(ok));
    let _ = std::fs::remove_dir_all(&dir);
    assert!(ok, "C5 missed");
}

/// C6: the old result fields keep their values: the key set, the reader's values, and the same values with a unit.
#[test]
fn c6_existing_fields_keep_their_values() {
    let (ra, wa) = project("c6a");
    let (rb, wb) = project("c6b");
    let mut inputs: Vec<(String, PathBuf, bool)> = gmsh_samples()
        .iter()
        .map(|f| (format!("incoming/{f}"), sample(f), false))
        .collect();
    inputs.push((
        "incoming/cad_export.msh".into(),
        sample("region_roles/cad_export.msh"),
        false,
    ));
    inputs.push((
        "incoming/rotor_stator_360".into(),
        sample("region_roles/rotor_stator_360"),
        true,
    ));
    let sd = std::env::temp_dir().join(format!("rcfd-ws-f1024-c6-{}.msh", std::process::id()));
    std::fs::write(&sd, s_dims()).unwrap();
    inputs.push(("incoming/s_dims.msh".into(), sd.clone(), false));
    let want_keys: BTreeSet<&str> = OLD_KEYS.iter().chain(NEW_KEYS.iter()).copied().collect();
    let (mut keys_ok, mut values_ok, mut same_ok) = (0, 0, 0);
    for (rel, from, folder) in &inputs {
        for root in [&ra, &rb] {
            if *folder {
                copy_dir(from, root, rel);
            } else {
                write(root, rel, std::fs::read(from).unwrap());
            }
        }
        let a = call(&wa, "import_mesh", json!({"path": rel})).unwrap();
        let b = call(&wb, "import_mesh", json!({"path": rel, "length_unit": "mm"})).unwrap();
        let keys: BTreeSet<&str> = a.as_object().unwrap().keys().map(String::as_str).collect();
        let k_ok = keys == want_keys;
        let (mesh, notes, format) = if *folder {
            (
                rcfd_io::openfoam::read_dir(from).unwrap(),
                Vec::<String>::new(),
                "openfoam",
            )
        } else {
            let (m, n) = rcfd_io::read_msh_with_notes(from).unwrap();
            (m, n, "gmsh")
        };
        let name = rel.rsplit('/').next().unwrap();
        let hashes_ok = a["files"].as_array().unwrap().iter().all(|f| {
            let p = f["path"].as_str().unwrap();
            let src = if *folder {
                from.join(p.rsplit('/').next().unwrap())
            } else {
                from.clone()
            };
            f["hash"] == hash_bytes(&std::fs::read(src).unwrap()).as_str() && f["written"] == true
        });
        let v_ok = import_view(&a) == reader_view(&mesh)
            && a["format"] == format
            && a["path"] == format!("meshes/{name}").as_str()
            && a["mesh_file"] == format!("../meshes/{name}").as_str()
            && a["copied"] == true
            && a["source"] == rel.as_str()
            && a["notes"] == json!(notes)
            && hashes_ok;
        let s_ok = OLD_KEYS.iter().all(|k| a[*k] == b[*k]);
        keys_ok += usize::from(k_ok);
        values_ok += usize::from(v_ok);
        same_ok += usize::from(s_ok);
        println!(
            "C6 {rel}: keys {k_ok}, reader's values {v_ok}, the mm call's old keys equal {s_ok}: {}",
            met(k_ok && v_ok && s_ok)
        );
    }
    let ok = keys_ok == 15 && values_ok == 15 && same_ok == 15;
    println!(
        "C6: keys {keys_ok} of 15, values {values_ok} of 15, same with mm {same_ok} of 15: {}",
        met(ok)
    );
    let _ = std::fs::remove_file(&sd);
    let _ = std::fs::remove_dir_all(&ra);
    let _ = std::fs::remove_dir_all(&rb);
    assert!(ok, "C6 missed");
}

fn build(root: &Path, rel: &str) -> Mesh {
    let path = root.join(rel);
    let text = std::fs::read_to_string(&path).unwrap();
    let case = Case::parse_toml_with(&text, path.parent().unwrap(), Some(root)).unwrap();
    rcfd_api::sim::build_mesh(&case).unwrap()
}

/// C7: `mesh.scale` keeps its meaning, nothing writes it, and a mesh without a sidecar builds and reads as before.
#[test]
#[ignore = "ADR 0990 amendment 1: record of the registered run, a defective set-up (inspect_mesh is not a Workspace::call command)"]
fn c7_scale_untouched_and_meshes_without_sidecar_as_before() {
    let (p, wp) = project("c7p");
    let (q, wq) = project("c7q");
    let bytes = std::fs::read(sample("region_roles/cad_export.msh")).unwrap();
    let case_c = "title = \"f1024 c\"\n[mesh]\nsource = \"file\"\nfile = \"../meshes/cad_export.msh\"\n";
    let case_s = format!("{case_c}scale = 0.001\n");
    for root in [&p, &q] {
        write(root, "cases/c.toml", case_c);
        write(root, "cases/s.toml", &case_s);
    }
    write(&p, "incoming/cad_export.msh", &bytes);
    write(&q, "meshes/cad_export.msh", &bytes);
    let outside = |m: &BTreeMap<String, Vec<u8>>| -> BTreeMap<String, Vec<u8>> {
        m.iter()
            .filter(|(k, _)| !k.starts_with("meshes/") && !k.starts_with(".rcfd/"))
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect()
    };
    let before = outside(&files(&p));
    let r = call(
        &wp,
        "import_mesh",
        json!({"path": "incoming/cad_export.msh", "length_unit": "mm"}),
    )
    .unwrap();
    let untouched = outside(&files(&p)) == before && r["sidecar"].is_string();
    let mut hashes = Vec::new();
    for c in ["cases/c.toml", "cases/s.toml"] {
        hashes.push((build(&p, c).content_hash(), build(&q, c).content_hash()));
    }
    let hash_ok = hashes.iter().all(|(a, b)| a == b);
    let reader = rcfd_io::read_msh_file(p.join("meshes/cad_export.msh")).unwrap();
    let built = build(&p, "cases/c.toml");
    let bits = |m: &Mesh| -> Vec<u64> { m.points().iter().flat_map(|x| x.iter().map(|v| v.to_bits())).collect() };
    let points_ok = bits(&built) == bits(&reader);
    let mut reads_ok = true;
    for c in ["cases/c.toml", "cases/s.toml"] {
        let a = call(&wp, "check_case_mesh", json!({"case": c})).unwrap();
        let b = call(&wq, "check_case_mesh", json!({"case": c})).unwrap();
        let i = call(&wp, "inspect_mesh", json!({"case": c})).unwrap();
        let j = call(&wq, "inspect_mesh", json!({"case": c})).unwrap();
        reads_ok &= a == b && i == j;
    }
    std::fs::remove_file(p.join("meshes/cad_export.msh.import.json")).unwrap();
    let after: Vec<u64> = ["cases/c.toml", "cases/s.toml"]
        .iter()
        .map(|c| build(&p, c).content_hash())
        .collect();
    let deleted_ok = after == hashes.iter().map(|h| h.0).collect::<Vec<_>>();
    let ok = untouched && hash_ok && points_ok && reads_ok && deleted_ok;
    println!(
        "C7: files outside meshes/ and .rcfd/ unchanged {untouched}; content_hash P = Q {hash_ok} ({:x?}); c's points = the reader's {points_ok}; check_case_mesh and inspect_mesh P = Q {reads_ok}; hashes after deleting the sidecar {deleted_ok}: {}",
        hashes,
        met(ok)
    );
    let _ = std::fs::remove_dir_all(&p);
    let _ = std::fs::remove_dir_all(&q);
    assert!(ok, "C7 missed");
}

/// C8: one journal line with the unit and the sidecar, nothing written again, a stale sidecar refused, and
/// `list_meshes` without sidecars.
#[test]
fn c8_write_rule_journal_and_list() {
    let (root, ws) = project("c8");
    write(
        &root,
        "incoming/hex_v4.1_ascii.msh",
        std::fs::read(sample("hex_v4.1_ascii.msh")).unwrap(),
    );
    // (a)
    let j0 = journal(&root).len();
    let r = call(
        &ws,
        "import_mesh",
        json!({"path": "incoming/hex_v4.1_ascii.msh", "reason": "f1024"}),
    )
    .unwrap();
    let j = journal(&root);
    let side_rel = "meshes/hex_v4.1_ascii.msh.import.json";
    let side = std::fs::read(root.join(side_rel)).unwrap_or_default();
    let last = j.last().cloned().unwrap_or(Value::Null);
    let line_ok = j.len() == j0 + 1
        && last["kind"] == "mesh_imported"
        && last["length_unit"] == "unknown"
        && last["sidecar"]["path"] == side_rel
        && last["sidecar"]["hash"] == hash_bytes(&side).as_str()
        && r["sidecar_written"] == true;
    let before = files(&root);
    let again = call(&ws, "import_mesh", json!({"path": "incoming/hex_v4.1_ascii.msh"})).unwrap();
    let again_ok = files(&root) == before
        && again["copied"] == false
        && again["sidecar_written"] == false
        && again["sidecar"] == side_rel;
    let a_ok = line_ok && again_ok;
    println!(
        "C8 (a): journal {} to {} lines, last {} with length_unit {} and sidecar {}; again: files unchanged, copied {}, sidecar_written {}, sidecar {}: {}",
        j0,
        j.len(),
        last["kind"],
        last["length_unit"],
        last["sidecar"],
        again["copied"],
        again["sidecar_written"],
        again["sidecar"],
        met(a_ok)
    );
    // (b)
    write(&root, "meshes/x.msh.import.json", "{}\n");
    write(
        &root,
        "incoming/x.msh",
        std::fs::read(sample("hex_v4.1_ascii.msh")).unwrap(),
    );
    let before = files(&root);
    let e = call(&ws, "import_mesh", json!({"path": "incoming/x.msh"}));
    let b_ok = matches!(&e, Err(e) if e.code == 1004) && files(&root) == before;
    println!(
        "C8 (b): {:?}, files unchanged {}: {}",
        e.as_ref().err().map(|e| (e.code, e.message.clone())),
        files(&root) == before,
        met(b_ok)
    );
    // (c)
    let l = call(&ws, "list_meshes", json!({})).unwrap();
    let paths: Vec<String> = l["meshes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|m| m["path"].as_str().unwrap().to_string())
        .collect();
    let c_ok = paths == ["meshes/hex_v4.1_ascii.msh"] && l["total"] == 1;
    println!("C8 (c): list_meshes {paths:?}, total {}: {}", l["total"], met(c_ok));
    let ok = a_ok && b_ok && c_ok;
    println!(
        "C8: {} of 3 as stated: {}",
        [a_ok, b_ok, c_ok].iter().filter(|x| **x).count(),
        met(ok)
    );
    let _ = std::fs::remove_dir_all(&root);
    assert!(ok, "C8 missed");
}

/// ADR 0990 amendment 1: C2 with `inspect_mesh` asked through `Workspace::inspect_mesh`; limits unchanged.
#[test]
fn amend1_c2_sidecar_holds_unit_hash_inventory_and_warnings() {
    let (root, ws) = project("c2");
    write(
        &root,
        "incoming/cad_export.msh",
        std::fs::read(sample("region_roles/cad_export.msh")).unwrap(),
    );
    copy_dir(
        &sample("region_roles/rotor_stator_360"),
        &root,
        "incoming/rotor_stator_360",
    );
    for f in [
        "hex_v2.2_bin.msh",
        "exodus_cantilever_hex8.exo",
        "calculix_cantilever_hex8.inp",
    ] {
        write(&root, &format!("incoming/{f}"), std::fs::read(sample(f)).unwrap());
    }
    let calls = [
        ("incoming/cad_export.msh", Some("mm")),
        ("incoming/rotor_stator_360", None),
        ("incoming/hex_v2.2_bin.msh", Some("m")),
        ("incoming/exodus_cantilever_hex8.exo", Some("cm")),
        ("incoming/calculix_cantilever_hex8.inp", Some("cm")),
    ];
    let mut good = 0;
    for (path, unit) in calls {
        let mut args = json!({"path": path});
        if let Some(u) = unit {
            args["length_unit"] = json!(u);
        }
        let r = call(&ws, "import_mesh", args).unwrap();
        let want_rel = format!("{}.import.json", r["path"].as_str().unwrap());
        let s = sidecar(&root, &r);
        let head = r["sidecar"] == want_rel.as_str()
            && s["form"] == 1
            && s["mesh"] == r["path"]
            && s["source"] == r["source"]
            && s["format"] == r["format"]
            && s["length_unit"] == unit.unwrap_or("unknown");
        let hash = filehash::hash_path(&root.join(path)).unwrap().hash;
        let hash_ok = s["source_hash"] == hash.as_str();
        let want_files: Vec<Value> = r["files"]
            .as_array()
            .unwrap()
            .iter()
            .map(|f| {
                let mut f = f.clone();
                f.as_object_mut().unwrap().remove("written");
                f
            })
            .collect();
        let files_ok = s["files"] == json!(want_files);
        let lists_ok = s["notes"] == r["notes"] && s["warnings"] == r["warnings"];
        // inspect_mesh of the mesh's path, every page
        let mut joined = Vec::new();
        let mut first: Option<Value> = None;
        let mut offset = 0;
        loop {
            let p = inspect(&ws, json!({"path": r["path"], "offset": offset})).unwrap();
            joined.extend(p["regions"].as_array().unwrap().iter().cloned());
            let next = p["next_offset"].as_u64();
            if first.is_none() {
                first = Some(p);
            }
            match next {
                Some(n) => offset = n,
                None => break,
            }
        }
        let mut whole = first.unwrap();
        for k in ["source", "offset", "regions", "next_offset"] {
            whole.as_object_mut().unwrap().remove(k);
        }
        let mut inv = s["inventory"].clone();
        let inv_regions = inv
            .as_object_mut()
            .and_then(|o| o.remove("regions"))
            .unwrap_or(Value::Null);
        let inv_ok = inv == whole && inv_regions == json!(joined) && inv["regions_total"] == joined.len();
        let ok = head && hash_ok && files_ok && lists_ok && inv_ok;
        good += usize::from(ok);
        println!(
            "C2 {path}: sidecar {}, head {head}, source_hash {} ({hash_ok}), files {files_ok}, notes and warnings {lists_ok}, inventory {} regions equal {inv_ok}: {}",
            r["sidecar"],
            s["source_hash"],
            joined.len(),
            met(ok)
        );
    }
    let ok = good == 5;
    println!("C2: {good} of 5 sidecars as stated: {}", met(ok));
    let _ = std::fs::remove_dir_all(&root);
    assert!(ok, "C2 missed");
}

/// ADR 0990 amendment 1: C7 with `inspect_mesh` asked through `Workspace::inspect_mesh`; limits unchanged.
#[test]
fn amend1_c7_scale_untouched_and_meshes_without_sidecar_as_before() {
    let (p, wp) = project("c7p");
    let (q, wq) = project("c7q");
    let bytes = std::fs::read(sample("region_roles/cad_export.msh")).unwrap();
    let case_c = "title = \"f1024 c\"\n[mesh]\nsource = \"file\"\nfile = \"../meshes/cad_export.msh\"\n";
    let case_s = format!("{case_c}scale = 0.001\n");
    for root in [&p, &q] {
        write(root, "cases/c.toml", case_c);
        write(root, "cases/s.toml", &case_s);
    }
    write(&p, "incoming/cad_export.msh", &bytes);
    write(&q, "meshes/cad_export.msh", &bytes);
    let outside = |m: &BTreeMap<String, Vec<u8>>| -> BTreeMap<String, Vec<u8>> {
        m.iter()
            .filter(|(k, _)| !k.starts_with("meshes/") && !k.starts_with(".rcfd/"))
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect()
    };
    let before = outside(&files(&p));
    let r = call(
        &wp,
        "import_mesh",
        json!({"path": "incoming/cad_export.msh", "length_unit": "mm"}),
    )
    .unwrap();
    let untouched = outside(&files(&p)) == before && r["sidecar"].is_string();
    let mut hashes = Vec::new();
    for c in ["cases/c.toml", "cases/s.toml"] {
        hashes.push((build(&p, c).content_hash(), build(&q, c).content_hash()));
    }
    let hash_ok = hashes.iter().all(|(a, b)| a == b);
    let reader = rcfd_io::read_msh_file(p.join("meshes/cad_export.msh")).unwrap();
    let built = build(&p, "cases/c.toml");
    let bits = |m: &Mesh| -> Vec<u64> { m.points().iter().flat_map(|x| x.iter().map(|v| v.to_bits())).collect() };
    let points_ok = bits(&built) == bits(&reader);
    let mut reads_ok = true;
    for c in ["cases/c.toml", "cases/s.toml"] {
        let a = call(&wp, "check_case_mesh", json!({"case": c})).unwrap();
        let b = call(&wq, "check_case_mesh", json!({"case": c})).unwrap();
        let i = inspect(&wp, json!({"case": c})).unwrap();
        let j = inspect(&wq, json!({"case": c})).unwrap();
        reads_ok &= a == b && i == j;
    }
    std::fs::remove_file(p.join("meshes/cad_export.msh.import.json")).unwrap();
    let after: Vec<u64> = ["cases/c.toml", "cases/s.toml"]
        .iter()
        .map(|c| build(&p, c).content_hash())
        .collect();
    let deleted_ok = after == hashes.iter().map(|h| h.0).collect::<Vec<_>>();
    let ok = untouched && hash_ok && points_ok && reads_ok && deleted_ok;
    println!(
        "C7: files outside meshes/ and .rcfd/ unchanged {untouched}; content_hash P = Q {hash_ok} ({:x?}); c's points = the reader's {points_ok}; check_case_mesh and inspect_mesh P = Q {reads_ok}; hashes after deleting the sidecar {deleted_ok}: {}",
        hashes,
        met(ok)
    );
    let _ = std::fs::remove_dir_all(&p);
    let _ = std::fs::remove_dir_all(&q);
    assert!(ok, "C7 missed");
}
