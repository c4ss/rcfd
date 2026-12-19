//! ADR 1242, F-1232: `rcfd convert` and `rcfd check-mesh` read a `.cgns` file with the HDF5 signature through
//! `rcfd_io::cgns`, print its refusals, and keep the message of every other file.
//!
//! Rows R2, X2, K2 and H1 of the registration. The fixture is written at run time by `rcfd_io::cgns_write` (no sample file
//! is committed). Each test prints its numbers and `met` or `MISSED` per part before its one assertion.

use rcfd_mesh::gen::{box_mesh, Grading};
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn rcfd(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_rcfd")).args(args).output().unwrap()
}

fn tmp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("rcfd_f1232_cli_{}_{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn s(p: &Path) -> &str {
    p.to_str().unwrap()
}

fn row(ok: bool) -> &'static str {
    if ok {
        "met"
    } else {
        "MISSED"
    }
}

fn text(b: &[u8]) -> String {
    String::from_utf8_lossy(b).into_owned()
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

/// Every file under `dir`, by relative path, with its bytes.
fn files_under(dir: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        for e in std::fs::read_dir(&d).unwrap().flatten() {
            let q = e.path();
            if q.is_dir() {
                stack.push(q);
            } else {
                out.push((q.strip_prefix(dir).unwrap().to_path_buf(), std::fs::read(&q).unwrap()));
            }
        }
    }
    out.sort();
    out
}

#[test]
fn r2_convert_equals_read_file() {
    let d = tmp("r2");
    let bytes = fixture();
    let mut met = 0;
    for name in ["m.cgns", "M.CGNS"] {
        let input = put(&d, name, &bytes);
        let reference = rcfd_io::cgns::read_file(&input).expect("the reference");
        for out in ["out.vtu", "foam"] {
            let (da, db) = (d.join(format!("{name}-{out}-a")), d.join(format!("{name}-{out}-b")));
            std::fs::create_dir_all(&da).unwrap();
            std::fs::create_dir_all(&db).unwrap();
            let o = rcfd(&["convert", s(&input), s(&da.join(out))]);
            if out == "foam" {
                rcfd_io::openfoam::write_dir(&reference, db.join(out).join("polyMesh")).unwrap();
            } else {
                rcfd_io::vtk::write_vtu(db.join(out), &reference, &[]).unwrap();
            }
            let (fa, fb) = (files_under(&da), files_under(&db));
            let ok = o.status.code() == Some(0) && !fa.is_empty() && fa == fb;
            println!(
                "R2 {name} -> {out}: exit {:?}; {} files written, {} from the reference, equal {}; stderr {:?}: {}",
                o.status.code(),
                fa.len(),
                fb.len(),
                fa == fb,
                text(&o.stderr).trim(),
                row(ok)
            );
            met += usize::from(ok);
        }
    }
    let ok = met == 4;
    println!("R2: {met} of 4: {}", row(ok));
    let _ = std::fs::remove_dir_all(&d);
    assert!(ok, "R2 missed");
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
fn x2_cli_refusals_carry_the_readers_text() {
    let d = tmp("x2");
    let mut met = 0;
    for p in refusals(&d) {
        let name = p.file_name().unwrap().to_string_lossy().to_string();
        let want = rcfd_io::cgns::read_file(&p)
            .map(|_| ())
            .expect_err("a refusal fixture")
            .to_string();
        for cmd in ["check-mesh", "convert"] {
            let out = d.join("out.vtu");
            let _ = std::fs::remove_file(&out);
            let o = if cmd == "convert" {
                rcfd(&["convert", s(&p), s(&out)])
            } else {
                rcfd(&["check-mesh", s(&p)])
            };
            let err = text(&o.stderr);
            let ok = o.status.code() == Some(1) && err.contains(&want) && !out.exists();
            println!(
                "X2 {cmd} {name}: exit {:?}; out.vtu written {}; reader {want:?}; stderr {:?}: {}",
                o.status.code(),
                out.exists(),
                err.trim(),
                row(ok)
            );
            met += usize::from(ok);
        }
    }
    let ok = met == 6;
    println!("X2: {met} of 6: {}", row(ok));
    let _ = std::fs::remove_dir_all(&d);
    assert!(ok, "X2 missed");
}

#[test]
fn k2_cli_other_files_keep_their_message() {
    let d = tmp("k2");
    let bytes = fixture();
    let gmsh =
        std::fs::read(Path::new(env!("CARGO_MANIFEST_DIR")).join("../rcfd-io/tests/data/exodus_cantilever_hex8.msh"))
            .unwrap();
    let mut p4 = b"\x89HDF".to_vec();
    p4.extend([0u8; 60]);
    let cases = [
        (put(&d, "g.cgns", &gmsh), "cannot tell the mesh format of"),
        (put(&d, "m.h5", &bytes), "cannot tell the mesh format of"),
        (put(&d, "p4.cgns", &p4), "cannot tell the mesh format of"),
        (put(&d, "m.msh", &bytes), "HDF5 (.cas.h5) files are not supported yet"),
    ];
    let mut met = 0;
    for (p, words) in &cases {
        let o = rcfd(&["check-mesh", s(p)]);
        let err = text(&o.stderr);
        let ok = o.status.code() == Some(1) && err.contains(words);
        println!(
            "K2 {}: exit {:?}; stderr {:?}: {}",
            p.file_name().unwrap().to_string_lossy(),
            o.status.code(),
            err.trim(),
            row(ok)
        );
        met += usize::from(ok);
    }
    let ok = met == 4;
    println!("K2: {met} of 4: {}", row(ok));
    let _ = std::fs::remove_dir_all(&d);
    assert!(ok, "K2 missed");
}

#[test]
fn h1_help_names_cgns() {
    let o = rcfd(&["--help"]);
    let help = text(&o.stdout) + &text(&o.stderr);
    let n = help
        .lines()
        .filter(|l| l.trim() == "or a CGNS file in HDF5 form (.cgns)")
        .count();
    let ok = n == 2;
    println!("H1: {n} help lines name CGNS (2 expected): {}", row(ok));
    assert!(ok, "H1 missed");
}
