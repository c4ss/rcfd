//! F-1294 (ADR 1358 amendment 3), row P1: `rcfd serve` starts with `--root <dir>` and refuses every other form of the flag, which it
//! dropped before, leaving the file access open.

use std::process::{Command, Stdio};

#[test]
fn p1_serve_refuses_a_root_it_would_drop() {
    let mut out = Vec::new();
    for (args, refused) in [
        (&["--root=."][..], true),
        (&["--root"], true),
        (&["--root", ""], true),
        (&["--root", "--ui"], true),
        (&["--root", ".", "--root", ".."], true),
        (&["--root", "."], false),
        (&[], false),
    ] {
        let o = Command::new(env!("CARGO_BIN_EXE_rcfd"))
            .args(["serve", "--stdio"])
            .args(args)
            .stdin(Stdio::null())
            .output()
            .unwrap();
        let (code, err) = (o.status.code(), String::from_utf8_lossy(&o.stderr).into_owned());
        let ok = match refused {
            true => code == Some(2) && err.contains("--root needs one folder") && o.stdout.is_empty(),
            false => code == Some(0),
        };
        println!(
            "P1 {args:?}: exit {code:?}, {err:?}: {}",
            if ok { "met" } else { "MISSED" }
        );
        out.push(ok);
    }
    assert!(out == [true; 7], "P1");
}
