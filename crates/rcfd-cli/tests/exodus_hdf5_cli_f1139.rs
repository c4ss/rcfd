//! ADR 0964, F-1139: `rcfd check-mesh` and `rcfd convert` refuse a netCDF-4 (HDF5) Exodus file naming ADR 0048 D7, also
//! through a case file, and every other HDF5 name keeps today's message.
//!
//! Rows H2 and K2 of the registration, on the sample `exodus_netcdf4_signature.exo` of ADR 0951 and files written at run
//! time. Each test prints its numbers and `met` or `MISSED` per row before its one assertion.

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
    let d = std::env::temp_dir().join(format!("rcfd_f1139_cli_{}_{name}", std::process::id()));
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

/// The signature file: the 8 bytes of the HDF5 signature followed by 56 zero bytes (the bytes of the sample).
fn signature_file(path: &Path) {
    let mut b = rcfd_io::exodus::HDF5_SIGNATURE.to_vec();
    b.extend([0u8; 56]);
    std::fs::write(path, b).unwrap();
}

#[test]
fn h2_cli_refuses_hdf5_exo_naming_d7() {
    let d = tmp("h2");
    let sample = data("exodus_netcdf4_signature.exo");
    let n4 = d.join("n4.e");
    std::fs::copy(&sample, &n4).unwrap();
    let case = case_file(&d, "case.toml", &sample);
    let mut met = 0;
    let mut runs = 0;
    for p in [&sample, &n4, &case] {
        let name = p.file_name().unwrap().to_string_lossy().to_string();
        for cmd in ["check-mesh", "convert"] {
            runs += 1;
            let out = d.join("out.vtu");
            let _ = std::fs::remove_file(&out);
            let o = if cmd == "convert" {
                rcfd(&["convert", s(p), s(&out)])
            } else {
                rcfd(&["check-mesh", s(p)])
            };
            let err = text(&o.stderr);
            let ok = o.status.code() == Some(1)
                && err.contains("ADR 0048 D7")
                && !err.contains("HDF5 (.cas.h5)")
                && !out.exists();
            println!(
                "H2 {cmd} {name}: exit {:?}; out.vtu written {}; stderr {:?}: {}",
                o.status.code(),
                out.exists(),
                err.trim(),
                row(ok)
            );
            met += usize::from(ok);
        }
    }
    let ok = met == runs;
    println!("H2: {met} of {runs}: {}", row(ok));
    let _ = std::fs::remove_dir_all(&d);
    assert!(ok, "H2 missed");
}

#[test]
fn k2_cli_keeps_the_other_refusals() {
    let d = tmp("k2");
    let file = |name: &str| -> PathBuf {
        let p = d.join(name);
        signature_file(&p);
        p
    };
    let cas_h5 = file("x.cas.h5");
    let cases: [(PathBuf, &str); 5] = [
        (file("x.cas"), "HDF5 (.cas.h5) files are not supported yet"),
        (file("x.msh"), "HDF5 (.cas.h5) files are not supported yet"),
        (cas_h5.clone(), "cannot tell the mesh format of"),
        (file("x.h5"), "cannot tell the mesh format of"),
        (case_file(&d, "case.toml", &cas_h5), "HDF5 (.cas.h5)"),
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
    let ok = met == cases.len();
    println!("K2: {met} of {}: {}", cases.len(), row(ok));
    let _ = std::fs::remove_dir_all(&d);
    assert!(ok, "K2 missed");
}
