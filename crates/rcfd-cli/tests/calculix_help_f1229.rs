//! ADR 1237, F-1229: the help of `rcfd check-mesh` and `rcfd convert`, and the message for a mesh file whose format
//! cannot be told, list the CalculiX suffix `.inp`.
//!
//! Rows H1 and M of the registration. Each test prints its result and `met` or `MISSED` before its one assertion.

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
    let d = std::env::temp_dir().join(format!("rcfd_f1229_cli_{}_{name}", std::process::id()));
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

/// The trimmed lines of a command's block in the help: its own line (four spaces, then the name) and the lines up to the
/// next line indented by exactly four spaces and a letter.
fn block(help: &str, cmd: &str) -> Vec<String> {
    let starts = |l: &str| l.starts_with("    ") && l[4..].starts_with(|c: char| c.is_ascii_lowercase());
    let mut lines = help.lines().skip_while(|l| !l.starts_with(&format!("    {cmd} ")));
    let mut out: Vec<String> = lines.next().map(|l| vec![l.trim().to_string()]).unwrap_or_default();
    out.extend(lines.take_while(|l| !starts(l)).map(|l| l.trim().to_string()));
    out
}

#[test]
fn h1_help_names_inp() {
    let o = rcfd(&["--help"]);
    let help = text(&o.stdout);
    let want = [
        ("check-mesh", "or a CalculiX deck (.inp)"),
        ("convert", "in may also be a CalculiX deck (.inp);"),
    ];
    let mut found = 0;
    for (cmd, line) in want {
        let b = block(&help, cmd);
        let ok = b.iter().any(|l| l == line);
        println!("H1 {cmd}: block {b:?}; line {line:?}: {}", row(ok));
        found += usize::from(ok);
    }
    let same = [&["help"][..], &["-h"][..]]
        .iter()
        .filter(|a| rcfd(a).stdout == o.stdout)
        .count()
        + 1;
    let ok = o.status.code() == Some(0) && found == 2 && same == 3;
    println!(
        "H1: exit {:?}; {found} of 2 lines found; {same} of 3 outputs equal: {}",
        o.status.code(),
        row(ok)
    );
    assert!(ok, "H1 missed");
}

#[test]
fn m1_unknown_format_message_names_inp() {
    let d = tmp("m");
    let vtk = d.join("x.vtk");
    std::fs::write(&vtk, "# vtk DataFile Version 3.0\n").unwrap();
    // A Gmsh file named `.inp` is not a deck (its first byte is `$`), so it reaches the message too.
    let gmsh_inp = d.join("gmsh_twin.inp");
    std::fs::copy(data("exodus_cantilever_hex8.msh"), &gmsh_inp).unwrap();
    let want = |p: &Path| {
        format!(
            "error: cannot tell the mesh format of '{}' (expected .msh/.cas, .exo/.e, .inp CalculiX deck, .toml/.json case, or an OpenFOAM directory)\n",
            s(p)
        )
    };
    let mut met = 0;
    for (input, out) in [
        (&vtk, None),
        (&vtk, Some("out.vtu")),
        (&vtk, Some("out.dat")),
        (&gmsh_inp, None),
    ] {
        let o = match out {
            None => rcfd(&["check-mesh", s(input)]),
            Some(f) => rcfd(&["convert", s(input), s(&d.join(f))]),
        };
        let err = text(&o.stderr).replace("\r\n", "\n");
        let written = out.is_some_and(|f| d.join(f).exists());
        let ok = o.status.code() == Some(1) && err == want(input) && !written;
        println!(
            "M {:?} {out:?}: exit {:?}; stderr {err:?}; output written {written}: {}",
            input.file_name().unwrap(),
            o.status.code(),
            row(ok)
        );
        met += usize::from(ok);
    }
    // Controls: a deck is read; the Gmsh twin is read with nothing on stderr.
    let o = rcfd(&["check-mesh", s(&data("calculix_cantilever_hex8.inp"))]);
    let err = text(&o.stderr);
    let ok = o.status.code() == Some(0) && !err.contains("cannot tell");
    println!(
        "M deck: exit {:?}; stderr {:?}: {}",
        o.status.code(),
        err.trim(),
        row(ok)
    );
    met += usize::from(ok);
    let o = rcfd(&["check-mesh", s(&data("exodus_cantilever_hex8.msh"))]);
    let ok = o.status.code() == Some(0) && o.stderr.is_empty();
    println!(
        "M twin .msh: exit {:?}; stderr {:?}: {}",
        o.status.code(),
        text(&o.stderr),
        row(ok)
    );
    met += usize::from(ok);
    let ok = met == 6;
    println!("M: {met} of 6: {}", row(ok));
    let _ = std::fs::remove_dir_all(&d);
    assert!(ok, "M missed");
}
