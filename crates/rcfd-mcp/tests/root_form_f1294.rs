//! F-1294 (ADR 1358 D4), row M1: `rcfd-mcp` starts with `--root <dir>` and refuses every other form of the flag, which it dropped
//! before, leaving the file access open.

use std::process::{Command, Stdio};

#[test]
fn m1_the_server_refuses_a_root_it_would_drop() {
    let mut out = Vec::new();
    for (args, refused) in [
        (&["--root=."][..], true),
        (&["--root"], true),
        (&["--root", ""], true),
        (&["--root", "--read-only"], true),
        (&["--root", ".", "--root", ".."], true),
        (&["--root", "."], false),
    ] {
        let o = Command::new(env!("CARGO_BIN_EXE_rcfd-mcp"))
            .args(args)
            .stdin(Stdio::null())
            .output()
            .unwrap();
        let (code, err) = (o.status.code(), String::from_utf8_lossy(&o.stderr).into_owned());
        let ok = match refused {
            true => code == Some(2) && err.contains("--root needs one folder"),
            false => code == Some(0),
        };
        println!(
            "M1 {args:?}: exit {code:?}, {err:?}: {}",
            if ok { "met" } else { "MISSED" }
        );
        out.push(ok);
    }
    assert!(out == [true; 6], "M1");
}
