//! ADR 1104 (F-325): L1s, the 7 fold-free STL inputs of the F-306 sweep (N1s of ADR 0228) compared with the record of the
//! platform the test runs on: on Windows the N1s record of `tet_fold_f306.rs` (read from that file, unedited), on Linux x86_64
//! the record below, made from dispatched Linux gates by the ADR 0137 procedure; elsewhere the lines are printed and only V is
//! asserted. An empty record fails, and the failure message holds every computed record line, so the values reach the CI log.
//! Helpers copied from `tet_fold_f306.rs`; limits are those of
//! docs/adr/1104-f325-registration-linux-records-of-the-f306-fingerprints.md, registered before this file was written.

use rcfd_core::vec3::{cross, dot, sub, unit};
use rcfd_io::stl::{self, StlSolid};
use rcfd_mesh::predicates::orient3d;
use rcfd_mesh::surface::{box_surface, cylinder, diagnose, DiagOptions, TriSurface};
use rcfd_mesh::surface_remesh::{remesh, RemeshOptions, SizeField};
use rcfd_mesh::tetmesh::{tetrahedralize, TetMesh, TetOptions};
use std::collections::BTreeMap;
use std::panic::{catch_unwind, AssertUnwindSafe};

/// The Linux x86_64 record (ADR 1104): N1s's record lines as printed by L1s in the dispatched Linux gates.
const LINUX_X86_64: &str = r#""#;

/// The F-306 test file, whose `RECORD` block is the Windows record.
const F306: &str = include_str!("tet_fold_f306.rs");

fn solid(name: &str, s: &TriSurface) -> StlSolid {
    let triangles: Vec<_> = (0..s.n_tris()).map(|i| s.tri_points(i)).collect();
    let stored_normals = triangles
        .iter()
        .map(|[a, b, c]| unit(cross(sub(*b, *a), sub(*c, *a))))
        .collect();
    StlSolid {
        name: name.into(),
        triangles,
        stored_normals,
    }
}

/// The ADR 0093 STL path (two ASCII solids, read back, welded bitwise, cylinder tagged 1).
fn from_stl_file() -> TriSurface {
    let b = box_surface([-2.0, -2.0, -1.0], [2.0, 2.0, 1.0], [4, 4, 2]);
    let mut c = cylinder(0.5, 1.0, 16, 4);
    c.flip_all();
    let text = stl::write_ascii(&solid("box", &b)).unwrap() + &stl::write_ascii(&solid("cylinder", &c)).unwrap();
    let path = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("f325_cylinder_in_box_{}.stl", std::process::id()));
    std::fs::write(&path, text).unwrap();
    let back = stl::read_file(&path).unwrap();
    let mut s = TriSurface::from_soup(&back[0].triangles, 0.0);
    let mut cyl = TriSurface::from_soup(&back[1].triangles, 0.0);
    cyl.set_tag(1);
    s.append(&cyl);
    s
}

fn curvature_remesh(s: &TriSurface, theta: f64, h_min: f64, h_max: f64) -> TriSurface {
    let f = SizeField::Curvature { theta, h_min, h_max };
    remesh(s, &f, &RemeshOptions::default()).unwrap().0
}

enum Outcome {
    Mesh(TetMesh),
    Error(String),
    Panic(String),
}

fn run(s: &TriSurface, o: &TetOptions) -> Outcome {
    match catch_unwind(AssertUnwindSafe(|| tetrahedralize(s, o))) {
        Ok(Ok(m)) => Outcome::Mesh(m),
        Ok(Err(e)) => Outcome::Error(e.to_string()),
        Err(p) => Outcome::Panic(
            p.downcast_ref::<&str>()
                .map(|s| s.to_string())
                .or_else(|| p.downcast_ref::<String>().cloned())
                .unwrap_or_default(),
        ),
    }
}

/// V of ADR 0228.
fn validity(s: &TriSurface, m: &TetMesh) -> Result<(), String> {
    let mut vol = 0.0;
    for (i, c) in m.cells.iter().enumerate() {
        let p = c.map(|v| m.points[v]);
        if orient3d(p[0], p[1], p[2], p[3]) <= 0 {
            return Err(format!("V(a): cell {i} is not positively oriented"));
        }
        vol += dot(cross(sub(p[1], p[0]), sub(p[2], p[0])), sub(p[3], p[0])) / 6.0;
    }
    let e = diagnose(s, &DiagOptions::default()).enclosed_volume;
    let rel = (vol - e).abs() / e;
    if rel.is_nan() || rel > 1e-12 {
        return Err(format!(
            "V(b): cell volume {vol:.15e} against enclosed {e:.15e}, relative {rel:.3e}"
        ));
    }
    m.to_mesh(&BTreeMap::new()).map_err(|x| format!("V(c): to_mesh: {x}"))?;
    Ok(())
}

