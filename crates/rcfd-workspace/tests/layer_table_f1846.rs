//! ADR 1902 (F-1846), T4 to T6: the table of the layers in the reply of `build_mesh`, in `inspect_mesh` and as text, over a pipe
//! with a groove, a step in a bore and two walls that close in on each other.

use rcfd_io::native_mesh;
use rcfd_workspace::{layer_report, Workspace};
use serde_json::{json, Value};
use std::path::Path;

#[allow(dead_code)]
mod sharp_shapes;
use sharp_shapes::*;

/// The height of the stack asked for: ten layers from 0.005 with a growth of 1.2.
const ASKED: f64 = 0.129_793_410_56;

/// A pipe along x with 24 sides and the radius of `line`, [x, radius].
fn pipe(line: &[[f64; 2]]) -> Soup {
    const N: usize = 24;
    let turn = std::f64::consts::TAU / N as f64;
    let mut s = Soup::new(&["wall", "inlet", "outlet"]);
    let at = |[x, r]: [f64; 2], k: usize| {
        let a = (k % N) as f64 * turn;
        [x, r * a.cos(), r * a.sin()]
    };
    let (first, last) = (line[0], line[line.len() - 1]);
    for k in 0..N {
        let a = (k as f64 + 0.5) * turn;
        for w in line.windows(2) {
            let (dx, dr) = (w[1][0] - w[0][0], w[1][1] - w[0][1]);
            let ring = [at(w[0], k), at(w[1], k), at(w[1], k + 1), at(w[0], k + 1)];
            s.quad("wall", ring, [-dr, dx * a.cos(), dx * a.sin()]);
        }
        s.tri(
            "inlet",
            [[first[0], 0.0, 0.0], at(first, k), at(first, k + 1)],
            [-1.0, 0.0, 0.0],
        );
        s.tri(
            "outlet",
            [[last[0], 0.0, 0.0], at(last, k), at(last, k + 1)],
            [1.0, 0.0, 0.0],
        );
    }
    s
}

/// A channel 4 long and 1 wide whose height falls from 1 to 0.1.
fn closing() -> Soup {
    let mut s = Soup::new(&["wall", "inlet", "outlet", "left", "right"]);
    s.quad(
        "wall",
        [[0.0, 0.0, 0.0], [4.0, 0.0, 0.0], [4.0, 1.0, 0.0], [0.0, 1.0, 0.0]],
        [0.0, 0.0, -1.0],
    );
    s.quad(
        "wall",
        [[0.0, 0.0, 1.0], [4.0, 0.0, 0.1], [4.0, 1.0, 0.1], [0.0, 1.0, 1.0]],
        [0.0, 0.0, 1.0],
    );
    for (x, h, g, out) in [(0.0, 1.0, "inlet", -1.0), (4.0, 0.1, "outlet", 1.0)] {
        s.quad(
            g,
            [[x, 0.0, 0.0], [x, 1.0, 0.0], [x, 1.0, h], [x, 0.0, h]],
            [out, 0.0, 0.0],
        );
    }
    for (y, g, out) in [(0.0, "left", -1.0), (1.0, "right", 1.0)] {
        s.quad(
            g,
            [[0.0, y, 0.0], [4.0, y, 0.0], [4.0, y, 0.1], [0.0, y, 1.0]],
            [0.0, out, 0.0],
        );
    }
    s
}

/// The reply's part on the layers and its entry of the wall, after T4.
fn made(root: &Path, ws: &Workspace, name: &str, s: &Soup) -> (Value, Value) {
    std::fs::write(root.join(format!("{name}.stl")), s.stl()).unwrap();
    let params = json!({"file": format!("{name}.stl"), "unit": "m", "size": 0.2,
        "layers": {"wall": {"first": 0.005, "growth": 1.2, "count": 10}}});
    let r = ws.build_mesh(&json!({"name": name, "family": "surface", "params": params}));
    let l = r.unwrap_or_else(|e| panic!("{name}: {e:?}"))["surface"]["layers"].clone();
    let wall = l["walls"][0].clone();
    println!("{name}: {}\n  notes {}", wall["reached"], l["notes"]);
    // T4: the same from the file alone, and the same largest step as measured in the build
    let path = format!("meshes/{name}.rcfdmesh");
    let seen = ws.inspect_mesh(&json!({"path": path})).unwrap()["layers"].clone();
    assert_eq!(seen["groups"], json!({"wall": wall["reached"]}), "{name}");
    let told = l["notes"].to_string();
    for w in seen["warnings"].as_array().into_iter().flatten() {
        assert!(told.contains(w.as_str().unwrap()), "{name}: {w} is not in {told}");
    }
    let of = |v: &Value| v["largest"].as_f64().unwrap();
    let (a, b) = (of(&wall["reached"]["free_over_last"]), of(&wall["step_to_free"]));
    assert!((a / b - 1.0).abs() <= 1e-12, "{name}: {a} and {b}");
    let asked = wall["reached"]["wanted"].as_f64().unwrap();
    assert!((asked / ASKED - 1.0).abs() < 1e-9, "{name}: {asked}");
    // the text of `rcfd check-mesh`
    let file = root.join(&path);
    let mesh = native_mesh::read_file(&file).unwrap().mesh.unwrap();
    let text = layer_report::lines(&mesh, || layer_report::wanted_of_file(&file, 1.0));
    assert!(text[0].starts_with("layers at 'wall': height "), "{text:?}");
    assert!(
        text[0].contains("more than 5 over ") && text[0].contains("more than 10 over "),
        "{text:?}"
    );
    assert_eq!(
        text.len() - 1,
        seen["warnings"].as_array().map_or(0, Vec::len),
        "{text:?}"
    );
    (l, wall["reached"].clone())
}

/// T5: the warning on the height, with its place.
fn low(l: &Value, reached: &Value) -> [f64; 3] {
    assert!(
        l["notes"].to_string().contains("less than half of the height asked"),
        "{l}"
    );
    let p = &reached["lowest"];
    [0, 1, 2].map(|i| p[i].as_f64().unwrap())
}

#[test]
fn t4_t5_a_pipe_with_a_groove() {
    let (root, ws) = setup("table-groove");
    let line = [
        [0.0, 1.0],
        [1.925, 1.0],
        [1.925, 1.3],
        [2.075, 1.3],
        [2.075, 1.0],
        [4.0, 1.0],
    ];
    let (l, reached) = made(&root, &ws, "groove", &pipe(&line));
    let [x, y, z] = low(&l, &reached);
    let r = y.hypot(z);
    assert!((x - 2.0).abs() < 0.0751 && r > 0.99, "the groove, not ({x}, {y}, {z})");
}

#[test]
fn t4_t5_closing_walls() {
    let (root, ws) = setup("table-closing");
    let (l, reached) = made(&root, &ws, "closing", &closing());
    let [x, ..] = low(&l, &reached);
    assert!(
        1.0 - 0.225 * x < 0.2,
        "where the walls are near each other, not x = {x}"
    );
}

#[test]
fn t4_t6_a_straight_pipe_and_a_step() {
    let (root, ws) = setup("table-pipe");
    let (l, _) = made(&root, &ws, "straight", &pipe(&[[0.0, 1.0], [4.0, 1.0]]));
    assert!(!l["notes"].to_string().contains("see `reached`"), "{}", l["notes"]);
    // reported: what it says of the step
    made(
        &root,
        &ws,
        "step",
        &pipe(&[[0.0, 1.0], [2.0, 1.0], [2.0, 0.4], [4.0, 0.4]]),
    );
}
