//! F-1581 (ADR 1667), checks W1 to W4: a window over a run whose mesh moves, through the `rcfd-mcp` binary. The box of
//! 2 x 1 x 1 m gets shorter from snapshot to snapshot by a formula, its end `xmax` is the moving wall, and the last two
//! snapshots have another number of cells. What is expected is worked out here from the formula and the uniform grid.

mod common;

use common::{ok, Mcp};
use rcfd_mesh::gen::{box_mesh, Grading};
use rcfd_mesh::Mesh;
use rcfd_tsstore::{Location, Precision, WriteOptions, Writer};
use serde_json::{json, Value};
use std::path::{Path, PathBuf};

/// The snapshots looked at: two with the first number of cells, one with the other.
const SHOWN: [usize; 3] = [0, 2, 4];

/// The place of the wall (m) at snapshot `i`: 2, 1.8, 1.6, 1.4, 1.2.
fn wall(i: usize) -> f64 {
    2.0 - 0.2 * i as f64
}

/// Cells along the box, across and up.
fn cells(i: usize) -> [usize; 3] {
    [if i < 3 { 8 } else { 6 }, 4, 4]
}

fn mesh(i: usize) -> Mesh {
    box_mesh(cells(i), [wall(i), 1.0, 1.0], [Grading::Uniform; 3]).unwrap()
}

/// The pressure of the cell with the place `k` in the grid, at snapshot `i`: no two are equal.
fn p_of(k: [usize; 3], i: usize) -> f64 {
    1000.0 * i as f64 + 100.0 * k[0] as f64 + 10.0 * k[1] as f64 + k[2] as f64 + 1.0 / 3.0
}

/// The place in the grid of snapshot `i` of the cell that holds `q`.
fn grid(q: [f64; 3], i: usize) -> [usize; 3] {
    let (n, l) = (cells(i), [wall(i), 1.0, 1.0]);
    [0, 1, 2].map(|a| ((q[a] / l[a] * n[a] as f64) as usize).min(n[a] - 1))
}

struct Proj {
    dir: PathBuf,
    run: String,
    _studio: Mcp,
}

fn proj(tag: &str) -> Proj {
    let dir = common::project(&format!("f1581-{tag}"));
    let p = rcfd_project::Project::open(&dir).unwrap();
    let run = p.create_run("cases/cavity.toml", None, "test", json!({})).unwrap().id;
    let at = dir.join("runs").join(&run).join("fields");
    let mut w = Writer::create_moving(&at, &mesh(0), WriteOptions::default()).unwrap();
    for i in 0..5 {
        let m = mesh(i);
        let mut s = w.snapshot(10 * (i as u64 + 1), 0.1 * i as f64).unwrap();
        s.mesh(&m).unwrap();
        let v: Vec<f64> = m.cell_centres().iter().map(|c| p_of(grid(*c, i), i)).collect();
        s.field("p", "Pa", Location::Cell, &v, Precision::F64).unwrap();
        s.commit().unwrap();
    }
    w.finish().unwrap();
    let mut studio = Mcp::start(&["--project", &d(&dir), "--client", "studio", "--read-only", "--canvas"]);
    studio.request("tools/list", json!({}));
    Proj {
        dir,
        run,
        _studio: studio,
    }
}

fn d(dir: &Path) -> String {
    dir.display().to_string()
}

fn client(p: &Proj) -> Mcp {
    let mut c = Mcp::start(&["--project", &d(&p.dir)]);
    let scene = json!({"version": 1, "run": p.run, "objects": {
        "wall": {"show": "surface", "field": "p", "patch": "xmax"},
        "cut": {"show": "cut", "axis": "z", "at": 0.4, "field": "p"}}});
    ok(&c.call(
        "open_window",
        json!({"window": "flow", "scene": scene, "place": "right"}),
    ));
    c
}

/// The window `flow` with the clock at snapshot `i`.
fn at(c: &mut Mcp, i: usize) -> Value {
    ok(&c.call("seek", json!({"to": {"snapshot": i}})));
    let l = ok(&c.call("list_windows", json!({})));
    let w = l["windows"].as_array().unwrap().iter().find(|w| w["name"] == "flow");
    w.unwrap_or_else(|| panic!("no window: {l}")).clone()
}