/// The fingerprint of ADR 0228.
fn fingerprint(m: &TetMesh) -> (usize, usize, u64) {
    let mut h: u64 = 0xcbf29ce484222325;
    let mut eat = |x: u64| {
        for b in x.to_le_bytes() {
            h ^= u64::from(b);
            h = h.wrapping_mul(0x100000001b3);
        }
    };
    for p in &m.points {
        for c in p {
            eat(c.to_bits());
        }
    }
    for c in &m.cells {
        for &v in c {
            eat(v as u64);
        }
    }
    for t in &m.surface.tris {
        for &v in t {
            eat(v as u64);
        }
    }
    for &g in &m.surface.tags {
        eat(u64::from(g));
    }
    let r = &m.report;
    for x in [
        r.input_points,
        r.steiner_surface,
        r.steiner_interior,
        r.rounds,
        r.bad_left,
        r.flips,
        r.flat_split,
        r.moves,
    ] {
        eat(x as u64);
    }
    (m.cells.len(), m.points.len(), h)
}

/// A record without white space and without a comma before a closing bracket, so rustfmt's layout does not count.
fn norm(s: &str) -> String {
    s.chars()
        .filter(|c| !c.is_whitespace())
        .collect::<String>()
        .replace(",)", ")")
}

/// The text of the `RECORD` block of a test file (between its opening line and the next `];`).
fn record_block(file: &str, start: &str) -> String {
    let from = file.find(start).expect("record block") + start.len();
    file[from..from + file[from..].find("\n];").expect("end of the record block")].to_string()
}

/// The record of this platform: (which, text), or `None` where no record is kept.
fn platform_record() -> Option<(&'static str, String)> {
    if cfg!(windows) {
        let start = "const RECORD: &[Record] = &[";
        Some(("Windows, the N1s record of tet_fold_f306.rs", record_block(F306, start)))
    } else if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
        Some(("Linux x86_64, LINUX_X86_64 of ADR 1104", LINUX_X86_64.to_string()))
    } else {
        None
    }
}

/// The failures of `lines` (one record line per input) against `record`: a line not in it, or a record with another
/// number of entries (one `0x` or one `Err(` each).
fn compare(lines: &[String], record: &str) -> Vec<String> {
    let r = norm(record);
    if r.is_empty() {
        return vec!["the record is empty".to_string()];
    }
    let mut bad: Vec<String> = lines
        .iter()
        .filter(|l| !r.contains(&norm(l.trim_end_matches(','))))
        .map(|l| format!("not in the record: {}", l.trim()))
        .collect();
    let entries = r.matches("0x").count() + r.matches("Err(").count();
    if entries != lines.len() {
        bad.push(format!("the record has {entries} entries for {} inputs", lines.len()));
    }
    bad
}

/// L1s (ADR 1104): every fold-free STL input of N1s gives the fingerprint or error text of this platform's record, and the
/// `Ok` ones pass V.
#[test]
fn l1s_n1s_fold_free_stl_fingerprints_against_the_platform_record() {
    let inputs = [
        (0.5, 0.1, 1.0),
        (0.25, 0.05, 0.5),
        (0.2, 0.04, 0.4),
        (0.15, 0.03, 0.3),
        (0.12, 0.025, 0.25),
        (0.15, 0.03, 0.2),
        (0.15, 0.03, 0.15),
    ];
    let o = TetOptions {
        quality_sweeps: 0,
        ..Default::default()
    };
    let base = from_stl_file();
    let mut bad = Vec::new();
    let mut lines = Vec::new();
    for (theta, h_min, h_max) in inputs {
        let s = curvature_remesh(&base, theta, h_min, h_max);
        match run(&s, &o) {
            Outcome::Mesh(m) => {
                if let Err(e) = validity(&s, &m) {
                    bad.push(format!("{theta} {h_min} {h_max}: {e}"));
                }
                let (c, p, h) = fingerprint(&m);
                lines.push(format!(
                    "    (({theta:?}, {h_min:?}, {h_max:?}), Ok(({c}, {p}, 0x{h:016x}))),"
                ));
            }
            Outcome::Error(e) => lines.push(format!("    (({theta:?}, {h_min:?}, {h_max:?}), Err({e:?})),")),
            Outcome::Panic(p) => bad.push(format!("{theta} {h_min} {h_max}: panic {p}")),
        }
    }
    let which = match platform_record() {
        Some((which, record)) => {
            bad.extend(compare(&lines, &record));
            which
        }
        None => "no record on this platform (ADR 1104): V only",
    };
    eprintln!("L1s ({which}):\n{}", lines.join("\n"));
    assert!(
        bad.is_empty(),
        "L1s ({which}): {} failures:\n{}\nthe computed record lines:\n{}",
        bad.len(),
        bad.join("\n"),
        lines.join("\n")
    );
}
