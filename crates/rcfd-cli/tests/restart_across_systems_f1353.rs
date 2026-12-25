// ADR 1431: the record of this file, the primary ADR of its tests.
//! F-1353 (ADR 1431), row B1: `rcfd run` continues from the restart files of both systems, and one line of its error stream names
//! the largest difference between the points when the file has a mesh with other last digits.

#[path = "../../rcfd-api/tests/f1353/mod.rs"]
mod f1353;

use rcfd_api::case::Case;
use rcfd_api::sim::build_mesh;
use rcfd_io::container::{mesh_from_bytes, Container};
use std::process::Command;

#[test]
fn b1_one_line_names_the_largest_difference() {
    let d = std::env::temp_dir().join(format!("rcfd_f1353_cli_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    for (name, text) in f1353::all() {
        let case = d.join(format!("{name}.toml"));
        std::fs::write(&case, &text).unwrap();
        let own = build_mesh(&Case::parse_toml(&text).unwrap()).unwrap();
        for system in f1353::SYSTEMS {
            let file = f1353::file(name, system);
            let of_file = mesh_from_bytes(Container::read_file(&file).unwrap().get("mesh").unwrap()).unwrap();
            let differs = own.content_hash() != of_file.content_hash();
            for how in ["--continue-from", "--restart-from"] {
                let out = Command::new(env!("CARGO_BIN_EXE_rcfd"))
                    .args([
                        "run",
                        case.to_str().unwrap(),
                        how,
                        file.to_str().unwrap(),
                        "--max-steps",
                        "2",
                        "--out",
                    ])
                    .arg(d.join("out"))
                    .output()
                    .unwrap();
                let err = String::from_utf8_lossy(&out.stderr).into_owned();
                assert!(
                    matches!(out.status.code(), Some(0 | 5)),
                    "{name} {how}: {:?}\n{err}",
                    out.status
                );
                let lines: Vec<&str> = err
                    .lines()
                    .filter(|l| l.contains("the points differ by at most"))
                    .collect();
                println!("{name} {system} {how}: {lines:?}");
                assert_eq!(lines.len(), usize::from(differs), "{name} {system} {how}: {err}");
            }
        }
    }
    std::fs::remove_dir_all(&d).unwrap();
}