fn vector(v: &Value) -> [f64; 3] {
    [0, 1, 2].map(|k| v[k].as_f64().unwrap_or_else(|| panic!("no place: {v}")))
}

#[test]
fn w1_w2_the_wall_and_the_cut_stand_where_the_formula_says() {
    let p = proj("w1");
    let mut c = client(&p);
    // back to the first at the end: a jump gives what the way there gave
    for i in SHOWN.into_iter().chain([0]) {
        let w = at(&mut c, i);
        let of = |name: &str, side: &str| vector(&w["draw"][name]["box"][side]);
        eprintln!(
            "W1 snapshot {i}: wall {:?}, cut {:?}",
            of("wall", "max"),
            of("cut", "max")
        );
        assert_eq!(w["draw"]["wall"]["snapshot"], i);
        for side in ["min", "max"] {
            let off = (of("wall", side)[0] - wall(i)).abs();
            assert!(off <= 1e-15 * wall(i), "wall at {i}: off by {off}");
        }
        let off = (of("cut", "max")[0] - wall(i)).abs();
        assert!(off <= 1.2e-7 * wall(i), "cut at {i}: off by {off}");
    }
}

#[test]
fn w3_the_values_at_100_points_are_those_of_the_mesh_of_the_time() {
    let p = proj("w3");
    let mut c = client(&p);
    // inside the shortest box, spread by multiples of irrational numbers
    let part = |k: usize, a: f64| (k as f64 * a).fract() * 0.98 + 0.01;
    let points: Vec<[f64; 3]> = (1..=100)
        .map(|k| {
            [
                1.2 * part(k, 0.618_033_988_7),
                part(k, 0.414_213_562_4),
                part(k, 0.732_050_807_6),
            ]
        })
        .collect();
    for i in SHOWN {
        let r = ok(&c.call(
            "sample_field",
            json!({"run": p.run, "field": "p", "points": points, "snapshot": i}),
        ));
        let s = r["samples"].as_array().unwrap();
        assert_eq!(s.len(), 100);
        for (q, s) in points.iter().zip(s) {
            assert_eq!(
                s["value"].as_f64(),
                Some(p_of(grid(*q, i), i)),
                "snapshot {i}, {q:?}: {s}"
            );
        }
    }
}

#[test]
fn w4_a_probe_stays_at_its_point_or_goes_with_the_wall() {
    let p = proj("w4");
    let mut c = client(&p);
    at(&mut c, 0);
    let points = [("near", [0.7, 0.6, 0.6]), ("far", [1.7, 0.6, 0.6])];
    for (name, q) in points {
        ok(&c.call(
            "place_probe",
            json!({"window": "flow", "probe": name, "field": "p", "at": q}),
        ));
    }
    let on = json!({"window": "flow", "probe": "wall", "field": "p", "patch": "xmax", "near": [2.0, 0.6, 0.6]});
    ok(&c.call("place_probe", on));
    for i in SHOWN {
        let w = at(&mut c, i);
        for (name, q) in points {
            let s = &w["probes"][name];
            if q[0] < wall(i) {
                assert_eq!(s["value"].as_f64(), Some(p_of(grid(q, i), i)), "{name} at {i}: {s}");
                assert_eq!(vector(&s["point"]), q);
            } else {
                assert!(s["value"].is_null(), "{name} at {i}: {s}");
                assert!(s["error"].as_str().unwrap().contains("has left this point"), "{s}");
            }
        }
        let s = &w["probes"]["wall"];
        if cells(i) == cells(0) {
            let q = vector(&s["point"]);
            assert!((q[0] - wall(i)).abs() <= 1e-15 * wall(i), "wall at {i}: {s}");
            assert!((q[1] - 0.625).abs() < 1e-12 && (q[2] - 0.625).abs() < 1e-12, "{s}");
            assert_eq!(s["value"].as_f64(), Some(p_of([7, 2, 2], i)), "wall at {i}: {s}");
        } else {
            assert!(s["value"].is_null(), "wall at {i}: {s}");
            assert!(s["error"].as_str().unwrap().contains("another number of cells"), "{s}");
        }
    }
}
