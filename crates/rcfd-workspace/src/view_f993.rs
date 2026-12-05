//! ADR 1032 (F-993): the exported page writes each step and count as an integer, as the Studio shows it.
//! T1: `step_text` of eleven numbers. T2: every step and count hook of the pages of X1, X2 and X4 (ADR 0823 D3) in a
//! copy of quick-start.
use super::*;
use std::path::PathBuf;

const RUN: &str = "r-20261028T152641-3900";
const OTHER: &str = "r-20261028T152641-5cc1";
const RE100: &str = "cases/cavity-re100.toml";

/// A copy of example-projects/quick-start in a fresh temporary folder, with the mesh entry meshes/box.msh.
fn quick_start() -> (PathBuf, Workspace) {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let tag = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("rcfd-f993-unit-{}-{tag}", std::process::id()));
    copy_dir(&repo.join("example-projects/quick-start"), &dir);
    std::fs::write(dir.join("meshes/box.msh"), "$MeshFormat\n2.2 0 8\n$EndMeshFormat\n").unwrap();
    let ws = Workspace::open(&dir).unwrap();
    (dir, ws)
}

fn copy_dir(from: &Path, to: &Path) {
    std::fs::create_dir_all(to).unwrap();
    for e in std::fs::read_dir(from).unwrap().flatten() {
        let t = to.join(e.file_name());
        if e.file_type().unwrap().is_dir() {
            copy_dir(&e.path(), &t);
        } else {
            std::fs::copy(e.path(), t).unwrap();
        }
    }
}

/// X1: ADR 0805 V2's view.
fn x1() -> Value {
    json!({"version": 1, "title": "Cavity", "layout": {"columns": 2}, "panels": [
        {"kind": "case", "case": RE100},
        {"kind": "run", "run": RUN},
        {"kind": "field", "run": RUN, "field": "p"},
        {"kind": "mesh", "mesh": "meshes/box.msh"},
        {"kind": "plot", "run": RUN},
        {"kind": "monitor", "run": RUN, "monitor": "nu_hot"},
        {"kind": "table", "runs": [RUN, OTHER]}
    ]})
}

/// X2: ADR 0807 V3's view.
fn x2() -> Value {
    let mut v = x1();
    let p = v["panels"].as_array_mut().unwrap();
    p.remove(6);
    p.remove(4);
    p.remove(1);
    p.push(json!({"kind": "mesh", "case": RE100}));
    p.push(json!({"kind": "setting", "case": RE100, "setting": "physics.nu"}));
    p.push(json!({"kind": "monitor", "case": RE100, "monitor": "lid_drag"}));
    p.push(json!({"kind": "table", "runs": [RUN, OTHER]}));
    v
}

fn is_integer(s: &str) -> bool {
    let d = s.strip_prefix('-').unwrap_or(s);
    !d.is_empty() && d.bytes().all(|b| b.is_ascii_digit())
}

/// ADR 1032 T1: `step_text` writes an integral step as its digits and anything else as `num` does.
#[test]
fn t1_f993_step_text_writes_an_integer() {
    let cases: [(f64, &str); 11] = [
        (278.0, "278"),
        (0.0, "0"),
        (-0.0, "0"),
        (1.0, "1"),
        (2400.0, "2400"),
        (-3.0, "-3"),
        (1e15, "1000000000000000"),
        (9_007_199_254_740_991.0, "9007199254740991"),
        (0.5, "0.5"),
        (-152.5, "-152.5"),
        (f64::NAN, "null"),
    ];
    let mut bad = Vec::new();
    for (x, want) in cases {
        let got = step_text(x);
        // the integral ones: the same bytes as num, the page's text before this item
        let same = !(x.is_finite() && x.fract() == 0.0) || got == num(x);
        eprintln!("T1 step_text({x:?}) = {got:?}, want {want:?}, num {:?}", num(x));
        if got != want || !same {
            bad.push((x, got));
        }
    }
    assert!(bad.is_empty(), "T1: {} of 11 differ: {bad:?}", bad.len());
}

/// ADR 1032 T2: every step and count hook of the pages of X1, X2 and X4 is integer text.
#[test]
fn t2_f993_every_step_and_count_of_the_pages_is_an_integer() {
    const NAMES: [&str; 7] = [
        "data-step",
        "data-last-step",
        "data-snapshot",
        "data-snapshots",
        "data-drawn",
        "data-skipped",
        "data-triangles",
    ];
    let (dir, ws) = quick_start();
    let mut seen = [0usize; 7];
    let mut bad = Vec::new();
    let mut facts = 0;
    let x4 = json!({"version": 1, "run": RUN});
    for (tag, view) in [("X1", x1()), ("X2", x2()), ("X4", x4)] {
        let r = ws.export_view(&json!({"view": view})).unwrap();
        let page = std::fs::read_to_string(dir.join(r["path"].as_str().unwrap())).unwrap();
        for (k, name) in NAMES.iter().enumerate() {
            let key = format!(" {name}=\"");
            for part in page.split(&key).skip(1) {
                let v = part.split('"').next().unwrap();
                seen[k] += 1;
                if !is_integer(v) {
                    bad.push(format!("{tag} {name}={v}"));
                }
            }
        }
        for part in page.split(" at step ").skip(1) {
            let v = part.split(':').next().unwrap();
            facts += 1;
            if !is_integer(v) {
                bad.push(format!("{tag} at step {v}"));
            }
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
    eprintln!(
        "T2: hooks per name {:?} of {NAMES:?}; facts 'at step' {facts}; not integers {bad:?}",
        seen
    );
    assert!(bad.is_empty(), "T2: not integer text: {bad:?}");
    assert!(seen.iter().all(|n| *n > 0), "T2: a name not found: {seen:?}");
}
