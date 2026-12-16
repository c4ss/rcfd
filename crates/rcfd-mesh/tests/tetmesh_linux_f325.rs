//! ADR 1104 (F-325): L1, the 111 fold-free inputs of the F-306 sweep (N1 of ADR 0228) compared with the record of the
//! platform the test runs on: on Windows the N1 record of `tetmesh_fold_f306.rs` (read from that file, unedited), on Linux
//! x86_64 the record below, made from dispatched Linux gates by the ADR 0137 procedure; elsewhere the lines are printed and only
//! V is asserted. An empty record fails, and the failure message holds every computed record line, so the values reach the CI
//! log. Helpers copied from `tetmesh_fold_f306.rs`; limits are those of
//! docs/adr/1104-f325-registration-linux-records-of-the-f306-fingerprints.md, registered before this file was written.

use rcfd_core::vec3::{cross, dot, sub};
use rcfd_mesh::predicates::orient3d;
use rcfd_mesh::surface::{box_surface, cube, cylinder, diagnose, icosphere, torus, DiagOptions, TriSurface};
use rcfd_mesh::tetmesh::{tetrahedralize, TetMesh, TetOptions};
use std::collections::BTreeMap;
use std::panic::{catch_unwind, AssertUnwindSafe};

/// The Linux x86_64 record (ADR 1104): N1's record lines as printed by L1 in the dispatched Linux gates.
const LINUX_X86_64: &str = r#""#;

/// The F-306 test file, whose `RECORD` block is the Windows record.
const F306: &str = include_str!("tetmesh_fold_f306.rs");

struct Input {
    name: String,
    s: TriSurface,
    o: TetOptions,
}

fn input(name: String, s: TriSurface, size: Option<f64>, quality_sweeps: usize) -> Input {
    let o = TetOptions {
        size,
        quality_sweeps,
        ..TetOptions::default()
    };
    Input { name, s, o }
}

const SIZES_A: [Option<f64>; 5] = [None, Some(0.025), Some(0.0333), Some(0.035), Some(0.05)];
const SIZES_B: [Option<f64>; 3] = [None, Some(0.035), Some(0.05)];

fn size_text(size: Option<f64>) -> String {
    size.map_or("none".to_string(), |h| h.to_string())
}

fn box_input(hi: [f64; 3], n: [usize; 3], size: Option<f64>, sweeps: usize) -> Input {
    let name = format!("box {hi:?} {n:?} size {} sweeps {sweeps}", size_text(size));
    input(name, box_surface([0.0; 3], hi, n), size, sweeps)
}

/// N-A, N-B and N-C of ADR 0228 in sweep order (80 + 30 + 14 inputs).
fn sweep() -> Vec<Input> {
    let mut v = Vec::new();
    for n in [[10, 1, 1], [20, 2, 2], [30, 3, 3], [40, 4, 4]] {
        for size in SIZES_A {
            for sweeps in 0..4 {
                v.push(box_input([1.0, 0.1, 0.1], n, size, sweeps));
            }
        }
    }
    for (hi, n) in [
        ([0.5, 0.12, 0.08], [10, 3, 2]),
        ([0.8, 0.1, 0.12], [16, 2, 3]),
        ([0.3, 0.1, 0.1], [6, 2, 2]),
        ([1.0, 0.05, 0.05], [20, 1, 1]),
        ([1.0, 1.0, 0.1], [10, 10, 1]),
    ] {
        for size in SIZES_B {
            for sweeps in [0, 3] {
                v.push(box_input(hi, n, size, sweeps));
            }
        }
    }
    type Shape = (&'static str, fn() -> TriSurface);
    let shapes: [Shape; 4] = [
        ("cube(2, 2)", || cube(2.0, 2)),
        ("icosphere(1, 2)", || icosphere(1.0, 2)),
        ("torus(2, 0.5, 24, 12)", || torus(2.0, 0.5, 24, 12)),
        ("cylinder(0.5, 1, 16, 4)", || cylinder(0.5, 1.0, 16, 4)),
    ];
    for (name, f) in shapes {
        for sweeps in [0, 1, 3] {
            v.push(input(format!("{name} size none sweeps {sweeps}"), f(), None, sweeps));
        }
    }
    v.push(input(
        "icosphere(1, 2) size 0.25 sweeps 0".into(),
        icosphere(1.0, 2),
        Some(0.25),
        0,
    ));
    v.push(input("cube(2, 4) size 0.5 sweeps 0".into(), cube(2.0, 4), Some(0.5), 0));
    v
}

/// The names of F1 to F13 of ADR 0228, the folded inputs of N-A and N-B.
fn folded_names() -> Vec<String> {
    let (t, p) = ([1.0, 0.1, 0.1], [1.0, 1.0, 0.1]);
    [
        (t, [10, 1, 1], 0.025, 0),
        (t, [10, 1, 1], 0.025, 1),
        (t, [10, 1, 1], 0.025, 2),
        (t, [10, 1, 1], 0.025, 3),
        (t, [10, 1, 1], 0.0333, 0),
        (t, [10, 1, 1], 0.0333, 1),
        (t, [10, 1, 1], 0.0333, 2),
        (t, [10, 1, 1], 0.0333, 3),
        (t, [10, 1, 1], 0.035, 1),
        (t, [10, 1, 1], 0.035, 2),
        (t, [10, 1, 1], 0.035, 3),
        (p, [10, 10, 1], 0.035, 0),
        (p, [10, 10, 1], 0.035, 3),
    ]
    .into_iter()
    .map(|(hi, n, h, k)| format!("box {hi:?} {n:?} size {} sweeps {k}", size_text(Some(h))))
    .collect()
}

enum Outcome {
    Mesh(TetMesh),
    Error(String),
    Panic(String),
}

fn run(x: &Input) -> Outcome {
    match catch_unwind(AssertUnwindSafe(|| tetrahedralize(&x.s, &x.o))) {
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
        let start = "const RECORD: &[(&str, usize, usize, u64)] = &[";
        Some((
            "Windows, the N1 record of tetmesh_fold_f306.rs",
            record_block(F306, start),
        ))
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

/// L1 (ADR 1104): every fold-free input of N1 passes V and gives the fingerprint of this platform's record.
#[test]
fn l1_n1_fold_free_fingerprints_against_the_platform_record() {
    let folded = folded_names();
    let inputs: Vec<Input> = sweep().into_iter().filter(|x| !folded.contains(&x.name)).collect();
    assert_eq!(inputs.len(), 111, "N1 has 111 fold-free inputs");
    let mut bad = Vec::new();
    let mut lines = Vec::new();
    for x in &inputs {
        match run(x) {
            Outcome::Mesh(m) => {
                if let Err(e) = validity(&x.s, &m) {
                    bad.push(format!("{}: {e}", x.name));
                }
                let (c, p, h) = fingerprint(&m);
                lines.push(format!("    (\"{}\", {c}, {p}, 0x{h:016x}),", x.name));
            }
            Outcome::Error(e) => bad.push(format!("{}: error {e}", x.name)),
            Outcome::Panic(p) => bad.push(format!("{}: panic {p}", x.name)),
        }
    }
    let which = match platform_record() {
        Some((which, record)) => {
            bad.extend(compare(&lines, &record));
            which
        }
        None => "no record on this platform (ADR 1104): V only",
    };
    eprintln!("L1 ({which}):\n{}", lines.join("\n"));
    assert!(
        bad.is_empty(),
        "L1 ({which}): {} failures:\n{}\nthe computed record lines:\n{}",
        bad.len(),
        bad.join("\n"),
        lines.join("\n")
    );
}
