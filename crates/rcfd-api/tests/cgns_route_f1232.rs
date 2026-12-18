//! ADR 1242, F-1232: a `.cgns` file with the HDF5 signature named as a case's mesh is read by `rcfd_io::cgns`, its
//! refusals reach the case's diagnostic, and every other file keeps its reader.
//!
//! Rows R1, X1 and K1 of the registration. The fixture is written at run time by `rcfd_io::cgns_write` (no sample file is
//! committed). Each test prints its numbers and `met` or `MISSED` per part before its one assertion.

use rcfd_api::case::Case;
use rcfd_api::sim::build_mesh;
use rcfd_io::native_mesh::mesh_differences;
use rcfd_mesh::gen::{box_mesh, Grading};
use rcfd_mesh::Mesh;
use std::path::{Path, PathBuf};

fn work_dir(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("rcfd-f1232-{}-{tag}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn row(ok: bool) -> &'static str {
    if ok {
        "met"
    } else {
        "MISSED"
    }
}

/// The fixture of the registration: 8 hexahedra written as CGNS in HDF5 form.
fn fixture() -> Vec<u8> {
    let m = box_mesh([2, 2, 2], [1.0, 1.0, 1.0], [Grading::Uniform; 3]).unwrap();
    rcfd_io::cgns_write::write_bytes(&m).unwrap()
}

fn put(dir: &Path, name: &str, bytes: &[u8]) -> PathBuf {
    let p = dir.join(name);
    std::fs::write(&p, bytes).unwrap();
    p
}

/// The path as the case text names it (forward slashes).
fn shown(path: &Path) -> String {
    path.display().to_string().replace('\\', "/")
}

/// The case's mesh, or its diagnostics as (path, message) pairs.
fn case_mesh(file: &str, dir: &Path) -> Result<Mesh, Vec<(String, String)>> {
    let text = format!("[mesh]\nsource = \"file\"\nfile = \"{file}\"\n");
    let case = Case::parse_toml_in(&text, dir).unwrap_or_else(|e| panic!("{e:?}\n{text}"));
    build_mesh(&case).map_err(|d| d.iter().map(|x| (x.path.clone(), x.message.clone())).collect())
}

#[test]
fn r1_case_mesh_equals_read_file() {
    let d = work_dir("r1");
    let bytes = fixture();
    let lower = put(&d, "m.cgns", &bytes);
    let upper = put(&d, "M.CGNS", &bytes);
    let cases = [
        ("m.cgns absolute", shown(&lower), lower.clone()),
        ("M.CGNS", shown(&upper), upper),
        ("m.cgns relative", "m.cgns".to_string(), lower),
    ];
    let mut met = 0;
    for (what, file, path) in &cases {
        let reference = rcfd_io::cgns::read_file(path).expect("the reference");
        let ok = match case_mesh(file, &d) {
            Ok(m) => {
                let diff = mesh_differences(&m, &reference);
                println!(
                    "R1 {what}: {} cells, reference {}; differences {diff:?}",
                    m.n_cells(),
                    reference.n_cells()
                );
                diff.is_empty() && reference.n_cells() == 8
            }
            Err(e) => {
                println!("R1 {what}: refused {e:?}");
                false
            }
        };
        println!("R1 {what}: {}", row(ok));
        met += usize::from(ok);
    }
    let ok = met == 3;
    println!("R1: {met} of 3: {}", row(ok));
    let _ = std::fs::remove_dir_all(&d);
    assert!(ok, "R1 missed");
}

/// The three refusal fixtures of the registration.
fn refusals(dir: &Path) -> Vec<PathBuf> {
    let bytes = fixture();
    let at = bytes
        .windows(12)
        .position(|w| w == b"Unstructured")
        .expect("the zone type in the fixture");
    let mut structured = bytes.clone();
    structured[at..at + 12].copy_from_slice(b"Structured\0\0");
    let mut sig = rcfd_io::exodus::HDF5_SIGNATURE.to_vec();
    sig.extend([0u8; 56]);
    let out = vec![
        put(dir, "structured.cgns", &structured),
        put(dir, "half.cgns", &bytes[..bytes.len() / 2]),
        put(dir, "sig.cgns", &sig),
    ];
    let e = rcfd_io::cgns::read_file(&out[0]).expect_err("the structured fixture is refused");
    assert!(e.to_string().contains("a Structured zone"), "fixture: {e}");
    out
}

#[test]
fn x1_case_refusals_carry_the_readers_text() {
    let d = work_dir("x1");
    let mut met = 0;
    for p in refusals(&d) {
        let name = p.file_name().unwrap().to_string_lossy().to_string();
        let want = rcfd_io::cgns::read_file(&p)
            .map(|_| ())
            .expect_err("a refusal fixture")
            .to_string();
        let got = case_mesh(&shown(&p), &d).map(|m| m.n_cells());
        let ok = matches!(&got, Err(e) if e.len() == 1 && e[0].0 == "mesh.file" && e[0].1.contains(&want));
        println!("X1 {name}: reader {want:?}; case {got:?}: {}", row(ok));
        met += usize::from(ok);
    }
    let ok = met == 3;
    println!("X1: {met} of 3: {}", row(ok));
    let _ = std::fs::remove_dir_all(&d);
    assert!(ok, "X1 missed");
}

#[test]
fn k1_case_other_files_keep_their_reader() {
    let d = work_dir("k1");
    let bytes = fixture();
    let gmsh =
        std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("../rcfd-io/tests/data/exodus_cantilever_hex8.msh"))
            .unwrap();
    let mut p4 = b"\x89HDF".to_vec();
    p4.extend([0u8; 60]);
    let files = [
        put(&d, "g.cgns", &gmsh),
        put(&d, "m.h5", &bytes),
        put(&d, "m.msh", &bytes),
        put(&d, "m", &bytes),
        put(&d, "m.cgns.bak", &bytes),
        put(&d, "p4.cgns", &p4),
    ];
    let mut met = 0;
    for p in &files {
        let name = p.file_name().unwrap().to_string_lossy().to_string();
        let old = rcfd_io::read_msh_file(p);
        let new = case_mesh(&shown(p), &d);
        let ok = match (&old, &new) {
            (Ok(a), Ok(b)) => mesh_differences(a, b).is_empty(),
            (Err(e), Err(n)) => n.len() == 1 && n[0].1 == format!("{}: {e}", shown(p)),
            _ => false,
        };
        println!(
            "K1 {name}: old path {}; case {}: {}",
            old.as_ref()
                .map_or_else(|e| format!("refused ({e})"), |m| format!("{} cells", m.n_cells())),
            new.as_ref()
                .map_or_else(|e| format!("refused ({e:?})"), |m| format!("{} cells", m.n_cells())),
            row(ok)
        );
        met += usize::from(ok);
    }
    let ok = met == 6;
    println!("K1: {met} of 6: {}", row(ok));
    let _ = std::fs::remove_dir_all(&d);
    assert!(ok, "K1 missed");
}
