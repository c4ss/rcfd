//! ADR 1242, F-1232: `import_mesh` and `inspect_mesh` (the project's mesh import, which the Studio uses) read a `.cgns`
//! file with the HDF5 signature through `rcfd_io::cgns`, carry its refusals, and keep the reader of every other file.
//!
//! Rows R3, X3 and K3 of the registration. The fixture is written at run time by `rcfd_io::cgns_write` (no sample file is
//! committed). Each test prints its numbers and `met` or `MISSED` per part before its one assertion.

use rcfd_io::native_mesh::mesh_differences;
use rcfd_mesh::gen::{box_mesh, Grading};
use rcfd_project::Project;
use rcfd_workspace::{Answer, RpcError, Workspace};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

fn row(ok: bool) -> &'static str {
    if ok {
        "met"
    } else {
        "MISSED"
    }
}

fn project(name: &str) -> (PathBuf, Workspace) {
    let dir = std::env::temp_dir().join(format!("rcfd-ws-f1232-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    Project::create(&dir, name, "test").unwrap();
    let ws = Workspace::open(&dir).unwrap();
    let root = ws.root().to_path_buf();
    (root, ws)
}

fn call(ws: &Workspace, name: &str, args: Value) -> Result<Value, RpcError> {
    match ws.call(name, &args).expect("a workspace command")? {
        Answer::Value(v) => Ok(v),
        other => panic!("{name}: not a value: {other:?}"),
    }
}

/// The fixture of the registration: 8 hexahedra written as CGNS in HDF5 form.
fn fixture() -> Vec<u8> {
    let m = box_mesh([2, 2, 2], [1.0, 1.0, 1.0], [Grading::Uniform; 3]).unwrap();
    rcfd_io::cgns_write::write_bytes(&m).unwrap()
}

fn put(root: &Path, rel: &str, bytes: &[u8]) -> PathBuf {
    let p = root.join(rel);
    std::fs::create_dir_all(p.parent().unwrap()).unwrap();
    std::fs::write(&p, bytes).unwrap();
    p
}

#[test]
fn r3_import_equals_read_file() {
    let (root, ws) = project("r3");
    let bytes = fixture();
    let src = put(&root, "incoming/m.cgns", &bytes);
    let reference = rcfd_io::cgns::read_file(&src).expect("the reference");
    let v = call(&ws, "import_mesh", json!({"path": "incoming/m.cgns"}))
        .unwrap_or_else(|e| panic!("import_mesh: {}", e.message));
    let imported = root.join("meshes/m.cgns");
    let mut met = 0;
    let mut part = |n: u32, what: String, ok: bool| {
        println!("R3 ({n}) {what}: {}", row(ok));
        met += usize::from(ok);
    };
    part(
        1,
        format!("path {}, format {}, copied {}", v["path"], v["format"], v["copied"]),
        v["path"] == "meshes/m.cgns" && v["format"] == "cgns" && v["copied"] == true,
    );
    let copy = std::fs::read(&imported).unwrap_or_default();
    part(
        2,
        format!("meshes/m.cgns {} bytes, source {}", copy.len(), bytes.len()),
        copy == bytes,
    );
    part(
        3,
        format!(
            "cells {} ({}), faces {} ({}), internal {} ({}), points {} ({}), patches {} ({})",
            v["cells"],
            reference.n_cells(),
            v["faces"],
            reference.n_faces(),
            v["internal_faces"],
            reference.n_internal_faces(),
            v["points"],
            reference.n_points(),
            v["patches_total"],
            reference.patches().len()
        ),
        v["cells"] == reference.n_cells()
            && v["faces"] == reference.n_faces()
            && v["internal_faces"] == reference.n_internal_faces()
            && v["points"] == reference.n_points()
            && v["patches_total"] == reference.patches().len(),
    );
    let diff = rcfd_io::cgns::read_file(&imported).map(|m| mesh_differences(&m, &reference));
    part(
        4,
        format!("read_file of the imported file: differences {diff:?}"),
        diff.is_ok_and(|d| d.is_empty()),
    );
    let i = ws.inspect_mesh(&json!({"path": "meshes/m.cgns"}));
    part(
        5,
        format!(
            "inspect_mesh: {:?}",
            i.as_ref()
                .map(|v| (v["source"]["format"].clone(), v["cells"].clone()))
                .map_err(|e| &e.message)
        ),
        i.is_ok_and(|v| v["source"]["format"] == "cgns" && v["cells"] == reference.n_cells()),
    );
    put(
        &root,
        "cases/c.toml",
        b"[mesh]\nsource = \"file\"\nfile = \"../meshes/m.cgns\"\n",
    );
    let c = call(&ws, "check_case_mesh", json!({"case": "cases/c.toml"}));
    part(
        6,
        format!(
            "check_case_mesh: {:?}",
            c.as_ref().map(|v| v["patches_total"].clone()).map_err(|e| &e.message)
        ),
        c.is_ok_and(|v| v["patches_total"] == reference.patches().len()),
    );
    let ok = met == 6;
    println!("R3: {met} of 6: {}", row(ok));
    let _ = std::fs::remove_dir_all(&root);
    assert!(ok, "R3 missed");
}

/// The three refusal fixtures of the registration, by name.
fn refusals() -> Vec<(&'static str, Vec<u8>)> {
    let bytes = fixture();
    let at = bytes
        .windows(12)
        .position(|w| w == b"Unstructured")
        .expect("the zone type in the fixture");
    let mut structured = bytes.clone();
    structured[at..at + 12].copy_from_slice(b"Structured\0\0");
    let mut sig = rcfd_io::exodus::HDF5_SIGNATURE.to_vec();
    sig.extend([0u8; 56]);
    let e = rcfd_io::cgns::read_bytes(structured.clone()).expect_err("the structured fixture is refused");
    assert!(e.to_string().contains("a Structured zone"), "fixture: {e}");
    vec![
        ("structured.cgns", structured),
        ("half.cgns", bytes[..bytes.len() / 2].to_vec()),
        ("sig.cgns", sig),
    ]
}

#[test]
fn x3_import_refusals_carry_the_readers_text() {
    let (root, ws) = project("x3");
    let mut met = 0;
    for (name, bytes) in refusals() {
        let want = rcfd_io::cgns::read_bytes(bytes.clone())
            .map(|_| ())
            .expect_err("a refusal fixture")
            .to_string();
        put(&root, &format!("incoming/{name}"), &bytes);
        let r = call(&ws, "import_mesh", json!({"path": format!("incoming/{name}")}));
        let written = root.join("meshes").join(name).exists();
        let ok = matches!(&r, Err(e) if e.message.contains(&want)) && !written;
        println!(
            "X3 import_mesh {name}: reader {want:?}; answer {:?}; meshes/{name} written {written}: {}",
            r.as_ref().map(|_| "read").map_err(|e| &e.message),
            row(ok)
        );
        met += usize::from(ok);
    }
    for (name, bytes) in refusals() {
        let want = rcfd_io::cgns::read_bytes(bytes.clone())
            .map(|_| ())
            .expect_err("a refusal fixture")
            .to_string();
        put(&root, &format!("meshes/{name}"), &bytes);
        let r = ws.inspect_mesh(&json!({"path": format!("meshes/{name}")}));
        let ok = matches!(&r, Err(e) if e.message.contains(&want));
        println!(
            "X3 inspect_mesh {name}: reader {want:?}; answer {:?}: {}",
            r.as_ref().map(|_| "read").map_err(|e| &e.message),
            row(ok)
        );
        met += usize::from(ok);
    }
    let ok = met == 6;
    println!("X3: {met} of 6: {}", row(ok));
    let _ = std::fs::remove_dir_all(&root);
    assert!(ok, "X3 missed");
}

#[test]
fn k3_import_other_files_keep_their_reader() {
    let (root, ws) = project("k3");
    let bytes = fixture();
    let gmsh =
        std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("../rcfd-io/tests/data/exodus_cantilever_hex8.msh"))
            .unwrap();
    let mut p4 = b"\x89HDF".to_vec();
    p4.extend([0u8; 60]);
    put(&root, "incoming/g.cgns", &gmsh);
    put(&root, "incoming/m.msh", &bytes);
    put(&root, "incoming/p4.cgns", &p4);
    let mut met = 0;
    let g = call(&ws, "import_mesh", json!({"path": "incoming/g.cgns"}));
    let ok = matches!(&g, Ok(v) if v["format"] == "gmsh");
    println!(
        "K3 g.cgns: {:?}: {}",
        g.as_ref().map(|v| v["format"].clone()).map_err(|e| &e.message),
        row(ok)
    );
    met += usize::from(ok);
    for name in ["m.msh", "p4.cgns"] {
        let r = call(&ws, "import_mesh", json!({"path": format!("incoming/{name}")}));
        let ok = matches!(&r, Err(e) if e.message.contains("no mesh reader reads it"));
        println!(
            "K3 {name}: {:?}: {}",
            r.as_ref().map(|_| "read").map_err(|e| &e.message),
            row(ok)
        );
        met += usize::from(ok);
    }
    let ok = met == 3;
    println!("K3: {met} of 3: {}", row(ok));
    let _ = std::fs::remove_dir_all(&root);
    assert!(ok, "K3 missed");
}
