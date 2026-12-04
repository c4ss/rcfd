//! ADR 0962, F-1137: `rcfd check-mesh` and `rcfd convert` read CalculiX decks (the extension `.inp` and `*` as the first
//! byte that is not blank) through `rcfd_io::calculix`.
//!
//! Rows C1, C2 and C3 of the registration, on the decks of ADR 0954 in `crates/rcfd-io/tests/data` and their Gmsh twins.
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
    let d = std::env::temp_dir().join(format!("rcfd_f1137_cli_{}_{name}", std::process::id()));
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

const PAIRS: [(&str, &str); 2] = [
    ("calculix_cantilever_hex8.inp", "exodus_cantilever_hex8.msh"),
    ("calculix_tet_two_blocks.inp", "exodus_tet_two_blocks.msh"),
];

#[test]
fn c1_check_mesh_reads_inp() {
    let d = tmp("c1");
    let upper = d.join("deck_upper.INP");
    std::fs::copy(data("calculix_cantilever_hex8.inp"), &upper).unwrap();
    // (input, twin, the stderr must name *HEADING in a note)
    let mut inputs: Vec<(PathBuf, PathBuf, bool)> = vec![
        (data(PAIRS[0].0), data(PAIRS[0].1), true),
        (data(PAIRS[1].0), data(PAIRS[1].1), false),
        (upper, data("exodus_cantilever_hex8.msh"), true),
    ];
    inputs.push((
        case_file(&d, "inp_case.toml", &data("calculix_cantilever_hex8.inp")),
        case_file(&d, "twin_case.toml", &data("exodus_cantilever_hex8.msh")),
        false,
    ));
    let mut met = 0;
    for (inp, twin, heading) in &inputs {
        let a = rcfd(&["check-mesh", s(inp), "--json"]);
        let b = rcfd(&["check-mesh", s(twin), "--json"]);
        let err = text(&a.stderr);
        let note_ok = !*heading || err.lines().any(|l| l.starts_with("note:") && l.contains("*HEADING"));
        let ok = a.status.code() == b.status.code() && a.stdout == b.stdout && !a.stdout.is_empty() && note_ok;
        println!(
            "C1 {}: exit {:?} and twin {:?}; stdout {} and {} bytes, equal {}; note naming *HEADING {} (asked {heading}); \
             stderr {:?}: {}",
            inp.file_name().unwrap().to_string_lossy(),
            a.status.code(),
            b.status.code(),
            a.stdout.len(),
            b.stdout.len(),
            a.stdout == b.stdout,
            err.contains("*HEADING"),
            err.lines().take(3).collect::<Vec<_>>(),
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
fn c2_convert_reads_inp() {
    let d = tmp("c2");
    let (mut met, mut n) = (0, 0);
    for (inp, twin) in PAIRS {
        for out in ["mesh.vtu", "foam", "mesh.dat"] {
            n += 1;
            let (da, db) = (d.join(format!("{n}a")), d.join(format!("{n}b")));
            std::fs::create_dir_all(&da).unwrap();
            std::fs::create_dir_all(&db).unwrap();
            let (ia, ib) = (data(inp), data(twin));
            let a = rcfd(&["convert", s(&ia), s(&da.join(out))]);
            let b = rcfd(&["convert", s(&ib), s(&db.join(out))]);
            let (fa, fb) = (files_under(&da), files_under(&db));
            let same_out = text(&a.stdout).replace(s(&ia), "IN").replace(s(&da), "DIR")
                == text(&b.stdout).replace(s(&ib), "IN").replace(s(&db), "DIR");
            let ok = a.status.code() == Some(0) && b.status.code() == Some(0) && fa == fb && !fa.is_empty() && same_out;
            println!(
                "C2 {inp} -> {out}: exit {:?} and {:?}; {} and {} files, equal {}; stdout equal {same_out} ({}): {}",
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
    let ok = met == 6;
    println!("C2: {met} of 6 pairs: {}", row(ok));
    let _ = std::fs::remove_dir_all(&d);
    assert!(ok, "C2 missed");
}

#[test]
fn c3_cli_refusals_and_kept_paths() {
    let d = tmp("c3");
    let gmsh_inp = d.join("gmsh_twin.inp");
    std::fs::copy(data("exodus_cantilever_hex8.msh"), &gmsh_inp).unwrap();
    let exo_inp = d.join("exodus_named.inp");
    std::fs::copy(data("exodus_cantilever_hex8.exo"), &exo_inp).unwrap();
    let vtk = d.join("x.vtk");
    std::fs::write(&vtk, "# vtk DataFile Version 3.0\n").unwrap();
    let exo_out = rcfd(&["check-mesh", s(&data("exodus_cantilever_hex8.exo"))]);
    // (input, exit code, words on stderr; for exit 0: the stdout to equal, or none and no note)
    let cases: [(PathBuf, i32, &str, Option<&[u8]>); 5] = [
        (data("calculix_c3d10.inp"), 1, "C3D10", None),
        (gmsh_inp, 1, "cannot tell the mesh format of", None),
        (exo_inp, 0, "", Some(&exo_out.stdout)),
        (vtk, 1, "cannot tell the mesh format of", None),
        (data("exodus_cantilever_hex8.msh"), 0, "", None),
    ];
    let mut met = 0;
    for (p, code, words, same) in &cases {
        let o = rcfd(&["check-mesh", s(p)]);
        let err = text(&o.stderr);
        let ok = o.status.code() == Some(*code)
            && match (code, same) {
                (0, Some(out)) => o.stdout == *out && !o.stdout.is_empty(),
                (0, None) => !err.lines().any(|l| l.starts_with("note:")),
                _ => err.contains(words),
            };
        println!(
            "C3 {}: exit {:?} (want {code}); stdout {} bytes; stderr {:?}: {}",
            p.file_name().unwrap().to_string_lossy(),
            o.status.code(),
            o.stdout.len(),
            err.trim().lines().take(3).collect::<Vec<_>>(),
            row(ok)
        );
        met += usize::from(ok);
    }
    let ok = met == cases.len();
    println!("C3: {met} of {}: {}", cases.len(), row(ok));
    let _ = std::fs::remove_dir_all(&d);
    assert!(ok, "C3 missed");
}
