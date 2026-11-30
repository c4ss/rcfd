//! ADR 0958, F-1127: `rcfd check-mesh` and `rcfd convert` read Exodus II files (by the extension `.exo` or `.e`, or by the
//! netCDF magic `CDF`) through `rcfd_io::exodus`.
//!
//! Rows C1, C2 and C3 of the registration, on the samples of ADR 0951 in `crates/rcfd-io/tests/data` and their Gmsh twins.
//! Each test prints its numbers and `met` or `MISSED` per row before its one assertion.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn rcfd(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_rcfd")).args(args).output().unwrap()
}

fn data(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../rcfd-io/tests/data")
        .join(name)
}

fn tmp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("rcfd_f1127_cli_{}_{name}", std::process::id()));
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

/// A case file naming the mesh file `mesh`.
fn case_file(dir: &Path, name: &str, mesh: &Path) -> PathBuf {
    let p = dir.join(name);
    let file = s(mesh).replace('\\', "/");
    std::fs::write(&p, format!("[mesh]\nsource = \"file\"\nfile = \"{file}\"\n")).unwrap();
    p
}

const PAIRS: [(&str, &str); 3] = [
    ("exodus_cantilever_hex8.exo", "exodus_cantilever_hex8.msh"),
    ("exodus_cantilever_hex8_64.e", "exodus_cantilever_hex8.msh"),
    ("exodus_tet_two_blocks.exo", "exodus_tet_two_blocks.msh"),
];

#[test]
fn c1_check_mesh_reads_exodus() {
    let d = tmp("c1");
    let renamed = d.join("offset64_named.msh");
    std::fs::copy(data("exodus_cantilever_hex8_64.e"), &renamed).unwrap();
    let mut inputs: Vec<(PathBuf, PathBuf)> = PAIRS.iter().map(|(e, t)| (data(e), data(t))).collect();
    inputs.push((renamed, data("exodus_cantilever_hex8.msh")));
    inputs.push((
        case_file(&d, "exo_case.toml", &data("exodus_cantilever_hex8.exo")),
        case_file(&d, "twin_case.toml", &data("exodus_cantilever_hex8.msh")),
    ));
    let mut met = 0;
    for (exo, twin) in &inputs {
        let a = rcfd(&["check-mesh", s(exo), "--json"]);
        let b = rcfd(&["check-mesh", s(twin), "--json"]);
        let ok = a.status.code() == b.status.code() && a.stdout == b.stdout && !a.stdout.is_empty();
        println!(
            "C1 {}: exit {:?} and twin {:?}; stdout {} and {} bytes, equal {}; stderr {:?}: {}",
            exo.file_name().unwrap().to_string_lossy(),
            a.status.code(),
            b.status.code(),
            a.stdout.len(),
            b.stdout.len(),
            a.stdout == b.stdout,
            text(&a.stderr).lines().take(2).collect::<Vec<_>>(),
            row(ok)
        );
        met += usize::from(ok);
    }
    let ok = met == inputs.len();
    println!("C1: {met} of {}: {}", inputs.len(), row(ok));
    let _ = std::fs::remove_dir_all(&d);
    assert!(ok, "C1 missed");
}

/// Every file under `dir`, by its path relative to `dir`, with its bytes.
fn files_under(dir: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut out = Vec::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(p) = stack.pop() {
        for e in std::fs::read_dir(&p).unwrap() {
            let q = e.unwrap().path();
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
fn c2_convert_reads_exodus() {
    let d = tmp("c2");
    let (mut met, mut n) = (0, 0);
    for (exo, twin) in PAIRS {
        for out in ["mesh.vtu", "foam", "mesh.dat"] {
            n += 1;
            let (da, db) = (d.join(format!("{n}a")), d.join(format!("{n}b")));
            std::fs::create_dir_all(&da).unwrap();
            std::fs::create_dir_all(&db).unwrap();
            let (ia, ib) = (data(exo), data(twin));
            let a = rcfd(&["convert", s(&ia), s(&da.join(out))]);
            let b = rcfd(&["convert", s(&ib), s(&db.join(out))]);
            let (fa, fb) = (files_under(&da), files_under(&db));
            let same_out = text(&a.stdout).replace(s(&ia), "IN").replace(s(&da), "DIR")
                == text(&b.stdout).replace(s(&ib), "IN").replace(s(&db), "DIR");
            let ok = a.status.code() == Some(0) && b.status.code() == Some(0) && fa == fb && !fa.is_empty() && same_out;
            println!(
                "C2 {exo} -> {out}: exit {:?} and {:?}; {} and {} files, equal {}; stdout equal {same_out} ({}): {}",
                a.status.code(),
                b.status.code(),
                fa.len(),
                fb.len(),
                fa == fb,
                text(&a.stdout).trim(),
                row(ok)
            );
            met += usize::from(ok);
        }
    }
    let ok = met == 9;
    println!("C2: {met} of 9 pairs: {}", row(ok));
    let _ = std::fs::remove_dir_all(&d);
    assert!(ok, "C2 missed");
}

#[test]
fn c3_cli_refusals_and_kept_paths() {
    let d = tmp("c3");
    let twin_exo = d.join("twin.exo");
    std::fs::copy(data("exodus_cantilever_hex8.msh"), &twin_exo).unwrap();
    let vtk = d.join("x.vtk");
    std::fs::write(&vtk, "# vtk DataFile Version 3.0\n").unwrap();
    let cases: [(PathBuf, i32, &str); 6] = [
        (data("exodus_netcdf4_signature.exo"), 1, "ADR 0048 D7"),
        (data("exodus_wedge6.exo"), 1, "WEDGE6"),
        (data("exodus_cdf5_signature.exo"), 1, "CDF5"),
        (twin_exo, 1, "no 'CDF' magic"),
        (vtk, 1, "cannot tell the mesh format of"),
        (data("exodus_cantilever_hex8.msh"), 0, ""),
    ];
    let mut met = 0;
    for (p, code, words) in &cases {
        let o = rcfd(&["check-mesh", s(p)]);
        let err = text(&o.stderr);
        let ok = o.status.code() == Some(*code)
            && if *code == 0 {
                !err.lines().any(|l| l.starts_with("note:"))
            } else {
                err.contains(words)
            };
        println!(
            "C3 {}: exit {:?} (want {code}); stderr {:?}: {}",
            p.file_name().unwrap().to_string_lossy(),
            o.status.code(),
            err.trim(),
            row(ok)
        );
        met += usize::from(ok);
    }
    let ok = met == cases.len();
    println!("C3: {met} of {}: {}", cases.len(), row(ok));
    let _ = std::fs::remove_dir_all(&d);
    assert!(ok, "C3 missed");
}
