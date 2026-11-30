//! The region-role evaluation set of F-1022 (ADR 0935): write its meshes, score a role assignment, print the baseline.
//!
//! ```text
//! cargo run -p rcfd-io --release --example region_role_eval -- write <dir>
//! cargo run -p rcfd-io --release --example region_role_eval -- score <truth.json> <assignment.json>
//! cargo run -p rcfd-io --release --example region_role_eval -- baseline <truth.json>...
//! ```

#[path = "../tests/region_roles_support/mod.rs"]
mod support;

use rcfd_io::region_roles::{guess_kind_assignment, parse_assignment, parse_truth, score};
use std::path::Path;

fn read(p: &str) -> String {
    std::fs::read_to_string(p).unwrap_or_else(|e| {
        eprintln!("{p}: {e}");
        std::process::exit(2)
    })
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let fail = |e: rcfd_core::Error| -> ! {
        eprintln!("{e}");
        std::process::exit(1)
    };
    match args.first().map(String::as_str) {
        Some("write") if args.len() == 2 => {
            support::write_set(Path::new(&args[1])).unwrap_or_else(|e| fail(e));
        }
        Some("score") if args.len() == 3 => {
            let truth = parse_truth(&read(&args[1])).unwrap_or_else(|e| fail(e));
            let a = parse_assignment(&read(&args[2])).unwrap_or_else(|e| fail(e));
            print!("{}", score(&truth, &a).report());
        }
        Some("baseline") if args.len() >= 2 => {
            for p in &args[1..] {
                let truth = parse_truth(&read(p)).unwrap_or_else(|e| fail(e));
                let dir = Path::new(p).parent().unwrap_or(Path::new("."));
                let mp = dir.join(&truth.file);
                let mesh = match truth.reader.as_str() {
                    "openfoam" => rcfd_io::openfoam::read_dir(&mp),
                    _ => rcfd_io::gmsh::read_file(&mp),
                }
                .unwrap_or_else(|e| fail(e));
                let a = guess_kind_assignment(mesh.patches().iter().map(|p| p.name.as_str()));
                println!("== {} (guess_kind baseline)", truth.mesh);
                print!("{}", score(&truth, &a).report());
            }
        }
        _ => {
            eprintln!(
                "usage: region_role_eval write <dir> | score <truth.json> <assignment.json> | baseline <truth.json>..."
            );
            std::process::exit(2);
        }
    }
}
